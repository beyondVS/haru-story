export const startupCodes = [
  'VAULT_FILES_MISSING',
  'KEY_MISSING',
  'VAULT_ACCESS_DENIED',
  'KEY_ACCESS_DENIED',
  'KEY_STORE_UNAVAILABLE',
  'VAULT_DECRYPT_FAILED',
  'VAULT_INCOMPLETE',
  'VAULT_IO_FAILED',
  'SCHEMA_UNSUPPORTED',
  'MIGRATION_FAILED',
  'VAULT_NOT_READY',
] as const

export type StartupCode = (typeof startupCodes)[number] | 'UNKNOWN'
export type Failure<C extends string> = { status: 'error'; code: C }
export type Initialization =
  | { status: 'ready'; vaultId: string; contentState: 'empty' | 'hasRecords' }
  | Failure<StartupCode>

interface RecordIdentity {
  readonly recordId: string
  readonly recordDate: string
  readonly createdAt: string
}

export interface CompleteDraft extends RecordIdentity {
  readonly operation: 'completeDraft'
  readonly body: string
}

export interface RecordPreview extends RecordIdentity {
  readonly preview: string
}

export interface DiaryRecord extends RecordIdentity {
  readonly body: string
  readonly fileIds: string[]
}

export type SaveResult =
  | { status: 'saved'; recordId: string }
  | Failure<
      | 'INVALID_RECORD'
      | 'VAULT_NOT_READY'
      | 'RECORD_WRITE_FAILED'
      | 'SAVE_OUTCOME_UNKNOWN'
    >
type ReadFailure = Failure<
  'VAULT_NOT_READY' | 'RECORD_READ_FAILED' | 'INVALID_RECORD'
>
export type ListResult =
  { status: 'listed'; records: RecordPreview[] } | ReadFailure
export type DetailResult =
  | { status: 'found'; record: DiaryRecord }
  | { status: 'notFound' }
  | ReadFailure

export interface Vault {
  initialize(): Promise<Initialization>
  save(request: CompleteDraft): Promise<SaveResult>
  list(): Promise<ListResult>
  get(recordId: string): Promise<DetailResult>
}
