fn main() {
    // 교차 컴파일에서도 빌드 호스트가 아닌 제품 대상 OS를 검사한다.
    let os = std::env::var("CARGO_CFG_TARGET_OS").expect("Cargo target OS");
    if !matches!(os.as_str(), "macos" | "windows") {
        panic!("Unsupported target OS '{os}'. Haru Story supports only macOS and Windows.");
    }
    tauri_build::build();
}
