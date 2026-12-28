//! What the iPhone app can ask the game: one `Bridge` holds the state, and the screens call its functions.
//! The rules live in `rust/src`; this file only translates between them and JavaScript. `None` values become -1 or 0.

use erins_first_incremental::mechanics::{self, AbilityKind, Gift, ROAMER, TOWER, WEATHERS};
use erins_first_incremental::rules::{self, Data, Event, Game, MoveKind, Qty, CHAMPION, GYMS, REGIONS, TRAINERS, TYPE_REGION};
use erins_first_incremental::{format_number, format_whole};
use wasm_bindgen::prelude::*;

/// Events are queued, so a screen that reacts to one can safely call back. Read them with `take_events`.
#[wasm_bindgen]
pub struct Bridge {
    data: Data,
    game: Game,
    events: Vec<Event>,
}

/// A plain JavaScript object.
struct Dict(js_sys::Object);

impl Dict {
    fn new() -> Dict {
        Dict(js_sys::Object::new())
    }
    fn set(&self, key: &str, value: impl Into<JsValue>) {
        let _ = js_sys::Reflect::set(&self.0, &key.into(), &value.into());
    }
}

fn qty(q: i32) -> Qty {
    if q <= 0 {
        Qty::Max
    } else {
        Qty::N(q as u32)
    }
}

fn ok_item(i: i32) -> Option<usize> {
    usize::try_from(i).ok().filter(|&i| i < rules::ITEMS)
}

fn ok_type(i: i32) -> Option<usize> {
    (0..rules::TYPES as i32).contains(&i).then_some(i as usize)
}

/// A trainer battle: region 0 to 8, and 0 to 7 for gyms, 8 to 11 for the Elite Four, 12 for the Champion.
fn ok_trainer(r: i32, who: i32) -> Option<(usize, usize)> {
    ((0..REGIONS as i32).contains(&r) && (0..TRAINERS as i32).contains(&who)).then_some((r as usize, who as usize))
}

fn trainer_event(d: &Dict, kind: &str, region: usize, who: usize) {
    d.set("kind", kind);
    d.set("region", region as i32);
    d.set("who", who as i32);
}

#[wasm_bindgen]
impl Bridge {
    #[wasm_bindgen(constructor)]
    #[allow(clippy::new_without_default)]
    pub fn new() -> Bridge {
        Bridge { data: Data::load(), game: Game::new_game(), events: Vec::new() }
    }

    // ----- time and actions -----

    /// Advance the game by `dt` seconds.
    pub fn tick(&mut self, dt: f64) {
        let dt = dt.clamp(0.0, 1.0);
        self.game.step(&self.data, dt, &mut self.events);
    }

    /// Buy levels of hero `i`. `q` is how many; 0 or less means as many as you can afford.
    pub fn buy(&mut self, i: i32, q: i32) -> bool {
        self.ok_hero(i).is_some_and(|i| self.game.buy(i, qty(q), &mut self.events))
    }

    pub fn go_zone(&mut self, z: i32) {
        self.game.go_zone(&self.data, z.max(1) as u32, &mut self.events);
    }

    pub fn set_auto_advance(&mut self, on: bool) {
        self.game.auto_advance = on;
    }

    pub fn add_gold(&mut self, v: f64) {
        if v.is_finite() && v > 0.0 {
            self.game.gold += v;
            self.game.stats.gold_earned += v;
        }
    }

    /// Start over from zone 1.
    pub fn reset(&mut self) {
        self.game = Game::new_game();
        self.events.clear();
    }

    /// Mix in a random number from outside, so shinies differ from game to game.
    pub fn stir_random(&mut self, seed: i32) {
        self.game.stir_random(seed as u32);
    }

    /// Events since the last call, oldest first. Each is a dictionary with a "kind" key:
    /// spawned, critical (number, share), killed (gold, boss, count, lucky), shiny_appeared (number), shiny_beaten (number, first), points_found (points),
    /// gift_arrived, gift_opened (gift, amount), job_done (job), virus (number), tower_won (floor, points),
    /// roamer_near / roamer_fight (number), roamer_beaten (number, points), roamer_fled (number, left), zone_opened (zone), hero_joined (number),
    /// hero_evolved (from, number), boss_failed (auto_was_on), doubled (number),
    /// gym_opened / battle_started / battle_won (first) / battle_lost (region, who), league_reached (region),
    /// region_opened (region).
    pub fn take_events(&mut self) -> js_sys::Array {
        let out = js_sys::Array::new();
        for e in self.events.drain(..) {
            let d = Dict::new();
            match e {
                Event::Spawned => {
                    d.set("kind", "spawned");
                }
                Event::Critical { who, share } => {
                    d.set("kind", "critical");
                    d.set("number", who as i32);
                    d.set("share", share);
                }
                Event::ShinyAppeared(number) => {
                    d.set("kind", "shiny_appeared");
                    d.set("number", number as i32);
                }
                Event::ShinyBeaten { number, first } => {
                    d.set("kind", "shiny_beaten");
                    d.set("number", number as i32);
                    d.set("first", first);
                }
                Event::Killed { gold, boss, count, lucky } => {
                    d.set("lucky", lucky);
                    d.set("kind", "killed");
                    d.set("gold", gold);
                    d.set("boss", boss);
                    d.set("count", count);
                }
                Event::PointsFound(n) => {
                    d.set("kind", "points_found");
                    d.set("points", n);
                }
                Event::QuizNear => {
                    d.set("kind", "quiz_near");
                }
                Event::GiftArrived => {
                    d.set("kind", "gift_arrived");
                }
                Event::GiftOpened(gift) => {
                    let (what, amount) = match gift {
                        Gift::Nugget(gold) => ("nugget", gold),
                        Gift::XAttack => ("x_attack", mechanics::X_ATTACK_TIME),
                        Gift::Points(n) => ("points", n),
                    };
                    d.set("kind", "gift_opened");
                    d.set("gift", what);
                    d.set("amount", amount);
                }
                Event::JobDone(k) => {
                    d.set("kind", "job_done");
                    d.set("job", k as i32);
                }
                Event::Virus(number) => {
                    d.set("kind", "virus");
                    d.set("number", number as i32);
                }
                Event::Medal { kind, level } => {
                    d.set("kind", "medal");
                    d.set("medal", kind as i32);
                    d.set("level", level as i32);
                }
                Event::TowerWon { floor, points } => {
                    d.set("kind", "tower_won");
                    d.set("floor", floor as i32);
                    d.set("points", points);
                }
                Event::RoamerNear(number) => {
                    d.set("kind", "roamer_near");
                    d.set("number", number as i32);
                }
                Event::RoamerFight(number) => {
                    d.set("kind", "roamer_fight");
                    d.set("number", number as i32);
                }
                Event::RoamerBeaten { number, points } => {
                    d.set("kind", "roamer_beaten");
                    d.set("number", number as i32);
                    d.set("points", points);
                }
                Event::RoamerFled { number, left } => {
                    d.set("kind", "roamer_fled");
                    d.set("number", number as i32);
                    d.set("left", left);
                }
                Event::ZoneOpened(z) => {
                    d.set("kind", "zone_opened");
                    d.set("zone", z as i32);
                }
                Event::BossFailed { auto_was_on } => {
                    d.set("kind", "boss_failed");
                    d.set("auto_was_on", auto_was_on);
                }
                Event::Mastered(number) => {
                    d.set("kind", "mastered");
                    d.set("number", number as i32);
                }
                Event::BerryRipe(k) => {
                    d.set("kind", "berry_ripe");
                    d.set("plot", k as i32);
                }
                Event::TreatOver(f) => {
                    d.set("kind", "treat_over");
                    d.set("flavour", f as i32);
                }
                Event::Doubled(number) => {
                    d.set("kind", "doubled");
                    d.set("number", number as i32);
                }
                Event::HeroJoined(number) => {
                    d.set("kind", "hero_joined");
                    d.set("number", number as i32);
                }
                Event::HeroEvolved { from, to } => {
                    d.set("kind", "hero_evolved");
                    d.set("from", from as i32);
                    d.set("number", to as i32);
                }
                Event::GymOpened { region, who } => trainer_event(&d, "gym_opened", region, who),
                Event::BattleStarted { region, who } => trainer_event(&d, "battle_started", region, who),
                Event::BattleLost { region, who } => trainer_event(&d, "battle_lost", region, who),
                Event::BattleWon { region, who, first } => {
                    trainer_event(&d, "battle_won", region, who);
                    d.set("first", first);
                }
                Event::LeagueReached(region) => {
                    d.set("kind", "league_reached");
                    d.set("region", region as i32);
                }
                Event::RegionOpened(region) => {
                    d.set("kind", "region_opened");
                    d.set("region", region as i32);
                }
            }
            out.push(&d.0);
        }
        out
    }

