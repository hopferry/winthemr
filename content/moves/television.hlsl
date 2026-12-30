// Old TV: a bright line that opens into a picture.
// @reach 0.12
// @seconds 0.45
float4 move(float2 uv) {
  float t = saturate(T);
  float wide = smoothstep(0.0, 0.4, t);
  float tall = smoothstep(0.35, 1.0, t);
  float2 k = float2(max(wide, 0.004), max(tall * tall, 3.0 / Size.y));
  float2 q = 0.5 + (uv - 0.5) / k;
  float4 c = Win(q);
  float hot = (1.0 - tall) * (0.6 + Strength * 0.4);
  float halo = exp(-abs(uv.y - 0.5) * Size.y / 9.0) * step(abs(uv.x - 0.5), wide * 0.5) * hot;
  float a = max(c.a, halo);
  float3 light = lerp(c.rgb, float3(0.93, 0.97, 1.0) * c.a, hot) + float3(0.75, 0.88, 1.0) * halo * (1.0 - c.a);
  return float4(light, a) * smoothstep(0.0, 0.08, t);
}
