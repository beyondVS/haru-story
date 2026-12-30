//! 보관함 준비와 연결 소유권은 하나의 세션에서 직렬화한다.
use crate::{
    contract::{Code, ContentState, Reply},
    keys::KeyStore,
};
use rusqlite::{Connection, ErrorCode, OpenFlags};
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::Mutex,
};

pub const ID: &str = "default";
const STAGING: &str = ".default.initializing";
const DB: &str = "diary.sqlite3";
const FILES: &str = "files";
const APPLICATION_ID: i32 = 0x48415255; // HARU
const VERSION: i32 = 1;
const KEY_LENGTH: usize = 32;
const SECRET_SIZE: usize = 1 + 2 * KEY_LENGTH;

pub struct Vault {
    keys: Box<dyn KeyStore>,
    connection: Mutex<Option<Connection>>,
}

impl Vault {
    pub fn new(keys: impl KeyStore + 'static) -> Self {
        Self {
            keys: Box::new(keys),
            connection: Mutex::new(None),
        }
    }

    #[cfg(test)]
    pub(super) fn close_for_test(&self) {
        self.connection
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take();
    }

    pub fn initialize(&self, root: impl FnOnce() -> Result<PathBuf, Code>) -> Result<Reply, Code> {
        let mut session = self.connection.lock().map_err(|_| Code::VaultIoFailed)?;
        let db = match session.take() {
            Some(db) => db,
            None => self.open(&root()?)?,
        };
        let present: bool = db
            .query_row("SELECT EXISTS(SELECT 1 FROM records)", [], |row| row.get(0))
            .map_err(db_error)?;
        *session = Some(db);
        Ok(Reply::Ready {
            vault_id: ID,
            content_state: if present {
                ContentState::HasRecords
            } else {
                ContentState::Empty
            },
        })
    }

    pub fn with_db(&self, action: impl FnOnce(&mut Connection) -> Result<Reply, Code>) -> Reply {
        let Ok(mut session) = self.connection.lock() else {
            return Reply::Error {
                code: Code::VaultNotReady,
            };
        };
        let Some(db) = session.as_mut() else {
            return Reply::Error {
                code: Code::VaultNotReady,
            };
        };
        let result = action(db);
        // 롤백 자체가 실패한 연결로 미커밋 행을 조회하지 않는다.
        if !db.is_autocommit() {
            *session = None;
        }
        result.unwrap_or_else(|code| Reply::Error { code })
    }

    fn open(&self, data_dir: &Path) -> Result<Connection, Code> {
        let root = data_dir.join("vaults");
        let active = root.join(ID);
        let stage = root.join(STAGING);
        if exists(&root, true)? {
            if exists(&stage, true)? {
                return Err(Code::VaultIncomplete);
            }
            if exists(&active, true)? {
                let path = active.join(DB);
                if !exists(&path, false)? || !exists(&active.join(FILES), true)? {
                    return Err(Code::VaultFilesMissing);
                }
                let secret = self.keys.read()?.ok_or(Code::KeyMissing)?;
                return reopen(&path, &secret);
            }
            // 다른 자료가 남아 있는 경로를 신규 설치로 간주하지 않는다.
            if fs::read_dir(&root)
                .map_err(io_error)?
                .next()
                .transpose()
                .map_err(io_error)?
                .is_some()
            {
                return Err(Code::VaultIncomplete);
            }
        }
        if self.keys.read()?.is_some() {
            return Err(Code::VaultIncomplete);
        }
        fs::create_dir_all(&root).map_err(io_error)?;
        fs::create_dir(&stage).map_err(|e| match e.kind() {
            io::ErrorKind::AlreadyExists => Code::VaultIncomplete,
            _ => io_error(e),
        })?;
        let secret = match self.create_key(&active) {
            Ok(secret) => secret,
            Err(error) => {
                // 이번 호출이 배타적으로 만든 빈 폴더만 정리한다. 남은 키는 재시도 때 다시 검사한다.
                let _ = fs::remove_dir(&stage);
                return Err(error);
            }
        };
        let stored = self.keys.read()?.ok_or(Code::KeyMissing)?;
        if stored != secret {
            return Err(Code::VaultDecryptFailed);
        }

        fs::create_dir(stage.join(FILES)).map_err(io_error)?;
        let path = stage.join(DB);
        let mut db = encrypted(&path, &stored, true)?;
        create_schema(&mut db)?;
        drop(db);
        drop(reopen(&path, &stored)?);
        publish(&stage, &active)?;
        reopen(&active.join(DB), &stored)
    }

