// NOT compiled against the official API: pseudocode sketch of the consumer
// half, following the message-bus shape read in the fork snapshot (WIT
// horizon:mods@0.1.0, capability inter-mod). Unbuilt, unchecked.
// The fork-shaped manifest delta (NOT in horizon-mod.toml, which keeps
// official-format keys only): api "0.3", side "server", capability
// "inter-mod" plus experimental "inter-mod". No requires entry: the
// provider is optional, so the consumer must load and work alone.

/// Default used with no provider: vanilla-like ground at spawn.
const DEFAULT_STRENGTH: u16 = 0;

struct StrengthConsumer {
    next_req_id: u32,
    /// Outstanding requests this tick (at most 8: see the per-tick budget
    /// in docs/contracts.md).
    outstanding: Vec<(u32, i32, i32)>,
    cache: Vec<(i32, i32, u16)>,
}

impl StrengthConsumer {
    fn init() -> Self {
        // inter_mod::subscribe("rpg_regions/strength/answer");
        Self::probe();
        StrengthConsumer { next_req_id: 0, outstanding: Vec::new(), cache: Vec::new() }
    }

    /// Re-run on a timer: partners that appear late are picked up, and a
    /// provider that went away reads back as absent.
    fn probe() {
        // match inter_mod::providers("rpg-regions").first() { ... }
    }

    /// Ask for the strength at (x, z). Returns the cached value at once
    /// when known; otherwise queues one directed request and returns the
    /// default until the answer arrives (matched on req_id).
    fn strength_at(&mut self, x: i32, z: i32) -> u16 {
        if let Some(s) = self.cache.iter().find(|(cx, cz, _)| *cx == x && *cz == z) {
            return s.2;
        }
        if self.outstanding.len() < 8 {
            let req_id = self.next_req_id;
            self.next_req_id += 1;
            // inter_mod::send_to(PROVIDER, "rpg_regions/strength/request",
            //                    &encode_request(req_id, x, z));
            self.outstanding.push((req_id, x, z));
        }
        DEFAULT_STRENGTH
    }

    fn message(&mut self, _from: &str, channel: &str, data: &[u8]) {
        if channel != "rpg_regions/strength/answer" {
            return;
        }
        let Some((req_id, x, z, strength)) = decode_answer(data) else {
            return; // malformed or out of range: ignored
        };
        if !self.outstanding.contains(&(req_id, x, z)) {
            return; // unknown req_id (late or foreign answer): ignored
        }
        self.outstanding.retain(|r| *r != (req_id, x, z));
        self.cache.push((x, z, strength));
    }
}
