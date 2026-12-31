// Svelte drops spaces at the edge of a block or an element, which glues two words together.
import { expect, it } from 'vitest';

const sources = import.meta.glob(['../../src/**/*.svelte', '../../../setup/src/**/*.svelte'], { eager: true, query: '?raw', import: 'default' }) as Record<string, string>;
const LOST = [
  /[^\s{}>] +\{\/(?:if|each|await|key)\}/g, /<\/(?:em|b|strong|small|span|i|a)> +\{(?:\/(?:if|each|await|key)|:else)/g,
  /\{(?:#(?:if|each)|:else)[^{}]*\} +[^\s{}<]/g, /<(?:em|b|strong|i)\b[^<>]*> +\S|\S +<\/(?:em|b|strong|i)>/g,
];

it('writes the spaces between words so that they stay', () => {
  expect(Object.keys(sources).length).toBeGreaterThan(50);
  const found = Object.entries(sources).flatMap(([file, text]) => {
    const page = text.replace(/<(script|style)[\s\S]*?<\/\1>/g, '').replace(/<!--[\s\S]*?-->/g, '');
    return LOST.flatMap((l) => [...page.matchAll(l)].map((m) => `${file}: ${m[0]}`));
  });
  expect(found).toEqual([]);
});
