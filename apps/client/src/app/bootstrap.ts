import { createPinia } from 'pinia'
import { createApp } from 'vue'
import App from '../App.vue'
import type { Vault } from '../application/vault'
import { router } from './router'

export function bootstrap(vault: Vault, preview = false) {
  return createApp(App, { vault, preview }).use(createPinia()).use(router)
}
