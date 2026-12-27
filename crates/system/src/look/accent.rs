//! Turns one colour into everything Windows stores for its accent colour.
use crate::areas::{ACCENT, DESKTOP, DWM};
use crate::commit::Plan;
use crate::slot::{Data, Machine, Slot};
use winthemr_theme::Rgba;

pub type Rgb = [u8; 3];

/// Lightest to darkest, as Windows names them: Light 3..1, base, Dark 1..3.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shades(pub [Rgb; 7]);

impl Shades {
    /// Steps match how Windows spaces the shades of its own blue, measured in
    /// OKLCH so every hue gets even steps. Buttons in dark apps put black text
    /// on Light 2 and buttons in light apps put white text on Dark 1, so those
    /// two are pushed further until the text is readable.
    pub fn of(base: Rgb) -> Self {
        let (l, c, h) = to_oklch(base);
        let lighter = |f: f32| l + (1.0 - l) * f;
        let mut light2 = lighter(0.47).max(0.66);
        while contrast(from_oklch(light2, c, h), [0; 3]) < 7.0 {
            light2 += 0.01;
        }
        let mut dark1 = l * 0.9;
        while contrast(from_oklch(dark1, c, h), [255; 3]) < 4.5 {
            dark1 -= 0.01;
        }
        let light1 = lighter(0.17).min((l + light2) / 2.0).max(l);
        let light3 = light2 + (1.0 - light2) * 0.52;
        let mut shades = [light3, light2, light1, l, dark1, dark1 * 0.75, dark1 * 0.51].map(|l| from_oklch(l, c, h));
        shades[3] = base;
        Self(shades)
    }
}

/// `keep_last` is the eighth palette entry, which Windows does not derive from
/// the accent colour.
pub fn palette_bytes(shades: Shades, keep_last: [u8; 4]) -> Vec<u8> {
    let mut bytes: Vec<u8> = shades.0.iter().flat_map(|c| [c[0], c[1], c[2], 0]).collect();
    bytes.extend(keep_last);
    bytes
}

fn contrast(a: Rgb, b: Rgb) -> f32 {
    let opaque = |[r, g, b]: Rgb| Rgba { r, g, b, a: 255 };
    opaque(a).contrast(opaque(b))
}

fn abgr([r, g, b]: Rgb) -> u32 {
    u32::from_be_bytes([0xff, b, g, r])
}

pub fn plan(machine: &dyn Machine, base: Rgb, plan: &mut Plan) {
    let shades = Shades::of(base);
    let last = machine
        .read(&Slot::reg(ACCENT, "AccentPalette"))
        .ok()
        .flatten()
        .and_then(|d| d.reg_bytes())
        .and_then(|b| b.get(28..32)?.try_into().ok())
        .unwrap_or([0xf7, 0x63, 0x0c, 0]);
    let argb = u32::from_be_bytes([0xc4, base[0], base[1], base[2]]);
    // Otherwise Windows picks a new accent whenever the wallpaper changes.
    plan.reg(DESKTOP, "AutoColorization", Data::dword(0));
    plan.reg(ACCENT, "AccentPalette", Data::binary(&palette_bytes(shades, last)));
    plan.reg(ACCENT, "StartColorMenu", Data::dword(abgr(shades.0[4])));
    plan.reg(ACCENT, "AccentColorMenu", Data::dword(abgr(base)));
    plan.reg(DWM, "AccentColor", Data::dword(abgr(base)));
    plan.reg(DWM, "ColorizationColor", Data::dword(argb));
    plan.reg(DWM, "ColorizationAfterglow", Data::dword(argb));
}

fn linear(v: u8) -> f32 {
    let v = f32::from(v) / 255.0;
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}

fn encoded(v: f32) -> u8 {
    let v = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

fn to_oklch(c: Rgb) -> (f32, f32, f32) {
    let [r, g, b] = c.map(linear);
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    let (a, bb) = (1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s, 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s);
    (0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s, a.hypot(bb), bb.atan2(a))
}

/// Gives up colourfulness, not lightness or hue, when a screen cannot show it.
fn from_oklch(l: f32, chroma: f32, hue: f32) -> Rgb {
    let l = l.clamp(0.0, 1.0);
    let rgb = |c: f32| {
        let (a, b) = (c * hue.cos(), c * hue.sin());
        let x = (l + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
        let y = (l - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
        let z = (l - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
        [
            4.076_741_7 * x - 3.307_711_6 * y + 0.230_969_94 * z,
            -1.268_438 * x + 2.609_757_4 * y - 0.341_319_38 * z,
            -0.004_196_086_3 * x - 0.703_418_6 * y + 1.707_614_7 * z,
        ]
    };
    let fits = |c: f32| rgb(c).iter().all(|v| (-0.0005..=1.0005).contains(v));
    let (mut low, mut high) = (0.0, chroma);
    if !fits(chroma) {
        for _ in 0..16 {
            let mid = (low + high) / 2.0;
            if fits(mid) { low = mid } else { high = mid }
        }
        high = low;
    }
    rgb(high).map(encoded)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    #[test]
    fn windows_blue_comes_close_to_windows_own_shades() {
        // What Windows 11 stores for its default blue.
        let real: [Rgb; 7] = [[0x99, 0xeb, 0xff], [0x4c, 0xc2, 0xff], [0, 0x91, 0xf8], [0, 0x78, 0xd4], [0, 0x67, 0xc0], [0, 0x3e, 0x92], [0, 0x1a, 0x68]];
        for (ours, theirs) in Shades::of([0, 0x78, 0xd4]).0.iter().zip(real) {
            let (a, b) = (to_oklch(*ours).0, to_oklch(theirs).0);
            assert!((a - b).abs() < 0.05, "{ours:02x?} vs {theirs:02x?}: {a} {b}");
        }
    }

    #[test]
    fn any_colour_gives_readable_ordered_shades() {
        for i in 0..512u32 {
            let base = [(i * 97 % 256) as u8, (i * 57 % 256) as u8, (i * 23 % 256) as u8];
            let Shades(s) = Shades::of(base);
            assert_eq!(s[3], base);
            assert!(contrast(s[1], [0; 3]) >= 7.0 && contrast(s[4], [255; 3]) >= 4.5, "{base:?} {s:?}");
            let l: Vec<f32> = s.iter().map(|c| to_oklch(*c).0).collect();
            assert!(l[0] >= l[1] - 0.01 && l[4] >= l[5] - 0.01 && l[5] >= l[6] - 0.01, "{base:?} {l:?}");
        }
        for extreme in [[0; 3], [255; 3], [255, 0, 0], [255, 255, 0]] {
            Shades::of(extreme);
        }
    }

    #[test]
    fn registry_layout() {
        let mut p = Plan::default();
        plan(&Fake::default(), [0x11, 0x22, 0x33], &mut p);
        let get = |name: &str| p.changes.iter().find(|(s, _)| matches!(s, Slot::Reg { name: n, .. } if n == name)).unwrap().1.clone().unwrap();
        assert_eq!(get("AccentColorMenu").as_dword(), Some(0xff33_2211));
        assert_eq!(get("ColorizationColor").as_dword(), Some(0xc411_2233));
        let bytes = get("AccentPalette").reg_bytes().unwrap();
        assert_eq!((bytes.len(), &bytes[12..16]), (32, &[0x11, 0x22, 0x33, 0][..]));
    }
}
