// Contours: a living survey map.
// C0 paper, C1 lines, C2 index lines, C3 high ground tint
// @param speed 0.3 0.0 2.0
// @param scale 1.0 0.4 3.0
// @param lines 14.0 5.0 30.0
// @param tint 0.35 0.0 1.0

float hash(float2 p) { return frac(sin(dot(p, float2(127.1, 311.7))) * 43758.5453); }
float noise(float2 p) {
  float2 i = floor(p), f = frac(p);
  f = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  return lerp(lerp(hash(i), hash(i + float2(1.0, 0.0)), f.x), lerp(hash(i + float2(0.0, 1.0)), hash(i + float2(1.0, 1.0)), f.x), f.y);
}
float land(float2 p, float t) {
  float h = noise(p + t) * 0.62 + noise(p * 2.03 - t * 0.7 + 4.0) * 0.27 + noise(p * 4.1 + 8.0) * 0.11;
  // The pointer raises a small hill.
  float2 m = (Mouse - 0.5) * float2(Resolution.x / Resolution.y, 1.0) * 1.9 * P1;
  float2 d = p - m;
  return h + 0.10 * exp(-dot(d, d) * 7.0);
}

float4 main(float2 uv : TEXCOORD0) : SV_Target {
  float2 p = (uv - 0.5) * float2(Resolution.x / Resolution.y, 1.0) * 1.9 * P1;
  float t = Time * P0 * 0.05;
  float e = 1.9 * P1 / Resolution.y;
  float h = land(p, t);
  float slope = length(float2(land(p + float2(e, 0.0), t) - h, land(p + float2(0.0, e), t) - h)) * P2;
  float v = h * P2;
  // Distance to the nearest line in pixels, so lines keep one width.
  float thin = smoothstep(1.35, 0.35, abs(frac(v + 0.5) - 0.5) / max(slope, 0.0008));
  float bold = smoothstep(2.1, 1.0, abs(frac(v / 5.0 + 0.5) - 0.5) * 5.0 / max(slope, 0.0008));
  float3 col = lerp(C0.rgb, C3.rgb, saturate((floor(v) / P2 - 0.35) * 1.9) * P3);
  col = lerp(col, C1.rgb, thin * 0.55);
  col = lerp(col, C2.rgb, bold * 0.9);
  return float4(col, 1.0);
}
