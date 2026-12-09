use std::{io, path::Path};

use rusqlite::{params, Connection, ErrorCode, OpenFlags};

use crate::{verify, verify_step, Result};

pub(crate) const TEST_KEY: &str = "haru-spike-synthetic-db-key";
const BODY: &str = "합성 일기";

pub(crate) fn open_encrypted(path: &Path, key: &str) -> Result<Connection> {
    let connection = Connection::open(path)?;
    connection.pragma_update(None, "key", key)?;
    Ok(connection)
}

pub(crate) fn seed_diary(path: &Path, key: &str) -> Result<String> {
    let connection = open_encrypted(path, key)?;
    let version: String = connection.query_row("PRAGMA cipher_version", [], |row| row.get(0))?;
    if version.is_empty() {
        return Err(io::Error::other("SQLCipher 버전을 확인할 수 없습니다.").into());
    }
    connection.execute_batch("CREATE TABLE diary (id INTEGER PRIMARY KEY, body TEXT NOT NULL);")?;
    connection.execute("INSERT INTO diary VALUES (1, ?1)", [BODY])?;
    Ok(version)
}

pub(crate) fn read_diary_with_key(path: &Path, key: &str) -> Result<bool> {
    let connection = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    connection.pragma_update(None, "key", key)?;
    let body: String =
        connection.query_row("SELECT body FROM diary WHERE id = 1", [], |row| row.get(0))?;
    Ok(body == BODY)
}

/// 지정한 실험용 경로에 암호화 DB를 만들고 실제 연결의 SQLCipher 버전을 반환한다.
pub fn prepare(path: &Path) -> Result<String> {
    seed_diary(path, TEST_KEY)
}

/// 앱을 다시 실행한 뒤 기존 DB를 정상 키로 읽고 키가 없거나 틀리면 거부하는지 확인한다.
pub fn verify_reopened(path: &Path) -> Result {
    verify_reopened_with_report(path, &mut |_| {})
}

pub fn verify_reopened_with_report(path: &Path, report: &mut impl FnMut(&str)) -> Result {
    verify_committed(path)?;
    report("재실행 후 정상 키로 기록 조회");
    for (key, label) in [
        (None, "키 없는 DB 조회 거부"),
        (Some("different-synthetic-key"), "틀린 키로 DB 조회 거부"),
    ] {
        let connection = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        if let Some(key) = key {
            connection.pragma_update(None, "key", key)?;
        }
        // 연결 생성만으로는 복호화 여부를 알 수 없으므로 실제 페이지를 읽는다.
        let read = connection.query_row("SELECT body FROM diary WHERE id = 1", [], |row| {
            row.get::<_, String>(0)
        });
        verify_step(
            report,
            label,
            matches!(read, Err(error) if error.sqlite_error_code() == Some(ErrorCode::NotADatabase)),
        )?;
    }
    Ok(())
}

/// 새 연결에서 마지막으로 커밋한 합성 일기의 본문을 확인한다.
pub fn verify_committed(path: &Path) -> Result {
    verify(
        "마지막으로 커밋한 일기 본문을 다시 읽을 수 있어야 합니다.",
        read_diary_with_key(path, TEST_KEY)?,
    )
}

/// 변경 직후 제약 위반을 일으킨다. 이후 verify_committed로 기존 기록의 보존을 확인한다.
pub fn simulate_failed_save(path: &Path) -> Result {
    let mut connection = open_encrypted(path, TEST_KEY)?;
    let transaction = connection.transaction()?;
    transaction.execute("UPDATE diary SET body = ?1 WHERE id = 1", ["커밋 전 변경"])?;
    let failure = transaction.execute("INSERT INTO diary VALUES (1, ?1)", params!["중복 기록"]);
    // 오류가 난 저장 흐름을 재현하기 위해 이 트랜잭션을 커밋하지 않는다.
    verify(
        "변경 직후 발생한 중복 키 오류를 확인할 수 있어야 합니다.",
        matches!(failure, Err(error) if error.sqlite_error_code() == Some(ErrorCode::ConstraintViolation)),
    )
}
