# 하루의 이야기 문서

번호는 탐색 순서다. [저장소 실행 방법](../README.md)과 [작업 지침](../AGENTS.md)을 확인한 뒤 필요한 항목만 읽는다. 공통 기준은 담당 문서에서 ID별 최신 승인 개정을 적용한다. 제안·초안과 실행 증거는 구분한다.

## 구현을 시작할 때

[작업 방식](03-development/plan.md) → [Feature별 범위·의존성](03-development/backlog.md)에서 해당 ID를 찾아 관련 요구사항과 계약을 확인한다. 개별 진행 상태와 작업 간 차단 관계는 GitHub Issues, 검토와 통합은 PR에서 확인한다.

**M2 첫 결과**는 [VS-01 인수 조건](02-definition/requirements/domain-rules.md#최초-로컬-일기-vertical-slice-인수-조건) 중 미가입 작성부터 재실행 후 재조회까지다. [A·B 작업 분담](03-development/features/f05-f07-local-diary/spec.md#개발자별-작업) · [F05~F07 첫 구현 인터페이스](03-development/features/f05-f07-local-diary/spec.md#초기화저장-계약) · [실패·복구 시나리오](03-development/features/f05-f07-local-diary/scenarios.md)

| 찾을 내용 | 관리 위치 |
| --- | --- |
| 사용자·제품 목표·장기 방향 | [01 제품 개요](01-product/overview.md) |
| MVP-BL-001, 우선순위, 인수 기준, ID별 개정 | [02 요구사항](02-definition/requirements/requirements.md) |
| DR-01~DR-16 및 VS-01 | [공통 업무 규칙](02-definition/requirements/domain-rules.md) |
| 시스템 경계, 저장·권한, 기술 검증 | [공통 아키텍처](02-definition/design/architecture.md) · [데스크톱 서버 API 호출](02-definition/design/architecture.md#데스크톱-서버-api-호출-개정-2) |
| 현행 시안 19개, 화면별 적용 기준, Design Lab과 스타일 | [UI 기준](02-definition/design/ui/README.md) |
| 개발 절차, 협업, 작업 ID, 마일스톤·검증 | [03 실행 계획](03-development/plan.md) |
| F01~F29의 범위·완료 조건과 요구사항 추적 | [백로그](03-development/backlog.md) |
| 승인 근거와 미확정 조건 | [결정 기록](03-development/decisions.md#결정-기록) · [질문과 미결 사항](03-development/decisions.md#질문과-미결-사항) |
| 실행 증거 | [F01 환경 재현](03-development/plan.md#f01-환경-재현) · [F03 OS별 검증](../tooling/spikes/storage-key/README.md#verification-results) · [F04 화면 시험](02-definition/design/ui/design-lab/README.md) |

## 90 과거 근거

과거 선택의 이유나 당시 검증 범위가 필요할 때만 참조한다. 현행 기준은 위 문서에서 관리한다.

- [초기 기획과 검토 대안](90-archive/planning/brief.md)
- [MVP 최종 검토 및 승인 과정](90-archive/mvp/mvp-requirements-review.md)
- [시안 검토](90-archive/design/review-v2.md) · [제작 지시](90-archive/design/prompts-v2.md) · [대체된 이미지](90-archive/design/)

공유 규약을 추가하거나 이동할 때 이 목차와 참조 링크를 함께 갱신한다.
