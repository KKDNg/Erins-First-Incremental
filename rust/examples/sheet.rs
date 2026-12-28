//! Numbers for the game data spreadsheet, as JSON (used by tools/game_data.mjs).
use erins_first_incremental::{mechanics::*, rules::*};

fn main() {
    let d = Data::load();
    let creatures: Vec<serde_json::Value> = (1..=d.dex.len() as u32)
        .map(|n| {
            let (z, h) = ((n - 1) * PER + 1, Hero::new(&d, n));
            let g = Game { zone: z + PER - 1, highest: z + PER - 1, ..Game::default() };
            serde_json::json!({ "from": z, "hp": d.hp_base(z), "big": g.zone_hp(&d, z + PER - 1), "cost": h.cost(), "damage": h.damage, "moves": h.learns(&d).len(), "kind": h.ability.map(|a| format!("{a:?}")) })
        })
        .collect();
    let teams: Vec<Vec<Vec<f64>>> = (0..REGIONS).map(|r| (0..TRAINERS).map(|w| d.team_hp(r, w)).collect()).collect();
    println!("{}", serde_json::json!({ "creatures": creatures, "teams": teams, "medals": MEDALS.iter().map(|m| (m.0, m.1, m.2)).collect::<Vec<_>>() }));
}
