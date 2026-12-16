//! 데스크톱에서 S01~S03을 실행하는 CLI 진입점이다.
//!
//! 먼저 합성 자료용 임시 디렉터리를 만든다. DB 또는 키를 재실행 후 읽는 검증은
//! 같은 실행 파일을 새 프로세스로 시작해 수행한다. S01~S03이 끝나면 합계를 출력하고
//! 임시 디렉터리를 정리한다.

use std::{
    env,
    ffi::OsStr,
    io::{self, Write},
    path::Path,
    process::{Command, ExitCode},
};

use haru_storage_spike::{
    key_store::{self, SystemKeyStore},
    storage::{backup, images, photos, sqlite},
    Result,
};

/// 현재 실행 파일을 다시 시작해 이전 프로세스의 메모리 없이도 DB를 열 수 있는지 확인한다.
///
/// `OsStr`로 경로를 전달하므로 OS 경로를 UTF-8 문자열로 강제 변환하지 않는다.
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

/// 초기 저장, 재실행 후 조회, 저장 실패 후 기존 기록 보존을 차례로 검증한다.
fn run_sqlite(workspace: &Path) -> Result {
    let path = workspace.join("diary.db");
    let version = sqlite::prepare(&path)?;
    pass(&format!("암호화 DB 생성 (SQLCipher {version})"));
    run_child(&[OsStr::new("__db-reopen"), path.as_os_str()])?;
    sqlite::simulate_failed_save(&path)?;
    pass("중복 키로 쓰기 오류 유도");
    run_child(&[OsStr::new("__db-committed"), path.as_os_str()])?;
    pass("저장 실패 후 마지막으로 저장된 기록을 다시 읽음");
    Ok(())
}

fn run_images(workspace: &Path) -> Result {
    images::run_with_report(workspace, &mut pass)
}

/// OS 키를 저장하고 새 프로세스에서 읽은 뒤 이번 실행에서 생성한 키를 정리한다.
///
/// 재열람 결과를 변수에 담아 두고, 자식의 오류를 호출자에게 전달하기 전에 키 정리를 시도한다.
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
    let cleaned_up =
        key_store::remove_key_and_verify_with_report(&SystemKeyStore, account, &diary, &mut pass);
    cleaned_up.and(reopened)
}

/// 공개 실행 인자와 재실행 검증용 내부 인자를 처리한다.
///
/// `Ok(false)`는 검증 러너가 끝났지만 한 개 이상 시나리오가 실패했음을 나타낸다.
/// `Err`는 인자 오류, 임시 경로 생성 실패 등으로 러너가 직접 오류를 반환한 경우다.
fn run() -> Result<bool> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let words: Vec<_> = args.iter().map(|arg| arg.to_str()).collect();
    match words.as_slice() {
        [Some("s05"), Some("export"), _, _] => {
            backup::export(Path::new(&args[2]), Path::new(&args[3]))?;
            println!(
                "  PASS 암호화 백업·별도 복구 키 파일 생성 ({})",
                env::consts::OS
            );
            return Ok(true);
        }
        [Some("s05"), Some("restore"), _, _, _] => {
            let slot = backup::restore(
                Path::new(&args[2]),
                Path::new(&args[3]),
                Path::new(&args[4]),
            )?;
            println!("{slot}");
            return Ok(true);
        }
        [Some("s05"), Some("verify"), _, Some(slot), Some(origin), ..] if args.len() <= 6 => {
            println!(
                "  PASS {}",
                backup::verify_restored(
                    Path::new(&args[2]),
                    slot,
                    origin,
                    args.get(5).map(Path::new),
                )?
            );
            return Ok(true);
        }
        [Some("s05"), Some("check")] => {
            let workspace = tempfile::tempdir()?;
            backup::check_failures(workspace.path())?;
            println!("  PASS 복구 키가 없거나 틀릴 때, 백업·사진·버전 오류 또는 쓰기 실패가 있을 때 복원을 거부하고 기존 자료와 잠금을 유지함");
            return Ok(true);
        }
        [Some("s06"), Some("prepare"), _] => {
            photos::prepare(Path::new(&args[2]))?;
            println!("S06 준비 완료. 새 프로세스에서 s06 verify를 실행하세요.");
            return Ok(true);
        }
        [Some("s06"), Some("verify"), _, _] => {
            return photos::verify_reopened(Path::new(&args[2]), Path::new(&args[3]));
        }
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
        _ => {
            return Err(io::Error::other(concat!(
                "사용법: haru-storage-spike [all|s01|s02|s03]\n",
                "  s05 export <백업> <복구 키 파일>\n",
                "  s05 restore <백업> <복구 키 파일> <대상 폴더>\n",
                "  s05 verify <대상 폴더> <보관함> <windows|macos> [미리보기 PNG]\n",
                "  s05 check\n",
                "  s06 prepare <새 실험 폴더>\n",
                "  s06 verify <실험 폴더> <새 미리보기 폴더>",
            ))
            .into())
        }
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
