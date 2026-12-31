import type { ClientSurface } from 'claude-code'

import type { SliderProps } from '../types'

type State = { value: number; from: number; isHeld: boolean }

/** A slider to drag, click or move with the arrow keys. It posts each new value while it moves. */
export default function Slider(props: SliderProps, surface: ClientSurface<State>) {
  const { Box } = surface.elements
  const { min, max, step, isTerminal } = props
  const held = surface.state
  // Its own value while it is being dragged; otherwise what the plugin last said, if that has changed since.
  const value = held && (held.isHeld || held.from === props.value) ? held.value : props.value

  const move = (to: number, isHeld: boolean) => {
    const near = Math.min(max, Math.max(min, min + Math.round((to - min) / step) * step))
    const next = Math.round(near * 100) / 100
    surface.setState({ value: next, from: isHeld ? props.value : next, isHeld })
    if (next !== value || !isHeld) surface.post({ value: next })
  }

  surface.onPointer(e => {
    if (e.type !== 'down' && e.type !== 'move' && e.type !== 'up') return
    if (e.type === 'down' ? e.button !== 'left' : !held?.isHeld) return
    const at = (e.fine?.x ?? e.x + 0.5) / Math.max(1, surface.columns)
    move(min + Math.min(1, Math.max(0, at)) * (max - min), e.type !== 'up')
  })
  surface.onKey(e => {
    if (e.key === 'left' || e.key === 'down') move(value - step * 5, false)
    if (e.key === 'right' || e.key === 'up') move(value + step * 5, false)
    if (e.key === 'home') move(min, false)
    if (e.key === 'end') move(max, false)
  })

  const part = Math.round(((value - min) / (max - min)) * 100)
  if (isTerminal)
    return (
      <Box width="100%" height={1} backgroundColor="userMessageBackground">
        <Box width={`${part}%`} height={1} backgroundColor="claude" />
      </Box>
    )
  const wide = 1.6
  return (
    <Box width="100%" height={1.2} alignItems="center">
      <Box width="100%" height={0.3} backgroundColor="promptBorder">
        <Box width={`${part}%`} height={0.3} backgroundColor="claude" />
      </Box>
      <Box
        position="absolute"
        top={0.1}
        left={(part / 100) * Math.max(0, surface.columns - wide)}
        width={wide}
        height={1}
        backgroundColor="claude"
      />
    </Box>
  )
}
