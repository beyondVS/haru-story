# M1/F01 개발 환경 재현 — macOS

검증일은 2026-12-09(KST)이며 기준 커밋은 `6015812a439f13de8c91cd9c23a63da5d1116697`다. 검증 시작 당시 `docs/m1-f02-architecture`의 작업 트리는 깨끗했다. 실행자가 공유한 터미널 출력과 화면 관찰을 근거로 기록했다.

| 항목 | 확인 환경 |
| --- | --- |
| 장비·OS | Mac Studio, arm64, macOS 26.6.2 (25G83) |
| Node.js·npm | 저장소 요구 버전은 Node.js 24.x와 npm 11.x. 실행자가 Node 24 전환을 확인했으며 정확한 패치 버전은 미기록. npm 11.21.3 |
| Python·uv | Python 3.13.7, uv 0.9.18 |
| Xcode | 전체 Xcode의 개발자 경로 선택 확인. 버전 미기록 |
| Rust | `stable-aarch64-apple-darwin`, rustc 1.100.1, Cargo 1.100.1, rustfmt 1.11.0-stable, rustup 1.29.3 |
| Docker | Compose v2.17.3, 서버 23.0.5 |

| 검증 | 결과 |
| --- | --- |
| `docker compose -f infra/local/compose.yaml up -d --wait` | PostgreSQL 컨테이너 Healthy |
| `HARU_TEST_DATABASE=1 npm run check:local` | Vue 앱 두 개의 린트·서식·타입, 백엔드·도구 린트·서식 및 GraphQL 스키마 일치 검사 통과. 백엔드 테스트 4건 통과(실제 PostgreSQL 통합 테스트 1건 포함) |
| `cargo fmt --check` (`apps/client/src-tauri`) | 명령 체인이 무출력으로 종료됐으며 오류 출력 없음 |
| Tauri 앱 실행·API 연결 | 앱 창 기동을 확인했다. 백엔드 재실행 후 앱에 **서버 연결됨** 표시를 실행자가 확인했다. |
| 관리자 웹·API 연결 | 관리자 웹에 **서버 연결됨** 표시를 실행자가 확인했다. |
| 별도 빌드·설치·서명 | `npm run build:client:desktop-front`, `npm run build:admin`, `npm run build:client:desktop`의 성공 출력은 미확보. 설치 패키지·서명 검증 결과도 미확보다. |

## 재현 중 확인한 문제

새 백엔드 터미널에서 Node 25.9.0이 선택돼 `libsimdjson.33.dylib` 로드 오류와 함께 `npm run dev:backend`가 중단됐다. Homebrew의 Node 24 경로를 각 실행 셸에 적용해 백엔드를 다시 실행한 뒤 앱과 관리자 웹의 연결 성공을 확인했다.

```zsh
export PATH="$(brew --prefix node@24)/bin:$PATH"
rehash
node --version
npm --version
```

Rust 명령이 보이지 않으면 설치된 Rustup의 환경을 `source "$HOME/.cargo/env"`로 적용한 뒤 프로젝트 디렉터리에서 도구 체인을 확인한다. 전체 명령은 [저장소 README](../../README.md)의 로컬 실행·검사·빌드 절차를 따른다.

## F01 판정과 인계

macOS의 품질 검사·DB 통합 테스트·앱 기동·API 연결 증거를 확보했다. 실제 검증 환경은 macOS ARM64이며, Q-02 최소 지원 환경 및 설치·서명 조건은 별도 판단에 남긴다. Q-04에는 기존 저장소 명령과 Node 버전 경로 재현 조건을 인계한다. 별도 환경에서 Windows 빌드·실행이 확인됐다는 보고가 있으며, 동일 커밋 SHA와 환경·검사 결과는 이 기록에서 대조하지 않았다. 양 OS 동일 커밋 재현 판정은 해당 증거 확인 후 [백로그](feature-backlog.md)에 반영한다. F04/S13에는 macOS 시험 장비를 인계하고 WebView 한글 입력·포커스·확대 결과는 S13에서 확보한다.
