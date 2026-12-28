<script setup lang="ts">
import { computed, useTemplateRef } from 'vue'
import PageLayout from './PageLayout.vue'
import type { RecordDetail } from '../application/useVaultSession'

const props = defineProps<{ detail: RecordDetail }>()
const emit = defineEmits<{ retry: []; back: [] }>()
const result = computed(() => props.detail.result)
const layout = useTemplateRef('layout')

function retry() {
  layout.value?.focusTitle()
  emit('retry')
}
</script>

<template>
  <PageLayout ref="layout" layout="reading" title="기록 읽기">
    <template #context>
      <p class="context" aria-current="page">홈 / 다시 읽기</p>
    </template>
    <p v-if="detail.afterSave" class="saved" role="status">
      기록을 저장했어요.
    </p>
    <article v-if="result?.status === 'found'" class="surface record-body">
      <h2>
        <time :datetime="result.record.recordDate">{{
          result.record.recordDate
        }}</time>
      </h2>
      <p>{{ result.record.body }}</p>
    </article>
    <div v-else class="surface">
      <p v-if="!result" role="status">기록을 불러오고 있어요.</p>
      <p v-else-if="result.status === 'notFound'" role="status">
        이 기록을 찾을 수 없어요. 목록으로 돌아가 다시 확인해 주세요.
      </p>
      <template v-else>
        <p role="alert">기록을 불러오지 못했어요. 다시 시도해 주세요.</p>
        <button type="button" class="primary" @click="retry">
          기록 다시 불러오기
        </button>
      </template>
    </div>
    <template #actions>
      <button type="button" @click="$emit('back')">
        <span aria-hidden="true">← </span>목록으로
      </button>
    </template>
  </PageLayout>
</template>
