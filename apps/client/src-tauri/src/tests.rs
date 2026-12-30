//! 실제 명령 라우팅과 SQLCipher를 사용한다. 기본 시험에서 OS 키만 격리한다.
use super::*;
use keys::KeyStore;
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use tauri::{
    ipc::CallbackFn,
    test::{self, MockRuntime},
    webview::InvokeRequest,
    WebviewWindow,
};
use tempfile::TempDir;

// Tauri의 TaskDialogIndirect를 로드하려면 테스트 실행 파일에도 Common Controls v6 매니페스트가 필요하다.
#[cfg(all(target_os = "windows", target_env = "msvc"))]
#[link(name = "resource")]
unsafe extern "C" {}

const A: &str = "d9ed85fb-9307-4a2f-bd64-407850ade97a";
const B: &str = "d9ed85fb-9307-4a2f-bd64-407850ade97b";
const BODY: &str = "  합성 일기 & '따옴표' 📝\r\n다음 줄\n ";
const DATE: &str = "2024-02-29";
const CREATED: &str = "2024-03-01T01:00:00.000Z";

struct TestKeys(PathBuf);
impl KeyStore for TestKeys {
    fn read(&self) -> Result<Option<Vec<u8>>, Code> {
        match fs::read(&self.0) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(_) => Err(Code::KeyStoreUnavailable),
        }
    }

    fn write(&self, secret: &[u8]) -> Result<(), Code> {
        use std::io::Write;
        fs::File::create_new(&self.0)
            .unwrap()
            .write_all(secret)
            .unwrap();
        Ok(())
    }
}

fn args(id: &str) -> Value {
    json!({"request":{"recordId":id,"recordDate":DATE,"createdAt":CREATED,
        "operation":"completeDraft","body":BODY}})
}

fn detail(id: &str) -> Value {
    json!({"status":"found","record":{"recordId":id,"recordDate":DATE,
        "createdAt":CREATED,"body":BODY,"fileIds":[]}})
}

fn ready(state: &str) -> Value {
    json!({"status":"ready","vaultId":"default","contentState":state})
}

fn failure(code: &str) -> Value {
    json!({"status":"error","code":code})
}

struct Client {
    _app: tauri::App<MockRuntime>,
    webview: WebviewWindow<MockRuntime>,
}

impl Drop for Client {
    fn drop(&mut self) {
        // MockRuntime에 앱 상태가 남아도 Windows에서 DB 이동과 임시 폴더 정리가 가능해야 한다.
        self.webview.state::<Vault>().close_for_test();
    }
}

impl Client {
    fn isolated(root: &Path) -> Self {
        Self::new(root, TestKeys(root.join("test-key")))
    }

    fn new(root: &Path, keys: impl KeyStore + 'static) -> Self {
        let mut context = test::mock_context(test::noop_assets());
        context.config_mut().identifier = "org.harustory.test.ipc".into();
        context.config_mut().app.app_directories_override =
            Some(serde_json::from_value(json!({"localData":root.join("data")})).unwrap());
        let app = commands(test::mock_builder())
            .manage(Vault::new(keys))
            .build(context)
            .unwrap();
        let webview = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .unwrap();
        Self { _app: app, webview }
    }

    fn invoke(&self, cmd: &str, body: Value) -> Value {
        test::get_ipc_response(
            &self.webview,
            InvokeRequest {
                cmd: cmd.into(),
                callback: CallbackFn(0),
                error: CallbackFn(1),
                url: if cfg!(target_os = "windows") {
                    "http://tauri.localhost"
                } else {
                    "tauri://localhost"
                }
                .parse()
                .unwrap(),
                body: InvokeBody::Json(body),
                headers: Default::default(),
                invoke_key: test::INVOKE_KEY.into(),
            },
        )
        .expect("업무 오류도 정상 IPC 응답이어야 한다")
        .deserialize()
        .unwrap()
    }

