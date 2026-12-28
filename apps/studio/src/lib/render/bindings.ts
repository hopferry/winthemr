// Widget bindings, as in docs/BINDINGS.md. A port of crates/theme/src/binding:
// same syntax, same formats. `tests/unit/bindings.test.ts` compares the source
// list with the Rust one so the two cannot drift apart unnoticed.
import quotesText from '../../../../../crates/theme/src/binding/quotes.txt?raw';

export type Kind = 'Text' | 'Number' | 'Bytes' | 'Bool' | 'Time' | 'Duration' | 'Any';
export type Value =
  | { kind: 'text'; v: string } | { kind: 'number'; v: number } | { kind: 'bool'; v: boolean }
  | { kind: 'duration'; v: number } | { kind: 'time'; v: Clock };
export interface Lookup { get(source: string): Value | null; now(): Clock }

export const text = (v: string): Value => ({ kind: 'text', v });
export const num = (v: number): Value => ({ kind: 'number', v });
export const bool = (v: boolean): Value => ({ kind: 'bool', v });
export const duration = (v: number): Value => ({ kind: 'duration', v });

/** Name, kind and what the picker says about it. */
export const SOURCES: { name: string; kind: Kind; group: string; label: string }[] = (
  [
    ['Clock', 'time', 'Time', 'Time'], ['Clock', 'date', 'Time', 'Date'], ['Clock', 'greeting', 'Text', 'Greeting'],
    ['Clock', 'minute.percent', 'Number', 'Minute gone'], ['Clock', 'hour.percent', 'Number', 'Hour gone'], ['Clock', 'day.percent', 'Number', 'Day gone'],
    ['Clock', 'week.percent', 'Number', 'Week gone'], ['Clock', 'month.percent', 'Number', 'Month gone'], ['Clock', 'year.percent', 'Number', 'Year gone'],
    ['Clock', 'day.ofYear', 'Number', 'Day of the year'], ['Clock', 'year.daysLeft', 'Number', 'Days left this year'],
    ['Clock', 'until', 'Duration', 'Countdown'], ['Clock', 'since', 'Duration', 'Time since'],
    ['Sky', 'moon.percent', 'Number', 'Moon lit'], ['Sky', 'moon.phase', 'Number', 'Moon cycle'], ['Sky', 'moon.name', 'Text', 'Moon phase'], ['Sky', 'moon.icon', 'Text', 'Moon picture'], ['Fun', 'quote', 'Text', 'Quote of the day'],
    ['Processor', 'cpu.percent', 'Number', 'CPU use'], ['Processor', 'cpu.ghz', 'Number', 'CPU speed'], ['Processor', 'cpu.temp', 'Number', 'CPU heat'],
    ['Memory', 'ram.percent', 'Number', 'Memory use'], ['Memory', 'ram.used', 'Bytes', 'Memory used'], ['Memory', 'ram.free', 'Bytes', 'Memory free'], ['Memory', 'ram.total', 'Bytes', 'Memory size'],
    ['Graphics', 'gpu.percent', 'Number', 'GPU use'], ['Graphics', 'gpu.memory', 'Bytes', 'GPU memory'], ['Graphics', 'gpu.temp', 'Number', 'GPU heat'],
    ['Disk', 'disk.percent', 'Number', 'Disk full'], ['Disk', 'disk.used', 'Bytes', 'Disk used'], ['Disk', 'disk.free', 'Bytes', 'Disk free'], ['Disk', 'disk.total', 'Bytes', 'Disk size'],
    ['Disk', 'disk.read', 'Bytes', 'Disk reading'], ['Disk', 'disk.write', 'Bytes', 'Disk writing'],
    ['Network', 'net.down', 'Bytes', 'Download'], ['Network', 'net.up', 'Bytes', 'Upload'], ['Network', 'net.name', 'Text', 'Network name'], ['Network', 'net.online', 'Bool', 'Online'],
    ['Battery', 'battery.percent', 'Number', 'Battery level'], ['Battery', 'battery.charging', 'Bool', 'Charging'], ['Battery', 'battery.present', 'Bool', 'Has a battery'], ['Battery', 'battery.left', 'Duration', 'Battery time left'],
    ['Music', 'media.title', 'Text', 'Song'], ['Music', 'media.artist', 'Text', 'Artist'], ['Music', 'media.album', 'Text', 'Album'], ['Music', 'media.app', 'Text', 'Player app'],
    ['Music', 'media.present', 'Bool', 'Has a player'], ['Music', 'media.playing', 'Bool', 'Playing'], ['Music', 'media.position', 'Duration', 'Song position'], ['Music', 'media.length', 'Duration', 'Song length'],
    ['Music', 'media.percent', 'Number', 'Song progress'], ['Music', 'media.art', 'Text', 'Album art'],
    ['Sky', 'weather.temp', 'Number', 'Temperature'], ['Sky', 'weather.feels', 'Number', 'Feels like'], ['Sky', 'weather.high', 'Number', 'Today’s high'], ['Sky', 'weather.low', 'Number', 'Today’s low'],
    ['Sky', 'weather.humidity', 'Number', 'Humidity'], ['Sky', 'weather.wind', 'Number', 'Wind'], ['Sky', 'weather.rain', 'Number', 'Chance of rain'], ['Sky', 'weather.text', 'Text', 'Weather'], ['Sky', 'weather.icon', 'Text', 'Weather picture'], ['Sky', 'weather.kind', 'Text', 'Weather in one word'], ['Sky', 'weather.city', 'Text', 'City'],
    ['Sound', 'volume', 'Number', 'Volume'], ['Sound', 'muted', 'Bool', 'Muted'], ['Sound', 'audio.level', 'Number', 'Loudness'],
    ['This PC', 'uptime', 'Duration', 'Time since start'], ['This PC', 'user', 'Text', 'Your name'], ['This PC', 'pc', 'Text', 'PC name'],
  ] as [string, string, Kind, string][]
).map(([group, name, kind, label]) => ({ group, name, kind, label }));

