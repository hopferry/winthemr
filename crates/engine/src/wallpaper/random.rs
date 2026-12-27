//! Repeatable randomness, the same as in the studio's previews.
pub fn hash(a: i32, b: i32) -> f32 {
    let mut h = (a as u32 ^ 0x9e37_79b9).wrapping_mul(0x85eb_ca6b) ^ (b as u32).wrapping_add(0x7f4a_7c15).wrapping_mul(0xc2b2_ae35);
    h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ (h >> 12)).wrapping_mul(0x297a_2d39);
    (h ^ (h >> 15)) as f32 / 4_294_967_296.0
}
/// Smooth 1D noise, -1..1.
pub fn noise(x: f32, seed: i32) -> f32 {
    let i = x.floor();
    let f = x - i;
    let u = f * f * (3.0 - 2.0 * f);
    (hash(i as i32, seed) * (1.0 - u) + hash(i as i32 + 1, seed) * u) * 2.0 - 1.0
}
