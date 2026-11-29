//! Sketch: the canonical rune payload format for `rpg_runes`.
//!
//! Written and read by `rpg_runes` only: no other mod can read per-stack
//! bytes through the item API (each mod reads just its own `horizon:<mod>`
//! key), so partners receive digests over the `inter-mod` bus instead.
//! Mirrors the fork snapshot's limits (4 KiB per stack) with our own cap
//! far below it.
//!
//! Standalone: `rustc --test rune-data.rs -o rune-data-test` (needs no SDK, no game).

/// Format version. Bump when the layout changes; readers reject unknown versions.
pub const RUNE_FORMAT_VERSION: u8 = 1;
/// Most rune slots any item may carry (design ceiling, not a protocol limit).
pub const MAX_SLOTS: usize = 8;
/// Hard cap for `encode_runes` output. The engine allows 4 KiB; we stay tiny.
pub const MAX_BYTES: usize = 64;

/// Element ids. Must match `docs/contracts.md` element ids once written.
pub const ELEMENTS: &[&str] = &["earth", "water", "fire", "blood", "sun", "void"];

/// One engraved rune: an element at a tier (1-3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EngravedRune {
    pub element: u8,
    pub tier: u8,
}

/// Whole payload on one stack: how many slots the item has, and what is engraved.
/// `runes.len() <= slots_total <= MAX_SLOTS`; empty slots are simply absent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuneData {
    pub slots_total: u8,
    pub runes: Vec<EngravedRune>,
}

/// Encodes to bytes: `[version, slots_total, count, (element, tier)*]`.
pub fn encode_runes(data: &RuneData) -> Result<Vec<u8>, String> {
    if data.slots_total as usize > MAX_SLOTS {
        return Err(format!("{} slots: at most {MAX_SLOTS}", data.slots_total));
    }
    if data.runes.len() > data.slots_total as usize {
        return Err("more runes than slots".to_string());
    }
    let mut out = Vec::with_capacity(3 + data.runes.len() * 2);
    out.push(RUNE_FORMAT_VERSION);
    out.push(data.slots_total);
    out.push(data.runes.len() as u8);
    for rune in &data.runes {
        if rune.element as usize >= ELEMENTS.len() {
            return Err(format!("unknown element {}", rune.element));
        }
        if !(1..=3).contains(&rune.tier) {
            return Err(format!("tier {}: must be 1-3", rune.tier));
        }
        out.push(rune.element);
        out.push(rune.tier);
    }
    debug_assert!(out.len() <= MAX_BYTES);
    Ok(out)
}

/// Decodes what `encode_runes` wrote. Rejects unknown versions, truncation,
/// unknown elements, bad tiers, and over-capacity payloads.
pub fn decode_runes(bytes: &[u8]) -> Result<RuneData, String> {
    if bytes.len() > MAX_BYTES {
        return Err(format!("{} bytes: at most {MAX_BYTES}", bytes.len()));
    }
    let (&version, rest) = bytes.split_first().ok_or("empty payload")?;
    if version != RUNE_FORMAT_VERSION {
        return Err(format!("version {version}: expected {RUNE_FORMAT_VERSION}"));
    }
    let (&slots_total, rest) = rest.split_first().ok_or("truncated header")?;
    if slots_total as usize > MAX_SLOTS {
        return Err(format!("{slots_total} slots: at most {MAX_SLOTS}"));
    }
    let (&count, mut rest) = rest.split_first().ok_or("truncated header")?;
    if count as usize > slots_total as usize {
        return Err("more runes than slots".to_string());
    }
    let mut runes = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let (&element, r1) = rest.split_first().ok_or("truncated rune")?;
        let (&tier, r2) = r1.split_first().ok_or("truncated rune")?;
        if element as usize >= ELEMENTS.len() {
            return Err(format!("unknown element {element}"));
        }
        if !(1..=3).contains(&tier) {
            return Err(format!("tier {tier}: must be 1-3"));
        }
        runes.push(EngravedRune { element, tier });
        rest = r2;
    }
    if !rest.is_empty() {
        return Err("trailing bytes".to_string());
    }
    Ok(RuneData { slots_total, runes })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_slots_round_trip() {
        let data = RuneData { slots_total: 3, runes: vec![] };
        let bytes = encode_runes(&data).unwrap();
        assert_eq!(bytes, vec![1, 3, 0]);
        assert_eq!(decode_runes(&bytes).unwrap(), data);
    }

    #[test]
    fn full_set_round_trip() {
        let data = RuneData {
            slots_total: 2,
            runes: vec![
                EngravedRune { element: 2, tier: 3 },
                EngravedRune { element: 0, tier: 1 },
            ],
        };
        let bytes = encode_runes(&data).unwrap();
        assert_eq!(bytes, vec![1, 2, 2, 2, 3, 0, 1]);
        assert_eq!(decode_runes(&bytes).unwrap(), data);
    }

    #[test]
    fn rejects_unknown_version() {
        assert!(decode_runes(&[9, 1, 0]).is_err());
    }

    #[test]
    fn rejects_truncation() {
        assert!(decode_runes(&[1, 2]).is_err());
        assert!(decode_runes(&[1, 1, 1, 2]).is_err());
        assert!(decode_runes(&[]).is_err());
    }

    #[test]
    fn rejects_unknown_element_and_bad_tier() {
        assert!(encode_runes(&RuneData {
            slots_total: 1,
            runes: vec![EngravedRune { element: 99, tier: 1 }],
        })
        .is_err());
        assert!(decode_runes(&[1, 1, 1, 99, 1]).is_err());
        assert!(decode_runes(&[1, 1, 1, 0, 0]).is_err());
        assert!(decode_runes(&[1, 1, 1, 0, 4]).is_err());
    }

    #[test]
    fn rejects_overfull_and_trailing() {
        assert!(encode_runes(&RuneData { slots_total: 9, runes: vec![] }).is_err());
        assert!(encode_runes(&RuneData {
            slots_total: 1,
            runes: vec![
                EngravedRune { element: 0, tier: 1 },
                EngravedRune { element: 1, tier: 1 },
            ],
        })
        .is_err());
        assert!(decode_runes(&[1, 1, 0, 7]).is_err());
        assert!(decode_runes(&vec![1; MAX_BYTES + 1]).is_err());
    }

    #[test]
    fn payload_stays_tiny() {
        let full = RuneData {
            slots_total: MAX_SLOTS as u8,
            runes: vec![EngravedRune { element: 5, tier: 3 }; MAX_SLOTS],
        };
        let bytes = encode_runes(&full).unwrap();
        assert!(bytes.len() <= MAX_BYTES);
        // 3 header + 8 slots x 2 bytes: far under any engine budget.
        assert_eq!(bytes.len(), 3 + MAX_SLOTS * 2);
    }
}
