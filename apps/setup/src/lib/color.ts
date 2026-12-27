import type { Fill } from './types'

type Palette = Record<string, string>

/** Turns `$accent` into a CSS colour. */
export const css = (color: string | null | undefined, palette: Palette, fallback = 'transparent'): string =>
  !color ? fallback : color.startsWith('$') ? (palette[color.slice(1)] ?? fallback) : color

export function paint(fill: Fill | undefined, palette: Palette): string {
  switch (fill?.type) {
    case undefined: return css('$surface', palette)
    case 'none': return 'transparent'
    case 'solid': return css(fill.color, palette)
    case 'linear': return `linear-gradient(${90 + (fill.angle ?? 0)}deg, ${stops(fill.stops, palette)})`
    case 'radial': return `radial-gradient(circle, ${stops(fill.stops, palette)})`
    case 'glass': return css(fill.tint || '$surface', palette)
  }
}

export const stops = (colors: string[], palette: Palette): string => {
  const list = colors.map((c) => css(c, palette, '#000'))
  return (list.length > 1 ? list : [list[0] ?? '#000', list[0] ?? '#000']).join(', ')
}

/** `#RRGGBB` or `#RRGGBBAA` as numbers from 0 to 1. */
export function rgba(color: string): [number, number, number, number] {
  const hex = color.replace('#', '')
  const full = hex.length <= 4 ? [...hex].map((c) => c + c).join('') : hex
  const part = (i: number) => { const n = parseInt(full.slice(i, i + 2), 16); return Number.isNaN(n) ? 1 : n / 255 }
  return [part(0), part(2), part(4), part(6)]
}
