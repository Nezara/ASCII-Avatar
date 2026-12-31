import { expect, test } from 'claude-code/testing'

const CHILD = 'link' as never

test('work reaches the avatar as plain lines, in order', async ($, on) => {
  const sent: string[] = []
  on('command.register', () => ({ value: { command: 'avatar' } }))
  on('process.open', () => ({ value: { token: CHILD } as never }))
  on('process.send', (_, e) => {
    sent.push(e.text)
    return { value: undefined }
  })
  on('session.start', (_, e) => ({ cwd: e.cwd }))
  on('tool.call', (_, e) => (e.tool === 'Bash' ? { deny: 'no' } : { result: {} }))

  await $.session.start({ cwd: '/', surface: 'desktop', isInteractive: true })
  await $.tool.call({ tool: 'Read', file_path: '/work/site/index.html' })
  await $.tool.call({ tool: 'Bash', command: 'make clean', description: 'Clean up' })

  expect(sent).toEqual(['Tool\tRead index.html\t\n', 'Ok\tRead index.html\t\n', 'Tool\tRun Clean up\t\n', 'Blocked\tRun Clean up\t\n'])
})

test('the line above the task list is passed on, the steps are not', async ($, on) => {
  const sent: string[] = []
  on('command.register', () => ({ value: { command: 'avatar' } }))
  on('process.open', () => ({ value: { token: CHILD } as never }))
  on('process.send', (_, e) => {
    sent.push(e.text)
    return { value: undefined }
  })
  on('session.start', (_, e) => ({ cwd: e.cwd }))
  on('tool.call', () => ({ result: {} }))

  await $.session.start({ cwd: '/', surface: 'desktop', isInteractive: true })
  const plan = { tool: 'mcp__ccd_turn__update_plan', intro: "I'll fix it, then test it.", items: [{ content: 'Fix it', status: 'in_progress' }] }
  await $.tool.call(plan as never)
  await $.tool.call({ tool: 'mcp__ccd_turn__update_plan', advance: true } as never)

  expect(sent).toEqual(["Plan\t\tI'll fix it, then test it.\n"])
})

test('tools still run when the avatar is missing', async ($, on) => {
  on('command.register', () => ({ value: { command: 'avatar' } }))
  on('process.open', () => {
    throw new Error('no such program')
  })
  on('session.start', (_, e) => ({ cwd: e.cwd }))
  on('tool.call', () => ({ result: 'fine' }))

  await $.session.start({ cwd: '/', surface: 'terminal', isInteractive: true })
  const ran = await $.tool.call({ tool: 'Read', file_path: '/a' })
  expect(ran.result).toBe('fine')
})

test('a link that fails once is opened again, without bringing her back', async ($, on) => {
  const opened: string[][] = []
  const sent: string[] = []
  let closed = 0
  let isBroken = false
  on('command.register', () => ({ value: { command: 'avatar' } }))
  on('process.open', (_, e) => {
    opened.push(e.argv.slice(1))
    return { value: { token: `link${opened.length}` } as never }
  })
  on('process.close', () => {
    closed++
    return { value: undefined }
  })
  on('process.send', (_, e) => {
    if (isBroken && opened.length === 1) throw new Error('too much waiting')
    sent.push(`${opened.length} ${e.text.split('\t')[0]}`)
    return { value: undefined }
  })
  on('session.start', (_, e) => ({ cwd: e.cwd }))
  on('tool.call', () => ({ result: {} }))

  await $.session.start({ cwd: '/', surface: 'desktop', isInteractive: true })
  await $.tool.call({ tool: 'Read', file_path: '/a' })
  isBroken = true
  await $.tool.call({ tool: 'Read', file_path: '/b' })
  await $.tool.call({ tool: 'Read', file_path: '/c' })

  expect(opened).toEqual([['link', '--start'], ['link']])
  expect(closed).toBe(1)
  expect(sent.slice(0, 2)).toEqual(['1 Tool', '1 Ok'])
  expect(sent.slice(-2)).toEqual(['2 Tool', '2 Ok'])
})
