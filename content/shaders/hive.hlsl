// Hive: hexagonal cells that light up in waves and under the pointer.
// C0 gaps, C1 dark cell, C2 lit cell, C3 bright edge
// @param speed 0.6 0.0 2.0
// @param cells 9.0 4.0 20.0
// @param glow 1.0 0.0 2.0

float hash(float2 p) { return frac(sin(dot(p, float2(127.1, 311.7))) * 43758.5453); }
float edge(float2 p) { p = abs(p); return max(p.x * 0.8660254 + p.y * 0.5, p.y); }

float4 main(float2 uv : TEXCOORD0) : SV_Target {
  float2 screen = (uv - 0.5) * float2(Resolution.x / Resolution.y, 1.0);
  float2 p = screen * P1;
  float2 size = float2(1.7320508, 1.0);
  float2 a = (frac(p / size) - 0.5) * size, b = (frac(p / size + 0.5) - 0.5) * size;
  float2 q = dot(a, a) < dot(b, b) ? a : b;
  float2 id = p - q;
  float2 at = id / P1;
  float t = Time * P0;
  float seed = hash(floor(id * 7.0 + 0.5));
  float wave = 0.5 + 0.5 * sin(length(at + float2(0.6, 0.35)) * 7.0 - t * 1.1 + seed * 1.6);
  wave *= 0.5 + 0.5 * sin(at.x * 2.3 - t * 0.4 + seed);
  float2 m = at - (Mouse - 0.5) * float2(Resolution.x / Resolution.y, 1.0);
  float lit = saturate(pow(saturate(wave), 2.2) * 0.85 + exp(-dot(m, m) * 26.0) * 0.8 + Audio * seed * 0.5);
  float d = 0.5 - edge(q);
  float pixel = P1 / Resolution.y;
  float gap = 0.028 + 0.020 * (1.0 - lit);
  float cell = smoothstep(gap, gap + pixel * 1.5, d);
  float rim = smoothstep(0.075, 0.0, d - gap) * cell;
  // Lit from above, so the tiles look slightly raised.
  float shade = 0.86 + 0.28 * saturate(0.5 - q.y);
  float3 body = lerp(C1.rgb, C2.rgb, lit * 0.85) * shade;
  float3 col = lerp(C0.rgb + C2.rgb * lit * 0.35 * P2, body, cell);
  col += C3.rgb * rim * (0.05 + lit * 0.62 * P2);
  float2 v = uv - 0.5;
  col *= 1.0 - dot(v, v) * 0.5;
  col += (hash(uv * Resolution) - 0.5) / 200.0;
  return float4(col, 1.0);
}