    fn create_key(&self, active: &Path) -> Result<[u8; SECRET_SIZE], Code> {
        // 배타적 생성 전 다른 프로세스가 공개를 마쳤을 수 있다.
        if exists(active, true)? || self.keys.read()?.is_some() {
            return Err(Code::VaultIncomplete);
        }
        let mut secret = [0u8; SECRET_SIZE];
        secret[0] = 1;
        getrandom::fill(&mut secret[1..]).map_err(|_| Code::KeyStoreUnavailable)?;
        self.keys.write(&secret)?;
        Ok(secret)
    }
}

fn io_error(error: io::Error) -> Code {
    match error.kind() {
        io::ErrorKind::PermissionDenied => Code::VaultAccessDenied,
        _ => Code::VaultIoFailed,
    }
}

fn db_error(error: rusqlite::Error) -> Code {
    match error.sqlite_error_code() {
        Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt) => Code::VaultDecryptFailed,
        Some(ErrorCode::PermissionDenied | ErrorCode::ReadOnly) => Code::VaultAccessDenied,
        _ => Code::VaultIoFailed,
    }
}

fn exists(path: &Path, directory: bool) -> Result<bool, Code> {
    match fs::symlink_metadata(path) {
        Ok(meta) if (directory && meta.is_dir()) || (!directory && meta.is_file()) => Ok(true),
        Ok(_) => Err(Code::VaultIncomplete),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(io_error(e)),
    }
}

#[cfg(target_os = "macos")]
fn publish(stage: &Path, active: &Path) -> Result<(), Code> {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};
    let c_path =
        |path: &Path| CString::new(path.as_os_str().as_bytes()).map_err(|_| Code::VaultIoFailed);
    let from = c_path(stage)?;
    let to = c_path(active)?;
    fs::File::open(stage)
        .and_then(|f| f.sync_all())
        .map_err(io_error)?;
    // SAFETY: NUL 종료 경로는 호출 동안 유효하다. 빈 기존 디렉터리도 교체하지 않는다.
    if unsafe { libc::renamex_np(from.as_ptr(), to.as_ptr(), libc::RENAME_EXCL) } != 0 {
        return Err(publish_error(active));
    }
    fs::File::open(active.parent().ok_or(Code::VaultIoFailed)?)
        .and_then(|f| f.sync_all())
        .map_err(io_error)
}

#[cfg(target_os = "windows")]
fn publish(stage: &Path, active: &Path) -> Result<(), Code> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::MoveFileW;

    let wide = |path: &Path| {
        path.as_os_str()
            .encode_wide()
            .chain([0])
            .collect::<Vec<_>>()
    };
    let from = wide(stage);
    let to = wide(active);
    // SAFETY: 두 경로는 호출 동안 유효한 NUL 종료 UTF-16 버퍼다.
    // MoveFileW는 공개 시점에 대상이 이미 있으면 교체하지 않고 실패한다.
    if unsafe { MoveFileW(from.as_ptr(), to.as_ptr()) } == 0 {
        return Err(publish_error(active));
    }
    Ok(())
}

fn publish_error(active: &Path) -> Code {
    let error = io::Error::last_os_error();
    if error.kind() == io::ErrorKind::AlreadyExists || active.symlink_metadata().is_ok() {
        Code::VaultIncomplete
    } else {
        io_error(error)
    }
}

#[test]
fn publish_preserves_existing_directory_and_stage() {
    let root = tempfile::tempdir().unwrap();
    let stage = root.path().join(STAGING);
    let active = root.path().join(ID);
    fs::create_dir(&stage).unwrap();
    fs::write(stage.join(DB), b"staged").unwrap();
    fs::create_dir(&active).unwrap();

    assert_eq!(publish(&stage, &active), Err(Code::VaultIncomplete));
    assert!(active.read_dir().unwrap().next().is_none());
    fs::write(active.join(DB), b"original").unwrap();
    assert_eq!(publish(&stage, &active), Err(Code::VaultIncomplete));
    assert_eq!(fs::read(active.join(DB)).unwrap(), b"original");
    assert_eq!(fs::read(stage.join(DB)).unwrap(), b"staged");
}

