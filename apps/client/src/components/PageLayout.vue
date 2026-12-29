<script setup lang="ts">
import { onMounted, useTemplateRef, watch } from 'vue'

const props = defineProps<{
  title: string
  layout: 'welcome' | 'restricted' | 'home' | 'reading'
}>()
const heading = useTemplateRef('heading')
function focusTitle() {
  heading.value?.focus()
}
defineExpose({ focusTitle })
onMounted(focusTitle)
watch(() => props.title, focusTitle, { flush: 'post' })
</script>

<template>
  <div class="page" :class="layout">
    <slot name="illustration" />
    <section aria-labelledby="page-title">
      <h1 id="page-title" ref="heading" tabindex="-1">
        <template v-if="layout === 'home' || layout === 'reading'">
          <svg class="home-icon" aria-hidden="true" viewBox="0 0 24 24">
            <path d="m2 11 10-8 10 8m-17-2v12h5v-7h4v7h5V9" />
          </svg>
          <span v-if="layout === 'reading'" class="context"
            >홈 <span aria-hidden="true">›</span></span
          >
        </template>
        {{ title }}
      </h1>
      <div class="page-body"><slot /></div>
      <footer v-if="$slots.actions" class="actions">
        <slot name="actions" />
      </footer>
    </section>
  </div>
</template>
