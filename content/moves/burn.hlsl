// Burn: glows at the edges like paper on fire.
// @reach 0.05
// @seconds 0.9
// @curve linear
float4 move(float2 uv) {
  float t = saturate(T);
  float2 p = uv * Size / 260.0;
  float paper = Noise(p * (1.0 + Strength * 1.6)) * 0.6 + Noise(p * 4.0) * 0.28 + Noise(p * 11.0) * 0.12;
  float edge = t * 1.35 - 0.12 - paper * 0.7 - (1.0 - uv.y) * 0.4;
  float seen = smoothstep(0.0, 0.015, edge);
  float heat = 1.0 - smoothstep(0.0, 0.05 + Strength * 0.07, edge);
  float soot = 1.0 - smoothstep(0.03, 0.14 + Strength * 0.1, edge);
  float done = smoothstep(0.93, 1.0, t);
  float4 c = Win(uv);
  float3 fire = lerp(C0.rgb, float3(1.0, 0.93, 0.7), heat * heat) * heat * 1.5;
  float3 burnt = c.rgb * (1.0 - soot * 0.8 * (1.0 - done)) + fire * c.a * (1.0 - done);
  return float4(min(burnt, float3(c.a, c.a, c.a)), c.a) * lerp(seen, 1.0, done);
}
