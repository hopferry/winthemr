// Night Drive: a striped sun over an endless grid.
// C0 night, C1 grid and glow, C2 sun top, C3 sun bottom
// @param speed 0.6 0.0 3.0
// @param grid 1.0 0.5 2.0
// @param glow 1.0 0.0 2.0

float hash(float2 p) { return frac(sin(dot(p, float2(127.1, 311.7))) * 43758.5453); }
float noise1(float x) {
  float i = floor(x), f = frac(x);
  return lerp(hash(float2(i, 3.0)), hash(float2(i + 1.0, 3.0)), f);
}

float4 main(float2 uv : TEXCOORD0) : SV_Target {
  float aspect = Resolution.x / Resolution.y;
  float2 p = float2((uv.x - 0.5) * aspect, 0.60 - uv.y);
  p.x += (Mouse.x - 0.5) * 0.02;
  float pixel = 1.5 / Resolution.y;
  float beat = 1.0 + Audio * 0.6;
  float3 col;

  if (p.y > 0.0) {
    col = lerp(lerp(C0.rgb, C1.rgb, 0.42), C0.rgb, smoothstep(0.0, 0.42, p.y));
    float2 sky = p * 60.0;
    float2 cell = floor(sky);
    float2 at = frac(sky) - 0.5 - (float2(hash(cell + 1.0), hash(cell + 2.0)) - 0.5) * 0.6;
    float star = step(0.955, hash(cell)) * smoothstep(0.10, 0.0, length(at)) * (0.6 + 0.4 * sin(Time + hash(cell + 5.0) * 40.0));
    col += star * smoothstep(0.1, 0.4, p.y);

    float2 s = p - float2(0.0, 0.20);
    float r = length(s);
    col += C3.rgb * exp(-max(r - 0.24, 0.0) * 6.5) * 0.34 * P2 * beat;
    float disc = smoothstep(pixel, -pixel, r - 0.24);
    // Gaps get wider towards the horizon.
    float low = saturate((0.05 - s.y) / 0.29);
    float gap = smoothstep(-0.04, 0.04, abs(frac(s.y * 21.0) - 0.5) * 2.0 - low * 0.95 + 0.02);
    float3 sun = lerp(C3.rgb, C2.rgb, saturate(s.y / 0.42 + 0.5));
    col = lerp(col, sun, disc * lerp(1.0, gap, step(0.001, low)));

    float hills = 0.015 + 0.085 * smoothstep(0.12, 0.85, abs(p.x)) * (0.35 + noise1(p.x * 6.0) * 0.8 + noise1(p.x * 15.0) * 0.3);
    float edge = p.y - hills;
    col = lerp(col, C0.rgb * 0.55, smoothstep(pixel, -pixel, edge));
    col += C1.rgb * smoothstep(0.0045, 0.0, abs(edge)) * 0.8;
  } else {
    float depth = 0.16 / max(-p.y, 0.0008);
    float2 g = float2(p.x * depth * 5.0, depth * 2.2 + Time * P0) * P1;
    float2 width = float2(depth * 5.0, depth * depth * 14.0) * P1 / Resolution.y * 1.3;
    float2 near = abs(frac(g + 0.5) - 0.5);
    float2 lines = smoothstep(width + 0.012, width * 0.2, near) * saturate(0.32 / width);
    float2 halo = exp(-near * 9.0) * saturate(0.25 / width);
    float fade = smoothstep(26.0, 1.0, depth);
    col = lerp(C0.rgb * 0.55, C1.rgb * 0.45, exp(p.y * 16.0));
    col += C1.rgb * (max(lines.x, lines.y) * 0.95 + (halo.x + halo.y) * 0.13 * P2) * fade * beat;
    // The sun lies on the ground as a soft streak.
    col += C3.rgb * exp(-abs(p.x) * 5.5) * exp(p.y * 6.0) * 0.30 * P2;
  }
  col += C1.rgb * exp(-abs(p.y) * 42.0) * 0.55 * P2;
  col += (hash(uv * Resolution + frac(Time)) - 0.5) / 180.0;
  return float4(col, 1.0);
}
