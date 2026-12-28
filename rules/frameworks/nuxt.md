# Nuxt 개발 규칙

## SSR과 상태

- 서버 렌더링 결과를 클라이언트에서 이어 쓸 때는 `useFetch()`나 `useAsyncData()`로 중복 요청을 피합니다.
- SSR과 hydration 사이에 공유할 상태는 `useState()` 등 요청별로 격리되는 방식을 사용합니다.
  사용자별 상태를 서버 모듈의 전역 변수에 저장하지 않습니다.
- 브라우저 API에 의존하는 코드는 마운트 이후에 실행하거나 `<ClientOnly>` 또는 `.client.vue`로 분리합니다.

## 서버 경로와 설정

- 기본 서버 디렉터리에서 `server/api/`는 `/api` 경로에, `server/routes/`는 해당 접두사가 없는 경로에 사용합니다.
- 요청 전반에 적용하는 서버 미들웨어는 `server/middleware/`에 둡니다.
  페이지 이동을 제어하는 라우트 미들웨어와 구분합니다.
- 비밀값은 `runtimeConfig`의 서버 전용 키로 선언하고 서버에서만 `useRuntimeConfig()`로 읽습니다.
  `runtimeConfig.public`, 클라이언트로 전달되는 상태나 응답에 비밀값을 포함하지 않습니다.

## 페이지 메타데이터

- 검색이나 공유에 필요한 메타데이터는 `useSeoMeta()` 또는 `useHead()`로 설정하고 서버 렌더링 결과를 확인합니다.
