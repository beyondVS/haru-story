//! macOS Image I/O를 호출해 HEIC의 방향이 적용된 PNG를 메모리로 가져온다.

use crate::Result;
use image::{DynamicImage, ImageFormat};
use std::{
    io,
    io::Write,
    process::{Command, Stdio},
};

const IMAGE_IO: &str = r#"
import Foundation
import ImageIO

let input = FileHandle.standardInput.readDataToEndOfFile()
guard let source = CGImageSourceCreateWithData(input as CFData, nil),
      let image = CGImageSourceCreateThumbnailAtIndex(source, CGImageSourceGetPrimaryImageIndex(source), [
          kCGImageSourceCreateThumbnailFromImageAlways: true,
          kCGImageSourceCreateThumbnailWithTransform: true,
      ] as CFDictionary) else {
    FileHandle.standardError.write(Data("Image I/O HEIC decode failed".utf8))
    exit(1)
}
let result = NSMutableData()
guard let destination = CGImageDestinationCreateWithData(result as CFMutableData, "public.png" as CFString, 1, nil) else {
    exit(1)
}
CGImageDestinationAddImage(destination, image, nil)
guard CGImageDestinationFinalize(destination) else { exit(1) }
FileHandle.standardOutput.write(result as Data)
"#;

pub(super) fn decode_heic(bytes: &[u8]) -> Result<DynamicImage> {
    let mut child = Command::new("swift")
        .args(["-e", IMAGE_IO])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut input = child
        .stdin
        .take()
        .ok_or_else(|| io::Error::other("Image I/O 입력 파이프 누락"))?;
    // Swift가 출력을 반환하기 전에 합성 HEIC 입력을 읽고 EOF를 기다린다.
    let write = input.write_all(bytes);
    drop(input);
    let output = child.wait_with_output()?;
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "Image I/O 실패: {}",
            String::from_utf8_lossy(&output.stderr)
        ))
        .into());
    }
    write?;
    Ok(image::load_from_memory_with_format(
        &output.stdout,
        ImageFormat::Png,
    )?)
}
