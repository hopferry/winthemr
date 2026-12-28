// Realistic made-up readings, so previews look alive without watching the PC.
import { Clock, bool, duration, num, text, type Lookup, type Value } from './bindings';
import { hash, noise } from './rand';

const GB = 1024 ** 3, MB = 1024 ** 2;
const SONG = { title: 'Paper Lanterns', artist: 'Low Tide Radio', album: 'Night Swimming', length: 214 };
const WEEK = [['Sunny', '☀️', 21, 12, 5], ['Partly cloudy', '⛅', 19, 11, 15], ['Rain', '🌧️', 16, 10, 80], ['Cloudy', '☁️', 17, 9, 30], ['Sunny', '☀️', 22, 13, 0]] as const;

export interface DataSource {
  /** Live values at a moment in preview time (seconds). */
  at(time: number, props: Record<string, unknown>): Lookup;
  /** 0..1 */
  loudness(time: number): number;
  /** One bar of the music spectrum, 0..1. */
  band(i: number, count: number, time: number): number;
}

const wave = (t: number, seed: number, mid: number, swing: number, speed = 0.12) =>
  Math.max(1, Math.min(99, mid + (noise(t * speed, seed) * 0.7 + noise(t * speed * 3.1, seed + 7) * 0.3) * swing));

export class SampleData implements DataSource {
  /** `fixedNow` freezes the clock, for screenshots that must not change. */
  constructor(private fixedNow?: Date) {}

  private clock(time: number) {
    return this.fixedNow ? Clock.from(new Date(this.fixedNow.getTime() + time * 1000)) : Clock.from(new Date());
  }

  at(time: number, props: Record<string, unknown>): Lookup {
    const t = Math.floor(time);
    return { now: () => this.clock(time), get: (s) => (s.startsWith('prop.') ? prop(props[s.slice(5)]) : this.read(s, t)) };
  }

  private read(s: string, t: number): Value | null {
    const disk = /^disk\.([a-z])\.(\w+)$/i.exec(s);
    if (disk) s = `disk.${disk[2]}`;
    const day = /^weather\.day(\d)\.(\w+)$/.exec(s);
    if (day) {
      const KINDS: Record<string, string> = { Sunny: 'clear', Rain: 'rain', Cloudy: 'cloudy' };
      const [w, icon, hi, lo, rain] = WEEK[Number(day[1]) - 1];
      const now = this.clock(0);
      return { high: num(hi), low: num(lo), rain: num(rain), icon: text(icon), kind: text(KINDS[w] ?? 'partly'), text: text(w), date: { kind: 'time', v: new Clock(now.unix + Number(day[1]) * 86400, now.offset) } as Value }[day[2]] ?? null;
    }
    const song = (t + 71) % SONG.length;
    const ram = wave(t, 2, 52, 10, 0.03);
    switch (s) {
      case 'cpu.percent': return num(wave(t, 1, 34, 42, 0.22));
      case 'cpu.ghz': return num(3.2 + wave(t, 1, 34, 42, 0.22) / 70);
      case 'cpu.temp': return num(wave(t, 5, 56, 12, 0.05));
      case 'ram.percent': return num(ram);
      case 'ram.used': return num((ram / 100) * 32 * GB);
      case 'ram.free': return num((1 - ram / 100) * 32 * GB);
      case 'ram.total': return num(32 * GB);
      case 'gpu.percent': return num(wave(t, 3, 41, 40, 0.16));
      case 'gpu.memory': return num(5.4 * GB);
      case 'gpu.temp': return num(wave(t, 6, 61, 9, 0.05));
      case 'disk.percent': return num(63);
      case 'disk.used': return num(645 * GB);
      case 'disk.free': return num(379 * GB);
      case 'disk.total': return num(1024 * GB);
      case 'disk.read': return num((hash(t, 8) ** 3) * 240 * MB);
      case 'disk.write': return num((hash(t, 9) ** 3) * 90 * MB);
      case 'net.down': return num((wave(t, 10, 40, 60, 0.4) / 100) * 38 * MB);
      case 'net.up': return num((wave(t, 11, 30, 50, 0.4) / 100) * 6 * MB);
      case 'net.name': return text('Home Wi-Fi');
      case 'net.online': case 'battery.present': case 'media.present': case 'media.playing': return bool(true);
      case 'battery.percent': return num(82);
      case 'battery.charging': case 'muted': return bool(false);
      case 'battery.left': return duration(4 * 3600 + 20 * 60);
      case 'media.title': return text(SONG.title);
      case 'media.artist': return text(SONG.artist);
      case 'media.album': return text(SONG.album);
      case 'media.app': return text('Music');
      case 'media.position': return duration(song);
      case 'media.length': return duration(SONG.length);
      case 'media.percent': return num((song / SONG.length) * 100);
      case 'media.art': return text('');
      case 'weather.temp': return num(18);
      case 'weather.feels': return num(17);
      case 'weather.high': return num(21);
      case 'weather.low': return num(12);
      case 'weather.humidity': return num(58);
      case 'weather.wind': return num(14);
      case 'weather.rain': return num(20);
      case 'weather.text': return text('Partly cloudy');
      case 'weather.icon': return text('⛅');
      case 'weather.kind': return text('partly');
      case 'weather.city': return text('Lisbon');
      case 'volume': return num(46);
      case 'audio.level': return num(this.loudness(t) * 100);
      case 'uptime': return duration(3 * 3600 + 1260 + t);
      case 'user': return text('Sam');
      case 'pc': return text('STUDIO-PC');
    }
    return null;
  }

  loudness(time: number) {
    const beat = 1 - ((time * 1.9) % 1);
    return Math.min(1, 0.28 + beat ** 3 * 0.5 + (noise(time * 0.7, 40) + 1) * 0.12);
  }

  band(i: number, count: number, time: number) {
    const x = i / Math.max(1, count - 1);
    const beat = (1 - ((time * 1.9) % 1)) ** 3;
    const shape = 0.85 - 0.55 * x + 0.12 * Math.sin(x * 9);
    return Math.max(0.04, Math.min(1, shape * (0.35 + 0.35 * (noise(time * 5, i * 13) + 1) * 0.8 + beat * 0.5 * (1 - x))));
  }
}

function prop(v: unknown): Value | null {
  if (typeof v === 'number') return num(v);
  if (typeof v === 'boolean') return bool(v);
  return typeof v === 'string' ? text(v) : null;
}
