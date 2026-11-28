// Hello-world code mod for spike 01.
//
// Provenance: copied verbatim from the "Mod code" docs page
// (https://playhorizon.dev/docs/mod-code, 2026-11-28), HTML entities
// unescaped. NOT compiled: no Rust toolchain or cargo-horizon-mod was
// available (see ../../01-tooling.md). The same source builds as a native
// mod (--template native) or a WebAssembly mod (--template wasm); only
// the build differs.

use mod_api::{self, Hooks, PlayerLoggedInEvent, ServerHost, Text};

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// A player joined the server: greet them.
    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        let line = format!("greeter says hello, {}!", event.name);
        if let Some(player) = host.player(event.player) {
            let _ = player.tell(host, Text::literal(line));
        }
    }
}
