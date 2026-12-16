#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::error::Error;
#[cfg(any(target_os = "macos", target_os = "windows"))]
use std::io::Cursor;

use tauri::ipc::Response;

#[cfg(target_os = "macos")]
#[path = "../../../src/storage/photos_macos.rs"]
mod native;
#[cfg(target_os = "windows")]
#[path = "../../../src/storage/photos_windows.rs"]
mod native;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

// 두 변환 경로가 같은 합성 원본을 읽도록 하고 임의 파일 경로는 받지 않는다.
const SAMPLE_HEIC: &[u8] = include_bytes!("../../../fixtures/sample.heic");

fn decode_sample_png() -> Result<Vec<u8>> {
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    {
        let mut png = Cursor::new(Vec::new());
        native::decode_heic(SAMPLE_HEIC)?.write_to(&mut png, image::ImageFormat::Png)?;
        Ok(png.into_inner())
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    Err("Rust HEIC 미리보기는 Windows와 macOS에서 지원합니다.".into())
}

#[tauri::command]
async fn s06_rust_png() -> std::result::Result<Response, String> {
    // Windows WIC는 COM STA UI 스레드와 별도의 스레드에서 MTA로 초기화한다.
    tauri::async_runtime::spawn_blocking(|| {
        decode_sample_png()
            .map(Response::new)
            .map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
fn s06_original_heic() -> Response {
    Response::new(SAMPLE_HEIC.to_vec())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![s06_rust_png, s06_original_heic])
        .run(tauri::generate_context!())
        .expect("failed to run the S06 preview");
}
