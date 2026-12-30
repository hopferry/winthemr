// Jelly: wobbles like a pudding until it calms down.
// @reach 0.35
// @seconds 0.9
// @curve linear
float4 move(float2 uv) {
  float t = saturate(T);
  float left = exp(-4.2 * t) * (1.0 - t);
  float grow = 1.0 - (1.0 - saturate(t * 4.0)) * (1.0 - saturate(t * 4.0)) * 0.6;
  float power = left * (0.25 + Strength * 1.3);
  float squash = sin(t * 30.0) * power * 0.3;
  float2 q = (uv - 0.5) / float2(grow * (1.0 + squash), grow * (1.0 - squash)) + 0.5;
  q.x += sin(q.y * 6.0 + t * 34.0) * power * 0.11;
  q.y += sin(q.x * 5.0 - t * 29.0 + 1.0) * power * 0.11;
  return Win(q) * saturate(t * 10.0);
}
