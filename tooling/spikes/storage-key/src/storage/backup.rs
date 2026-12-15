//! S05 합성 보관함의 백업 교환과 복원 반영을 검증한다.

use std::{env, fs, io, io::Write, path::Path};

use aes_gcm::{aead::OsRng, Aes256Gcm, KeyInit};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tempfile::{Builder, NamedTempFile};

use super::{images, sqlite};
use crate::{verify, Result};

const VERSION: u32 = 1;
const PHOTO_ID: &str = "photo-1";
const PHOTO: &[u8] = include_bytes!("../../fixtures/sample.png");

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
struct Records {
    origin: String,
    completed: String,
    draft: String,
    tag: String,
    style: String,
    story_versions: [String; 2],
    diary_photo: String,
    story_photo: String,
}

#[derive(Deserialize, Serialize)]
struct Archive {
    version: u32,
    records: Records,
    photo: Option<Vec<u8>>,
}

fn fixture(origin: &str) -> Records {
    Records {
        origin: origin.into(),
        completed: format!("{origin}-origin 합성 기록"),
        draft: "미완료 초안".into(),
        tag: "실험 태그".into(),
        style: "합성 스타일".into(),
        story_versions: ["처음 이야기".into(), "수정한 이야기".into()],
        diary_photo: PHOTO_ID.into(),
        story_photo: PHOTO_ID.into(),
    }
}

fn sample(origin: &str) -> Archive {
    Archive {
        version: VERSION,
        records: fixture(origin),
        photo: Some(PHOTO.to_vec()),
    }
}

fn cipher(key: &[u8]) -> Result<Aes256Gcm> {
    Aes256Gcm::new_from_slice(key)
        .map_err(|_| io::Error::other("실험 키는 32바이트여야 합니다.").into())
}

pub(super) fn write_new(path: &Path, bytes: &[u8]) -> Result {
    let parent = path.parent().filter(|path| !path.as_os_str().is_empty());
    let mut staged = NamedTempFile::new_in(parent.unwrap_or_else(|| Path::new(".")))?;
    staged.write_all(bytes)?;
    staged.as_file().sync_all()?;
    staged.persist_noclobber(path)?;
    Ok(())
}

/// 암호화 백업과 별도로 전달할 실험용 복구 키 파일을 생성한다.
/// 두 경로가 이미 존재하면 기존 파일을 보존한다.
pub fn export(backup: &Path, recovery_key: &Path) -> Result {
    let key = Aes256Gcm::generate_key(OsRng);
    let encrypted = images::encrypt(
        &cipher(&key)?,
        &serde_json::to_vec(&sample(env::consts::OS))?,
    )?;
    write_new(recovery_key, &key)?;
    if let Err(error) = write_new(backup, &encrypted) {
        fs::remove_file(recovery_key)?;
        return Err(error);
    }
    Ok(())
}

fn decode(backup: &[u8], key: &[u8]) -> Result<Archive> {
    let plaintext = images::decrypt(&cipher(key)?, backup)?;
    let archive: Archive = serde_json::from_slice(&plaintext)?;
    verify("지원하지 않는 백업 버전입니다.", archive.version == VERSION)?;
    verify(
        "백업의 사진 참조가 올바르지 않습니다.",
        archive.records.diary_photo == PHOTO_ID && archive.records.story_photo == PHOTO_ID,
    )?;
    let photo = archive
        .photo
        .as_deref()
        .ok_or_else(|| io::Error::other("백업에 필수 사진이 없습니다."))?;
    image::load_from_memory_with_format(photo, image::ImageFormat::Png)?;
    Ok(archive)
}

/// 실험용 대상에 밀봉된 보관함을 생성하고 CLI에서 사용할 보관함 이름을 반환한다.
/// 복구 키 및 자료 검증에 실패하면 대상에 파일을 쓰지 않는다.
pub fn restore(backup: &Path, recovery_key: &Path, target: &Path) -> Result<String> {
    restore_bytes(&fs::read(backup)?, &fs::read(recovery_key)?, target)
}

fn restore_bytes(backup: &[u8], recovery_key: &[u8], target: &Path) -> Result<String> {
    let archive = decode(backup, recovery_key)?;
    publish(&archive, target, |_| Ok(()))
}

fn publish(
    archive: &Archive,
    target: &Path,
    before_commit: impl FnOnce(&Path) -> Result,
) -> Result<String> {
    fs::create_dir_all(target)?;
    let staged = Builder::new().prefix("restored-").tempdir_in(target)?;
    // 보관함이 보이기 전에 DB와 파일 쓰기가 모두 끝나야 한다.
    // 별도 하위 경로에서 준비한 뒤 같은 파일시스템에서 한 번만 이름을 바꾼다.
    let vault = staged.path().join("pending");
    fs::create_dir(&vault)?;
    let key = Aes256Gcm::generate_key(OsRng);
    write_new(&vault.join("local.key"), &key)?;
    let photo = archive
        .photo
        .as_deref()
        .ok_or_else(|| io::Error::other("필수 사진 누락"))?;
    fs::write(
        vault.join("photo.enc"),
        images::encrypt(&cipher(&key)?, photo)?,
    )?;
    {
        let db = sqlite::open_encrypted(&vault.join("vault.db"), &format!("{key:x}"))?;
        db.execute_batch(
            "CREATE TABLE records (id INTEGER PRIMARY KEY, data TEXT NOT NULL, photo TEXT NOT NULL);",
        )?;
        db.execute(
            "INSERT INTO records VALUES (1, ?1, 'photo.enc')",
            [serde_json::to_string(&archive.records)?],
        )?;
    }
    before_commit(&vault)?;
    let slot = if target.join("default").try_exists()? {
        staged
            .path()
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| io::Error::other("잘못된 보관함 이름"))?
            .to_owned()
    } else {
        "default".into()
    };
    if slot == "default" {
        fs::rename(&vault, target.join(&slot))?;
    } else {
        // 임시 디렉터리의 이름은 이미 예약되어 있으므로 다른 보관함을 덮지 않는다.
        fs::rename(&vault, staged.path().join("vault"))?;
        let _published_slot = staged.keep();
    }
    Ok(slot)
}

