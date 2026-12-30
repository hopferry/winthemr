//! Ways for a window to open and close. Each is a small pixel shader that says
//! where every pixel comes from in a picture of the window, so the engine and
//! the studio play the same film. See `content/moves/README.md`.

/// Goes in front of every file in `content/moves`.
pub const HEADER: &str = "\
cbuffer Move : register(b0) {
  float4 Room;
  float2 Size; float T; float Strength;
  float2 From; float2 Origin;
  float2 Target; float Radius; float Seed;
  float4 C0, C1;
};
Texture2D Picture : register(t0);
SamplerState Smooth : register(s0);
float4 Look(float2 uv) { return Picture.SampleLevel(Smooth, uv, 0.0); }
";

/// Goes behind `HEADER`; the studio uses it too, word for word.
pub const TOOLS: &str = "\
float Hash(float2 p) { return frac(sin(dot(p, float2(127.1, 311.7)) + Seed) * 43758.5453); }
float Noise(float2 p) {
  float2 i = floor(p); float2 f = frac(p); f = f * f * (3.0 - 2.0 * f);
  return lerp(lerp(Hash(i), Hash(i + float2(1.0, 0.0)), f.x), lerp(Hash(i + float2(0.0, 1.0)), Hash(i + float2(1.0, 1.0)), f.x), f.y);
}
float4 Win(float2 uv) {
  float2 p = abs(uv - 0.5) * Size - Size * 0.5 + Radius;
  float d = length(max(p, float2(0.0, 0.0))) + min(max(p.x, p.y), 0.0) - Radius;
  float body = saturate(0.5 - d);
  float shade = saturate(1.0 - d / 26.0);
  return float4(Look(saturate(uv)).rgb * body, max(body, shade * shade * 0.24));
}
";

/// Goes after every file.
pub const FOOTER: &str = "
float4 main(float2 at : TEXCOORD0) : SV_Target { return saturate(move(Room.xy + at * Room.zw)); }
";

#[derive(Debug, Clone, PartialEq)]
pub struct Effect {
    pub id: String,
    pub name: String,
    pub about: String,
    pub source: &'static str,
    /// How far it goes beyond the window, in window sizes.
    pub reach: f32,
    /// What suits it best.
    pub seconds: f32,
    pub curve: String,
    /// Used when the theme says `auto`.
    pub from: String,
    /// It ends in the taskbar.
    pub to_target: bool,
}

impl Effect {
    /// The first line is `// Name: what it looks like.`, then come `// @word value` lines.
    pub fn read(id: &str, source: &'static str) -> Self {
        let first = source.lines().next().unwrap_or("").trim_start_matches('/').trim();
        let (name, about) = first.split_once(':').unwrap_or((id, first));
        let word = |key: &str| source.lines().filter_map(|l| l.trim().strip_prefix("// @")).find_map(|l| l.strip_prefix(key).map(str::trim));
        let number = |key, or: f32| word(key).and_then(|v| v.parse().ok()).unwrap_or(or);
        Self { id: id.into(), name: name.trim().into(), about: about.trim().into(), source, reach: number("reach", 0.1), seconds: number("seconds", 0.35),
            curve: word("curve").unwrap_or("smooth").into(), from: word("from").unwrap_or("down").into(), to_target: word("target").is_some() }
    }

    /// Ready for the compiler.
    pub fn program(&self) -> String { format!("{HEADER}{TOOLS}#line 1\n{}{FOOTER}", self.source) }
}

#[cfg(test)]
mod tests {
    use crate::{arrange, builtin};

    #[test]
    fn every_built_in_one_says_what_it_is() {
        assert!(builtin::moves().len() >= 12);
        for e in builtin::moves() {
            assert!(!e.name.is_empty() && e.name.len() < 14 && e.about.ends_with('.') && e.about.len() < 90, "{}: {} / {}", e.id, e.name, e.about);
            assert!(arrange::CURVES.contains(&e.curve.as_str()) && ["up", "down", "left", "right"].contains(&e.from.as_str()), "{}", e.id);
            assert!((0.05..=2.0).contains(&e.seconds) && (0.0..=2.0).contains(&e.reach), "{}", e.id);
            assert!(e.source.contains("float4 move(float2 uv)"), "{}", e.id);
        }
    }
}
