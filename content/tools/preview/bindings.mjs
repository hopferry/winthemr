// The JavaScript twin of crates/theme/src/binding, for pages that show widgets.
// `node bindings.mjs` runs crates/theme/tests/binding-cases.json against it.
// `lookup` is { get(source), now: {y, mo, d, h, mi, s, offset} }; a value is a
// string, number, boolean, or { seconds } for a duration.
const DAYS = ['Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday'];
const MONTHS = ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'];
const pad = (n, width) => String(n).padStart(width, '0');
const utc = (t) => Date.UTC(t.y, t.mo - 1, t.d, t.h, t.mi, t.s) / 1000 - t.offset * 60;
const fromUnix = (seconds, offset) => {
  const d = new Date((seconds + offset * 60) * 1000);
  return { y: d.getUTCFullYear(), mo: d.getUTCMonth() + 1, d: d.getUTCDate(), h: d.getUTCHours(), mi: d.getUTCMinutes(), s: d.getUTCSeconds(), offset };
};
const weekday = (t) => (new Date(Date.UTC(t.y, t.mo - 1, t.d)).getUTCDay() + 6) % 7;
const dayOfYear = (t) => Math.round((Date.UTC(t.y, t.mo - 1, t.d) - Date.UTC(t.y, 0, 1)) / 864e5) + 1;
const yearLength = (t) => Math.round((Date.UTC(t.y + 1, 0, 1) - Date.UTC(t.y, 0, 1)) / 864e5);
const isoWeek = (t) => { // the week belongs to the year of its Thursday
  const thursday = new Date(Date.UTC(t.y, t.mo - 1, t.d + 3 - weekday(t)));
  return 1 + Math.floor((thursday - Date.UTC(thursday.getUTCFullYear(), 0, 1)) / 6048e5);
};
const moon = (t) => { const p = (utc(t) - 947182440) / 86400 / 29.530588853; return p - Math.floor(p); };