    // ----- player -----

    pub fn gold(&self) -> f64 {
        self.game.gold
    }
    pub fn zone(&self) -> i32 {
        self.game.zone as i32
    }
    pub fn highest_zone(&self) -> i32 {
        self.game.highest as i32
    }
    pub fn kills(&self) -> i32 {
        self.game.kills as i32
    }
    pub fn kills_needed(&self) -> i32 {
        self.game.kills_needed() as i32
    }
    pub fn auto_advance(&self) -> bool {
        self.game.auto_advance
    }
    pub fn dps(&self) -> f64 {
        self.game.dps(&self.data)
    }

    // ----- the monster in front of you -----

    pub fn monster_hp(&self) -> f64 {
        self.game.monster.as_ref().map_or(0.0, |m| m.hp.max(0.0).ceil())
    }
    /// How much of its HP is left, from 0 to 1, for the bar.
    pub fn monster_hp_share(&self) -> f64 {
        self.game.monster.as_ref().map_or(0.0, |m| (m.hp / m.max).clamp(0.0, 1.0))
    }
    pub fn monster_max_hp(&self) -> f64 {
        self.game.monster.as_ref().map_or(1.0, |m| m.max)
    }
    pub fn monster_is_boss(&self) -> bool {
        self.game.monster.as_ref().is_some_and(|m| m.boss)
    }
    pub fn monster_is_dead(&self) -> bool {
        self.game.monster.as_ref().is_some_and(|m| m.dead > 0.0)
    }
    pub fn boss_time_left(&self) -> f64 {
        self.game.monster.as_ref().map_or(0.0, |m| m.timer.max(0.0))
    }
    pub fn boss_time_total(&self) -> f64 {
        let zone = if self.game.roaming { self.game.roam_time() } else { self.game.boss_time() };
        self.game.battle.map_or(zone, |b| self.game.battle_time(b.who))
    }
    /// Seconds until a trainer battle begins, 0 once it has.
    pub fn battle_intro(&self) -> f64 {
        self.game.monster.as_ref().map_or(0.0, |m| m.intro)
    }
    /// Pokédex number (1 to 1025) of the monster.
    pub fn monster_dex_number(&self) -> i32 {
        self.sp() as i32 + 1
    }
    /// Battle Points the creature on screen carries.
    pub fn monster_points(&self) -> f64 {
        self.game.points_on_show()
    }
    pub fn monster_is_shiny(&self) -> bool {
        self.game.monster.as_ref().is_some_and(|m| m.shiny)
    }
    pub fn monster_name(&self) -> String {
        let name = match self.game.battle {
            Some(b) if b.region == TOWER => self.data.dex[self.sp()].name.clone(),
            Some(b) => format!("{}'s {}", self.data.regions[b.region].trainers[b.who].name, self.data.dex[self.sp()].name),
            None if self.game.roaming => self.data.dex[self.sp()].name.clone(),
            None if self.monster_is_shiny() => format!("Shiny {}", self.data.display_name(self.game.zone)),
            None => self.data.display_name(self.game.zone),
        };
        String::from(name.as_str())
    }
    pub fn monster_types(&self) -> Vec<i32> {
        self.data.dex[self.sp()].types.iter().map(|&t| t as i32).collect()
    }
    pub fn monster_stage(&self) -> i32 {
        self.data.dex[self.sp()].stage as i32
    }
    pub fn monster_family(&self) -> i32 {
        self.data.dex[self.sp()].family as i32
    }
    pub fn monster_legendary(&self) -> bool {
        self.data.dex[self.sp()].legendary
    }

    // ----- zones -----

    pub fn is_boss_zone(&self, z: i32) -> bool {
        rules::is_boss(z.max(1) as u32)
    }
    /// Main type of the creature on zone `z`, for colouring the zone strip.
    pub fn zone_main_type(&self, z: i32) -> i32 {
        self.data.dex[self.data.dex_of(z.max(1) as u32)].types[0] as i32
    }

    // ----- types -----

    pub fn type_count(&self) -> i32 {
        rules::TYPES as i32
    }
    /// Whether the player has reached the generation this type first appears in.
    pub fn type_visible(&self, t: i32) -> bool {
        ok_type(t).is_some_and(|t| TYPE_REGION[t] <= self.data.region_of(self.game.highest))
    }
    /// The region (0 = Kanto) in which a type first appears.
    pub fn type_region(&self, t: i32) -> i32 {
        ok_type(t).map_or(-1, |t| TYPE_REGION[t] as i32)
    }
    pub fn type_name(&self, t: i32) -> String {
        String::from(ok_type(t).map_or("", |t| rules::TYPE_NAMES[t]))
    }
    pub fn type_colour(&self, t: i32) -> String {
        ok_type(t).map_or("#888888", |t| rules::TYPE_COLOURS[t]).into()
    }

    // ----- heroes, by position 0 (the Trainer) to hero_count() - 1 -----

    pub fn hero_count(&self) -> i32 {
        self.game.heroes.len() as i32
    }
    /// Pokédex number, 0 for the Trainer.
    pub fn hero_number(&self, i: i32) -> i32 {
        self.ok_hero(i).map_or(0, |i| self.game.heroes[i].number as i32)
    }
    /// Name for a Pokédex number (0: the Trainer).
    pub fn name_of(&self, number: i32) -> String {
        let c = u32::try_from(number).ok().filter(|&n| n as usize <= self.data.dex.len()).and_then(|n| self.data.creature(n));
        String::from(c.map_or(rules::TRAINER_NAME, |c| c.name.as_str()))
    }
    pub fn hero_types(&self, i: i32) -> Vec<i32> {
        self.ok_hero(i)
            .and_then(|i| self.data.creature(self.game.heroes[i].number))
            .map_or_else(Vec::new, |c| c.types.iter().map(|&t| t as i32).collect())
    }
    pub fn hero_level(&self, i: i32) -> i32 {
        self.ok_hero(i).map_or(0, |i| self.game.heroes[i].level as i32)
    }
    /// Damage per second before effectiveness, with upgrades.
    pub fn hero_dps(&self, i: i32) -> f64 {
        self.ok_hero(i).map_or(0.0, |i| self.game.hero_dps(&self.data, i))
    }
    /// Damage a level adds, before effectiveness.
    pub fn hero_next_level_gain(&self, i: i32) -> f64 {
        self.ok_hero(i).map_or(0.0, |i| self.game.next_level_gain(&self.data, i))
    }
    /// How well the hero hits the current monster: 2, 4, 1, 0.5, 0.25...
    pub fn hero_effectiveness(&self, i: i32) -> f64 {
        self.ok_hero(i).map_or(1.0, |i| self.data.hero_effectiveness(self.game.heroes[i].number, self.sp()))
    }
    /// Price of buying `q` levels (0 or less: as many as affordable).
    pub fn hero_price(&self, i: i32, q: i32) -> f64 {
        self.ok_hero(i).map_or(0.0, |i| self.game.bulk(i, qty(q)).1)
    }
    /// Number of levels `q` would buy (useful for Max).
    pub fn hero_levels_for(&self, i: i32, q: i32) -> i32 {
        self.ok_hero(i).map_or(0, |i| self.game.bulk(i, qty(q)).0 as i32)
    }
    /// What the Trainer's levels add to the whole team's damage, in percent.
    pub fn trainer_boost(&self) -> f64 {
        (self.game.trainer_mult() - 1.0) * 100.0
    }
    /// True once after loading a save from before moves and gyms, whose levels were turned back into gold.
    pub fn take_refunded(&mut self) -> bool {
        std::mem::take(&mut self.game.refunded)
    }

