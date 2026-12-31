import { atom, read, update } from 'claude-code'
import type { Child, EngineInterface, Register } from 'claude-code'

/* Listens to the session and passes one line per event to the avatar, a native program in the plugin's native folder.
   It only observes: no hook here changes, delays or refuses anything, nothing leaves this PC, and no tokens are used. */

type Kind = 'Prompt' | 'Text' | 'Plan' | 'Tool' | 'Ok' | 'Fail' | 'Blocked' | 'Needs' | 'Resume' | 'Stop' | 'GaveUp' | 'Halt'

let link: Child | undefined
let opening: Promise<boolean> | undefined
let hasWorked = false
let failedAt = 0
/** Milliseconds before another try, after a link that never worked. One that did is opened again at once. */
const AGAIN = 10_000
let isWaiting = false

const flat = (s: string, most: number) => s.replace(/\s+/g, ' ').trim().slice(0, most)

/** Opens the way to her. `--start` also brings her onto the desktop; without it, she stays away if she was sent away. */
const connect = async ($: EngineInterface, ...more: string[]) => {
  hasWorked = false
  try {
    link = (await $.process.open({ argv: [`${$.plugin.root}/native/avatar.exe`, 'link', ...more] })).token
    return true
  } catch (error) {
    failedAt = Date.now()
    $.ui.log(`the avatar could not start: ${String(error)}`, { to: 'debug' })
    return false
  }
}
const start = ($: EngineInterface) => connect($, '--start')

/** Lets go of a link that failed, so that the next line opens a new one. Its end tells her that this one has gone. */
const drop = async ($: EngineInterface, broken: Child) => {
  if (link !== broken) return
  link = undefined
  try {
    await $.process.close({ token: broken })
  } catch {
    // it had ended already
  }
}

/** The link, opened again if it was lost. Lines that come at the same moment share one attempt. */
const reach = async ($: EngineInterface) => {
  if (link || (!opening && Date.now() - failedAt < AGAIN)) return link
  opening ??= connect($).finally(() => (opening = undefined))
  await opening
  return link
}

/** One line to the avatar. Never awaited by a hook that Claude is waiting on, and never throws. */
const tell = async ($: EngineInterface, line: string) => {
  const to = link ?? (await reach($))
  if (!to) return
  try {
    await $.process.send({ token: to, text: `${line}\n` })
    hasWorked = true
  } catch (error) {
    $.ui.log(`the avatar's link failed: ${String(error)}`, { to: 'debug' })
    if (!hasWorked) failedAt = Date.now()
    await drop($, to)
  }
}
const event = ($: EngineInterface, kind: Kind, name = '', text = '') => void tell($, `${kind}\t${flat(name, 80)}\t${text}`)

const PANE = 'ascii-avatar'
/** The two sliders. Their values live with the avatar, who remembers them; these are the plugin's copy, to draw from. */
const SIZE = { usual: 1, min: 0.5, max: 2.5, step: 0.05 }
const RESOLUTION = { usual: 71, min: 0, max: 100, step: 1 }
const size = atom({ plugin: 'ascii-avatar', key: 'size' } as const, 1)
const resolution = atom({ plugin: 'ascii-avatar', key: 'resolution' } as const, 71)

const within = (value: unknown, range: { usual: number; min: number; max: number }) =>
  typeof value === 'number' && Number.isFinite(value) ? Math.min(range.max, Math.max(range.min, value)) : range.usual
/** What a slider posted. */
const posted = (data: unknown) => (data as { value?: unknown } | null)?.value

const resize = async ($: EngineInterface, value: number) => {
  await update($, size, () => value)
  await tell($, `size\t${value}`)
}
const sharpen = async ($: EngineInterface, value: number) => {
  await update($, resolution, () => value)
  await tell($, `resolution\t${value}`)
}

const change = ($: EngineInterface, key: string, value: number) => (key === 'size' ? resize($, within(value, SIZE)) : sharpen($, within(value, RESOLUTION)))

