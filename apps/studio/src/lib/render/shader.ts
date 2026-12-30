// Runs the engine's HLSL wallpapers in WebGL2 through a few macros
// (docs/ARCHITECTURE.md, "Shader wallpapers"). Every preview on screen shares
// one GL context: browsers only allow a handful, and a gallery needs dozens.
import type { Color } from '$lib/model';
import { resolve } from './color';

export interface ShaderParam { name: string; default: number; min: number; max: number }

export function shaderParams(source: string): ShaderParam[] {
  const out: ShaderParam[] = [];
  for (const line of source.split('\n')) {
    const m = /^\s*\/\/\s*@param\s+(\S+)\s+(\S+)\s+(\S+)\s+(\S+)/.exec(line);
    if (!m) continue;
    const [d, lo, hi] = m.slice(2).map(Number);
    if ([d, lo, hi].every(Number.isFinite)) out.push({ name: m[1], default: d, min: lo, max: hi });
  }
  return out.slice(0, 8);
}

export function paramValues(source: string, set: Record<string, number>): number[] {
  const out = shaderParams(source).map((p) => Math.max(p.min, Math.min(p.max, set[p.name] ?? p.default)));
  while (out.length < 8) out.push(0);
  return out;
}

export const PRELUDE = `#version 300 es
precision highp float;
precision highp int;
uniform vec2 Resolution; uniform float Time; uniform float Audio; uniform vec2 Mouse;
uniform vec4 C0, C1, C2, C3;
uniform float P0, P1, P2, P3, P4, P5, P6, P7;
in vec2 wt_uv; out vec4 wt_out;
#define float2 vec2
#define float3 vec3
#define float4 vec4
#define int2 ivec2
#define int3 ivec3
#define half float
#define static
#define lerp mix
#define frac fract
#define rsqrt inversesqrt
#define ddx dFdx
#define ddy dFdy
#define atan2 atan
#define saturate(x) clamp(x, 0.0, 1.0)
float wt_mod(float a, float b) { return a - b * trunc(a / b); }
vec2 wt_mod(vec2 a, vec2 b) { return a - b * trunc(a / b); }
vec2 wt_mod(vec2 a, float b) { return a - b * trunc(a / b); }
vec3 wt_mod(vec3 a, float b) { return a - b * trunc(a / b); }
float wt_pow(float a, float b) { return pow(a, b); }
vec2 wt_pow(vec2 a, float b) { return pow(a, vec2(b)); }
vec3 wt_pow(vec3 a, float b) { return pow(a, vec3(b)); }
vec4 wt_pow(vec4 a, float b) { return pow(a, vec4(b)); }
vec2 wt_pow(vec2 a, vec2 b) { return pow(a, b); }
vec3 wt_pow(vec3 a, vec3 b) { return pow(a, b); }
#define fmod wt_mod
#define pow wt_pow
`;
const TAIL = `
void main() { wt_out = vec4(clamp(wt_main(wt_uv).rgb, 0.0, 1.0), 1.0); }`;
export const VERTEX = `#version 300 es
out vec2 wt_uv;
void main() { vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2); wt_uv = vec2(p.x, 1.0 - p.y); gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0); }`;

export interface ShaderError { line: number; message: string }

export function toGlsl(source: string): string {
  return PRELUDE + '#line 1\n' + source
    .replace(/\r\n/g, '\n')
    .replace(/\bmain\s*\(\s*float2\s+(\w+)\s*:\s*\w+\s*\)\s*:\s*\w+/, 'wt_main(float2 $1)')
    .replace(/\[(unroll|loop|branch|flatten)(\(\w+\))?\]/g, '')
    // HLSL float suffixes are not valid in GLSL.
    .replace(/(\d\.\d*|\.\d+)f\b/g, '$1') + TAIL;
}

interface Program { program: WebGLProgram; at: Record<string, WebGLUniformLocation | null> }
const UNIFORMS = ['Resolution', 'Time', 'Audio', 'Mouse', 'C0', 'C1', 'C2', 'C3', ...Array.from({ length: 8 }, (_, i) => `P${i}`)];

