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

**이 스파이크의 기본 구성은 SQLCipher Community Edition과 `rusqlite`의 `bundled-sqlcipher-vendored-openssl`이다.** 같은 `Cargo.lock`으로 빌드할 소스를 고정하고, 앱 배포 시 외부 OpenSSL DLL을 따로 관리할 필요를 줄인다. 첫 빌드 시간과 네이티브 Perl 같은 빌드 도구가 필요한 점은 이 구성의 비용이다. SQLite3MC는 SQLCipher의 빌드·배포·호환성 문제가 해결되지 않을 때 비교할 대안이다.

### 암호화 구현과 DB 파일 형식

| 항목 | SQLCipher | SQLite3 Multiple Ciphers (SQLite3MC) |
| --- | --- | --- |
| 암호화 연산 | SQLCipher가 SQLite 페이지의 암호화와 무결성 검사를 관리한다. AES·HMAC 연산은 선택한 암호화 라이브러리(OpenSSL, Apple Security Framework 등)가 수행한다. | ChaCha20-Poly1305와 SQLCipher 호환 모드 등의 연산 구현을 C 소스에 포함한다. SQLite3MC 자체의 빌드에는 OpenSSL이나 Perl이 필요 없다. |
| Rust 연결 | `rusqlite`에서 번들 빌드 또는 이미 빌드된 SQLCipher에 연결할 수 있다. | `sqlite3mc-src`는 C 소스와 헤더를 제공한다. `rusqlite`에 연결하려면 C 소스의 컴파일과 링크를 별도로 구성해야 한다. |
| DB 파일 호환성 | 같은 SQLCipher 파일 형식과 암호화 설정으로 다른 OS에서도 DB를 열 수 있는지 확인한다. | SQLCipher 4 파일 호환에는 SQLite3MC의 `sqlcipher` 모드, `legacy=4`, 원본과 일치하는 페이지 크기·키 파생 설정이 필요하다. 이전 CLI 실험은 `chacha20` 모드였으므로 SQLCipher로 그 파일을 직접 열 수 없다. |

SQLite3MC의 `sqlcipher`는 **DB 파일 호환 모드**이고, 아래 `rusqlite`의 `sqlcipher`는 **외부 SQLCipher 라이브러리에 연결하는 Cargo 기능**이다. 두 기능의 이름이 같아도 설정하는 대상이 다르다.

