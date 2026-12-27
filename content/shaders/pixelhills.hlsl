// Pixel Hills: a side-scrolling afternoon.
// C0 sky top, C1 sky bottom, C2 hills, C3 sun and clouds
// @param speed 0.5 0.0 3.0
// @param pixels 180.0 90.0 320.0
// @param dither 1.0 0.0 1.0

float hash(float2 p) { return frac(sin(dot(p, float2(127.1, 311.7))) * 43758.5453); }
float noise1(float x, float seed) {
  float i = floor(x), f = frac(x);
  f = f * f * (3.0 - 2.0 * f);
  return lerp(hash(float2(i, seed)), hash(float2(i + 1.0, seed)), f);
}
// 4 x 4 ordered dither without a lookup table.
float bayer2(float2 p) { p = floor(p - 2.0 * floor(p * 0.5)); return frac(p.x * 0.5 + p.y * 0.75); }
float bayer(float2 p) { return bayer2(floor(p * 0.5)) * 0.25 + bayer2(p); }

float4 main(float2 uv : TEXCOORD0) : SV_Target {
  float2 px = floor(uv * float2(P1 * Resolution.x / Resolution.y, P1));
  float2 p = px / P1;
  float width = Resolution.x / Resolution.y;
  float d = (bayer(px) - 0.5) * P2;
  float scroll = Time * P0;
  // Six flat bands of sky, blended by the dither pattern.
  float band = floor(saturate(p.y * 1.25) * 7.0 + d * 0.9 + 0.5) / 7.0;
  float3 col = lerp(C0.rgb, C1.rgb, saturate(band));

  float2 s = p - float2(width * 0.74, 0.26);
  float r = length(s);
  col = lerp(col, C3.rgb, step(r, 0.098));
  col = lerp(col, lerp(col, C3.rgb, 0.35), step(r, 0.150) * step(0.0, d + 0.12));

  for (int i = 0; i < 2; i++) {
    float k = float(i);
    float cx = p.x + floor(scroll * (2.0 + k * 2.0)) / P1;
    float2 cell = float2(floor(cx / 0.55), k);
    float2 q = float2((frac(cx / 0.55) - 0.5) * 0.55, p.y - 0.15 - k * 0.15 - hash(cell) * 0.08);
    float w = 0.09 + 0.07 * hash(cell + 3.0);
    float cloud = max(step(abs(q.x), w) * step(abs(q.y), 0.014), step(abs(q.x + 0.018), w * 0.62) * step(abs(q.y + 0.024), 0.014));
    cloud = max(cloud, step(abs(q.x - 0.012), w * 0.30) * step(abs(q.y + 0.046), 0.012));
    col = lerp(col, lerp(C3.rgb, float3(1.0, 1.0, 1.0), 0.72), cloud * step(0.35, hash(cell + 8.0)) * 0.95);
  }
  for (int j = 0; j < 4; j++) {
    float k = float(j);
    float x = p.x + floor(scroll * (1.5 + k * k * 1.6)) / P1 + (k == 3.0 ? 0.0 : k * 2.7);
    float h = 0.56 + k * 0.115 - (noise1(x * (2.6 - k * 0.45), k * 9.0 + 1.0) - 0.5) * (0.26 - k * 0.05);
    float3 hill = lerp(lerp(C1.rgb, C2.rgb, 0.35 + k * 0.20), C2.rgb * (1.02 - k * 0.16), step(1.0, k));
    if (p.y > h) {
      float depth = p.y - h;
      float3 c = hill * (1.0 - 0.13 * step(0.055 + d * 0.05, depth) - 0.10 * step(0.14 + d * 0.06, depth));
      c = lerp(c, lerp(hill, float3(1.0, 1.0, 0.7), 0.28), step(depth, 1.5 / P1));
      col = c;
    }
    // Trees stand on the hills, a few pixels tall.
    float slot = floor(x * 22.0);
    float2 q = float2((frac(x * 22.0) - 0.5) / 22.0, p.y);
    float ground = 0.56 + k * 0.115 - (noise1((slot + 0.5) / 22.0 * (2.6 - k * 0.45), k * 9.0 + 1.0) - 0.5) * (0.26 - k * 0.05);
    float tall = 0.035 + 0.030 * hash(float2(slot, k));
    float up = (ground + 0.008 - p.y) / tall;
    float grow = step(0.74, hash(float2(slot, k + 40.0))) * step(k, 2.5) * step(0.5, k);
    float crown = step(0.18, up) * step(up, 1.0) * step(abs(q.x), 0.017 * (1.12 - up));
    float trunk = step(0.0, up) * step(up, 0.25) * step(abs(q.x), 0.003);
    col = lerp(col, C2.rgb * (0.62 - k * 0.08), max(crown, trunk) * grow);
  }
  return float4(col, 1.0);
}
