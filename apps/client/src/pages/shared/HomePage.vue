<script setup lang="ts">
import type { ListResult } from '../../application/vault'
import PageLayout from '../../components/PageLayout.vue'

defineProps<{ list: ListResult | null }>()
defineEmits<{ retry: [] }>()
</script>

<template>
  <PageLayout layout="reading" title="내 기록">
    <template #context><p class="context" aria-current="page">홈</p></template>
    <p v-if="!list" role="status">기록을 불러오고 있어요.</p>
    <div v-else-if="list.status === 'error'" class="surface">
      <p role="alert">완료한 기록을 불러오지 못했어요.</p>
      <button type="button" class="primary" @click="$emit('retry')">
        다시 불러오기
      </button>
    </div>
    <ul v-else-if="list.records.length" class="records">
      <li v-for="record in list.records" :key="record.recordId" class="surface">
        <time :datetime="record.recordDate">{{ record.recordDate }}</time>
        <p>{{ record.preview }}</p>
      </li>
    </ul>
    <div v-else class="surface empty">
      <img src="../../assets/journal.svg?no-inline" alt="" width="200" />
      <p>아직 완료한 기록이 없어요.</p>
    </div>
  </PageLayout>
</template>
