import { shallowRef } from 'vue'
import type { ListResult, StartupCode, Vault } from './vault'

type Screen =
  | { page: 'opening' }
  | { page: 'blocked'; code: StartupCode }
  | { page: 'welcome' }
  | { page: 'home'; list: ListResult | null }

export function useVaultSession(vault: Vault) {
  const screen = shallowRef<Screen>({ page: 'opening' })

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
    } else if (result.contentState === 'empty') {
      screen.value = { page: 'welcome' }
    } else {
      await loadHome()
    }
  }

  async function enterHome() {
    const current = screen.value
    if (
      current.page === 'welcome' ||
      (current.page === 'home' && current.list?.status === 'error')
    ) {
      await loadHome()
    }
  }

  return { screen, initialize, enterHome }
}
