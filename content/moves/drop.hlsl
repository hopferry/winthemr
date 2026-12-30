// Drop: falls from above, bounces and squashes.
// @reach 1.0
// @seconds 0.8
// @curve linear
// @from up
float4 move(float2 uv) {
  float t = saturate(T);
  float high = abs(cos(t * 7.854)) * (1.0 - t) * (1.0 - t);
  float squash = exp(-high * high * 900.0) * (1.0 - t) * step(0.1, t) * (0.05 + Strength * 0.3);
  float2 q = uv + float2(0.0, high * (0.2 + Strength * 0.8));
  q.y = 1.0 - (1.0 - q.y) / (1.0 - squash);
  q.x = 0.5 + (q.x - 0.5) / (1.0 + squash * 0.6);
  return Win(q) * saturate(t * 9.0);
}
