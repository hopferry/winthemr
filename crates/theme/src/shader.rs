//! Shader wallpapers: the header the engine adds, and `@param` declarations.
use crate::{resolve_color, Color, Rgba, Theme};
use std::collections::BTreeMap;

/// Goes in front of every shader before it is compiled as `ps_5_0`.
pub const HEADER: &str = "\
cbuffer Frame : register(b0) {
  float2 Resolution; float Time; float Audio;
  float2 Mouse; float2 _pad;
  float4 C0, C1, C2, C3;
  float P0, P1, P2, P3, P4, P5, P6, P7;
};
";

#[derive(Debug, Clone, PartialEq)]
pub struct Param { pub name: String, pub default: f32, pub min: f32, pub max: f32 }

/// Reads `// @param name default min max` lines, in `P0..P7` order.
pub fn params(source: &str) -> Vec<Param> {
    source.lines().filter_map(|line| {
        let mut words = line.trim().strip_prefix("//")?.trim().strip_prefix("@param")?.split_whitespace();
        let name = words.next()?.to_string();
        let mut number = || words.next()?.parse::<f32>().ok();
        Some(Param { name, default: number()?, min: number()?, max: number()? })
    }).take(8).collect()
}

/// The values for `P0..P7`: what the theme sets, clamped, otherwise the default.
pub fn param_values(source: &str, set: &BTreeMap<String, f32>) -> [f32; 8] {
    let mut out = [0.0; 8];
    for (slot, param) in out.iter_mut().zip(params(source)) {
        let value = set.get(&param.name).copied().unwrap_or(param.default);
        *slot = value.max(param.min).min(param.max);
    }
    out
}

/// The values for `C0..C3`. Missing ones come from the palette, in the order
/// bg, accent, accent2, text.
pub fn color_values(theme: &Theme, colors: &[Color]) -> [Rgba; 4] {
    let fallback = ["$bg", "$accent", "$accent2", "$text"];
    std::array::from_fn(|i| resolve_color(theme, colors.get(i).map_or(fallback[i], String::as_str)))
}

#[cfg(test)]
mod tests {
    use super::*;
    const SOURCE: &str = "// @param speed 0.5 0.0 2.0\n// @param bad x\n//@param zoom 3 1 8\nfloat4 main() {}";

    #[test]
    fn reads_params_in_order() {
        let found = params(SOURCE);
        assert_eq!(found.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["speed", "zoom"]);
    }
    #[test]
    fn values_are_clamped_and_defaulted() {
        let set = [("speed".to_string(), 9.0)].into();
        assert_eq!(param_values(SOURCE, &set)[..3], [2.0, 3.0, 0.0]);
    }
}
