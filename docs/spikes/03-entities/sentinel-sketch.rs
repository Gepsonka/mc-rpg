// Spike 03 sketch — NOT COMPILED, NOT RUN. See ../03-entities.md and README.md.
// Shape: fork snapshot b98aa12, WIT `horizon:mods@0.1.0`, server mod with
// capabilities ["players", "world", "entities", "displays", "effects"].
// The official 0.2 API (`mod_api::Hooks` + Parts) differs; rewrite against
// the real `horizon-mod-api` rustdoc once the toolchain is unblocked.
//
// The loop: /sentinel spawns a marked iron golem; each tick mends it and
// notes where its star display would be re-shown; a player's blow is
// divided by 3; right-click reports health. Death smoke/sound/announce
// (entity_died + effects) is described in ../03-entities.md Q7, not coded
// here. Adapted from
// crates/horizon-mod-sdk/examples/cells (docs/mods.md "Mobs of the mod").
// Numbers below: health 40.0 is the sketch author's own number (the fork's
// example and its test use 20 health); the divisor default of 3.0 is the
// fork's own (cells/src/lib.rs:1393).

use horizon_mod_sdk::server::{ModEntity, Player, SpawnOptions, entities};

// Fork: kind must be vanilla; `tag` is the mod's own name for it.
// Ref: docs/api/mods-reference.md:1365-1404 and
// crates/horizon-mod-sdk/wit/horizon.wit:1426-1486.
const KIND: &str = "minecraft:iron_golem";
const TAG: &str = "sentinel";

fn summon(dim: &str, x: f64, y: f64, z: f64, name: &str) -> Result<u32, String> {
    // Returns the entity id at once; the mob exists from the end of the call.
    // Fails for an unknown kind, past 32 spawns a call / 1024 mobs of the mod,
    // another dimension, and inside mid-tick hooks (entity_hurt, blows)
    // (docs/api/mods-reference.md:1404).
    entities::spawn(
        dim,
        x,
        y,
        z,
        &SpawnOptions::new(KIND, TAG) // tag: [a-z0-9_./-]{1,64}
            .takes_use() // right click reaches entity_used, nothing else
            .named(name) // shown over it, up to 64 chars
            .health(40.0), // the one custom attribute: health at spawn
    )
}

fn each_tick(tick: u64, mobs: &[ModEntity]) {
    // entity_tick: the mod's mobs, up to 512 first-by-id per call
    // (docs/mods.md:1293).
    // Steering an AI-off mob = teleport/push here; vanilla pathfinding is
    // unavailable to mods ("the mod's own AI goals ... not yet",
    // docs/mods.md:1314-1319).
    for m in mobs {
        if m.tag == TAG && !m.dying {
            // ...re-show + re-ride the star display (displays are unsaved)...
            // ...teleport/push scripted movement for no_ai phases...
            if tick % 20 == 0 && m.health < m.max_health {
                let _ = entities::set_health(m.id, (m.health + 1.0).min(m.max_health));
            }
        }
    }
}

fn on_blow(entity: &ModEntity, damage: f32) -> Result<f32, String> {
    // entity_hurt: a PLAYER's blow only (fire/falls/mob attacks not delivered).
    // Answer 0..=4x; 0 cancels. Errors change nothing.
    if entity.tag == TAG {
        Ok(damage / 3.0)
    } else {
        Ok(damage)
    }
}

fn on_used(player: &Player, entity: &ModEntity) -> String {
    // entity_used: right-click on a takes_use mob. Dialogue/trade starts here:
    // chat reply for everyone, chest menu (vanilla-safe) or ui screen
    // (Horizon clients) for trade.
    let _ = player;
    format!("The sentinel salutes you: {} / {} health", entity.health, entity.max_health)
}
