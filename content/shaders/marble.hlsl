// Marble: ink swirled on water, with fine metallic veins.
// C0 base, C1 ink, C2 second ink, C3 veins
// @param speed 0.3 0.0 2.0
// @param scale 1.0 0.4 2.5
// @param veins 1.0 0.0 2.0

float hash(float2 p) { return frac(sin(dot(p, float2(127.1, 311.7))) * 43758.5453); }
float noise(float2 p) {
  float2 i = floor(p), f = frac(p);
  f = f * f * (3.0 - 2.0 * f);
  return lerp(lerp(hash(i), hash(i + float2(1.0, 0.0)), f.x), lerp(hash(i + float2(0.0, 1.0)), hash(i + float2(1.0, 1.0)), f.x), f.y);
}
float fbm(float2 p) {
  float sum = 0.0, size = 0.5;
  for (int i = 0; i < 4; i++) {
    sum += size * noise(p);
    p = float2(p.x * 1.7 - p.y * 1.1, p.x * 1.1 + p.y * 1.7) + 5.3;
    size *= 0.5;
  }
  return sum;
}

float4 main(float2 uv : TEXCOORD0) : SV_Target {
  float2 p = (uv - 0.5) * float2(Resolution.x / Resolution.y, 1.0) * 1.5 * P1 + (Mouse - 0.5) * 0.05;
  float t = Time * P0 * 0.05;
  float2 a = float2(fbm(p + t), fbm(p + float2(3.4, 7.1) - t));
  float2 b = float2(fbm(p + a * 2.6 + float2(1.7, 9.2) + t * 0.5), fbm(p + a * 2.6 + float2(8.3, 2.8)));
  float v = fbm(p + b * 2.4);
  float3 col = lerp(C0.rgb, C1.rgb, smoothstep(0.30, 0.66, v));
  col = lerp(col, C2.rgb, smoothstep(0.42, 0.78, a.y) * 0.75);
  col = lerp(col, C0.rgb * 0.7, smoothstep(0.50, 0.80, b.x) * 0.65);
  // Veins sit where the ink folds over itself.
  float fold = abs(frac(v * 5.0 + b.y * 1.6) - 0.5);
  float vein = smoothstep(0.055, 0.0, fold) * smoothstep(0.40, 0.62, b.y);
  float glint = 0.55 + 0.45 * sin(v * 40.0 + p.x * 6.0 + Time * P0 * 0.4);
  col = lerp(col, C3.rgb * (0.70 + 0.45 * glint), saturate(vein * P2));
  col += (hash(uv * Resolution) - 0.5) / 120.0;
  return float4(col, 1.0);
}
