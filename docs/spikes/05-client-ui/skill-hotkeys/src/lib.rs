// Spike 05 sketch — UNBUILT, not checked against the official 0.2 SDK.
// Illustrates the fork snapshot's shape (horizon:mods@0.1.0): register one
// key per skill, poll key-down events while playing, forward each press to
// the server half, which must re-validate (see 05-client-ui.md Q5).
// Modelled on mods/official/zoom in the fork snapshot.

use horizon_mod_sdk::{
    input::{self, Event},
    network, Mod, Registration,
};

const SKILL_KEYS: [(&str, &str, &str); 3] = [
    ("skill-1", "Use skill 1", "key.keyboard.g"),
    ("skill-2", "Use skill 2", "key.keyboard.v"),
    ("skill-3", "Use skill 3", "key.keyboard.c"),
];

#[derive(Default)]
struct Skills;

impl Mod for Skills {
    fn init() -> Result<(Self, Registration), String> {
        for (name, label, default) in SKILL_KEYS {
            // The player can rebind each key on the mod's Options > Mods page.
            // Defaults must be keys vanilla does not spend; the final choice
            // needs checking against the vanilla bindings before use.
            input::register_key(name, label, default)?;
        }
        Ok((Skills, Registration::new().on_frame()))
    }

    fn frame(&mut self, _seconds: f32) {
        for event in input::poll() {
            // Keys are heard only while playing (no screen open); the game's
            // own mapping on the same key still runs, so defaults must be
            // keys vanilla does not spend.
            if let Event::KeyDown(name) = event {
                if SKILL_KEYS.iter().any(|(n, _, _)| *n == name) {
                    // A request, never a fact: the server re-checks
                    // cooldowns, resources and unlocks before applying it.
                    let _ = network::send("skills/use", name.as_bytes());
                }
            }
        }
    }
}

horizon_mod_sdk::export_mod!(Skills);
