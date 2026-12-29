import { isTauri } from '@tauri-apps/api/core'
import { createVault } from './adapters/tauri/vault'
import { bootstrap } from './app/bootstrap'
import './styles/main.css'

async function start() {
  if (import.meta.env.DEV && import.meta.env.MODE === 'mock' && !isTauri()) {
    const { createMockInvoke } = await import('./adapters/mock/vault')
    const scenario = new URLSearchParams(location.search).get('mock')
    bootstrap(createVault(createMockInvoke(scenario)), true).mount('#app')
    return
  }
  bootstrap(createVault()).mount('#app')
}

void start()
