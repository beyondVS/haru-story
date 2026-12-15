//! S01의 암호화 DB 준비, 재실행 후 조회, 쓰기 실패 복구를 검증한다.
//!
//! [`prepare`]로 만든 DB를 앱 또는 프로세스 재실행 후 [`verify_reopened`]에 넘긴다.
//! 쓰기 실패 복구는 [`simulate_failed_save`] 다음에 [`verify_committed`]로 확인한다.

use std::{io, path::Path};

use rusqlite::{params, Connection, ErrorCode, OpenFlags};

use crate::{verify, verify_step, Result};

pub(crate) const TEST_KEY: &str = "haru-spike-synthetic-db-key";
const BODY: &str = "합성 일기";

/// 지정한 DB 파일을 열고, 이 연결에서 테이블을 읽거나 쓰기 전에 키를 설정한다.
///
/// `Connection::open`은 경로에 파일이 없으면 DB를 만들 수 있다. 기존 파일을
/// 검증할 때는 [`read_diary_with_key`]처럼 읽기 전용 연결을 사용한다.
pub(crate) fn open_encrypted(path: &Path, key: &str) -> Result<Connection> {
    let connection = Connection::open(path)?;
    connection.pragma_update(None, "key", key)?;
    Ok(connection)
}

/// SQLCipher가 실제로 연결됐는지 버전으로 확인한 뒤 비교에 사용할 합성 일기를 저장한다.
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

/// 읽기 전용 연결에서 합성 일기 본문을 비교하며, SQL 실패는 호출자에게 전달한다.
pub(crate) fn read_diary_with_key(path: &Path, key: &str) -> Result<bool> {
    let connection = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    connection.pragma_update(None, "key", key)?;
    let body: String =
        connection.query_row("SELECT body FROM diary WHERE id = 1", [], |row| row.get(0))?;
    Ok(body == BODY)
}

/// 지정한 실험용 경로에 암호화 DB를 만들고 실제 연결의 SQLCipher 버전을 반환한다.
///
/// 기존 DB와 겹치지 않는 경로를 전달해야 한다. DB 파일은 재실행 검증을 위해
/// 호출자가 보관하고 실험이 끝나면 정리한다.
pub fn prepare(path: &Path) -> Result<String> {
    seed_diary(path, TEST_KEY)
}

/// 앱을 다시 실행한 뒤 기존 DB를 정상 키로 읽고 키가 없거나 틀리면 거부하는지 확인한다.
///
/// [`prepare`]에서 사용한 경로를 전달한다. 모든 조회는 읽기 전용 연결에서 수행한다.
pub fn verify_reopened(path: &Path) -> Result {
    verify_reopened_with_report(path, &mut |_| {})
}

/// 재실행과 키 오류 검증을 수행하고 통과한 항목을 호출자에게 전달한다.
///
/// [`verify_reopened`]와 같은 검증을 수행한다. 키가 없거나 틀린 경우에는 실제
/// 조회가 의도대로 거부된 뒤에만 `report`를 호출한다.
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

/// 변경 직후 제약 위반을 일으키고 커밋하지 않은 트랜잭션을 롤백한다.
///
/// 기대한 제약 위반을 확인하면 성공을 반환한다. 기존 기록의 보존 여부는
/// 이 호출이 끝난 뒤 [`verify_committed`]로 별도 연결에서 확인한다.
pub fn simulate_failed_save(path: &Path) -> Result {
    let mut connection = open_encrypted(path, TEST_KEY)?;
    let transaction = connection.transaction()?;
    transaction.execute("UPDATE diary SET body = ?1 WHERE id = 1", ["커밋 전 변경"])?;
    let failure = transaction.execute("INSERT INTO diary VALUES (1, ?1)", params!["중복 기록"]);
    // 커밋하지 않은 rusqlite 트랜잭션은 스코프를 벗어날 때 Drop 동작으로 롤백된다.
    verify(
        "변경 직후 발생한 중복 키 오류를 확인할 수 있어야 합니다.",
        matches!(failure, Err(error) if error.sqlite_error_code() == Some(ErrorCode::ConstraintViolation)),
    )
}
