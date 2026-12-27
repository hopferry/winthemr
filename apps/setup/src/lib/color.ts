/** Turns `$accent` into a CSS colour. */
export const css = (color: string, palette: Record<string, string>, fallback = 'transparent'): string =>
  color.startsWith('$') ? (palette[color.slice(1)] ?? fallback) : color
