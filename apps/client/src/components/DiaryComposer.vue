<script setup lang="ts">
import { computed, nextTick, toRefs, useTemplateRef } from 'vue'
import type { DiaryEditor } from '../application/useDiaryEditor'

const props = defineProps<{ editor: DiaryEditor; loading: boolean }>()
const { body, recordDate, composing } = toRefs(props.editor)
const dateInput = useTemplateRef('dateInput')
const textInput = useTemplateRef('textInput')
const saveButton = useTemplateRef('saveButton')
const status = useTemplateRef('status')
const confirmDiscard = useTemplateRef('confirmDiscard')

const errors = {
  empty: '본문을 입력해 주세요.',
  invalidDate: '기록일은 오늘이나 이전 날짜를 선택해 주세요.',
  invalid: '기록을 저장하지 못했어요. 본문과 기록일을 확인해 주세요.',
  failed:
    '기록을 저장하지 못했어요. 입력한 내용은 그대로예요. 다시 시도해 주세요.',
  unknown: '저장 여부를 확인할 수 없어요. 같은 기록을 다시 조회해 주세요.',
  conflict:
    '이미 저장된 기록과 내용이 달라요. 기존 기록은 그대로예요. 입력한 내용을 복사해 보관해 주세요.',
}
const messages = {
  editing: '',
  saving: '저장 중…',
  checking: '저장 결과를 확인하고 있어요.',
  saved: '기록을 저장했어요.',
  ...errors,
}
const labels: Partial<Record<DiaryEditor['phase'], string>> = {
  saving: '저장 중…',
  checking: '확인 중…',
  unknown: '저장 여부 다시 확인',
  failed: '저장 다시 시도',
}
const label = computed(() => labels[props.editor.phase] ?? '기록 완료')

function focusBody() {
  textInput.value?.focus()
}
defineExpose({ focusBody })

async function toggleWidth() {
  props.editor.toggleWidth()
  await nextTick()
  focusBody()
}

async function complete() {
  await props.editor.complete()
  await nextTick()
  switch (props.editor.phase) {
    case 'empty':
      focusBody()
      break
    case 'invalidDate':
      dateInput.value?.focus()
      break
    case 'saved':
    case 'conflict':
      status.value?.focus()
      break
    default:
      saveButton.value?.focus()
  }
}

async function discard() {
  props.editor.discard()
  confirmDiscard.value?.close()
  await nextTick()
  focusBody()
}
</script>

<template>
  <section
    class="composer"
    :class="{ wide: editor.wide }"
    :aria-label="editor.wide ? '넓게 쓰기' : '빠른 기록'"
  >
    <div class="editor-heading">
      <label class="record-day">
        기록일
        <input
          ref="dateInput"
          v-model="recordDate"
          type="date"
          :max="editor.today"
          :disabled="editor.locked || loading"
          :aria-invalid="editor.phase === 'invalidDate'"
          aria-describedby="save-message"
          @focus="editor.updateToday"
        />
      </label>
      <button
        v-if="editor.hasDraft && editor.phase !== 'unknown'"
        type="button"
        class="discard"
        :disabled="composing || editor.pending || loading"
        @click="confirmDiscard?.showModal()"
      >
        편집본 삭제
      </button>
    </div>
    <div class="editor-panel">
      <label for="diary-body" class="prompt">
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <path
            d="m4 15 12-12a2 2 0 0 1 3 0l2 2a2 2 0 0 1 0 3L9 20l-6 1zM14 5l5 5"
          />
        </svg>
        오늘 어떤 일이 있었나요?
      </label>
      <textarea
        id="diary-body"
        ref="textInput"
        v-model="body"
        rows="2"
        placeholder="하루의 한 장면을 남겨보세요."
        :readonly="editor.locked || loading"
        :aria-invalid="editor.phase === 'empty'"
        aria-describedby="save-message"
        @focus="editor.updateToday"
        @compositionstart="composing = true"
        @compositionend="composing = false"
      />
      <p
        v-if="editor.phase in errors"
        id="save-message"
        ref="status"
        role="alert"
        tabindex="-1"
      >
        {{ messages[editor.phase] }}
      </p>
      <p v-else id="save-message" ref="status" role="status" tabindex="-1">
        {{ messages[editor.phase] }}
      </p>
      <div class="actions">
        <button
          type="button"
          class="expand"
          :disabled="loading || editor.pending || composing"
          @click="toggleWidth"
        >
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <path v-if="editor.wide" d="M20 12H4m7-7-7 7 7 7" />
            <path v-else d="M14 4h6v6M20 4l-7 7M4 14v6h6m-6 0 7-7" />
          </svg>
          {{ editor.wide ? '빠른 기록으로' : '넓게 쓰기' }}
        </button>
        <button
          v-if="editor.phase !== 'conflict'"
          ref="saveButton"
          type="button"
          class="primary"
          :disabled="loading || composing || editor.pending"
          @click="complete"
        >
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <circle cx="12" cy="12" r="9" />
            <path d="m8 12 3 3 5-6" />
          </svg>
          {{ label }}
        </button>
      </div>
    </div>
    <dialog
      ref="confirmDiscard"
      class="surface"
      aria-labelledby="discard-title"
      aria-describedby="discard-note"
    >
      <h2 id="discard-title">편집본을 삭제할까요?</h2>
      <p id="discard-note">
        지금 입력한 내용은 사라져요. 완료한 기록은 그대로 남아요.
      </p>
      <div class="actions">
        <button type="button" autofocus @click="confirmDiscard?.close()">
          계속 쓰기
        </button>
        <button type="button" class="primary" @click="discard">삭제</button>
      </div>
    </dialog>
  </section>
</template>
