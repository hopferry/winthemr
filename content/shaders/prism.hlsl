// Prism: slanted panes of light crossing each other.
// C0 background, C1 first beam, C2 second beam, C3 third beam
// @param speed 0.5 0.0 2.0
// @param angle 0.55 -1.2 1.2
// @param strength 1.0 0.2 2.0

float hash(float2 p) { return frac(sin(dot(p, float2(127.1, 311.7))) * 43758.5453); }

float4 main(float2 uv : TEXCOORD0) : SV_Target {
  float2 p = (uv - 0.5) * float2(Resolution.x / Resolution.y, 1.0);
  float t = Time * P0 * 0.12;
  float3 col = C0.rgb * (1.15 - 0.5 * uv.y);
  float e = 1.5 / Resolution.y;
  for (int i = 0; i < 9; i++) {
    float k = float(i);
    float a = P1 + (hash(float2(k, 2.0)) - 0.5) * 0.34;
    float2 n = float2(cos(a), sin(a));
    float across = dot(p, n) - (hash(float2(k, 1.0)) - 0.5) * 1.9 - 0.16 * sin(t * (0.6 + 0.5 * hash(float2(k, 6.0))) + k * 1.9) - (Mouse.x - 0.5) * 0.02 * k * 0.4;
    float along = dot(p, float2(-n.y, n.x));
    float w = 0.07 + 0.19 * hash(float2(k, 3.0));
    // One crisp edge, then a slow fade: like light through a glass pane.
    float pane = smoothstep(-e, e, across) * exp(-across / w) * step(across, w * 5.0);
    float pick = frac(k * 0.382);
    float3 tint = pick < 0.34 ? C1.rgb : (pick < 0.67 ? C2.rgb : C3.rgb);
    float fade = 0.45 + 0.55 * sin(along * 1.4 + k * 2.2 + t);
    float3 light = tint * pane * saturate(fade) * 0.52 * P2 * (1.0 + Audio * 0.4);
    col = col + light * (1.0 - col * 0.65);
    col += tint * smoothstep(e * 1.6, 0.0, abs(across)) * saturate(fade) * 0.22 * P2;
  }
  col += (hash(uv * Resolution) - 0.5) / 180.0;
  return float4(col, 1.0);
}