const byName = new Map(SOURCES.map((s) => [s.name, s.kind]));

export function kindOf(source: string): Kind | null {
  const hit = byName.get(source);
  if (hit) return hit;
  let m;
  if (/^(prop|state)\.[\p{L}\p{N}_-]+$/u.test(source)) return 'Any';
  if ((m = /^disk\.[a-z]\.(percent|used|free|total)$/i.exec(source))) return byName.get(`disk.${m[1]}`)!;
  if ((m = /^weather\.day[1-5]\.(high|low|rain|icon|kind|text|date)$/.exec(source))) return { high: 'Number', low: 'Number', rain: 'Number', icon: 'Text', kind: 'Text', text: 'Text', date: 'Time' }[m[1]] as Kind;
  return null;
}

// -------------------------------------------------------------------- clock

const DAY = 86_400;
const mod = (a: number, b: number) => ((a % b) + b) % b;

/** Wall-clock time plus minutes east of UTC. */
export class Clock {
  readonly year: number; readonly month: number; readonly day: number;
  readonly hour: number; readonly minute: number; readonly second: number;
  constructor(readonly unix: number, readonly offset: number) {
    const d = new Date((unix + offset * 60) * 1000);
    this.year = d.getUTCFullYear(); this.month = d.getUTCMonth() + 1; this.day = d.getUTCDate();
    this.hour = d.getUTCHours(); this.minute = d.getUTCMinutes(); this.second = d.getUTCSeconds();
  }
  static from(d: Date) { return new Clock(Math.floor(d.getTime() / 1000), -d.getTimezoneOffset()); }
  static parse(s: string, offset: number): Clock | null {
    const m = /^(\d{1,4})-(\d{1,2})-(\d{1,2})(?:[T ](\d{1,2}):(\d{1,2})(?::(\d{1,2}))?)?$/.exec(s.trim());
    if (!m) return null;
    const [y, mo, d, h, mi, se] = m.slice(1).map((x) => Number(x ?? 0));
    if (y < 1 || mo < 1 || mo > 12 || d < 1 || d > Clock.daysInMonth(y, mo) || h > 23 || mi > 59 || se > 59) return null;
    const date = new Date(0);
    date.setUTCFullYear(y, mo - 1, d);
    return new Clock(date.getTime() / 1000 + h * 3600 + mi * 60 + se - offset * 60, offset);
  }
  static daysInMonth(y: number, m: number) { return new Date(Date.UTC(2000 + (y % 400), m, 0)).getUTCDate(); }
  get secondOfDay() { return this.hour * 3600 + this.minute * 60 + this.second; }
  private get days() { return Math.floor((this.unix + this.offset * 60) / DAY); }
  /** 0 = Monday. */
  get weekday() { return mod(this.days + 3, 7); }
  private newYear(y: number) { return Date.UTC(y, 0, 1) / 1000 / DAY; }
  get dayOfYear() { return this.days - this.newYear(this.year) + 1; }
  get daysInYear() { return this.newYear(this.year + 1) - this.newYear(this.year); }
  get isoWeek() {
    const thursday = this.days - this.weekday + 3;
    const y = new Date(thursday * DAY * 1000).getUTCFullYear();
    return Math.floor((thursday - this.newYear(y)) / 7) + 1;
  }
  get moon() { return mod((this.unix - 947_182_440) / DAY / 29.530588853, 1); }
}

