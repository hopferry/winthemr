// Cutout: stacked sheets of coloured paper with real-looking shadows.
// C0 back sheet, C1 middle, C2 front, C3 sun
// @param speed 0.4 0.0 2.0
// @param layers 7.0 3.0 9.0
// @param shadow 0.5 0.0 1.0

float hash(float2 p) { return frac(sin(dot(p, float2(127.1, 311.7))) * 43758.5453); }
float crest(float x, float k, float t) {
  float s = k * 1.37;
  return 0.055 * sin(x * (1.6 + frac(s) * 1.5) + k * 2.4 + t * (0.5 + frac(s * 1.7))) + 0.026 * sin(x * (3.9 + frac(s * 2.3) * 2.0) - t * 0.8 + k * 4.0);
}

float4 main(float2 uv : TEXCOORD0) : SV_Target {
  float aspect = Resolution.x / Resolution.y;
  float2 p = float2(uv.x * aspect, uv.y);
  float t = Time * P0 * 0.35;
  float pixel = 1.2 / Resolution.y;
  float3 col = C0.rgb;
  float2 s = p - float2(aspect * 0.76, 0.27);
  col *= 1.0 - 0.30 * P2 * smoothstep(0.05, 0.0, length(s - float2(0.006, 0.014)) - 0.115);
  col = lerp(col, C3.rgb, smoothstep(pixel, -pixel, length(s) - 0.115));
  for (int i = 0; i < 9; i++) {
    float k = float(i);
    if (k >= P1) { break; }
    float depth = (k + 1.0) / P1;
    float x = p.x + (Mouse.x - 0.5) * 0.05 * depth;
    float edge = 0.40 + 0.56 * (k + 0.2) / P1 + crest(x, k, t);
    float d = uv.y - edge;
    // The sheet above throws a tight and a wide shadow.
    float shade = smoothstep(-0.055, 0.0, d) * 0.30 + smoothstep(-0.012, 0.0, d) * 0.22;
    col *= 1.0 - shade * P2 * step(d, 0.0);
    float3 sheet = depth < 0.5 ? lerp(C0.rgb, C1.rgb, 0.25 + depth * 1.5) : lerp(C1.rgb, C2.rgb, depth * 2.0 - 1.0);
    sheet *= 1.0 + 0.10 * smoothstep(0.004, 0.0, d); // lit cut edge
    col = lerp(col, sheet, smoothstep(-pixel, pixel, d));
  }
  // Paper fibres.
  float fibre = hash(floor(uv * Resolution * float2(0.5, 1.0))) * 0.5 + hash(floor(uv * Resolution)) * 0.5 - 0.5;
  return float4(col * (1.0 + fibre * 0.05), 1.0);
}
