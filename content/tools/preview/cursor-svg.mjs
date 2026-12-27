// Draws a cursor set as SVG, the same way crates/theme/src/cursor.rs does.
const ROLES = ['Arrow', 'Hand', 'IBeam', 'Wait', 'AppStarting', 'Cross', 'SizeNS', 'SizeWE', 'SizeNWSE', 'SizeNESW', 'SizeAll', 'No', 'Help', 'UpArrow', 'NWPen'];
export { ROLES };

export function cursorSvg(set, role, size, time = 0, inks = {}) {
  const art = set.roles[role];
  const ink = (name) => (name ? inks[name] ?? set[name] ?? name : 'none');
  const shapes = art.shapes.map((s) => {
    const [ox, oy] = s.origin ?? s.circle?.slice(0, 2) ?? [16, 16];
    let [angle, scale, shift, opacity] = [s.rotate ?? 0, 1, [0, 0], s.opacity ?? 1];
    if (s.animate) {
      const m = s.animate, t = (time + (m.phase ?? 0)) % 1, swing = 0.5 - 0.5 * Math.cos(t * 2 * Math.PI);
      angle += (m.spin ?? 0) * t;
      scale += ((m.scale ?? 1) - 1) * swing;
      shift = (m.shift ?? [0, 0]).map((n) => n * swing);
      opacity += ((m.opacity ?? opacity) - opacity) * swing;
    }
    const look = `fill="${ink(s.fill)}" stroke="${ink(s.stroke)}" stroke-width="${s.width ?? 0}" opacity="${opacity}" stroke-linecap="round" stroke-linejoin="round"`
      + ` transform="translate(${shift}) translate(${ox} ${oy}) rotate(${angle}) scale(${scale}) translate(${-ox} ${-oy})"`;
    return s.circle ? `<circle cx="${s.circle[0]}" cy="${s.circle[1]}" r="${s.circle[2]}" ${look}/>` : `<path d="${s.d}" ${look}/>`;
  });
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${size}" height="${size}" viewBox="0 0 32 32"><g transform="rotate(${art.rotate ?? 0} 16 16)">${shapes.join('')}</g></svg>`;
}
