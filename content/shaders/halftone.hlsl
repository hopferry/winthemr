// Halftone: printed dots that breathe.
// C0 paper, C1 ink, C2 second ink
// @param speed 0.5 0.0 2.0
// @param dots 46.0 20.0 110.0
// @param contrast 1.0 0.3 2.0

float wave(float2 p, float t) {
  float2 m = (Mouse - 0.5) * float2(Resolution.x / Resolution.y, 1.0);
  float v = 0.5 + 0.28 * sin(p.x * 2.1 + p.y * 2.6 + t) + 0.22 * sin(p.x * -1.6 + p.y * 3.4 - t * 0.7 + 1.5 * sin(p.x * 1.2 + t * 0.4));
  v += 0.30 * exp(-dot(p - m, p - m) * 9.0) + Audio * 0.18;
  return v;
}
float layer(float2 p, float angle, float t) {
  float s = sin(angle), c = cos(angle);
  float2 q = float2(p.x * c - p.y * s, p.x * s + p.y * c) * P1;
  float2 middle = (floor(q) + 0.5) / P1;
  float tone = wave(float2(middle.x * c + middle.y * s, -middle.x * s + middle.y * c), t);
  float r = 0.66 * saturate(pow(saturate(tone), 1.0 + P2));
  float e = 1.2 * P1 / Resolution.y;
  return smoothstep(r + e, r - e, length(frac(q) - 0.5)) * step(0.04, r);
}

float4 main(float2 uv : TEXCOORD0) : SV_Target {
  float2 p = (uv - 0.5) * float2(Resolution.x / Resolution.y, 1.0);
  float t = Time * P0 * 0.5;
  float3 col = C0.rgb;
  // Inks are printed over each other, slightly out of register.
  col = lerp(col, C2.rgb, layer(p + float2(0.004, 0.003), 0.26, t + 2.1));
  float top = layer(p, 0.785, t);
  col = lerp(col, lerp(C1.rgb, col * C1.rgb, 0.25), top);
  float grain = frac(sin(dot(floor(uv * Resolution), float2(12.9898, 78.233))) * 43758.5453) - 0.5;
  return float4(col + grain * 0.03, 1.0);
}
