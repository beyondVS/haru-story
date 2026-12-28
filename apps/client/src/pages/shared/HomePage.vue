<script setup lang="ts">
import { useTemplateRef } from 'vue'
import DiaryComposer from '../../components/DiaryComposer.vue'
import type { DiaryEditor } from '../../application/useDiaryEditor'
import type { ListResult } from '../../application/vault'
import PageLayout from '../../components/PageLayout.vue'

defineProps<{ list: ListResult | null; editor: DiaryEditor }>()
const composer = useTemplateRef('composer')
defineEmits<{ retry: [] }>()
</script>

<template>
  <PageLayout
    layout="reading"
    :class="{ 'wide-page': editor.wide }"
    :title="editor.wide ? '넓게 쓰기' : '내 기록'"
  >
    <template #context
      ><p class="context" aria-current="page">
        홈{{ editor.wide ? ' / 일기 작성' : '' }}
      </p></template
    >
    <DiaryComposer ref="composer" :editor="editor" :loading="!list" />
    <section
      v-if="!editor.wide"
      class="history"
      aria-labelledby="history-heading"
    >
      <h2 id="history-heading">다시 읽기</h2>
      <p v-if="!list" role="status">기록을 불러오고 있어요.</p>
      <div v-else-if="list.status === 'error'" class="surface">
        <p role="alert">완료한 기록을 불러오지 못했어요.</p>
        <button
          type="button"
          class="primary"
          :disabled="editor.pending"
          @click="$emit('retry')"
        >
          다시 불러오기
        </button>
      </div>
      <ul v-else-if="list.records.length" class="records">
        <li
          v-for="record in list.records"
          :key="record.recordId"
          class="surface"
        >
          <time :datetime="record.recordDate">{{ record.recordDate }}</time>
          <p>{{ record.preview }}</p>
        </li>
      </ul>
      <div v-else class="surface empty">
        <img src="../../assets/journal.svg?no-inline" alt="" width="100" />
        <div>
          <p>아직 완료한 기록이 없어요.</p>
          <button
            type="button"
            :disabled="editor.pending"
            @click="composer?.focusBody()"
          >
            {{ editor.hasDraft ? '계속 쓰기' : '기록 시작' }}
          </button>
        </div>
      </div>
    </section>
  </PageLayout>
</template>
