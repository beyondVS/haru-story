# 하루 이야기 저장·키 스파이크

합성 일기와 이미지로 SQLCipher, 관리 이미지 암호화, OS 키 저장소를 확인하는 독립 Rust 실험이다. 데스크톱과 모바일에서 같은 저장 검증을 재사용할 수 있도록 공용 도구인 `tooling/spikes/storage-key/`에 둔다. 제품과 같은 방향으로 Rust 코드가 DB를 직접 열며, 실험은 별도의 디렉터리와 실행별 키 저장소 항목을 사용한다.

## 폴더 구조

| 경로 | 역할 |
| --- | --- |
| `Cargo.toml`, `Cargo.lock` | `rusqlite`의 SQLCipher·OpenSSL 번들 기능과 플랫폼별 키 저장소 의존성을 지정한다. |
| `src/lib.rs` | CLI와 별도로 각 플랫폼의 테스트 앱에서 호출할 수 있는 Rust 라이브러리 진입점이다. |
| `src/main.rs` | 데스크톱 CLI에서 개별·전체 실험을 실행하고, 재실행을 확인할 때는 같은 바이너리를 별도 프로세스로 기동한다. |
| `src/storage/sqlite.rs` | S01 SQLCipher 연결, 재열람, 키 오류와 트랜잭션 롤백을 검증한다. |
| `src/storage/images.rs` | S02 AES-256-GCM 이미지 왕복과 참조 트랜잭션 실패를 검증한다. |
| `src/key_store.rs` | S03 공통 검증과 Windows 자격 증명 관리자 및 macOS·iOS Keychain 구현을 제공한다. |

## 실행

S05 백업 교환과 S06 사진 검증은 [기술 스파이크 실행 절차](../README.md)에서 확인한다.

