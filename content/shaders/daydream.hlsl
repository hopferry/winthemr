// Daydream: round, friendly clouds crossing a clear sky.
// C0 sky top, C1 sky bottom, C2 cloud, C3 cloud shade
// @param speed 0.5 0.0 2.0
// @param clouds 1.0 0.3 1.6
// @param size 1.0 0.6 1.8

float hash(float2 p) { return frac(sin(dot(p, float2(127.1, 311.7))) * 43758.5453); }
// Distance to a cloud made of overlapping puffs on a flat base.
float puff(float2 p, float seed) {
  float d = 9.0;
  for (int i = 0; i < 6; i++) {
    float k = float(i);
    float x = (k - 2.5) * 0.30;
    float r = 0.20 + 0.20 * hash(float2(k, seed)) - abs(x) * 0.13;
    float lift = (0.12 + 0.18 * hash(float2(k + 7.0, seed))) * (1.0 - abs(x));
    d = min(d, length(p - float2(x, -lift)) - r);
  }
  float a = max(abs(p.x) - 0.78, 0.0);
  d = min(d, length(float2(a, p.y - 0.02)) - 0.11);
  return max(d, p.y - 0.125);
}

float4 main(float2 uv : TEXCOORD0) : SV_Target {
  float aspect = Resolution.x / Resolution.y;
  float3 col = lerp(C0.rgb, C1.rgb, smoothstep(0.0, 0.95, uv.y));
  float2 sun = float2((uv.x - 0.16) * aspect, uv.y - 0.12);
  col += float3(1.0, 0.95, 0.8) * exp(-length(sun) * 2.6) * 0.28;
  for (int i = 0; i < 4; i++) {
    float k = float(i);
    float scale = (2.9 - k * 0.55) / P2;
    float2 p = float2(uv.x * aspect, uv.y) * scale;
    p.x -= Time * P0 * (0.012 + k * 0.010) + (Mouse.x - 0.5) * 0.05 * k;
    float row = (0.16 + k * 0.235) * scale;
    float gap = 2.7;
    float id = floor(p.x / gap);
    float seed = hash(float2(id, k * 5.0 + 1.0));
    float2 q = float2((frac(p.x / gap) - 0.5) * gap, p.y - row - (seed - 0.5) * 0.26);
    q.x += (hash(float2(id, k + 9.0)) - 0.5) * 0.7;
    float show = step(seed, P1 * 0.80);
    float d = puff(q, seed * 37.0);
    float e = scale * 1.3 / Resolution.y;
    float soft = smoothstep(0.30, 0.0, puff(q - float2(0.05, 0.13), seed * 37.0)) * 0.13;
    col = lerp(col, C3.rgb * 0.72, soft * show * step(e, d));
    // A second, shifted cloud inside gives the shaded underside.
    float light = smoothstep(0.05, -0.05, puff(q + float2(-0.05, 0.085), seed * 37.0));
    float3 body = lerp(lerp(C3.rgb, C2.rgb, 0.25), C2.rgb, light);
    body = lerp(body, C1.rgb, (1.0 - k / 3.0) * 0.38);
    col = lerp(col, body, smoothstep(e, -e, d) * show);
  }
  col += (hash(uv * Resolution) - 0.5) / 220.0;
  return float4(col, 1.0);
}
