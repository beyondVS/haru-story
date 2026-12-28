import { hasIdentity } from '../../domain/recordIdentity'
import { invoke } from '@tauri-apps/api/core'
import {
  startupCodes,
  type Vault,
  type CompleteDraft,
  type RecordPreview,
  type DiaryRecord,
} from '../../application/vault'

type Invocation =
  | [command: 'initialize_vault']
  | [command: 'save_record', args: { request: CompleteDraft }]
  | [command: 'list_records']
  | [command: 'get_record', args: { recordId: string }]

export type Invoke = (...args: Invocation) => Promise<unknown>

function isObject(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === 'object' && !Array.isArray(value)
}

function isPreview(value: unknown): value is RecordPreview {
  return (
    isObject(value) &&
    hasIdentity(value) &&
    typeof value.preview === 'string' &&
    !/[\r\n]/.test(value.preview)
  )
}

function isRecord(value: unknown): value is DiaryRecord {
  return (
    isObject(value) &&
    hasIdentity(value) &&
    typeof value.body === 'string' &&
    Array.isArray(value.fileIds) &&
    value.fileIds.every(
      (id: unknown) => typeof id === 'string' && id.trim().length > 0,
    ) &&
    (value.body.trim().length > 0 || value.fileIds.length > 0)
  )
}

function readError(value: Record<string, unknown>) {
  const code =
    value.status === 'error' &&
    (value.code === 'VAULT_NOT_READY' || value.code === 'INVALID_RECORD')
      ? value.code
      : 'RECORD_READ_FAILED'
  return { status: 'error', code } as const
}

export function createVault(call: Invoke = invoke): Vault {
  // IPC 거부 사유에는 경로나 OS 정보가 포함될 수 있어 화면과 로그에 전달하지 않는다.
  async function request(...args: Invocation) {
    try {
      const response = await call(...args)
      if (isObject(response)) return response
    } catch {
      // 연결 단절과 규격 밖 응답은 명령별로 같은 실패 경로를 사용한다.
    }
    return {}
  }

  return {
    async initialize() {
      const value = await request('initialize_vault')
      if (
        value.status === 'ready' &&
        typeof value.vaultId === 'string' &&
        value.vaultId.trim() &&
        (value.contentState === 'empty' || value.contentState === 'hasRecords')
      ) {
        return {
          status: 'ready',
          vaultId: value.vaultId,
          contentState: value.contentState,
        }
      }
      const code =
        value.status === 'error'
          ? startupCodes.find((code) => code === value.code)
          : undefined
      return { status: 'error', code: code ?? 'UNKNOWN' }
    },
    async save(draft) {
      const value = await request('save_record', { request: draft })
      if (value.status === 'saved' && value.recordId === draft.recordId) {
        return { status: 'saved', recordId: draft.recordId }
      }
      if (
        value.status === 'error' &&
        (value.code === 'INVALID_RECORD' ||
          value.code === 'RECORD_WRITE_FAILED' ||
          value.code === 'VAULT_NOT_READY')
      ) {
        return { status: 'error', code: value.code }
      }
      // 응답을 잃어도 커밋됐을 수 있다. 재전송 전에 같은 ID로 확인해야 한다.
      return { status: 'error', code: 'SAVE_OUTCOME_UNKNOWN' }
    },
    async list() {
      const value = await request('list_records')
      if (
        value.status === 'listed' &&
        Array.isArray(value.records) &&
        value.records.every(isPreview) &&
        new Set(value.records.map((record) => record.recordId)).size ===
          value.records.length
      ) {
        return { status: 'listed', records: value.records }
      }
      return readError(value)
    },
    async get(recordId) {
      const value = await request('get_record', { recordId })
      if (value.status === 'notFound') return { status: 'notFound' }
      if (
        value.status === 'found' &&
        isRecord(value.record) &&
        value.record.recordId === recordId
      ) {
        return { status: 'found', record: value.record }
      }
      return readError(value)
    },
  }
}