    fn initialize(&self) -> Value {
        self.invoke("initialize_vault", json!({}))
    }
    fn list(&self) -> Value {
        self.invoke("list_records", json!({}))
    }
    fn get(&self, id: &str) -> Value {
        self.invoke("get_record", json!({"recordId":id}))
    }
    fn save(&self, id: &str) -> Value {
        self.invoke("save_record", args(id))
    }

    fn sql(&self, sql: &str) {
        let reply = self.webview.state::<Vault>().with_db(|db| {
            db.execute_batch(sql).unwrap();
            Ok(Reply::NotFound)
        });
        assert!(matches!(reply, Reply::NotFound));
    }
}

#[test]
fn ipc_contract_and_duplicate_completions() {
    let root = TempDir::new().unwrap();
    let c = Client::isolated(root.path());
    for result in [c.save(A), c.list(), c.get(A)] {
        assert_eq!(result, failure("VAULT_NOT_READY"));
    }
    assert_eq!(c.initialize(), ready("empty"));
    assert_eq!(c.list(), json!({"status":"listed","records":[]}));
    assert_eq!(c.get(A), json!({"status":"notFound"}));
    assert_eq!(c.get("bad"), failure("INVALID_RECORD"));
    for value in [
        json!({}),
        args(A)["request"].clone(),
        json!({"request":{"body":null}}),
    ] {
        assert_eq!(c.invoke("save_record", value), failure("INVALID_RECORD"));
    }
    let saved = json!({"status":"saved","recordId":A});
    assert_eq!(c.save(A), saved);
    assert_eq!(c.save(A), saved);
    let mut equivalent = args(A);
    equivalent["request"]["createdAt"] = json!("2024-03-01T01:00:00Z");
    assert_eq!(c.invoke("save_record", equivalent), saved);
    assert_eq!(c.initialize(), ready("hasRecords"));
    for (field, changed) in [
        ("body", "다른 내용"),
        ("recordDate", "2024-02-28"),
        ("createdAt", "2024-03-01T01:00:00.001Z"),
        ("operation", "updateRecord"),
        ("body", ""),
    ] {
        let mut value = args(A);
        value["request"][field] = json!(changed);
        assert_eq!(c.invoke("save_record", value), failure("INVALID_RECORD"));
    }
    assert_eq!(
        c.list(),
        json!({"status":"listed","records":[{"recordId":A,
        "recordDate":DATE,"createdAt":CREATED,"preview":"  합성 일기 & '따옴표' 📝"}]})
    );
    let mut other = args(B);
    other["request"]["body"] = json!("\n둘째 줄");
    assert_eq!(
        c.invoke("save_record", other),
        json!({"status":"saved","recordId":B})
    );
    let list = c.list();
    let rows = list["records"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert!(rows
        .iter()
        .any(|r| r["recordId"] == B && r["preview"] == ""));
    assert_eq!(c.get(A), detail(A));
}

#[test]
fn write_rollback_and_failed_reads_preserve_committed_records() {
    let root = TempDir::new().unwrap();
    let c = Client::isolated(root.path());
    assert_eq!(c.initialize(), ready("empty"));
    assert_eq!(c.save(A)["status"], "saved");
    c.sql(
        "CREATE TEMP TRIGGER fail_insert AFTER INSERT ON records
           BEGIN SELECT RAISE(ABORT, 'injected'); END;",
    );
    assert_eq!(c.save(B), failure("RECORD_WRITE_FAILED"));
    assert_eq!(c.get(B), json!({"status":"notFound"}));
    assert_eq!(c.get(A), detail(A));
    c.sql("DROP TRIGGER fail_insert;");
    // 실제 COMMIT도 거부해 롤백이 확인된 경우와 커밋 직후 읽기 실패를 구분한다.
    c.webview.state::<Vault>().with_db(|db| {
        db.commit_hook(Some(|| true)).unwrap();
        Ok(Reply::NotFound)
    });
    assert_eq!(c.save(B), failure("RECORD_WRITE_FAILED"));
    assert_eq!(c.get(B), json!({"status":"notFound"}));
    assert_eq!(c.get(A), detail(A));
    c.webview.state::<Vault>().with_db(|db| {
        db.commit_hook(None::<fn() -> bool>).unwrap();
        Ok(Reply::NotFound)
    });
    assert_eq!(c.save(B)["status"], "saved");
    c.sql("CREATE TEMP VIEW records AS SELECT * FROM no_such_table;");
    assert_eq!(c.get(A), failure("RECORD_READ_FAILED"));
    assert_eq!(c.list(), failure("RECORD_READ_FAILED"));
    c.sql("DROP VIEW temp.records;");
    assert_eq!(c.get(A), detail(A));
    assert_eq!(c.get(B), detail(B));
}

#[test]
fn unreadable_commit_is_unknown_until_id_lookup() {
    let root = TempDir::new().unwrap();
    let c = Client::isolated(root.path());
    assert_eq!(c.initialize(), ready("empty"));
    use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
    // 커밋은 허용하고 직후의 SELECT만 차단한다. 재조회 전에 저장 행은 건드리지 않는다.
    let vault = c.webview.state::<Vault>();
    vault.with_db(|db| {
        db.authorizer(Some(|ctx: AuthContext<'_>| match ctx.action {
            AuthAction::Select => Authorization::Deny,
            _ => Authorization::Allow,
        }))
        .unwrap();
        Ok(Reply::NotFound)
    });
    assert_eq!(c.save(A), failure("SAVE_OUTCOME_UNKNOWN"));
    assert_eq!(c.get(A), failure("RECORD_READ_FAILED"));
    vault.with_db(|db| {
        db.authorizer(None::<fn(AuthContext<'_>) -> Authorization>)
            .unwrap();
        Ok(Reply::NotFound)
    });
    assert_eq!(c.get(A), detail(A));
    assert_eq!(c.list()["records"].as_array().unwrap().len(), 1);
}

#[test]
fn incomplete_or_missing_files_are_never_recreated() {
    let root = TempDir::new().unwrap();
    let data = root.path().join("data/vaults");
    let pending = data.join(".default.initializing");
    fs::create_dir_all(&pending).unwrap();
    let c = Client::isolated(root.path());
    assert_eq!(c.initialize(), failure("VAULT_INCOMPLETE"));
    assert!(!root.path().join("test-key").exists());
    fs::remove_dir(&pending).unwrap();
    assert_eq!(c.initialize(), ready("empty"));
    assert_eq!(c.save(A)["status"], "saved");
    drop(c);
    for item in ["diary.sqlite3", "files"] {
        let path = data.join("default").join(item);
        let backup = root.path().join("held");
        fs::rename(&path, &backup).unwrap();
        let c = Client::isolated(root.path());
        assert_eq!(c.initialize(), failure("VAULT_FILES_MISSING"));
        assert!(!path.exists());
        fs::rename(&backup, &path).unwrap();
        assert_eq!(c.initialize(), ready("hasRecords"));
        assert_eq!(c.get(A), detail(A));
    }
}

#[cfg(target_os = "windows")]
#[test]
fn locked_database_preserves_records_and_allows_retry() {
    use std::os::windows::fs::OpenOptionsExt;

    let root = tempfile::Builder::new()
        .prefix("하루 이야기 ")
        .tempdir()
        .unwrap();
    assert!(child(root.path(), "create").success());
    let db = root.path().join("data/vaults/default/diary.sqlite3");
    let before = fs::read(&db).unwrap();
    let key = TestKeys(root.path().join("test-key"));
    let original_key = key.read().unwrap().unwrap();

    // 다른 프로세스가 공유를 허용하지 않은 파일을 열어 둔 상태를 재현한다.
    let held = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&db)
        .unwrap();
    let c = Client::isolated(root.path());
    assert_eq!(c.initialize(), failure("VAULT_IO_FAILED"));
    assert_eq!(c.get(A), failure("VAULT_NOT_READY"));
    drop(held);

    assert!(fs::read(&db).unwrap() == before);
    assert!(key.read().unwrap() == Some(original_key));
    assert_eq!(c.initialize(), ready("hasRecords"));
    assert_eq!(c.get(A), detail(A));
}

struct Blocked(Code);
impl KeyStore for Blocked {
    fn read(&self) -> Result<Option<Vec<u8>>, Code> {
        Err(self.0)
    }
    fn write(&self, _: &[u8]) -> Result<(), Code> {
        panic!("기존 자격 증명 변경 시도")
    }
}

#[test]
fn key_failures_preserve_ciphertext_and_original_content() {
    let root = TempDir::new().unwrap();
    let c = Client::isolated(root.path());
    assert_eq!(c.initialize(), ready("empty"));
    assert_eq!(c.save(A)["status"], "saved");
    drop(c);
    let db = root.path().join("data/vaults/default/diary.sqlite3");
    let bytes = fs::read(&db).unwrap();
    for (code, wire) in [
        (Code::KeyAccessDenied, "KEY_ACCESS_DENIED"),
        (Code::KeyStoreUnavailable, "KEY_STORE_UNAVAILABLE"),
    ] {
        let c = Client::new(root.path(), Blocked(code));
        assert_eq!(c.initialize(), failure(wire));
        assert!(fs::read(&db).unwrap() == bytes);
    }
    let key = root.path().join("test-key");
    let mut secret = fs::read(&key).unwrap();
    fs::remove_file(&key).unwrap();
    let c = Client::isolated(root.path());
    assert_eq!(c.initialize(), failure("KEY_MISSING"));
    assert!(!key.exists());
    assert_eq!(c.list(), failure("VAULT_NOT_READY"));
    fs::write(&key, [1]).unwrap();
    assert_eq!(c.initialize(), failure("VAULT_DECRYPT_FAILED"));
    secret[1] ^= 1;
    fs::write(&key, &secret).unwrap();
    assert_eq!(c.initialize(), failure("VAULT_DECRYPT_FAILED"));
    assert!(fs::read(&db).unwrap() == bytes);
    secret[1] ^= 1;
    fs::write(&key, secret).unwrap();
    assert_eq!(c.initialize(), ready("hasRecords"));
    assert_eq!(c.get(A), detail(A));
}

#[test]
fn unsupported_schema_is_not_changed() {
    for pragma in [
        "PRAGMA user_version=0",
        "PRAGMA user_version=2",
        "PRAGMA application_id=0",
    ] {
        let root = TempDir::new().unwrap();
        let c = Client::isolated(root.path());
        assert_eq!(c.initialize(), ready("empty"));
        assert_eq!(c.save(A)["status"], "saved");
        c.sql(pragma);
        drop(c);
        let db = root.path().join("data/vaults/default/diary.sqlite3");
        let before = fs::read(&db).unwrap();
        assert_eq!(
            Client::isolated(root.path()).initialize(),
            failure("SCHEMA_UNSUPPORTED")
        );
        assert!(fs::read(db).unwrap() == before);
    }
}

fn child(root: &Path, phase: &str) -> std::process::ExitStatus {
    Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "tests::vault_process", "--ignored"])
        .env("HARU_TEST_ROOT", root)
        .env("HARU_TEST_PHASE", phase)
        .status()
        .unwrap()
}

