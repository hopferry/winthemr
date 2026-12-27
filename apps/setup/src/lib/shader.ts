/** Runs one of WinThemr's HLSL wallpapers in WebGL 2. See "Shader wallpapers" in docs/ARCHITECTURE.md. */
import { rgba } from './color'

const HEAD = `#version 300 es
precision highp float;
precision highp int;
#define float2 vec2
#define float3 vec3
#define float4 vec4
#define float2x2 mat2
#define int2 ivec2
#define lerp mix
#define frac fract
#define fmod(a, b) ((a) - (b) * trunc((a) / (b)))
#define atan2 atan
#define rsqrt inversesqrt
#define ddx dFdx
#define ddy dFdy
#define saturate(x) clamp(x, 0.0, 1.0)
uniform vec2 Resolution; uniform float Time; uniform float Audio; uniform vec2 Mouse;
uniform vec4 C0, C1, C2, C3;
uniform float P0, P1, P2, P3, P4, P5, P6, P7;
out vec4 result;
`
const TAIL = `
void main() { result = vec4(wallpaper(vec2(gl_FragCoord.x, Resolution.y - gl_FragCoord.y) / Resolution).rgb, 1.0); }`

const toGlsl = (hlsl: string) => HEAD + hlsl
  .replace(/float4\s+main\s*\(\s*float2\s+(\w+)\s*:\s*TEXCOORD0\s*\)\s*:\s*SV_Target/i, 'vec4 wallpaper(vec2 $1)')
  .replace(/\bstatic\s+const\b/g, 'const') + TAIL

export interface ShaderView { draw(seconds: number, mouse?: [number, number]): void; dispose(): void }

/** Null when WebGL is missing or the shader doesn't compile; show a gradient then. */
export function shaderView(canvas: HTMLCanvasElement, source: string, colors: string[], params: Record<string, number>): ShaderView | null {
  const gl = canvas.getContext('webgl2', { antialias: false, alpha: false, powerPreference: 'low-power', preserveDrawingBuffer: true })
  if (!gl) return null
  const program = gl.createProgram()!
  for (const [kind, text] of [[gl.VERTEX_SHADER, '#version 300 es\nvoid main(){vec2 p=vec2((gl_VertexID<<1)&2,gl_VertexID&2);gl_Position=vec4(p*2.0-1.0,0.0,1.0);}'], [gl.FRAGMENT_SHADER, toGlsl(source)]] as const) {
    const shader = gl.createShader(kind)!
    gl.shaderSource(shader, text)
    gl.compileShader(shader)
    if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) { console.warn(gl.getShaderInfoLog(shader)); return null }
    gl.attachShader(program, shader)
  }
  gl.linkProgram(program)
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) return null
  gl.useProgram(program)
  const at = (name: string) => gl.getUniformLocation(program, name)
  gl.viewport(0, 0, canvas.width, canvas.height)
  gl.uniform2f(at('Resolution'), canvas.width, canvas.height)
  for (let i = 0; i < 4; i++) gl.uniform4f(at(`C${i}`), ...rgba(colors[i % Math.max(1, colors.length)] ?? '#000000'))
  // Parameters are declared as `// @param name default min max`, in P0.. order.
  const declared = [...source.matchAll(/@param\s+(\w+)\s+(-?[\d.]+)/g)]
  declared.slice(0, 8).forEach(([, name, preset], i) => gl.uniform1f(at(`P${i}`), params[name] ?? Number(preset)))
  const time = at('Time'), pointer = at('Mouse')
  return {
    draw(seconds, mouse = [0.5, 0.5]) {
      gl.uniform1f(time, seconds)
      gl.uniform2f(pointer, ...mouse)
      gl.drawArrays(gl.TRIANGLES, 0, 3)
    },
    dispose: () => gl.getExtension('WEBGL_lose_context')?.loseContext(),
  }
}