fn encrypted(path: &Path, secret: &[u8], create: bool) -> Result<Connection, Code> {
    if secret.len() != SECRET_SIZE || secret[0] != 1 {
        return Err(Code::VaultDecryptFailed);
    }
    let mut flags = OpenFlags::SQLITE_OPEN_READ_WRITE;
    if create {
        flags |= OpenFlags::SQLITE_OPEN_CREATE;
    } else {
        fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .map_err(io_error)?;
    }
    let db = Connection::open_with_flags(path, flags).map_err(db_error)?;
    // 버전 다음의 DB 키만 사용한다. 뒤쪽 32바이트는 관리 파일 전용이다.
    // SQL 문자열에 비밀값을 넣지 않고 SQLCipher 키 API에 직접 전달한다.
    use std::fmt::Write;
    let mut key = String::with_capacity(2 * KEY_LENGTH);
    for byte in &secret[1..=KEY_LENGTH] {
        write!(key, "{byte:02x}").expect("String write");
    }
    db.key(Some(rusqlite::MAIN_DB), key, false)
        .map_err(db_error)?;
    let cipher: String = db
        .query_row("PRAGMA cipher_version", [], |r| r.get(0))
        .map_err(|_| Code::SchemaUnsupported)?;
    if !cipher.starts_with("4.") {
        return Err(Code::SchemaUnsupported);
    }
    Ok(db)
}

fn configure(db: &Connection) -> Result<(), Code> {
    let mode: String = db
        .query_row("PRAGMA journal_mode=DELETE", [], |r| r.get(0))
        .map_err(db_error)?;
    if !mode.eq_ignore_ascii_case("delete") {
        return Err(Code::SchemaUnsupported);
    }
    db.execute_batch("PRAGMA temp_store=MEMORY; PRAGMA synchronous=EXTRA; PRAGMA foreign_keys=ON;")
        .map_err(db_error)
}

fn create_schema(db: &mut Connection) -> Result<(), Code> {
    configure(db)?;
    let tx = db.transaction().map_err(db_error)?;
    tx.execute_batch(
        "CREATE TABLE records(
        id TEXT PRIMARY KEY NOT NULL,
        record_date TEXT NOT NULL,
        created_at TEXT NOT NULL,
        body TEXT NOT NULL
    ) STRICT;",
    )
    .map_err(|_| Code::MigrationFailed)?;
    tx.pragma_update(None, "application_id", APPLICATION_ID)
        .map_err(|_| Code::MigrationFailed)?;
    tx.pragma_update(None, "user_version", VERSION)
        .map_err(|_| Code::MigrationFailed)?;
    tx.commit().map_err(|_| Code::MigrationFailed)
}

fn reopen(path: &Path, secret: &[u8]) -> Result<Connection, Code> {
    let db = encrypted(path, secret, false)?;
    let app: i32 = db
        .query_row("PRAGMA application_id", [], |r| r.get(0))
        .map_err(db_error)?;
    let version: i32 = db
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .map_err(db_error)?;
    if app != APPLICATION_ID || version != VERSION {
        return Err(Code::SchemaUnsupported);
    }
    db.prepare("SELECT id, record_date, created_at, body FROM records LIMIT 1")
        .map_err(|_| Code::SchemaUnsupported)?;
    configure(&db)?;
    Ok(db)
}

#[test]
fn failed_version_write_rolls_back_schema_and_product_id() {
    use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join(DB);
    let mut secret = [0; SECRET_SIZE];
    secret[0] = 1;
    getrandom::fill(&mut secret[1..]).unwrap();
    let mut db = encrypted(&path, &secret, true).unwrap();
    db.authorizer(Some(|ctx: AuthContext<'_>| match ctx.action {
        AuthAction::Pragma {
            pragma_name: "user_version",
            pragma_value: Some(_),
        } => Authorization::Deny,
        _ => Authorization::Allow,
    }))
    .unwrap();
    assert_eq!(create_schema(&mut db), Err(Code::MigrationFailed));
    drop(db);
    let db = encrypted(&path, &secret, false).unwrap();
    for sql in [
        "PRAGMA application_id",
        "PRAGMA user_version",
        "SELECT count(*) FROM sqlite_schema WHERE name='records'",
    ] {
        assert_eq!(db.query_row(sql, [], |r| r.get::<_, i32>(0)).unwrap(), 0);
    }
}
