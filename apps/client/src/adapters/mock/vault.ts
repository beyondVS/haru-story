import { startupCodes, type DiaryRecord } from '../../application/vault'
import { hasIdentity, isRecordId, localDay } from '../../domain/recordIdentity'
import type { Invoke } from '../tauri/vault'

const example: DiaryRecord = {
  recordId: 'd9ed85fb-9307-4a2f-bd64-407850ade97a',
  recordDate: '2026-12-15',
  createdAt: '2026-12-15T10:30:00Z',
  body: '시험용 일기 B\n다시 읽을 두 번째 줄',
  fileIds: [],
}

// 개발 미리보기의 합성 자료만 메모리에 둔다. 첫 오류 뒤에는 정상 재시도를 허용한다.
export function createMockInvoke(scenario: string | null): Invoke {
  const records = new Map<string, DiaryRecord>()
  if (scenario === 'records' || scenario === 'list-error')
    records.set(example.recordId, example)
  let firstOpen = true
  let firstList = true
  let firstSave = true
  let firstCheck = true
  let ready = false
  return async (...[command, args]) => {
    if (command === 'initialize_vault') {
      if (firstOpen) {
        firstOpen = false
        if (scenario === 'offline') throw new Error('IPC unavailable')
        if (startupCodes.some((code) => code === scenario))
          return { status: 'error', code: scenario }
      }
      ready = true
      return {
        status: 'ready',
        vaultId: 'default',
        contentState: records.size ? 'hasRecords' : 'empty',
      }
    }
    if (!ready) return { status: 'error', code: 'VAULT_NOT_READY' }
    switch (command) {
      case 'list_records':
        if (
          firstList &&
          (scenario === 'list-error' ||
            (scenario === 'refresh-error' && records.size))
        ) {
          firstList = false
          return { status: 'error', code: 'RECORD_READ_FAILED' }
        }
        return {
          status: 'listed',
          records: Array.from(
            records.values(),
            ({ recordId, recordDate, createdAt, body }) => ({
              recordId,
              recordDate,
              createdAt,
              preview: body.split(/\r?\n/, 1)[0],
            }),
          ),
        }
      case 'get_record': {
        if (firstCheck && scenario === 'verify-error') {
          firstCheck = false
          return { status: 'error', code: 'RECORD_READ_FAILED' }
        }
        if (!isRecordId(args.recordId))
          return { status: 'error', code: 'INVALID_RECORD' }
        const record = records.get(args.recordId)
        return record
          ? { status: 'found', record: structuredClone(record) }
          : { status: 'notFound' }
      }
      case 'save_record': {
        const draft = args.request
        if (
          draft?.operation !== 'completeDraft' ||
          !hasIdentity(draft) ||
          draft.recordDate > localDay() ||
          typeof draft.body !== 'string' ||
          !draft.body.trim()
        ) {
          return { status: 'error', code: 'INVALID_RECORD' }
        }
        const { recordId, recordDate, createdAt, body } = draft
        const simulate = firstSave ? scenario : null
        firstSave = false
        if (simulate === 'save-error')
          return { status: 'error', code: 'RECORD_WRITE_FAILED' }
        if (simulate === 'lost-before-save') throw new Error('IPC unavailable')
        const existing = records.get(recordId)
        if (
          existing &&
          (existing.body !== body ||
            existing.recordDate !== recordDate ||
            Date.parse(existing.createdAt) !== Date.parse(createdAt))
        ) {
          return { status: 'error', code: 'INVALID_RECORD' }
        }
        if (!existing)
          records.set(recordId, {
            recordId,
            recordDate,
            createdAt,
            body,
            fileIds: [],
          })
        if (simulate === 'lost-after-save' || simulate === 'verify-error')
          throw new Error('IPC unavailable')
        return { status: 'saved', recordId }
      }
      default:
        throw new Error('Unknown vault command')
    }
  }
}
