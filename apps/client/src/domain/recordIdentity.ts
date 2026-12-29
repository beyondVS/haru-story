export function isRecordId(value: unknown): value is string {
  return (
    typeof value === 'string' &&
    /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/.test(
      value,
    )
  )
}

export function isDay(value: unknown): value is string {
  if (typeof value !== 'string' || !/^\d{4}-\d{2}-\d{2}$/.test(value))
    return false
  const date = new Date(value)
  return (
    Number.isFinite(date.getTime()) && date.toISOString().slice(0, 10) === value
  )
}

export function hasIdentity(value: {
  recordId?: unknown
  recordDate?: unknown
  createdAt?: unknown
}) {
  return (
    isRecordId(value.recordId) &&
    isDay(value.recordDate) &&
    typeof value.createdAt === 'string' &&
    /^\d{4}-\d{2}-\d{2}T([01]\d|2[0-3]):[0-5]\d:[0-5]\d(\.\d{3})?Z$/.test(
      value.createdAt,
    ) &&
    isDay(value.createdAt.slice(0, 10))
  )
}

// 기록일은 기기의 달력 날짜로 비교한다. UTC 작성 시각과는 별개다.
export function localDay(now = new Date()) {
  return [
    now.getFullYear(),
    String(now.getMonth() + 1).padStart(2, '0'),
    String(now.getDate()).padStart(2, '0'),
  ].join('-')
}
