<script setup lang="ts">
import type { StartupCode } from '../../application/vault'
import PageLayout from '../../components/PageLayout.vue'

defineProps<{ code?: StartupCode }>()
defineEmits<{ retry: [] }>()

const guidance: Record<StartupCode, string> = {
  VAULT_FILES_MISSING:
    '보관함에 필요한 파일이 없어요. 휴지통이나 옮긴 위치에서 원래 자료를 모두 되돌린 뒤 다시 열어 주세요. 되돌릴 수 없다면 백업 파일과 복구 키를 준비해 주세요.',
  KEY_MISSING:
    '보관함 키를 찾지 못했어요. 이 보관함을 쓰던 컴퓨터 계정으로 로그인한 뒤 앱을 다시 실행해 주세요. 같은 계정에서도 키가 없다면 백업 파일과 복구 키를 준비해 주세요.',
  VAULT_ACCESS_DENIED:
    '현재 컴퓨터 계정에서는 보관함에 접근할 수 없어요. 보관함을 쓰던 계정으로 전환한 뒤 앱을 다시 실행해 주세요.',
  KEY_ACCESS_DENIED:
    '보관함 키에 접근할 수 없어요. 컴퓨터의 키 저장소 잠금을 풀고 접근 요청을 허용한 뒤 다시 열어 주세요.',
  KEY_STORE_UNAVAILABLE:
    '지금은 컴퓨터의 키 저장소를 사용할 수 없어요. 키 저장소가 정상 작동하면 다시 열어 주세요.',
  VAULT_DECRYPT_FAILED:
    '보관함의 암호를 풀지 못했어요. 기존 자료를 그대로 두고 백업 파일과 복구 키가 있는지 확인해 주세요.',
  VAULT_INCOMPLETE:
    '이전에 보관함을 준비하던 중 작업이 중단됐어요. 원래 자료와 백업 상태를 확인한 뒤 다시 열어 주세요.',
  VAULT_IO_FAILED:
    '보관함 파일을 열거나 만들지 못했어요. 저장 공간과 파일 접근 권한을 확인한 뒤 다시 열어 주세요.',
  SCHEMA_UNSUPPORTED:
    '이 앱 버전에서는 보관함 형식을 지원하지 않아요. 해당 형식을 지원하는 버전으로 열어 주세요.',
  MIGRATION_FAILED:
    '보관함 형식을 업데이트하지 못했어요. 저장 공간과 접근 권한을 확인한 뒤 다시 열어 주세요.',
  VAULT_NOT_READY:
    '보관함이 아직 준비되지 않았어요. 보관함을 다시 열어 주세요.',
  UNKNOWN: '보관함의 상태를 확인할 수 없어요. 잠시 후 다시 열어 주세요.',
}
</script>

<template>
  <PageLayout
    layout="restricted"
    class="surface"
    :title="code ? '보관함을 열 수 없어요' : '보관함 준비 중'"
  >
    <p v-if="code" role="alert">{{ guidance[code] }}</p>
    <p v-else role="status">이 기기의 보관함을 확인하고 있어요.</p>
    <template v-if="code" #actions>
      <button type="button" class="primary" @click="$emit('retry')">
        다시 열기
      </button>
    </template>
  </PageLayout>
</template>
