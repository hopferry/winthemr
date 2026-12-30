// Pixels: builds up from big blocks, as on an old computer.
// @reach 0.04
// @seconds 0.6
// @curve linear
float4 move(float2 uv) {
  float t = saturate(T);
  // Whole steps: old computers were not smooth.
  float level = floor(t * 7.0) / 7.0;
  float block = max(lerp(Size.y * (0.05 + Strength * 0.13), 1.0, level), 1.0);
  float2 cells = max(floor(Size / block), float2(1.0, 1.0));
  float2 big = floor(uv * Size.y / (Size.y * 0.09) * float2(Size.x / Size.y, 1.0));
  float seen = step(Hash(big), t * 1.6);
  float2 q = lerp((floor(uv * cells) + 0.5) / cells, uv, step(0.99, t));
  return Win(q) * lerp(seen, 1.0, step(0.85, t));
}
