use std::{
    env,
    ffi::OsStr,
    io::{self, Write},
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
    // 자식의 단계별 결과를 보여준다. 예상한 키 거부 진단은 성공 결과와 섞지 않는다.
    io::stdout().write_all(&output.stdout)?;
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

fn pass(label: &str) {
    println!("  PASS {label}");
}

fn run_sqlite(workspace: &Path) -> Result {
    let path = workspace.join("diary.db");
    let version = sqlite::prepare(&path)?;
    pass(&format!("암호화 DB 생성 (SQLCipher {version})"));
    run_child(&[OsStr::new("__db-reopen"), path.as_os_str()])?;
    sqlite::simulate_failed_save(&path)?;
    pass("중복 키로 쓰기 오류 유도");
    run_child(&[OsStr::new("__db-committed"), path.as_os_str()])?;
    pass("쓰기 오류 후 마지막 커밋 보존");
    Ok(())
}

fn run_images(workspace: &Path) -> Result {
    images::run_with_report(workspace, &mut pass)
}

fn run_key_store(workspace: &Path) -> Result {
    let account = workspace
        .file_name()
        .and_then(OsStr::to_str)
        .ok_or_else(|| io::Error::other("임시 디렉터리 식별자가 UTF-8이 아닙니다."))?;
    let diary = workspace.join("keyed-diary.db");
    key_store::prepare(&SystemKeyStore, account, &diary)?;
    pass("실험용 DB와 OS 키 저장");
    let reopened = run_child(&[
        OsStr::new("__key-reopen"),
        OsStr::new(account),
        diary.as_os_str(),
    ]);
    // 자식 실행에 실패해도 이번 실행이 만든 키는 정리한다.
    let cleaned_up =
        key_store::remove_key_and_verify_with_report(&SystemKeyStore, account, &diary, &mut pass);
    cleaned_up.and(reopened)
}

fn run() -> Result<bool> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let words: Vec<_> = args.iter().map(|arg| arg.to_str()).collect();
    match words.as_slice() {
        [Some("__db-reopen"), _] => {
            sqlite::verify_reopened_with_report(Path::new(&args[1]), &mut pass)?;
            return Ok(true);
        }
        [Some("__db-committed"), _] => {
            sqlite::verify_committed(Path::new(&args[1]))?;
            return Ok(true);
        }
        [Some("__key-reopen"), Some(account), _] => {
            key_store::verify_reopened_with_report(
                &SystemKeyStore,
                account,
                Path::new(&args[2]),
                &mut pass,
            )?;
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
    let cases: [(&str, &str, fn(&Path) -> Result); 3] = [
        ("s01", "암호화 DB", run_sqlite),
        ("s02", "암호화 이미지", run_images),
        ("s03", "OS 키 저장소", run_key_store),
    ];
    let (mut passed, mut failed) = (0, 0);
    for (id, title, scenario) in cases {
        if selection != "all" && selection != id {
            continue;
        }
        println!("{} {title}", id.to_uppercase());
        match scenario(workspace.path()) {
            Ok(()) => passed += 1,
            Err(error) => {
                failed += 1;
                println!("  FAIL {error}");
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
