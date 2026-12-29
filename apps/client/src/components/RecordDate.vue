<script lang="ts">
// 기록일에는 시각이 없으므로 기기의 시간대에 따라 요일이 바뀌지 않게 한다.
const weekday = new Intl.DateTimeFormat('ko-KR', {
  weekday: 'short',
  timeZone: 'UTC',
})
</script>

<script setup lang="ts">
import { computed } from 'vue'

const props = defineProps<{ date: string }>()
const day = computed(() => new Date(props.date))
</script>

<template>
  <time :datetime="date">
    <span class="record-year">{{ day.getUTCFullYear() }}년</span>
    {{ day.getUTCMonth() + 1 }}월 {{ day.getUTCDate() }}일
    <span class="weekday">({{ weekday.format(day) }})</span>
  </time>
</template>
