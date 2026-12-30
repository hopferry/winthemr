// Plays the engine's films of windows that open and close (content/moves), with
// the same shader files, through WebGL2.
import type { WindowMove } from '$lib/model';
import type { ShaderPreset } from '$lib/backend';
import { PRELUDE, VERTEX } from './shader';
import type { Rgba } from './color';
import type { Box } from './scene';

/** What a file says about itself, as `moves.rs` reads it. */
export interface Effect { id: string; name: string; about: string; source: string; reach: number; seconds: number; curve: string; from: string; toTarget: boolean }

export function readEffect({ id, source }: ShaderPreset): Effect {
  const first = source.split('\n')[0].replace(/^\/+/, '').trim(), at = first.indexOf(':');
  const word = (k: string) => new RegExp(`^// @${k}\\s+(\\S+)`, 'm').exec(source)?.[1];
  return { id, name: at < 0 ? id : first.slice(0, at).trim(), about: first.slice(at + 1).trim(), source, reach: Number(word('reach') ?? 0.1), seconds: Number(word('seconds') ?? 0.35), curve: word('curve') ?? 'smooth', from: word('from') ?? 'down', toTarget: word('target') !== undefined };
}

/** `HEADER` of moves.rs in GLSL, then its `TOOLS`; a unit test compares those. */
export const HEAD = `
uniform vec4 Room; uniform vec2 Size; uniform float T; uniform float Strength; uniform vec2 From; uniform vec2 Origin; uniform vec2 Target; uniform float Radius; uniform float Seed;
uniform sampler2D Picture;
vec4 Look(vec2 uv) { return textureLod(Picture, uv, 0.0); }
float Hash(float2 p) { return frac(sin(dot(p, float2(127.1, 311.7)) + Seed) * 43758.5453); }
float Noise(float2 p) {
  float2 i = floor(p); float2 f = frac(p); f = f * f * (3.0 - 2.0 * f);
  return lerp(lerp(Hash(i), Hash(i + float2(1.0, 0.0)), f.x), lerp(Hash(i + float2(0.0, 1.0)), Hash(i + float2(1.0, 1.0)), f.x), f.y);
}
float4 Win(float2 uv) {
  float2 p = abs(uv - 0.5) * Size - Size * 0.5 + Radius;
  float d = length(max(p, float2(0.0, 0.0))) + min(max(p.x, p.y), 0.0) - Radius;
  float body = saturate(0.5 - d);
  float shade = saturate(1.0 - d / 26.0);
  return float4(Look(saturate(uv)).rgb * body, max(body, shade * shade * 0.24));
}
#line 1
`;
const TAIL = '\nvoid main() { wt_out = clamp(move(Room.xy + wt_uv * Room.zw), 0.0, 1.0); }';
export const toGlsl = (source: string) => PRELUDE + HEAD + source.replace(/\r\n/g, '\n') + TAIL;

export interface MoveFrame {
  /** 0 = gone, 1 = there. */
  t: number;
  how: WindowMove;
  /** The window, and the part of the picture to draw, in the same units. */
  frame: Box; room: Box;
  target: { x: number; y: number }; pointer?: { x: number; y: number } | null;
  radius: number; seed: number; accent: Rgba; accent2: Rgba;
  /** Pixels per unit. */
  px: number;
}

const SIDES: Record<string, [number, number]> = { up: [0, -1], down: [0, 1], left: [-1, 0], right: [1, 0] };
function direction(e: Effect, f: MoveFrame): [number, number] {
  const side = f.how.from === 'auto' || !f.how.from ? e.from : f.how.from;
  if (side !== 'pointer' || !f.pointer) return SIDES[side] ?? SIDES.down;
  const dx = f.pointer.x - f.frame.x - f.frame.w / 2, dy = f.pointer.y - f.frame.y - f.frame.h / 2, n = Math.hypot(dx, dy);
  return n < 1 ? SIDES.down : [dx / n, dy / n];
}

/** The part of the screen an effect needs: the window, space around it, and its place in the taskbar. */
export function roomFor(e: Effect, frame: Box, screen: Box, target: { x: number; y: number }, px = 1): Box {
  // The shadow is 26 real pixels wide at any zoom.
  const dx = frame.w * e.reach + 30 / px, dy = frame.h * e.reach + 30 / px;
  let l = frame.x - dx, t = frame.y - dy, r = frame.x + frame.w + dx, b = frame.y + frame.h + dy;
  if (e.toTarget) { const wide = frame.w / 7 + 20; l = Math.min(l, target.x - wide); r = Math.max(r, target.x + wide); t = Math.min(t, target.y - 4); b = Math.max(b, target.y + 4); }
  l = Math.max(l, Math.min(screen.x, frame.x)); t = Math.max(t, Math.min(screen.y, frame.y));
  r = Math.min(r, Math.max(screen.x + screen.w, frame.x + frame.w)); b = Math.min(b, Math.max(screen.y + screen.h, frame.y + frame.h));
  return { x: l, y: t, w: r - l, h: b - t };
}

