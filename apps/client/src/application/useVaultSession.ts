import { shallowRef } from 'vue'
import { useDiaryEditor } from './useDiaryEditor'
import type {
  DetailResult,
  ListResult,
  RecordPreview,
  StartupCode,
  Vault,
} from './vault'

export interface RecordDetail {
  readonly recordId: string
  readonly afterSave: boolean
  readonly result: DetailResult | null
}

// 목록에 저장 직후의 ID가 빠진 경우는 클라이언트에서만 구분한다.
export type HomeList =
  ListResult | { status: 'incomplete'; records: RecordPreview[] }

type Screen =
  | { page: 'opening' }
  | { page: 'blocked'; code: StartupCode }
  | { page: 'welcome' }
  | { page: 'home'; list: HomeList | null }

export function useVaultSession(vault: Vault) {
  const screen = shallowRef<Screen>({ page: 'opening' })

  const detail = shallowRef<RecordDetail | null>(null)
  const awaitingListing = new Set<string>()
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
      awaitingListing.add(recordId)
      await loadHome()
      await openRecord(recordId, true)
    },
    block,
  })

  async function loadHome() {
    screen.value = { page: 'home', list: null }
    const list = await vault.list()
    if (list.status === 'error') {
      if (list.code === 'VAULT_NOT_READY') block()
      else screen.value = { page: 'home', list }
      return
    }

    // 조회 실패와 재시도 사이에 다음 일기를 작성해도 미확인 ID를 유지한다.
    if (awaitingListing.size) {
      for (const record of list.records) awaitingListing.delete(record.recordId)
    }
    screen.value = {
      page: 'home',
      list: awaitingListing.size
        ? { status: 'incomplete', records: list.records }
        : list,
    }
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
      !current.list ||
      current.list.status === 'error' ||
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
    if (vaultId !== result.vaultId) {
      if (editor.hasDraft) {
        screen.value = { page: 'blocked', code: 'VAULT_ACCESS_DENIED' }
        return
      }
      awaitingListing.clear()
      editor.discard()
      vaultId = result.vaultId
    }
    if (
      result.contentState === 'empty' &&
      !editor.hasDraft &&
      !awaitingListing.size
    ) {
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
      (current.page === 'home' &&
        current.list &&
        current.list.status !== 'listed')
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
