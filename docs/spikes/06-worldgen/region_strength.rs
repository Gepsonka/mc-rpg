//! Region strength from distance to a region origin (spike 06, Q6).
//!
//! Uses no mod API and is not compiled against the official API: pure game
//! logic, tested standalone with `rustc --test`.
//!
//! Pure game logic: no engine, no mod API. The point of this file is that the
//! strength mapping itself is trivially cheap (a few float ops) and easy to
//! unit-test; the open question was never the maths, it is where the origin
//! comes from (no world-spawn query in the API seen so far — see
//! `docs/spikes/06-worldgen.md`, Q6). Fallback assumed here: the mod records
//! its own origin (world origin, or first observed player position) and
//! measures from that.

/// Width of one strength band in blocks. Placeholder: the maintainer has
/// not chosen the band width.
pub const BAND_WIDTH: f64 = 512.0;

/// Highest strength tier. Placeholder: the maintainer has not chosen the
/// tier count.
pub const MAX_STRENGTH: u32 = 5;

/// Strength tier (0..=MAX_STRENGTH) for a horizontal position.
///
/// Band 0 is a square of side `2 * BAND_WIDTH` centred on the origin;
/// each further band of `BAND_WIDTH` blocks raises the tier by one.
pub fn region_strength(x: f64, z: f64, origin_x: f64, origin_z: f64) -> u32 {
    let dx = (x - origin_x).abs();
    let dz = (z - origin_z).abs();
    let dist = dx.max(dz);
    let band = (dist / BAND_WIDTH).floor() as u32;
    band.min(MAX_STRENGTH)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origin_is_strength_zero() {
        assert_eq!(region_strength(0.0, 0.0, 0.0, 0.0), 0);
    }

    #[test]
    fn inside_first_band_is_zero() {
        assert_eq!(region_strength(511.9, -511.9, 0.0, 0.0), 0);
    }

    #[test]
    fn band_edge_steps_up() {
        assert_eq!(region_strength(512.0, 0.0, 0.0, 0.0), 1);
        assert_eq!(region_strength(0.0, 1024.0, 0.0, 0.0), 2);
    }

    #[test]
    fn chebyshev_distance_uses_further_axis() {
        // (2000, 300) is in band 3 by x, band 0 by z: x wins.
        assert_eq!(region_strength(2000.0, 300.0, 0.0, 0.0), 3);
    }

    #[test]
    fn non_zero_origin() {
        assert_eq!(region_strength(100.0, 100.0, 100.0, 100.0), 0);
        assert_eq!(region_strength(100.0 + 512.0, 100.0, 100.0, 100.0), 1);
    }

    #[test]
    fn strength_caps_at_max() {
        assert_eq!(region_strength(1_000_000.0, 0.0, 0.0, 0.0), MAX_STRENGTH);
        assert_eq!(region_strength(-1_000_000.0, -1_000_000.0, 0.0, 0.0), MAX_STRENGTH);
    }
}
