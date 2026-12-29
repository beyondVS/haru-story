import assert from 'node:assert/strict'
import { after, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { clearMocks, mockIPC } from '@tauri-apps/api/mocks'
import { createServer } from 'vite'
import { h } from 'vue'
import { renderToString } from 'vue/server-renderer'

// 제품의 Vite 설정으로 Vue와 TypeScript를 읽되 HTTP 포트는 열지 않는다.
const vite = await createServer({
  root: fileURLToPath(new URL('../', import.meta.url)),
  server: { middlewareMode: true, hmr: false, watch: null },
  optimizeDeps: { noDiscovery: true, include: [] },
})
after(() => vite.close())
const { createVault } = await vite.ssrLoadModule('/src/adapters/tauri/vault.ts')
const { createMockInvoke } = await vite.ssrLoadModule(
  '/src/adapters/mock/vault.ts',
)
const { useVaultSession } = await vite.ssrLoadModule(
  '/src/application/useVaultSession.ts',
)
const { startupCodes } = await vite.ssrLoadModule('/src/application/vault.ts')
const { default: Startup } = await vite.ssrLoadModule(
  '/src/pages/shared/StartupPage.vue',
)
const { default: Welcome } = await vite.ssrLoadModule(
  '/src/pages/shared/WelcomePage.vue',
)
const { default: Home } = await vite.ssrLoadModule(
  '/src/pages/shared/HomePage.vue',
)

const draft = {
  operation: 'completeDraft',
  recordId: 'd9ed85fb-9307-4a2f-bd64-407850ade97a',
  recordDate: '2026-12-15',
  createdAt: '2026-12-15T10:30:00Z',
  body: '시험용 일기 B\n다시 읽을 두 번째 줄',
}

function setup(scenario) {
  const calls = []
  const mock = createMockInvoke(scenario)
  const vault = createVault((...args) => {
    calls.push(args)
    return mock(...args)
  })
  return { ...useVaultSession(vault), vault, calls }
}

test('빈 보관함은 첫 안내를 거쳐 홈에 들어갈 때만 목록을 읽는다', async () => {
  const { screen, initialize, enterHome, calls, editor } = setup('empty')
  const opening = initialize()
  assert.equal(screen.value.page, 'opening')
  assert.match(await renderToString(h(Startup)), /role="status"/)
  await opening
  assert.equal(screen.value.page, 'welcome')
  assert.deepEqual(calls, [['initialize_vault']])
  const welcome = await renderToString(h(Welcome))
  assert.match(welcome, /가입 없이 기록 시작/)
  assert.match(welcome, /24시간/)
  await enterHome()
  assert.deepEqual(screen.value, {
    page: 'home',
    list: { status: 'listed', records: [] },
  })
  assert.match(
    await renderToString(
      h(Home, { editor, list: screen.value.list, detail: null }),
    ),
    /아직 완료한 기록이 없어요/,
  )
  assert.deepEqual(calls, [['initialize_vault'], ['list_records']])
})

test('기존 보관함은 홈을 열고 목록 실패 뒤 조회만 재시도한다', async () => {
  const { screen, initialize, enterHome, calls, editor } = setup('list-error')
  await initialize()
  assert.equal(screen.value.page, 'home')
  const error = await renderToString(
    h(Home, { editor, list: screen.value.list, detail: null }),
  )
  assert.match(error, /role="alert"/)
  assert.doesNotMatch(error, /아직 완료한 기록/)
  await enterHome()
  assert.deepEqual(calls, [
    ['initialize_vault'],
    ['list_records'],
    ['list_records'],
  ])
  const home = await renderToString(
    h(Home, { editor, list: screen.value.list, detail: null }),
  )
  assert.match(home, /시험용 일기 B/)
  assert.doesNotMatch(home, /두 번째 줄/)
})

test('키·파일·권한 등 초기화 오류마다 기록을 숨기고 초기화부터 재시도한다', async () => {
  const messages = new Set()
  for (const code of [...startupCodes, 'offline']) {
    const { screen, initialize, calls } = setup(code)
    await initialize()
    const expected = code === 'offline' ? 'UNKNOWN' : code
    assert.deepEqual(screen.value, { page: 'blocked', code: expected })
    assert.deepEqual(calls, [['initialize_vault']])
    const view = await renderToString(h(Startup, { code: screen.value.code }))
    assert.match(view, /role="alert"/)
    assert.match(view, /다시 열기/)
    assert.doesNotMatch(view, /내 기록|시험용 일기|IPC unavailable/)
    if (code === 'KEY_MISSING') assert.match(view, /복구 키/)
    messages.add(view)
    await initialize()
    assert.equal(screen.value.page, 'welcome')
    assert.deepEqual(calls, [['initialize_vault'], ['initialize_vault']])
  }
  assert.equal(messages.size, startupCodes.length + 1)
})

test('알 수 없는 오류나 불완전한 ready 응답으로 홈을 열지 않는다', async () => {
  for (const value of [
    null,
    { status: 'error', code: 'private path' },
    { status: 'ready', contentState: 'empty' },
    { status: 'ready', vaultId: 'default', contentState: 'other' },
  ]) {
    const { screen, initialize } = useVaultSession(
      createVault(async () => value),
    )
    await initialize()
    assert.deepEqual(screen.value, { page: 'blocked', code: 'UNKNOWN' })
  }
})

test('목록 조회 중 보관함이 닫히면 홈을 차단한다', async () => {
  const { screen, initialize } = useVaultSession(
    createVault(async (cmd) =>
      cmd === 'initialize_vault'
        ? { status: 'ready', vaultId: 'default', contentState: 'hasRecords' }
        : { status: 'error', code: 'VAULT_NOT_READY' },
    ),
  )
  await initialize()
  assert.deepEqual(screen.value, { page: 'blocked', code: 'VAULT_NOT_READY' })
})

test('네 명령의 인자와 한글 원문, 동일 ID의 중복 완료 및 충돌 보존', async () => {
  const { vault, calls } = setup('empty')
  const { recordId, createdAt, recordDate, body } = draft
  assert.deepEqual(await vault.initialize(), {
    status: 'ready',
    vaultId: 'default',
    contentState: 'empty',
  })
  assert.deepEqual(await vault.get(recordId), { status: 'notFound' })
  assert.deepEqual(await vault.save(draft), { status: 'saved', recordId })
  await vault.save({ ...draft, createdAt: '2026-12-15T10:30:00.000Z' })
  assert.deepEqual(await vault.save({ ...draft, body: '변경' }), {
    status: 'error',
    code: 'INVALID_RECORD',
  })
  assert.deepEqual(await vault.list(), {
    status: 'listed',
    records: [{ recordId, createdAt, recordDate, preview: '시험용 일기 B' }],
  })
  assert.deepEqual(await vault.get(recordId), {
    status: 'found',
    record: { recordId, createdAt, recordDate, body, fileIds: [] },
  })
  assert.deepEqual(calls[2], ['save_record', { request: draft }])
  assert.deepEqual(calls.at(-1), ['get_record', { recordId }])
})

test('단절·잘못된 응답은 저장 결과 미확인 또는 조회 실패로 구분한다', async () => {
  for (const invoke of [
    async () => {
      throw new Error('private path')
    },
    async () => ({ status: 'saved', recordId: 'other' }),
    async () => ({ status: 'listed', records: [{ preview: '누락' }] }),
    async () => ({
      status: 'found',
      record: { ...draft, recordId: 'other', fileIds: [] },
    }),
  ]) {
    const vault = createVault(invoke)
    assert.deepEqual(await vault.save(draft), {
      status: 'error',
      code: 'SAVE_OUTCOME_UNKNOWN',
    })
    assert.deepEqual(await vault.list(), {
      status: 'error',
      code: 'RECORD_READ_FAILED',
    })
    assert.deepEqual(await vault.get(draft.recordId), {
      status: 'error',
      code: 'RECORD_READ_FAILED',
    })
  }
  const failure = { status: 'error', code: 'RECORD_WRITE_FAILED' }
  assert.deepEqual(await createVault(async () => failure).save(draft), failure)
})

test('준비 중과 초기화 실패 중에는 홈 진입 요청으로도 목록을 읽지 않는다', async () => {
  const { screen, initialize, enterHome, calls } = setup('KEY_ACCESS_DENIED')
  await enterHome()
  assert.deepEqual(calls, [])
  await initialize()
  await enterHome()
  assert.equal(screen.value.page, 'blocked')
  assert.deepEqual(calls, [['initialize_vault']])
})

test('Mock은 허용되지 않는 기록일이나 식별자, 빈 본문을 완료하지 않는다', async () => {
  const { vault } = setup('empty')
  await vault.initialize()
  for (const change of [
    { recordDate: '2026-02-30' },
    { recordDate: '9999-12-31' },
    { recordId: 'invalid' },
    { createdAt: '2026-12-15' },
    { body: '' },
  ]) {
    assert.deepEqual(await vault.save({ ...draft, ...change }), {
      status: 'error',
      code: 'INVALID_RECORD',
    })
  }
  assert.deepEqual(await vault.list(), { status: 'listed', records: [] })
})

async function startWriting(scenario = 'empty') {
  const session = setup(scenario)
  await session.initialize()
  await session.enterHome()
  return session
}

test('한글 조합 중에는 전환·완료를 막고 두 모드에서 같은 본문과 기록일을 유지한다', async () => {
  const { editor, screen, calls, detail, closeDetail } = await startWriting()
  editor.recordDate = draft.recordDate
  editor.body = '  첫 줄\n둘째 줄  '
  editor.composing = true
  editor.toggleWidth()
  await editor.complete()
  assert.equal(editor.wide, false)
  assert.deepEqual(calls, [['initialize_vault'], ['list_records']])
  editor.composing = false
  editor.toggleWidth()
  const wide = await renderToString(
    h(Home, { editor, list: screen.value.list, detail: null }),
  )
  assert.match(wide, /빠른 기록으로/)
  assert.doesNotMatch(wide, /다시 읽기/)
  assert.match(wide, /  첫 줄\n둘째 줄  /)
  editor.toggleWidth()
  assert.equal(editor.recordDate, draft.recordDate)
  assert.equal(editor.body, '  첫 줄\n둘째 줄  ')
  await editor.complete()
  const request = calls[2][1].request
  assert.equal(request.operation, 'completeDraft')
  assert.equal(request.body, '  첫 줄\n둘째 줄  ')
  assert.equal(request.recordDate, draft.recordDate)
  assert.match(request.createdAt, /Z$/)
  assert.match(
    request.recordId,
    /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/,
  )
  assert.equal(editor.phase, 'saved')
  assert.equal(editor.hasDraft, false)
  assert.equal(screen.value.list.records[0].preview, '  첫 줄')
  assert.deepEqual(calls[4], ['get_record', { recordId: request.recordId }])
  assert.equal(detail.value.result.record.body, request.body)
  assert.equal(detail.value.afterSave, true)
  await closeDetail()
  assert.deepEqual(calls[5], ['list_records'])
  editor.recordDate = draft.recordDate
  editor.body = '다른 기록'
  await editor.complete()
  assert.equal(screen.value.list.records.length, 2)
  assert.notEqual(calls[6][1].request.recordId, request.recordId)
})

test('빈 본문, 공백, 잘못된 날짜와 미래 기록일은 IPC 요청 전에 거절한다', async () => {
  const { editor, calls } = await startWriting()
  editor.body = '  \n '
  await editor.complete()
  assert.equal(editor.phase, 'empty')
  editor.body = draft.body
  for (const date of ['', '2026-02-30', '9999-01-01']) {
    editor.recordDate = date
    await editor.complete()
    assert.equal(editor.phase, 'invalidDate')
    assert.equal(editor.body, draft.body)
  }
  editor.discard()
  assert.equal(editor.hasDraft, false)
  assert.equal(editor.body, '')
  assert.deepEqual(calls, [['initialize_vault'], ['list_records']])
})

test('쓰기 실패 후 본문·날짜·ID·작성 시각을 유지하고 재시도 성공 뒤에만 목록을 갱신한다', async () => {
  const { editor, screen, calls } = await startWriting('save-error')
  editor.recordDate = draft.recordDate
  editor.body = draft.body
  editor.toggleWidth()
  await editor.complete()
  assert.equal(editor.phase, 'failed')
  assert.equal(editor.wide, true)
  assert.equal(editor.body, draft.body)
  assert.equal(editor.recordDate, draft.recordDate)
  assert.equal(screen.value.list.records.length, 0)
  assert.equal(calls.length, 3)
  editor.toggleWidth()
  await editor.complete()
  assert.deepEqual(calls[2], calls[3])
  assert.deepEqual(calls[4], ['list_records'])
  assert.equal(editor.phase, 'saved')
  assert.equal(screen.value.list.records.length, 1)
})

test('저장 중 재제출, 입력 교체, 모드 전환과 편집본 삭제를 막는다', async () => {
  const pending = Promise.withResolvers()
  const session = setup('empty')
  let writes = 0
  session.vault.save = async (request) => {
    writes++
    await pending.promise
    return { status: 'saved', recordId: request.recordId }
  }
  await session.initialize()
  await session.enterHome()
  const { editor } = session
  editor.body = draft.body
  const first = editor.complete()
  editor.body = '다른 입력'
  editor.toggleWidth()
  editor.discard()
  await editor.complete()
  assert.equal(editor.body, draft.body)
  assert.equal(editor.wide, false)
  assert.equal(editor.phase, 'saving')
  assert.equal(writes, 1)
  pending.resolve()
  await first
  assert.equal(editor.phase, 'saved')
})

test('응답 유실은 같은 ID를 조회하고 조회까지 실패하면 재전송 없이 조회만 반복한다', async () => {
  for (const scenario of [
    'lost-after-save',
    'verify-error',
    'lost-before-save',
  ]) {
    const { editor, screen, calls } = await startWriting(scenario)
    editor.body = draft.body
    await editor.complete()
    const request = calls[2][1].request
    assert.deepEqual(calls[3], ['get_record', { recordId: request.recordId }])
    if (scenario === 'verify-error') {
      assert.equal(editor.phase, 'unknown')
      editor.body = '다른 입력'
      editor.discard()
      assert.equal(editor.body, draft.body)
      await editor.complete()
      assert.deepEqual(calls[4], calls[3])
    }
    if (scenario === 'lost-before-save') {
      assert.equal(editor.phase, 'failed')
      assert.equal(editor.body, draft.body)
      await editor.complete()
      assert.deepEqual(calls[4], calls[2])
    }
    assert.equal(editor.phase, 'saved')
    assert.equal(screen.value.list.records.length, 1)
    assert.equal(
      calls.filter(([cmd]) => cmd === 'save_record').length,
      scenario === 'lost-before-save' ? 2 : 1,
    )
  }
})

test('응답 ID 불일치 후 다른 본문이 확인되면 기존 기록을 덮지 않고 입력을 보존한다', async () => {
  const { editor, vault, calls } = await startWriting()
  let writes = 0
  vault.save = async () => {
    writes++
    return { status: 'saved', recordId: 'other' }
  }
  vault.get = async (recordId) => ({
    status: 'found',
    record: { ...draft, recordId, fileIds: [] },
  })
  editor.body = '현재 입력'
  await editor.complete()
  assert.equal(editor.phase, 'conflict')
  await editor.complete()
  assert.equal(writes, 1)
  assert.equal(editor.body, '현재 입력')
  assert.equal(calls.length, 2)
})

test('완료 후 목록만 실패하면 완료 상태를 유지하고 목록만 재조회한다', async () => {
  const { editor, screen, calls, enterHome } =
    await startWriting('refresh-error')
  editor.body = draft.body
  await editor.complete()
  assert.equal(editor.phase, 'saved')
  assert.equal(screen.value.list.code, 'RECORD_READ_FAILED')
  await enterHome()
  assert.equal(editor.phase, 'saved')
  assert.equal(screen.value.list.records.length, 1)
  assert.deepEqual(
    calls.map(([cmd]) => cmd),
    [
      'initialize_vault',
      'list_records',
      'save_record',
      'list_records',
      'list_records',
    ],
  )
})

test('저장 중 보관함이 닫히면 초안을 숨기고 같은 보관함이 다시 열린 뒤에만 재시도한다', async () => {
  const { editor, screen, vault, initialize } = await startWriting()
  const save = vault.save
  const open = vault.initialize
  vault.save = async () => ({ status: 'error', code: 'VAULT_NOT_READY' })
  editor.body = draft.body
  await editor.complete()
  assert.deepEqual(screen.value, { page: 'blocked', code: 'VAULT_NOT_READY' })
  vault.initialize = async () => ({
    status: 'ready',
    vaultId: 'different',
    contentState: 'hasRecords',
  })
  await initialize()
  assert.equal(screen.value.page, 'blocked')
  vault.initialize = open
  vault.save = save
  await initialize()
  assert.equal(screen.value.page, 'home')
  assert.equal(editor.body, draft.body)
  await editor.complete()
  assert.equal(editor.phase, 'saved')
})

function renderHome({ editor, screen, detail }) {
  return renderToString(
    h(Home, { editor, list: screen.value.list, detail: detail.value }),
  )
}

test('기록일이 섞여도 날짜마다 한 묶음으로 표시하고 같은 날의 선택 ID로 원문을 연다', async () => {
  const session = await startWriting('records')
  const { editor, screen, calls, openRecord, closeDetail } = session
  const [first, earlier, last] = screen.value.list.records
  assert.equal(first.recordDate, last.recordDate)
  assert.notEqual(last.createdAt.slice(0, 10), last.recordDate)
  const html = await renderHome(session)
  assert.equal(html.match(/<time /g).length, 2)
  assert.equal(html.match(/datetime="2026-12-15"/g).length, 1)
  assert.match(html, /12월 15일\s*<span[^>]*>\(화\)/)
  assert.match(html, /12월 14일\s*<span[^>]*>\(월\)/)
  assert.ok(html.includes(first.preview))
  assert.ok(html.indexOf(first.preview) < html.indexOf(last.preview))
  assert.ok(html.indexOf(last.preview) < html.indexOf(earlier.preview))
  assert.doesNotMatch(html, /따뜻한 국|두 번째 줄/)
  editor.body = '쓰던 초안'
  editor.composing = true
  await openRecord(last.recordId)
  editor.composing = false
  await openRecord('없는 ID')
  assert.equal(calls.length, 2)
  await openRecord(last.recordId)
  assert.deepEqual(calls.at(-1), ['get_record', { recordId: last.recordId }])
  const detail = await renderHome(session)
  assert.match(detail, /2026-12-15/)
  assert.match(detail, /12월 15일\s*<span[^>]*>\(화\)/)
  assert.match(detail, /오랜만에 친구와 나눈 저녁\n따뜻한 국/)
  assert.doesNotMatch(detail, /쓰던 초안|시험용 일기|textarea/)
  await editor.complete()
  await closeDetail()
  assert.equal(editor.body, '쓰던 초안')
  assert.deepEqual(calls.slice(3), [['list_records']])
})

test('빈 첫 줄도 선택할 수 있고 상세는 줄바꿈과 공백을 포함한 일반 텍스트로 읽는다', async () => {
  const session = await startWriting()
  session.editor.body = '\n  <b>내용</b> & 끝  '
  await session.editor.complete()
  assert.match(
    await renderHome(session),
    /\n  &lt;b&gt;내용&lt;\/b&gt; &amp; 끝  /,
  )
  await session.closeDetail()
  const list = await renderHome(session)
  assert.match(list, /1번째 기록 읽기/)
  assert.doesNotMatch(
    list.slice(list.indexOf('id="history-heading"')),
    /내용|아직 완료한 기록/,
  )
})

test('상세 부재는 읽기 실패와 구분하고 목록으로 돌아가면 다시 조회한다', async () => {
  const session = await startWriting('not-found')
  await session.openRecord(draft.recordId)
  const missing = await renderHome(session)
  assert.match(missing, /찾을 수 없어요/)
  assert.doesNotMatch(missing, /role="alert"|기록 다시 불러오기|시험용 일기/)
  await session.retryDetail()
  await session.closeDetail()
  assert.match(await renderHome(session), /아직 완료한 기록/)
  assert.deepEqual(session.calls.slice(2), [
    ['get_record', { recordId: draft.recordId }],
    ['list_records'],
  ])
})

test('상세 조회 실패 시 같은 ID만 다시 읽고 실패한 편집본도 보존한다', async () => {
  const session = await startWriting('detail-error')
  const { editor, vault, calls } = session
  vault.save = async () => ({ status: 'error', code: 'RECORD_WRITE_FAILED' })
  editor.body = '저장 실패한 입력'
  await editor.complete()
  await session.openRecord(draft.recordId)
  const error = await renderHome(session)
  assert.match(error, /role="alert"/)
  assert.match(error, /기록 다시 불러오기/)
  assert.doesNotMatch(error, /찾을 수 없어요|시험용 일기|저장 실패한 입력/)
  await Promise.all([session.retryDetail(), session.retryDetail()])
  assert.match(await renderHome(session), /다시 읽을 두 번째 줄/)
  assert.deepEqual(
    calls.slice(2),
    Array(2).fill(['get_record', { recordId: draft.recordId }]),
  )
  await session.closeDetail()
  assert.equal(editor.phase, 'failed')
  assert.equal(editor.body, '저장 실패한 입력')
})

test('완료 직후 상세만 실패하면 저장 성공은 유지하고 쓰기를 반복하지 않는다', async () => {
  const session = await startWriting('detail-error')
  session.editor.body = '두 번째 기록'
  await session.editor.complete()
  const error = await renderHome(session)
  assert.match(error, /기록을 저장했어요/)
  assert.match(error, /기록 다시 불러오기/)
  await session.retryDetail()
  assert.match(await renderHome(session), /두 번째 기록/)
  assert.deepEqual(
    session.calls.slice(2).map(([cmd]) => cmd),
    ['save_record', 'list_records', 'get_record', 'get_record'],
  )
})

test('상세 조회 중 보관함이 닫히면 읽기 화면과 초안을 숨기고 재초기화한다', async () => {
  const session = await startWriting('records')
  session.editor.body = '보존할 입력'
  session.vault.get = async () => ({ status: 'error', code: 'VAULT_NOT_READY' })
  await session.openRecord(draft.recordId)
  assert.equal(session.detail.value, null)
  assert.deepEqual(session.screen.value, {
    page: 'blocked',
    code: 'VAULT_NOT_READY',
  })
  await session.initialize()
  assert.equal(session.screen.value.page, 'home')
  assert.equal(session.editor.body, '보존할 입력')
})

test('목록 복귀 전의 늦은 응답이 새로 선택한 상세를 바꾸지 않는다', async () => {
  const session = await startWriting('records')
  const pending = Promise.withResolvers()
  const get = session.vault.get
  session.vault.get = () => pending.promise
  const first = session.openRecord(draft.recordId)
  assert.match(await renderHome(session), /기록을 불러오고 있어요/)
  await session.closeDetail()
  session.vault.get = get
  const next = session.screen.value.list.records[1].recordId
  await session.openRecord(next)
  pending.resolve(await get(draft.recordId))
  await first
  assert.equal(session.detail.value.result.record.recordId, next)
})

test('중복 ID와 여러 줄인 미리보기는 목록 조회 실패로 처리한다', async () => {
  const { recordId, createdAt, recordDate } = draft
  const record = { recordId, createdAt, recordDate, preview: '첫 줄' }
  for (const records of [
    [record, record],
    [{ ...record, preview: draft.body }],
    [{ ...record, preview: '첫 줄\r두 번째 줄' }],
  ]) {
    const vault = createVault(async () => ({ status: 'listed', records }))
    assert.deepEqual(await vault.list(), {
      status: 'error',
      code: 'RECORD_READ_FAILED',
    })
  }
})

test('Tauri JS 호출로 새 화면 세션에서 키 복구 후 저장한 두 건을 ID별로 다시 읽는다', async (t) => {
  // 실제 invoke 경로를 사용하되 Rust 대신 메모리 저장소만 두 세션이 공유한다.
  const previous = Object.getOwnPropertyDescriptor(globalThis, 'window')
  Object.defineProperty(globalThis, 'window', { configurable: true, value: {} })
  t.after(() => {
    clearMocks()
    if (previous) Object.defineProperty(globalThis, 'window', previous)
    else delete globalThis.window
  })

  const storage = createMockInvoke('empty')
  const calls = []
  let missingKey = false
  mockIPC(async (command, args) => {
    calls.push([command, args])
    if (command === 'initialize_vault' && missingKey)
      return { status: 'error', code: 'KEY_MISSING' }
    return storage(command, args)
  })

  const first = useVaultSession(createVault())
  await first.initialize()
  assert.equal(first.screen.value.page, 'welcome')
  await first.enterHome()
  const bodies = [draft.body, '같은 날의 기록\n두 번째 본문']
  for (const body of bodies) {
    first.editor.recordDate = draft.recordDate
    first.editor.body = body
    first.editor.toggleWidth()
    first.editor.toggleWidth()
    await first.editor.complete()
    assert.equal(first.editor.phase, 'saved')
    await first.closeDetail()
  }
  const writes = calls.filter(([command]) => command === 'save_record')
  assert.equal(writes.length, 2)
  const records = writes.map(([, { request }]) => request)
  assert.notEqual(records[0].recordId, records[1].recordId)
  assert.deepEqual(
    records.map((record) => record.body),
    bodies,
  )
  assert.ok(records.every((record) => record.recordDate === draft.recordDate))
  calls.length = 0

  missingKey = true
  const reopened = useVaultSession(createVault())
  await reopened.initialize()
  assert.deepEqual(reopened.screen.value, {
    page: 'blocked',
    code: 'KEY_MISSING',
  })
  await reopened.enterHome()
  assert.deepEqual(calls, [['initialize_vault', {}]])
  missingKey = false
  await reopened.initialize()
  assert.equal(reopened.editor.hasDraft, false)
  const listed = reopened.screen.value.list.records
  assert.equal(listed.length, 2)
  assert.deepEqual(calls.slice(1), [
    ['initialize_vault', {}],
    ['list_records', {}],
  ])
  for (const {
    recordId,
    recordDate,
    createdAt,
    body,
  } of records.toReversed()) {
    assert.deepEqual(
      listed.find((entry) => entry.recordId === recordId),
      {
        recordId,
        recordDate,
        createdAt,
        preview: body.split('\n', 1)[0],
      },
    )
    await reopened.openRecord(recordId)
    assert.deepEqual(calls.at(-1), ['get_record', { recordId }])
    assert.deepEqual(reopened.detail.value.result, {
      status: 'found',
      record: { recordId, recordDate, createdAt, body, fileIds: [] },
    })
    await reopened.closeDetail()
  }
  assert.ok(!calls.some(([command]) => command === 'save_record'))
})

test('저장 직후 목록이 지연되면 넓게 쓰기를 막고 조회 실패와 재시도를 표시한다', async () => {
  const session = await startWriting()
  const { vault, editor } = session
  const refreshing = Promise.withResolvers()
  const response = Promise.withResolvers()
  const list = vault.list
  vault.list = () => {
    refreshing.resolve()
    return response.promise
  }
  editor.body = draft.body
  const saving = editor.complete()
  await refreshing.promise
  const loading = await renderHome(session)
  editor.toggleWidth()
  response.resolve({ status: 'error', code: 'RECORD_READ_FAILED' })
  await saving

  assert.equal(editor.wide, false)
  assert.match(loading, /<button[^>]*class="expand"[^>]*disabled/)
  assert.equal(editor.phase, 'saved')
  assert.match(await renderHome(session), /다시 불러오기/)
  vault.list = list
  await session.enterHome()
  editor.toggleWidth()
  assert.equal(editor.wide, true)
})

test('저장 ID가 없으면 빈 목록으로 안내하지 않고 일치하는 목록이 올 때까지 조회만 반복한다', async () => {
  const session = await startWriting('refresh-missing')
  const { editor, calls, vault } = session
  editor.body = draft.body
  await editor.complete()
  const html = await renderHome(session)
  assert.equal(editor.phase, 'saved')
  assert.match(html, /기록을 저장했어요/)
  assert.match(html, /목록에서 확인하지 못했어요/)
  assert.match(html, /다시 불러오기/)
  assert.doesNotMatch(html, /아직 완료한 기록/)
  const list = vault.list
  vault.list = async () => ({ status: 'listed', records: [] })
  await session.enterHome()
  assert.match(await renderHome(session), /다시 불러오기/)
  vault.list = list
  await session.enterHome()
  const restored = await renderHome(session)
  assert.match(restored, /시험용 일기 B/)
  assert.doesNotMatch(restored, /다시 불러오기/)
  assert.deepEqual(
    calls.map(([command]) => command),
    [
      'initialize_vault',
      'list_records',
      'save_record',
      'list_records',
      'list_records',
    ],
  )
})

test('새 ID가 누락돼도 기존 기록을 읽을 수 있고 다음 입력을 지우지 않는다', async () => {
  const session = await startWriting('records')
  const { editor, vault, screen } = session
  const initial = screen.value.list
  const list = vault.list
  vault.list = async () => initial
  editor.body = '새로 완료한 기록'
  await editor.complete()
  const partial = await renderHome(session)
  assert.match(partial, /목록에서 확인하지 못했어요/)
  assert.match(partial, /시험용 일기 B/)
  editor.body = '다음 초안'
  await session.openRecord(draft.recordId)
  assert.equal(session.detail.value.result.record.body, draft.body)
  await session.closeDetail()
  assert.match(await renderHome(session), /다시 불러오기/)
  vault.list = list
  await session.enterHome()
  assert.equal(editor.body, '다음 초안')
  assert.match(await renderHome(session), /새로 완료한 기록/)
})

test('저장 직후 보관함이 바뀌면 이전 성공 안내와 누락 ID를 넘기지 않는다', async () => {
  for (const contentState of ['empty', 'hasRecords']) {
    const session = await startWriting()
    const { editor, vault, screen } = session
    vault.list = async () => ({ status: 'error', code: 'VAULT_NOT_READY' })
    editor.body = draft.body
    await editor.complete()
    assert.equal(screen.value.page, 'blocked')
    vault.initialize = async () => ({
      status: 'ready',
      vaultId: 'another',
      contentState,
    })
    vault.list = async () => ({ status: 'listed', records: [] })
    await session.initialize()
    await session.enterHome()
    const html = await renderHome(session)
    assert.equal(editor.phase, 'editing')
    assert.match(html, /아직 완료한 기록/)
    assert.doesNotMatch(html, /기록을 저장했어요|다시 불러오기|시험용 일기/)
  }
})

test('본문과 유효한 첨부 참조가 모두 없으면 상세 조회 실패로 처리한다', async () => {
  const { recordId, recordDate, createdAt } = draft
  const read = (body, fileIds) =>
    createVault(async () => ({
      status: 'found',
      record: { recordId, recordDate, createdAt, body, fileIds },
    })).get(recordId)
  for (const body of ['', ' \t\n']) {
    for (const ids of [[], [''], ['  ']]) {
      assert.deepEqual(await read(body, ids), {
        status: 'error',
        code: 'RECORD_READ_FAILED',
      })
    }
  }
  assert.equal((await read('', ['photo-1'])).status, 'found')
  assert.equal((await read(draft.body, [])).status, 'found')
})

test('같은 보관함을 다시 열 때 새 입력이 없어도 저장 ID가 확인될 때까지 목록을 대조한다', async () => {
  const session = await startWriting()
  const { vault, editor, screen, calls } = session
  const list = vault.list
  vault.list = async () => ({ status: 'error', code: 'VAULT_NOT_READY' })
  editor.body = draft.body
  await editor.complete()
  assert.equal(screen.value.page, 'blocked')

  vault.list = async () => ({ status: 'listed', records: [] })
  await session.initialize()
  assert.match(await renderHome(session), /목록에서 확인하지 못했어요/)
  vault.list = list
  await session.enterHome()
  assert.equal(screen.value.list.status, 'listed')
  assert.equal(
    screen.value.list.records[0].recordId,
    calls[2][1].request.recordId,
  )
  assert.equal(calls.filter(([cmd]) => cmd === 'save_record').length, 1)
})

test('저장 여부 확인 중 빈 상세가 오면 입력을 보호하고 재전송 없이 다시 조회한다', async () => {
  const commands = []
  const storage = createMockInvoke('lost-after-save')
  let malformed = true
  const session = useVaultSession(
    createVault(async (...args) => {
      commands.push(args[0])
      const response = await storage(...args)
      if (args[0] === 'get_record' && malformed) {
        malformed = false
        return {
          status: 'found',
          record: { ...response.record, body: '   ', fileIds: [] },
        }
      }
      return response
    }),
  )
  await session.initialize()
  await session.enterHome()
  session.editor.body = draft.body
  await session.editor.complete()
  assert.equal(session.editor.phase, 'unknown')
  assert.equal(session.editor.body, draft.body)
  await session.editor.complete()
  assert.equal(session.editor.phase, 'saved')
  assert.equal(session.detail.value.result.record.body, draft.body)
  assert.equal(commands.filter((cmd) => cmd === 'save_record').length, 1)
})
