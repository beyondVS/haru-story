use std::{
    env,
    ffi::OsStr,
    io,
    path::Path,
    process::{Command, ExitCode},
};

use haru_storage_spike::{
    key_store::{self, SystemKeyStore},
    storage::{images, sqlite},
    Result,
};

fn run_child(args: &[&OsStr]) -> Result {
    let output = Command::new(env::current_exe()?).args(args).output()?;
    // 정상적으로 거부된 키의 SQLCipher 로그는 숨기고, 실패한 자식의 진단은 보존한다.
    if !output.status.success() {
        let detail = String::from_utf8_lossy(&output.stderr);
        return Err(io::Error::other(format!(
            "재실행 검증 실패 ({}): {}",
            output.status,
            detail.trim()
        ))
        .into());
    }
    Ok(())
}

fn run_sqlite(workspace: &Path) -> Result<String> {
    let path = workspace.join("diary.db");
    let version = sqlite::prepare(&path)?;
    run_child(&[OsStr::new("__db-reopen"), path.as_os_str()])?;
    sqlite::simulate_failed_save(&path)?;
    run_child(&[OsStr::new("__db-committed"), path.as_os_str()])?;
    Ok(format!(
        "재열람 · 키 오류 거부 · 기존 기록 보존 (SQLCipher {version})"
    ))
}

fn run_images(workspace: &Path) -> Result<String> {
    images::run(workspace)?;
    Ok("정상 복호화 · 변조 거부 · 기존 이미지와 참조 보존".into())
}

fn run_key_store(workspace: &Path) -> Result<String> {
    let account = workspace
        .file_name()
        .and_then(OsStr::to_str)
        .ok_or_else(|| io::Error::other("임시 디렉터리 식별자가 UTF-8이 아닙니다."))?;
    let diary = workspace.join("keyed-diary.db");
    key_store::prepare(&SystemKeyStore, account, &diary)?;
    let reopened = run_child(&[
        OsStr::new("__key-reopen"),
        OsStr::new(account),
        diary.as_os_str(),
    ]);
    // 자식 실행에 실패해도 이번 실행이 만든 키는 정리한다.
    let cleaned_up = key_store::remove_key_and_verify(&SystemKeyStore, account, &diary);
    cleaned_up?;
    reopened?;
    Ok("재실행 후 키 조회 · 키 누락 거부 · 기존 DB 보존".into())
}

fn run() -> Result<bool> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let words: Vec<_> = args.iter().map(|arg| arg.to_str()).collect();
    match words.as_slice() {
        [Some("__db-reopen"), _] => {
            sqlite::verify_reopened(Path::new(&args[1]))?;
            return Ok(true);
        }
        [Some("__db-committed"), _] => {
            sqlite::verify_committed(Path::new(&args[1]))?;
            return Ok(true);
        }
        [Some("__key-reopen"), Some(account), _] => {
            key_store::verify_reopened(&SystemKeyStore, account, Path::new(&args[2]))?;
            return Ok(true);
        }
        _ => (),
    }

    let selection = match words.as_slice() {
        [] | [Some("all")] => "all",
        [Some(selection @ ("s01" | "s02" | "s03"))] => selection,
        _ => return Err(io::Error::other("사용법: haru-storage-spike [all|s01|s02|s03]").into()),
    };
    let workspace = tempfile::Builder::new()
        .prefix("haru-storage-spike-")
        .tempdir()?;
    let platform = match env::consts::OS {
        "windows" => "Windows",
        "macos" => "macOS",
        other => other,
    };
    println!(
        "하루 이야기 저장·키 검증 ({platform} {})",
        env::consts::ARCH
    );
    let cases: [(&str, &str, fn(&Path) -> Result<String>); 3] = [
        ("s01", "암호화 DB", run_sqlite),
        ("s02", "암호화 이미지", run_images),
        ("s03", "OS 키 저장소", run_key_store),
    ];
    let (mut passed, mut failed) = (0, 0);
    for (id, title, scenario) in cases {
        if selection != "all" && selection != id {
            continue;
        }
        let id = id.to_uppercase();
        match scenario(workspace.path()) {
            Ok(detail) => {
                passed += 1;
                println!("{id} 통과 | {title} | {detail}");
            }
            Err(error) => {
                failed += 1;
                println!("{id} 실패 | {title} | {error}");
            }
        }
    }
    workspace.close()?;
    println!("결과 | 통과 {passed}개, 실패 {failed}개");
    Ok(failed == 0)
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