    // ----- moves: numbered as in data/moves.json; the Trainer has none -----

    /// Every move the hero can learn, lowest level first.
    pub fn hero_moves(&self, i: i32) -> Vec<i32> {
        let Some(i) = self.ok_hero(i) else { return Vec::new() };
        self.game.heroes[i].learns(&self.data).iter().map(|l| l.1 as i32).collect()
    }
    /// How many moves the hero knows from its earlier forms.
    pub fn inherited_moves(&self, i: i32) -> i32 {
        self.ok_hero(i).and_then(|i| self.data.creature(self.game.heroes[i].number)).map_or(0, |c| c.inherited.len() as i32)
    }
    /// What kind of upgrade it is: 0 the hero's own damage, 1 the whole team, 2 gold.
    pub fn move_kind(&self, m: i32) -> i32 {
        self.ok_move(m).map_or(0, |m| match self.data.moves[m as usize].kind {
            MoveKind::Attack(_) => 0,
            MoveKind::Team => 1,
            MoveKind::Gold => 2,
        })
    }
    pub fn move_name(&self, m: i32) -> String {
        String::from(self.ok_move(m).map_or("", |m| self.data.moves[m as usize].name.as_str()))
    }
    /// Whether hero `i` gets the bonus for an attack of its own type.
    pub fn move_same_type(&self, i: i32, m: i32) -> bool {
        self.ok_hero(i).zip(self.ok_move(m)).is_some_and(|(i, m)| self.data.same_type(self.game.heroes[i].number, m))
    }
    /// What learning it does for hero `i`: "+90% Damage".
    pub fn move_text(&self, i: i32, m: i32) -> String {
        let number = self.hero_number(i) as u32;
        let text = self.ok_move(m).map_or(String::new(), |m| match self.data.moves[m as usize].kind {
            MoveKind::Attack(_) => {
                let more = format!("+{:.0}% Damage", (self.data.move_mult(number, m) - 1.0) * 100.0);
                if self.data.same_type(number, m) { format!("{more}\nSame Type: x{} Power", rules::SAME_TYPE) } else { more }
            }
            MoveKind::Team => format!("Whole Team +{:.0}% Damage", (rules::TEAM_MOVE - 1.0) * 100.0),
            MoveKind::Gold => format!("+{:.0}% Gold", (rules::GOLD_MOVE - 1.0) * 100.0),
        });
        String::from(text.as_str())
    }
    /// Hero level needed to learn it.
    pub fn move_level(&self, i: i32, m: i32) -> i32 {
        self.ok_hero(i).zip(self.ok_move(m)).and_then(|(i, m)| self.game.move_level(&self.data, i, m)).unwrap_or(0) as i32
    }
    pub fn move_price(&self, i: i32, m: i32) -> f64 {
        self.ok_hero(i).map_or(0.0, |k| self.game.upgrade_price(k, self.move_level(i, m) as u32))
    }
    pub fn knows_move(&self, i: i32, m: i32) -> bool {
        self.ok_hero(i).zip(self.ok_move(m)).is_some_and(|(i, m)| self.game.heroes[i].knows(m))
    }
    pub fn can_learn(&self, i: i32, m: i32) -> bool {
        self.ok_hero(i).zip(self.ok_move(m)).is_some_and(|(i, m)| self.game.can_learn(&self.data, i, m))
    }
    pub fn learn(&mut self, i: i32, m: i32) -> bool {
        self.ok_hero(i).zip(self.ok_move(m)).is_some_and(|(i, m)| self.game.learn(&self.data, i, m))
    }

    /// Upgrades that can be bought now, and buying all of them, the cheapest first (returns how many).
    pub fn upgrades_ready(&self) -> i32 {
        self.game.upgrades_ready(&self.data) as i32
    }
    pub fn learn_all(&mut self) -> i32 {
        self.game.learn_all(&self.data) as i32
    }

    /// How often this creature lands a critical hit, from 0 to 1.
    pub fn critical_chance(&self, number: i32) -> f64 {
        self.ok_number(number).map_or(0.0, |n| self.data.critical_chance(n))
    }
    /// Where the top of its head is in its picture: percent across, percent down, and half the crown's width in
    /// percent of the picture's longer side.
    pub fn crown(&self, number: i32) -> Vec<f32> {
        self.ok_number(number).map_or(vec![50.0, 0.0, 13.0], |n| self.data.crowns[n as usize - 1].to_vec())
    }

    // ----- the party -----

    /// The party, as positions in the list of heroes.
    pub fn party(&self) -> Vec<i32> {
        self.game.party.iter().map(|&i| i as i32).collect()
    }
    pub fn party_size(&self) -> i32 {
        rules::PARTY as i32
    }
    pub fn party_boost(&self) -> i32 {
        self.game.party_boost() as i32
    }
    /// Fill the party with the strongest against the creature in front of you. False during a battle.
    pub fn best_party(&mut self) -> bool {
        self.game.best_party(&self.data)
    }
    /// Put a hero in the party or take it out. False if the party is full, it is the Trainer, or a battle is on.
    pub fn toggle_party(&mut self, i: i32) -> bool {
        self.ok_hero(i).is_some_and(|i| self.game.toggle_party(i))
    }

    // ----- the Trainer's upgrades: one at level 0, then one every 1,000 levels -----

    pub fn trainer_boosts(&self) -> i32 {
        self.game.trainer_boosts as i32
    }
    pub fn trainer_boost_level(&self, k: i32) -> i32 {
        self.game.trainer_boost(k.max(0) as u32).0 as i32
    }
    pub fn trainer_boost_price(&self, k: i32) -> f64 {
        self.game.trainer_boost(k.max(0) as u32).1
    }
    pub fn trainer_boost_text(&self) -> String {
        String::from(format!("Whole Team x{:.0} Damage", rules::TRAINER_BOOST).as_str())
    }
    pub fn can_buy_trainer_boost(&self) -> bool {
        self.game.can_buy_trainer_boost()
    }
    pub fn buy_trainer_boost(&mut self) -> bool {
        self.game.buy_trainer_boost()
    }

    // ----- ascension and held items -----

