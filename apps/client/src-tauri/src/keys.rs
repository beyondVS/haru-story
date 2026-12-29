//! 서비스는 앱 식별자, 계정은 보관함 ID다. 조회 결과가 명시적 부재일 때만 생성할 수 있다.
use crate::{contract::Code, vault::ID};

pub trait KeyStore: Send + Sync {
    fn read(&self) -> Result<Option<Vec<u8>>, Code>;
    fn write(&self, secret: &[u8]) -> Result<(), Code>;
}

pub struct SystemKeys(pub String);

#[cfg(target_os = "macos")]
mod platform {
    use super::*;
    use security_framework::{base::Error, os::macos::keychain::SecKeychain};
    use security_framework_sys::base::errSecItemNotFound;

    fn failure(error: Error) -> Code {
        match error.code() {
            // Authorization.h의 거부·취소·상호작용 금지 및 Security의 권한 오류.
            -60007..=-60005 |
            -61
            | -128
            | -25293
            | -25308
            | -25315
            | -34018
            // cssmapple.h의 errSecErrnoBase에 EPERM, EACCES를 더한 값.
            | 100001
            | 100013
            | libc::EPERM
            | libc::EACCES => Code::KeyAccessDenied,
            _ => Code::KeyStoreUnavailable,
        }
    }

    impl KeyStore for SystemKeys {
        fn read(&self) -> Result<Option<Vec<u8>>, Code> {
            // 계정의 기본 키체인 하나에서만 조회·생성한다. 기본 키체인 조회 실패는 항목 부재가 아니다.
            let keychain = SecKeychain::default().map_err(failure)?;
            match keychain.find_generic_password(&self.0, ID) {
                Ok((bytes, _)) => Ok(Some(bytes.to_vec())),
                Err(error) if error.code() == errSecItemNotFound => Ok(None),
                Err(error) => Err(failure(error)),
            }
        }

        fn write(&self, secret: &[u8]) -> Result<(), Code> {
            // 중복 항목을 갱신하는 set 대신 새 항목만 허용한다.
            SecKeychain::default()
                .and_then(|kc| kc.add_generic_password(&self.0, ID, secret))
                .map_err(failure)
        }
    }

    #[cfg(test)]
    impl SystemKeys {
        pub(crate) fn delete_test_key(&self) {
            assert!(self.0.starts_with("org.harustory.test."));
            let (_, item) = SecKeychain::default()
                .unwrap()
                .find_generic_password(&self.0, ID)
                .unwrap();
            item.delete();
        }
    }
}

#[cfg(windows)]
mod platform {
    use super::*;
    use std::{ptr, slice};
    use windows_sys::Win32::{
        Foundation::{GetLastError, ERROR_ACCESS_DENIED, ERROR_CANCELLED, ERROR_NOT_FOUND},
        Security::Credentials::{
            CredFree, CredReadW, CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE,
            CRED_TYPE_GENERIC,
        },
    };

    fn failure(code: u32) -> Code {
        match code {
            ERROR_ACCESS_DENIED | ERROR_CANCELLED => Code::KeyAccessDenied,
            _ => Code::KeyStoreUnavailable,
        }
    }

    impl SystemKeys {
        fn target(&self) -> Vec<u16> {
            format!("{}/{ID}", self.0)
                .encode_utf16()
                .chain([0])
                .collect()
        }

        #[cfg(test)]
        pub(crate) fn delete_test_key(&self) {
            use windows_sys::Win32::Security::Credentials::CredDeleteW;
            assert!(self.0.starts_with("org.harustory.test."));
            // SAFETY: 호출 동안 유효한 NUL 종료 시험 식별자다.
            assert_ne!(
                unsafe { CredDeleteW(self.target().as_ptr(), CRED_TYPE_GENERIC, 0) },
                0
            );
        }
    }

    impl KeyStore for SystemKeys {
        fn read(&self) -> Result<Option<Vec<u8>>, Code> {
            let name = self.target();
            let mut credential = ptr::null_mut();
            // SAFETY: name은 NUL 종료 문자열이고 출력 포인터는 호출 동안 유효하다.
            if unsafe { CredReadW(name.as_ptr(), CRED_TYPE_GENERIC, 0, &mut credential) } == 0 {
                return match unsafe { GetLastError() } {
                    ERROR_NOT_FOUND => Ok(None),
                    code => Err(failure(code)),
                };
            }
            // SAFETY: CredReadW가 할당한 버퍼를 읽고 복사한 뒤 한 번만 해제한다.
            unsafe {
                let c = &*credential;
                let bytes = if c.CredentialBlobSize == 0 {
                    Vec::new()
                } else {
                    slice::from_raw_parts(c.CredentialBlob, c.CredentialBlobSize as usize).to_vec()
                };
                CredFree(credential.cast());
                Ok(Some(bytes))
            }
        }

        fn write(&self, secret: &[u8]) -> Result<(), Code> {
            let mut name = self.target();
            let credential = CREDENTIALW {
                Type: CRED_TYPE_GENERIC,
                TargetName: name.as_mut_ptr(),
                CredentialBlobSize: secret.len() as u32,
                CredentialBlob: secret.as_ptr().cast_mut(),
                Persist: CRED_PERSIST_LOCAL_MACHINE,
                ..Default::default()
            };
            // SAFETY: CredWriteW는 동기 입력 API다. 두 버퍼는 호출이 끝날 때까지 유효하다.
            if unsafe { CredWriteW(&credential, 0) } == 0 {
                return Err(failure(unsafe { GetLastError() }));
            }
            Ok(())
        }
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
impl KeyStore for SystemKeys {
    fn read(&self) -> Result<Option<Vec<u8>>, Code> {
        Err(Code::KeyStoreUnavailable)
    }
    fn write(&self, _: &[u8]) -> Result<(), Code> {
        Err(Code::KeyStoreUnavailable)
    }
}
