const byId = (id) => document.getElementById(id)
const workspace = byId('workspace')
const startup = byId('startup')
const fields = byId('fields')
const editor = byId('editor')
const body = byId('body')
const day = byId('day')
const status = byId('save-status')
const error = byId('save-error')
const saveButton = byId('save')
const records = byId('records')
const home = byId('home')
const saved = new Map()
const edits = new Map()
const pause = () => new Promise((resolve) => setTimeout(resolve, 350))

if (new URLSearchParams(location.search).get('theme') === 'sage') {
  const theme = document.createElement('link')
  theme.rel = 'stylesheet'
  theme.href = 'theme-sage.css'
  document.head.append(theme)
}

const now = new Date()
const today = [
  now.getFullYear(),
  String(now.getMonth() + 1).padStart(2, '0'),
  String(now.getDate()).padStart(2, '0'),
].join('-')
day.max = today

let sequence = 0
const newDraft = () => ({ id: String(++sequence), body: '', day: today })
let quickDraft = newDraft()
let draft = quickDraft
let selectedId
let pending = false
let composing = false

function showEditor(mode, focus, reload = true) {
  workspace.dataset.view = mode
  editor.hidden = false
  editor.classList.toggle('wide', mode === 'wide')
  byId('history').hidden = mode !== 'home'
  byId('detail').hidden = true
  byId('page-title').textContent = mode === 'home' ? '내 기록' : '일기 쓰기'
  byId('editor-title').textContent =
    mode === 'home' ? '빠른 기록' : draft.createdAt ? '기록 수정' : '넓게 쓰기'
  byId('expand').textContent = mode === 'home' ? '넓게 쓰기' : '홈으로 돌아가기'
  if (mode === 'home') {
    home.setAttribute('aria-current', 'page')
  } else {
    home.removeAttribute('aria-current')
  }
  editor.dataset.draftId = draft.id
  if (reload) {
    body.value = draft.body
    body.setCustomValidity('')
    day.value = draft.day
  }
  error.textContent = draft.error ?? ''
  saveButton.textContent = draft.error ? '저장 다시 시도' : '기록 완료'
  if (focus) {
    focus.focus()
  }
}

function showHome(focus, preserveInput = false) {
  draft = quickDraft
  showEditor('home', focus, !preserveInput)
}

function renderRecords() {
  records.replaceChildren()
  byId('empty').hidden = saved.size > 0
  // 최신 완료 순서는 합성 목록의 표시 순서다. 제품 정렬은 Q-13a에서 정한다.
  for (const entry of [...saved.values()].reverse()) {
    const item = document.createElement('li')
    const button = document.createElement('button')
    const date = document.createElement('time')
    date.dateTime = entry.day
    date.textContent = entry.day
    button.dataset.recordId = entry.id
    button.append(date, entry.body.split('\n')[0] || '일기')
    button.addEventListener('click', () => showDetail(entry.id))
    item.append(button)
    records.append(item)
  }
}

function showDetail(id, afterSave = false) {
  const entry = saved.get(id)
  selectedId = id
  workspace.dataset.view = 'detail'
  editor.hidden = true
  byId('history').hidden = true
  byId('detail').hidden = false
  home.removeAttribute('aria-current')
  byId('page-title').textContent = '내 기록'
  byId('detail-day').dateTime = entry.day
  byId('detail-day').textContent = entry.day
  byId('detail-body').textContent = entry.body
  if (!afterSave) {
    status.textContent = ''
  }
  byId('detail-title').focus()
}

function setPending(value) {
  pending = value
  fields.disabled = value
  for (const id of [
    'home',
    'restart',
    'start-writing',
    'fail-startup',
    'fail-save',
  ]) {
    byId(id).disabled = value
  }
  for (const button of records.querySelectorAll('button')) {
    button.disabled = value
  }
}

async function initialize(moveFocus) {
  setPending(true)
  workspace.hidden = true
  startup.hidden = false
  byId('retry-startup').hidden = true
  byId('startup-title').textContent = '보관함 준비 중'
  const startupStatus = byId('startup-status')
  startupStatus.dataset.state = ''
  startupStatus.textContent = '기록을 읽을 수 있도록 보관함을 확인하고 있어요.'
  if (moveFocus) {
    byId('startup-title').focus()
  }
  const failed = byId('fail-startup').checked
  await pause()
  setPending(false)
  if (failed) {
    byId('startup-title').textContent = '보관함을 열 수 없어요'
    startupStatus.dataset.state = 'error'
    startupStatus.textContent =
      '보관함 접근을 확인하지 못했어요. 시험 설정에서 초기화 실패를 해제한 뒤 다시 열어주세요.'
    byId('retry-startup').hidden = false
    byId('retry-startup').focus()
    return
  }
  startup.hidden = true
  workspace.hidden = false
  status.textContent = ''
  renderRecords()
  showHome(moveFocus ? byId('page-title') : null)
}

body.addEventListener('compositionstart', () => {
  composing = true
})
body.addEventListener('compositionend', () => {
  composing = false
  draft.body = body.value
})
body.addEventListener('input', () => {
  draft.body = body.value
  body.setCustomValidity('')
})
day.addEventListener('input', () => {
  draft.day = day.value
})

byId('expand').addEventListener('click', () => {
  if (composing || pending) {
    return
  }
  if (workspace.dataset.view === 'home') {
    showEditor('wide', body, false)
  } else {
    showHome(body, draft === quickDraft)
  }
})

home.addEventListener('click', () => {
  status.textContent = ''
  showHome(byId('page-title'), draft === quickDraft)
})
byId('start-writing').addEventListener('click', () => body.focus())
byId('edit').addEventListener('click', () => {
  draft = edits.get(selectedId) ?? { ...saved.get(selectedId) }
  edits.set(selectedId, draft)
  showEditor('wide', body)
})
byId('restart').addEventListener('click', () => initialize(true))
byId('retry-startup').addEventListener('click', () => initialize(true))

byId('entry-form').addEventListener('submit', async (event) => {
  event.preventDefault()
  if (pending || composing) {
    return
  }
  if (!body.value.trim()) {
    body.setCustomValidity('본문을 입력해 주세요.')
    body.reportValidity()
    return
  }

  const failed = byId('fail-save').checked
  const entry = {
    id: draft.id,
    day: day.value,
    body: body.value,
    createdAt: draft.createdAt ?? new Date().toISOString(),
  }
  setPending(true)
  error.textContent = ''
  status.dataset.state = ''
  status.textContent = '저장 중…'
  await pause()
  setPending(false)

  if (failed) {
    status.textContent = ''
    draft.error = draft.createdAt
      ? '수정 내용을 저장하지 못했어요. 이전 저장본과 현재 입력을 유지했어요.'
      : '기록을 저장하지 못했어요. 입력을 유지했으니 다시 시도해 주세요.'
    error.textContent = draft.error
    saveButton.textContent = '저장 다시 시도'
    saveButton.focus()
    return
  }

  saved.set(entry.id, entry)
  edits.delete(entry.id)
  if (draft === quickDraft) {
    quickDraft = newDraft()
  }
  renderRecords()
  status.dataset.state = 'success'
  status.textContent = '기록을 저장했어요.'
  showDetail(entry.id, true)
})

initialize(false)
