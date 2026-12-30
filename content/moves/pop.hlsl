// Pop: grows out of a small copy of itself.
// @reach 0.3
// @seconds 0.45
// @curve spring
float4 move(float2 uv) {
  float k = max(lerp(0.85 - Strength * 0.75, 1.0, T), 0.02);
  return Win(Origin + (uv - Origin) / k) * saturate(T * 2.5);
}