const DAYS = ['Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday'];
const MONTHS = ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'];

// ------------------------------------------------------------------- format

type Token = { field: string; n: number } | { text: string };
function tokens(format: string): Token[] {
  const out: Token[] = [];
  for (const m of format.matchAll(/'([^']*)'?|([a-zA-Z])\2*|[\s\S]/g)) {
    if (m[0][0] === "'") out.push({ text: m[1] || "'" });
    else if (m[2]) out.push({ field: m[2], n: m[0].length });
    else out.push({ text: m[0] });
  }
  return out;
}

function dateField(t: Clock, f: string, n: number): string | null {
  const two = (v: number) => (n === 1 ? String(v) : String(v).padStart(2, '0'));
  switch (f + (n > 2 ? n : '')) {
    case 'H': return two(t.hour);
    case 'h': return two(((t.hour + 11) % 12) + 1);
    case 'm': return two(t.minute);
    case 's': return two(t.second);
    case 't': return (t.hour >= 12 ? 'PM' : 'AM').slice(0, n);
    case 'd': return two(t.day);
    case 'd3': return DAYS[t.weekday].slice(0, 3);
    case 'd4': return DAYS[t.weekday];
    case 'M': return two(t.month);
    case 'M3': return MONTHS[t.month - 1].slice(0, 3);
    case 'M4': return MONTHS[t.month - 1];
    case 'y': return n === 2 ? String(mod(t.year, 100)).padStart(2, '0') : null;
    case 'y4': return String(t.year).padStart(4, '0');
    case 'w': return two(t.isoWeek);
  }
  return null;
}

function showDuration(seconds: number, format: string): string {
  const total = Math.floor(Math.max(0, seconds));
  const parts = tokens(format);
  const has = (u: string) => parts.some((p) => 'field' in p && p.field === u);
  const [d, h, m] = [has('d'), has('h'), has('m')];
  return parts.map((p) => {
    if ('text' in p) return p.text;
    const v = p.field === 'd' ? Math.floor(total / DAY)
      : p.field === 'h' ? Math.floor(total / 3600) % (d ? 24 : Infinity)
        : p.field === 'm' ? Math.floor(total / 60) % (h ? 60 : d ? 1440 : Infinity)
          : total % (m ? 60 : h ? 3600 : d ? DAY : Infinity);
    return String(v).padStart(p.n, '0');
  }).join('');
}

function showBytes(n: number): string {
  n = Math.max(0, n);
  let unit = 0;
  while (n >= 999.5 && unit < 5) { n /= 1024; unit++; }
  return `${n.toFixed(unit > 0 && n < 99.95 ? 1 : 0)} ${['B', 'KB', 'MB', 'GB', 'TB', 'PB'][unit]}`;
}

function showNumber(n: number, format: string): string | null {
  const m = /^(0{1,6})(?:\.(0{0,6}))?$/.exec(format);
  if (!m) return null;
  const digits = m[2]?.length ?? 0;
  const s = Math.abs(n).toFixed(digits).padStart(m[1].length + (digits ? digits + 1 : 0), '0');
  return n < 0 && /[1-9]/.test(s) ? `-${s}` : s;
}

function showText(v: string, format: string): string | null {
  if (format === 'upper') return v.toUpperCase();
  if (format === 'lower') return v.toLowerCase();
  const limit = Number(/^cut(\d{1,3})$/.exec(format)?.[1]);
  if (!limit) return null;
  const chars = [...v];
  return chars.length <= limit ? v : `${chars.slice(0, limit - 1).join('').trimEnd()}…`;
}

function fits(kind: Kind, format: string): boolean {
  switch (kind) {
    case 'Text': return showText('', format) !== null;
    case 'Number': return showNumber(0, format) !== null;
    case 'Bytes': return format === 'size' || format === 'rate' || showNumber(0, format) !== null;
    case 'Bool': return format.includes('/');
    case 'Time': { const t = new Clock(0, 0); return tokens(format).every((p) => 'text' in p || dateField(t, p.field, p.n) !== null); }
    case 'Duration': return tokens(format).every((p) => 'text' in p || ('dhms'.includes(p.field) && p.n <= 2));
    case 'Any': return true;
  }
}

