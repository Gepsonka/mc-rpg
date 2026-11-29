// Spike 05 sketch — UNBUILT, not checked against the official 0.2 SDK.
// Illustrates the fork snapshot's cells/cells-ui pattern applied to a rune
// table: the server sends `runes/open` (engraved set as text); the client
// shows a widget screen; each button press goes back as `runes/action` and
// the server decides (see the server half in ../rune-table-server).
// Vanilla-client fallback: the same state through a server chest menu.

use horizon_mod_sdk::{
    network,
    ui::{self, ButtonWidget, ItemWidget, Screen, TextWidget, Widget},
    Mod, Registration,
};

const ENGRAVE_FIRE: u32 = 1;
const ENGRAVE_WATER: u32 = 2;

fn screen(state: &str) -> Screen {
    let text = |id: u32, text: String| {
        Widget::Text(TextWidget {
            id,
            text,
            color: 0xFFAA00,
        })
    };
    Screen {
        title: "Rune table".into(),
        widgets: vec![
            text(10, format!("Engraved: {state}")),
            Widget::Item(ItemWidget {
                id: 11,
                item: "minecraft:enchanted_book".into(),
                name: "Held item: 2 slots free".into(),
            }),
            Widget::Button(ButtonWidget {
                id: ENGRAVE_FIRE,
                label: "Engrave fire".into(),
            }),
            Widget::Button(ButtonWidget {
                id: ENGRAVE_WATER,
                label: "Engrave water".into(),
            }),
        ],
    }
}

#[derive(Default)]
struct RuneTable;

impl Mod for RuneTable {
    fn init() -> Result<(Self, Registration), String> {
        Ok((RuneTable, Registration::new()))
    }

    fn network_received(&mut self, channel: &str, data: &[u8]) {
        if channel == "runes/open" || channel == "runes/state" {
            let state = String::from_utf8_lossy(data).into_owned();
            // A second open-screen while open replaces it: one call serves
            // both the first show and every later update.
            ui::open_screen(&screen(&state));
        } else if channel == "runes/gone" {
            ui::close_screen();
        }
    }

    fn ui_select(&mut self, id: u32, _row: u32) {
        let action: &[u8] = match id {
            ENGRAVE_FIRE => b"fire",
            ENGRAVE_WATER => b"water",
            _ => return,
        };
        let _ = network::send("runes/action", action);
    }

    fn ui_closed(&mut self) {
        let _ = network::send("runes/action", b"close");
    }
}

horizon_mod_sdk::export_mod!(RuneTable);
