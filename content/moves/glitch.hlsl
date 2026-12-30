// Glitch: a bad signal that finds its picture.
// @reach 0.15
// @seconds 0.45
// @curve linear
float4 move(float2 uv) {
  float t = saturate(T);
  float now = floor(t * 13.0);
  float bad = (1.0 - t) * (0.35 + Strength);
  float band = floor(uv.y * 9.0 + Hash(float2(now, 2.0)) * 9.0);
  float thin = floor(uv.y * 46.0);
  float shift = (Hash(float2(band, now)) - 0.5) * step(0.45, Hash(float2(now, band + 7.0)));
  shift += (Hash(float2(thin, now + 3.0)) - 0.5) * 0.35 * step(0.8, Hash(float2(now + 1.0, thin)));
  float2 q = uv + float2(shift * bad * 0.35, 0.0);
  float split = bad * 0.022;
  float4 r = Win(q + float2(split, 0.0));
  float4 g = Win(q);
  float4 b = Win(q - float2(split, 0.0));
  float a = max(max(r.a, g.a), b.a);
  float seen = step(Hash(float2(band + 20.0, now)), t * 2.2);
  float lines = 1.0 - 0.25 * bad * step(0.5, frac(uv.y * Size.y / 6.0));
  return float4(float3(r.r, g.g, b.b) * lines, a) * seen;
}
