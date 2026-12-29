<script setup lang="ts">
import { onMounted, onUnmounted } from 'vue'
import { useVaultSession } from './application/useVaultSession'
import type { Vault } from './application/vault'
import StartupPage from './pages/shared/StartupPage.vue'
import WelcomePage from './pages/shared/WelcomePage.vue'

const props = defineProps<{ vault: Vault; preview: boolean }>()
const {
  screen,
  initialize,
  enterHome,
  editor,
  detail,
  openRecord,
  retryDetail,
  closeDetail,
} = useVaultSession(props.vault)
function warnUnsaved(event: BeforeUnloadEvent) {
  if (editor.hasDraft || editor.composing) event.preventDefault()
}

onMounted(() => {
  window.addEventListener('beforeunload', warnUnsaved)
  void initialize()
})
onUnmounted(() => window.removeEventListener('beforeunload', warnUnsaved))
</script>

<template>
  <header class="masthead">
    <strong>
      <svg
        aria-hidden="true"
        viewBox="0 0 36 36"
        width="32"
        height="32"
        fill="currentColor"
      >
        <path
          d="M15 33c2-7 4-12 6-16C18 8 26 3 35 3c0 10-4 16-12 15l-5 15zM15 24C5 25 2 17 2 11c9 0 16 4 13 13Z"
        />
      </svg>
      하루의 이야기
    </strong>
    <span v-if="screen.page === 'home'" class="current-area">내 기록</span>
    <small v-if="preview">미리보기 · 기기에 저장되지 않아요</small>
  </header>
  <main>
    <RouterView
      v-if="screen.page === 'home'"
      :list="screen.list"
      :editor="editor"
      :detail="detail"
      @open="openRecord"
      @retry-detail="retryDetail"
      @back="closeDetail"
      @retry="enterHome"
    />
    <WelcomePage v-else-if="screen.page === 'welcome'" @start="enterHome" />
    <StartupPage
      v-else
      :code="screen.page === 'blocked' ? screen.code : undefined"
      @retry="initialize"
    />
  </main>
</template>
