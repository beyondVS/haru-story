import { shallowRef } from 'vue'
import { useDiaryEditor } from './useDiaryEditor'
import type { ListResult, StartupCode, Vault } from './vault'

type Screen =
  | { page: 'opening' }
  | { page: 'blocked'; code: StartupCode }
  | { page: 'welcome' }
  | { page: 'home'; list: ListResult | null }

export function useVaultSession(vault: Vault) {
  const screen = shallowRef<Screen>({ page: 'opening' })

  let vaultId: string | undefined
  function block() {
    screen.value = { page: 'blocked', code: 'VAULT_NOT_READY' }
  }

  const editor = useDiaryEditor(vault, {
    available: () => screen.value.page === 'home' && screen.value.list !== null,
    refresh: loadHome,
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

  async function initialize() {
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

  return { screen, initialize, enterHome, editor }
}
