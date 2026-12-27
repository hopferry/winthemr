// A contact sheet of every cursor set: node cursors.mjs out.png
import { readAll, shoot } from './chrome.mjs';
import { ROLES, cursorSvg } from './cursor-svg.mjs';

const sets = readAll('cursors').filter((s) => !process.argv[3] || process.argv[3].split(',').includes(s.id));
const size = +(process.argv[4] ?? 56);
const cell = (set, role) => `<td><i style="position:relative">${cursorSvg(set, role, size, 0.2)}<b style="left:${(set.roles[role].hotspot[0] * size) / 32}px;top:${(set.roles[role].hotspot[1] * size) / 32}px"></b></i></td>`;
const html = `<!doctype html><meta charset="utf-8"><style>body{margin:0;font:12px sans-serif;background:linear-gradient(90deg,#f4f5f8 50%,#1b1f2b 50%);color:#888}
td{padding:6px}i{display:block}b{position:absolute;width:3px;height:3px;margin:-1.5px;background:red;border-radius:3px}svg{display:block}</style>
<table>${sets.map((s) => `<tr><td>${s.name}<br>${cursorSvg(s, 'Arrow', 32)}</td>${ROLES.map((r) => cell(s, r)).join('')}</tr>`).join('')}</table>`;
shoot(html, process.argv[2], 100 + ROLES.length * (size + 14), sets.length * (size + 14) + 8);
