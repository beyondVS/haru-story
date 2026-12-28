<script setup lang="ts">
import { computed, useTemplateRef, watch } from 'vue'
import DiaryComposer from '../../components/DiaryComposer.vue'
import type { DiaryEditor } from '../../application/useDiaryEditor'
import type { HomeList, RecordDetail } from '../../application/useVaultSession'
import RecordReader from '../../components/RecordReader.vue'
import type { RecordPreview } from '../../application/vault'
import PageLayout from '../../components/PageLayout.vue'

const props = defineProps<{
  list: HomeList | null
  editor: DiaryEditor
  detail: RecordDetail | null
}>()
const composer = useTemplateRef('composer')
const emit = defineEmits<{
  retry: []
  open: [recordId: string]
  back: []
  retryDetail: []
}>()

const historyHeading = useTemplateRef('historyHeading')
function retryList() {
  historyHeading.value?.focus()
  emit('retry')
}

const groups = computed(() => {
  const dates = new Map<string, RecordPreview[]>()
  if (props.list && props.list.status !== 'error') {
    for (const record of props.list.records) {
      const group = dates.get(record.recordDate)
      if (group) group.push(record)
      else dates.set(record.recordDate, [record])
    }
  }
  return dates
})

let returnTo: { recordId: string; scroll: number } | undefined
watch(
  () => props.detail,
  (current, previous) => {
    if (current && !previous) {
      returnTo = { recordId: current.recordId, scroll: window.scrollY }
    }
  },
)
watch(
  () => props.list,
  (list) => {
    if (!list || !returnTo || props.detail) return
    const row = document.getElementById('record-' + returnTo.recordId)
    if (row) {
      window.scrollTo(0, returnTo.scroll)
      row.focus({ preventScroll: true })
      row.scrollIntoView({ block: 'nearest' })
    } else {
      historyHeading.value?.focus()
    }
    returnTo = undefined
  },
  { flush: 'post' },
)
</script>

<template>
  <RecordReader
    v-if="detail"
    :detail="detail"
    @retry="$emit('retryDetail')"
    @back="$emit('back')"
  />
  <PageLayout
    v-else
    layout="reading"
    :class="editor.wide ? 'wide-page' : 'home-page'"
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
      <h2 id="history-heading" ref="historyHeading" tabindex="-1">다시 읽기</h2>
      <p v-if="!list" role="status">기록을 불러오고 있어요.</p>
      <div v-else-if="list.status !== 'listed'" class="surface list-notice">
        <p role="alert">
          {{
            list.status === 'incomplete'
              ? '저장한 기록을 목록에서 확인하지 못했어요. 목록을 다시 불러와 주세요.'
              : '완료한 기록을 불러오지 못했어요.'
          }}
        </p>
        <button
          type="button"
          class="primary"
          :disabled="editor.pending"
          @click="retryList"
        >
          다시 불러오기
        </button>
      </div>
      <div v-if="groups.size" class="record-days">
        <section
          v-for="[date, records] in groups"
          :key="date"
          class="record-group"
        >
          <h3>
            <time :datetime="date">{{ date }}</time>
          </h3>
          <ul class="records">
            <li v-for="(record, index) in records" :key="record.recordId">
              <button
                :id="'record-' + record.recordId"
                type="button"
                :disabled="editor.pending || editor.composing"
                :aria-label="
                  date + ' ' + (index + 1) + '번째 기록 읽기 ' + record.preview
                "
                @click="$emit('open', record.recordId)"
              >
                <span>{{ record.preview }}</span>
                <span class="read-action"
                  >읽기 <span aria-hidden="true">›</span></span
                >
              </button>
            </li>
          </ul>
        </section>
      </div>
      <div v-else-if="list?.status === 'listed'" class="surface empty">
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
