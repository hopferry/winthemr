// Browser code that draws any wallpaper of the theme model onto a canvas.
// It runs inside the preview pages; `window.shaders` holds the converted GLSL.
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { CONTENT } from './chrome.mjs';
import { readParams, toGlsl } from './glsl.mjs';

export const shaderData = () => Object.fromEntries(readdirSync(join(CONTENT, 'shaders')).filter((f) => f.endsWith('.hlsl')).map((f) => {
  const source = readFileSync(join(CONTENT, 'shaders', f), 'utf8');
  return [f.slice(0, -5), { glsl: toGlsl(source), params: readParams(source) }];
}));

export const images = () => Object.fromEntries(readdirSync(join(CONTENT, 'images')).filter((f) => /\.(jpg|png)$/.test(f))
  .map((f) => [f.slice(0, -4), `data:image/${f.endsWith('png') ? 'png' : 'jpeg'};base64,${readFileSync(join(CONTENT, 'images', f)).toString('base64')}`]));

export const BROWSER = String.raw`
const hex = (c) => { let h = c.slice(1); if (h.length === 3) h = [...h].map((x) => x + x).join(''); if (h.length === 6) h += 'ff'; return [0, 2, 4, 6].map((i) => parseInt(h.slice(i, i + 2), 16)); };
const resolve = (palette, c) => { for (let i = 0; i < 8 && c?.[0] === '$'; i++) c = palette[c.slice(1)]; return c || '#00000000'; };
const css = (palette, c) => { const [r, g, b, a] = hex(resolve(palette, c)); return 'rgba(' + r + ',' + g + ',' + b + ',' + a / 255 + ')'; };
let gl, glCanvas; const programs = {};
function drawShader(canvas, id, source, palette, time, audio = 0) {
  if (!gl) { glCanvas = document.createElement('canvas'); gl = glCanvas.getContext('webgl2', { preserveDrawingBuffer: true }); }
  const { glsl, params } = shaders[id];
  if (!programs[id]) {
    const program = gl.createProgram();
    for (const [type, text] of [[gl.VERTEX_SHADER, '#version 300 es\nvoid main(){vec2 p=vec2(gl_VertexID%2*4-1,gl_VertexID/2*4-1);gl_Position=vec4(p,0,1);}'], [gl.FRAGMENT_SHADER, glsl]]) {
      const shader = gl.createShader(type); gl.shaderSource(shader, text); gl.compileShader(shader);
      if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) console.error(id + ': ' + gl.getShaderInfoLog(shader));
      gl.attachShader(program, shader);
    }
    gl.linkProgram(program); programs[id] = program;
  }
  glCanvas.width = canvas.width; glCanvas.height = canvas.height; gl.viewport(0, 0, canvas.width, canvas.height);
  const program = programs[id]; gl.useProgram(program);
  const at = (n) => gl.getUniformLocation(program, n);
  gl.uniform2f(at('Resolution'), canvas.width, canvas.height); gl.uniform2f(at('Mouse'), 0.5, 0.5);
  gl.uniform1f(at('Time'), time); gl.uniform1f(at('Audio'), audio);
  const colors = ['$bg', '$accent', '$accent2', '$text'].map((c, i) => source.colors?.[i] ?? c);
  colors.forEach((c, i) => gl.uniform4fv(at('C' + i), hex(resolve(palette, c)).map((n) => n / 255)));
  params.forEach((p, i) => gl.uniform1f(at('P' + i), source.params?.[p.name] ?? p.default));
  gl.drawArrays(gl.TRIANGLES, 0, 3);
  canvas.getContext('2d').drawImage(glCanvas, 0, 0);
}
function gradient(ctx, w, h, stops, angle, palette) {
  const a = (angle - 90) * Math.PI / 180, r = (Math.abs(w * Math.cos(a)) + Math.abs(h * Math.sin(a))) / 2;
  const g = ctx.createLinearGradient(w / 2 - r * Math.cos(a), h / 2 - r * Math.sin(a), w / 2 + r * Math.cos(a), h / 2 + r * Math.sin(a));
  stops.forEach((s, i) => g.addColorStop(stops.length > 1 ? i / (stops.length - 1) : 0, css(palette, s)));
  return g;
}
let seed = 7; const random = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
function drawParticles(ctx, w, h, p, palette) {
  seed = 7; const k = h / 1080;
  ctx.fillStyle = gradient(ctx, w, h, p.background ?? ['$bg'], 180, palette); ctx.fillRect(0, 0, w, h);
  const colors = p.colors.map((c) => css(palette, c)), dots = Array.from({ length: p.count }, () => ({ x: random() * w, y: random() * h, s: 0.4 + random() * 0.9, c: colors[Math.floor(random() * colors.length)], a: 0.35 + random() * 0.65 }));
  if (p.style === 'network') { ctx.lineWidth = 1.2 * k; dots.forEach((a, i) => dots.slice(i + 1).forEach((b) => { const d = Math.hypot(a.x - b.x, a.y - b.y) / (150 * k); if (d < 1) { ctx.globalAlpha = (1 - d) * 0.5; ctx.strokeStyle = a.c; ctx.beginPath(); ctx.moveTo(a.x, a.y); ctx.lineTo(b.x, b.y); ctx.stroke(); } })); }
  for (const d of dots) {
    const r = p.size * d.s * k; ctx.globalAlpha = d.a; ctx.fillStyle = ctx.strokeStyle = d.c;
    if (p.style === 'rain') { ctx.lineWidth = r * 0.5; ctx.beginPath(); ctx.moveTo(d.x, d.y); ctx.lineTo(d.x - r * 2, d.y + r * 14); ctx.stroke(); continue; }
    if (p.style === 'matrix') { ctx.font = r * 5 + 'px monospace'; for (let i = 0; i < 12; i++) { ctx.globalAlpha = d.a * i / 12; ctx.fillText(String.fromCharCode(0x30a0 + random() * 90), Math.round(d.x / (r * 5)) * r * 5, d.y + i * r * 5); } continue; }
    if (p.style === 'fireflies') { const g = ctx.createRadialGradient(d.x, d.y, 0, d.x, d.y, r * 5); g.addColorStop(0, d.c); g.addColorStop(1, 'transparent'); ctx.globalAlpha = d.a * 0.45; ctx.fillStyle = g; ctx.fillRect(d.x - r * 5, d.y - r * 5, r * 10, r * 10); ctx.globalAlpha = d.a; ctx.fillStyle = d.c; }
    ctx.beginPath();
    if (p.style === 'bubbles') { ctx.arc(d.x, d.y, r * 2, 0, 7); ctx.lineWidth = 1.5 * k; ctx.stroke(); ctx.globalAlpha *= 0.15; ctx.fill(); continue; }
    if (p.style === 'leaves') { ctx.save(); ctx.translate(d.x, d.y); ctx.rotate(random() * 6.3); ctx.moveTo(-r * 2, 0); ctx.quadraticCurveTo(0, -r * 1.6, r * 2, 0); ctx.quadraticCurveTo(0, r * 1.6, -r * 2, 0); ctx.fill(); ctx.restore(); continue; }
    ctx.arc(d.x, d.y, r * (p.style === 'stars' ? 0.6 : 1), 0, 7); ctx.fill();
  }
  ctx.globalAlpha = 1;
}
async function drawWallpaper(canvas, source, palette, time = 12) {
  const ctx = canvas.getContext('2d'), { width: w, height: h } = canvas;
  if (source.type === 'color') { ctx.fillStyle = css(palette, source.color); ctx.fillRect(0, 0, w, h); }
  else if (source.type === 'gradient') { ctx.fillStyle = gradient(ctx, w, h, source.stops, source.angle ?? 0, palette); ctx.fillRect(0, 0, w, h); }
  else if (source.type === 'shader') drawShader(canvas, source.asset.split('/').pop(), source, palette, time);
  else if (source.type === 'particles') drawParticles(ctx, w, h, { size: 3, ...source }, palette);
  else {
    const picture = new Image(); picture.src = images[(source.asset ?? source.assets[0]).split('/').pop()]; await picture.decode();
    const s = Math.max(w / picture.width, h / picture.height);
    ctx.filter = 'blur(' + (source.blur ?? 0) + 'px)'; ctx.drawImage(picture, (w - picture.width * s) / 2, (h - picture.height * s) / 2, picture.width * s, picture.height * s); ctx.filter = 'none';
    ctx.fillStyle = 'rgba(0,0,0,' + (source.dim ?? 0) + ')'; ctx.fillRect(0, 0, w, h);
  }
}
`;
