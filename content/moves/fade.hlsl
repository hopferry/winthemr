// Fade: appears out of thin air.
// @reach 0.05
// @seconds 0.25
float4 move(float2 uv) {
  return Win(uv) * saturate(T);
}