[SQLCipher 설계](https://www.zetetic.net/sqlcipher/design/) · [SQLite3MC 암호화 방식](https://utelle.github.io/SQLite3MultipleCiphers/docs/ciphers/cipher_overview/) · [SQLite3MC의 SQLCipher 호환 모드](https://utelle.github.io/SQLite3MultipleCiphers/docs/ciphers/cipher_sqlcipher/) · [sqlite3mc-src 문서](https://docs.rs/sqlite3mc-src/latest/sqlite3mc_src/)

### Windows의 SQLCipher 빌드 의존성

세 이름은 [Cargo.toml](Cargo.toml)의 `rusqlite` 의존성에 지정하는 Cargo 기능(`features`)이다.

| `rusqlite` 기능 | Cargo가 소스에서 빌드하는 것 | 프로젝트가 별도로 준비하는 것 |
| --- | --- | --- |
| `bundled-sqlcipher-vendored-openssl` | SQLCipher와 OpenSSL | MSVC 등 네이티브 빌드 도구와 Perl. 이 실험의 Strawberry Perl은 OpenSSL을 빌드할 때만 필요하다. |
| `bundled-sqlcipher` | SQLCipher | Windows에서 대상 CPU와 MSVC 툴체인에 맞는 OpenSSL 개발 라이브러리와 헤더. 미리 빌드된 OpenSSL을 사용하면 이 단계에서 Perl이 필요 없다. |
| `sqlcipher` | 해당 없음. 미리 빌드된 SQLCipher에 링크한다. | 대상에 맞게 미리 빌드한 SQLCipher 네이티브 라이브러리. 호환 배포본이 없다면 별도로 빌드한다. |

- **외부 OpenSSL에 링크할 때** `bundled-sqlcipher`는 Windows에서 `OPENSSL_DIR` 또는 `OPENSSL_LIB_DIR`와 `OPENSSL_INCLUDE_DIR`로 라이브러리와 헤더를 찾을 수 있다. 현재 `libsqlite3-sys` 0.40.0은 이 경로에서 `libcrypto`에 동적 링크하므로 호환되는 DLL을 배포해야 한다. macOS에서 OpenSSL을 지정하지 않은 구성은 시스템 Security Framework를 사용할 수 있다.
- **외부 SQLCipher에 링크할 때** `sqlcipher` 기능이 가져오는 것은 Rust 바인딩이다. SQLCipher 소스·라이브러리와 OpenSSL은 별도로 준비한다. Windows 동적 링크에서는 앱 빌드에 SQLCipher 임포트 라이브러리(`.lib`), 앱 배포에 SQLCipher DLL이 필요하다. SQLCipher DLL이 OpenSSL에 동적 링크돼 있으면 호환되는 `libcrypto` DLL도 배포한다. 라이브러리·헤더 위치는 `SQLCIPHER_LIB_DIR`와 `SQLCIPHER_INCLUDE_DIR`로 지정할 수 있고, 호환되는 정적 SQLCipher 라이브러리가 있으면 `SQLCIPHER_STATIC=1`로 정적 링크를 요청할 수 있다.

[rusqlite 0.43.0 기능 목록](https://docs.rs/crate/rusqlite/0.43.0/features) · [rusqlite 빌드 문서](https://github.com/rusqlite/rusqlite#notes-on-building-rusqlite-and-libsqlite3-sys) · [libsqlite3-sys 0.40.0 빌드 코드](https://docs.rs/crate/libsqlite3-sys/0.40.0/source/build.rs)

### 멀티플랫폼 빌드와 버전 확인

- **번들 방식**은 [Cargo.lock](Cargo.lock)의 `openssl-src 300.6.1+3.6.3`으로 현재 OpenSSL **3.6.3 소스**를 고정한다. Windows x64, macOS ARM64 등 각 대상에서 `cargo build --locked`로 그 대상에서 사용할 바이너리를 컴파일한다. 번들 OpenSSL의 보안 업데이트는 잠금 파일을 갱신하고 배포 대상을 다시 빌드해 반영한다. [Cargo의 `--locked` 옵션](https://doc.rust-lang.org/cargo/commands/cargo-build.html#option-cargo-build---locked)
- **외부 OpenSSL 방식**은 대상별로 같은 릴리스의 호환 라이브러리를 준비하고, 실제 배포 DLL 버전도 함께 관리한다. OpenSSL 3.0 이후 메이저 버전이 달라지면 API·ABI 호환성이 보장되지 않는다. 이것은 앱과 네이티브 라이브러리의 호환성 문제다. DB 파일 호환성은 암호화 형식과 설정을 기준으로 따로 검증한다. [OpenSSL 버전 정책](https://www.openssl-library.org/policies/releasestrat/)
- **실제 연결 확인**에는 키를 설정한 뒤 `PRAGMA cipher_version`, `PRAGMA cipher_provider`, `PRAGMA cipher_provider_version`을 사용한다. 현재 S01 출력에는 SQLCipher 엔진 버전만 포함된다. 잠금 파일의 OpenSSL 소스 버전과 실행 중 연결에서 확인한 암호화 라이브러리 버전은 각각 기록한다. [SQLCipher PRAGMA 문서](https://www.zetetic.net/sqlcipher/sqlcipher-api/#pragma-cipher_provider_version)

### 유료 앱 배포와 라이선스

두 후보 모두 유료·비공개 앱에 사용할 수 있다. 배포할 때는 실제로 포함한 버전의 저작권 고지와 라이선스 원문을 앱의 오픈소스 라이선스 화면이나 동봉 문서에 제공한다.

- **SQLCipher Community Edition**은 BSD 계열 조건에 따라 저작권 고지, 라이선스 전문, 면책 조항을 제공한다. 유료 앱에서도 Community Edition 조건을 충족하면 Commercial Edition 구매 없이 배포할 수 있다. [Zetetic Community Edition 배포 지침](https://www.zetetic.net/sqlcipher/community/#license)
- **SQLite3MC**는 MIT 조건에 따라 저작권과 허가 고지를 포함하고, 함께 배포되는 바인딩과 구성 요소의 라이선스도 확인한다. **OpenSSL**을 실행 파일에 링크하거나 DLL로 배포하는 경우에는 해당 OpenSSL 버전의 고지도 포함한다. [SQLite3MC 라이선스](https://github.com/utelle/SQLite3MultipleCiphers/blob/main/LICENSE) · [sqlite3mc-src 구성 요소](https://docs.rs/sqlite3mc-src/latest/sqlite3mc_src/) · [OpenSSL 라이선스](https://openssl-library.org/source/license/index.html)

### 검증 상태와 후속 비교 기준

Windows에서는 **SQLCipher 4.20.0 Community를 연결한 Rust S01**이 통과했다. SQLite3MC는 **Windows CLI에서 ChaCha20으로 수행한 예비 검증**까지 확인했다. 외부 OpenSSL에 링크하는 설정, 사전 빌드 SQLCipher에 링크하는 설정, SQLite3MC의 Rust 빌드와 실제 SQLCipher DB 교차 읽기·쓰기는 미검증이다.

| 확인 항목 | 확인할 결과 |
| --- | --- |
| 빌드·배포 재현 | macOS에서 같은 `Cargo.lock`과 Rust S01로 빌드·실행하고 실제 엔진과 암호화 라이브러리 버전을 기록한다. Windows 외부 DLL 방식은 빌드 도구가 없는 환경에서 배포본 실행도 확인한다. iOS·Android 지원은 설치한 앱에서 암호화 DB를 열고 앱 재실행 후 읽는 결과로 판단한다. |
| 비정상 종료와 저널 | 현재 S01의 제약 위반 롤백에 더해, 제품의 저널 모드에서 쓰기 중 프로세스를 종료한 뒤 마지막 커밋이 남는지 확인한다. 생성된 `-wal`, `-journal`, 디스크 임시 파일에 합성 본문이 평문으로 남는지도 확인한다. |
| 엔진 전환과 백업 | 기존 DB를 유지해야 할 때는 복사본으로 엔진·버전·암호화 설정을 기록하고 양방향 읽기·쓰기를 검증한다. 실패 시 원본을 보존한다. 기기 독립 백업 복원은 S05에서 확인한다. |

[SQLCipher 저널 설계](https://www.zetetic.net/sqlcipher/design/) · [SQLite3MC WAL 문서](https://utelle.github.io/SQLite3MultipleCiphers/docs/architecture/arch_vfs/) · [S05 복원 기준](../../../docs/architecture/overview.md#선행-검증과-상세-결정)

SQLite3MC를 대안으로 검토할 때는 같은 Rust S01으로 비교한다. 두 후보가 빌드·데이터 보존 기준을 모두 충족하고 성능이 선택을 좌우하는 경우, 동일한 장비와 데이터에서 첫 DB 열기 시간, 저장 시간, 파일 크기를 비교한다.

## 결과 범위

2026-12-10에 Windows 11 25H2 x64(빌드 26200.10248), Rust 1.100.0, SQLCipher 4.20.0 Community에서 `all`을 실행해 S01~S03 통과와 종료 코드 0을 확인했다. 첫 디버그 빌드에 OpenSSL의 PDB 관련 `LNK4099` 경고가 있었고, 빌드와 실행은 성공했다.

macOS Keychain 연동 코드는 포함돼 있으며, macOS에서의 빌드·실행 결과는 아직 없다.

이 실험은 Windows와 macOS의 로컬 환경을 대상으로 한다. 이미지 교체 실패는 SQLite 참조 갱신이 실패하는 경우를 재현한다. 실제 장치 중단·전원 손실과 Tauri 제품 앱의 저장 경로, iOS·Android에서의 빌드 및 실행은 별도 검증 범위다.
