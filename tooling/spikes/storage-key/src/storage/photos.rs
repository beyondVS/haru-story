//! S06에서 암호화해 저장한 사진을 다시 읽고 디코딩과 방향을 확인한다.

use std::{fs, io, io::Cursor, path::Path};

use aes_gcm::{aead::OsRng, Aes256Gcm, KeyInit};
use image::{DynamicImage, GenericImageView, ImageDecoder, ImageFormat, ImageReader};
use rusqlite::{params, Connection};
use serde::Serialize;

use super::{backup::write_new, images, sqlite};
use crate::{verify, Result};

const FIXTURES: [(&str, &[u8]); 4] = [
    ("jpeg", include_bytes!("../../fixtures/sample.jpg")),
    ("png", include_bytes!("../../fixtures/sample.png")),
    ("webp", include_bytes!("../../fixtures/sample.webp")),
    ("heic", include_bytes!("../../fixtures/sample.heic")),
];

fn decode(format: &str, bytes: &[u8]) -> Result<DynamicImage> {
    let expected = match format {
        "jpeg" => ImageFormat::Jpeg,
        "png" => ImageFormat::Png,
        "webp" => ImageFormat::WebP,
        "heic" => {
            verify(
                "HEIC 컨테이너가 아닙니다.",
                bytes.get(4..12) == Some(b"ftypheic"),
            )?;
            return native::decode_heic(bytes);
        }
        _ => return Err(io::Error::other("지원하지 않는 사진 형식입니다.").into()),
    };
    let reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    verify(
        "사진의 실제 형식이 다릅니다.",
        reader.format() == Some(expected),
    )?;
    let mut decoder = reader.into_decoder()?;
    let orientation = decoder.orientation()?;
    let mut photo = DynamicImage::from_decoder(decoder)?;
    photo.apply_orientation(orientation);
    Ok(photo)
}

fn verify_orientation(format: &str, photo: &DynamicImage) -> Result {
    let rotated = matches!(format, "jpeg" | "heic");
    let (width, height) = if rotated { (40, 64) } else { (64, 40) };
    verify(
        "사진 방향 또는 크기가 다릅니다.",
        photo.dimensions() == (width, height),
    )?;
    let positions = [
        (width / 4, height / 4),
        (width * 3 / 4, height / 4),
        (width / 4, height * 3 / 4),
        (width * 3 / 4, height * 3 / 4),
    ];
    let colors = [[240, 25, 25], [25, 240, 25], [25, 25, 240], [240, 240, 25]];
    let order = if rotated { [2, 0, 3, 1] } else { [0, 1, 2, 3] };
    for ((x, y), index) in positions.into_iter().zip(order) {
        let pixel = photo.get_pixel(x, y).0;
        verify(
            "회전 후 사진의 네 모서리 색 위치가 예상과 다릅니다.",
            pixel
                .iter()
                .zip(colors[index])
                .all(|(actual, expected)| actual.abs_diff(expected) < 55),
        )?;
    }
    Ok(())
}

const DIARY: &str = "사진 오류에도 보존할 합성 본문";

fn open_catalog(workspace: &Path, key: &[u8], create: bool) -> Result<Connection> {
    let passphrase: String = key.iter().map(|byte| format!("{byte:02x}")).collect();
    let path = workspace.join("photos.db");
    if create {
        return sqlite::open_encrypted(&path, &passphrase);
    }
    let db = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    db.pragma_update(None, "key", passphrase)?;
    Ok(db)
}

/// 새 실험 폴더에 사진을 추가하고 성공한 사진의 외부 원본을 이동한다.
/// 형식별 실패를 결과 DB에 보존해 재실행 단계에서 모든 형식을 판정한다.
pub fn prepare(workspace: &Path) -> Result {
    fs::create_dir(workspace)?;
    let originals = workspace.join("originals");
    let moved = workspace.join("moved");
    fs::create_dir(&originals)?;
    fs::create_dir(&moved)?;
    let key = Aes256Gcm::generate_key(OsRng);
    write_new(&workspace.join("local.key"), &key)?;
    let cipher = Aes256Gcm::new(&key);
    let db = open_catalog(workspace, &key, true)?;
    db.execute_batch(
        "CREATE TABLE diary (body TEXT NOT NULL);
        CREATE TABLE photos (format TEXT PRIMARY KEY, file TEXT, error TEXT);",
    )?;
    db.execute("INSERT INTO diary VALUES (?1)", [DIARY])?;
    for (format, fixture) in FIXTURES {
        let filename = format!("sample.{format}");
        let source = originals.join(&filename);
        fs::write(&source, fixture)?;
        let bytes = fs::read(&source)?;
        let checked = decode(format, &bytes).and_then(|photo| verify_orientation(format, &photo));
        match checked {
            Ok(()) => {
                let file = format!("{format}.enc");
                write_new(&workspace.join(&file), &images::encrypt(&cipher, &bytes)?)?;
                db.execute(
                    "INSERT INTO photos VALUES (?1, ?2, NULL)",
                    params![format, file],
                )?;
            }
            Err(error) => {
                db.execute(
                    "INSERT INTO photos VALUES (?1, NULL, ?2)",
                    params![format, error.to_string()],
                )?;
            }
        }
        fs::rename(source, moved.join(filename))?;
    }
    verify(
        "잘린 JPEG를 거부하지 않았습니다.",
        decode("jpeg", &FIXTURES[0].1[..16]).is_err(),
    )?;
    verify(
        "다른 형식의 파일을 HEIC로 허용했습니다.",
        decode("heic", FIXTURES[1].1).is_err(),
    )?;
    Ok(())
}