/** Asks the avatar what she is set to, so the sliders start in the right place. */
const refresh = async ($: EngineInterface) => {
  try {
    const { stdout } = await $.process.run([`${$.plugin.root}/native/avatar.exe`, 'look'])
    const found = (name: string) => Number(new RegExp(`^${name}=(.+)$`, 'm').exec(stdout)?.[1] ?? NaN)
    await update($, size, () => within(found('size'), SIZE))
    await update($, resolution, () => within(found('resolution'), RESOLUTION))
  } catch (error) {
    $.ui.log(`could not read the avatar's settings: ${String(error)}`, { to: 'debug' })
  }
}

/** Housekeeping the person never thinks of as work. */
const QUIET = /^(TodoWrite|Task(Create|Update|List|Get|Output)|ToolSearch|mcp__ccd_)/

/** The one line above the task list, which she says aloud. The steps themselves stay silent. */
const summary = (e: Record<string, unknown>): string =>
  String(e.tool).endsWith('__update_plan') && typeof e.intro === 'string' ? flat(e.intro, 400) : ''

const last = (path: unknown) =>
  String(path ?? '')
    .split(/[\\/]/)
    .filter(Boolean)
    .pop() ?? 'file'

/** What she calls a job. The first word picks her move, the rest is the label on the dome. */
const label = (e: Record<string, unknown>): string => {
  const tool = String(e.tool)
  switch (tool) {
    case 'Read':
      return `Read ${last(e.file_path)}`
    case 'Edit':
    case 'MultiEdit':
    case 'Write':
      return `Edit ${last(e.file_path)}`
    case 'NotebookEdit':
      return `Edit ${last(e.notebook_path)}`
    case 'Glob':
    case 'Grep':
      return `Search ${String(e.pattern ?? 'files')}`
    case 'WebSearch':
      return 'Search the web'
    case 'WebFetch':
      return 'Fetch a page'
    case 'Bash':
    case 'PowerShell':
      return `Run ${String(e.description ?? (String(e.command ?? '').trim().split(/\s+/)[0] || 'command'))}`
    case 'Agent':
    case 'Task':
      return `Run ${String(e.description ?? 'helper')}`
    case 'Skill':
      return `Open ${String(e.skill ?? 'skill')}`
    default:
      return `Use ${tool.replace(/^mcp__/, '').split('__').pop()?.replace(/_/g, ' ') ?? tool}`
  }
}

