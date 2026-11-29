// Spike 05 sketch — UNBUILT, not compiled against the official API.
// The re-validation Q5 is about, modelled on the fork snapshot's cells
// server half: the server keeps what it showed each player (which table
// it opened for them) plus cooldowns, mastery and resources, ignores any
// position or claim inside the client message, and recomputes the result.
// A client message is a request, never a fact.

use horizon_mod_sdk::{
    network,
    server::{Player, Registration, ServerMod, UsedBlock},
};
use std::collections::HashMap;

const ENGRAVE_COST: u64 = 10;
const REQUIRED_MASTERY: u32 = 3;
const TABLE_RANGE_BLOCKS: i32 = 6;

#[derive(Default)]
struct RuneTableServer {
    /// Table positions the server opened, per player id. Positions arriving
    /// in client messages are ignored; only this map counts.
    open_tables: HashMap<String, (i32, i32, i32)>,
    cooldown_until_tick: HashMap<String, u64>,
    // STUB: fixed values stand in for mastery storage (spike: per-player
    // attachments) and a resource pool; the checks below read this map.
    mastery: HashMap<String, u32>,
    resource: HashMap<String, u64>,
    tick: u64,
}

fn within_range(table: (i32, i32, i32), player: (i32, i32, i32)) -> bool {
    let (tx, ty, tz) = table;
    let (px, py, pz) = player;
    (tx - px).abs() <= TABLE_RANGE_BLOCKS
        && (ty - py).abs() <= TABLE_RANGE_BLOCKS
        && (tz - pz).abs() <= TABLE_RANGE_BLOCKS
}

impl RuneTableServer {
    /// Answer with fresh server-side state; the client re-renders from it.
    fn answer(&self, player: &Player, table: (i32, i32, i32)) {
        let (x, y, z) = table;
        let state = format!("table {x} {y} {z}");
        let _ = network::send_to(&player.id, "runes/state", state.as_bytes());
    }

    fn player_pos(_player: &Player) -> (i32, i32, i32) {
        // STUB: real code reads the server-side player position here.
        (0, 64, 0)
    }

    fn owns_item(_player: &Player) -> bool {
        // STUB: real code checks the server-side inventory here.
        true
    }
}

impl ServerMod for RuneTableServer {
    fn init() -> Result<(Self, Registration), String> {
        Ok((RuneTableServer::default(), Registration::new().on_tick()))
    }

    fn tick(&mut self, tick: u64) {
        // Runs only because init registered on_tick; without it self.tick
        // would stay 0 and the cooldown check below would never change.
        self.tick = tick;
    }

    fn block_uses() -> Vec<String> {
        // The rune table block this sketch claims (cf. the cells pattern:
        // block_used opens, client_message only answers).
        vec!["rpg_runes:rune_table".into()]
    }

    fn block_used(&mut self, player: &Player, b: &UsedBlock) {
        // The ONLY writer of open_tables: a right-click the server saw.
        // Client messages never touch this map.
        self.open_tables.insert(player.id.clone(), (b.x, b.y, b.z));
    }

    fn client_message(&mut self, player: &Player, channel: &str, data: &[u8]) {
        if channel != "runes/action" {
            return;
        }
        // The table the SERVER opened for this player, not one named in
        // the message (the cells pattern: ignore positions from clients).
        let Some(table) = self.open_tables.get(&player.id).copied() else {
            return;
        };
        if data == b"close" {
            self.open_tables.remove(&player.id);
            return;
        }
        // Every engraving re-validates, in this order:
        if !within_range(table, Self::player_pos(player)) {
            return; // too far from the table: no effect, no answer needed
        }
        if !Self::owns_item(player) {
            return; // held item changed server-side since the screen opened
        }
        if self.mastery.get(&player.id).copied().unwrap_or(0) < REQUIRED_MASTERY {
            return; // rune not unlocked
        }
        if self
            .cooldown_until_tick
            .get(&player.id)
            .copied()
            .unwrap_or(0)
            > self.tick
        {
            return; // still cooling down
        }
        let left = self.resource.get(&player.id).copied().unwrap_or(0);
        if left < ENGRAVE_COST {
            return; // cannot pay
        }
        self.resource.insert(player.id.clone(), left - ENGRAVE_COST);
        self.cooldown_until_tick
            .insert(player.id.clone(), self.tick + 40);
        // ... apply the engraving to server-side item data here ...
        self.answer(player, table);
    }
}

horizon_mod_sdk::export_server_mod!(RuneTableServer);
