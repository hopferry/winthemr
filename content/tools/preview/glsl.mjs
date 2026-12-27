// Turns a WinThemr shader (HLSL subset) into WebGL2 GLSL. The studio can use
// this file as it is. See content/shaders/README.md for the subset.
const HEADER = `#version 300 es
precision highp float;
precision highp int;
#define float2 vec2
#define float3 vec3
#define float4 vec4
#define int2 ivec2
#define lerp mix
#define frac fract
#define fmod mod
#define atan2 atan
#define ddx dFdx
#define ddy dFdy
#define saturate(x) clamp(x, 0.0, 1.0)
uniform vec2 Resolution, Mouse;
uniform float Time, Audio;
uniform vec4 C0, C1, C2, C3;
uniform float P0, P1, P2, P3, P4, P5, P6, P7;
out vec4 winthemr_out;
`;

export const toGlsl = (hlsl) => HEADER
  + hlsl.replace(/float4\s+main\s*\(\s*float2\s+(\w+)\s*:\s*TEXCOORD0\s*\)\s*:\s*SV_Target/, 'vec4 winthemr_main(vec2 $1)')
  + '\nvoid main() { winthemr_out = vec4(winthemr_main(vec2(gl_FragCoord.x, Resolution.y - gl_FragCoord.y) / Resolution).rgb, 1.0); }\n';

export const readParams = (hlsl) => [...hlsl.matchAll(/^\s*\/\/\s*@param\s+(\S+)\s+(\S+)\s+(\S+)\s+(\S+)/gm)].slice(0, 8)
  .map(([, name, ...n]) => { const [value, min, max] = n.map(Number); return { name, default: value, min, max }; });