class MoveHost {
  private canvas = document.createElement('canvas');
  private gl: WebGL2RenderingContext | null | undefined;
  private programs = new Map<string, WebGLProgram | string>();
  private textures = new WeakMap<HTMLCanvasElement, WebGLTexture>();

  private context() {
    if (this.gl !== undefined) return this.gl;
    this.gl = this.canvas.getContext('webgl2', { antialias: false, alpha: true, premultipliedAlpha: true, depth: false, powerPreference: 'low-power' });
    this.canvas.addEventListener('webglcontextlost', (e) => { e.preventDefault(); this.programs.clear(); this.textures = new WeakMap(); });
    this.gl?.bindVertexArray(this.gl.createVertexArray());
    return this.gl;
  }

  /** A program, or why there is none. */
  program(source: string): WebGLProgram | string {
    const hit = this.programs.get(source);
    if (hit) return hit;
    const gl = this.context();
    if (!gl) return 'no WebGL';
    const program = gl.createProgram()!, make = (kind: number, text: string) => { const s = gl.createShader(kind)!; gl.shaderSource(s, text); gl.compileShader(s); gl.attachShader(program, s); return s; };
    make(gl.VERTEX_SHADER, VERTEX);
    const fragment = make(gl.FRAGMENT_SHADER, toGlsl(source));
    gl.linkProgram(program);
    const result = gl.getProgramParameter(program, gl.LINK_STATUS) ? program : gl.getShaderInfoLog(fragment) || gl.getProgramInfoLog(program) || 'does not compile';
    this.programs.set(source, result);
    return result;
  }

  private texture(gl: WebGL2RenderingContext, picture: HTMLCanvasElement) {
    let texture = this.textures.get(picture);
    if (texture) { gl.bindTexture(gl.TEXTURE_2D, texture); return; }
    texture = gl.createTexture()!;
    this.textures.set(picture, texture);
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, picture);
    for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, k, v);
  }
  /** Call when a picture is no longer needed; there is no telling when the browser would. */
  forget(picture: HTMLCanvasElement) { const t = this.textures.get(picture); if (t) { this.gl?.deleteTexture(t); this.textures.delete(picture); } }

  /** Draws one moment onto `to`, at `f.room`. False when it cannot. */
  draw(to: CanvasRenderingContext2D, effect: Effect, picture: HTMLCanvasElement, f: MoveFrame): boolean {
    const p = this.program(effect.source), gl = this.gl, w = Math.max(1, Math.round(f.room.w * f.px)), h = Math.max(1, Math.round(f.room.h * f.px));
    if (typeof p === 'string' || !gl || gl.isContextLost()) return false;
    if (this.canvas.width < w || this.canvas.height < h) { this.canvas.width = Math.max(this.canvas.width, w); this.canvas.height = Math.max(this.canvas.height, h); }
    const top = this.canvas.height - h, at = (n: string) => gl.getUniformLocation(p, n), inside = (q: { x: number; y: number }): [number, number] => [(q.x - f.frame.x) / f.frame.w, (q.y - f.frame.y) / f.frame.h];
    gl.viewport(0, top, w, h);
    // All of it: what an earlier picture left beside this one would shine through at the edges.
    gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT);
    gl.useProgram(p);
    this.texture(gl, picture);
    const origin = f.how.from === 'pointer' && f.pointer ? inside(f.pointer).map((v) => Math.max(0, Math.min(1, v))) : [0.5, 0.5];
    gl.uniform4f(at('Room'), ...inside(f.room), f.room.w / f.frame.w, f.room.h / f.frame.h);
    gl.uniform2f(at('Size'), f.frame.w * f.px, f.frame.h * f.px);
    gl.uniform1f(at('T'), f.t); gl.uniform1f(at('Strength'), f.how.strength); gl.uniform1f(at('Radius'), f.radius * f.px); gl.uniform1f(at('Seed'), f.seed);
    gl.uniform2f(at('From'), ...direction(effect, f)); gl.uniform2f(at('Origin'), origin[0], origin[1]); gl.uniform2f(at('Target'), ...inside(f.target));
    for (const [n, c] of [['C0', f.accent], ['C1', f.accent2]] as const) gl.uniform4f(at(n), c.r / 255, c.g / 255, c.b / 255, 1);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    to.drawImage(this.canvas, 0, 0, w, h, f.room.x, f.room.y, f.room.w, f.room.h);
    return true;
  }
}

let host: MoveHost | undefined;
export const moves = () => (host ??= new MoveHost());