fn read_vault(target: &Path, slot: &str) -> Result<(Records, Vec<u8>)> {
    let path = if slot == "default" {
        target.join(slot)
    } else {
        verify(
            "잘못된 보관함 이름입니다.",
            slot.starts_with("restored-")
                && slot
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-'),
        )?;
        target.join(slot).join("vault")
    };
    verify(
        "잠긴 실험 보관함입니다.",
        !path.join("locked").try_exists()?,
    )?;
    let key = fs::read(path.join("local.key"))?;
    let photo_cipher = cipher(&key)?;
    let key_hex: String = key.iter().map(|byte| format!("{byte:02x}")).collect();
    let db = rusqlite::Connection::open_with_flags(
        path.join("vault.db"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )?;
    db.pragma_update(None, "key", key_hex)?;
    let (data, photo): (String, String) =
        db.query_row("SELECT data, photo FROM records WHERE id = 1", [], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?;
    verify("관리 사진 경로가 일치하지 않습니다.", photo == "photo.enc")?;
    Ok((
        serde_json::from_str(&data)?,
        images::decrypt(&photo_cipher, &fs::read(path.join(photo))?)?,
    ))
}

/// 별도 프로세스에서 슬롯을 열어 원래 합성 자료와 사진 바이트를 비교한다.
/// 성공하면 출발 OS와 사진 SHA-256을 반환한다.
pub fn verify_restored(
    target: &Path,
    slot: &str,
    origin: &str,
    preview: Option<&Path>,
) -> Result<String> {
    let (records, photo) = read_vault(target, slot)?;
    verify(
        "복원 기록 또는 참조가 다릅니다.",
        records == fixture(origin),
    )?;
    verify("복원 사진의 내용이 다릅니다.", photo == PHOTO)?;
    if let Some(path) = preview {
        write_new(path, &photo)?;
    }
    let hash: String = Sha256::digest(photo)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    Ok(format!("{origin} / photo SHA-256 {hash}"))
}

/// 암호화·자료 검증 실패와 쓰기 도중 실패가 기존 보관함을 공개하거나 변경하지 않는지 확인한다.
pub fn check_failures(target: &Path) -> Result {
    let original = sample("existing");
    let slot = publish(&original, target, |_| Ok(()))?;
    verify("비어 있는 실험 경로가 필요합니다.", slot == "default")?;
    let vault = target.join("default");
    write_new(&vault.join("locked"), b"")?;
    let baseline = fs::read(vault.join("vault.db"))?;
    let photo = fs::read(vault.join("photo.enc"))?;
    let key = Aes256Gcm::generate_key(OsRng);
    let archive = sample("incoming");
    let encoded = images::encrypt(&cipher(&key)?, &serde_json::to_vec(&archive)?)?;
    verify(
        "복구 키 없이 백업이 열렸습니다.",
        restore_bytes(&encoded, &[], target).is_err(),
    )?;
    verify(
        "잘못된 키로 백업이 열렸습니다.",
        restore_bytes(&encoded, &[0; 32], target).is_err(),
    )?;
    verify(
        "잘린 백업이 열렸습니다.",
        restore_bytes(&encoded[..encoded.len() - 1], &key, target).is_err(),
    )?;
    let invalid = Archive {
        photo: None,
        ..sample("incoming")
    };
    let encoded = images::encrypt(&cipher(&key)?, &serde_json::to_vec(&invalid)?)?;
    verify(
        "필수 사진이 빠진 백업을 허용했습니다.",
        restore_bytes(&encoded, &key, target).is_err(),
    )?;
    let invalid = Archive {
        photo: Some(b"not a PNG".to_vec()),
        ..sample("incoming")
    };
    let encoded = images::encrypt(&cipher(&key)?, &serde_json::to_vec(&invalid)?)?;
    verify(
        "디코딩할 수 없는 사진을 포함한 백업을 허용했습니다.",
        restore_bytes(&encoded, &key, target).is_err(),
    )?;
    let invalid = Archive {
        version: VERSION + 1,
        ..sample("incoming")
    };
    let encoded = images::encrypt(&cipher(&key)?, &serde_json::to_vec(&invalid)?)?;
    verify(
        "미지원 버전의 백업을 허용했습니다.",
        restore_bytes(&encoded, &key, target).is_err(),
    )?;
    let failed = publish(&archive, target, |path| {
        fs::create_dir(path.join("blocked"))?;
        fs::write(path.join("blocked"), b"write failure")?;
        Ok(())
    });
    verify(
        "반영 중 쓰기 실패 또는 미완성 보관함 정리를 확인하지 못했습니다.",
        failed.is_err() && fs::read_dir(target)?.count() == 1,
    )?;
    let restored = publish(&archive, target, |_| Ok(()))?;
    verify_restored(target, &restored, "incoming", None)?;
    verify(
        "기존 보관함의 데이터 또는 잠금이 변경되었습니다.",
        fs::read(vault.join("vault.db"))? == baseline
            && fs::read(vault.join("photo.enc"))? == photo
            && matches!(read_vault(target, "default"), Err(error) if error.to_string() == "잠긴 실험 보관함입니다."),
    )?;
    Ok(())
}