export const register: Register = on => {
  on('session.start', async ($, e, next) => {
    const started = await next(e)
    await $.command.register({
      name: 'avatar',
      description: 'The ASCII avatar: /avatar, /avatar settings, /avatar off, /avatar voice off, /avatar demo, /avatar say hello',
    })
    await start($)
    return started
  })

  on('command.run', { command: 'avatar' }, async ($, e) => {
    const [word = '', ...rest] = e.args.trim().split(/\s+/)
    if (!link && word !== 'off' && !(await start($))) return { text: "The avatar couldn't start. She needs Windows and a graphics driver with OpenGL 3.3." }
    switch (word) {
      case '':
      case 'on':
        await tell($, 'show')
        return { text: 'She is on your desktop. Drag her to move her. /avatar settings has her size and resolution; right-click her for voice and backing.' }
      case 'settings': {
        await tell($, 'show')
        await refresh($)
        const { isPlaced } = await $.ui.open({ id: PANE, title: 'ASCII avatar' })
        return { text: isPlaced ? 'Her settings are open in a panel.' : 'There is no room for her settings panel here.' }
      }
      case 'off':
        await tell($, 'quit')
        return { text: 'She has gone. Type /avatar to bring her back.' }
      case 'demo':
        await tell($, 'show')
        await tell($, 'demo')
        return { text: 'Playing about 40 seconds of a busy job.' }
      case 'voice': {
        const isOn = rest[0] !== 'off'
        await tell($, `voice\t${isOn ? 'on' : 'off'}`)
        return { text: isOn ? 'She speaks out loud.' : 'Captions only. Type /avatar voice on to hear her again.' }
      }
      case 'say':
        await tell($, `say\t${flat(rest.join(' '), 300)}`)
        return { text: 'Said.' }
      default:
        return { text: 'Try /avatar, /avatar settings, /avatar off, /avatar voice on, /avatar voice off, /avatar demo or /avatar say hello.' }
    }
  })

  on('ui.message', { element: 'size' }, async ($, e, next) => {
    await resize($, within(posted(e.data), SIZE))
    return next(e)
  })
  on('ui.message', { element: 'resolution' }, async ($, e, next) => {
    await sharpen($, within(posted(e.data), RESOLUTION))
    return next(e)
  })

  on('ui.render', { component: 'Pane', requestId: PANE }, async ($, e) => {
    const big = await read($, size)
    const fine = await read($, resolution)
    // As the avatar works it out: a character is 8 pixels wide at the coarsest, 2 at the finest.
    const grid = Math.round((300 * big) / (8 * 0.25 ** (fine / 100)))
    const rows = [
      { key: 'size', label: 'Size', shown: `${Math.round(big * 100)}%`, value: big, range: SIZE },
      { key: 'resolution', label: 'Resolution', shown: `${grid} × ${grid} characters`, value: fine, range: RESOLUTION },
    ]
    const { Box, Text, Button } = $.ui.resolve(e)
    // Sliders where the app can follow a drag, buttons elsewhere.
    const Client = e.surface === 'desktop' || e.surface === 'terminal' ? $.ui.resolve(e).Client : undefined
    const isTerminal = e.surface === 'terminal'

    return (
      <Box flexDirection="column" gap={1} padding={1}>
        {rows.map(row => (
          <Box flexDirection="column">
            <Box justifyContent="space-between">
              <Text>{row.label}</Text>
              <Text dimColor>{row.shown}</Text>
            </Box>
            {Client ? (
              <Client
                key={row.key}
                module="./slider.tsx"
                width="100%"
                height={isTerminal ? 1 : 1.2}
                props={{ value: row.value, min: row.range.min, max: row.range.max, step: row.range.step, isTerminal }}
              />
            ) : (
              <Box gap={1}>
                <Button key={`${row.key}-less`} label="Less" onPress={() => change($, row.key, row.value - row.range.step * 5)} />
                <Button key={`${row.key}-more`} label="More" onPress={() => change($, row.key, row.value + row.range.step * 5)} />
              </Box>
            )}
          </Box>
        ))}
        <Box justifyContent="space-between" alignItems="center">
          <Text dimColor>Right-click her for voice, chirps and backing.</Text>
          <Button
            key="reset"
            label="Reset"
            onPress={async () => {
              await resize($, SIZE.usual)
              await sharpen($, RESOLUTION.usual)
            }}
          />
        </Box>
      </Box>
    )
  })

  on('turn.start', ($, e, next) => {
    if (!e.agentId) event($, 'Prompt')
    return next(e)
  })

  // Her captions: the first plain sentence of what Claude says. Line breaks travel as U+2028, since one line is one event.
  on('session.append', { door: 'response' }, ($, e, next) => {
    if (!e.agentId)
      for (const block of e.message.content) {
        const text = block.type === 'text' ? String(block.text ?? '') : ''
        if (text.trim()) event($, 'Text', '', text.slice(0, 1500).replace(/\t/g, ' ').replace(/\r?\n/g, '\u2028'))
      }
    return next(e)
  })

  on('tool.call', async ($, e, next) => {
    const plan = summary(e as unknown as Record<string, unknown>)
    if (plan) event($, 'Plan', '', plan)
    if (QUIET.test(String(e.tool))) return next(e)
    const name = label(e as unknown as Record<string, unknown>)
    event($, 'Tool', name)
    const ran = await next(e)
    if (ran.deny !== undefined) event($, 'Blocked', name)
    else if (ran.isError) event($, 'Fail', name, flat(ran.text ?? '', 200))
    else event($, 'Ok', name)
    return ran
  })

  on('session.state', ($, e, next) => {
    if (e.status === 'waiting' && !isWaiting) event($, 'Needs')
    if (e.status === 'busy' && isWaiting) event($, 'Resume')
    isWaiting = e.status === 'waiting'
    return next(e)
  })

  on('turn.complete', ($, e, next) => {
    if (!e.agentId) event($, e.reason === 'answer' ? 'Stop' : e.reason === 'aborted' ? 'Halt' : 'GaveUp')
    return next(e)
  })
}
