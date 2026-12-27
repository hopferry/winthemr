// Silk: slow folds of cloth with a soft sheen.
// C0 shadow, C1 cloth, C2 second cloth, C3 sheen
// @param speed 0.5 0.0 2.0
// @param folds 1.0 0.4 2.5
// @param sheen 0.6 0.0 1.5

float height(float2 p, float t) {
  float2 q = p;
  q += 0.55 * float2(sin(q.y * 1.7 + t), cos(q.x * 1.3 - t * 0.8));
  q += 0.32 * float2(sin(q.y * 3.1 - t * 0.7 + 1.0), cos(q.x * 2.7 + t * 0.6));
  q += 0.14 * float2(sin(q.y * 6.1 + t * 0.9), cos(q.x * 5.3 - t));
  return 0.5 + 0.5 * sin(q.x * 2.2 + q.y * 3.4);
}

float4 main(float2 uv : TEXCOORD0) : SV_Target {
  float2 p = (uv - 0.5) * float2(Resolution.x / Resolution.y, 1.0) * 2.4 * P1;
  p += (Mouse - 0.5) * 0.18;
  float t = Time * P0 * 0.22;
  float e = 0.012;
  float h = height(p, t);
  float2 slope = float2(height(p + float2(e, 0.0), t) - h, height(p + float2(0.0, e), t) - h) / e;
  float3 n = normalize(float3(-slope * 0.55, 1.0));
  float3 light = normalize(float3(-0.45, -0.7, 0.75));
  float diffuse = saturate(dot(n, light));
  float shine = pow(saturate(dot(n, normalize(light + float3(0.0, 0.0, 1.0)))), 38.0);
  float hue = saturate(0.5 + 0.5 * sin(p.x * 0.8 - p.y * 0.6 + t * 0.7 + h));
  float3 cloth = lerp(C1.rgb, C2.rgb, hue);
  float3 col = lerp(C0.rgb, cloth, saturate(diffuse * 1.15 * (0.45 + 0.6 * h)));
  col += C3.rgb * shine * P2 * (0.35 + Audio * 0.4);
  float2 v = uv - 0.5;
  col *= 1.0 - dot(v, v) * 0.55;
  col += (frac(sin(dot(uv * Resolution, float2(12.9898, 78.233))) * 43758.5453) - 0.5) / 200.0;
  return float4(col, 1.0);
}