struct InterruptedKeys {
    keys: TestKeys,
    after_write: bool,
}
impl KeyStore for InterruptedKeys {
    fn read(&self) -> Result<Option<Vec<u8>>, Code> {
        self.keys.read()
    }
    fn write(&self, secret: &[u8]) -> Result<(), Code> {
        if self.after_write {
            self.keys.write(secret)?;
        }
        std::process::exit(43)
    }
}

#[test]
fn interrupted_initialization_preserves_stage_and_key() {
    for phase in ["before-key", "after-key"] {
        let root = TempDir::new().unwrap();
        assert_eq!(child(root.path(), phase).code(), Some(43));
        let key = TestKeys(root.path().join("test-key"));
        let before = key.read().unwrap();
        assert_eq!(before.is_some(), phase == "after-key");
        let c = Client::isolated(root.path());
        assert_eq!(c.initialize(), failure("VAULT_INCOMPLETE"));
        assert!(before == key.read().unwrap());
        assert!(root
            .path()
            .join("data/vaults/.default.initializing")
            .is_dir());
        assert!(!root.path().join("data/vaults/default").exists());
    }
}

#[test]
#[ignore = "부모 시험이 분리된 임시 경로와 단계로 실행"]
fn vault_process() {
    let Some(root) = std::env::var_os("HARU_TEST_ROOT") else {
        return;
    };
    let root = PathBuf::from(root);
    let phase = std::env::var("HARU_TEST_PHASE").unwrap();
    if matches!(phase.as_str(), "before-key" | "after-key") {
        let c = Client::new(
            &root,
            InterruptedKeys {
                keys: TestKeys(root.join("test-key")),
                after_write: phase == "after-key",
            },
        );
        c.initialize();
        panic!("키 저장 단계에서 종료되지 않음");
    }
    let c = Client::isolated(&root);
    if phase == "create" {
        assert_eq!(c.initialize(), ready("empty"));
        assert_eq!(c.save(A), json!({"status":"saved","recordId":A}));
        return;
    }
    assert_eq!(c.initialize(), ready("hasRecords"));
    assert_eq!(c.get(A), detail(A));
    match phase.as_str() {
        "reopen" => {
            assert_eq!(
                c.list(),
                json!({"status":"listed","records":[{"recordId":A,
                "recordDate":DATE,"createdAt":CREATED,"preview":"  합성 일기 & '따옴표' 📝"}]})
            );
            assert_eq!(c.get(B), json!({"status":"notFound"}));
        }
        "before" => {
            c.webview.state::<Vault>().with_db(|db| {
                db.execute_batch("PRAGMA cache_size=1; BEGIN IMMEDIATE;").unwrap();
                db.execute("INSERT INTO records SELECT ?1,record_date,created_at,body FROM records WHERE id=?2", [B,A]).unwrap();
                std::process::exit(41)
            });
        }
        "after" => {
            c.webview.state::<Vault>().with_db(|db| {
                let draft: CompleteDraft =
                    serde_json::from_value(args(B)["request"].clone()).unwrap();
                records::save(db, &draft).unwrap();
                std::process::exit(42)
            });
        }
        _ => panic!("알 수 없는 시험 단계"),
    }
}