export function show(value: Value, format = ''): string {
  switch (value.kind) {
    case 'text': return showText(value.v, format) ?? value.v;
    case 'number': {
      if (!Number.isFinite(value.v)) return '';
      if (format === 'size') return showBytes(value.v);
      if (format === 'rate') return `${showBytes(value.v)}/s`;
      const s = showNumber(value.v, format);
      if (s !== null) return s;
      const short = value.v.toFixed(1).replace(/\.0$/, '');
      return short === '-0' ? '0' : short;
    }
    case 'bool': {
      const at = format.indexOf('/');
      return at < 0 ? String(value.v) : value.v ? format.slice(0, at) : format.slice(at + 1);
    }
    case 'time': return tokens(format || 'HH:mm').map((p) => ('text' in p ? p.text : dateField(value.v, p.field, p.n) ?? p.field.repeat(p.n))).join('');
    case 'duration': return showDuration(value.v, format || 'h:mm:ss');
  }
}

// ----------------------------------------------------------------- template

export interface Binding { negated: boolean; source: string; argument?: string; format?: string; fallback?: string }
type Part = string | Binding;

const cut = (s: string, at: string): [string, string | undefined] => {
  const i = s.indexOf(at);
  return i < 0 ? [s, undefined] : [s.slice(0, i), s.slice(i + at.length)];
};

function offsetMinutes(s: string): number | null {
  const m = /^([+-]?)(?:(\d+):(\d+)|(\d+(?:\.\d*)?))$/.exec(s);
  if (!m || (m[3] && Number(m[3]) > 59)) return null;
  const min = m[2] ? Number(m[2]) * 60 + Number(m[3]) : Math.round(Number(m[4]) * 60);
  return min > 14 * 60 ? null : m[1] === '-' ? -min : min;
}

function target(s: string, offset: number, today: string): Clock | null {
  const exact = Clock.parse(s, offset);
  if (exact || s.split('-').length !== 2) return exact;
  const year = Number(today.slice(0, 4));
  const pad = (n: number, w: number) => String(n).padStart(w, '0');
  for (let y = year; y < year + 9; y++) {
    const d = Clock.parse(`${pad(y, 4)}-${s}`, offset);
    if (d && `${pad(d.year, 4)}-${pad(d.month, 2)}-${pad(d.day, 2)}` >= today) return d;
  }
  return Clock.parse(`2000-${s}`, offset);
}

function parseBinding(inner: string): Binding | string {
  let body: string, format, fallback, source: string, argument;
  [body, fallback] = cut(inner, '|');
  [body, format] = cut(body, ':');
  body = body.trim();
  const negated = body.startsWith('!');
  [source, argument] = cut(negated ? body.slice(1) : body, '@');
  source = source.trim(); argument = argument?.trim(); format ||= undefined;
  if (!source) return 'Empty braces';
  const kind = kindOf(source);
  if (!kind) return `"${source}" is not something widgets can show`;
  if (argument !== undefined) {
    const prop = argument.startsWith('prop.') && kindOf(argument) !== null;
    const ok = source === 'time' || source === 'date' ? prop || offsetMinutes(argument) !== null
      : (source === 'until' || source === 'since') && (prop || target(argument, 0, '9999-12-31') !== null);
    if (!ok) return `"${source}@${argument}" is not something widgets can show`;
  }
  if (format && !fits(kind, format)) return `"${format}" is not a way to format this value`;
  return { negated, source, argument, format, fallback };
}

/** Returns the parts, or a sentence saying what is wrong. */
export function parse(input: string): Part[] | string {
  const parts: Part[] = [];
  let plain = '';
  for (let i = 0; i < input.length; i++) {
    const c = input[i];
    if (c !== '{' && c !== '}') { plain += c; continue; }
    if (input[i + 1] === c) { plain += c; i++; continue; }
    if (c === '}') return 'There is a } without a { before it';
    const end = input.indexOf('}', i + 1);
    if (end < 0 || input.slice(i + 1, end).includes('{')) return 'A { is missing its closing }';
    if (plain) { parts.push(plain); plain = ''; }
    const b = parseBinding(input.slice(i + 1, end));
    if (typeof b === 'string') return b;
    parts.push(b);
    i = end;
  }
  if (plain) parts.push(plain);
  return parts;
}

export const bindingError = (input: string): string | null => {
  const p = parse(input);
  return typeof p === 'string' ? p : null;
};

