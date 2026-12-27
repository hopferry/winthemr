// Nebula: glowing gas and three depths of stars.
// C0 space, C1 gas, C2 hot gas, C3 stars
// @param speed 0.4 0.0 2.0
// @param density 1.0 0.2 2.0
// @param stars 1.0 0.0 2.0

float hash(float2 p) { return frac(sin(dot(p, float2(127.1, 311.7))) * 43758.5453); }
float noise(float2 p) {
  float2 i = floor(p), f = frac(p);
  f = f * f * (3.0 - 2.0 * f);
  return lerp(lerp(hash(i), hash(i + float2(1.0, 0.0)), f.x), lerp(hash(i + float2(0.0, 1.0)), hash(i + float2(1.0, 1.0)), f.x), f.y);
}
float fbm(float2 p) {
  float sum = 0.0, size = 0.5;
  for (int i = 0; i < 5; i++) {
    sum += size * noise(p);
    p = float2(p.x * 1.6 - p.y * 1.2, p.x * 1.2 + p.y * 1.6) + 3.1;
    size *= 0.5;
  }
  return sum;
}

float4 main(float2 uv : TEXCOORD0) : SV_Target {
  float2 p = (uv - 0.5) * float2(Resolution.x / Resolution.y, 1.0);
  float2 shift = (Mouse - 0.5) * 0.05;
  float t = Time * P0 * 0.04;
  float2 q = p * 1.9 + shift;
  float2 warp = float2(fbm(q + t), fbm(q + float2(5.2, 1.3) - t));
  float gas = fbm(q + warp * 2.2 + float2(1.7, 9.2) + t * 0.7);
  // A diagonal band keeps the corners dark and quiet.
  float band = exp(-pow(abs(p.x * 0.42 + p.y * 0.9 + 0.05), 2.0) * 5.0);
  float glow = smoothstep(0.34, 0.86, gas * (0.62 + band * 0.62)) * P1;
  float dust = smoothstep(0.38, 0.80, fbm(q * 2.3 - warp * 2.0 + 11.0));
  // Cool gas at the rim, warm where it is thick, white only in the heart.
  float heat = saturate(warp.y * 2.0 - 0.55 + (gas - 0.5) * 0.9);
  float3 tone = lerp(C1.rgb, C2.rgb, smoothstep(0.15, 0.85, heat));
  float light = glow * (0.30 + 0.70 * smoothstep(0.30, 0.80, gas)) * (1.0 + Audio * 0.5);
  float3 col = C0.rgb * (0.75 + 0.5 * band) + tone * light * 0.85;
  col += float3(1.0, 0.92, 0.86) * pow(saturate(light), 4.0) * 0.45;
  col *= 1.0 - dust * band * 0.70;

  for (int i = 0; i < 3; i++) {
    float k = float(i);
    float scale = 26.0 + k * 34.0;
    float2 s = (p + shift * (0.5 - k * 0.15)) * scale + k * 9.0;
    float2 cell = floor(s);
    float seed = hash(cell);
    float2 at = frac(s) - 0.5 - (float2(hash(cell + 2.2), hash(cell + 6.6)) - 0.5) * 0.7;
    float shining = step(0.93, seed) * (0.5 + 0.5 * hash(cell + 9.9));
    float twinkle = 0.75 + 0.25 * sin(Time * (0.5 + seed) + seed * 90.0);
    float r = length(at);
    float3 tint = lerp(C3.rgb, lerp(C1.rgb, C2.rgb, hash(cell + 4.1)), 0.35);
    col += tint * shining * twinkle * P2 * (smoothstep(0.10, 0.0, r) + 0.05 / (0.06 + r * 2.0) * smoothstep(0.5, 0.0, r) * (1.0 - k * 0.45));
  }
  col += (hash(uv * Resolution + frac(Time)) - 0.5) / 150.0;
  return float4(col, 1.0);
}
