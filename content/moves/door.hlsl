// Door: swings open on its hinges.
// @reach 0.3
// @seconds 0.6
// @curve spring
// @from left
float4 move(float2 uv) {
  float upright = step(0.5, abs(From.y));
  float2 side = lerp(From, From.yx, upright);
  float2 p = lerp(uv, uv.yx, upright);
  float mirror = step(0.0, side.x);
  p.x = lerp(p.x, 1.0 - p.x, mirror);
  float angle = (1.0 - T) * (0.8 + Strength * 0.75);
  float deep = 0.55;
  float under = cos(angle) - p.x * sin(angle) * deep;
  float along = p.x / max(under, 0.001);
  float2 q = float2(along, 0.5 + (p.y - 0.5) * (1.0 + along * sin(angle) * deep));
  q.x = lerp(q.x, 1.0 - q.x, mirror);
  q = lerp(q, q.yx, upright);
  float4 c = Win(q) * step(0.001, under) * saturate(T * 5.0);
  return float4(c.rgb * lerp(0.35, 1.0, saturate(cos(angle))), c.a);
}
