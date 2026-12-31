import { expect, test } from 'claude-code/testing'

const CHILD = 'link' as never
const PANE = {
  plugin: 'ascii-avatar',
  component: 'Pane',
  requestId: 'ascii-avatar',
  props: { title: 'ASCII avatar', isFocused: false, bodyColumns: 41, placement: 'dock', scroll: { offset: 0, bodyRows: 20 }, view: {} },
} as const

for (const surface of ['desktop', 'terminal'] as const)
  test(`dragging the sliders reaches the avatar, on ${surface}`, async ($, on) => {
    const sent: string[] = []
    on('command.register', () => ({ value: { command: 'avatar' } }))
    on('process.open', () => ({ value: { token: CHILD } as never }))
    on('process.send', (_, e) => {
      sent.push(e.text.trim())
      return { value: undefined }
    })
    on('session.start', (_, e) => ({ cwd: e.cwd }))
    await $.session.start({ cwd: '/', surface, isInteractive: true })

    const ui = await $.ui.mount({ ...PANE, surface })
    expect((await ui.find({ type: 'Text', text: /characters/ }))?.text).toBe('100 × 100 characters')

    await ui.resize({ columns: 40, rows: 1, in: 'size' })
    await ui.pointer({ type: 'down', x: 20, y: 0, fine: { x: 20, y: 0.5 }, button: 'left', in: 'size' })
    await ui.pointer({ type: 'move', x: 60, y: 0, fine: { x: 60, y: 0.5 }, button: 'left', in: 'size' })
    await ui.pointer({ type: 'up', x: 60, y: 0, fine: { x: 60, y: 0.5 }, button: 'left', in: 'size' })
    expect(sent[0]).toBe('size\t1.5')
    expect(sent.at(-1)).toBe('size\t2.5')
    expect((await ui.find({ type: 'Text', text: /%$/ }))?.text).toBe('250%')

    // letting go ends it: moving on over the slider changes nothing
    const before = sent.length
    await ui.pointer({ type: 'move', x: 5, y: 0, in: 'size' })
    expect(sent).toHaveLength(before)

    await ui.key({ key: 'end', in: 'resolution' })
    expect(sent.at(-1)).toBe('resolution\t100')

    await ui.press({ key: 'reset' })
    expect(sent.slice(-2)).toEqual(['size\t1', 'resolution\t71'])
    expect((await ui.find({ type: 'Text', text: /characters/ }))?.text).toBe('100 × 100 characters')
    await ui.unmount()
  })