    /// Battle Points owned. Only these can be spent and raise damage.
    pub fn points(&self) -> f64 {
        self.game.bp
    }
    /// Battle Points that ascending now would add.
    pub fn points_waiting(&self) -> f64 {
        self.game.bp_waiting()
    }
    /// How often a Big creature carries points, in percent.
    pub fn points_chance(&self) -> f64 {
        self.game.bp_chance() * 100.0
    }
    /// The zone to beat for one more.
    pub fn points_next_zone(&self) -> i32 {
        self.game.bp_next_zone() as i32
    }
    /// Damage each unspent point adds, in percent.
    pub fn point_percent(&self) -> f64 {
        rules::BP_HELD * 100.0
    }
    pub fn ascensions(&self) -> i32 {
        self.game.ascensions as i32
    }
    /// Beat this zone first, whatever is waiting (0 = no matter): twice what the Max Repel skipped.
    pub fn ascend_after(&self) -> i32 {
        self.game.ascend_after() as i32
    }
    pub fn can_ascend(&self) -> bool {
        self.game.can_ascend()
    }
    /// Where the next journey starts.
    pub fn start_zone(&self) -> i32 {
        self.game.start_zone() as i32
    }
    /// Start again and own the waiting points. False if there are none, or during a battle.
    pub fn ascend(&mut self) -> bool {
        let ok = self.game.ascend(&self.data);
        if ok {
            self.events.clear();
        }
        ok
    }
    pub fn item_count(&self) -> i32 {
        rules::ITEMS as i32
    }
    pub fn item_name(&self, i: i32) -> String {
        let name = match i as usize {
            rules::LIFE_ORB => "Life Orb",
            rules::AMULET_COIN => "Amulet Coin",
            rules::SCOPE_LENS => "Scope Lens",
            rules::MAX_REPEL => "Max Repel",
            rules::FOCUS_BAND => "Focus Band",
            rules::POWER_HERB => "Power Herb",
            rules::SHINY_CHARM => "Shiny Charm",
            rules::EXPERT_BELT => "Expert Belt",
            rules::LUCKY_EGG => "Lucky Egg",
            rules::LUCK_INCENSE => "Luck Incense",
            rules::QUICK_CLAW => "Quick Claw",
            rules::DESTINY_KNOT => "Destiny Knot",
            rules::EXP_SHARE => "Exp. Share",
            _ => "Macho Brace",
        };
        String::from(name)
    }
    /// What the item does at a level, or what one level adds (`each`).
    pub fn item_text(&self, i: i32, each: bool) -> String {
        let Some(i) = ok_item(i) else { return String::new() };
        let x = if each { rules::ITEM_ADDS[i] } else { self.game.item(i) };
        let percent = format_number((x * 100.0).round());
        let text = match i {
            rules::LIFE_ORB => format!("+{percent}% Damage"),
            rules::AMULET_COIN => format!("+{percent}% Gold"),
            rules::SCOPE_LENS => format!("+{percent}% Critical Damage"),
            rules::MAX_REPEL if each => format!("Start {x:.0} Zones Further On"),
            rules::MAX_REPEL => format!("Start At Zone {} After Ascending", format_number(self.game.start_zone() as f64)),
            rules::FOCUS_BAND => format!("+{x:.0}s To Beat Big Ones And Trainers"),
            rules::POWER_HERB => format!("Berries Ripen {percent}% Sooner"),
            rules::SHINY_CHARM => format!("+{percent}% Shiny Chance"),
            rules::EXPERT_BELT => format!("-{percent}% HP For Big Ones And Trainers"),
            rules::LUCKY_EGG => format!("-{percent}% On All Gold Prices"),
            rules::LUCK_INCENSE => format!("{percent}% Chance Of x10 Gold"),
            rules::EXP_SHARE => format!("+{x:.0} Poké Job{} At A Time", if x == 1.0 { "" } else { "s" }),
            rules::QUICK_CLAW => format!("{x:.0} Win{} Fewer Per Zone", if x == 1.0 { "" } else { "s" }),
            _ => {
                // These multiply with every level
                let times = (1.0 + rules::ITEM_ADDS[i]).powf(if each { 1.0 } else { self.game.items[i] });
                let what = if i == rules::DESTINY_KNOT { "Chance That Big Ones Carry BP" } else { "BP Carried By Big Ones" };
                format!("x{times:.2} {what}")
            }
        };
        String::from(text.as_str())
    }
    pub fn item_level(&self, i: i32) -> f64 {
        ok_item(i).map_or(0.0, |i| self.game.items[i])
    }
    pub fn item_is_done(&self, i: i32) -> bool {
        ok_item(i).is_some_and(|i| self.game.items[i] >= self.game.item_max(i))
    }
    pub fn item_levels_for(&self, i: i32, q: i32) -> f64 {
        ok_item(i).map_or(0.0, |i| self.game.item_bulk(i, qty(q)).0)
    }
    pub fn item_price(&self, i: i32, q: i32) -> f64 {
        ok_item(i).map_or(0.0, |i| self.game.item_bulk(i, qty(q)).1)
    }
    pub fn buy_item(&mut self, i: i32, q: i32) -> bool {
        ok_item(i).is_some_and(|i| self.game.buy_item(i, qty(q)))
    }

    // ----- weather and abilities -----

    /// 0 to 6 (see `weather_name`), or -1 before there is any.
    pub fn weather(&self) -> i32 {
        let w = self.game.weather_now();
        if w < WEATHERS { w as i32 } else { -1 }
    }
    pub fn weather_name(&self, w: i32) -> String {
        String::from(mechanics::WEATHER_NAMES.get(w as usize).copied().unwrap_or(""))
    }
    pub fn weather_types(&self, w: i32) -> Vec<i32> {
        mechanics::WEATHER_TYPES.get(w as usize).map_or_else(Vec::new, |t| t.iter().map(|&t| t as i32).collect())
    }
    pub fn weather_percent(&self) -> i32 {
        ((self.game.weather_boost() - 1.0) * 100.0).round() as i32
    }
    /// Pokédex number of the party member that brings the weather, or 0.
    pub fn weather_from(&self) -> i32 {
        self.game.weather_from().map_or(0, |(i, _)| self.game.heroes[i].number as i32)
    }
    /// Seconds until it can change (with the next creature).
    pub fn weather_left(&self) -> f64 {
        self.game.weather_left.max(0.0)
    }
    pub fn ability_name(&self, number: i32) -> String {
        String::from(self.ok_number(number).and_then(|n| self.data.ability(n)).map_or("", |a| a.name.as_str()))
    }
    /// What it does: "x2 Damage In Rain".
    pub fn ability_text(&self, number: i32) -> String {
        let percent = |x: f64| ((x - 1.0) * 100.0).round();
        let text = self.ok_number(number).and_then(|n| self.data.ability(n)).map_or(String::new(), |a| match a.kind {
            AbilityKind::Power(x) if x >= 2.0 => format!("x{x:.0} Damage"),
            AbilityKind::Power(x) => format!("+{}% Damage", percent(x)),
            AbilityKind::Adapt => format!("Moves Of Its Own Type Count x{} Instead Of x1.5", mechanics::ADAPT_POWER),
            AbilityKind::Crit => "x2 Critical Chance".into(),
            AbilityKind::Wide => "No Type Resists It".into(),
            AbilityKind::In(w) => format!("x2 Damage In {}", mechanics::WEATHER_NAMES[w]),
            AbilityKind::Brings(w) => format!("Brings {} While In Your Party", mechanics::WEATHER_NAMES[w]),
            AbilityKind::Team => format!("Whole Team +{}% Damage", percent(mechanics::TEAM_ABILITY)),
            AbilityKind::Gold => format!("+{}% Gold", percent(mechanics::GOLD_ABILITY)),
            AbilityKind::Big => format!("+{}% Damage Against Big Ones And Trainers", percent(mechanics::BIG_ABILITY)),
            AbilityKind::Pinch => format!("x2 Damage In The Last {} Seconds Against Big Ones And Trainers", mechanics::LATE),
        });
        String::from(text.as_str())
    }
    /// Whether hero `i`'s ability is doing something right now (always, for most).
    pub fn ability_works(&self, i: i32) -> bool {
        let Some(i) = self.ok_hero(i) else { return false };
        let h = &self.game.heroes[i];
        if h.level == 0 || h.away {
            return false;
        }
        let b = self.game.boosts(&self.data);
        match h.ability {
            Some(AbilityKind::In(w)) => b.weather == w,
            Some(AbilityKind::Big) => b.big,
            Some(AbilityKind::Brings(_)) => self.game.weather_from().is_some_and(|x| x.0 == i),
            Some(AbilityKind::Pinch) => b.late,
            Some(AbilityKind::Wide) => h.type_factor(&self.data, &std::array::from_fn(|t| self.data.effectiveness(t, self.sp()))) == 1.0,
            _ => true,
        }
    }

    // ----- Mega Evolution, Pokérus -----

    pub fn has_key_stone(&self) -> bool {
        self.game.has_key_stone()
    }
    pub fn can_mega(&self, i: i32) -> bool {
        self.ok_hero(i).is_some_and(|i| self.game.can_mega(&self.data, i))
    }
    /// Whether this creature has a Mega form at all.
    pub fn has_mega(&self, number: i32) -> bool {
        self.ok_number(number).is_some_and(|n| self.data.dex[n as usize - 1].mega)
    }
    pub fn is_mega(&self, i: i32) -> bool {
        self.ok_hero(i).is_some_and(|i| self.game.heroes[i].mega)
    }
    pub fn megas_at_once(&self) -> i32 {
        self.game.megas_at_once() as i32
    }
    // ----- balls -----

