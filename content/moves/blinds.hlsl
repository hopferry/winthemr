// Blinds: slats turn until you can see it all.
// @reach 0.06
// @seconds 0.55
// @from up
float4 move(float2 uv) {
  float t = saturate(T);
  float upright = step(0.5, abs(From.x));
  float2 p = lerp(uv, uv.yx, upright);
  float n = floor(16.0 - Strength * 11.0);
  float slat = floor(p.y * n);
  float middle = (slat + 0.5) / n;
  float order = lerp(middle, 1.0 - middle, step(0.0, From.x + From.y));
  float own = saturate((t - order * 0.45) / 0.55);
  float2 q = float2(p.x, middle + (p.y - middle) / max(sin(own * 1.5708), 0.01));
  float inside = lerp(step(abs(q.y - middle) * n, 0.5001), 1.0, step(0.999, own));
  q = lerp(q, q.yx, upright);
  float4 c = Win(q) * inside * step(0.001, own);
  return float4(c.rgb * lerp(0.45, 1.0, own), c.a);
}
