/** Turns `$accent` into a CSS colour. */
export const css = (color: string, palette: Record<string, string>, fallback = 'transparent'): string =>
  color.startsWith('$') ? (palette[color.slice(1)] ?? fallback) : color

/** A dark background from a theme, light ones too: setup's text is always white. */
export function ground(palette: Record<string, string>): string {
  const light = (hex: string) => [1, 3, 5].reduce((sum, at, i) => sum + parseInt(hex.slice(at, at + 2), 16) * [0.21, 0.72, 0.07][i], 0)
  const [darkest] = [palette.bg, palette.text].filter((c) => /^#[\da-f]{6}/i.test(c ?? '')).sort((a, b) => light(a) - light(b))
  if (!darkest) return '#0e0f1a'
  return light(darkest) < 32 ? darkest.slice(0, 7) : `color-mix(in oklab, ${darkest.slice(0, 7)}, #0b0c16 55%)`
}