#[derive(Serialize)]
struct PhotoResult {
    format: String,
    preview: Option<String>,
    error: Option<String>,
}

fn reopen(workspace: &Path, cipher: &Aes256Gcm, file: &str) -> Result<Vec<u8>> {
    let encrypted = fs::read(workspace.join(file)).map_err(|error| {
        let message = match error.kind() {
            io::ErrorKind::NotFound => "저장된 사진 파일을 찾을 수 없습니다",
            _ => "저장된 사진 파일을 읽을 수 없습니다",
        };
        io::Error::new(error.kind(), format!("{message}: {error}"))
    })?;
    images::decrypt(cipher, &encrypted)
}

/// 재실행 후 DB 참조로 암호화해 저장한 사진을 읽어 미리보기 PNG와 형식별 결과를 생성한다.
/// 모든 형식이 통과했을 때만 `true`를 반환한다.
pub fn verify_reopened(workspace: &Path, previews: &Path) -> Result<bool> {
    fs::create_dir(previews)?;
    let key = fs::read(workspace.join("local.key"))?;
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|_| io::Error::other("잘못된 로컬 키"))?;
    let db = open_catalog(workspace, &key, false)?;
    let mut report = Vec::new();
    for (format, expected) in FIXTURES {
        let (file, error): (Option<String>, Option<String>) = db.query_row(
            "SELECT file, error FROM photos WHERE format = ?1",
            [format],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        let checked = (|| {
            let file = file.ok_or_else(|| {
                io::Error::other(error.unwrap_or_else(|| "사진 참조 누락".into()))
            })?;
            verify(
                "사진 참조가 올바르지 않습니다.",
                file == format!("{format}.enc"),
            )?;
            verify(
                "외부 원본이 아직 남아 있습니다.",
                !workspace
                    .join("originals")
                    .join(format!("sample.{format}"))
                    .try_exists()?,
            )?;
            let bytes = reopen(workspace, &cipher, &file)?;
            verify(
                "저장된 사진을 복호화한 데이터가 원본과 다릅니다.",
                bytes == expected,
            )?;
            let photo = decode(format, &bytes)?;
            verify_orientation(format, &photo)?;
            let filename = format!("{format}.png");
            photo.save(previews.join(&filename))?;
            Ok::<_, Box<dyn std::error::Error>>(filename)
        })();
        match checked {
            Ok(filename) => {
                println!("  PASS {format}: 암호화해 저장한 사진을 다시 읽고 방향 확인");
                report.push(PhotoResult {
                    format: format.into(),
                    preview: Some(filename),
                    error: None,
                });
            }
            Err(error) => {
                eprintln!("  FAIL {format}: {error}");
                report.push(PhotoResult {
                    format: format.into(),
                    preview: None,
                    error: Some(error.to_string()),
                });
            }
        }
    }
    let body: String = db.query_row("SELECT body FROM diary", [], |row| row.get(0))?;
    verify("첨부 실패 후 기존 본문이 달라졌습니다.", body == DIARY)?;
    let missing = tempfile::tempdir()?;
    verify(
        "저장된 사진 파일을 찾을 수 없다는 오류가 발생하지 않았습니다.",
        matches!(
            reopen(missing.path(), &cipher, "png.enc"),
            Err(error) if error.downcast_ref::<io::Error>().is_some_and(
                |error| error.kind() == io::ErrorKind::NotFound
            )
        ),
    )?;
    println!("  PASS 잘린 사진, 형식이 다른 사진, 파일이 없는 사진을 거부하고 기존 본문을 유지함");
    write_new(
        &previews.join("results.json"),
        &serde_json::to_vec(&report)?,
    )?;
    Ok(report.iter().all(|result| result.error.is_none()))
}

#[cfg(windows)]
#[path = "photos_windows.rs"]
mod native;

#[cfg(target_os = "macos")]
#[path = "photos_macos.rs"]
mod native;

#[cfg(not(any(windows, target_os = "macos")))]
mod native {
    pub(super) fn decode_heic(_: &[u8]) -> crate::Result<image::DynamicImage> {
        Err(std::io::Error::other("HEIC 네이티브 검증은 Windows와 macOS에서 실행합니다.").into())
    }
}
