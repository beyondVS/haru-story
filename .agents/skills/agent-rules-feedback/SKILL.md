---
name: agent-rules-feedback
description: agent-rules-template의 공용 규칙·가이드·스킬·설치 도구에 대한 개선 제안이나 버그·취약점 신고를 정리하거나 등록해 달라는 요청에 사용합니다. 소비 프로젝트 자체의 이슈에는 적용하지 않습니다.
---

# agent-rules-template에 피드백 보내기

대상은 [callorange/agent-rules-template](https://github.com/callorange/agent-rules-template)입니다. 실행 위치와 관계없이 제출 시 원본 저장소를 명시합니다. 소비 프로젝트의 기본 저장소에 등록하지 않습니다.

## 내용 정리

- 사용자가 겪은 상황과 기대한 동작을 구분하고, 확인 가능한 관련 규칙이나 설치 버전(`.agent-rules-template.json`의 `installed_version`)을 필요한 경우 포함합니다. 확인하지 못한 원인이나 재현 결과는 추측하지 않습니다.
- 외부 조회나 제출 전에 사례를 일반화합니다. 검색어, URL, 제목, 본문, 첨부 자료에 소비 프로젝트의 비공개 이름·경로·코드·로그, 개인정보, 인증정보를 넣지 않습니다. 안전하게 설명할 수 없으면 전송하지 않고 이유를 알립니다.

## 제출 경로와 양식

- **취약점이 의심되면** 공개 이슈나 PR에 내용을 올리지 않습니다. 원본 [보안 정책](https://github.com/callorange/agent-rules-template/blob/main/SECURITY.md)을 확인하고 [비공개 신고](https://github.com/callorange/agent-rules-template/security/advisories/new)를 사용합니다. 공개 게시만 요청받았다면 비공개 신고 경로와 초안을 안내합니다.
- **일반 피드백**은 원본 저장소의 최신 [버그 보고](https://github.com/callorange/agent-rules-template/blob/main/.github/ISSUE_TEMPLATE/bug-report.md) 또는 [개선 제안](https://github.com/callorange/agent-rules-template/blob/main/.github/ISSUE_TEMPLATE/improvement.md) 양식에 맞춰 제목과 본문을 작성합니다. 양식의 메타데이터와 작성용 주석은 제출하지 않습니다. 양식을 조회할 수 없으면 그 사실을 밝히고 확인한 상황과 기대 동작을 중심으로 작성합니다.

## 등록과 결과 확인

- 분석·정리·초안 요청은 해당 결과만 제공합니다. 등록은 사용자가 요청하거나 승인한 대상과 공개 범위 안에서만 진행합니다.
- 현재 환경에서 적절한 권한으로 사용할 수 있는 도구를 선택합니다. 등록을 위해 도구를 임의로 설치하거나 인증정보를 탐색·요구하지 않습니다.
- 등록 후 대상과 결과를 확인해 이슈 번호와 링크 또는 비공개 신고 결과를 알립니다. 응답이 불분명하면 등록 여부를 확인합니다. 미등록이 확인될 때까지 재시도하지 않고 사용자에게도 수동 제출을 보류하도록 안내합니다.
- 직접 제출할 수 없고 미등록이 확실하면 사유와 안전하게 정리한 초안, [일반 이슈 작성](https://github.com/callorange/agent-rules-template/issues/new/choose) 또는 비공개 신고 중 해당 경로를 제공합니다. 비공개 신고가 불가능해도 공개 등록으로 전환하지 않습니다.
