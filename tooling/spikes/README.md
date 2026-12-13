# 기술 스파이크

[저장·키 스파이크](storage-key/README.md)의 Rust CLI로 SQLCipher, 관리 사진 암호화, OS 키 저장소, 기기 간 백업 복원, 사진 디코딩을 검증한다. 모든 절차는 합성 자료와 실행 전용 폴더를 사용한다.

## 준비

저장소 루트에서 빌드한다. Windows는 MSVC와 OpenSSL 번들 빌드용 네이티브 Perl, macOS는 Xcode Command Line Tools, Perl, make가 필요하다. macOS의 S06 HEIC 코드는 `swift`에서 Image I/O를 호출한다. [기존 환경 설정](storage-key/README.md#실행)

```text
cargo build --locked --manifest-path tooling/spikes/storage-key/Cargo.toml
```

이하 Windows 예시는 PowerShell을, macOS 예시는 zsh를 사용한다. CLI의 종료 코드 0은 해당 명령의 통과를 뜻한다. 기존 `all`은 S01~S03을 실행한다.

## S05 — Windows와 macOS 사이에서 백업 교환

| 명령 | 인자 | 동작 |
| --- | --- | --- |
| `s05 export` | `<백업> <새 복구 키 파일>` | 현재 OS를 식별할 수 있는 합성 자료로 암호화 백업과 별도의 32바이트 복구 키 파일을 생성한다. |
| `s05 restore` | `<백업> <복구 키 파일> <대상 폴더>` | 인증·버전·필수 사진 참조 확인 후 반영한다. 첫 복원은 `default`, 다음 복원은 `restored-…` 보관함 이름을 출력한다. |
| `s05 verify` | `<대상 폴더> <보관함> <windows 또는 macos> [새 PNG 경로]` | 새 프로세스에서 원본과 기록·사진·이야기 참조를 비교한다. PNG 경로를 주면 복원한 합성 사진을 확인용으로 내보낸다. |
| `s05 check` | 없음 | 무키·오키·손상·미지원 버전·필수 사진 누락과 손상·쓰기 실패를 재현하고, 기존 자료와 잠금 상태가 보존되는지 확인한다. |

### 양쪽에서 새 백업 생성

Windows에서 실행한다. 아래 경로는 새 실험 디렉터리로 바꿔 반복할 수 있다.

```powershell
$spike = 'tooling/spikes/storage-key'
$cli = "$spike/target/debug/haru-storage-spike.exe"
$run = "$spike/target/s05-windows"
New-Item -ItemType Directory "$run/outbox", "$run/inbox", "$run/keys", "$run/previews"
& $cli s05 export "$run/outbox/windows.backup" "$run/keys/windows.key"
Get-FileHash -Algorithm SHA256 "$run/outbox/windows.backup"
& $cli s05 check
```

macOS에서 실행한다.

```sh
spike=tooling/spikes/storage-key
cli="$spike/target/debug/haru-storage-spike"
run="$spike/target/s05-macos"
mkdir -p "$run/outbox" "$run/inbox" "$run/keys" "$run/previews"
"$cli" s05 export "$run/outbox/macos.backup" "$run/keys/macos.key"
shasum -a 256 "$run/outbox/macos.backup"
"$cli" s05 check
```

각 `.backup` 파일을 USB나 공유 폴더를 통해 상대 OS의 `inbox/`로 옮긴다. 파일 해시를 다시 구해 보내기 전과 비교한다. 대응하는 복구 키 파일은 별도로 전달해 상대 OS의 `keys/`에 둔다. 이 실험은 백업 파일과 복구 키만 교환한다. Git에는 실험 코드와 합성 자료, 결과를 기록한다. 실행 폴더와 생성 키는 저장소의 `target/` 아래에 둔다.

### 두 백업을 같은 대상에서 복원

Windows에서 Windows 백업을 먼저 넣고 macOS 백업을 두 번째로 넣는다.

```powershell
$windows = & $cli s05 restore "$run/outbox/windows.backup" "$run/keys/windows.key" "$run/restored"
$macos = & $cli s05 restore "$run/inbox/macos.backup" "$run/keys/macos.key" "$run/restored"
& $cli s05 verify "$run/restored" $windows windows "$run/previews/windows.png"
& $cli s05 verify "$run/restored" $macos macos "$run/previews/macos.png"
```

macOS에서는 macOS 백업을 먼저 넣고 Windows 백업을 두 번째로 넣는다.

```sh
macos=$("$cli" s05 restore "$run/outbox/macos.backup" "$run/keys/macos.key" "$run/restored")
windows=$("$cli" s05 restore "$run/inbox/windows.backup" "$run/keys/windows.key" "$run/restored")
"$cli" s05 verify "$run/restored" "$macos" macos "$run/previews/macos.png"
"$cli" s05 verify "$run/restored" "$windows" windows "$run/previews/windows.png"
```

각 OS에서 첫 보관함과 두 번째 보관함이 모두 확인돼야 한다. 생성 OS와 사진 SHA-256을 기록하고, 필요하면 `previews/`의 두 합성 PNG를 연다. 복사한 백업의 무결성과 복원 데이터 비교는 각각의 결과로 남긴다.

스파이크는 대상에 별도의 합성 로컬 키 파일과 SQLCipher DB·암호화 관리 사진을 만들고, 잠금 표시가 있는 실험 보관함의 조회를 거부한다. 제품의 OS 키 연동이나 잠금 해제 UX는 별도 검증 대상이다. [S05 인수 기준](../../docs/architecture/overview.md#선행-검증과-상세-결정)

## S06 — 사진 읽기·방향·재실행 후 표시

| 명령 | 인자 | 동작 |
| --- | --- | --- |
| `s06 prepare` | `<새 실험 폴더>` | 합성 JPEG·PNG·WebP·HEIC를 디코딩하고 방향을 확인한다. 성공한 사진의 암호화 사본과 DB 참조를 저장하고 외부 원본은 다른 폴더로 이동한다. 형식별 디코딩 실패도 보관한다. |
| `s06 verify` | `<실험 폴더> <새 미리보기 폴더>` | 새 프로세스에서 관리 사본을 따라가 원본 바이트와 방향을 비교한다. 미리보기 PNG와 `results.json`을 출력하고 형식 실패가 있으면 종료 코드 1을 반환한다. |

Windows에서 실행한다.

```powershell
$spike = 'tooling/spikes/storage-key'
$cli = "$spike/target/debug/haru-storage-spike.exe"
$run = "$spike/target/s06-windows"
New-Item -ItemType Directory $run
& $cli s06 prepare "$run/photos"
& $cli s06 verify "$run/photos" "$run/preview"
```

macOS에서 실행한다.

```sh
spike=tooling/spikes/storage-key
cli="$spike/target/debug/haru-storage-spike"
run="$spike/target/s06-macos"
mkdir "$run"
"$cli" s06 prepare "$run/photos"
"$cli" s06 verify "$run/photos" "$run/preview"
```

정방향 PNG·WebP는 **64×40**, 회전된 JPEG·HEIC는 **40×64**가 예상값이다. 네 모서리의 색 배치를 비교해 방향을 판정한다. 합성 자료는 동일한 네 가지 색을 가진 64×40 이미지에서 Pillow로 JPEG·PNG·WebP를, pillow-heif로 HEIC를 생성했다. JPEG·HEIC에는 90° 시계 방향 회전이 포함돼 있다.

관리 파일 누락 시 오류를 화면에서 보고 싶다면, 준비가 끝난 별도 실험에서 `photos/png.enc`를 같은 폴더의 `png.enc.moved`로 옮긴 뒤 새 미리보기 경로로 `s06 verify`를 실행한다. PNG만 실패하고 나머지 정상 사본은 다시 열려야 한다.

### Tauri에서 Vue 미리보기 확인

루트 Node 의존성을 준비한 뒤 Vite에 **`s06 verify`의 출력 폴더**를 지정한다. 이 폴더에는 결과 JSON과 확인용 PNG만 들어간다.

```powershell
$env:HARU_S06_PREVIEWS = (Resolve-Path "$run/preview").Path
node node_modules/vite/bin/vite.js --config "$spike/preview/vite.config.mjs"
```

```sh
HARU_S06_PREVIEWS="$PWD/$run/preview" \
  node node_modules/vite/bin/vite.js --config "$spike/preview/vite.config.mjs"
```

다른 터미널에서도 저장소 루트에서 실행해 기존 Tauri 셸을 이 Vite 서버에 연결한다.

```powershell
$config = (Resolve-Path 'tooling/spikes/storage-key/preview/tauri.dev.json').Path
npm run tauri --workspace=apps/client -- dev --config $config
```

```sh
npm run tauri --workspace=apps/client -- dev \
  --config "$PWD/tooling/spikes/storage-key/preview/tauri.dev.json"
```

Tauri 창에서 네 방향 표식이 있는 사진과, 오류를 재현했을 때 해당 형식의 오류 메시지를 확인한다. CLI가 저장·재열람을 검증하고 Vue는 CLI가 만든 PNG와 오류 결과를 표시한다. 이 경로는 제품의 사진 첨부 화면과 별도로 실행한다. [S06 인수 기준](../../docs/architecture/overview.md#선행-검증과-상세-결정)

## 확인한 결과

| 환경 | S05 | S06 |
| --- | --- | --- |
| Windows x64 | 암호화 백업 생성, 복사본의 해시 일치, 기본·별도 보관함 복원과 별도 프로세스 재조회, 실패·기존 자료 보존 검사 통과 | 네 형식 디코딩·방향·관리 사본 재열람 통과. Tauri WebView2에서 네 장의 Vue 미리보기 로드 확인 |
| macOS | 빌드·실행 및 두 방향 교차 복원 미확인 | Image I/O 디코딩과 Tauri WKWebView 표시 미확인 |

Windows HEIC 성공은 이번 Windows 환경의 WIC 경로에서 관찰했다. 코덱이 다른 환경의 배포 요건은 추가로 확인한다.