export interface ShaderFrame {
  width: number; height: number; time: number; audio: number; mouse: [number, number];
  palette: Record<string, Color>; colors: Color[]; params: Record<string, number>;
}

class ShaderHost {
  private canvas = document.createElement('canvas');
  private gl: WebGL2RenderingContext | null = null;
  private cache = new Map<string, Program | ShaderError[]>();
  private failed = false;

  private context() {
    if (this.gl || this.failed) return this.gl;
    this.gl = this.canvas.getContext('webgl2', { antialias: false, alpha: false, depth: false, powerPreference: 'low-power' });
    if (!this.gl) { this.failed = true; return null; }
    this.canvas.addEventListener('webglcontextlost', (e) => { e.preventDefault(); this.cache.clear(); });
    this.gl.bindVertexArray(this.gl.createVertexArray());
    return this.gl;
  }

  private compile(source: string): Program | ShaderError[] {
    const hit = this.cache.get(source);
    if (hit) return hit;
    const gl = this.context();
    if (!gl) return [{ line: 0, message: 'This PC can’t preview shaders here.' }];
    const make = (kind: number, text: string) => {
      const s = gl.createShader(kind)!;
      gl.shaderSource(s, text);
      gl.compileShader(s);
      return s;
    };
    const program = gl.createProgram()!;
    const fragment = make(gl.FRAGMENT_SHADER, toGlsl(source));
    gl.attachShader(program, make(gl.VERTEX_SHADER, VERTEX));
    gl.attachShader(program, fragment);
    gl.linkProgram(program);
    let result: Program | ShaderError[];
    if (gl.getProgramParameter(program, gl.LINK_STATUS)) {
      result = { program, at: Object.fromEntries(UNIFORMS.map((u) => [u, gl.getUniformLocation(program, u)])) };
    } else {
      result = parseLog(gl.getShaderInfoLog(fragment) || gl.getProgramInfoLog(program) || '');
      gl.deleteProgram(program);
    }
    // Live editing makes many versions; forget the oldest.
    if (this.cache.size > 40) this.cache.delete(this.cache.keys().next().value!);
    this.cache.set(source, result);
    return result;
  }

  check(source: string): ShaderError[] {
    const r = this.compile(source);
    return Array.isArray(r) ? r : [];
  }

  /** Draws one frame and returns the canvas holding it. Copy it right away. */
  draw(source: string, f: ShaderFrame): HTMLCanvasElement | null {
    const p = this.compile(source);
    const gl = this.gl;
    if (Array.isArray(p) || !gl || gl.isContextLost()) return null;
    // Growing only: resizing a GL canvas for every thumbnail is expensive.
    if (this.canvas.width < f.width || this.canvas.height < f.height) {
      this.canvas.width = Math.max(this.canvas.width, f.width);
      this.canvas.height = Math.max(this.canvas.height, f.height);
    }
    gl.viewport(0, this.canvas.height - f.height, f.width, f.height);
    gl.useProgram(p.program);
    gl.uniform2f(p.at.Resolution, f.width, f.height);
    gl.uniform1f(p.at.Time, f.time);
    gl.uniform1f(p.at.Audio, f.audio);
    gl.uniform2f(p.at.Mouse, ...f.mouse);
    const fallback = ['$bg', '$accent', '$accent2', '$text'];
    fallback.forEach((c, i) => {
      const { r, g, b, a } = resolve(f.palette, f.colors[i] ?? c);
      gl.uniform4f(p.at[`C${i}`], r / 255, g / 255, b / 255, a);
    });
    paramValues(source, f.params).forEach((v, i) => gl.uniform1f(p.at[`P${i}`], v));
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    return this.canvas;
  }
}

function parseLog(log: string): ShaderError[] {
  const errors = [...log.matchAll(/ERROR:\s*\d+:(\d+):\s*(.*)/g)].map((m) => ({
    line: Number(m[1]),
    message: m[2].replace(/\bvec([234])\b/g, 'float$1').replace(/\bwt_/g, '').trim(),
  }));
  return errors.length ? errors : [{ line: 0, message: log.trim() || 'The shader did not compile.' }];
}

let host: ShaderHost | undefined;
export const shaders = () => (host ??= new ShaderHost());
