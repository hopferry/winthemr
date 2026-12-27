// Synthesises the built-in sound packs: node content/tools/sounds.mjs
// Every sound is made here from sine waves, noise and simple filters.
import { mkdirSync, writeFileSync } from 'node:fs';

const RATE = 22050;
const OUT = new URL('../sounds/', import.meta.url);
const TAU = Math.PI * 2;
const note = (name) => {
  const [, letter, sharp, octave] = /^([A-G])(#?)(\d)$/.exec(name);
  return 440 * 2 ** (({ C: -9, D: -7, E: -5, F: -4, G: -2, A: 0, B: 2 }[letter] + (sharp ? 1 : 0)) / 12 + (octave - 4));
};
let seed = 1;
const noise = () => ((seed = (seed * 48271) % 2147483647) / 2147483647) * 2 - 1;

// ---- instruments: (frequency, seconds since the note began) -> sample --------
const soft = (f, t) => Math.min(1, t * 90) * Math.exp(-t * 7) * (Math.sin(TAU * f * t) + 0.22 * Math.sin(TAU * f * 2 * t) * Math.exp(-t * 9));
const glass = (f, t) => Math.min(1, t * 700) * (Math.exp(-t * 6) * Math.sin(TAU * f * t) + 0.45 * Math.exp(-t * 10) * Math.sin(TAU * f * 2.76 * t) + 0.22 * Math.exp(-t * 17) * Math.sin(TAU * f * 5.4 * t));
const wood = (f, t) => Math.exp(-t * 26) * Math.sin(TAU * f * (1 + 0.5 * Math.exp(-t * 160)) * t) + 0.35 * Math.exp(-t * 48) * Math.sin(TAU * f * 3.93 * t) + 0.12 * Math.exp(-t * 260) * noise();
const retro = (f, t) => {
  const wave = (f * t) % 1 < 0.25 ? 1 : -0.6;
  return 0.42 * wave * Math.max(0, 1 - t * 7) * Math.min(1, t * 900);
};
const lowRetro = (f, t) => 0.55 * (Math.abs(((f * t) % 1) * 4 - 2) - 1) * Math.max(0, 1 - t * 4.5);

/** `score` is a list of [note, start seconds, loudness]. */
function render(instrument, score, seconds, echo = 0) {
  const out = new Float64Array(Math.round(RATE * seconds));
  for (const [name, start, loud = 1] of score) {
    const f = note(name), from = Math.round(start * RATE);
    for (let i = from; i < out.length; i++) out[i] += loud * instrument(f, (i - from) / RATE);
  }
  const delay = Math.round(0.085 * RATE);
  if (echo) for (let i = delay; i < out.length; i++) out[i] += out[i - delay] * echo;
  const fade = Math.round(0.03 * RATE); // no click at the end
  for (let i = 0; i < fade; i++) out[out.length - 1 - i] *= i / fade;
  const peak = out.reduce((m, v) => Math.max(m, Math.abs(v)), 0);
  return out.map((v) => (v / peak) * 0.5);
}

function wav(samples) {
  const data = Buffer.alloc(44 + samples.length * 2);
  data.write('RIFF', 0); data.writeUInt32LE(data.length - 8, 4); data.write('WAVEfmt ', 8);
  data.writeUInt32LE(16, 16); data.writeUInt16LE(1, 20); data.writeUInt16LE(1, 22);
  data.writeUInt32LE(RATE, 24); data.writeUInt32LE(RATE * 2, 28); data.writeUInt16LE(2, 32); data.writeUInt16LE(16, 34);
  data.write('data', 36); data.writeUInt32LE(samples.length * 2, 40);
  samples.forEach((v, i) => data.writeInt16LE(Math.round(v * 32767), 44 + i * 2));
  return data;
}

const PACKS = {
  soft: ['Soft', 'Round, warm notes that never startle.', soft, 0.62, 0.18, {
    notify: [['E5', 0], ['A5', 0.09]], mail: [['C5', 0], ['E5', 0.08], ['G5', 0.16]], info: [['G5', 0]], ask: [['E5', 0], ['F#5', 0.1]],
    warning: [['A4', 0], ['A4', 0.15]], error: [['D4', 0], ['A#3', 0.13]], connect: [['C5', 0], ['G5', 0.08]], disconnect: [['G5', 0], ['C5', 0.08]], battery: [['E5', 0], ['C5', 0.12], ['A4', 0.24]] }],
  glass: ['Glass', 'Small bells and clear chimes.', glass, 0.75, 0.22, {
    notify: [['B5', 0], ['E6', 0.08]], mail: [['E5', 0], ['B5', 0.07], ['G#6', 0.14]], info: [['E6', 0, 0.8]], ask: [['G#5', 0], ['B5', 0.1]],
    warning: [['F5', 0], ['F5', 0.17]], error: [['C5', 0], ['F#4', 0.1]], connect: [['E5', 0], ['E6', 0.08]], disconnect: [['E6', 0], ['E5', 0.08]], battery: [['B5', 0], ['G5', 0.13], ['E5', 0.26]] }],
  wood: ['Wood', 'Taps on blocks and boxes.', wood, 0.36, 0.1, {
    notify: [['G5', 0], ['C6', 0.09]], mail: [['E5', 0], ['G5', 0.07], ['C6', 0.14]], info: [['A5', 0]], ask: [['G5', 0], ['A5', 0.1]],
    warning: [['D5', 0], ['D5', 0.11]], error: [['F4', 0], ['C4', 0.11]], connect: [['C5', 0], ['G5', 0.07]], disconnect: [['G5', 0], ['C5', 0.07]], battery: [['A5', 0], ['E5', 0.1], ['A4', 0.2]] }],
  retro: ['Retro', 'Blips from a machine with 8 sprites.', retro, 0.34, 0, {
    notify: [['B5', 0], ['E6', 0.06]], mail: [['C5', 0], ['E5', 0.05], ['G5', 0.1], ['C6', 0.15]], info: [['E6', 0]], ask: [['E5', 0], ['G5', 0.05], ['E5', 0.1], ['B5', 0.15]],
    warning: [['G4', 0], ['G4', 0.1], ['G4', 0.2]], error: [['D4', 0], ['C#4', 0.07], ['C4', 0.14]], connect: [['C5', 0], ['G5', 0.05], ['C6', 0.1]], disconnect: [['C6', 0], ['G5', 0.05], ['C5', 0.1]], battery: [['E5', 0], ['D5', 0.09], ['C5', 0.18]] }],
};
// Windows event -> which of the sounds above it plays.
const EVENTS = {
  '.Default': 'info', SystemAsterisk: 'info', SystemNotification: 'notify', 'Notification.Default': 'notify', 'Notification.IM': 'notify',
  'Notification.Mail': 'mail', MailBeep: 'mail', 'Notification.Reminder': 'mail', SystemQuestion: 'ask', WindowsUAC: 'ask', SystemExclamation: 'warning',
  SystemHand: 'error', DeviceConnect: 'connect', DeviceDisconnect: 'disconnect', DeviceFail: 'error', LowBatteryAlarm: 'battery', CriticalBatteryAlarm: 'battery',
};

const pack = (id, name, description, events, silent = false) =>
  writeFileSync(new URL(`${id}.json`, OUT), `${JSON.stringify({ id, name, description, silent, events }, null, 2)}\n`);
for (const [id, [name, description, instrument, seconds, echo, sounds]] of Object.entries(PACKS)) {
  mkdirSync(new URL(`${id}/`, OUT), { recursive: true });
  for (const [sound, score] of Object.entries(sounds)) {
    const voice = id === 'retro' && sound === 'error' ? lowRetro : instrument;
    const last = Math.max(...score.map((n) => n[1]));
    writeFileSync(new URL(`${id}/${sound}.wav`, OUT), wav(render(voice, score, seconds * 0.8 + last, echo)));
  }
  pack(id, name, description, Object.fromEntries(Object.entries(EVENTS).map(([event, sound]) => [event, `builtin:sound/${id}/${sound}`])));
}
pack('silent', 'Silent', 'No sounds at all. Bliss.', {}, true);
