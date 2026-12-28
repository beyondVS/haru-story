import { computed, reactive, ref, shallowRef } from 'vue'
import { isDay, localDay } from '../domain/recordIdentity'
import type { CompleteDraft, Vault } from './vault'

type Phase =
  | 'editing'
  | 'empty'
  | 'invalidDate'
  | 'saving'
  | 'checking'
  | 'failed'
  | 'invalid'
  | 'unknown'
  | 'conflict'
  | 'saved'

export function useDiaryEditor(
  vault: Vault,
  session: {
    available: () => boolean
    refresh: (recordId: string) => Promise<void>
    block: () => void
  },
) {
  const draft = shallowRef<CompleteDraft | null>(null)
  const today = ref(localDay())
  const wide = ref(false)
  const composing = ref(false)
  const phase = ref<Phase>('editing')
  const pending = computed(
    () => phase.value === 'saving' || phase.value === 'checking',
  )
  const locked = computed(
    () =>
      pending.value || phase.value === 'unknown' || phase.value === 'conflict',
  )

  function update(change: Partial<Pick<CompleteDraft, 'body' | 'recordDate'>>) {
    if (!session.available() || locked.value) return
    const current = draft.value ?? {
      operation: 'completeDraft',
      recordId: crypto.randomUUID(),
      createdAt: new Date().toISOString(),
      recordDate: today.value,
      body: '',
    }
    draft.value = { ...current, ...change }
    phase.value = 'editing'
  }

  const body = computed({
    get: () => draft.value?.body ?? '',
    set: (value: string) => update({ body: value }),
  })
  const recordDate = computed({
    get: () => draft.value?.recordDate ?? today.value,
    set: (value: string) => update({ recordDate: value }),
  })

  function toggleWidth() {
    if (session.available() && !composing.value && !pending.value)
      wide.value = !wide.value
  }

  function reset() {
    draft.value = null
    today.value = localDay()
    wide.value = false
    phase.value = 'editing'
  }

  function discard() {
    if (!pending.value && !composing.value && phase.value !== 'unknown') reset()
  }

  async function saved(recordId: string) {
    reset()
    phase.value = 'saved'
    await session.refresh(recordId)
  }

  // 응답 유실 뒤에는 제출한 원본을 잠그고 조회만 한다. 미저장이 확인돼야 다시 쓸 수 있다.
  async function verify(submitted: CompleteDraft, invalid = false) {
    phase.value = 'checking'
    const result = await vault.get(submitted.recordId)
    if (result.status === 'error') {
      phase.value = 'unknown'
      if (result.code === 'VAULT_NOT_READY') session.block()
    } else if (result.status === 'notFound') {
      phase.value = invalid ? 'invalid' : 'failed'
    } else {
      const record = result.record
      if (
        record.recordId === submitted.recordId &&
        record.body === submitted.body &&
        record.recordDate === submitted.recordDate &&
        Date.parse(record.createdAt) === Date.parse(submitted.createdAt)
      ) {
        await saved(submitted.recordId)
      } else {
        phase.value = 'conflict'
      }
    }
  }

  async function complete() {
    if (
      !session.available() ||
      composing.value ||
      pending.value ||
      phase.value === 'conflict'
    )
      return
    const submitted = draft.value
    if (submitted && phase.value === 'unknown') return verify(submitted)
    today.value = localDay()
    if (!submitted || !submitted.body.trim()) {
      phase.value = 'empty'
      return
    }
    if (!isDay(submitted.recordDate) || submitted.recordDate > today.value) {
      phase.value = 'invalidDate'
      return
    }

    phase.value = 'saving'
    const result = await vault.save(submitted)
    if (result.status === 'saved' && result.recordId === submitted.recordId) {
      await saved(submitted.recordId)
    } else if (
      result.status === 'saved' ||
      result.code === 'SAVE_OUTCOME_UNKNOWN' ||
      result.code === 'INVALID_RECORD'
    ) {
      await verify(
        submitted,
        result.status === 'error' && result.code === 'INVALID_RECORD',
      )
    } else {
      phase.value = 'failed'
      if (result.code === 'VAULT_NOT_READY') session.block()
    }
  }

  return reactive({
    body,
    recordDate,
    wide,
    composing,
    phase,
    pending,
    locked,
    hasDraft: computed(() => draft.value !== null),
    today,
    updateToday: () => {
      today.value = localDay()
    },
    complete,
    discard,
    toggleWidth,
  })
}

export type DiaryEditor = ReturnType<typeof useDiaryEditor>
