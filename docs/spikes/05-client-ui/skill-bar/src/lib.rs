// Spike 05 sketch — UNBUILT, not checked against the official 0.2 SDK.
// Illustrates the fork snapshot's shape: one `item` shape per skill icon
// plus one `fill` shape per skill cooldown, redrawn only when the view
// changes (as mods/official/keystrokes does). Authoritative cooldown ends
// arrive in server-sent messages, heard in `network_received`; the client
// interpolates between them.

use horizon_mod_sdk::{
    render::{self, FillShape, ItemShape, Point, Rect, Shape},
    Mod, Registration,
};

const SLOTS: usize = 3;
const ICON: f32 = 20.0;
const BAR_H: f32 = 3.0;
const GAP: f32 = 4.0;

#[derive(Clone, PartialEq)]
struct View {
    /// (item id, cooldown fraction left, 0.0 = ready) per slot.
    slots: [(&'static str, f32); SLOTS],
}

fn shapes(v: &View) -> Vec<Shape> {
    let mut out = Vec::with_capacity(SLOTS * 2);
    for (i, (item, left)) in v.slots.iter().enumerate() {
        let x = i as f32 * (ICON + GAP);
        out.push(Shape::Item(ItemShape {
            item: (*item).into(),
            at: Point { x, y: 0.0 },
            scale: ICON / 16.0,
        }));
        // A blue bar showing the fraction left: full width while the
        // cooldown runs, shrinking to nothing when the skill is ready.
        out.push(Shape::Fill(FillShape {
            rect: Rect {
                x,
                y: ICON,
                w: ICON * left.clamp(0.0, 1.0),
                h: BAR_H,
            },
            color: 0xCC_2222FF,
        }));
    }
    out
}

#[derive(Default)]
struct SkillBar {
    shown: Option<View>,
}

impl SkillBar {
    fn draw(&mut self, v: View) {
        if self.shown.as_ref() == Some(&v) {
            return;
        }
        // Over the HUD, under chat and screens, hidden with F1.
        render::set_hud(&shapes(&v));
        self.shown = Some(v);
    }
}

impl Mod for SkillBar {
    fn init() -> Result<(Self, Registration), String> {
        Ok((SkillBar::default(), Registration::new().on_frame()))
    }

    fn frame(&mut self, _seconds: f32) {
        // Real code would tick client-side timers fed by the server state
        // here; the sketch just holds a static demo view.
        self.draw(View {
            slots: [
                ("minecraft:blaze_powder", 0.0),
                ("minecraft:ghast_tear", 0.6),
                ("minecraft:ender_pearl", 1.0),
            ],
        });
    }
}

horizon_mod_sdk::export_mod!(SkillBar);