#[test]
fn restart_and_interrupted_writes_use_encrypted_storage() {
    let root = TempDir::new().unwrap();
    let root = root.path();
    assert!(child(root, "create").success());
    let dir = root.join("data/vaults/default");
    let db = rusqlite::Connection::open_with_flags(
        dir.join("diary.sqlite3"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    let version: String = db
        .query_row("PRAGMA cipher_version", [], |r| r.get(0))
        .unwrap();
    assert!(version.starts_with("4."));
    let result = db.query_row("SELECT body FROM records", [], |r| r.get::<_, String>(0));
    assert_eq!(
        result.unwrap_err().sqlite_error_code(),
        Some(rusqlite::ErrorCode::NotADatabase)
    );
    drop(db);
    assert!(child(root, "reopen").success());
    assert_eq!(child(root, "before").code(), Some(41));
    assert!(dir.join("diary.sqlite3-journal").exists());
    for file in fs::read_dir(&dir).unwrap() {
        let path = file.unwrap().path();
        if path.is_file() {
            let bytes = fs::read(path).unwrap();
            for marker in [A, B, DATE, CREATED, "합성 일기", "SQLite format 3"] {
                assert!(!bytes.windows(marker.len()).any(|w| w == marker.as_bytes()));
            }
        }
    }
    assert!(child(root, "reopen").success());
    assert_eq!(child(root, "after").code(), Some(42));
    let c = Client::isolated(root);
    assert_eq!(c.initialize(), ready("hasRecords"));
    assert_eq!(c.get(B), detail(B));
    assert_eq!(c.save(B)["status"], "saved");
    assert_eq!(c.list()["records"].as_array().unwrap().len(), 2);
}

#[test]
#[ignore = "실제 OS 보안 저장소에 실행별 시험 항목 생성 및 삭제"]
fn system_key_restart() {
    const PREFIX: &str = "org.harustory.test.";
    if let Ok(suffix) = std::env::var("HARU_TEST_KEY_ID") {
        assert_eq!(
            uuid::Uuid::parse_str(&suffix).unwrap().simple().to_string(),
            suffix
        );
        let root = PathBuf::from(std::env::var_os("HARU_TEST_ROOT").unwrap());
        let c = Client::new(&root, keys::SystemKeys(format!("{PREFIX}{suffix}")));
        assert_eq!(c.initialize(), ready("empty"));
        assert_eq!(c.save(A)["status"], "saved");
        return;
    }
    let root = TempDir::new().unwrap();
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).unwrap();
    let suffix = uuid::Uuid::from_bytes(bytes).simple().to_string();
    let id = format!("{PREFIX}{suffix}");
    let store = keys::SystemKeys(id.clone());
    assert!(store.read().unwrap().is_none());
    let status = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "tests::system_key_restart", "--ignored"])
        .env("HARU_TEST_ROOT", root.path())
        .env("HARU_TEST_KEY_ID", suffix)
        .status()
        .unwrap();
    let response = if status.success() {
        let c = Client::new(root.path(), keys::SystemKeys(id));
        Some((c.initialize(), c.get(A)))
    } else {
        None
    };
    if store.read().unwrap().is_some() {
        store.delete_test_key();
        assert!(store.read().unwrap().is_none());
    }
    assert_eq!(response, Some((ready("hasRecords"), detail(A))));
}