    pub fn ball_kinds(&self) -> i32 {
        mechanics::BALLS.len() as i32
    }
    pub fn ball_name(&self, kind: i32) -> String {
        mechanics::BALLS.get(kind as usize).map_or(String::new(), |b| b.0.into())
    }
    pub fn ball_boost(&self, kind: i32) -> f64 {
        mechanics::BALLS.get(kind as usize).map_or(1.0, |b| b.2)
    }
    /// All you have, and the ones no monster has yet.
    pub fn balls(&self, kind: i32) -> i32 {
        if (0..self.ball_kinds()).contains(&kind) { self.game.balls(kind as usize) as i32 } else { 0 }
    }
    pub fn balls_free(&self, kind: i32) -> i32 {
        if (0..self.ball_kinds()).contains(&kind) { self.game.balls_free(kind as usize) as i32 } else { 0 }
    }
    /// The ball this trainer gives, or -1.
    pub fn ball_from(&self, who: i32) -> i32 {
        mechanics::BALLS.iter().position(|b| b.1 as i32 == who).map_or(-1, |k| k as i32)
    }
    /// The ball a monster has, or -1.
    pub fn hero_ball(&self, i: i32) -> i32 {
        self.ok_hero(i).map_or(-1, |i| self.game.heroes[i].ball as i32 - 1)
    }
    pub fn can_give_ball(&self, i: i32, kind: i32) -> bool {
        kind >= 0 && self.ok_hero(i).is_some_and(|i| self.game.can_give_ball(i, kind as usize))
    }
    pub fn give_ball(&mut self, i: i32, kind: i32) -> bool {
        kind >= 0 && self.ok_hero(i).is_some_and(|i| self.game.give_ball(i, kind as usize))
    }

    pub fn mega_boost(&self) -> i32 {
        mechanics::MEGA_BOOST as i32
    }
    pub fn toggle_mega(&mut self, i: i32) -> bool {
        self.ok_hero(i).is_some_and(|i| self.game.toggle_mega(&self.data, i))
    }
    pub fn has_virus(&self, i: i32) -> bool {
        self.ok_hero(i).is_some_and(|i| self.game.heroes[i].virus)
    }
    pub fn is_away(&self, i: i32) -> bool {
        self.ok_hero(i).is_some_and(|i| self.game.heroes[i].away)
    }

    // ----- natures and berries -----

    /// Hero `i`'s nature, or "" for the Trainer.
    pub fn nature_name(&self, i: i32) -> String {
        let n = self.ok_hero(i).map_or(mechanics::NO_NATURE, |i| self.game.heroes[i].nature);
        String::from(mechanics::NATURES.get(n as usize).copied().unwrap_or(""))
    }
    /// The flavour it likes: 0 to 4, or 5 for none.
    pub fn flavour_of(&self, i: i32) -> i32 {
        self.ok_hero(i).and_then(|i| self.game.heroes[i].flavour()).unwrap_or(mechanics::FLAVOURS.len()) as i32
    }
    pub fn flavour_name(&self, f: i32) -> String {
        String::from(mechanics::FLAVOURS.get(f as usize).copied().unwrap_or(""))
    }
    /// What its nature does.
    pub fn nature_text(&self, i: i32) -> String {
        let Some(i) = self.ok_hero(i) else { return String::new() };
        let h = &self.game.heroes[i];
        let percent = |x: f64| ((x - 1.0) * 100.0).round();
        let text = match h.flavour() {
            Some(mechanics::SPICY) => format!("+{}% Damage", percent(mechanics::NATURE_POWER)),
            Some(mechanics::SOUR) => format!("+{}% Damage Against Big Ones And Trainers", percent(mechanics::NATURE_BIG)),
            Some(mechanics::DRY) => format!("+{}% Damage When The Weather Is Good For Its Type", percent(mechanics::NATURE_WEATHER)),
            Some(mechanics::BITTER) => format!("+{}% Gold While In Your Party", (mechanics::NATURE_GOLD * 100.0).round()),
            Some(_) => format!("x{} Critical Chance", mechanics::NATURE_CRIT.0 as f64 / mechanics::NATURE_CRIT.1 as f64),
            None => "Does Nothing, Like In The Games".into(),
        };
        String::from(text.as_str())
    }
    /// How often hero `i` lands a critical hit, from 0 to 1.
    pub fn hero_critical(&self, i: i32) -> f64 {
        self.ok_hero(i).map_or(0.0, |i| self.game.heroes[i].critical_chance(&self.data))
    }
    pub fn has_patch(&self) -> bool {
        self.game.has_patch()
    }
    pub fn plots(&self) -> i32 {
        mechanics::PLOTS as i32
    }
    /// What grows in plot `k` (-1 for nothing), and the seconds until it is ripe.
    pub fn plot_berry(&self, k: i32) -> i32 {
        self.game.patch.get(k as usize).and_then(|p| p.berry).map_or(-1, |b| b as i32)
    }
    pub fn plot_left(&self, k: i32) -> f64 {
        self.game.patch.get(k as usize).map_or(0.0, |p| p.left)
    }
    pub fn berry_kinds(&self) -> i32 {
        mechanics::BERRIES.len() as i32
    }
    pub fn berry_name(&self, b: i32) -> String {
        String::from(mechanics::BERRIES.get(b as usize).map_or("", |x| x.0))
    }
    pub fn berry_hours(&self, b: i32) -> i32 {
        mechanics::BERRIES.get(b as usize).map_or(0, |x| x.1 as i32)
    }
    /// How long berries take now, compared with no Power Herb.
    pub fn berry_time(&self) -> f64 {
        self.game.berry_time()
    }
    pub fn berry_text(&self, b: i32) -> String {
        let minutes = |s: f64| (s / 60.0).round();
        let text = match b as usize {
            mechanics::LEPPA => "A mystery gift comes right away.".into(),
            mechanics::PINAP => format!("x{:.0} gold for {} minutes.", mechanics::PINAP_GOLD, minutes(mechanics::PINAP_TIME)),
            f => format!("Every monster that likes {} food does +{:.0}% damage for {} minutes.", mechanics::FLAVOURS.get(f).map_or("", |x| x).to_lowercase(), (mechanics::TREAT - 1.0) * 100.0, minutes(mechanics::TREAT_TIME)),
        };
        String::from(text.as_str())
    }
    pub fn plant(&mut self, k: i32, berry: i32) -> bool {
        self.game.plant(k as usize, berry as usize)
    }
    /// Eat the ripe berry of plot `k`. Returns which one it was, or -1.
    pub fn eat(&mut self, k: i32) -> i32 {
        self.game.eat(k as usize).map_or(-1, |b| b as i32)
    }
    /// How many berries are ripe.
    pub fn berries_ripe(&self) -> i32 {
        self.game.patch.iter().filter(|p| p.berry.is_some() && p.left <= 0.0).count() as i32
    }
    /// Seconds a flavour still works; 5 is the Pinap's gold.
    pub fn treat_left(&self, f: i32) -> f64 {
        self.game.treats.get(f as usize).copied().unwrap_or(0.0)
    }

    // ----- mystery gifts -----

    pub fn gifts(&self) -> i32 {
        self.game.gifts as i32
    }
    pub fn open_gift(&mut self) -> bool {
        self.game.open_gift(&self.data, &mut self.events).is_some()
    }
    /// Seconds of double damage left.
    pub fn x_attack_left(&self) -> f64 {
        self.game.x_attack
    }

    // ----- Poké Jobs -----

