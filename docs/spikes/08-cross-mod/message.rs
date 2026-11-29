// NOT compiled against the official API: pseudocode sketch of the shared
// byte codec, following the message-bus shape read in the fork snapshot
// (WIT horizon:mods@0.1.0, capability inter-mod). Unbuilt, unchecked.

/// Default strength used when no provider answers (vanilla-like ground).
pub const DEFAULT_STRENGTH: u16 = 0;

/// Encode a strength request for block-column (x, z): 8 bytes, little-endian.
pub fn encode_request(x: i32, z: i32) -> [u8; 8] {
    let mut out = [0u8; 8];
    out[0..4].copy_from_slice(&x.to_le_bytes());
    out[4..8].copy_from_slice(&z.to_le_bytes());
    out
}

/// Decode and validate an answer. Anything malformed returns None and the
/// caller keeps the default: messages are untrusted bytes.
pub fn decode_answer(data: &[u8]) -> Option<u16> {
    if data.len() != 2 {
        return None;
    }
    let strength = u16::from_le_bytes([data[0], data[1]]);
    if strength > 100 {
        return None;
    }
    Some(strength)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_round_trips_coordinates() {
        let bytes = encode_request(-120, 64);
        assert_eq!(i32::from_le_bytes(bytes[0..4].try_into().unwrap()), -120);
        assert_eq!(i32::from_le_bytes(bytes[4..8].try_into().unwrap()), 64);
    }

    #[test]
    fn short_or_wild_answers_fall_back_to_default() {
        assert_eq!(decode_answer(&[]), None);
        assert_eq!(decode_answer(&[10]), None);
        assert_eq!(decode_answer(&[101, 0]), None);
        assert_eq!(decode_answer(&[100, 0]), Some(100));
    }
}
