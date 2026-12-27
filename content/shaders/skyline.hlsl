// Skyline: a sleepy city in the rain.
// C0 night, C1 city glow, C2 windows, C3 second windows
// @param speed 1.0 0.0 2.0
// @param rain 0.6 0.0 1.0
// @param lights 0.45 0.0 1.0

float hash(float2 p) { return frac(sin(dot(p, float2(127.1, 311.7))) * 43758.5453); }
float noise(float2 p) {
  float2 i = floor(p), f = frac(p);
  f = f * f * (3.0 - 2.0 * f);
  return lerp(lerp(hash(i), hash(i + float2(1.0, 0.0)), f.x), lerp(hash(i + float2(0.0, 1.0)), hash(i + float2(1.0, 1.0)), f.x), f.y);
}

float4 main(float2 uv : TEXCOORD0) : SV_Target {
  float aspect = Resolution.x / Resolution.y;
  float2 p = float2(uv.x * aspect, 1.0 - uv.y);
  float cloud = noise(p * 2.4 + float2(Time * 0.012, 0.0)) * 0.6 + noise(p * 5.5 - float2(Time * 0.01, 3.0)) * 0.4;
  float3 col = lerp(C1.rgb, C0.rgb, smoothstep(0.10, 0.85, p.y + (cloud - 0.5) * 0.28));
  float moon = length(p - float2(aspect * 0.80, 0.80));
  col += lerp(C2.rgb, float3(1.0, 1.0, 1.0), 0.6) * (smoothstep(0.052, 0.050, moon) * 0.85 + exp(-moon * 9.0) * 0.22) * (1.0 - cloud * 0.5);

  for (int i = 0; i < 4; i++) {
    float k = float(i);
    float near = k / 3.0;
    float x = p.x + (Mouse.x - 0.5) * 0.035 * near + k * 3.3;
    float width = 0.085 + 0.045 * k;
    float id = floor(x / width), fx = frac(x / width);
    float tall = 0.60 - near * 0.30 + (hash(float2(id, k)) - 0.42) * (0.34 - near * 0.10);
    float step2 = step(0.22, fx) * step(fx, 0.78) * 0.045 * step(0.5, hash(float2(id, k + 9.0)));
    float mast = step(abs(fx - 0.5), 0.0035 / width * 0.6) * 0.06 * step(0.72, hash(float2(id, k + 19.0)));
    float top = tall + step2 + mast;
    if (p.y < top) {
      float3 wall = lerp(lerp(C0.rgb, C1.rgb, 0.46), C0.rgb * 0.42, near);
      wall = lerp(wall, C1.rgb, 0.24 * (1.0 - near) * smoothstep(0.35, 0.0, p.y));
      float2 w = float2(fx * width, p.y) / float2(0.0125 + near * 0.007, 0.0190 + near * 0.010);
      float2 cell = floor(w) + float2(id * 31.0, k * 57.0);
      float2 f = frac(w);
      float pane = step(0.26, f.x) * step(f.x, 0.76) * step(0.28, f.y) * step(f.y, 0.74);
      float border = step(0.09, fx) * step(fx, 0.91) * step(p.y, tall - 0.015);
      float seed = hash(cell);
      float on = step(1.0 - P2 * 0.62, seed);
      // A few windows switch during the night.
      on *= step(0.10, frac(hash(cell + 3.0) + Time * 0.004));
      float3 lamp = lerp(C2.rgb, C3.rgb, step(0.70, hash(cell + 7.0)));
      col = lerp(wall, lamp, pane * border * on * (0.42 + 0.58 * near) * (0.55 + 0.45 * hash(cell + 5.0)));
    }
  }
  float t = Time * P0;
  for (int j = 0; j < 3; j++) {
    float k = float(j);
    float2 r = float2(p.x + p.y * 0.10, p.y) * float2(70.0 - k * 18.0, 2.2 - k * 0.45);
    r.y += t * (3.4 + k * 1.3) + hash(float2(floor(r.x), k)) * 17.0;
    float2 f = frac(r);
    float drop = step(0.80, hash(floor(r) + k * 7.0)) * smoothstep(0.10, 0.0, abs(f.x - 0.5)) * smoothstep(0.0, 0.10, f.y) * smoothstep(0.34, 0.10, f.y);
    col += lerp(C1.rgb, float3(1.0, 1.0, 1.0), 0.5) * drop * 0.20 * P1;
  }
  col += (hash(uv * Resolution + frac(Time)) - 0.5) / 170.0;
  return float4(col, 1.0);
}
