// Shapes: a wall of tiles in the spirit of modernist posters.
// C0 paper, C1 first ink, C2 second ink, C3 third ink
// @param speed 0.5 0.0 2.0
// @param tiles 6.0 3.0 14.0
// @param quiet 0.35 0.0 1.0

float hash(float2 p) { return frac(sin(dot(p, float2(127.1, 311.7))) * 43758.5453); }
float3 ink(float n) {
  if (n < 0.28) { return C1.rgb; }
  if (n < 0.54) { return C2.rgb; }
  if (n < 0.78) { return C3.rgb; }
  return C0.rgb;
}
float3 tile(float2 cell, float2 q, float turn, float e) {
  float seed = hash(cell + turn * 3.7);
  float kind = floor(hash(cell + turn * 5.1 + 2.0) * 7.0);
  float3 back = seed < P2 ? C0.rgb : lerp(ink(hash(cell + 11.0 + turn)), C0.rgb, 0.0);
  float3 front = ink(frac(hash(cell + 23.0 + turn) * 0.78));
  if (length(front - back) < 0.05) { front = length(back - C1.rgb) < 0.05 ? C3.rgb : C1.rgb; }
  float quarter = floor(hash(cell + 31.0 + turn) * 4.0);
  for (int i = 0; i < 3; i++) { if (float(i) < quarter) { q = float2(q.y, 1.0 - q.x); } }
  float d = 1.0;
  if (kind < 1.0) { d = length(q) - 1.0; }                                              // quarter disc
  else if (kind < 2.0) { d = max(length(q) - 1.0, 0.5 - length(q)); }                   // quarter ring
  else if (kind < 3.0) { d = length(q - 0.5) - 0.36; }                                  // dot
  else if (kind < 4.0) { d = (q.x + q.y - 1.0) * 0.707; }                               // triangle
  else if (kind < 5.0) { d = length(q - float2(0.5, 0.0)) - 0.5; }                      // half disc
  else if (kind < 6.0) { d = (abs(frac(q.x * 4.0) - 0.5) - 0.25) * 0.25; }              // stripes
  else { return back; }
  float3 col = lerp(back, front, smoothstep(e, -e, d));
  if (kind < 1.0) { col = lerp(col, back, smoothstep(e, -e, length(q) - 0.34)); }
  return col;
}

float4 main(float2 uv : TEXCOORD0) : SV_Target {
  float2 p = uv * float2(Resolution.x / Resolution.y, 1.0) * P1;
  float2 cell = floor(p), q = frac(p);
  float e = P1 / Resolution.y;
  // Now and then one tile flips over like a page.
  float clock = Time * P0 * 0.06 + hash(cell + 71.0);
  float turn = floor(clock);
  float flip = smoothstep(0.94, 1.0, frac(clock));
  float squeeze = abs(1.0 - 2.0 * flip);
  float side = turn + step(0.5, flip);
  float x = (q.x - 0.5) / max(squeeze, 0.001) + 0.5;
  float3 col = C0.rgb;
  if (x >= 0.0 && x <= 1.0) { col = tile(cell, float2(x, q.y), side, e) * (0.86 + 0.14 * squeeze); }
  float grain = hash(floor(uv * Resolution)) - 0.5;
  return float4(col + grain * 0.035, 1.0);
}
