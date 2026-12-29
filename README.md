# haru-story

하루 이야기의 데스크톱 앱, API 서버, 관리자 웹을 함께 개발하는 모노리포입니다.

| 경로 | 역할 |
| --- | --- |
| `apps/client` | Tauri 2, Vue 3, TypeScript, Rust 기반 데스크톱 앱 |
| `services/backend` | Litestar, Granian, Strawberry, Advanced Alchemy 기반 API |
| `services/admin` | Vue 3, TypeScript 기반 관리자 웹(CSR) |
| `contracts/graphql` | 백엔드에서 생성한 GraphQL 스키마 |
| `infra/local` | 로컬 PostgreSQL 17 실행 설정 |
| `tooling` | GraphQL 스키마 생성 및 검증 명령 |
| `docs` | 프로젝트 정책, 아키텍처 결정, 운영 문서 |

클라이언트의 업무 규칙과 사용 사례는 `src/domain`과 `src/application`에, Rust 연동은 `src/adapters/tauri`에 추가합니다. 백엔드의 업무 규칙, 사용 사례, 외부 시스템 연동은 각각 `domain`, `application`, `infrastructure`에 둡니다. DB 마이그레이션은 `services/backend/migrations`에 둡니다.

새로 개발하는 데스크톱 기능의 [서버 API 호출](docs/02-definition/design/architecture.md#데스크톱-서버-api-호출-개정-2)은 Rust에서만 수행합니다. Vue/TypeScript에서는 `src/adapters/tauri`를 통해 Tauri 명령을 호출합니다. 관리자 웹은 브라우저에서 API를 직접 호출합니다.

문서 배치와 작업 지침은 저장소의 문서 목차에서 찾을 수 있습니다. [프로젝트 문서 목차](docs/README.md)

## 로컬 실행

저장소 루트에서 실행합니다. Node.js 24, npm 11, Python 3.13, uv가 필요합니다. `npm ci`는 루트 잠금 파일을 사용해 데스크톱 클라이언트의 Vue 화면과 관리자 웹의 의존성을 함께 설치합니다.

```sh
npm ci
uv sync --project services/backend --locked
```

데스크톱 앱은 백엔드나 로그인 없이 로컬 보관함부터 확인합니다. 관리자 웹에서 API에 연결하려면 백엔드를 먼저 실행합니다.

| 명령 | 접속 |
| --- | --- |
| `npm run dev:backend` | `http://127.0.0.1:8000/health`, `POST /graphql` |
| `npm run dev:client:desktop-front` | `http://127.0.0.1:1420`에서 인메모리 Mock으로 Vue 화면 확인 |
| `npm run dev:admin` | `http://127.0.0.1:5173` |
| `npm run dev:client:desktop` | Tauri 데스크톱 창 |

브라우저 미리보기는 기본으로 첫 안내를 표시합니다. 주소 뒤에 `?mock=records`를 붙이면 합성 기록이 있는 홈으로 진입합니다. `?mock=KEY_MISSING` 등 [초기화 오류 코드](docs/03-development/features/f05-f07-local-diary/spec.md#f06-초기화-실패-안내), `?mock=offline`(IPC 단절), `?mock=list-error`(목록 오류)는 첫 호출만 실패하므로 재시도를 확인할 수 있습니다. 새로고침하면 합성 데이터가 초기화됩니다.

홈에서 본문과 기록일을 입력한 뒤 **넓게 쓰기**와 **빠른 기록으로**를 오가도 같은 편집본을 유지합니다. **기록 완료**는 오늘 또는 과거 날짜의 본문을 저장합니다. 완료 전 편집본은 실행 중인 앱의 메모리에만 남습니다. **편집본 삭제**는 확인 후 현재 입력만 비웁니다.

**다시 읽기**는 완료한 기록을 기록일별로 묶습니다. 날짜와 각 날짜 안의 기록은 목록 응답에 처음 나온 순서를 따릅니다. 첫 줄이 비어도 **읽기**로 열 수 있습니다. 기록을 선택하거나 저장 후 목록에서 저장한 ID를 확인하면 해당 ID로 본문을 조회합니다. 목록을 불러오는 동안 편집 모드 전환은 잠시 비활성화됩니다. 방금 저장한 기록이 목록에 없으면 확인된 다른 기록은 계속 읽을 수 있고, **다시 불러오기**로 목록만 재조회합니다. **목록으로** 돌아오면 목록을 다시 읽고 선택한 기록에 초점을 돌려줍니다. 작성 중이던 입력도 유지됩니다.

브라우저 미리보기에서 다음 주소로 저장과 조회 실패 시의 동작을 확인할 수 있습니다.

| 주소의 쿼리 | 확인할 동작 |
| --- | --- |
| `?mock=save-error` | 입력과 기록일을 유지하고 같은 ID로 저장을 다시 시도합니다. |
| `?mock=lost-before-save` · `?mock=lost-after-save` | 응답이 끊기면 같은 ID를 조회하여 미저장과 완료를 구분합니다. |
| `?mock=verify-error` | 저장 결과를 확인하지 못하면 입력을 잠그고 조회만 다시 시도합니다. |
| `?mock=refresh-error` | 저장 성공 안내를 유지하고 목록만 다시 불러옵니다. |
| `?mock=refresh-missing` | 저장된 ID가 첫 목록에서 빠지면 누락 안내를 표시합니다. 다시 불러오면 저장 요청 없이 해당 기록이 나타납니다. |
| `?mock=detail-error` | 첫 상세 조회에 실패합니다. 같은 기록의 본문만 다시 불러옵니다. |
| `?mock=not-found` | 목록에 있던 기록을 찾을 수 없다고 안내합니다. 복귀하면 갱신된 목록을 표시합니다. |

Tauri 실행과 제품 빌드는 실제 IPC를 사용합니다. F05 명령을 연결하지 않은 상태에서는 보관함 오류 안내가 표시됩니다. [공동 명세](docs/03-development/features/f05-f07-local-diary/spec.md#호출-및-응답-규격)와 [통합 검사](docs/03-development/features/f05-f07-local-diary/scenarios.md#첫-통합-검사)를 참고하세요.

데스크톱 앱을 실행하려면 rustup과 OS별 선행 도구를 설치합니다. Windows는 MSVC C++ Build Tools와 WebView2, macOS는 Xcode Command Line Tools를 사용합니다. `dev:client:desktop`이 포트 1420에서 Vite를 시작하므로 별도로 실행한 `dev:client:desktop-front`는 먼저 종료합니다. [Tauri 개발 환경](https://v2.tauri.app/start/prerequisites/)

### Windows 로컬 저장소 개발 환경

Windows에서 로컬 저장소를 테스트하거나 데스크톱 앱을 빌드할 때는 SQLCipher가 사용하는 OpenSSL을 컴파일할 네이티브 Perl이 필요합니다. [Strawberry Perl 준비 절차](tooling/spikes/storage-key/README.md#windows-x64--strawberry-perl-준비)에 따라 `OPENSSL_SRC_PERL`을 설정하고 같은 PowerShell에서 [Windows 저장 검사](docs/03-development/features/f05-f07-local-diary/scenarios.md#windows-저장-검사)를 실행합니다.

### GraphQL 연결 설정

두 Vite 개발 서버는 `/graphql`을 로컬 백엔드로 프록시합니다. 클라이언트의 GraphQL 모듈이 사용하는 기본 제품 URL은 `http://127.0.0.1:8000/graphql`입니다. 다른 API 호스트를 사용할 때는 Vite 빌드 환경의 `VITE_GRAPHQL_URL`에 URL을 지정하고 Tauri CSP의 `connect-src` 및 서버 CORS 정책을 확인합니다.

> `VITE_GRAPHQL_URL`은 프로젝트 초기 설정 때 만든 [임시 상태 조회 코드](apps/client/src/api/client.ts)에서 사용합니다. 이 코드는 새 기능에 적용하는 Rust 호출 규약에서 제외합니다. 로컬 보관함 초기화와 일기 저장·조회는 Tauri IPC를 사용하며 백엔드 서버 연결 없이 동작합니다.

## PostgreSQL 통합 검사

PostgreSQL 통합 테스트에는 Docker Compose가 필요합니다. 기본 PostgreSQL 포트는 호스트의 `54329`입니다. 포트를 변경할 때는 루트의 `.env.example`을 `.env`로 복사하고 `HARU_DB_PORT`와 `HARU_DATABASE_URL`의 포트를 함께 수정합니다.

```sh
docker compose -f infra/local/compose.yaml up -d --wait
```

기본 API 상태 확인은 DB 연결 없이 실행됩니다. `HARU_TEST_DATABASE=1`을 설정하면 pytest가 PostgreSQL 연결도 확인합니다. PowerShell에서 기본 접속 설정으로 통합 테스트만 실행하려면 다음 명령을 사용합니다.

```powershell
$env:HARU_TEST_DATABASE = '1'
uv run --project services/backend --locked python -m pytest services/backend/tests/test_database.py
```

사용자 지정 DB 설정으로 서버 또는 테스트를 실행할 때는 `uv run`에 `--env-file .env`를 추가합니다.

## 로컬 검사와 서식

`npm run check:local`은 대상별 린트·서식 검사, 두 Vue 앱의 타입 검사, 클라이언트와 백엔드 테스트, GraphQL 스키마 검사를 실행합니다.

`npm run test:client:desktop-front`는 백엔드와 Tauri 없이 IPC 인자·응답, 초기화, 편집 전환, 완료·재시도 및 Vue 화면 렌더링을 검사합니다.

| 검사 대상 | 린트 | 타입 검사 |
| --- | --- | --- |
| 데스크톱 클라이언트의 Vue 화면 | `npm run lint:client:desktop-front` | `npm run typecheck:client:desktop-front` |
| 관리자 웹 | `npm run lint:admin` | `npm run typecheck:admin` |
| 백엔드 Python 소스와 테스트 | `npm run lint:backend` | |
| GraphQL 스키마 도구 | `npm run lint:tooling` | |

| 서식 대상 | 적용 | 검사 |
| --- | --- | --- |
| 클라이언트 화면과 Vite 설정 | `npm run format:write:client:desktop-front` | `npm run format:check:client:desktop-front` |
| 관리자 웹과 Vite 설정 | `npm run format:write:admin` | `npm run format:check:admin` |
| 백엔드 Python 소스와 테스트 | `npm run format:write:backend` | `npm run format:check:backend` |
| `tooling/export_graphql_schema.py` | `npm run format:write:tooling` | `npm run format:check:tooling` |

## 빌드와 배포

| 명령 | 산출물 |
| --- | --- |
| `npm run build:client:desktop-front` | 데스크톱 클라이언트의 Vue 화면을 `apps/client/dist/`에 빌드합니다. |
| `npm run build:client:desktop` | Vue 화면을 포함한 Tauri 실행 파일을 컴파일합니다. `Cargo.lock`이 필요합니다. |
| `npm run build:admin` | 관리자 웹을 `services/admin/dist/`에 정적 파일로 빌드합니다. |

관리자 웹은 `services/admin/dist/`를 정적 호스팅에 배포하고, 같은 호스트의 `/graphql`을 Litestar 백엔드로 연결합니다.

## GraphQL 계약

백엔드 스키마를 수정한 뒤 `npm run graphql:schema:export`로 `contracts/graphql/schema.graphql`을 갱신합니다. `npm run graphql:schema:check`는 저장된 스키마가 생성 결과와 일치하는지 검사합니다.

## GitHub Actions

GitHub Actions의 **Checks**는 기본 브랜치에 워크플로가 반영된 뒤 **Actions → Checks → Run workflow**에서 수동으로 실행합니다. 프런트엔드와 백엔드의 린트·서식 검사, 클라이언트 테스트, Vue 앱 빌드, 백엔드와 PostgreSQL 테스트, Windows 및 macOS의 Tauri 컴파일을 실행합니다. Tauri 검사에는 `apps/client/src-tauri/Cargo.lock`이 필요합니다.
