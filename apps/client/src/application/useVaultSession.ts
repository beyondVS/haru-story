import { shallowRef } from 'vue'
import { useDiaryEditor } from './useDiaryEditor'
import type { DetailResult, ListResult, StartupCode, Vault } from './vault'

export interface RecordDetail {
  readonly recordId: string
  readonly afterSave: boolean
  readonly result: DetailResult | null
}

type Screen =
  | { page: 'opening' }
  | { page: 'blocked'; code: StartupCode }
  | { page: 'welcome' }
  | { page: 'home'; list: ListResult | null }

export function useVaultSession(vault: Vault) {
  const screen = shallowRef<Screen>({ page: 'opening' })

  const detail = shallowRef<RecordDetail | null>(null)
  let vaultId: string | undefined
  function block() {
    detail.value = null
    screen.value = { page: 'blocked', code: 'VAULT_NOT_READY' }
  }

  const editor = useDiaryEditor(vault, {
    available: () =>
      !detail.value &&
      screen.value.page === 'home' &&
      screen.value.list !== null,
    async refresh(recordId) {
      await loadHome()
      await openRecord(recordId, true)
    },
    block,
  })

  async function loadHome() {
    screen.value = { page: 'home', list: null }
    const list = await vault.list()
    screen.value =
      list.status === 'error' && list.code === 'VAULT_NOT_READY'
        ? { page: 'blocked', code: list.code }
        : { page: 'home', list }
  }

  async function readRecord(recordId: string, afterSave: boolean) {
    const pending = { recordId, afterSave, result: null }
    detail.value = pending
    const result = await vault.get(recordId)
    // 목록으로 돌아가거나 같은 기록을 다시 열었으면 이전 요청은 반영하지 않는다.
    if (detail.value !== pending) return
    if (result.status === 'error' && result.code === 'VAULT_NOT_READY') {
      block()
      return
    }
    detail.value = { recordId, afterSave, result }
  }

  async function openRecord(recordId: string, afterSave = false) {
    const current = screen.value
    if (
      current.page !== 'home' ||
      current.list?.status !== 'listed' ||
      detail.value ||
      editor.pending ||
      editor.composing ||
      editor.wide ||
      !current.list.records.some((record) => record.recordId === recordId)
    )
      return
    await readRecord(recordId, afterSave)
  }

  async function retryDetail() {
    const selected = detail.value
    if (selected?.result?.status === 'error')
      await readRecord(selected.recordId, selected.afterSave)
  }

  async function closeDetail() {
    if (!detail.value) return
    detail.value = null
    await loadHome()
  }

  async function initialize() {
    detail.value = null
    screen.value = { page: 'opening' }
    const result = await vault.initialize()
    if (result.status === 'error') {
      screen.value = { page: 'blocked', code: result.code }
      return
    }
    // 다른 보관함에 직전 세션의 입력이 노출되거나 저장되지 않도록 한다.
    if (editor.hasDraft && result.vaultId !== vaultId) {
      screen.value = { page: 'blocked', code: 'VAULT_ACCESS_DENIED' }
      return
    }
    vaultId = result.vaultId
    if (result.contentState === 'empty' && !editor.hasDraft) {
      screen.value = { page: 'welcome' }
    } else {
      await loadHome()
    }
  }

  async function enterHome() {
    if (editor.pending) return
    const current = screen.value
    if (
      current.page === 'welcome' ||
      (current.page === 'home' && current.list?.status === 'error')
    ) {
      await loadHome()
    }
  }

  return {
    screen,
    initialize,
    enterHome,
    editor,
    detail,
    openRecord,
    retryDetail,
    closeDetail,
  }
}