function tokens(format) {
  const out = [];
  for (const [text, quoted, run] of format.matchAll(/'([^']*)'?|([a-zA-Z])\2*|[^]/g)) {
    if (quoted !== undefined) out.push({ text: quoted || "'" });
    else if (run) out.push({ field: run, count: text.length });
    else out.push({ text });
  }
  return out;
}
function dateField(t, field, count) {
  const n = { H: t.h, h: ((t.h + 11) % 12) + 1, m: t.mi, s: t.s, d: t.d, M: t.mo, w: isoWeek(t) }[field];
  if (field === 't') return (t.h < 12 ? 'AM' : 'PM').slice(0, count);
  if (field === 'y') return count === 2 ? pad(t.y % 100, 2) : pad(t.y, 4);
  if (count > 2) { const name = field === 'd' ? DAYS[weekday(t)] : MONTHS[t.mo - 1]; return count === 3 ? name.slice(0, 3) : name; }
  return pad(n, count);
}
function duration(seconds, format) {
  const total = Math.floor(Math.max(0, seconds)), parts = tokens(format), has = (u) => parts.some((p) => p.field === u);
  const all = Infinity, wrap = (n, by) => (by === all ? n : n % by);
  return parts.map((p) => {
    if (!p.field) return p.text;
    const n = { d: Math.floor(total / 86400), h: wrap(Math.floor(total / 3600), has('d') ? 24 : all),
      m: wrap(Math.floor(total / 60), has('h') ? 60 : has('d') ? 1440 : all), s: wrap(total, has('m') ? 60 : has('h') ? 3600 : has('d') ? 86400 : all) }[p.field];
    return pad(n, p.count);
  }).join('');
}
function bytes(n) {
  let unit = 0;
  while (n >= 999.5 && unit < 5) { n /= 1024; unit++; }
  return `${n.toFixed(unit > 0 && n < 99.95 ? 1 : 0)} ${['B', 'KB', 'MB', 'GB', 'TB', 'PB'][unit]}`;
}
function show(value, format = '') {
  if (value === undefined || value === null) return '';
  if (typeof value === 'object') return value.y ? tokens(format || 'HH:mm').map((p) => (p.field ? dateField(value, p.field, p.count) : p.text)).join('') : duration(value.seconds, format || 'h:mm:ss');
  if (typeof value === 'boolean') return format.includes('/') ? (value ? format.slice(0, format.indexOf('/')) : format.slice(format.indexOf('/') + 1)) : String(value);
  if (typeof value === 'number') {
    if (format === 'size') return bytes(value);
    if (format === 'rate') return `${bytes(value)}/s`;
    const match = /^(0+)(?:\.(0+))?$/.exec(format);
    if (!match) return value.toFixed(1).replace(/\.0$/, '').replace(/^-0$/, '0');
    const digits = match[2]?.length ?? 0, text = pad(Math.abs(value).toFixed(digits), match[1].length + (digits ? digits + 1 : 0));
    return value < 0 && /[1-9]/.test(text) ? `-${text}` : text;
  }
  if (format === 'upper') return value.toUpperCase();
  if (format === 'lower') return value.toLowerCase();
  const limit = +/^cut(\d+)$/.exec(format)?.[1];
  return limit && [...value].length > limit ? `${[...value].slice(0, limit - 1).join('').trimEnd()}…` : value;
}
function target(text, now) {
  const full = /^\d{4}-/.test(text), today = `${pad(now.y, 4)}-${pad(now.mo, 2)}-${pad(now.d, 2)}`;
  const read = (s) => { const [y, mo, d, h = 0, mi = 0, sec = 0] = s.split(/[-T :]/).map(Number); return { y, mo, d, h, mi, s: sec, offset: now.offset }; };
  if (full) return read(text);
  for (let y = now.y; y < now.y + 9; y++) { const t = read(`${y}-${text}`); if (t.d <= new Date(Date.UTC(y, t.mo, 0)).getUTCDate() && `${y}-${text}` >= today) return t; }
}
function value(source, argument, lookup) {
  if (argument?.startsWith('prop.')) argument = show(lookup.get(argument));
  const now = lookup.now, day = (now.h * 3600 + now.mi * 60 + now.s) / 86400;
  switch (source) {
    case 'time': case 'date': return argument === undefined ? now : fromUnix(utc(now), Math.round(parseFloat(argument) * 60));
    case 'until': case 'since': { const s = utc(target(argument, now)) - utc(now); return { seconds: Math.max(0, source === 'until' ? s : -s) }; }
    case 'greeting': return now.h >= 5 && now.h < 12 ? 'Good morning' : now.h >= 12 && now.h < 18 ? 'Good afternoon' : now.h >= 18 && now.h < 23 ? 'Good evening' : 'Good night';
    case 'minute.percent': return now.s / 0.6;
    case 'hour.percent': return (now.mi * 60 + now.s) / 36;
    case 'day.percent': return day * 100;
    case 'week.percent': return ((weekday(now) + day) / 7) * 100;
    case 'month.percent': return ((now.d - 1 + day) / new Date(Date.UTC(now.y, now.mo, 0)).getUTCDate()) * 100;
    case 'year.percent': return ((dayOfYear(now) - 1 + day) / yearLength(now)) * 100;
    case 'day.ofYear': return dayOfYear(now);
    case 'year.daysLeft': return yearLength(now) - dayOfYear(now);
    case 'moon.percent': return (1 - Math.cos(moon(now) * 2 * Math.PI)) * 50;
    case 'moon.name': return ['New moon', 'Waxing crescent', 'First quarter', 'Waxing gibbous', 'Full moon', 'Waning gibbous', 'Last quarter', 'Waning crescent'][Math.round(moon(now) * 8) % 8];
    case 'moon.icon': return [...'🌑🌒🌓🌔🌕🌖🌗🌘'][Math.round(moon(now) * 8) % 8];
    case 'quote': return lookup.get('quote') ?? 'Small steps still move you.';
    default: return lookup.get(source);
  }
}
function evaluate(inner, lookup) {
  const bar = inner.indexOf('|'), body = bar < 0 ? inner : inner.slice(0, bar), colon = body.indexOf(':');
  let head = (colon < 0 ? body : body.slice(0, colon)).trim();
  const not = head.startsWith('!');
  if (not) head = head.slice(1);
  const [source, argument] = head.split('@').map((s) => s.trim());
  let v = value(source, argument, lookup);
  if (not) v = v === true ? false : ['', '0', 'false'].includes(show(v)) || v === undefined;
  return { v, text: show(v, colon < 0 ? '' : body.slice(colon + 1)) || (bar < 0 ? '' : inner.slice(bar + 1)) };
}
export const render = (template, lookup) => template.replace(/\{\{|\}\}|\{([^{}]*)\}/g, (all, inner) => (inner === undefined ? all[0] : evaluate(inner, lookup).text));
export function number(template, lookup) {
  const lone = /^\{([^{}]*)\}$/.exec(template);
  if (lone) { const { v } = evaluate(lone[1], lookup); if (typeof v === 'number') return v; if (typeof v === 'boolean') return v ? 100 : 0; if (v?.seconds !== undefined) return v.seconds; }
  const n = parseFloat(render(template, lookup));
  return Number.isFinite(n) ? n : null;
}
export const isOn = (template, lookup) => !['', '0', 'false'].includes(render(template, lookup).trim());

if (globalThis.process?.argv[1]?.endsWith('bindings.mjs')) {
  const { readFileSync } = await import('node:fs');
  const values = { 'cpu.percent': 7.26, 'weather.temp': -0.4, 'ram.used': 9.5 * 1024 ** 3, 'net.down': 1536, 'media.title': 'A Very Long Song Name', 'media.playing': true, 'media.position': { seconds: 4505 },
    uptime: { seconds: 93784 }, 'prop.city': 'Oslo', 'prop.zone': 9, 'prop.day': '2027-01-01', 'media.artist': '', 'battery.charging': false };
  const lookup = { get: (s) => values[s], now: { y: 2026, mo: 12, d: 27, h: 15, mi: 4, s: 5, offset: 60 } };
  const bad = JSON.parse(readFileSync(new URL('../../../crates/theme/tests/binding-cases.json', import.meta.url), 'utf8')).filter((c) => render(c.template, lookup) !== c.shows);
  bad.forEach((c) => console.error(`${c.template}: ${render(c.template, lookup)} instead of ${c.shows}`));
  console.log(bad.length ? 'Binding cases failed' : 'Binding cases passed');
  process.exitCode = bad.length ? 1 : 0;
}
