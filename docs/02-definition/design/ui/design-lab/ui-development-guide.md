# 하루의 이야기 UI 스타일 변경·화면 개발 가이드

F04 화면 템플릿으로 배치와 스타일을 검토한 뒤, 승인된 구조를 데스크톱 Vue 앱에 적용할 때 사용한다. 이 문서의 파일 경로는 저장소 루트 기준이다.

## 실행해서 확인하기

시안과 저장소 파일 링크는 가이드 파일을 직접 열어 확인한다. 동작 예제와 템플릿은 저장소 루트에서 아래 명령을 실행한 뒤 표의 주소로 연다.

```sh
python3 -m http.server 8765 --bind 127.0.0.1 --directory docs/02-definition/design/ui/design-lab
```

| 확인 대상 | 열기 |
| --- | --- |
| 빠른 기록 → 넓게 쓰기 → 저장·실패 → 다시 읽기 | [동작 프로토타입](http://127.0.0.1:8765/) |
| 목록과 미리보기 | [탐색·목록형](http://127.0.0.1:8765/templates/?screen=browse) |
| 본문과 저장 오류의 배치 | [작성·열람형](http://127.0.0.1:8765/templates/?screen=write) |
| 단계, 전송 범위, 설정 요약과 행동 | [단계형](http://127.0.0.1:8765/templates/?screen=review) |
| 기록과 탐색이 없는 잠금 화면 | [접근 제한형](http://127.0.0.1:8765/templates/?screen=locked) |
| 동일한 단계형에서 스타일만 바꿔 비교 | [세이지 테마](http://127.0.0.1:8765/templates/?screen=review&theme=sage) |

동작 프로토타입에서는 하단 시험 설정으로 초기화·저장 실패를 재현한다. 화면 템플릿의 업무 버튼은 배치 검토용 비활성 예시다.

## 스타일 변경 시 수정 위치

| 변경 요청 | 실제 소스 | 변경 방법 |
| --- | --- | --- |
| 앱 색상·글꼴·간격·모서리·포커스 | [docs/02-definition/design/ui/design-lab/theme.css](theme.css) | 기본 토큰을 변경한다. 화면 바탕은 `--canvas`, 패널은 `--surface`, 주요 버튼은 `--accent`와 `--on-accent`, 키보드 포커스는 `--focus`를 사용한다. |
| 특정 검토 테마만 변경 | [docs/02-definition/design/ui/design-lab/theme-sage.css](theme-sage.css) | 기본과 달라지는 토큰만 재정의한다. 선언하지 않은 값은 기본 테마에서 이어받는다. |
| 버튼·입력·패널·목록 스타일 | [docs/02-definition/design/ui/design-lab/ui.css](ui.css) | `.surface`, `.primary`, `.actions`, `.records` 같은 공통 선택자를 수정한다. 이 파일은 프로토타입과 미리보기 양쪽에 적용된다. |
| 제목·본문·보조 패널·행동의 배치 | [docs/02-definition/design/ui/design-lab/templates/layouts.css](templates/layouts.css) | `split`은 보조 영역이 있을 때 2:1 열을 구성하고 44rem 이하에서 한 열로 바꾼다. `reading`은 읽기 폭을 제한하고 `restricted`는 제한된 폭을 가운데 정렬한다. |
| 새 미리보기 화면 또는 영역 내용 | [docs/02-definition/design/ui/design-lab/templates/index.html](templates/index.html) | 화면별 HTML 템플릿과 검토 링크를 추가한다. 공통 영역은 이 파일의 `page-layout`에서 정의한다. |
| 미리보기 조립·테마 적용 | [docs/02-definition/design/ui/design-lab/templates/preview.js](templates/preview.js) | URL의 `screen`을 선택해 영역을 채운다. `theme=sage`는 기본 토큰 뒤에 오버라이드를 로드하고 검토 링크에 유지한다. |
| 기록 화면의 합성 동작 | [docs/02-definition/design/ui/design-lab/index.html](index.html) · [docs/02-definition/design/ui/design-lab/lab.js](lab.js) | 입력·초안·초기화·저장 실패 흐름을 확인한다. |

예를 들어 주요 버튼 색을 시험하려면 `theme-sage.css`의 기존 `:root` 블록에서 `--accent`를 바꾼다. 밝은 버튼 배경을 사용할 경우 `--on-accent`도 함께 검토한다. 같은 화면을 기본 URL과 `theme=sage`에서 열어 버튼 글자, 포커스 아웃라인, 성공·오류 안내가 읽히는지 비교한다. 버튼을 옮기는 변경은 화면의 행동 영역이나 레이아웃에서 다룬다.

## 디자인 변경 구조 검토

F04 HTML은 색상·글꼴·크기처럼 여러 화면에 공통 적용되는 값을 CSS 토큰으로 분리한다. 화면 배치는 레이아웃 CSS가 맡고, 아이콘과 이미지의 교체 경로는 자산의 역할에 따라 달라진다. 제품 개발 시에는 이 구분을 Vue 공통 셸과 컴포넌트에 적용한다.

| 변경 대상 | 현재 구조와 교체 범위 | 개발 시 수정 위치 |
| --- | --- | --- |
| 화면 바탕색·배경 이미지 | `--canvas` 바탕색은 두 F04 진입점에 공통이다. `--canvas-image` 토큰은 템플릿 미리보기의 `.preview-canvas`에서 사용한다. 동작 프로토타입은 바탕색만 사용한다. 이미지 위치·크기·반복은 레이아웃 CSS가 결정한다. | 이미지나 그라데이션은 [theme.css](theme.css) 또는 [theme-sage.css](theme-sage.css). 표현 방식은 [templates/layouts.css](templates/layouts.css). 제품 전체에 적용할 때는 공통 셸에서 한 번 소비한다. |
| 버튼·패널·입력·목록의 색상 | 바탕·본문·보조 글자·경계·강조·성공·오류·포커스 색상이 역할별 토큰으로 분리되어 있다. 여러 컴포넌트가 `--surface`, `--line` 등을 공유하므로 해당 값 변경은 여러 곳에 반영된다. 버튼 비활성 투명도 등 일부 표현은 CSS 규칙에 직접 정의되어 있다. | 여러 화면에서 함께 바꿀 값은 테마 파일. 특정 컴포넌트만 다르게 보일 때는 [ui.css](ui.css)의 해당 규칙이나 Vue 컴포넌트 스타일을 수정한다. 테마마다 달라져야 하는 역할만 컴포넌트 토큰으로 분리한다. |
| 글꼴·크기·줄 높이 | 기본 글꼴 계열과 제목·본문·보조 글자 크기가 토큰으로 분리돼 있다. 입력 컨트롤은 글꼴을 상속한다. Pretendard를 사용할 수 없는 환경에서는 대체 글꼴이 적용된다. 현재 CSS에는 글꼴 파일을 로드하는 `@font-face`가 없다. | 글꼴 계열은 `--font`, 제목은 `--title`·`--section-title`, 일기 본문은 `--body-text`·`--body-leading`. 운영체제와 무관하게 같은 글꼴이 필요하면 제품 스타일의 자산 경로에서 글꼴을 번들하고 로드한다. |
| 로고·버튼 아이콘·장식 이미지 | 동작 프로토타입의 머리글 꽃 표시는 [index.html](index.html)의 문자다. 컴포넌트 이미지를 테마 단위로 일괄 교체하는 공통 자산 구조는 아직 없다. | 공통 로고나 반복 아이콘은 해당 Vue 컴포넌트에서 교체 지점을 한 곳에 둔다. 테마별로 달라지는 순수 장식은 배경 이미지처럼 CSS 토큰을 사용한다. |
| 썸네일·삽화·기록 사진 | 화면에 표시할 데이터에 속한다. 가이드의 시안 이미지는 디자인 참고 자료다. | 화면이나 기록 카드 컴포넌트가 자산을 입력으로 받아 `<img>`로 렌더링한다. 의미 있는 이미지에는 대체 텍스트를 지정하고, 아이콘 전용 버튼에는 행동을 설명하는 접근 가능한 이름을 둔다. |

### 기본 테마와 특정 컴포넌트 변경

- 앱 전체의 인상을 바꿀 때는 기본 또는 세이지 테마의 역할별 값을 바꾼다. 예를 들어 주요 버튼을 변경할 때는 `--accent`와 `--on-accent`를 함께 보고, 글꼴 변경은 먼저 `--font`에서 적용한다.
- 기록 카드만 별도 색상을 써야 한다면 공유 `--surface`의 변경은 다른 패널에도 영향을 준다. 카드 규칙에서 `background: var(--record-card-surface, var(--surface));`처럼 기본값을 이어받게 하고, 카드 색상이 달라지는 테마에서만 값을 선언할 수 있다. `--record-card-surface`는 확장 예시다.
- 공통 장식 이미지를 교체할 때는 하나의 테마 토큰을 해당 컴포넌트의 CSS에서 읽는다. 같은 이미지가 여러 화면에서 바뀌어야 하는 경우 공통 컴포넌트를 통해 적용한다. 화면의 작업 의미를 전달하는 아이콘은 해당 컴포넌트에서 접근 가능한 이름과 함께 관리한다.

F04의 세이지 URL은 개발자 검토용 전환 경로다. 현재 Vue 제품의 전역 스타일은 별도 파일에서 로드된다. 제품에서 테마를 적용할 때는 공통 토큰과 컴포넌트 스타일을 앱 진입점에서 연결하고, 디자인 변경 후 동일한 기록·저장·탐색 동작을 확인한다. [현재 Vue 전역 스타일](../../../../../apps/client/src/styles/main.css) · [요구사항 SET-05·SET-06 및 NFR-11](../../../requirements/requirements.md)

## 화면 시안과 템플릿 적용 위치

아래 이미지는 저장소에 있는 **데스크톱 v2 디자인 시안**이다. 문서 미리보기에서 그림이 표시되지 않으면 각 시안 아래의 PNG 파일을 열어 확인한다. 실제 F04 템플릿의 렌더링은 위 미리보기 링크에서 확인할 수 있다.

### 내 기록 홈 · 탐색과 목록

![홈 v2 시안. 왼쪽에 빠른 기록과 기록 목록, 오른쪽에 선택 자료 패널](../desktop-v2/05-flow-v2.png)

[시안 PNG 열기](../desktop-v2/05-flow-v2.png)

홈의 내 기록과 탐색 위치는 `context`, 기록 목록은 `content`, 선택 정보는 `aside`에 둔다. 탐색형 예시는 오른쪽에 선택 기록 미리보기를 두며, 시안의 이야기 재료 패널은 해당 기능에서 연결할 영역이다.

### 넓게 쓰기 · 작성과 열람

![일기 작성 v2 시안. 기록일과 본문 편집 영역, 하단 완료 버튼](../desktop-v2/08-editor-v2.png)

[시안 PNG 열기](../desktop-v2/08-editor-v2.png)

기록일과 본문은 `content`, 완료나 재시도는 `actions`에 둔다. 저장 실패 문구는 해당 본문 가까이에 배치한다. 빠른 기록과 넓게 쓰기는 같은 초안과 날짜를 사용한다.

### 전송 확인 · 단계형

![전송 확인 v2 시안. 생성 단계, 전송 자료, 확인 행동](../desktop-v2/10-transmission-v2.png)

[시안 PNG 열기](../desktop-v2/10-transmission-v2.png)

진행 단계는 `context`, 전송 안내는 `status`, 실제 전송 대상은 `content`, 생성 설정 요약은 `aside`에 둔다. 복귀와 전송 승인은 `actions`에 배치한다.

### 보관함 잠금 · 접근 제한형

![보관함 잠금 시안. 잠금 해제에 집중한 화면](../desktop-v2/19-lock.png)

[시안 PNG 열기](../desktop-v2/19-lock.png)

잠금 사유와 해제 안내는 `content`, 해제 행동은 `actions`에 둔다. 제품 앱에서는 잠금 중 보호된 목록·최근 기록·탐색 컴포넌트가 렌더링되지 않도록 셸에서 경계를 적용한다. 해제 방식은 승인된 잠금 계약에 따른다.

## 새 화면 개발 순서

1. **유형을 고른다.** 보조 패널이 필요한 목록이나 단계 화면은 `split`, 본문 중심 화면은 `reading`, 잠금과 차단 안내는 `restricted`에서 시작한다.
2. **필요한 영역만 채운다.** `title`과 `content`를 제공하고, 필요에 따라 `context`, `status`, `aside`, `actions`를 추가한다. 저장 오류와 필수 안내는 관련 입력 또는 주 콘텐츠에서 찾을 수 있게 둔다.
3. **미리보기에서 배치한다.** 아래처럼 검토용 내비게이션 링크와 화면 템플릿을 각각 추가한다. `data-screen` 값과 `template`의 ID를 일치시킨다.

   ```html
   <li><a href="../../../../design/f04/?screen=empty-records" data-screen="empty-records">빈 보관함</a></li>
   ```

   ```html
   <template id="empty-records" data-layout="reading">
     <div data-fill="title">내 기록</div>
     <div data-fill="content">
       <section class="surface">
         <p>아직 완료한 기록이 없어요.</p>
       </section>
     </div>
     <div data-fill="actions">
       <button class="primary" disabled>기록 시작</button>
     </div>
   </template>
   ```

4. **제품 앱에 옮긴다.** 아래 앱 소스의 진입점에 맞춰 공통 영역을 Vue의 이름 있는 슬롯으로 구성할 수 있다. 화면별 데이터·이벤트는 각 기능에서 연결한다. 목록에서 돌아올 때 선택 ID·스크롤·포커스를 복원하고, 작성 화면을 오갈 때 같은 초안을 유지한다. 한글 조합 중 Enter가 저장이나 단계 이동을 일으키지 않도록 한다.

| Vue 제품 소스 | 현재 역할 |
| --- | --- |
| [apps/client/src/main.ts](../../../../../apps/client/src/main.ts) · [apps/client/src/styles/main.css](../../../../../apps/client/src/styles/main.css) | 앱 진입과 전역 스타일 로드 |
| [apps/client/src/App.vue](../../../../../apps/client/src/App.vue) · [apps/client/src/app/router/index.ts](../../../../../apps/client/src/app/router/index.ts) | 라우팅 화면 배치와 홈 경로 정의 |
| [apps/client/src/pages/shared/HomePage.vue](../../../../../apps/client/src/pages/shared/HomePage.vue) | 현재 앱의 홈 페이지 |

## HTML 템플릿의 공통 영역과 화면별 영역

`templates/index.html`의 `page-layout`이 공통 구조를 정의하고, 각 예시는 `data-fill`로 내용을 채운다. 제품 Vue에서는 같은 경계를 props, 슬롯, 이벤트로 표현한다. 현재 앱의 `App.vue`는 `RouterView`를 제공하므로 아래 공통 셸과 페이지 컴포넌트 이름은 구현 위치를 설명하는 예시다.

| HTML 영역 | 공통에서 소유할 부분 | 화면에서 채울 부분 |
| --- | --- | --- |
| 앱 셸과 탐색 | 앱 이름, 허용된 메뉴, 콘텐츠 폭과 배경. 초기화 또는 잠금 상태에 따라 표시할 셸을 선택한다. | 화면 경로와 현재 위치를 전달한다. 초기화 실패·잠금 때는 보호된 페이지를 마운트하지 않는다. |
| `context`, `title` | 머리글 위치, 제목 계층과 포커스 대상 | 내 기록의 위치 표시, 전송 확인의 진행 단계, 화면 제목 |
| `status` | 안내 위치와 상태의 접근성 표현 | 초기화 오류·전송 안내·불러오는 중 같은 화면 전체 상태. 저장 오류는 해당 입력 가까이에 표시한다. |
| `content`, `aside` | 본문과 선택 보조 영역의 열, 좁은 창에서의 순서 | 편집 폼, 기록 목록, 전송할 자료, 설정 요약. 보조 영역 없이도 필수 행동에 도달할 수 있게 한다. |
| `actions` | 하단 버튼 그룹의 위치, 순서와 줄바꿈 | 돌아가기, 저장, 재시도 등 버튼 문구·활성 조건·이벤트 |
| 테마와 공통 스타일 | 색상·간격·배경 이미지 토큰, 공통 패널과 버튼 스타일 | 화면에만 필요한 표현은 화면 컴포넌트에 둔다. |

### VS-01에서 코드가 들어갈 위치

| 계층 | 책임 |
| --- | --- |
| Vue 프레젠테이션 | 기존 `apps/client/src/App.vue`와 라우터에서 화면을 연결한다. 공통 레이아웃에는 배치와 상태 표현을 두고, 기록 작성 화면에서 입력값·저장 상태를 전달하며 이벤트를 받는다. |
| `apps/client/src/application` | 동일 초안 ID와 편집 세션을 관리한다. 저장·조회 사용 사례를 호출하고, 영속 저장 성공 후 완료 목록을 갱신한다. 실패 시 편집 입력을 유지한다. |
| `apps/client/src/domain` | 기록일·완료 가능 조건·기록 식별 규칙을 정의한다. |
| `apps/client/src/adapters/tauri` → Rust | Tauri 어댑터가 요청·응답·오류를 변환한다. Rust가 보관함·키·SQLite와 관리 파일의 실제 저장 및 성공 판정을 맡는다. |

[승인된 아키텍처의 VS-01 상세 설계](../../architecture.md#vs-01-로컬-일기-상세-설계)

### Vue 적용 예시

공통 `PageLayout.vue`에서 제목과 슬롯의 배치를 정한다. 아래는 작성 화면에 필요한 슬롯을 보여주는 예시다. `context`, `status`, `aside`도 같은 방식으로 필요한 유형에 추가할 수 있다.

```vue
<script setup lang="ts">
defineProps<{ title: string }>()
</script>

<template>
  <section class="template-page" data-layout="reading">
    <header class="page-header">
      <h1 tabindex="-1">{{ title }}</h1>
    </header>
    <div class="page-content"><slot /></div>
    <footer v-if="$slots.actions" class="actions">
      <slot name="actions" />
    </footer>
  </section>
</template>
```

기록 작성 화면은 같은 초안의 본문을 받아 표시하고, 변경과 완료 요청을 상위 화면에 전달한다. `saving`과 `saveError`는 사용 사례 결과를 표시하는 입력이다. 상위 화면은 `complete`를 받으면 현재 초안의 완료 저장을 요청하고, 성공이 확인되면 저장된 기록 ID로 다시 읽기 화면에 이동한다.

```vue
<script setup lang="ts">
import PageLayout from './PageLayout.vue'

const body = defineModel<string>('body', { required: true })
defineProps<{ saving: boolean; saveError?: string }>()
defineEmits<{ complete: [] }>()
</script>

<template>
  <PageLayout title="넓게 쓰기">
    <div class="surface">
      <label for="record-body">일기 본문</label>
      <textarea id="record-body" v-model="body" rows="6" :readonly="saving" />
      <p v-if="saving" role="status">저장 중</p>
      <p v-if="saveError" role="alert">{{ saveError }}</p>
    </div>
    <template #actions>
      <button class="primary" type="button" :disabled="saving" @click="$emit('complete')">
        {{ saveError ? '저장 다시 시도' : '기록 완료' }}
      </button>
    </template>
  </PageLayout>
</template>
```

### 배경 이미지 적용

현재 템플릿 미리보기에는 기본 배경색 위에 `--canvas-image`로 CSS 그라데이션을 적용한다. 기본·세이지 테마는 색상 토큰을 바꿔 같은 배경 구조를 공유한다. 배경은 셸이 그리며 편집기와 기록 목록의 패널에는 `--surface`를 사용한다. 장식용 이미지 파일을 적용할 경우 테마 스타일시트에서 아래처럼 교체하고, 경로는 CSS 파일을 기준으로 지정한다. 사진이 일기의 내용이라면 화면의 콘텐츠 영역에서 대체 텍스트를 포함한 이미지로 표시한다.

```css
:root {
  --canvas-image: url('./assets/paper-texture.webp');
}
```

위 파일명은 실제 이미지 자산을 추가할 때의 경로 예시다. 현재 적용된 배경은 템플릿에서 바로 확인할 수 있다. [기본 미리보기](http://127.0.0.1:8765/templates/) · [세이지 미리보기](http://127.0.0.1:8765/templates/?theme=sage) · [배경 토큰](theme.css) · [배경을 그리는 CSS](templates/layouts.css)

## 변경 후 확인

1. 기본·세이지에서 같은 화면을 비교한다. 배경과 패널 위의 글자, 주요 버튼의 기본·호버·비활성 상태, 오류와 포커스의 가독성을 확인한다. 내용과 행동의 순서, 상태의 의미는 동일하게 유지한다.
2. 기준 창, 좁은 창, 200% 확대에서 가로 넘침과 읽기 흐름을 살핀다. 글꼴 대체 시 한글 제목·입력의 줄바꿈을, 컴포넌트 이미지 교체 시 크기·잘림과 접근 가능한 이름을 확인한다. 보조 패널이 아래로 이동해도 필수 안내와 주요 행동에 접근할 수 있어야 한다.
3. 제품 구현에서는 키보드 순서, 활성 포커스, 이전 화면으로 돌아갈 때의 포커스 복원, 한글 조합·삭제·붙여넣기를 확인한다. 브라우저 관찰과 macOS·Windows 실제 WebView 결과는 각각 기록한다.

[공통 영역 계약과 유형별 동작](templates/README.md) · [F04 검증 기록](README.md) · [데스크톱 v2 전체 시안](../desktop-v2/README.md)
