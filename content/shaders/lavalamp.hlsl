// Lava Lamp: warm blobs that merge and part.
// C0 background top, C1 background bottom, C2 blob top, C3 blob bottom
// @param speed 0.5 0.0 2.0
// @param size 1.0 0.5 1.8
// @param gloss 0.6 0.0 1.0

float4 main(float2 uv : TEXCOORD0) : SV_Target {
  float aspect = Resolution.x / Resolution.y;
  float2 p = float2(uv.x * aspect, uv.y);
  float t = Time * P0 * 0.25;
  float field = 0.0;
  float2 slope = float2(0.0, 0.0);
  for (int i = 0; i < 9; i++) {
    float k = float(i);
    float r = (0.085 + 0.060 * frac(k * 0.618)) * P1 * (1.0 + Audio * 0.12);
    float2 c = float2((0.10 + 0.80 * frac(k * 0.382 + 0.1)) * aspect + 0.09 * sin(t * 0.8 + k * 2.1),
                      0.5 + 0.52 * sin(t * (0.42 + 0.23 * frac(k * 0.71)) + k * 1.9));
    float2 d = p - c;
    float inv = r * r / (dot(d, d) + 0.0006);
    field += inv;
    slope -= 2.0 * d * inv / (dot(d, d) + 0.0006);
  }
  float2 m = p - float2(Mouse.x * aspect, Mouse.y);
  float push = 0.0045 / (dot(m, m) + 0.004);
  field += push;
  slope -= 2.0 * m * push / (dot(m, m) + 0.004);

  float3 col = lerp(C0.rgb, C1.rgb, saturate(uv.y * 1.1 - 0.05));
  col = lerp(col, lerp(C2.rgb, C3.rgb, uv.y), 0.32 * smoothstep(0.25, 1.0, field)); // glow around the wax
  float edge = length(slope) * 1.4 / Resolution.y;
  float inside = smoothstep(1.0 - edge, 1.0 + edge, field);
  // Dividing by the field twice makes every blob a smooth dome.
  float3 n = normalize(float3(-slope / (field * field) * 0.075, 1.0));
  float3 wax = lerp(C2.rgb, C3.rgb, saturate(uv.y * 0.8 + 0.1 + n.y * 0.45));
  wax *= 0.96 + 0.16 * saturate(-n.y) - 0.20 * saturate(n.y);
  float shine = pow(saturate(dot(n, normalize(float3(-0.42, -0.62, 0.62)))), 30.0);
  wax += float3(1.0, 1.0, 1.0) * shine * P2 * 0.55;
  return float4(lerp(col, wax, inside), 1.0);
}
