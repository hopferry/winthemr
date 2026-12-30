// Genie: pours out of the taskbar like smoke from a lamp.
// @reach 0.1
// @seconds 0.5
// @curve linear
// @target taskbar
float4 move(float2 uv) {
  float gone = 1.0 - saturate(T);
  float2 p = uv;
  float2 goal = Target;
  // Worked out for a goal below the window; upside down for one above it.
  float over = step(goal.y, 0.5);
  p.y = lerp(p.y, 1.0 - p.y, over);
  goal.y = max(lerp(goal.y, 1.0 - goal.y, over), 1.0);
  float bend = smoothstep(0.0, 0.55, gone);
  float pour = smoothstep(0.3, 1.0, gone);
  float neck = bend * smoothstep(0.0, 1.0, saturate(p.y / goal.y));
  float slim = 0.02 + (1.0 - Strength) * 0.12;
  float left = lerp(0.0, goal.x - slim, neck);
  float right = lerp(1.0, goal.x + slim, neck);
  float tall = lerp(1.0, goal.y, bend);
  float2 q = float2((p.x - left) / max(right - left, 0.001), (p.y - pour * goal.y) / tall);
  q.y = lerp(q.y, 1.0 - q.y, over);
  float inside = 1.0 - smoothstep(goal.y - 0.01, goal.y + 0.01, p.y) * step(0.001, gone);
  return Win(q) * inside * saturate((1.0 - gone) * 12.0);
}
