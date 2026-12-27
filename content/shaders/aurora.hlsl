// Aurora: curtains of light over a dark ridge.
// C0 sky, C1 lower light, C2 upper light, C3 stars
// @param speed 0.5 0.0 2.0
// @param brightness 1.0 0.2 2.0
// @param ridge 0.16 0.0 0.4

float hash(float2 p) { return frac(sin(dot(p, float2(127.1, 311.7))) * 43758.5453); }
float noise(float2 p) {
  float2 i = floor(p), f = frac(p);
  f = f * f * (3.0 - 2.0 * f);
  return lerp(lerp(hash(i), hash(i + float2(1.0, 0.0)), f.x), lerp(hash(i + float2(0.0, 1.0)), hash(i + float2(1.0, 1.0)), f.x), f.y);
}
float fbm(float2 p) { return noise(p) * 0.55 + noise(p * 2.1 + 7.3) * 0.28 + noise(p * 4.3 + 1.9) * 0.17; }

float4 main(float2 uv : TEXCOORD0) : SV_Target {
  float aspect = Resolution.x / Resolution.y;
  float2 p = float2(uv.x * aspect, 1.0 - uv.y);
  float t = Time * P0 * 0.12;
  float3 col = lerp(C0.rgb * 1.5, C0.rgb * 0.45, saturate(p.y * 1.2));

  float2 cell = floor(p * 95.0);
  float seed = hash(cell);
  float2 offset = frac(p * 95.0) - 0.5 - (float2(hash(cell + 3.1), hash(cell + 9.7)) - 0.5) * 0.6;
  float twinkle = 0.65 + 0.35 * sin(Time * (0.6 + seed * 2.0) + seed * 60.0);
  col += C3.rgb * smoothstep(0.16, 0.0, length(offset)) * step(0.972, seed) * twinkle * smoothstep(0.2, 0.7, p.y);

  float2 wind = (Mouse - 0.5) * 0.06;
  for (int i = 0; i < 3; i++) {
    float k = float(i);
    float x = p.x * (0.9 + k * 0.25) + k * 3.7 + wind.x * (k + 1.0);
    // The lower edge of the curtain wanders; light fades upwards from it.
    float edge = 0.40 + k * 0.10 + 0.20 * (fbm(float2(x * 0.9 + t, k * 5.0 + t * 0.6)) - 0.5) + 0.05 * sin(x * 2.4 + t * 3.0);
    float rays = 0.45 + 0.75 * noise(float2(x * 16.0 + fbm(float2(x * 2.0, t)) * 5.0, t * 2.5 + k)) * noise(float2(x * 5.0 - t * 2.0, k * 9.0));
    float h = p.y - edge;
    float body = smoothstep(-0.035, 0.025, h) * exp(-max(h, 0.0) * (4.6 - k * 0.7));
    float patchy = smoothstep(0.24, 0.72, fbm(float2(x * 0.75 - t * 1.3, k * 11.0 + t * 0.4)));
    float3 tint = lerp(C1.rgb, C2.rgb, saturate(h * 3.4 + k * 0.12));
    col += tint * body * rays * patchy * P1 * (1.0 - k * 0.2) * (1.05 + Audio * 0.8);
  }

  float ground = P2 + 0.11 * (fbm(float2(p.x * 1.7, 4.0)) - 0.5) + 0.05 * (noise(float2(p.x * 7.0, 1.0)) - 0.5) + 0.012 * noise(float2(p.x * 36.0, 2.0));
  float far = P2 + 0.07 + 0.13 * (fbm(float2(p.x * 1.2 + 20.0, 9.0)) - 0.5);
  float pixel = 1.5 / Resolution.y;
  col = lerp(col, lerp(C0.rgb * 0.8, C1.rgb, 0.10), smoothstep(pixel, -pixel, p.y - far));
  col = lerp(col, C0.rgb * 0.32, smoothstep(pixel, -pixel, p.y - ground));
  col += (hash(uv * Resolution + frac(Time)) - 0.5) / 160.0;
  return float4(col, 1.0);
}
