import assert from 'node:assert/strict'
import { after, test } from 'node:test'
import { fileURLToPath } from 'node:url'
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
    await renderToString(h(Home, { editor, list: screen.value.list })),
    /아직 완료한 기록이 없어요/,
  )
  assert.deepEqual(calls, [['initialize_vault'], ['list_records']])
})

test('기존 보관함은 홈을 열고 목록 실패 뒤 조회만 재시도한다', async () => {
  const { screen, initialize, enterHome, calls, editor } = setup('list-error')
  await initialize()
  assert.equal(screen.value.page, 'home')
  const error = await renderToString(
    h(Home, { editor, list: screen.value.list }),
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
    h(Home, { editor, list: screen.value.list }),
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
  const { editor, screen, calls } = await startWriting()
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
    h(Home, { editor, list: screen.value.list }),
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
  editor.recordDate = draft.recordDate
  editor.body = '다른 기록'
  await editor.complete()
  assert.equal(screen.value.list.records.length, 2)
  assert.notEqual(calls[4][1].request.recordId, request.recordId)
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
