// Pond: rain landing on still water.
// C0 deep, C1 shallow, C2 reflection, C3 highlight
// @param speed 0.7 0.0 2.0
// @param drops 1.0 0.3 2.0
// @param strength 1.0 0.0 2.0

float hash(float2 p) { return frac(sin(dot(p, float2(127.1, 311.7))) * 43758.5453); }
float noise(float2 p) {
  float2 i = floor(p), f = frac(p);
  f = f * f * (3.0 - 2.0 * f);
  return lerp(lerp(hash(i), hash(i + float2(1.0, 0.0)), f.x), lerp(hash(i + float2(0.0, 1.0)), hash(i + float2(1.0, 1.0)), f.x), f.y);
}
// Sum of ring slopes from the drops in this cell and its neighbours.
float2 rings(float2 p, float t) {
  float2 sum = float2(0.0, 0.0);
  float2 base = floor(p);
  for (int y = -1; y <= 1; y++) {
    for (int x = -1; x <= 1; x++) {
      float2 cell = base + float2(float(x), float(y));
      float life = t * 0.32 + hash(cell) * 9.0;
      float turn = floor(life), age = frac(life);
      float2 at = cell + 0.15 + 0.7 * float2(hash(cell + turn * 1.7), hash(cell + turn * 3.1 + 5.0));
      float2 d = p - at;
      float r = length(d);
      float wave = sin((r - age * 1.25) * 42.0) * smoothstep(0.16, 0.0, abs(r - age * 1.25 + 0.10));
      sum += d / max(r, 0.02) * wave * (1.0 - age) * (1.0 - age) * smoothstep(1.25, 0.6, r);
    }
  }
  return sum;
}

float4 main(float2 uv : TEXCOORD0) : SV_Target {
  float2 p = (uv - 0.5) * float2(Resolution.x / Resolution.y, 1.0);
  // Seen at a slant: rings are flatter and smaller far away.
  float depth = 1.0 / (0.62 + uv.y * 0.75);
  float2 water = float2(p.x * depth, depth * 2.4);
  float t = Time * P0;
  float2 n = rings(water * 2.6 * P1, t) * 0.5 + rings(water * 4.4 * P1 + 7.7, t * 1.15) * 0.3;
  n *= P2 * (1.0 + Audio * 0.5);
  float2 swell = float2(noise(water * 3.0 + t * 0.12), noise(water * 3.0 - t * 0.10 + 6.0)) - 0.5;
  float2 mirror = float2(uv.x, uv.y) + n * 0.055 + swell * 0.07 + (Mouse - 0.5) * 0.02;

  float3 col = lerp(C1.rgb, C0.rgb, smoothstep(0.0, 0.9, mirror.y));
  // Blurred trunks and sky mirrored in the surface.
  float trunk = smoothstep(0.50, 0.78, noise(float2(mirror.x * 9.0, 1.0)) * 0.7 + noise(float2(mirror.x * 21.0, mirror.y * 1.4)) * 0.3);
  col = lerp(col, C0.rgb * 0.65, trunk * 0.55 * smoothstep(0.95, 0.1, mirror.y));
  float moon = length((mirror - float2(0.70, 0.26)) * float2(Resolution.x / Resolution.y, 1.6));
  col += C2.rgb * (exp(-moon * 4.0) * 0.42 + smoothstep(0.12, 0.02, moon) * 0.55);
  col += C3.rgb * saturate(-n.y * 1.3 - n.x * 0.5) * 0.42;
  col -= C1.rgb * saturate(n.y * 1.2) * 0.22;
  col += (hash(uv * Resolution) - 0.5) / 200.0;
  return float4(col, 1.0);
}
