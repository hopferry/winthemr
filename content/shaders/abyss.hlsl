// Abyss: sunlight falling through deep water.
// C0 deep water, C1 middle water, C2 light, C3 bubbles
// @param speed 0.6 0.0 2.0
// @param rays 1.0 0.0 2.0
// @param bubbles 1.0 0.0 1.0

float hash(float2 p) { return frac(sin(dot(p, float2(127.1, 311.7))) * 43758.5453); }
float noise(float2 p) {
  float2 i = floor(p), f = frac(p);
  f = f * f * (3.0 - 2.0 * f);
  return lerp(lerp(hash(i), hash(i + float2(1.0, 0.0)), f.x), lerp(hash(i + float2(0.0, 1.0)), hash(i + float2(1.0, 1.0)), f.x), f.y);
}

float4 main(float2 uv : TEXCOORD0) : SV_Target {
  float aspect = Resolution.x / Resolution.y;
  float2 p = float2(uv.x * aspect, uv.y);
  float t = Time * P0;
  float3 col = lerp(lerp(C1.rgb, C2.rgb, 0.30), C0.rgb, smoothstep(-0.05, 0.95, uv.y + (uv.x - 0.35) * 0.18));

  // Rays fan out from a point above the screen.
  float2 source = float2((0.30 + (Mouse.x - 0.5) * 0.05) * aspect, -0.45);
  float2 d = p - source;
  float angle = atan2(d.x, d.y);
  float shafts = noise(float2(angle * 11.0 + t * 0.10, t * 0.12)) * 0.6 + noise(float2(angle * 27.0 - t * 0.14, t * 0.2 + 5.0)) * 0.4;
  shafts = smoothstep(0.42, 0.92, shafts);
  col += C2.rgb * shafts * exp(-uv.y * 2.1) * 0.62 * P1 * (1.0 + Audio * 0.6);

  // Light ripples just under the surface.
  float shallow = exp(-uv.y * 7.5);
  float web = noise(float2(p.x * 7.0 + t * 0.3, p.y * 26.0 - t * 0.4)) * noise(float2(p.x * 11.0 - t * 0.25, p.y * 34.0));
  col += C2.rgb * smoothstep(0.24, 0.62, web) * shallow * 0.5;

  for (int k = 0; k < 3; k++) {
    float layer = float(k);
    float size = 5.0 + layer * 4.0;
    float2 q = float2(p.x, p.y + t * (0.055 - layer * 0.012)) * size;
    q.x += sin(q.y * 0.9 + layer) * 0.14;
    float2 cell = floor(q);
    float seed = hash(cell + layer * 17.0);
    float2 middle = 0.5 + (float2(hash(cell + 1.3), hash(cell + 8.1)) - 0.5) * 0.55;
    float r = 0.035 + 0.09 * hash(cell + 4.4);
    float dist = length(frac(q) - middle);
    float rim = smoothstep(r, r - 0.03, dist) * (0.20 + 0.8 * smoothstep(r * 0.45, r, dist));
    float shine = smoothstep(r * 0.35, 0.0, length(frac(q) - middle + r * 0.4));
    col += C3.rgb * (rim * 0.34 + shine * 0.4) * step(0.80, seed) * P2 * (1.0 - layer * 0.25);
  }
  // Specks of plankton keep the dark half alive.
  float2 dust = floor(float2(p.x + sin(t * 0.1 + p.y * 3.0) * 0.02, p.y + t * 0.008) * 150.0);
  col += C2.rgb * step(0.9965, hash(dust)) * 0.20;
  col += (hash(uv * Resolution + frac(Time)) - 0.5) / 170.0;
  return float4(col, 1.0);
}
