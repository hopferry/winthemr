// Phosphor: an old monitor idling, with characters raining in the dark.
// C0 screen, C1 dim glyphs, C2 bright glyphs
// @param speed 0.6 0.0 2.0
// @param columns 90.0 40.0 160.0
// @param amount 0.5 0.0 1.0
// @param scanlines 0.5 0.0 1.0

float hash(float2 p) { return frac(sin(dot(p, float2(127.1, 311.7))) * 43758.5453); }

float4 main(float2 uv : TEXCOORD0) : SV_Target {
  // Slight bulge of the glass.
  float2 c = uv - 0.5;
  float2 b = c * (1.0 + dot(c, c) * 0.10) + 0.5;
  float2 grid = float2(P1, floor(P1 * Resolution.y / Resolution.x * 0.52));
  float2 cell = floor(b * grid), f = frac(b * grid);
  float speed = 0.35 + hash(float2(cell.x, 1.0)) * 0.9;
  float head = frac(hash(float2(cell.x, 5.0)) * 7.0 + Time * P0 * 0.11 * speed) * 1.9;
  float behind = head - cell.y / grid.y;
  float active = step(hash(float2(cell.x, 9.0)), P2);
  float trail = step(0.0, behind) * exp(-behind * 4.4) * active;
  // Each glyph is a 4 x 6 pattern of random blocks, mirrored to look like writing.
  float change = floor(Time * P0 * (0.4 + hash(cell) * 2.0) + hash(cell + 2.0) * 9.0);
  float2 g = float2(f.x * 6.0 - 0.5, f.y * 8.0 - 1.0);
  float2 dotAt = floor(g);
  float inside = step(0.0, g.x) * step(g.x, 5.0) * step(0.0, g.y) * step(g.y, 6.0);
  float mirror = min(dotAt.x, 4.0 - dotAt.x);
  float on = step(0.48, hash(float2(mirror + cell.x * 7.0, dotAt.y + cell.y * 13.0 + change * 3.0))) * inside;
  float2 middle = frac(g) - 0.5;
  on *= smoothstep(0.62, 0.30, length(middle));
  float leader = step(0.0, behind) * step(behind, 1.0 / grid.y) * active;
  float3 col = C0.rgb;
  col += C1.rgb * on * trail * 0.80;
  col += C2.rgb * on * leader;
  col += C1.rgb * trail * 0.045;
  col *= 1.0 - P3 * 0.30 * (0.5 + 0.5 * sin(b.y * Resolution.y * 2.0944));
  col += C1.rgb * 0.020 * smoothstep(0.12, 0.0, abs(frac(uv.y - Time * 0.035) - 0.5));
  col *= smoothstep(0.95, 0.35, length(c * float2(0.92, 1.05)));
  return float4(col, 1.0);
}
