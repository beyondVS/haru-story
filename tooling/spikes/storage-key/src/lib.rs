//! SQLCipher, 이미지 파일 암호화, OS 키 저장소를 합성 데이터로 확인하는 스파이크다.
//!
//! DB와 키 저장소의 재실행 검증은 준비와 조회를 별도로 호출한다.
//! CLI는 새 프로세스로 조회 단계를 실행하고, 앱으로 검증할 때는 동일한
//! 실험용 경로와 계정 식별자를 유지한 채 앱을 다시 실행한다.
//!
//! 처음 읽을 때는 CLI의 `main.rs`에서 실행 순서를 확인한 다음,
//! [`storage::sqlite`], [`storage::images`], [`key_store`]를 순서대로 읽으면 된다.
//! `&Path`는 호출자가 가진 경로를 잠시 빌리는 타입이다. `&mut impl FnMut(&str)`은
//! 통과한 단계의 이름을 전달받는 함수로, CLI는 터미널 출력에 사용한다.

use std::{error::Error, io};

pub mod key_store;
pub mod storage;

/// 검증 실패와 하위 라이브러리 또는 OS 오류를 호출자에게 전달하는 결과 타입이다.
///
/// 타입 인자를 생략한 `Result`는 성공 값이 없는 `Result<()>`를 뜻한다. 호출 뒤에 붙인 `?`는
/// 성공 값을 꺼내고, 오류가 있으면 현재 함수를 끝내면서 그 오류를 반환한다.
pub type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

/// 검증 조건이 충족되지 않으면 해당 단계 이름을 오류 메시지로 전달한다.
pub(crate) fn verify(label: &str, condition: bool) -> Result {
    if !condition {
        return Err(io::Error::other(label).into());
    }
    Ok(())
}

/// 검증에 성공했을 때만 결과를 전달하므로 실패한 단계가 PASS로 출력되지 않는다.
pub(crate) fn verify_step(report: &mut impl FnMut(&str), label: &str, condition: bool) -> Result {
    verify(label, condition)?;
    report(label);
    Ok(())
}
