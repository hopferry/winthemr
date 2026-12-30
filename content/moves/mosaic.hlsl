// Mosaic: little tiles turn into place, one after another.
// @reach 0.06
// @seconds 0.8
// @curve linear
// @from left
float4 move(float2 uv) {
  float t = saturate(T);
  float down = floor(12.0 - Strength * 7.0);
  float2 n = float2(max(floor(down * Size.x / Size.y + 0.5), 1.0), down);
  float2 cell = floor(uv * n);
  float2 middle = (cell + 0.5) / n;
  float wait = saturate(dot(middle - 0.5, -From) + 0.5) * 0.55 + Hash(cell) * 0.12;
  float own = saturate((t * 1.05 - wait) / 0.33);
  own = 1.0 - (1.0 - own) * (1.0 - own) * (1.0 - own);
  float a = (1.0 - own) * 2.4;
  float2 local = (uv - middle) * n;
  local = float2(local.x * cos(a) - local.y * sin(a), local.x * sin(a) + local.y * cos(a)) / max(own, 0.02);
  float inside = step(max(abs(local.x), abs(local.y)), 0.5001);
  float2 q = lerp(middle + local / n, uv, step(0.999, own));
  return Win(q) * lerp(inside, 1.0, step(0.999, own)) * step(0.001, own);
}
