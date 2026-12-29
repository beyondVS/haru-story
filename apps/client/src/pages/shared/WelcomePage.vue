<script setup lang="ts">
import PageLayout from '../../components/PageLayout.vue'

defineEmits<{ start: [] }>()
</script>

<template>
  <PageLayout layout="welcome" title="오늘의 순간을 남겨 보세요">
    <template #illustration>
      <img class="journal" src="../../assets/journal.svg?no-inline" alt="" />
    </template>
    <p class="intro">하루의 이야기는 나만의 일상을 기록하는 공간이에요.</p>
    <div class="surface principles">
      <div>
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <rect x="4" y="4" width="16" height="13" rx="2" />
          <path d="M4 17 2 20h20l-2-3" />
        </svg>
        <h2>이 기기에 보관하는 일기</h2>
        <p>
          로그인 없이 오프라인에서도 쓸 수 있어요. 일기와 완성된 이야기는 이
          기기에 암호화해 보관해요.
        </p>
      </div>
      <div>
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <path
            d="M10 2Q11 10 18 10Q11 11 10 19Q9 11 2 10Q9 10 10 2ZM19 14Q19 18 23 18Q19 18 19 22Q19 18 15 18Q19 18 19 14Z"
          />
        </svg>
        <h2>AI를 사용할 때만 선택한 자료 전송</h2>
        <p>
          전송을 확인하면 서비스 서버와 외부 AI 제공자가 선택한 자료를 처리해요.
        </p>
        <details>
          <summary>자료 보관과 삭제 기준</summary>
          <p>
            서비스 서버는 생성이 끝나거나 최종 실패·취소가 확정되면 전송한
            자료를 삭제해요. 생성 결과는 기기 저장이 확인되면 삭제하고, 확인되지
            않으면 생성 완료 후 최대 24시간까지 보관해요.
          </p>
          <p>외부 AI 제공자는 별도의 보관·삭제 정책을 적용해요.</p>
        </details>
      </div>
      <div>
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <rect x="4" y="10" width="16" height="12" rx="2" />
          <path d="M7 10V7a5 5 0 0 1 10 0v3m-5 5v3" />
        </svg>
        <h2>백업 파일과 복구 키는 따로 보관</h2>
        <p>복구 키를 잃어버리면 암호화된 백업을 복원할 수 없어요.</p>
      </div>
    </div>
    <template #actions>
      <button type="button" class="primary" @click="$emit('start')">
        가입 없이 기록 시작 <span aria-hidden="true">→</span>
      </button>
    </template>
  </PageLayout>
</template>
