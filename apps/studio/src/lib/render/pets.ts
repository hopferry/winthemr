// The little creatures. Drawn from a few curves on a 100 × 100 stage, feet at
// y = 92, looking right.
import { css, mix, resolve, type Rgba } from './color';
import type { Content } from '$lib/model';
import { assets, sizeOf } from './images';
import type { Box, Ctx, Scene } from './scene';
import { noise } from './rand';

const WHITE: Rgba = { r: 255, g: 255, b: 255, a: 1 }, INK: Rgba = { r: 24, g: 22, b: 34, a: 1 };

/** A painted animal: walks across, rests, walks back. Like `pets::sprite` in the engine. */
export function paintSprite(ctx: Ctx, s: Scene, c: Extract<Content, { type: 'sprite' }>, b: Box, hour: number) {
  const sheet = assets.image(c.asset, s.root);
  if (!sheet) return;
  const size = Math.min(b.w, b.h), room = b.w - size, all = c.animations ?? {}, time = s.time * c.speed;
  const walk = room > 1 && all.walk ? room / 26 : 0, REST = 34;
  let along = 0, left = false, what = 'sleep', since = time;
  if (!(all.sleep && (hour < 6 || hour >= 23))) {
    let t = time % ((walk + REST) * 2);
    left = t >= walk + REST; t %= walk + REST;
    if (t < walk) { along = left ? 1 - t / walk : t / walk; what = 'walk'; since = t; } else {
      t -= walk; along = walk > 0 && !left ? 1 : 0;
      [what, since] = all.sit && t > 3 && t < REST - 2 ? ['sit', t - 3] : ['idle', t];
    }
  }
  const a = all[what] ?? all.idle, n = Math.floor(since * Math.max(0.1, a?.fps ?? 1));
  const cell = a?.frames.length ? a.frames[a.repeat ? n % a.frames.length : Math.min(n, a.frames.length - 1)] : 0;
  const { w, h } = sizeOf(sheet), cw = w / c.columns, ch = h / c.rows;
  ctx.save();
  ctx.translate(b.x + room * along + size / 2, b.y + b.h - size);
  if (left) ctx.scale(-1, 1);
  ctx.drawImage(sheet, cw * (cell % c.columns), ch * Math.floor(cell / c.columns), cw, ch, -size / 2, 0, size, size);
  ctx.restore();
}

