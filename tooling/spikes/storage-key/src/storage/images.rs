//! S02의 암호화 이미지와 SQLite 참조를 함께 검증한다.
//!
//! 이미지의 바이트는 파일에, 어느 파일을 읽어야 하는지는 SQLCipher DB에 보관한다.
//! 교체 중 오류가 생기면 이 두 자료가 이전 상태로 계속 함께 사용될 수 있어야 한다.

use std::{fs, io, path::Path};

use aes_gcm::{
    aead::{Aead, AeadCore, KeyInit, OsRng},
    Aes256Gcm, Nonce,
};
use rusqlite::ErrorCode;

use crate::{storage::sqlite, verify_step, Result};

const PNG: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 4, 0,
    0, 0, 181, 28, 12, 2, 0, 0, 0, 11, 73, 68, 65, 84, 120, 218, 99, 252, 255, 31, 0, 3, 3, 2, 0,
    239, 163, 71, 91, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];
const NONCE_BYTES: usize = 12;

/// 매번 새로 생성한 nonce를 암호문 앞에 붙여 반환한다.
pub(super) fn encrypt(cipher: &Aes256Gcm, data: &[u8]) -> Result<Vec<u8>> {
    let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
    let ciphertext = cipher
        .encrypt(&nonce, data)
        .map_err(|_| io::Error::other("실험 자료 암호화에 실패했습니다."))?;
    Ok([nonce.as_slice(), ciphertext.as_slice()].concat())
}

/// 앞부분의 nonce와 나머지 암호문을 나누고, 인증에 성공한 경우에만 원본을 돌려준다.
pub(super) fn decrypt(cipher: &Aes256Gcm, stored: &[u8]) -> Result<Vec<u8>> {
    let (nonce, ciphertext) = stored
        .split_at_checked(NONCE_BYTES)
        .ok_or_else(|| io::Error::other("암호화 이미지에 nonce가 없습니다."))?;
    cipher
        .decrypt(Nonce::from_slice(nonce), ciphertext)
        .map_err(|_| io::Error::other("암호문 인증에 실패했습니다.").into())
}

/// 합성 이미지 복호화와 참조 갱신 실패 후 기존 파일 보존을 검증한다.
///
/// 실험 전용 디렉터리를 전달해야 한다. 암호화 이미지와 참조 DB는 검증이
/// 끝날 때까지 그대로 두므로 호출자가 디렉터리 전체를 정리한다.
pub fn run(workspace: &Path) -> Result {
    run_with_report(workspace, &mut |_| {})
}

/// 합성 이미지와 DB 참조를 검증하고 통과한 항목을 호출자에게 전달한다.
///
/// [`run`]과 같은 검증을 수행한다. 교체 저장 실패는 참조 변경 트랜잭션의
/// 제약 위반으로 유도하며, 롤백 후 기존 참조와 파일을 다시 읽는다.
pub fn run_with_report(workspace: &Path, report: &mut impl FnMut(&str)) -> Result {
    let index = workspace.join("images.db");
    let original_path = workspace.join("original.enc");
    let pending_path = workspace.join("replacement.pending");
    let cipher = Aes256Gcm::new(&Aes256Gcm::generate_key(&mut OsRng));

    fs::write(&original_path, encrypt(&cipher, PNG)?)?;
    {
        let mut connection = sqlite::open_encrypted(&index, sqlite::TEST_KEY)?;
        connection
            .execute_batch("CREATE TABLE image (id INTEGER PRIMARY KEY, file TEXT NOT NULL);")?;
        connection.execute("INSERT INTO image VALUES (1, 'original.enc')", [])?;
        let encrypted = fs::read(&original_path)?;
        verify_step(
            report,
            "복호화한 PNG와 원본 일치",
            decrypt(&cipher, &encrypted)? == PNG,
        )?;
        let wrong_cipher = Aes256Gcm::new(&Aes256Gcm::generate_key(&mut OsRng));
        verify_step(
            report,
            "틀린 이미지 키 거부",
            decrypt(&wrong_cipher, &encrypted).is_err(),
        )?;
        let mut tampered = encrypted;
        *tampered
            .last_mut()
            .ok_or_else(|| io::Error::other("암호문이 비어 있습니다."))? ^= 1;
        verify_step(
            report,
            "변조된 암호문 거부",
            decrypt(&cipher, &tampered).is_err(),
        )?;

        // 교체 파일을 먼저 준비하고 참조를 바꾼다. 참조 저장 실패 뒤에도 기존 조합을 읽어야 한다.
        fs::write(&pending_path, encrypt(&cipher, PNG)?)?;
        let transaction = connection.transaction()?;
        transaction.execute(
            "UPDATE image SET file = 'replacement.pending' WHERE id = 1",
            [],
        )?;
        let failure =
            transaction.execute("INSERT INTO image VALUES (1, 'replacement.pending')", []);
        verify_step(
            report,
            "교체 이미지 준비 후 참조 갱신 오류 확인",
            matches!(failure, Err(error) if error.sqlite_error_code() == Some(ErrorCode::ConstraintViolation)),
        )?;
    }

    let connection = sqlite::open_encrypted(&index, sqlite::TEST_KEY)?;
    let reference: String =
        connection.query_row("SELECT file FROM image WHERE id = 1", [], |row| row.get(0))?;
    verify_step(
        report,
        "DB를 다시 열어 기존 이미지 참조가 유지됐음을 확인",
        reference == "original.enc",
    )?;
    verify_step(
        report,
        "교체 실패 후 기존 이미지 조회",
        decrypt(&cipher, &fs::read(workspace.join(reference))?)? == PNG,
    )
}
