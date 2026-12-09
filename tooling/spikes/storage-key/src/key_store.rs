use std::{fs, io, path::Path};

use crate::{storage::sqlite, verify_step, Result};

/// 재실행 단계에서 같은 계정으로 조회할 수 있는 실험용 OS 키 저장소 계약이다.
pub trait KeyStore {
    fn write(&self, account: &str, key: &[u8]) -> io::Result<()>;
    /// 키가 없을 때는 다른 OS 오류와 구분해 NotFound를 반환한다.
    fn read(&self, account: &str) -> io::Result<Vec<u8>>;
    fn delete(&self, account: &str) -> io::Result<()>;
}

/// 현재 OS의 자격 증명 관리자 또는 Keychain을 사용하는 구현이다.
pub struct SystemKeyStore;

impl KeyStore for SystemKeyStore {
    fn write(&self, account: &str, key: &[u8]) -> io::Result<()> {
        platform::write(account, key)
    }

    fn read(&self, account: &str) -> io::Result<Vec<u8>> {
        platform::read(account)
    }

    fn delete(&self, account: &str) -> io::Result<()> {
        platform::delete(account)
    }
}

/// 앱 재실행 후에도 사용할 실험용 DB와 실행 전용 키를 초기화한다.
pub fn prepare(store: &impl KeyStore, account: &str, diary: &Path) -> Result {
    sqlite::seed_diary(diary, sqlite::TEST_KEY)?;
    // 호출자는 앱 재실행 전후에 공유할 실행 고유 계정명을 전달한다.
    store.write(account, sqlite::TEST_KEY.as_bytes())?;
    Ok(())
}

/// OS 저장소에서 얻은 키로 기존 일기를 실제로 복호화했는지 확인한다.
pub fn verify_reopened(store: &impl KeyStore, account: &str, diary: &Path) -> Result {
    verify_reopened_with_report(store, account, diary, &mut |_| {})
}

pub fn verify_reopened_with_report(
    store: &impl KeyStore,
    account: &str,
    diary: &Path,
    report: &mut impl FnMut(&str),
) -> Result {
    let key = store.read(account)?;
    verify_step(
        report,
        "재실행 후 OS 키 저장소에서 같은 키 조회",
        key == sqlite::TEST_KEY.as_bytes(),
    )?;
    verify_step(
        report,
        "조회한 키로 기존 DB 열기",
        sqlite::read_diary_with_key(diary, std::str::from_utf8(&key)?)?,
    )
}

/// 키에 접근할 수 없는 경로에서도 기존 DB를 보존하고 실험용 키를 정리하는지 확인한다.
pub fn remove_key_and_verify(store: &impl KeyStore, account: &str, diary: &Path) -> Result {
    remove_key_and_verify_with_report(store, account, diary, &mut |_| {})
}

pub fn remove_key_and_verify_with_report(
    store: &impl KeyStore,
    account: &str,
    diary: &Path,
    report: &mut impl FnMut(&str),
) -> Result {
    // DB 스냅샷 읽기에 실패해도 자격 증명은 정리한다.
    let before = fs::read(diary);
    store.delete(account)?;
    let missing_key = verify_reopened(store, account, diary);
    verify_step(
        report,
        "테스트 키 삭제 후 조회 거부",
        matches!(missing_key, Err(error) if error.downcast_ref::<io::Error>().is_some_and(|error| error.kind() == io::ErrorKind::NotFound)),
    )?;
    verify_step(
        report,
        "키 누락 후 기존 DB 파일 보존",
        fs::read(diary)? == before?,
    )?;
    sqlite::verify_committed(diary)?;
    report("보존된 DB에서 기존 기록 조회");
    Ok(())
}

#[cfg(windows)]
mod platform {
    use std::{io, ptr, slice};

    use windows_sys::Win32::{
        Foundation::ERROR_NOT_FOUND,
        Security::Credentials::{
            CredDeleteW, CredFree, CredReadW, CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE,
            CRED_TYPE_GENERIC,
        },
    };

    fn target(account: &str) -> Vec<u16> {
        format!("haru-story/storage-spike/{account}")
            .encode_utf16()
            .chain([0])
            .collect()
    }

    pub(super) fn write(account: &str, key: &[u8]) -> io::Result<()> {
        let mut name = target(account);
        let mut secret = key.to_vec();
        let credential = CREDENTIALW {
            Type: CRED_TYPE_GENERIC,
            TargetName: name.as_mut_ptr(),
            CredentialBlobSize: secret.len() as u32,
            CredentialBlob: secret.as_mut_ptr(),
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            ..Default::default()
        };
        // Win32 호출이 끝날 때까지 대상 이름과 키 버퍼를 유지한다.
        if unsafe { CredWriteW(&credential, 0) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    pub(super) fn read(account: &str) -> io::Result<Vec<u8>> {
        let name = target(account);
        let mut credential = ptr::null_mut();
        if unsafe { CredReadW(name.as_ptr(), CRED_TYPE_GENERIC, 0, &mut credential) } == 0 {
            let error = io::Error::last_os_error();
            if error.raw_os_error() == Some(ERROR_NOT_FOUND as i32) {
                return Err(io::Error::new(io::ErrorKind::NotFound, error));
            }
            return Err(error);
        }
        // CredReadW가 할당한 버퍼를 해제하기 전에 키를 복사한다.
        let key = unsafe {
            let value = &*credential;
            let key = if value.CredentialBlobSize == 0 {
                Vec::new()
            } else {
                slice::from_raw_parts(value.CredentialBlob, value.CredentialBlobSize as usize)
                    .to_vec()
            };
            CredFree(credential.cast());
            key
        };
        Ok(key)
    }

    pub(super) fn delete(account: &str) -> io::Result<()> {
        let name = target(account);
        if unsafe { CredDeleteW(name.as_ptr(), CRED_TYPE_GENERIC, 0) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
mod platform {
    use security_framework::{
        base::Error,
        passwords::{delete_generic_password, get_generic_password, set_generic_password},
    };
    use security_framework_sys::base::errSecItemNotFound;
    use std::io;

    const SERVICE: &str = "org.harustory.storage-spike";

    fn keychain_error(error: Error) -> io::Error {
        if error.code() == errSecItemNotFound {
            return io::Error::new(io::ErrorKind::NotFound, error);
        }
        io::Error::other(error)
    }

    pub(super) fn write(account: &str, key: &[u8]) -> io::Result<()> {
        set_generic_password(SERVICE, account, key).map_err(keychain_error)
    }

    pub(super) fn read(account: &str) -> io::Result<Vec<u8>> {
        get_generic_password(SERVICE, account).map_err(keychain_error)
    }

    pub(super) fn delete(account: &str) -> io::Result<()> {
        delete_generic_password(SERVICE, account).map_err(keychain_error)
    }
}

#[cfg(not(any(windows, target_os = "macos", target_os = "ios")))]
mod platform {
    use std::io;

    fn unsupported() -> io::Error {
        io::Error::new(
            io::ErrorKind::Unsupported,
            "이 플랫폼에서 S03을 실행하려면 별도의 키 저장소 구현이 필요합니다.",
        )
    }

    pub(super) fn write(_: &str, _: &[u8]) -> io::Result<()> {
        Err(unsupported())
    }

    pub(super) fn read(_: &str) -> io::Result<Vec<u8>> {
        Err(unsupported())
    }

    pub(super) fn delete(_: &str) -> io::Result<()> {
        Err(unsupported())
    }
}
