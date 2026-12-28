<script setup lang="ts">
import { onMounted, useTemplateRef, watch } from 'vue'

const props = defineProps<{
  title: string
  layout: 'welcome' | 'restricted' | 'reading'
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
      <slot name="context" />
      <h1 id="page-title" ref="heading" tabindex="-1">{{ title }}</h1>
      <slot />
      <footer v-if="$slots.actions" class="actions">
        <slot name="actions" />
      </footer>
    </section>
  </div>
</template>
