// Ridges: mountains fading into morning mist, with a low sun.
// C0 nearest ridge, C1 sky bottom, C2 sky top, C3 sun
// @param speed 0.4 0.0 2.0
// @param mist 0.6 0.0 1.0
// @param sunX 0.68 0.0 1.0
// @param sunY 0.40 0.0 1.0

float hash(float2 p) { return frac(sin(dot(p, float2(127.1, 311.7))) * 43758.5453); }
float noise(float2 p) {
  float2 i = floor(p), f = frac(p);
  f = f * f * (3.0 - 2.0 * f);
  return lerp(lerp(hash(i), hash(i + float2(1.0, 0.0)), f.x), lerp(hash(i + float2(0.0, 1.0)), hash(i + float2(1.0, 1.0)), f.x), f.y);
}
float peaks(float x, float seed) {
  float sum = 0.0, size = 0.5, scale = 1.0;
  for (int i = 0; i < 5; i++) {
    // Folding the noise gives sharp crests.
    sum += size * (1.0 - abs(2.0 * noise(float2(x * scale, seed + float(i) * 13.0)) - 1.0));
    size *= 0.48;
    scale *= 2.15;
  }
  return sum;
}

float4 main(float2 uv : TEXCOORD0) : SV_Target {
  float aspect = Resolution.x / Resolution.y;
  float2 p = float2(uv.x * aspect, uv.y);
  float3 col = lerp(C2.rgb, C1.rgb, smoothstep(0.0, 0.62, uv.y));
  float2 sun = float2(P2 * aspect, P3);
  float d = length(p - sun);
  col = lerp(col, C3.rgb, 0.55 * exp(-d * 3.6));
  col = lerp(col, lerp(C3.rgb, float3(1.0, 1.0, 1.0), 0.35), smoothstep(0.066, 0.064, d));

  float pixel = 1.2 / Resolution.y;
  for (int i = 0; i < 6; i++) {
    float depth = float(i) / 5.0;
    float drift = (Mouse.x - 0.5) * 0.10 * depth * depth;
    float x = p.x * (1.5 - depth * 0.55) + float(i) * 7.31 + drift;
    float crest = 0.60 + depth * 0.40 - peaks(x, float(i) * 3.7) * (0.28 - depth * 0.03);
    float inside = smoothstep(-pixel, pixel, uv.y - crest);
    float3 rock = lerp(lerp(C1.rgb, C2.rgb, 0.25), C0.rgb, 0.12 + depth * 0.88);
    float drifting = noise(float2(p.x * 1.6 - Time * P0 * 0.05 * (1.0 + depth), depth * 9.0));
    float fog = smoothstep(0.0, 0.26, uv.y - crest) * P1 * (0.55 + 0.6 * drifting) * (1.0 - depth * 0.8);
    rock = lerp(rock, C1.rgb, saturate(fog));
    rock = lerp(rock, C3.rgb, 0.16 * exp(-length(p - sun) * 2.2) * (1.0 - depth));
    col = lerp(col, rock, inside);
  }
  col += (hash(uv * Resolution) - 0.5) / 200.0;
  return float4(col, 1.0);
}
