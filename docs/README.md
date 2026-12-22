# 프로젝트 문서

하루 이야기의 프로젝트 정책, 아키텍처 결정, 운영 절차를 찾는 목차입니다. 프로젝트 문서의 적용 순서는 루트 작업 지침에서 확인합니다. [AGENTS.md](../AGENTS.md)

## 문서 배치

| 주제 | 권장 경로 |
| --- | --- |
| 시스템 구조와 기술 제약 | `docs/architecture/` |
| 주요 기술 결정과 근거 | `docs/decisions/` |
| 배포, 운영, 복구 절차 | `docs/operations/` |
| 제품 요구사항과 디자인 기준 | `docs/product/`, `docs/design/` |

거버넌스 문서를 추가할 때 이 목차에 문서 링크와 적용 범위를 기록합니다. 공유 규약은 주제별 문서 한 곳에 두고, 관련 문서는 해당 규약을 링크합니다.

## 문서 목록

| 문서 | 적용 범위 |
| --- | --- |
| [하루의 이야기 제품 개요와 주요 결정](product/overview.md) | 서비스 컨셉, 확정된 제품 방향, 데스크톱 UI 기준, 내부 MVP 제안과 미결정 사항 |
| [MVP 요구사항 Baseline](product/requirements.md) | MVP-BL-001 승인 범위, 기능·비기능 요구사항, 우선순위, 화면·흐름 및 BDD 인수 기준(SSOT) |
| [M1/F02 공통 도메인 규칙](product/policies.md) | C01~C10 공통 계약, 결정 게이트 및 최초 로컬 일기 인수 조건 |
| [M1/F02 공통 아키텍처 설계](architecture/overview.md) | 시스템 책임·저장 및 권한 경계, VS-01 상세 설계와 후속 착수 조건 |
| [MVP 요구사항 최종 검토 기록](archive/reviews/2026-12-01-mvp-review.md) | 정합성 검토 발견 사항·추천 및 해결·승인 이력(요구사항 SSOT 아님) |
| [미결정 사항](decisions/open-questions.md) | 정책 선택지·추천·영향 범위 및 결정 게이트 |
| [결정 기록](decisions/decision-log.md) | 개발 저장소에서 신규 확정된 사용자 결정 |
| [MVP 개발 실행 계획](delivery/mvp-development-plan.md) | 개발 단계·공수·기술 검증·인수 전략(D-094 승인) |
| [M1/F04 Design Lab · 로컬 일기 UI](design/design-lab/README.md) | VS-01 대표 HTML·공통 스타일·테마 시험과 S13 인계 |
| [MVP Feature Backlog](delivery/feature-backlog.md) | 승인된 실행 계획의 기능 분해·의존성·요구사항 추적성·Feature 진행 상태 |
| [M2/F05 암호화 저장 상세 설계](features/f05-storage/spec.md) | F05 착수 근거, 보관함 초기화와 기록 저장·조회, F06·F07 공동 계약 초안 |
