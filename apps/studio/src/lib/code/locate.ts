import type { SyntaxNode } from '@lezer/common';

/** Finds where a path such as `widgets[2].x` sits in JSON text. */
export function posOf(top: SyntaxNode, text: string, path: string): { from: number; to: number } {
  let node: SyntaxNode | null = top.firstChild;
  let best = node ?? top;
  for (const step of path.match(/[^.[\]]+/g) ?? []) {
    if (!node) break;
    let next: SyntaxNode | null = null;
    if (node.name === 'Array') {
      const items: SyntaxNode[] = [];
      for (let c = node.firstChild; c; c = c.nextSibling) if (!/^[[\],⚠]$/.test(c.name)) items.push(c);
      next = items[Number(step)] ?? null;
      if (next) best = next;
    } else if (node.name === 'Object') {
      for (let c = node.firstChild; c; c = c.nextSibling) {
        const name = c.name === 'Property' ? c.firstChild : null;
        if (name && text.slice(name.from + 1, name.to - 1) === step) { best = name; next = c.lastChild; }
      }
    }
    node = next;
  }
  return { from: best.from, to: Math.min(best.to, best.from + 400) };
}
