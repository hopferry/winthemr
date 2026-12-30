// Slide: glides in from one side.
// @reach 0.8
// @seconds 0.4
// @curve snappy
float4 move(float2 uv) {
  return Win(uv - From * (1.0 - T) * (0.08 + Strength * 0.7)) * saturate(T * 1.6);
}