export function paintPet(ctx: Ctx, s: Scene, kind: string, speed: number, b: Box) {
  const t = s.time * speed;
  const size = Math.min(b.h, b.w);
  const room = Math.max(0, b.w - size);
  // Strolls to and fro, stopping for a look around now and then.
  const phase = (t * 0.12) % 2, going = phase < 1;
  const step = going ? phase : 2 - phase;
  const walk = Math.min(1, Math.max(0, step * 1.4 - 0.2));
  const moving = walk > 0 && walk < 1 && room > 0;
  const x = b.x + room * walk, y = b.y + b.h - size;
  const main = resolve(s.theme.palette, '$accent'), second = resolve(s.theme.palette, '$accent2');
  ctx.save();
  ctx.translate(x + size / 2, y); ctx.scale((size / 100) * (going ? 1 : -1), size / 100); ctx.translate(-50, 0);
  const blink = noise(t * 1.3, 3) > 0.82 ? 0.12 : 1;
  const gait = moving ? Math.sin(t * 9) : 0;
  ctx.lineCap = 'round'; ctx.lineJoin = 'round';
  const fill = (c: Rgba, d: string) => { ctx.fillStyle = css(c); ctx.fill(new Path2D(d)); };
  const oval = (c: Rgba, cx: number, cy: number, rx: number, ry: number, turn = 0) => { ctx.fillStyle = css(c); ctx.beginPath(); ctx.ellipse(cx, cy, rx, ry, turn, 0, Math.PI * 2); ctx.fill(); };
  const line = (c: Rgba, w: number, d: string) => { ctx.strokeStyle = css(c); ctx.lineWidth = w; ctx.stroke(new Path2D(d)); };
  const eye = (cx: number, cy: number, r = 3.4) => { oval(INK, cx, cy, r, r * 1.25 * blink); if (blink === 1) oval(WHITE, cx + r * 0.35, cy - r * 0.5, r * 0.34, r * 0.34); };
  const legs = (c: Rgba, xs: number[], top: number) => xs.forEach((lx, i) => line(c, 8, `M${lx} ${top}L${lx + gait * (i % 2 ? 5 : -5)} 88`));
  const shade = mix(main, INK, 0.25), light = mix(main, WHITE, 0.55);

  switch (kind) {
    case 'slime': {
      const q = Math.sin(t * (moving ? 7 : 2.4)) * (moving ? 7 : 2.5);
      ctx.globalAlpha *= 0.92;
      fill(main, `M${14 - q} 92C${8 - q} ${58 + q} 26 ${34 + q * 1.4} 50 ${34 + q * 1.4}S${92 + q} ${58 + q} ${86 + q} 92Z`);
      fill(light, `M28 ${62 + q}C30 ${50 + q} 38 ${44 + q} 46 ${43 + q}C38 ${50 + q} 34 ${56 + q} 33 ${64 + q}Z`);
      eye(56, 66 + q, 4); eye(73, 66 + q, 4); line(INK, 2.4, `M61 ${75 + q}q4 4 8 0`);
      break;
    }
    case 'ghost': {
      const f = Math.sin(t * 2) * 4 - 4, w = Math.sin(t * 3) * 3;
      const body = mix(main, WHITE, 0.8);
      ctx.globalAlpha *= 0.94;
      fill(body, `M22 ${90 + f}V${50 + f}C22 ${16 + f} 78 ${16 + f} 78 ${50 + f}V${90 + f}q-7 ${-9 + w} -14 0q-7 ${9 - w} -14 0q-7 ${-9 + w} -14 0q-7 ${9 - w} -14 0Z`);
      eye(50, 48 + f, 4.4); eye(68, 48 + f, 4.4); oval(second, 43, 58 + f, 4, 2.4); oval(second, 73, 58 + f, 4, 2.4); oval(INK, 59, 60 + f, 3, 3.6);
      break;
    }
    case 'duck': {
      const bob = Math.abs(gait) * 3, o: Rgba = { r: 255, g: 150, b: 40, a: 1 };
      line(o, 4, `M44 80L${44 + gait * 5} 90h6`); line(o, 4, `M58 80L${58 - gait * 5} 90h6`);
      fill(main, `M14 ${52 - bob}C24 ${60 - bob} 34 ${54 - bob} 44 ${54 - bob}H60C82 ${54 - bob} 84 84 54 84C30 84 16 76 14 ${52 - bob}Z`);
      oval(main, 66, 38 - bob, 17, 17); fill(o, `M80 ${34 - bob}q16 2 14 8q-8 4 -16 0Z`);
      fill(shade, `M32 ${62 - bob}q16 -6 26 2q-6 12 -18 10q-8 -2 -8 -12Z`); eye(71, 33 - bob, 3.2);
      break;
    }
    case 'fox': {
      const wag = Math.sin(t * (moving ? 8 : 3)) * 6, bob = Math.abs(gait) * 2;
      fill(main, `M26 ${66 - bob}C4 ${66 + wag} 0 ${44 + wag} 8 ${32 + wag}C20 ${42 + wag} 32 50 34 60Z`); fill(WHITE, `M8 ${32 + wag}C4 ${40 + wag} 6 ${48 + wag} 10 ${52 + wag}L18 ${42 + wag}Z`);
      legs(shade, [34, 42, 58, 66], 74); fill(main, `M26 ${70 - bob}C26 ${54 - bob} 40 ${54 - bob} 58 ${54 - bob}H72V80H34C28 80 26 76 26 70Z`);
      fill(main, `M54 ${24 - bob}L62 ${32 - bob}H76L86 ${22 - bob}L86 ${44 - bob}C86 ${56 - bob} 78 ${62 - bob} 71 ${62 - bob}S54 ${56 - bob} 54 ${44 - bob}Z`);
      fill(WHITE, `M54 ${46 - bob}C60 ${46 - bob} 66 ${50 - bob} 71 ${56 - bob}C76 ${50 - bob} 82 ${46 - bob} 86 ${46 - bob}C85 ${56 - bob} 78 ${62 - bob} 71 ${62 - bob}S55 ${56 - bob} 54 ${46 - bob}Z`);
      eye(63, 44 - bob, 2.8); eye(78, 44 - bob, 2.8); oval(INK, 71, 55 - bob, 3, 2.2);
      break;
    }
    default: { // cat
      const wag = Math.sin(t * 2.4) * 8, bob = Math.abs(gait) * 2;
      line(main, 7, `M28 ${66 - bob}C12 ${62 - bob} 16 ${46 + wag} ${8 + wag * 0.4} ${36 + wag * 0.5}`);
      legs(shade, [33, 41, 57, 65], 74); fill(main, `M24 ${72 - bob}C24 ${54 - bob} 40 ${52 - bob} 56 ${52 - bob}H70V80H34C27 80 24 78 24 72Z`);
      fill(main, `M52 ${24 - bob}L61 ${31 - bob}H76L85 ${24 - bob}V${46 - bob}C85 ${64 - bob} 52 ${64 - bob} 52 ${46 - bob}Z`); fill(second, `M55 ${29 - bob}l5 5l-4 4Z M82 ${29 - bob}l-5 5l4 4Z`);
      eye(62, 44 - bob, 3.2); eye(76, 44 - bob, 3.2); fill(second, `M67 ${50 - bob}h4l-2 3Z`); line(INK, 1.6, `M65 ${55 - bob}q2 2 4 0q2 2 4 0`); line(light, 1, `M52 ${50 - bob}h-8 M52 ${53 - bob}l-7 3 M85 ${50 - bob}h7`);
      line(shade, 3, `M38 ${54 - bob}v6 M46 ${53 - bob}v6`);
    }
  }
  ctx.restore();
}
