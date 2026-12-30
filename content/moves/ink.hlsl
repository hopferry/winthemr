// Ink: spreads like a drop of ink on wet paper.
// @reach 0.08
// @seconds 0.7
float4 move(float2 uv) {
  float t = saturate(T);
  float2 wide = float2(Size.x / Size.y, 1.0);
  float2 p = (uv - Origin) * wide;
  float rough = Noise(uv * wide * 5.0) * 0.6 + Noise(uv * wide * 14.0) * 0.28 + Noise(uv * wide * 40.0) * 0.12;
  float full = length(max(Origin, 1.0 - Origin) * wide) + 0.25 + Strength * 0.6;
  float edge = t * full - length(p) - rough * (0.1 + Strength * 0.6);
  float wet = (1.0 - smoothstep(0.0, 0.09, edge)) * (1.0 - t);
  float4 c = Win(uv - normalize(p + 0.0001) * wet * 0.04);
  float seen = lerp(smoothstep(0.0, 0.02, edge), 1.0, smoothstep(0.92, 1.0, t));
  return float4(lerp(c.rgb, C0.rgb * c.a, wet * 0.85), c.a) * seen;
}
