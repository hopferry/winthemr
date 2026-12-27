/** Runs one of WinThemr's HLSL wallpapers in WebGL 2. See "Shader wallpapers" in docs/ARCHITECTURE.md. */
import { readParams, toGlsl } from '../../../../content/tools/preview/glsl.mjs'
import { rgba } from './color'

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
  readParams(source).forEach((p, i) => gl.uniform1f(at(`P${i}`), params[p.name] ?? p.default))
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