#[test]
fn failed_key_creation_allows_retry_without_overwriting_traces() {
    struct Denied;
    impl KeyStore for Denied {
        fn read(&self) -> Result<Option<Vec<u8>>, Code> {
            Ok(None)
        }
        fn write(&self, _: &[u8]) -> Result<(), Code> {
            Err(Code::KeyAccessDenied)
        }
    }
    let root = TempDir::new().unwrap();
    let c = Client::new(root.path(), Denied);
    assert_eq!(c.initialize(), failure("KEY_ACCESS_DENIED"));
    assert_eq!(c.initialize(), failure("KEY_ACCESS_DENIED"));
    let c = Client::isolated(root.path());
    let key = root.path().join("test-key");
    fs::write(&key, [1; 65]).unwrap();
    assert_eq!(c.initialize(), failure("VAULT_INCOMPLETE"));
    assert!(fs::read(&key).unwrap() == [1; 65]);
    fs::remove_file(&key).unwrap();
    assert_eq!(c.initialize(), ready("empty"));
}

#[test]
fn damaged_ciphertext_is_not_replaced() {
    let root = TempDir::new().unwrap();
    let c = Client::isolated(root.path());
    assert_eq!(c.initialize(), ready("empty"));
    assert_eq!(c.save(A)["status"], "saved");
    drop(c);
    let path = root.path().join("data/vaults/default/diary.sqlite3");
    let mut bytes = fs::read(&path).unwrap();
    bytes[64] ^= 1;
    fs::write(&path, &bytes).unwrap();
    let c = Client::isolated(root.path());
    assert_eq!(c.initialize(), failure("VAULT_DECRYPT_FAILED"));
    assert!(fs::read(&path).unwrap() == bytes);
    assert_eq!(c.get(A), failure("VAULT_NOT_READY"));
}
