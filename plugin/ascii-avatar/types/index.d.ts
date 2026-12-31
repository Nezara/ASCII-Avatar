declare module 'claude-code' {
  interface PluginState {
    'ascii-avatar': { size: number; resolution: number }
  }
}

export type SliderProps = { value: number; min: number; max: number; step: number; isTerminal: boolean }