    pub fn has_jobs(&self) -> bool {
        self.game.has_jobs()
    }
    pub fn job_count(&self) -> i32 {
        self.game.jobs.len() as i32
    }
    /// Everything about a job: "type", "hours", "points" (pays Battle Points), "name" (a number to pick words with),
    /// "state" (0 on offer, 1 away, 2 back), "left" (seconds), "team" (Pokédex numbers of who is there), "right" (how
    /// many of them have the type), "pay" and "best" (what they bring, and the most it can be).
    pub fn job(&self, k: i32) -> js_sys::Object {
        let d = Dict::new();
        let Some(j) = usize::try_from(k).ok().and_then(|k| self.game.jobs.get(k)) else { return d.0 };
        let k = k as usize;
        let open = j.team.is_empty();
        let team = &j.team;
        let numbers: Vec<i32> = team.iter().map(|&i| self.game.heroes[i].number as i32).collect();
        let right = team.iter().filter(|&&i| self.data.creature(self.game.heroes[i].number).is_some_and(|c| c.types.contains(&j.wants))).count();
        d.set("type", j.wants as i32);
        d.set("hours", mechanics::JOB_HOURS[j.length] as i32);
        d.set("points", j.points);
        d.set("egg", j.egg);
        d.set("name", j.name as i32);
        d.set("state", if open { 0i32 } else if j.left > 0.0 { 1 } else { 2 });
        d.set("left", j.left);
        d.set("team", numbers);
        d.set("right", right as i32);
        d.set("pay", self.game.job_pay(&self.data, k, j.worth));
        d.set("best", self.game.job_pay(&self.data, k, 1.0));
        d.0
    }
    /// Who could go, by their place in the list: only the right type, the ones you miss least first.
    pub fn job_candidates(&self, k: i32) -> Vec<i32> {
        usize::try_from(k).map_or_else(|_| Vec::new(), |k| self.game.job_candidates(&self.data, k).iter().map(|&i| i as i32).collect())
    }
    /// The most jobs there can be at a time.
    pub fn job_most(&self) -> i32 {
        mechanics::JOBS as i32 + rules::ITEM_MAX[rules::EXP_SHARE] as i32
    }
    /// Who on your team is from the same family (Pokédex numbers).
    pub fn family_on_team(&self, number: i32) -> Vec<i32> {
        let Some(n) = self.ok_number(number) else { return Vec::new() };
        let family = self.data.dex[n as usize - 1].family;
        self.game.heroes.iter().filter(|h| self.data.creature(h.number).is_some_and(|c| c.family == family)).map(|h| h.number as i32).collect()
    }
    /// How many can go on one job.
    pub fn job_size(&self) -> i32 {
        mechanics::JOB_TEAM as i32
    }
    /// What these would bring.
    pub fn job_pay(&self, k: i32, team: Vec<i32>) -> f64 {
        let team = self.places(&team);
        match usize::try_from(k) {
            Ok(k) if k < self.game.jobs.len() => self.game.job_pay(&self.data, k, self.game.job_worth(&team)),
            _ => 0.0,
        }
    }
    pub fn send_job(&mut self, k: i32, team: Vec<i32>) -> bool {
        let team = self.places(&team);
        usize::try_from(k).is_ok_and(|k| self.game.send_job(&self.data, k, &team))
    }
    /// Take what they brought: "gold", "points" and "hatched" (a Pokédex number, or 0). Empty if they are not back.
    pub fn finish_job(&mut self, k: i32) -> js_sys::Object {
        let d = Dict::new();
        if let Some((gold, points, hatched)) = usize::try_from(k).ok().and_then(|k| self.game.finish_job(&self.data, k)) {
            d.set("gold", gold);
            d.set("points", points);
            d.set("hatched", hatched as i32);
        }
        d.0
    }
    /// How many Eggs this creature's family hatched from, and what each adds in percent.
    pub fn eggs_of(&self, number: i32) -> i32 {
        self.ok_number(number).map_or(0, |n| self.game.eggs_of(self.data.dex[n as usize - 1].family) as i32)
    }
    pub fn egg_percent(&self) -> i32 {
        (mechanics::EGG_BOOST * 100.0).round() as i32
    }

    // ----- Who's That Pokémon, and tired Big ones -----

    /// Four Pokédex numbers to choose from, then the right one. Empty if it is not time yet.
    pub fn quiz(&self) -> Vec<i32> {
        self.game.quiz(&self.data).map_or_else(Vec::new, |(right, all)| all.iter().chain([&right]).map(|&n| n as i32).collect())
    }
    /// The gold for a right answer, or 0.
    pub fn answer_quiz(&mut self, number: i32) -> f64 {
        self.game.answer_quiz(&self.data, number.max(0) as u32).map_or(0.0, |x| x.1)
    }
    pub fn quiz_streak(&self) -> i32 {
        self.game.stats.streak as i32
    }
    /// HP the Big creature in the way has lost because you are stuck at it, in percent.
    pub fn tired_percent(&self) -> i32 {
        (self.game.tired() * 100.0).floor() as i32
    }
    /// The same for a region's gym leaders and Elite Four.
    pub fn trainers_tired_percent(&self, r: i32) -> i32 {
        (self.game.tired_trainers(&self.data, r.max(0) as usize) * 100.0).floor() as i32
    }
    /// How many jobs are done and wait to be collected.
    pub fn jobs_done(&self) -> i32 {
        self.game.jobs.iter().filter(|j| !j.team.is_empty() && j.left <= 0.0).count() as i32
    }

    // ----- Pokédex -----

    pub fn registered(&self) -> i32 {
        self.game.registered(&self.data) as i32
    }
    /// What all of them add to the whole team's damage, in percent.
    pub fn dex_percent(&self) -> f64 {
        (self.game.dex_mult(&self.data) - 1.0) * 100.0
    }
    pub fn types_of(&self, number: i32) -> Vec<i32> {
        self.ok_number(number).map_or_else(Vec::new, |n| self.data.dex[n as usize - 1].types.iter().map(|&t| t as i32).collect())
    }
    /// Types that hit this creature at least twice as hard.
    pub fn weak_to(&self, number: i32) -> Vec<i32> {
        let Some(n) = self.ok_number(number) else { return Vec::new() };
        (0..rules::TYPES).filter(|&t| self.data.effectiveness(t, n as usize - 1) >= 2.0).map(|t| t as i32).collect()
    }
    /// The level at which every monster gets a boost, and how much its damage is multiplied.
    pub fn master_level(&self) -> i32 {
        rules::MASTER_LEVEL as i32
    }
    pub fn master_boost(&self) -> i32 {
        rules::MASTER_BOOST as i32
    }
    /// For its Pokédex page: "category", "height" (m), "weight" (kg), "text", "from" (who it evolves from, or 0) and
    /// "into" (Pokédex numbers).
    pub fn about(&self, number: i32) -> js_sys::Object {
        let d = Dict::new();
        let Some(n) = self.ok_number(number) else { return d.0 };
        let (category, height, weight) = &self.data.about[n as usize - 1];
        d.set("category", category.as_str());
        d.set("height", *height);
        d.set("weight", *weight);
        d.set("text", self.data.descriptions.get(n as usize - 1).copied().unwrap_or(""));
        d.set("from", self.data.dex[n as usize - 1].evolves_from as i32);
        let into: Vec<i32> = (1..=self.data.dex.len()).filter(|&k| self.data.dex[k - 1].evolves_from == n).map(|k| k as i32).collect();
        d.set("into", into);
        d.0
    }
    /// Base Attack (the better of the two) and Speed.
    pub fn base_stats(&self, number: i32) -> Vec<i32> {
        self.ok_number(number).map_or(vec![0, 0], |n| {
            let c = &self.data.dex[n as usize - 1];
            vec![c.attack as i32, c.speed as i32]
        })
    }
    pub fn is_legendary(&self, number: i32) -> bool {
        self.ok_number(number).is_some_and(|n| self.data.dex[n as usize - 1].legendary)
    }
    pub fn first_number(&self, r: i32) -> i32 {
        ok_trainer(r, 0).map_or(1, |(r, _)| self.data.region_start(r) as i32)
    }

    // ----- Battle Tower -----

    pub fn has_tower(&self) -> bool {
        self.game.has_tower()
    }
    pub fn tower_floors(&self) -> i32 {
        self.game.tower as i32
    }
    pub fn in_tower(&self) -> bool {
        self.game.battle.is_some_and(|b| b.region == TOWER)
    }
    /// Pokédex numbers of the next floor's team.
    pub fn tower_team(&self) -> Vec<i32> {
        self.data.tower_team(self.game.tower + 1).iter().map(|x| x.0 as i32).collect()
    }
    pub fn tower_points(&self) -> f64 {
        self.data.tower_points(self.game.tower + 1)
    }
    /// Whether the next floor has a Tower Tycoon.
    pub fn tower_tycoon(&self) -> bool {
        (self.game.tower + 1) % mechanics::TYCOON == 0
    }
    pub fn fight_tower(&mut self) -> bool {
        self.game.fight_tower(&self.data, &mut self.events)
    }

    // ----- getting ready for a battle: region 0 to 8, 9 for the tower, 10 for a roaming legendary -----

