// Flip: turns around like a playing card.
// @reach 0.3
// @seconds 0.6
// @curve spring
// @from left
float4 move(float2 uv) {
  float upright = step(0.5, abs(From.y));
  float2 p = lerp(uv, uv.yx, upright) - 0.5;
  float turn = lerp(From.x, From.y, upright);
  float angle = (1.0 - T) * (1.2 + Strength * 0.37) * lerp(-1.0, 1.0, step(0.0, turn));
  float deep = 0.8;
  float under = cos(angle) - p.x * sin(angle) * deep;
  float along = p.x / max(under, 0.001);
  float2 q = float2(along, p.y * (1.0 + along * sin(angle) * deep)) + 0.5;
  q = lerp(q, q.yx, upright);
  float4 c = Win(q) * step(0.001, under) * saturate(T * 6.0);
  return float4(c.rgb * lerp(0.3, 1.0, saturate(cos(angle))), c.a);
}
