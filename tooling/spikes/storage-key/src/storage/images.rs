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

fn encrypt(cipher: &Aes256Gcm) -> Result<Vec<u8>> {
    let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
    let ciphertext = cipher
        .encrypt(&nonce, PNG)
        .map_err(|_| io::Error::other("합성 PNG 암호화에 실패했습니다."))?;
    // 복호화에 필요한 nonce를 암호문 앞에 저장한다.
    Ok([nonce.as_slice(), ciphertext.as_slice()].concat())
}

fn decrypt(cipher: &Aes256Gcm, stored: &[u8]) -> Result<Vec<u8>> {
    let (nonce, ciphertext) = stored
        .split_at_checked(NONCE_BYTES)
        .ok_or_else(|| io::Error::other("암호화 이미지에 nonce가 없습니다."))?;
    cipher
        .decrypt(Nonce::from_slice(nonce), ciphertext)
        .map_err(|_| io::Error::other("이미지 인증에 실패했습니다.").into())
}

/// 합성 이미지 복호화와 참조 갱신 실패 후 기존 파일 보존을 검증한다.
pub fn run(workspace: &Path) -> Result {
    run_with_report(workspace, &mut |_| {})
}

pub fn run_with_report(workspace: &Path, report: &mut impl FnMut(&str)) -> Result {
    let index = workspace.join("images.db");
    let original_path = workspace.join("original.enc");
    let pending_path = workspace.join("replacement.pending");
    let cipher = Aes256Gcm::new(&Aes256Gcm::generate_key(&mut OsRng));

    fs::write(&original_path, encrypt(&cipher)?)?;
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
        fs::write(&pending_path, encrypt(&cipher)?)?;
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
        "DB 재열람 후 기존 이미지 참조 유지",
        reference == "original.enc",
    )?;
    verify_step(
        report,
        "교체 실패 후 기존 이미지 조회",
        decrypt(&cipher, &fs::read(workspace.join(reference))?)? == PNG,
    )
}