    /// Pokédex numbers of everyone there.
    pub fn foes(&self, r: i32, who: i32) -> Vec<i32> {
        self.foes_of(r, who).iter().map(|x| x.0 as i32).collect()
    }
    /// About how many seconds your party needs, and how many there are.
    pub fn estimate(&self, r: i32, who: i32) -> Vec<f64> {
        let time = if r == ROAMER as i32 { self.game.roam_time() } else { self.game.battle_time(if r == TOWER as i32 { 0 } else { who.max(0) as usize }) };
        vec![self.game.seconds_for(&self.data, r.max(0) as usize, &self.foes_of(r, who)).min(1e6), time]
    }
    /// Fill the party with the best against them. For the league (`who` = 8) against all five teams.
    pub fn best_party_for(&mut self, r: i32, who: i32) -> bool {
        let last = if r < REGIONS as i32 && who == GYMS as i32 { CHAMPION as i32 } else { who };
        let foes: Vec<(u32, f64)> = (who..=last).flat_map(|w| self.foes_of(r, w)).collect();
        self.game.best_party_against(&self.data, &foes, true)
    }

    // ----- the partner -----

    /// The starter chosen for this journey as it looks now, or 0.
    pub fn partner(&self) -> i32 {
        self.game.partner_now().unwrap_or(0) as i32
    }
    pub fn partner_type(&self) -> i32 {
        self.game.partner_type(&self.data).map_or(-1, |t| t as i32)
    }
    pub fn partner_percent(&self) -> i32 {
        ((mechanics::PARTNER_BOOST - 1.0) * 100.0).round() as i32
    }
    /// Who you can choose from.
    pub fn starters(&self) -> Vec<i32> {
        self.game.starters(&self.data).iter().map(|&n| n as i32).collect()
    }
    pub fn choose_partner(&mut self, number: i32) -> bool {
        self.ok_number(number).is_some_and(|n| self.game.choose_partner(&self.data, n))
    }

    // ----- key items, medals and the Hall of Fame -----

    /// Whether key items matter yet: close to the first gym, or later.
    pub fn has_key_items(&self) -> bool {
        self.game.highest > 100 || self.game.ascensions > 0 || (0..rules::REGIONS).any(|r| self.game.has_key_item(r))
    }
    pub fn key_item_name(&self, r: i32) -> String {
        String::from(mechanics::KEY_ITEMS.get(r as usize).map_or("", |k| k.0))
    }
    pub fn key_item_text(&self, r: i32) -> String {
        String::from(mechanics::KEY_ITEMS.get(r as usize).map_or("", |k| k.1))
    }
    pub fn medal_kinds(&self) -> i32 {
        mechanics::MEDALS.len() as i32
    }
    /// "name", "what", "have" (medals of this kind), "all", "now" (progress) and "next" (the next goal, 0 if none).
    pub fn medal(&self, k: i32) -> js_sys::Object {
        let d = Dict::new();
        let Some((name, what, goals)) = mechanics::MEDALS.get(k as usize) else { return d.0 };
        let have = self.game.medals_of(k as usize);
        d.set("name", *name);
        d.set("what", *what);
        d.set("have", have as i32);
        d.set("all", goals.len() as i32);
        d.set("now", self.game.medal_progress(k as usize));
        d.set("next", goals.get(have as usize).copied().unwrap_or(0.0));
        d.0
    }
    pub fn medal_count(&self) -> i32 {
        self.game.medal_count() as i32
    }
    pub fn medal_percent(&self) -> i32 {
        (mechanics::MEDAL_GOLD * 100.0 * self.game.medal_count() as f64).round() as i32
    }
    /// The Hall of Fame, first Champion first: "region", "seconds", "journey" and "party" (Pokédex numbers).
    pub fn hall(&self) -> js_sys::Array {
        self.game
            .hall
            .iter()
            .map(|f| {
                let d = Dict::new();
                d.set("region", f.region as i32);
                d.set("seconds", f.seconds);
                d.set("journey", f.journey as i32);
                d.set("party", f.party.iter().map(|&n| n as i32).collect::<Vec<i32>>());
                d.0
            })
            .collect()
    }

    // ----- statistics -----

    /// Names and values for the statistics page.
    pub fn statistics(&self) -> js_sys::Object {
        let s = &self.game.stats;
        let d = Dict::new();
        d.set("seconds", s.seconds);
        d.set("wins", s.kills);
        d.set("bosses", s.bosses as f64);
        d.set("gold", s.gold_earned);
        d.set("best", self.game.best_ever.max(self.game.highest) as i32);
        d.set("ascensions", self.game.ascensions as i32);
        d.set("points", self.game.bp_earned);
        d.set("shinies", self.game.shinies.len() as i32);
        d.set("badges", self.game.badges.iter().map(|b| b.count_ones() as i32).sum::<i32>());
        d.0
    }

    // ----- shinies -----

    /// How many times this creature's family was found shiny, in all ascensions.
    pub fn times_shiny(&self, number: i32) -> i32 {
        self.ok_number(number).map_or(0, |n| self.game.times_shiny(self.data.dex[n as usize - 1].family) as i32)
    }
    /// Whether it was found since the last ascension. It cannot be found again before the next one.
    pub fn shiny_found(&self, number: i32) -> bool {
        self.ok_number(number).is_some_and(|n| self.game.found.contains(&self.data.dex[n as usize - 1].family))
    }
    /// Whether this creature's family is shiny.
    pub fn is_shiny(&self, number: i32) -> bool {
        self.ok_number(number).is_some_and(|n| self.game.is_shiny(&self.data, n))
    }
    /// How many families are shiny, in one region or (with -1) in all of them.
    pub fn shiny_count(&self, region: i32) -> i32 {
        let count = |r: i32| self.families(r).iter().filter(|&&n| self.game.is_shiny(&self.data, n)).count() as i32;
        if region < 0 { self.game.shiny_families() as i32 } else { count(region) }
    }
    /// The final evolution to hunt for every family that can be found shiny in a region.
    pub fn shiny_families(&self, region: i32) -> Vec<i32> {
        self.families(region).into_iter().map(|n| n as i32).collect()
    }
    pub fn hunt_zone(&self, number: i32) -> i32 {
        self.ok_number(number).map_or(1, |n| self.data.hunt_zone(n) as i32)
    }
    /// Go to this family's Big final evolution, where its shiny can appear, and stop Auto.
    pub fn hunt(&mut self, number: i32) {
        if let Some(n) = self.ok_number(number) {
            self.game.hunt(&self.data, n, &mut self.events);
        }
    }
    pub fn shiny_odds(&self) -> i32 {
        (rules::SHINY_ODDS as f64 / self.game.shiny_luck()).round() as i32
    }
    /// What all shinies together add to the whole team's damage, in percent.
    pub fn shiny_boost(&self) -> f64 {
        (rules::SHINY_TEAM.powi(self.game.shiny_families() as i32) - 1.0) * 100.0
    }

    // ----- regions, gyms and leagues -----