const cache = new Map<string, Part[]>();
function parsed(input: string): Part[] {
  let p = cache.get(input);
  if (!p) {
    const r = parse(input);
    p = typeof r === 'string' ? [input] : r;
    if (cache.size > 2000) cache.clear();
    cache.set(input, p);
  }
  return p;
}

const quotes = quotesText.split('\n').filter(Boolean);
const MOON = [['New moon', '🌑'], ['Waxing crescent', '🌒'], ['First quarter', '🌓'], ['Waxing gibbous', '🌔'], ['Full moon', '🌕'], ['Waning gibbous', '🌖'], ['Last quarter', '🌗'], ['Waning crescent', '🌘']];

function valueOf(source: string, arg: string | undefined, look: Lookup): Value | null {
  if (arg?.startsWith('prop.')) { const v = look.get(arg); arg = v ? show(v) : ''; }
  const now = look.now();
  const day = now.secondOfDay / DAY;
  switch (source) {
    case 'time': case 'date': {
      if (arg === undefined) return { kind: 'time', v: now };
      const o = offsetMinutes(arg);
      return o === null ? null : { kind: 'time', v: new Clock(now.unix, o) };
    }
    case 'until': case 'since': {
      const t = arg !== undefined && target(arg, now.offset, show({ kind: 'time', v: now }, 'yyyy-MM-dd'));
      return t ? duration(Math.max(0, (t.unix - now.unix) * (source === 'until' ? 1 : -1))) : null;
    }
    case 'greeting': return text(now.hour >= 5 && now.hour < 12 ? 'Good morning' : now.hour >= 12 && now.hour < 18 ? 'Good afternoon' : now.hour >= 18 && now.hour < 23 ? 'Good evening' : 'Good night');
    case 'minute.percent': return num((now.second / 60) * 100);
    case 'hour.percent': return num(((now.minute * 60 + now.second) / 3600) * 100);
    case 'day.percent': return num(day * 100);
    case 'week.percent': return num(((now.weekday + day) / 7) * 100);
    case 'month.percent': return num(((now.day - 1 + day) / Clock.daysInMonth(now.year, now.month)) * 100);
    case 'year.percent': return num(((now.dayOfYear - 1 + day) / now.daysInYear) * 100);
    case 'day.ofYear': return num(now.dayOfYear);
    case 'year.daysLeft': return num(now.daysInYear - now.dayOfYear);
    case 'moon.percent': return num((1 - Math.cos(now.moon * Math.PI * 2)) * 50);
    case 'moon.phase': return num(now.moon * 100);
    case 'moon.name': return text(MOON[Math.round(now.moon * 8) % 8][0]);
    case 'moon.icon': return text(MOON[Math.round(now.moon * 8) % 8][1]);
    case 'quote': return text(quotes[(now.dayOfYear + now.year) % quotes.length]);
  }
  return look.get(source);
}

function evaluate(b: Binding, look: Lookup): Value | null {
  const v = valueOf(b.source, b.argument, look);
  if (!b.negated) return v;
  return bool(v === null || (v.kind === 'bool' ? !v.v : ['', '0', 'false'].includes(show(v))));
}

export const render = (input: string, look: Lookup): string => parsed(input).map((p) => {
  if (typeof p === 'string') return p;
  const v = evaluate(p, look);
  return (v ? show(v, p.format) : '') || p.fallback || '';
}).join('');

export function number(input: string, look: Lookup): number | null {
  const parts = parsed(input);
  if (parts.length === 1 && typeof parts[0] !== 'string') {
    const v = evaluate(parts[0], look);
    if (v?.kind === 'number' || v?.kind === 'duration') return Number.isFinite(v.v) ? v.v : null;
    if (v?.kind === 'bool') return v.v ? 100 : 0;
  }
  const s = render(input, look).trim().replace(/%+$/, '');
  const n = s === '' ? NaN : Number(s);
  return Number.isFinite(n) ? n : null;
}

export const isOn = (input: string, look: Lookup): boolean => !['', '0', 'false'].includes(render(input, look).trim());

/** Seconds between changes that matter for drawing: 1, 60, or 0 for "never". */
export function refreshEvery(input: string): number {
  let every = 0;
  for (const p of parsed(input)) {
    if (typeof p === 'string' || /^(prop|state)\./.test(p.source)) continue;
    const slow = (p.source === 'time' || p.source === 'date') && !(p.format ?? 'HH:mm').includes('s');
    every = every === 1 || !slow ? 1 : 60;
  }
  return every;
}
