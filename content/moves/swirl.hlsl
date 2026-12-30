// Swirl: unwinds like water going back up the drain.
// @reach 0.35
// @seconds 0.7
float4 move(float2 uv) {
  float2 wide = float2(Size.x / Size.y, 1.0);
  float2 p = (uv - Origin) * wide;
  float gone = 1.0 - T;
  float angle = gone * (1.5 + Strength * 7.0) * exp(-length(p) * 1.6);
  p = float2(p.x * cos(angle) - p.y * sin(angle), p.x * sin(angle) + p.y * cos(angle));
  float k = max(1.0 - gone * 0.96, 0.02);
  return Win(Origin + p / wide / k) * saturate(T * 3.0);
}
