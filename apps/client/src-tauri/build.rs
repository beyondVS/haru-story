fn main() {
    // 교차 컴파일에서도 빌드 호스트가 아닌 제품 대상 OS를 검사한다.
    let os = std::env::var("CARGO_CFG_TARGET_OS").expect("Cargo target OS");
    if !matches!(os.as_str(), "macos" | "windows") {
        panic!("Unsupported target OS '{os}'. Haru Story supports only macOS and Windows.");
    }
    tauri_build::build();
    if os == "windows" && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        // Tauri는 resource.lib를 바이너리에만 연결한다. lib 테스트에서도 찾을 수 있게 한다.
        println!(
            "cargo:rustc-link-search=native={}",
            std::env::var("OUT_DIR").unwrap()
        );
    }
}
