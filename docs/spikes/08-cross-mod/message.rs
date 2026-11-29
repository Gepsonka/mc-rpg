// NOT compiled against the official API: pseudocode sketch of the shared
// byte codec, following the message-bus shape read in the fork snapshot
// (WIT horizon:mods@0.1.0, capability inter-mod). Unbuilt, unchecked.
//
// Request (12 bytes, little-endian): req_id u32, x i32, z i32.
// Answer  (14 bytes, little-endian): req_id u32, x i32, z i32 echo,
// strength u16 in 0..=100. Anything else is ignored: messages are
// untrusted bytes. Requests go by send-to to the provider only; answers
// go by send-to back. At most 8 outstanding requests per consumer tick.

/// Default strength used when no provider answers (vanilla-like ground).
pub const DEFAULT_STRENGTH: u16 = 0;

/// Highest strength the contract allows.
pub const MAX_STRENGTH: u16 = 100;

/// Encode a strength request for block-column (x, z) with a caller id.
pub fn encode_request(req_id: u32, x: i32, z: i32) -> [u8; 12] {
    let mut out = [0u8; 12];
    out[0..4].copy_from_slice(&req_id.to_le_bytes());
    out[4..8].copy_from_slice(&x.to_le_bytes());
    out[8..12].copy_from_slice(&z.to_le_bytes());
    out
}

/// Decode and validate a request. Malformed input returns None.
pub fn decode_request(data: &[u8]) -> Option<(u32, i32, i32)> {
    if data.len() != 12 {
        return None;
    }
    let req_id = u32::from_le_bytes(data[0..4].try_into().ok()?);
    let x = i32::from_le_bytes(data[4..8].try_into().ok()?);
    let z = i32::from_le_bytes(data[8..12].try_into().ok()?);
    Some((req_id, x, z))
}

/// Encode an answer echoing the request's id and coordinates.
pub fn encode_answer(req_id: u32, x: i32, z: i32, strength: u16) -> [u8; 14] {
    let mut out = [0u8; 14];
    out[0..4].copy_from_slice(&req_id.to_le_bytes());
    out[4..8].copy_from_slice(&x.to_le_bytes());
    out[8..12].copy_from_slice(&z.to_le_bytes());
    out[12..14].copy_from_slice(&strength.to_le_bytes());
    out
}

/// Decode and validate an answer. Anything malformed or out of range
/// returns None and the caller keeps its default.
pub fn decode_answer(data: &[u8]) -> Option<(u32, i32, i32, u16)> {
    if data.len() != 14 {
        return None;
    }
    let req_id = u32::from_le_bytes(data[0..4].try_into().ok()?);
    let x = i32::from_le_bytes(data[4..8].try_into().ok()?);
    let z = i32::from_le_bytes(data[8..12].try_into().ok()?);
    let strength = u16::from_le_bytes(data[12..14].try_into().ok()?);
    if strength > MAX_STRENGTH {
        return None;
    }
    Some((req_id, x, z, strength))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_round_trips_through_the_real_decoder() {
        let bytes = encode_request(7, -120, 64);
        assert_eq!(decode_request(&bytes), Some((7, -120, 64)));
    }

    #[test]
    fn answer_echoes_id_and_coordinates() {
        let req = encode_request(41, 10, -30);
        let (req_id, x, z) = decode_request(&req).unwrap();
        let ans = encode_answer(req_id, x, z, 55);
        assert_eq!(decode_answer(&ans), Some((41, 10, -30, 55)));
    }

    #[test]
    fn short_wild_or_foreign_answers_fall_back_to_default() {
        assert_eq!(decode_request(&[]), None);
        assert_eq!(decode_request(&[1, 2, 3]), None);
        assert_eq!(decode_answer(&[]), None);
        assert_eq!(decode_answer(&encode_answer(1, 2, 3, 55)[..13]), None);
        assert_eq!(decode_answer(&encode_answer(1, 2, 3, 101)), None);
        assert_eq!(decode_answer(&encode_answer(1, 2, 3, 100)), Some((1, 2, 3, 100)));
    }
}
