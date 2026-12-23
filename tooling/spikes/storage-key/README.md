# 하루 이야기 저장·키 스파이크

별도 실행 폴더의 합성 일기와 사진으로 암호화 DB, 암호화해 저장한 사진, OS 키 저장소, 기기 간 백업 복원과 사진 디코딩을 검증한다. Rust가 DB를 직접 열고, S06의 Vue 화면은 Rust CLI가 만든 미리보기와 오류를 표시한다.

## OS별 구현 경로

Windows와 macOS는 [Rust CLI](src/main.rs)를 공유한다. CLI에서 OS별 API를 호출하는 부분은 S03의 키 저장소와 S06의 HEIC 디코더다. 빌드에 필요한 도구는 [CLI 준비 절차](#cli)를 따른다.

| 항목 | 공통 처리 | Windows | macOS |
| --- | --- | --- | --- |
| S01 암호화 DB | [`storage::sqlite`](src/storage/sqlite.rs)가 `rusqlite`로 합성 DB를 쓰고, 새 프로세스에서 기록을 읽고 저장 실패 후에도 마지막으로 저장된 기록을 읽을 수 있는지 확인한다. | 번들 SQLCipher·OpenSSL | 번들 SQLCipher·OpenSSL |
| S02 암호화 이미지 | [`storage::images::run_with_report`](src/storage/images.rs)가 AES-256-GCM으로 이미지를 암호화하고, SQLCipher DB의 참조와 교체 실패 후 보존을 검증한다. | 공통 Rust 경로 | 공통 Rust 경로 |
| S03 OS 키 저장소 | [`key_store::SystemKeyStore`](src/key_store.rs)를 통해 키를 저장하고 새 프로세스에서 DB를 연 뒤 키를 삭제한다. | Windows 자격 증명 관리자 API `CredWriteW`, `CredReadW`, `CredDeleteW` | `security-framework`를 통한 macOS Keychain |
| S05 백업·복원 | [`storage::backup`](src/storage/backup.rs)이 별도 복구 키로 백업을 만들고, 복원한 SQLCipher DB와 암호화 사진을 재조회한다. | 공통 Rust 경로 | 공통 Rust 경로 |
| S06 사진 디코딩 | [`storage::photos`](src/storage/photos.rs)가 JPEG·PNG·WebP를 Rust `image`로 읽고 HEIC를 OS별 디코더에 넘긴다. 암호화해 저장한 사진을 다시 읽고 방향과 네 모서리의 색 배치를 확인한다. | [`photos_windows::decode_heic`](src/storage/photos_windows.rs)가 COM을 통해 WIC의 HEIC 디코더를 사용한다. | [`photos_macos::decode_heic`](src/storage/photos_macos.rs)가 `swift`로 Image I/O를 호출하고 방향이 적용된 PNG를 돌려받는다. |
| S06 화면 표시 | [Tauri 데모](#s06-tauri)가 Rust에서 PNG로 변환, WebView에서 PNG로 변환, HEIC 그대로 표시를 비교한다. CLI에서 다시 읽은 사진의 미리보기와 오류도 표시할 수 있다. | Tauri WebView2 | Tauri WKWebView |

## CLI

**실행 위치는 `haru-story` 저장소 루트다.** 루트 `README.md`, `package.json`, `tooling/`이 함께 있는 폴더다. 아래 Cargo·CLI·Vite·Tauri 예제의 상대 경로는 모두 이 위치를 기준으로 한다.

저장소 안의 하위 폴더에서 터미널을 열었다면, 실행 전에 루트로 이동한다.

```powershell
Set-Location -LiteralPath (git rev-parse --show-toplevel)
```

```sh
cd "$(git rev-parse --show-toplevel)"
```

Rust와 대상용 C 빌드 도구가 필요하다. Windows는 MSVC C++ Build Tools와 네이티브 Perl, macOS는 Xcode Command Line Tools, Perl 및 make를 사용한다. 첫 빌드에서 Cargo가 SQLCipher와 OpenSSL 소스를 받아 컴파일한다. [rusqlite 빌드 문서](https://github.com/rusqlite/rusqlite#notes-on-building-rusqlite-and-libsqlite3-sys) · [OpenSSL 빌드 전제](https://docs.rs/openssl/latest/openssl/#vendored)

### Windows x64 — Strawberry Perl 준비

아래 PowerShell 예제는 Strawberry Perl 5.42.3.1 Portable ZIP을 `tooling/spikes/storage-key/target/tools/`에 내려받고 공식 SHA-256을 확인한 뒤 압축을 푼다. 검증된 ZIP과 압축을 푼 Perl은 다음 실행에 재사용한다. `OPENSSL_SRC_PERL`은 현재 PowerShell 세션에서만 적용되며, 시스템 설치나 전역 `PATH` 변경이 필요 없다. [Strawberry Perl 공식 배포본과 SHA-256](https://strawberryperl.com/)

```powershell
$toolsDir = 'tooling/spikes/storage-key/target/tools'
$release = 'https://github.com/StrawberryPerl/Perl-Dist-Strawberry/releases/download/SP_54231_64bit'
$archive = 'strawberry-perl-5.42.3.1-64bit-portable.zip'
$expectedSha256 = '6a081a811781c30aca51dbc036afd93092af91e3297901f02c17043795a10690'
$zip = Join-Path $toolsDir $archive
$perlDir = Join-Path $toolsDir 'strawberry'
$perl = Join-Path $perlDir 'perl/bin/perl.exe'

if (!(Test-Path -LiteralPath $perl -PathType Leaf)) {
    New-Item -ItemType Directory -Path $perlDir -Force -ErrorAction Stop | Out-Null
    if (!(Test-Path -LiteralPath $zip -PathType Leaf) -or
        (Get-FileHash -Algorithm SHA256 -LiteralPath $zip).Hash -ne $expectedSha256) {
        $download = "$zip.download"
        curl.exe --fail --location --output $download "$release/$archive"
        if ($LASTEXITCODE -ne 0) { throw 'Strawberry Perl download failed.' }
        if ((Get-FileHash -Algorithm SHA256 -LiteralPath $download).Hash -ne $expectedSha256) {
            throw 'Strawberry Perl SHA-256 mismatch.'
        }
        Move-Item -LiteralPath $download -Destination $zip -Force -ErrorAction Stop
    }
    tar.exe -xf $zip -C $perlDir
    if ($LASTEXITCODE -ne 0) { throw 'Strawberry Perl extraction failed.' }
}
$env:OPENSSL_SRC_PERL = (Resolve-Path -LiteralPath $perl -ErrorAction Stop).Path
& $env:OPENSSL_SRC_PERL -V:archname
```

`archname`이 `MSWin32`로 시작하면 같은 PowerShell에서 아래 빌드 명령을 실행한다. 새 터미널을 열면 위 블록을 다시 실행해 변수만 설정한다. `target/`을 정리한 경우에는 다운로드부터 다시 진행된다. 이미 Windows용 네이티브 Perl이 있다면 `OPENSSL_SRC_PERL`에 그 실행 파일의 절대 경로를 지정해도 된다.

### 빌드

```sh
cargo build --locked --manifest-path tooling/spikes/storage-key/Cargo.toml --target-dir tooling/spikes/storage-key/target
```

`--manifest-path`는 스파이크의 Cargo 프로젝트를 선택하고, `--locked`는 `Cargo.lock` 변경 없이 빌드한다. `--target-dir`는 아래 직접 실행 예제와 같은 위치에 실행 파일을 만든다. Windows에서는 `tooling/spikes/storage-key/target/debug/haru-storage-spike.exe`, macOS에서는 같은 경로의 `haru-storage-spike`를 사용한다.

### 처음 실행할 때

먼저 [S01-S03의 `all`](#s01-s03)을 실행해 이 기기에서 DB, 이미지 암호화, OS 키 저장소가 동작하는지 확인한다. 이후 [S05](#s05)로 같은 OS에서 백업·복원을, [S06](#s06)으로 암호화해 저장한 사진을 다시 읽는 검사를 실행한다. CLI는 재실행 검증에서 자기 실행 파일을 새 프로세스로 시작한다. 앱에서 실험을 연결할 때는 라이브러리 진입점인 [`src/lib.rs`](src/lib.rs)를 참고한다.

### 명령과 인자

| 명령 | 실행 범위 |
| --- | --- |
| `all` 또는 인자 생략 | S01·S02·S03 연속 실행 |
| `s01`, `s02`, `s03` | 해당 실험만 실행 |
| [`s05 export`, `restore`, `verify`, `check`](#s05) | 암호화 백업 생성·복원·검증 |
| [`s06 prepare`, `verify`](#s06) | 사진을 암호화해 저장하고, 다시 읽어 미리보기 생성 |

스파이크는 명령 뒤에 **위치 인자**를 받는다. 아래 표에서 `<…>`는 넣어야 하는 값, `[…]`는 생략 가능한 값이다. 실제 명령에 괄호를 입력할 필요는 없다. `cargo run`으로 실행할 때는 Cargo 옵션을 `--` 앞에, 스파이크 명령과 인자를 `--` 뒤에 둔다. 전용 `--help` 옵션은 없으며, 잘못된 인자를 주면 사용법을 출력하고 종료 코드 1을 반환한다.

CLI에 넘기는 상대 경로는 **명령을 실행하는 터미널의 현재 폴더**를 기준으로 한다. 아래 예제는 저장소 루트 기준이다. 받은 백업을 다른 폴더나 USB에 두었다면 따옴표로 감싼 절대 경로를 사용한다. 경로에 공백이 있을 때도 따옴표로 감싼다.

## S01-S03

암호화 DB, 관리 이미지, OS 키 저장소를 확인한다. [저장소 루트](#cli)에서 실행한다.

```sh
cargo run --locked --offline --manifest-path tooling/spikes/storage-key/Cargo.toml --target-dir tooling/spikes/storage-key/target -- all
```

위 `cargo run` 명령은 Windows와 macOS에서 모두 사용할 수 있다. 마지막 인자를 `s01`, `s02`, `s03`으로 바꾸면 해당 실험만 실행한다. `--offline`은 Cargo가 네트워크에 접속하지 않게 하므로 [앞의 빌드](#cli)를 먼저 마친다.

이미 빌드한 실행 파일을 직접 실행하려면 저장소 루트에서 현재 OS에 해당하는 예제 하나를 선택한다. Windows 실행 파일은 `.exe`로 끝나고, macOS 실행 파일은 확장자가 없다.

**Windows · PowerShell**

```powershell
.\tooling\spikes\storage-key\target\debug\haru-storage-spike.exe all
```

**macOS · zsh**

```sh
./tooling/spikes/storage-key/target/debug/haru-storage-spike all
```

`cargo run`으로 이미 `통과 3개, 실패 0개`를 확인했다면 직접 실행 명령을 추가로 실행할 필요가 없다.

CLI는 단계별 `PASS`·`FAIL`과 통과·실패 합계를 출력한다. 아래는 정상 실행 결과의 일부다.

```text
하루 이야기 저장·키 검증 (Windows x86_64)
S01 암호화 DB
  PASS 암호화 DB 생성 (SQLCipher 4.20.0 community)
결과 | 통과 3개, 실패 0개
```

S01~S03은 통과 시 종료 코드 0, 실패 시 1을 반환한다. CLI가 만든 합성 자료는 실행이 끝날 때 정리된다. S03은 자식 프로세스가 실패해도 이번에 만든 테스트 키의 삭제를 시도한다.

### 통과 기준

| 항목 | 확인하는 동작 |
| --- | --- |
| S01 | SQLCipher가 버전을 반환한다. 별도 프로세스에서 정상 키로 읽을 수 있고 키가 없거나 잘못되면 읽기가 실패한다. 저장에 실패해도 마지막으로 저장된 기록을 다시 읽을 수 있다. |
| S02 | 복호화한 이미지가 원본과 바이트 단위로 일치하고, 잘못된 키와 변조된 이미지가 거부된다. 새 이미지를 준비한 뒤 참조 변경이 실패하면, DB를 다시 열었을 때 기존 이미지가 계속 조회된다. |
| S03 | 별도 프로세스에서 OS 저장소의 키를 읽어 합성 DB를 복호화한다. 테스트 키를 삭제한 뒤 같은 읽기 경로가 키 누락을 반환하고 DB 파일의 내용이 유지된다. |

[F03 통과 기준](../../../docs/02-definition/design/architecture.md#선행-검증과-상세-결정)

이전 CLI에서 S01의 틀린 키 시나리오는 SQLCipher의 `hmac check failed for pgno=1` 및 페이지 복호화 오류를 표시했다. 해당 읽기에서 `SQLITE_NOTADB`를 반환하면 의도한 거부로 판정한다. 현재 CLI는 이 검증이 통과하면 `PASS`만 표시하고, 자식 프로세스가 실제로 실패하면 원본 진단을 `FAIL`에 포함한다. [SQLCipher 페이지 무결성 검사](https://www.zetetic.net/sqlcipher/design/)

## S05

Windows와 macOS에서 만든 암호화 백업을 교환해 복원한다.

| 명령 | 인자 | 동작 |
| --- | --- | --- |
| `s05 export` | `<새 백업 파일> <새 복구 키 파일>` | 현재 OS를 식별할 수 있는 합성 자료로 암호화 백업과 별도의 32바이트 복구 키 파일을 생성한다. 두 파일의 부모 폴더가 있어야 하며 기존 파일을 덮어쓰지 않는다. |
| `s05 restore` | `<받은 백업 파일> <대응하는 복구 키 파일> <대상 폴더>` | 입력 파일을 검증한 뒤 대상 폴더를 필요하면 만든다. 첫 복원은 `default`, 다음 복원은 `restored-…` 보관함 이름을 출력한다. |
| `s05 verify` | `<대상 폴더> <보관함 이름> <생성 OS> [새 PNG 경로]` | `restore`가 출력한 이름으로 보관함을 연다. 생성 OS는 `windows` 또는 `macos`를 사용한다. PNG 경로를 생략하면 결과만 출력한다. 지정하면 이미 존재하는 부모 폴더에 새 PNG를 저장한다. |
| `s05 check` | 없음 | 복구 키가 없거나 잘못된 경우, 백업 손상, 지원하지 않는 버전, 필수 사진 누락·손상, 쓰기 실패를 재현한다. 복원이 거부되고 기존 자료와 잠금 상태가 유지되는지 확인한다. |

### 1. 같은 OS에서 먼저 왕복 확인

각 OS의 [저장소 루트](#cli)에서 해당 블록을 실행한다. CLI 실행 파일이 없으면 먼저 같은 절의 공통 빌드 명령을 실행한다. 명령이 새 실험 폴더 하나에 `.backup`과 `.key`를 만들고, 같은 폴더 아래에 복원한다. 끝에 `PASS`가 나오면 해당 OS의 자체 왕복이 통과한 것이다. 두 OS에서 서로 기다릴 필요 없이 각각 실행할 수 있다.

**Windows → Windows** · PowerShell

```powershell
$spike = 'tooling/spikes/storage-key'
$cli = (Resolve-Path "$spike/target/debug/haru-storage-spike.exe" -ErrorAction Stop).Path
$run = "$spike/target/s05-windows-$([guid]::NewGuid().ToString('N'))"
New-Item -ItemType Directory $run -ErrorAction Stop | Out-Null
Write-Host "S05: $run"
& $cli s05 export "$run/windows.backup" "$run/windows.key"
if ($LASTEXITCODE -eq 0) {
    $slot = & $cli s05 restore "$run/windows.backup" "$run/windows.key" "$run/restored"
    if ($LASTEXITCODE -eq 0) {
        & $cli s05 verify "$run/restored" $slot windows "$run/photo.png"
    }
}
```

**macOS → macOS** · zsh

```sh
spike=tooling/spikes/storage-key
cli="$PWD/$spike/target/debug/haru-storage-spike"
run="$(mktemp -d "$spike/target/s05-macos.XXXXXXXX")" &&
  printf 'S05: %s\n' "$run" &&
  "$cli" s05 export "$run/macos.backup" "$run/macos.key" &&
  slot=$("$cli" s05 restore "$run/macos.backup" "$run/macos.key" "$run/restored") &&
  "$cli" s05 verify "$run/restored" "$slot" macos "$run/photo.png"
```

출력된 `S05:` 경로에서 복원한 합성 사진 `photo.png`를 열 수 있다. 교차 복원에 필요한 파일은 같은 경로의 `<생성 OS>.backup`과 `<생성 OS>.key` 두 개다.

### 2. 준비된 백업 파일로 복원 확인

암호화된 백업은 USB나 공유 폴더로 옮기고, 대응하는 복구 키 파일은 별도로 전달한다. 복원할 파일은 **복원할 기기의 `tooling/spikes/storage-key/target/` 바로 아래**에 둔다. Windows에는 `macos.backup`과 `macos.key`를 둔다. macOS에는 `windows.backup`·`windows.key`와 `macos.backup`·`macos.key` 두 쌍을 둔다. 기기 간에 옮긴 백업은 출발지와 도착지에서 SHA-256을 비교한다. Windows는 `Get-FileHash -Algorithm SHA256 <백업 경로>`, macOS는 `shasum -a 256 <백업 경로>`를 사용한다. 이 폴더는 Git에서 제외된다.

위 위치에 파일을 둔 뒤 [저장소 루트](#cli)에서 현재 OS의 예제를 실행한다. `restore`가 새 대상 폴더를 만들며, `verify`의 OS 인자는 백업을 **만든** OS다. 각 복원은 독립적으로 판정한다.

**macOS → Windows** · PowerShell

```powershell
$spike = 'tooling/spikes/storage-key'
$cli = (Resolve-Path "$spike/target/debug/haru-storage-spike.exe" -ErrorAction Stop).Path
$backup = (Resolve-Path -LiteralPath "$spike/target/macos.backup" -ErrorAction Stop).Path
$key = (Resolve-Path -LiteralPath "$spike/target/macos.key" -ErrorAction Stop).Path
$target = "$spike/target/s05-from-macos-$([guid]::NewGuid().ToString('N'))"
$slot = & $cli s05 restore $backup $key $target
if ($LASTEXITCODE -eq 0) {
    & $cli s05 verify $target $slot macos "$target/photo.png"
}
```

**Windows → macOS 및 macOS → macOS** · zsh

준비된 두 쌍을 각각 새 폴더에 복원하고 재조회한다. 백업별로 `PASS windows`와 `PASS macos`를 확인한다.

```sh
(
  spike=tooling/spikes/storage-key
  cli="$PWD/$spike/target/debug/haru-storage-spike"
  failed=0

  for source_os in windows macos; do
    backup="$spike/target/$source_os.backup"
    key="$spike/target/$source_os.key"
    if ! {
      run=$(mktemp -d "$spike/target/s05-from-$source_os.XXXXXXXX") &&
        printf 'S05 %s → macOS: %s\n' "$source_os" "$run" &&
        slot=$("$cli" s05 restore "$backup" "$key" "$run/restored") &&
        "$cli" s05 verify "$run/restored" "$slot" "$source_os" "$run/photo.png"
    }; then
      printf 'FAIL %s → macOS\n' "$source_os" >&2
      failed=1
    fi
  done

  exit "$failed"
)
```

### 3. 기존 보관함 보존 확인

CLI에 `s05 check`를 전달하면 별도의 임시 폴더에서 기존 보관함을 준비해 두고, 복원 성공과 실패 뒤 자료·잠금 보존을 확인한다. 두 OS의 백업을 기다리지 않고 각 OS에서 실행할 수 있다. 실제 두 백업을 한 대상에서 확인하려면, 앞에서 성공한 자체 왕복의 `restored` 폴더를 교차 `restore`의 대상 경로로 넘긴다. 새로 출력된 `restored-…` 슬롯과 기존 `default` 슬롯을 각각 `verify`한다. PNG를 내보낼 때는 두 슬롯에 서로 다른 새 파일 이름을 사용한다.

스파이크는 대상에 별도의 합성 로컬 키 파일과 SQLCipher DB·암호화 관리 사진을 만들고, 잠금 표시가 있는 실험 보관함의 조회를 거부한다. 제품의 OS 키 연동이나 잠금 해제 UX는 별도 검증 대상이다. [S05 인수 기준](../../../docs/02-definition/design/architecture.md#선행-검증과-상세-결정)

## S06

사진을 암호화해 저장한 뒤, 원본을 다른 폴더로 옮겨도 새 프로세스에서 저장된 사진을 다시 읽을 수 있는지 확인한다. 다시 읽은 사진의 방향을 검사하고 미리보기를 만든다. 각 OS의 [저장소 루트](#cli)에서 해당 예제를 실행한다. 실행마다 새 사진 검증 폴더를 만든다. macOS의 HEIC 검증에는 Image I/O를 호출하는 `swift`가 필요하다.

| 명령 | 인자 | 동작 |
| --- | --- | --- |
| `s06 prepare` | `<새 실험 폴더>` | 부모 폴더 아래에 실험 폴더를 만들고, 디코딩에 성공한 사진을 암호화해 저장하고, 파일 경로를 DB에 기록한다. 외부 원본은 다른 폴더로 옮기고, 실패한 형식은 결과에 남긴다. |
| `s06 verify` | `<prepare에서 만든 폴더> <새 미리보기 폴더>` | 새 프로세스가 DB에 기록된 경로에서 사진을 찾아 복호화한다. 사진 데이터가 원본과 일치하고 표시 방향이 올바른지 확인한다. 미리보기 폴더의 부모는 미리 만들어 둔다. PNG와 `results.json`을 남기고 형식 실패가 있으면 종료 코드 1을 반환한다. |

`prepare` 성공 후에는 `verify`까지 실행해야 한다. `prepare`는 디코딩 실패가 있는 형식도 결과에 기록하고, `verify`에서 형식별 통과 여부를 출력한다.

Windows에서 실행한다.

```powershell
$spike = 'tooling/spikes/storage-key'
$cli = (Resolve-Path -LiteralPath "$spike/target/debug/haru-storage-spike.exe" -ErrorAction Stop).Path
$run = "$spike/target/s06-windows-$([guid]::NewGuid().ToString('N'))"
New-Item -ItemType Directory $run -ErrorAction Stop | Out-Null
Write-Host "S06: $run"
& $cli s06 prepare "$run/photos"
if ($LASTEXITCODE -ne 0) {
    throw 'S06 prepare failed.'
} else {
    & $cli s06 verify "$run/photos" "$run/preview"
}
```

macOS에서 실행한다.

```sh
spike=tooling/spikes/storage-key
cli="$PWD/$spike/target/debug/haru-storage-spike"
run="$(mktemp -d "$spike/target/s06-macos.XXXXXXXX")" &&
  printf 'S06: %s\n' "$run" &&
  "$cli" s06 prepare "$run/photos" &&
  "$cli" s06 verify "$run/photos" "$run/preview"
```

정방향 PNG·WebP는 **64×40**, 회전된 JPEG·HEIC는 **40×64**가 예상값이다. 네 모서리의 색 배치를 비교해 방향을 판정한다. 합성 자료는 동일한 네 가지 색을 가진 64×40 이미지에서 Pillow로 JPEG·PNG·WebP를, pillow-heif로 HEIC를 생성했다. JPEG·HEIC에는 90° 시계 방향 회전이 포함돼 있다.

저장된 사진 파일이 없을 때 발생하는 오류를 화면에서 확인하려면, 준비가 끝난 별도 실험에서 `photos/png.enc`를 같은 폴더의 `png.enc.moved`로 옮긴 뒤 새 미리보기 경로로 `s06 verify`를 실행한다. PNG에만 파일을 찾을 수 없다는 오류가 표시되고 나머지 세 형식은 다시 읽을 수 있어야 한다.

<a id="s06-tauri"></a>

### Tauri에서 HEIC 미리보기 비교

**실행 위치는 [저장소 루트](#cli)다.** 처음 한 번 또는 npm 잠금 파일이 바뀌었을 때 루트에서 npm 의존성을 설치한다. Windows PowerShell에서는 `npm.cmd ci`, macOS에서는 `npm ci`를 실행한다. 이 데모는 Tauri 개발 도구와 Rust가 필요하다. Rust 경로의 HEIC 디코딩에는 Windows에서 WIC가 사용할 수 있는 코덱이, macOS에서는 `swift`가 필요하다. [Tauri 개발 환경](https://v2.tauri.app/start/prerequisites/)

**Windows PowerShell**

```powershell
npm.cmd run tauri --workspace=@haru-story/s06-preview -- dev --no-watch -- --locked
```

**macOS zsh**

```sh
npm run tauri --workspace=@haru-story/s06-preview -- dev --no-watch -- --locked
```

명령 하나로 `127.0.0.1:1421`의 Vite 서버와 **S06 사진 미리보기** Tauri 창이 열린다. 데모가 사용할 [HEIC 합성 자료](fixtures/sample.heic)는 Rust 실행 파일에 포함된다. CLI 실행, SQLCipher 빌드, 미리보기 PNG 생성은 필요 없다. 창을 닫거나 실행 터미널에서 `Ctrl+C`로 종료한다.

| 화면 | 검증 경로 |
| --- | --- |
| **Rust에서 PNG로 변환** | Tauri 명령 `s06_rust_png`가 기존 Rust 플랫폼 디코더로 HEIC를 읽고, PNG 바이트를 IPC로 Vue에 보낸다. Vue는 메모리의 PNG Blob을 `<img>`에 표시한다. |
| **WebView에서 PNG로 변환** | Tauri 명령 `s06_original_heic`가 HEIC 원본 바이트를 IPC로 보낸다. Vue가 WebView에서 `heic-to/csp` 1.6.7로 디코딩해 PNG Blob을 만든 뒤 `<img>`에 표시한다. |
| **HEIC 그대로 표시** | 같은 HEIC 바이트를 `image/heic` Blob으로 `<img>`에 바로 전달해 현재 WebView의 직접 표시 여부를 확인한다. |

두 변환 경로의 예상 크기는 **40×64**다. 회전 후 왼쪽 위, 오른쪽 위, 왼쪽 아래, 오른쪽 아래의 색이 파랑·빨강·노랑·초록 순이면 방향이 맞다. 직접 표시는 성공 여부를 따로 표시한다. 데모의 [Vite CSP](preview/vite.config.mjs)는 JavaScript 디코더의 Blob Worker와 두 변환 경로의 Blob 이미지를 허용한다. [Tauri 바이너리 응답](https://v2.tauri.app/develop/calling-rust/#returning-array-buffers) · [heic-to](https://github.com/hoppergee/heic-to)

#### 저장된 사진 다시 읽기 결과 표시하기

[S06 CLI 절차](#s06)로 `results.json`과 PNG를 만든 뒤 **같은 터미널**에서 다시 데모를 시작한다. 기존 데모가 열려 있으면 종료한다. Windows와 macOS 모두 위의 S06 CLI 예제가 설정한 `$run`을 사용한다. 누락 실험을 했다면 새 `verify` 출력 폴더를 지정한다.

```powershell
$env:HARU_S06_PREVIEWS = (Resolve-Path -LiteralPath "$run/preview" -ErrorAction Stop).Path
npm.cmd run tauri --workspace=@haru-story/s06-preview -- dev --no-watch -- --locked
Remove-Item Env:HARU_S06_PREVIEWS
```

```sh
preview_dir="$(cd "$run/preview" && pwd -P)" &&
  HARU_S06_PREVIEWS="$preview_dir" npm run tauri --workspace=@haru-story/s06-preview -- dev --no-watch -- --locked
```

**저장된 사진 다시 읽기 결과** 영역에 CLI가 만든 PNG 미리보기와 형식별 오류가 표시된다. 위의 세 HEIC 카드도 합성 원본으로 각각 실행된다.


## Verification results

| 항목 | Windows x64 | macOS arm64 및 교차 검증 |
| --- | --- | --- |
| S01–S03 | 3개 통과, 실패 0개. SQLCipher DB와 이미지를 다시 읽고 Windows 자격 증명 키를 재조회·삭제하는 동작을 확인했다. | 3개 통과, 실패 0개. 암호화 DB와 이미지를 다시 읽고 실패 시 기존 자료를 유지하는 동작, Keychain 키 재조회·삭제를 확인했다. |
| S05 | Windows → Windows 및 macOS → Windows 복원 통과. 새 보관함과 기존 보관함에서 기록과 사진을 각각 다시 읽었다. `s05 check`에서 기존 자료와 잠금 유지를 확인했다. | macOS → macOS 및 Windows → macOS 복원 통과. 새 보관함과 기존 보관함에서 기록과 사진을 각각 다시 읽었다. `s05 check`에서 기존 자료와 잠금 유지를 확인했다. |
| S06 Rust | 암호화해 저장한 JPEG·PNG·WebP·HEIC를 다시 읽고 방향을 확인했다. HEIF·HEVC 확장이 설치된 Windows 11 25H2에서 확인했다. PNG 파일이 없어도 나머지 사진을 다시 읽었다. | 암호화해 저장한 네 형식을 다시 읽고 방향을 확인했다. PNG 파일이 없어도 나머지 세 형식을 다시 읽었다. |
| S06 Tauri에서 CLI 결과 표시 | WebView2에서 정상 미리보기 네 장, PNG 누락 오류와 나머지 미리보기 세 장을 확인했다. | WKWebView에서 정상 미리보기 네 장, PNG 누락 오류와 나머지 미리보기 세 장을 확인했다. |
| S06 Tauri HEIC 표시 방식 비교 | Rust와 JavaScript 변환 모두 40×64로 표시됐고 네 모서리의 색 위치가 예상과 일치했다. 같은 HEIC 원본의 직접 표시는 실패했다. [Windows 실행 기록](verification/2026-12-15-windows-0372725-s06.md) | Rust·Image I/O 변환, WebView JavaScript 변환, WKWebView 원본 직접 표시 모두 40×64로 표시됐고 네 모서리의 색 위치가 예상과 일치했다. |

S05의 네 생성·복원 조합을 모두 확인했다. Mac에 보관된 기존 macOS 백업의 SHA-256은 Windows 수신 기록과 일치했다. Windows → macOS에 사용한 백업의 Windows 출발지 해시 대조는 남아 있다. 환경, 명령과 관찰 결과는 [2026-12-16 macOS 재검증](verification/2026-12-16-macos-a48f452.md), [2026-12-13 Windows 실행 기록](verification/2026-12-13-windows-5dbe488.md), [2026-12-13 macOS 실행 기록](verification/2026-12-13-macos-6e4747a.md), [Windows 기존 검증 기록](verification/windows-existing-results.md)에 있다. 새 실행은 `verification/`에 날짜·OS·기준 커밋으로 식별되는 파일로 추가하고 이 표를 갱신한다.

실제 장치 중단·전원 손실, Tauri 제품 앱의 저장 경로, iOS·Android 빌드 및 실행은 후속 검증 범위다.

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

보안 업데이트는 번들 소스의 잠금 버전 또는 외부 라이브러리의 배포 버전을 갱신하고 대상별로 다시 빌드해 반영한다. SQLCipher는 키 설정 후 `cipher_version`, `cipher_provider`, 제공자가 버전을 보고하는 경우 `cipher_provider_version`을 기록한다. 현재 S01 출력은 엔진 버전만 기록한다. SQLite3MC의 엔진 버전은 `sqlite3mc_version()`으로 확인한다. [SQLCipher PRAGMA](https://www.zetetic.net/sqlcipher/sqlcipher-api/#cipher_provider_version) · [SQLite3MC 버전 조회](https://utelle.github.io/SQLite3MultipleCiphers/docs/configuration/config_sql_functions/#function-sqlite3mc_version)

### 유료·비공개 앱 배포

- **SQLCipher Community Edition**은 유료·비공개 배포가 가능하다. 배포본에 해당 버전의 저작권 고지, BSD 계열 라이선스 전문과 면책 조항을 제공한다. Commercial Edition은 별도 구독이며 주문에 지정된 앱·플랫폼에 통합한 바이너리를 계약에 따라 재배포한다. [Community 배포 지침](https://www.zetetic.net/sqlcipher/community/) · [4.20.0 라이선스 원문](https://github.com/sqlcipher/sqlcipher/blob/v4.20.0/LICENSE.md) · [Commercial 계약](https://www.zetetic.net/sqlcipher/license/SQLCIPHER_COMMERCIAL_EDITION_LICENSE.pdf)
- **SQLite3MC**도 유료·비공개 배포가 가능하다. MIT 저작권과 허가 고지를 포함한다. [SQLite3MC 라이선스](https://github.com/utelle/SQLite3MultipleCiphers/blob/v2.7.1/LICENSE)
- **OpenSSL 3.6.3**을 정적 링크하거나 DLL로 동봉하는 배포본에는 Apache-2.0 전문과 적용되는 고지를 포함한다. [OpenSSL 3.6.3 라이선스](https://github.com/openssl/openssl/blob/openssl-3.6.3/LICENSE.txt)

배포 전에 실제 패키지를 기준으로 Rust 바인딩, 암호화 제공자, SQLite3MC 통합 소스의 하위 구성 요소와 선택적 ICU 등 포함된 항목의 버전·고지를 확인한다. 고지는 앱의 라이선스 화면이나 배포본에 동봉한 문서에서 열람할 수 있게 한다. [SQLite3MC 통합 소스 구성 요소](https://docs.rs/sqlite3mc-src/latest/sqlite3mc_src/)

### 후속 검증과 전환 기준

**채택 전에는 두 가지를 우선 확인한다.**

1. **Windows·macOS Tauri 패키지 실행.** macOS의 잠금 버전 S01 CLI 실행은 [검증 결과](#verification-results)에 기록했다. 두 OS의 Tauri release 빌드에서 지원 CPU별 링크 의존성을 확인한다. 개발 도구가 없는 환경에 패키지를 설치한 뒤 합성 DB를 저장하고 재실행해 읽는다. [Tauri 빌드 전제](https://v2.tauri.app/start/prerequisites/)
2. **강제 종료 복구와 파일 보호.** 제품의 `journal_mode`, `synchronous`, `temp_store` 설정으로 커밋 전후에 프로세스를 종료한다. 마지막 커밋 보존과 미커밋 변경 소실을 확인한다. 실제 생성된 WAL·롤백 저널·임시 파일에 합성 본문이 평문으로 남는지도 검사한다.

   SQLCipher는 일부 디스크 임시 파일이 평문일 수 있으므로 메모리 임시 저장 설정을 확인한다. SQLite3MC 2.6.0 이상은 기본 빌드에서 암호화된 DB 연결의 임시 파일을 별도 키로 암호화해 기밀성을 보호한다. [SQLCipher 파일 보호](https://www.zetetic.net/sqlcipher/design/) · [SQLite3MC 임시 파일](https://utelle.github.io/SQLite3MultipleCiphers/docs/architecture/arch_temp_files/)

**필요할 때는 다음 경로를 검증한다.**

- **iOS·Android 확장.** iOS는 Xcode SDK와 기기·시뮬레이터 타깃별 소스 링크를, Android는 NDK와 지원 ABI별 소스 링크 또는 AAR의 네이티브 심볼·패키징을 확인한다. 지원 판정은 설치한 앱에서 합성 DB를 저장하고 재실행해 읽는 결과를 기준으로 한다.
- **SQLite3MC 전환.** 필수 대상의 빌드·배포, 데이터 보존 또는 보안 업데이트 문제가 SQLCipher 경로에서 해결되지 않으면 SQLite3MC를 비교한다. 각 엔진의 초기화·버전 조회를 사용해 Rust S01의 같은 인수 조건을 검증하고, 소스·바인딩·링크 설정의 갱신 담당을 정한다.
- **기존 DB 인계.** 원본 엔진에서 WAL 체크포인트를 완료하고 연결을 닫은 복사본으로 양방향 쓰기와 재열기를 검증한다. 원본은 보존한다. 기기 독립 백업은 S05에서 복구 키로 다른 기기에 자료와 참조를 복원해 확인한다. [SQLite WAL 파일](https://www.sqlite.org/wal.html#the_wal_file) · [S05 복원 기준](../../../docs/02-definition/design/architecture.md#선행-검증과-상세-결정)

두 후보가 필수 검증을 통과하고 성능이 선택을 좌우할 때, 같은 장비·데이터·저널 및 동기화 설정에서 첫 DB 열기 시간, 저장 시간, 파일 크기를 비교한다.

## 모바일 후속 검증

| 플랫폼 | 실행 경로 | 확인 범위 |
| --- | --- | --- |
| iOS | 테스트 앱에서 이 크레이트를 라이브러리로 연결하고, 아래 준비·재실행 단계를 실제로 수행 | Keychain 구현 포함. 테스트 앱 구성과 기기 빌드·실행은 후속 |
| Android | 테스트 앱에서 같은 저장 함수를 호출하고, Android Keystore에 연결하는 `KeyStore` 구현을 주입 | Android 키 저장소 구현과 기기 빌드·실행은 후속 |

모바일 재현은 앱 전용 데이터 디렉터리의 같은 경로와 실행별 키 계정명을 재실행 전후에 사용한다.

1. 첫 기동에서 S01의 `storage::sqlite::prepare`와 S03의 `key_store::prepare`를 호출한다.
2. 앱 프로세스를 종료하고 다시 실행한다. 같은 경로로 S01과 S03의 `verify_reopened`를 호출한다.
3. S01의 `simulate_failed_save`와 `verify_committed`, S02의 `storage::images::run`, S03의 `remove_key_and_verify`를 호출해 보존 및 정리 결과를 확인한다.

Android Keystore 키는 앱 프로세스로 내보낼 수 없으므로, Android 구현은 Keystore 키로 실험용 SQLCipher 키를 암호화해 보관하고 복호화하는 형태를 검토한다. 모바일 실행 환경에서 Cargo 타깃 빌드와 앱 재실행을 모두 검증해야 한다. [Tauri 모바일 개발](https://v2.tauri.app/develop/plugins/develop-mobile/) · [Android Keystore](https://developer.android.com/privacy-and-security/keystore)

## 폴더 구조

| 경로 | 역할 |
| --- | --- |
| `Cargo.toml`, `Cargo.lock` | `rusqlite`의 SQLCipher·OpenSSL 번들 기능과 플랫폼별 키 저장소 의존성을 지정한다. |
| `src/lib.rs` | CLI와 별도로 각 플랫폼의 테스트 앱에서 호출할 수 있는 Rust 라이브러리 진입점이다. |
| `src/main.rs` | 데스크톱 CLI에서 개별·전체 실험을 실행하고, 재실행을 확인할 때는 같은 바이너리를 별도 프로세스로 기동한다. |
| `src/storage/sqlite.rs` | S01에서 SQLCipher 연결, DB 다시 읽기, 키 오류와 트랜잭션 롤백을 검증한다. |
| `src/storage/images.rs` | S02 AES-256-GCM 이미지 왕복과 참조 트랜잭션 실패를 검증한다. |
| `src/key_store.rs` | S03 공통 검증과 Windows 자격 증명 관리자 및 macOS·iOS Keychain 구현을 제공한다. |
| `src/storage/backup.rs` | S05의 백업 생성·복원과 실패 보존을 검증한다. |
| `src/storage/photos.rs`, `fixtures/`, `preview/` | S06에서 합성 사진을 디코딩하고 암호화해 저장한 사진을 다시 읽는다. 독립 Tauri 데모는 HEIC 변환과 직접 표시를 검증한다. |