    pub fn region_count(&self) -> i32 {
        REGIONS as i32
    }
    /// The region the best zone is in.
    pub fn region(&self) -> i32 {
        self.data.region_of(self.game.highest) as i32
    }
    pub fn region_name(&self, r: i32) -> String {
        String::from(ok_trainer(r, 0).map_or("", |(r, _)| self.data.regions[r].name.as_str()))
    }
    pub fn region_last_zone(&self, r: i32) -> i32 {
        ok_trainer(r, 0).map_or(0, |(r, _)| (self.data.region_ends[r] * rules::PER) as i32)
    }
    pub fn trainer_name(&self, r: i32, who: i32) -> String {
        String::from(ok_trainer(r, who).map_or("", |(r, w)| self.data.regions[r].trainers[w].name.as_str()))
    }
    pub fn trainer_place(&self, r: i32, who: i32) -> String {
        String::from(ok_trainer(r, who).map_or("", |(r, w)| self.data.regions[r].trainers[w].place.as_str()))
    }
    /// The badge, ribbon or trophy for beating them.
    pub fn trainer_prize(&self, r: i32, who: i32) -> String {
        String::from(ok_trainer(r, who).map_or("", |(r, w)| self.data.regions[r].trainers[w].prize.as_str()))
    }
    /// The type their prize boosts, -1 for a Champion.
    pub fn trainer_type(&self, r: i32, who: i32) -> i32 {
        ok_trainer(r, who).map_or(-1, |(r, w)| self.data.regions[r].trainers[w].kind as i32)
    }
    /// Pokédex numbers of their team, in fighting order.
    pub fn trainer_team(&self, r: i32, who: i32) -> Vec<i32> {
        ok_trainer(r, who).map_or_else(Vec::new, |(r, w)| self.data.regions[r].trainers[w].team.iter().map(|m| m.0 as i32).collect())
    }
    pub fn gym_zone(&self, r: i32, who: i32) -> i32 {
        ok_trainer(r, who).filter(|x| x.1 < GYMS).map_or(0, |(r, w)| self.data.gym_zone(r, w) as i32)
    }
    pub fn has_badge(&self, r: i32, who: i32) -> bool {
        ok_trainer(r, who).is_some_and(|(r, w)| self.game.has_badge(r, w))
    }
    /// How many times this badge was won: gyms can be won again once per ascension.
    pub fn times_won(&self, r: i32, who: i32) -> i32 {
        ok_trainer(r, who).map_or(0, |(r, w)| self.game.times_won(r, w) as i32)
    }
    /// Whether this gym was won since the last ascension.
    pub fn gym_done(&self, r: i32, who: i32) -> bool {
        ok_trainer(r, who).is_some_and(|(r, w)| self.game.gym_done(r, w))
    }
    /// Gym badges earned in a region, 0 to 8.
    pub fn badge_count(&self, r: i32) -> i32 {
        ok_trainer(r, 0).map_or(0, |(r, _)| (self.game.badges[r] & 0xff).count_ones() as i32)
    }
    /// What a prize does: "Rock x2, Everyone +25%".
    pub fn prize_text(&self, r: i32, who: i32) -> String {
        let text = ok_trainer(r, who).map_or(String::new(), |(r, w)| {
            let times = self.game.times_won(r, w).max(1) as f64; // with every time it was won
            let all = (rules::BADGE_ALL - 1.0) * 100.0;
            match usize::try_from(self.data.regions[r].trainers[w].kind) {
                _ if w == CHAMPION => format!("Everyone x{:.0}", rules::TROPHY_ALL),
                Ok(t) => format!("{} x{:.0}, Everyone +{all:.0}%", rules::TYPE_NAMES[t], 1.0 + (rules::BADGE_TYPE - 1.0) * times),
                Err(_) => format!("Everyone +{all:.0}%"),
            }
        });
        String::from(text.as_str())
    }
    /// Everyone's damage multiplier from all badges, ribbons and trophies together.
    pub fn badges_all(&self) -> f64 {
        self.game.badge_boosts(&self.data).all
    }
    /// One type's extra multiplier from all of them.
    pub fn badges_type(&self, t: i32) -> f64 {
        usize::try_from(t).ok().filter(|&t| t < rules::TYPES).map_or(1.0, |t| self.game.badge_boosts(&self.data).by_type[t])
    }
    /// The region whose league is the only thing left to beat, or -1.
    pub fn at_league(&self) -> i32 {
        self.game.at_league(&self.data).map_or(-1, |r| r as i32)
    }
    pub fn can_challenge(&self, r: i32, who: i32) -> bool {
        ok_trainer(r, who).is_some_and(|(r, w)| self.game.can_challenge(&self.data, r, w))
    }
    pub fn challenge(&mut self, r: i32, who: i32) -> bool {
        ok_trainer(r, who).is_some_and(|(r, w)| self.game.challenge(&self.data, r, w, &mut self.events))
    }
    /// Stop the battle and go back to the zone. A roaming legendary gets away.
    pub fn leave_battle(&mut self) {
        self.game.leave_battle(&self.data, &mut self.events);
    }
    /// In a battle against a trainer or a roaming legendary.
    pub fn in_battle(&self) -> bool {
        self.game.busy()
    }
    pub fn is_roaming(&self) -> bool {
        self.game.roaming
    }
    /// The roaming legendary that waits for you, or 0.
    pub fn roamer_near(&self) -> i32 {
        self.game.roamer_near().map_or(0, |r| r.number as i32)
    }
    /// How much of its HP it has left, in percent (rounded up).
    pub fn roamer_left(&self) -> i32 {
        self.game.roamer.map_or(100, |r| (r.left * 100.0 - 1e-6).ceil() as i32)
    }
    /// How many wait for you: the one that is near, and the ones behind it.
    pub fn roamers(&self) -> i32 {
        self.game.roamer_near().map_or(0, |_| 1 + self.game.roamers_behind as i32)
    }
    pub fn fight_roamer(&mut self) -> bool {
        self.game.fight_roamer(&self.data, &mut self.events)
    }
    pub fn battle_region(&self) -> i32 {
        self.game.battle.map_or(-1, |b| b.region as i32)
    }
    pub fn battle_who(&self) -> i32 {
        self.game.battle.map_or(-1, |b| b.who as i32)
    }
    /// How many of the trainer's team are beaten.
    pub fn battle_beaten(&self) -> i32 {
        self.game.battle.map_or(0, |b| b.mon as i32)
    }

    // ----- saving -----

    pub fn save_json(&self) -> String {
        String::from(self.game.to_json().as_str())
    }
    /// Load a save. Returns false (and keeps the current game) if the text is not a valid save.
    pub fn load_json(&mut self, s: String) -> bool {
        match Game::from_json(&self.data, &s) {
            Some(g) => {
                self.game = g;
                self.events.clear();
                true
            }
            None => false,
        }
    }
    /// Play the time the game was closed. Returns "gold", "zones" (new ones opened), "joined" and "shinies"
    /// (Pokédex numbers of creatures that joined the team, and of ones whose family turned shiny).
    pub fn come_back(&mut self, seconds: f64) -> js_sys::Object {
        let away = self.game.come_back(&self.data, seconds);
        let list = |v: Vec<u32>| v.into_iter().map(|n| n as i32).collect::<Vec<i32>>();
        let d = Dict::new();
        d.set("gold", away.gold);
        d.set("zones", away.zones as i32);
        d.set("joined", list(away.joined));
        d.set("points", away.points);
        d.set("shinies", list(away.shinies));
        d.0
    }

    // ----- helpers -----

    /// Number for display: 33,840 in full, then 1.46e8 (rounded down).
    pub fn format_number(&self, n: f64) -> String {
        String::from(format_number(n).as_str())
    }

    /// Same as format_number but rounded up, for prices (so "5" never hides a price of 5.35).
    pub fn format_price(&self, n: f64) -> String {
        String::from(format_whole(n, true).as_str())
    }
}

impl Bridge {
    fn ok_hero(&self, i: i32) -> Option<usize> {
        usize::try_from(i).ok().filter(|&i| i < self.game.heroes.len())
    }

    /// Places in the list of monsters. Anything that is not one becomes the Trainer, who can go nowhere.
    fn places(&self, team: &[i32]) -> Vec<usize> {
        team.iter().map(|&i| self.ok_hero(i as i32).unwrap_or(0)).collect()
    }

    fn ok_number(&self, n: i32) -> Option<u32> {
        u32::try_from(n).ok().filter(|&n| n >= 1 && n as usize <= self.data.dex.len())
    }

    fn foes_of(&self, r: i32, who: i32) -> Vec<(u32, f64)> {
        let special = r == TOWER as i32 || r == ROAMER as i32;
        if special || ok_trainer(r, who).is_some() { self.game.foes(&self.data, r as usize, who.max(0) as usize) } else { vec![] }
    }

    fn families(&self, region: i32) -> Vec<u32> {
        let Some((r, _)) = ok_trainer(region, 0) else { return vec![] };
        (self.data.region_start(r)..=self.data.region_ends[r]).filter(|&n| self.data.family_final(n) == n).collect()
    }

    fn ok_move(&self, m: i32) -> Option<u16> {
        u16::try_from(m).ok().filter(|&m| (m as usize) < self.data.moves.len())
    }

    fn sp(&self) -> usize {
        self.game.monster.as_ref().map_or_else(|| self.data.dex_of(self.game.zone), |m| m.sp)
    }
}

