// NOT compiled against the official API: pseudocode sketch of the provider
// half, following the message-bus shape read in the fork snapshot (WIT
// horizon:mods@0.1.0, capability inter-mod). Unbuilt, unchecked.
// The fork-shaped manifest delta (NOT in horizon-mod.toml, which keeps
// official-format keys only): api "0.3", side "server", capability
// "inter-mod" plus experimental "inter-mod", provides "rpg-regions@0.1".

/// Strength this stand-in reports: 0 at spawn, +1 per 16 columns out.
fn strength_of(x: i32, z: i32) -> u16 {
    let d = (x.abs().max(z.abs()) / 16) as u16;
    d.min(100)
}

struct StrengthProvider;

impl StrengthProvider {
    fn init() {
        // inter_mod::expose("rpg-regions", "0.1");
        // inter_mod::subscribe("rpg_regions/strength/request");
    }

    /// Answers each request with send-to back to its sender. The request's
    /// x, z and req_id are echoed so the consumer can match answers.
    fn message(from: &str, channel: &str, data: &[u8]) {
        if channel != "rpg_regions/strength/request" {
            return;
        }
        let Some((req_id, x, z)) = decode_request(data) else {
            return; // malformed: ignored, never crashes
        };
        let answer = encode_answer(req_id, x, z, strength_of(x, z));
        // inter_mod::send_to(from, "rpg_regions/strength/answer", &answer);
        let _ = (from, answer);
    }
}
