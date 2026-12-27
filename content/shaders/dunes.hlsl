// Dunes: wind-combed sand under a huge pale sun.
// C0 shadow side, C1 lit sand, C2 sky, C3 sun
// @param speed 0.3 0.0 2.0
// @param ripples 0.6 0.0 1.0
// @param haze 0.5 0.0 1.0

float hash(float2 p) { return frac(sin(dot(p, float2(127.1, 311.7))) * 43758.5453); }
float noise(float2 p) {
  float2 i = floor(p), f = frac(p);
  f = f * f * (3.0 - 2.0 * f);
  return lerp(lerp(hash(i), hash(i + float2(1.0, 0.0)), f.x), lerp(hash(i + float2(0.0, 1.0)), hash(i + float2(1.0, 1.0)), f.x), f.y);
}
float ridge(float x, float k) {
  return 0.050 * sin(x * (1.1 + 0.22 * k) + k * 2.7) + 0.026 * sin(x * (2.5 - 0.15 * k) + k * 5.1) + 0.010 * sin(x * 5.2 + k * 1.3);
}

float4 main(float2 uv : TEXCOORD0) : SV_Target {
  float aspect = Resolution.x / Resolution.y;
  float2 p = float2(uv.x * aspect, uv.y);
  float t = Time * P0;
  float3 col = lerp(C2.rgb, lerp(C2.rgb, C3.rgb, 0.55), smoothstep(0.05, 0.55, uv.y));
  float2 s = p - float2(aspect * 0.34, 0.33);
  float r = length(s);
  col = lerp(col, C3.rgb, 0.40 * exp(-r * 3.0));
  col = lerp(col, C3.rgb, smoothstep(0.157, 0.155, r));
  float pixel = 1.2 / Resolution.y;
  for (int i = 0; i < 6; i++) {
    float k = float(i);
    float near = k / 5.0;
    float x = p.x * (1.35 - near * 0.5) + k * 1.9 + (Mouse.x - 0.5) * 0.05 * near;
    float base = 0.50 + 0.43 * near * near + 0.05 * k * 0.6;
    float crest = base + ridge(x, k);
    float depth = uv.y - crest;
    if (depth > -pixel) {
      // Every dune has a sharp spine running down from its crest; one side is in shade.
      float spine = ridge(x + 0.02, k) - ridge(x - 0.02, k);
      float fold = sin(x * (2.0 + near) + depth * (9.0 - near * 4.0) + k * 1.7) + spine * 9.0;
      float shade = smoothstep(-0.10, 0.10, fold) * smoothstep(0.0, 0.015, depth + 0.004);
      float3 sand = lerp(C1.rgb, C0.rgb, shade * (0.42 + 0.40 * near) + near * 0.10);
      float comb = sin((depth * 330.0 / (1.0 + near * 2.6)) + sin(x * 9.0 + k) * 1.6 + noise(float2(x * 7.0, depth * 26.0)) * 5.0);
      sand *= 1.0 + comb * 0.045 * P1 * smoothstep(0.0, 0.07, depth) * near;
      sand = lerp(sand, C3.rgb, 0.30 * smoothstep(0.010, 0.0, depth) * (1.0 - shade));
      // Loose sand blowing off the crest.
      float gust = noise(float2(x * 9.0 - t * 1.8, depth * 60.0 + k * 5.0));
      sand = lerp(sand, C3.rgb, 0.25 * smoothstep(0.55, 0.95, gust) * smoothstep(0.05, 0.0, depth));
      sand = lerp(sand, lerp(C2.rgb, C3.rgb, 0.5), P2 * 0.85 * (1.0 - near) * (1.0 - near * 0.5));
      col = lerp(col, sand, smoothstep(-pixel, pixel, depth));
    }
  }
  col += (hash(uv * Resolution) - 0.5) * 0.028;
  return float4(col, 1.0);
}