저장소 루트에서 실행한다. Rust와 네이티브 C 빌드 도구가 필요하다. Windows는 MSVC C++ Build Tools와 네이티브 Perl, macOS는 Xcode Command Line Tools, Perl 및 make가 필요하다. 첫 빌드에서 Cargo가 소스 의존성을 내려받아 SQLCipher와 OpenSSL을 컴파일한다. [rusqlite 빌드 문서](https://github.com/rusqlite/rusqlite#notes-on-building-rusqlite-and-libsqlite3-sys) · [OpenSSL 빌드 전제](https://docs.rs/openssl/latest/openssl/#vendored)

Windows에서 Git for Windows에 포함된 Perl은 이 빌드에 필요한 모듈이 빠져 있을 수 있다. 네이티브 Perl의 `bin` 디렉터리를 빌드를 실행할 PowerShell의 `PATH`에 추가한 뒤 `perl -V:archname`으로 `MSWin32` 계열이 선택됐는지 확인한다. [Strawberry Perl 배포본](https://github.com/StrawberryPerl/Perl-Dist-Strawberry/releases)

```text
cargo build --locked --manifest-path tooling/spikes/storage-key/Cargo.toml
cargo run --locked --offline --manifest-path tooling/spikes/storage-key/Cargo.toml -- all
```

마지막 인자에 `s01`, `s02`, `s03`을 지정하면 해당 실험만 실행한다. Windows에서 이미 빌드한 실행 파일로 시연하려면 PowerShell에서 다음 명령을 쓴다.

```powershell
.\tooling\spikes\storage-key\target\debug\haru-storage-spike.exe all
```

터미널에 OS와 아키텍처, 단계별 `PASS`·`FAIL`, S01~S03의 최종 합계가 표시된다. 실제 실패 시 오류를 출력하고 종료 코드 1을 반환한다. 정상 종료 시 합성 자료는 임시 디렉터리에서 정리된다. S03은 자식 프로세스가 실패해도 해당 실행에서 만든 테스트 키 삭제를 시도하며, 삭제 성공 후 조회 실패까지 확인한다.

```text
하루 이야기 저장·키 검증 (Windows x86_64)
S01 암호화 DB
  PASS 암호화 DB 생성 (SQLCipher 4.20.0 community)
  PASS 재실행 후 정상 키로 기록 조회
  PASS 키 없는 DB 조회 거부
  PASS 틀린 키로 DB 조회 거부
  PASS 중복 키로 쓰기 오류 유도
  PASS 쓰기 오류 후 마지막 커밋 보존
S02 암호화 이미지
  PASS 복호화한 PNG와 원본 일치
  PASS 틀린 이미지 키 거부
  PASS 변조된 암호문 거부
  PASS 교체 이미지 준비 후 참조 갱신 오류 확인
  PASS DB 재열람 후 기존 이미지 참조 유지
  PASS 교체 실패 후 기존 이미지 조회
S03 OS 키 저장소
  PASS 실험용 DB와 OS 키 저장
  PASS 재실행 후 OS 키 저장소에서 같은 키 조회
  PASS 조회한 키로 기존 DB 열기
  PASS 테스트 키 삭제 후 조회 거부
  PASS 키 누락 후 기존 DB 파일 보존
  PASS 보존된 DB에서 기존 기록 조회
결과 | 통과 3개, 실패 0개
```

이전 CLI에서 S01의 틀린 키 시나리오는 SQLCipher의 `hmac check failed for pgno=1` 및 페이지 복호화 오류를 표시했다. 해당 읽기에서 `SQLITE_NOTADB`를 반환하면 의도한 거부로 판정한다. 현재 CLI는 이 검증이 통과하면 `PASS`만 표시하고, 자식 프로세스가 실제로 실패하면 원본 진단을 `FAIL`에 포함한다. [SQLCipher 페이지 무결성 검사](https://www.zetetic.net/sqlcipher/design/)

## 플랫폼별 재현 방법

| 플랫폼 | 실행 경로 | 확인 범위 |
| --- | --- | --- |
| Windows | 위 데스크톱 CLI 실행 | 이 환경에서 S01~S03 빌드·실행 확인 |
| macOS | 같은 명령과 `Cargo.lock`으로 데스크톱 CLI 실행 | Keychain 구현 포함. 실제 macOS 빌드·실행은 미확인 |
| iOS | 테스트 앱에서 이 크레이트를 라이브러리로 연결하고, 아래 준비·재실행 단계를 실제로 수행 | Keychain 구현 포함. 테스트 앱 구성과 기기 빌드·실행은 후속 |
| Android | 테스트 앱에서 같은 저장 함수를 호출하고, Android Keystore에 연결하는 `KeyStore` 구현을 주입 | Android 키 저장소 구현과 기기 빌드·실행은 후속 |

모바일 재현은 앱 전용 데이터 디렉터리의 같은 경로와 실행별 키 계정명을 재실행 전후에 사용한다.

1. 첫 기동에서 S01의 `storage::sqlite::prepare`와 S03의 `key_store::prepare`를 호출한다.
2. 앱 프로세스를 종료하고 다시 실행한다. 같은 경로로 S01과 S03의 `verify_reopened`를 호출한다.
3. S01의 `simulate_failed_save`와 `verify_committed`, S02의 `storage::images::run`, S03의 `remove_key_and_verify`를 호출해 보존 및 정리 결과를 확인한다.

Android Keystore 키는 앱 프로세스로 내보낼 수 없으므로, Android 구현은 Keystore 키로 실험용 SQLCipher 키를 암호화해 보관하고 복호화하는 형태를 검토한다. 모바일 실행 환경에서 Cargo 타깃 빌드와 앱 재실행을 모두 검증해야 한다. [Tauri 모바일 개발](https://v2.tauri.app/develop/plugins/develop-mobile/) · [Android Keystore](https://developer.android.com/privacy-and-security/keystore)

## 통과 기준

| 항목 | 확인하는 동작 |
| --- | --- |
| S01 | SQLCipher가 버전을 반환한다. 별도 프로세스에서 정상 키로 읽을 수 있고 키가 없거나 잘못되면 읽기가 실패한다. 쓰기 실패 후 마지막 커밋이 보존된다. |
| S02 | 복호화한 이미지가 원본과 바이트 단위로 일치하고, 잘못된 키와 변조된 이미지가 거부된다. 새 이미지를 준비한 뒤 참조 변경이 실패하면, DB를 다시 열었을 때 기존 이미지가 계속 조회된다. |
| S03 | 별도 프로세스에서 OS 저장소의 키를 읽어 합성 DB를 복호화한다. 테스트 키를 삭제한 뒤 같은 읽기 경로가 키 누락을 반환하고 DB 파일의 내용이 유지된다. |

[F03 통과 기준](../../../docs/architecture/overview.md#선행-검증과-상세-결정)

## SQLCipher와 SQLite3 Multiple Ciphers 비교

**기본 선택은 SQLCipher Community Edition이다.** 현재 스파이크는 `rusqlite`의 `bundled-sqlcipher-vendored-openssl`로 빌드한다. Windows x64 Rust CLI에서 SQLCipher 4.20.0 Community로 S01을 통과했고, 빌드 로그와 실행 파일의 DLL 목록에서 SQLCipher·OpenSSL의 정적 링크를 확인했다. SQLite3MC는 Windows CLI의 ChaCha20 예비 실험까지 수행했다. Tauri 배포본과 SQLite3MC의 Rust 연결은 후속 검증 대상이다.

### 암호화와 파일 형식

두 엔진의 소스 빌드에는 대상용 C 컴파일러와 링커가 필요하다. SQLite3MC의 기본 C 소스 빌드에는 OpenSSL과 Perl이 필요 없으며, ICU는 선택 사항이다.

| 항목 | SQLCipher Community Edition | SQLite3 Multiple Ciphers (SQLite3MC) |
| --- | --- | --- |
| 페이지 암호화 | SQLCipher 4는 AES-256-CBC와 페이지 HMAC을 사용한다. OpenSSL이나 Apple CommonCrypto가 암호화 연산을 맡는다. | ChaCha20-Poly1305와 SQLCipher 호환 모드 등의 암호화 구현을 C 소스에 포함한다. |
| Rust 연결 | `rusqlite`에서 SQLCipher를 번들 빌드하거나 미리 빌드된 라이브러리에 링크한다. | `sqlite3mc-src`는 통합 C 소스와 헤더를 제공한다. `rusqlite`에서 사용할 라이브러리의 빌드와 링크를 구성한다. |
| SQLCipher 4 DB | 원본의 키와 암호화 설정으로 연다. | 키 설정 전에 `sqlcipher` 모드와 `legacy=4` 프리셋을 적용한다. |

`rusqlite`의 `sqlcipher`는 **외부 Zetetic SQLCipher에 링크하는 Cargo 기능**이다. SQLite3MC의 `sqlcipher`는 **DB 파일 호환 모드**다. SQLCipher 4 기본값을 바꾼 DB는 프리셋을 적용한 뒤 원본의 페이지 크기, KDF, HMAC, 평문 헤더와 필요한 salt 설정을 맞춘다. 예비 실험에 사용한 ChaCha20은 SQLite3MC의 별도 DB 형식이다. [SQLCipher 설계](https://www.zetetic.net/sqlcipher/design/) · [SQLite3MC 암호화 방식](https://utelle.github.io/SQLite3MultipleCiphers/docs/ciphers/cipher_overview/) · [SQLCipher 호환 설정](https://utelle.github.io/SQLite3MultipleCiphers/docs/ciphers/cipher_sqlcipher/) · [sqlite3mc-src](https://docs.rs/sqlite3mc-src/latest/sqlite3mc_src/)

### 빌드와 배포

Cargo는 Rust 바인딩 `libsqlite3-sys`와 선택한 기능에 필요한 소스 크레이트를 받는다. 현재 [Cargo.lock](Cargo.lock)은 `sqlcipher-src`와 `openssl-src`로 SQLCipher 4.20.0 및 OpenSSL 3.6.3 소스를 고정한다. `cargo build --locked`를 실행하면 빌드 스크립트가 대상 OS와 CPU에 맞는 네이티브 라이브러리를 컴파일한다.

| Windows용 `rusqlite` 기능 | 대상용으로 컴파일하는 C 소스 | 빌드에 별도로 준비할 것 |
| --- | --- | --- |
| `bundled-sqlcipher-vendored-openssl` (현재 구성) | SQLCipher와 OpenSSL | MSVC 도구와 OpenSSL 소스 빌드용 네이티브 Perl |
| `bundled-sqlcipher` | SQLCipher | MSVC 도구, 대상용 OpenSSL 헤더와 임포트 라이브러리 |
| `sqlcipher` | 없음 | 대상용으로 미리 빌드된 SQLCipher 라이브러리와 Rust 링크 도구 |

- **외부 OpenSSL**은 `OPENSSL_DIR` 또는 `OPENSSL_LIB_DIR`와 `OPENSSL_INCLUDE_DIR`로 지정한다. `libsqlite3-sys` 0.40.0의 이 Windows 경로는 `libcrypto`에 동적 링크하므로 호환 DLL을 배포한다. 미리 빌드된 OpenSSL을 링크하는 단계에는 Perl이 필요 없다. Apple 호스트와 타깃에서 `bundled-sqlcipher`가 OpenSSL을 선택하지 않으면 CommonCrypto 경로를 사용한다.
- **외부 SQLCipher**는 `SQLCIPHER_LIB_DIR`와 필요시 `SQLCIPHER_INCLUDE_DIR`로 지정한다. Windows 동적 링크에는 빌드 시 임포트 라이브러리, 실행 시 SQLCipher DLL과 그 DLL의 런타임 의존성이 필요하다. 정적 라이브러리의 경우 `SQLCIPHER_STATIC=1`로 정적 링크를 요청하고 실제 링크 결과를 확인한다.
- **SQLite3MC v2.7.1**의 비-ICU Windows x86·x64 ZIP에는 CLI, DLL, 임포트 라이브러리가 있다. 정적 링크 경로는 통합 C 소스로 대상용 라이브러리를 빌드한다. Android AAR은 SQLite Android Bindings용이다. macOS·iOS용 사전 빌드 파일은 이 릴리스에서 확인되지 않았다.

[rusqlite 기능 목록](https://docs.rs/crate/rusqlite/0.43.0/features) · [libsqlite3-sys 빌드 코드](https://github.com/rusqlite/rusqlite/blob/v0.43.0/libsqlite3-sys/build.rs) · [OpenSSL 번들 빌드](https://docs.rs/openssl/latest/openssl/#vendored) · [SQLite3MC v2.7.1 배포본](https://github.com/utelle/SQLite3MultipleCiphers/releases/tag/v2.7.1)

보안 업데이트는 번들 소스의 잠금 버전 또는 외부 라이브러리의 배포 버전을 갱신하고 대상별로 다시 빌드해 반영한다. SQLCipher는 키 설정 후 `cipher_version`, `cipher_provider`, 제공자가 버전을 보고하는 경우 `cipher_provider_version`을 기록한다. 현재 S01 출력은 엔진 버전만 기록한다. SQLite3MC의 엔진 버전은 `sqlite3mc_version()`으로 확인한다. [SQLCipher PRAGMA](https://www.zetetic.net/sqlcipher/sqlcipher-api/#pragma-cipher_provider_version) · [SQLite3MC 버전 조회](https://utelle.github.io/SQLite3MultipleCiphers/docs/configuration/config_sql_functions/#function-sqlite3mc_version)

### 유료·비공개 앱 배포

- **SQLCipher Community Edition**은 유료·비공개 배포가 가능하다. 배포본에 해당 버전의 저작권 고지, BSD 계열 라이선스 전문과 면책 조항을 제공한다. Commercial Edition은 별도 구독이며 주문에 지정된 앱·플랫폼에 통합한 바이너리를 계약에 따라 재배포한다. [Community 배포 지침](https://www.zetetic.net/sqlcipher/community/#license) · [4.20.0 라이선스 원문](https://github.com/sqlcipher/sqlcipher/blob/v4.20.0/LICENSE.md) · [Commercial 계약](https://www.zetetic.net/sqlcipher/license/SQLCIPHER_COMMERCIAL_EDITION_LICENSE.pdf)
- **SQLite3MC**도 유료·비공개 배포가 가능하다. MIT 저작권과 허가 고지를 포함한다. [SQLite3MC 라이선스](https://github.com/utelle/SQLite3MultipleCiphers/blob/v2.7.1/LICENSE)
- **OpenSSL 3.6.3**을 정적 링크하거나 DLL로 동봉하는 배포본에는 Apache-2.0 전문과 적용되는 고지를 포함한다. [OpenSSL 3.6.3 라이선스](https://github.com/openssl/openssl/blob/openssl-3.6.3/LICENSE.txt)

배포 전에 실제 패키지를 기준으로 Rust 바인딩, 암호화 제공자, SQLite3MC 통합 소스의 하위 구성 요소와 선택적 ICU 등 포함된 항목의 버전·고지를 확인한다. 고지는 앱의 라이선스 화면이나 배포본에 동봉한 문서에서 열람할 수 있게 한다. [SQLite3MC 통합 소스 구성 요소](https://docs.rs/sqlite3mc-src/latest/sqlite3mc_src/)

### 후속 검증과 전환 기준

**채택 전에는 두 가지를 우선 확인한다.**

1. **Windows·macOS Tauri 패키지 실행.** macOS에서 잠금 버전으로 S01을 재현한다. 두 OS의 Tauri release 빌드에서 지원 CPU별 링크 의존성을 확인한다. 개발 도구가 없는 환경에 패키지를 설치한 뒤 합성 DB를 저장하고 재실행해 읽는다. [Tauri 빌드 전제](https://v2.tauri.app/start/prerequisites/)
2. **강제 종료 복구와 파일 보호.** 제품의 `journal_mode`, `synchronous`, `temp_store` 설정으로 커밋 전후에 프로세스를 종료한다. 마지막 커밋 보존과 미커밋 변경 소실을 확인한다. 실제 생성된 WAL·롤백 저널·임시 파일에 합성 본문이 평문으로 남는지도 검사한다.

   SQLCipher는 일부 디스크 임시 파일이 평문일 수 있으므로 메모리 임시 저장 설정을 확인한다. SQLite3MC 2.6.0 이상은 기본 빌드에서 암호화된 DB 연결의 임시 파일을 별도 키로 암호화해 기밀성을 보호한다. [SQLCipher 파일 보호](https://www.zetetic.net/sqlcipher/design/#database-encryption-and-temporary-files) · [SQLite3MC 임시 파일](https://utelle.github.io/SQLite3MultipleCiphers/docs/architecture/arch_temp_files/)

**필요할 때는 다음 경로를 검증한다.**

- **iOS·Android 확장.** iOS는 Xcode SDK와 기기·시뮬레이터 타깃별 소스 링크를, Android는 NDK와 지원 ABI별 소스 링크 또는 AAR의 네이티브 심볼·패키징을 확인한다. 지원 판정은 설치한 앱에서 합성 DB를 저장하고 재실행해 읽는 결과를 기준으로 한다.
- **SQLite3MC 전환.** 필수 대상의 빌드·배포, 데이터 보존 또는 보안 업데이트 문제가 SQLCipher 경로에서 해결되지 않으면 SQLite3MC를 비교한다. 각 엔진의 초기화·버전 조회를 사용해 Rust S01의 같은 인수 조건을 검증하고, 소스·바인딩·링크 설정의 갱신 담당을 정한다.
- **기존 DB 인계.** 원본 엔진에서 WAL 체크포인트를 완료하고 연결을 닫은 복사본으로 양방향 쓰기와 재열기를 검증한다. 원본은 보존한다. 기기 독립 백업은 S05에서 복구 키로 다른 기기에 자료와 참조를 복원해 확인한다. [SQLite WAL 파일](https://www.sqlite.org/wal.html#the_wal_file) · [S05 복원 기준](../../../docs/architecture/overview.md#선행-검증과-상세-결정)

두 후보가 필수 검증을 통과하고 성능이 선택을 좌우할 때, 같은 장비·데이터·저널 및 동기화 설정에서 첫 DB 열기 시간, 저장 시간, 파일 크기를 비교한다.

## 결과 범위

2026-12-10에 Windows 11 25H2 x64(빌드 26200.10248), Rust 1.100.0, SQLCipher 4.20.0 Community에서 `all`을 실행해 S01~S03 통과와 종료 코드 0을 확인했다. 첫 디버그 빌드에 OpenSSL의 PDB 관련 `LNK4099` 경고가 있었고, 빌드와 실행은 성공했다.

macOS Keychain 연동 코드는 포함돼 있으며, macOS에서의 빌드·실행 결과는 아직 없다.

이 실험은 Windows와 macOS의 로컬 환경을 대상으로 한다. 이미지 교체 실패는 SQLite 참조 갱신이 실패하는 경우를 재현한다. 실제 장치 중단·전원 손실과 Tauri 제품 앱의 저장 경로, iOS·Android에서의 빌드 및 실행은 별도 검증 범위다.
