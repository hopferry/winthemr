# Shader wallpapers

Each file is one HLSL pixel shader. The engine adds the header from `crates/theme/src/shader.rs` (time, pointer, loudness, four colours, eight parameters) and compiles it as `ps_5_0`. The studio previews the same file through WebGL2 (`apps/studio/src/lib/render/shader.ts`).

The top of a file says what it is, what each colour does, and which parameters it has:

```hlsl
// Silk: slow folds of cloth with a soft sheen.
// C0 shadow, C1 cloth, C2 second cloth, C3 sheen
// @param speed 0.5 0.0 2.0        name, default, smallest, largest
float4 main(float2 uv : TEXCOORD0) : SV_Target { ... }
```

`uv` runs 0..1 with y down. Colours a theme does not set come from its palette: bg, accent, accent2, text.

## Rules, so a shader works in both places
- Write numbers with a decimal point: `2.0`, not `2`.
- No textures, `mul`, static arrays, global constants or `sincos`.
- Build vectors in full: `float3(1.0, 1.0, 1.0)`, never `float3 a = 1.0`.
- Do not use GLSL words as names: `mix`, `round`, `sample`, `input`, `output`, `active`, `filter`.
- `pow` needs a value that is clearly not negative: `pow(saturate(x), 3.0)`.
- `atan2(y, x)` works. `fmod` differs for negative numbers; use `x - n * floor(x / n)`.
- Keep loops short. Most of these run at under 250 instructions, because they share a graphics chip with everything else.
- Add a little noise to dark gradients, or 8-bit screens show bands.

Checks: `content/tools/compile-shaders.ps1` compiles all of them with fxc. `node content/tools/preview/wallpapers.mjs out.png` draws them with Chrome.
