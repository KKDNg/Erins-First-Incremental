//! Godot side of the Rust code: a `IncrementalGame` node that the Godot scenes talk to.
//! The rules live in `rules.rs`; this file only translates between them and Godot.

pub mod bot;
pub mod mechanics;
pub mod rules;

use godot::prelude::*;
use mechanics::{AbilityKind, Gift, ROAMER, TOWER, WEATHERS};
use rules::{Data, Event, Game, MoveKind, Qty, CHAMPION, GYMS, REGIONS, SKILLS, TRAINERS, TYPE_REGION};

struct IncrementalExtension;

#[gdextension]
unsafe impl ExtensionLibrary for IncrementalExtension {}

/// Holds the game state. Add one to the scene tree and call `tick` every frame.
///
/// Events (kills, new zones, boss failures) are queued rather than emitted as signals,
/// so a script reacting to one can safely call back into this node. Read them with `take_events`.
#[derive(GodotClass)]
#[class(base = Node)]
pub struct IncrementalGame {
    base: Base<Node>,
    data: Data,
    game: Game,
    events: Vec<Event>,
}

#[godot_api]
impl INode for IncrementalGame {
    fn init(base: Base<Node>) -> Self {
        IncrementalGame { base, data: Data::load(), game: Game::new_game(), events: Vec::new() }
    }
}

fn qty(q: i64) -> Qty {
    if q <= 0 {
        Qty::Max
    } else {
        Qty::N(q as u32)
    }
}

/// The Plate's real name for every type.
const PLATE_NAMES: [&str; rules::TYPES] = [
    "Silk Scarf", "Flame Plate", "Splash Plate", "Zap Plate", "Meadow Plate", "Icicle Plate", "Fist Plate", "Toxic Plate", "Earth Plate",
    "Sky Plate", "Mind Plate", "Insect Plate", "Stone Plate", "Spooky Plate", "Draco Plate", "Dread Plate", "Iron Plate", "Pixie Plate",
];

fn ok_item(i: i64) -> Option<usize> {
    usize::try_from(i).ok().filter(|&i| i < rules::ITEMS)
}

fn ok_type(i: i64) -> Option<usize> {
    (0..SKILLS as i64).contains(&i).then_some(i as usize)
}

/// A trainer battle: region 0 to 8, and 0 to 7 for gyms, 8 to 11 for the Elite Four, 12 for the Champion.
fn ok_trainer(r: i64, who: i64) -> Option<(usize, usize)> {
    ((0..REGIONS as i64).contains(&r) && (0..TRAINERS as i64).contains(&who)).then_some((r as usize, who as usize))
}

fn trainer_event(d: &mut VarDictionary, kind: &str, region: usize, who: usize) {
    d.set("kind", kind);
    d.set("region", region as i64);
    d.set("who", who as i64);
}

#[godot_api]
impl IncrementalGame {
    // ----- time and actions -----

    /// Advance the game by `dt` seconds.
    #[func]
    fn tick(&mut self, dt: f64) {
        let dt = dt.clamp(0.0, 1.0);
        self.game.step(&self.data, dt, &mut self.events);
    }

    /// Buy levels of hero `i`. `q` is how many; 0 or less means as many as you can afford.
    #[func]
    fn buy(&mut self, i: i64, q: i64) -> bool {
        self.ok_hero(i).is_some_and(|i| self.game.buy(i, qty(q), &mut self.events))
    }

    #[func]
    fn go_zone(&mut self, z: i64) {
        self.game.go_zone(&self.data, z.max(1) as u32, &mut self.events);
    }

    #[func]
    fn set_auto_advance(&mut self, on: bool) {
        self.game.auto_advance = on;
    }

    #[func]
    fn add_gold(&mut self, v: f64) {
        if v.is_finite() && v > 0.0 {
            self.game.gold += v;
            self.game.stats.gold_earned += v;
        }
    }

    /// Start over from zone 1.
    #[func]
    fn reset(&mut self) {
        self.game = Game::new_game();
        self.events.clear();
    }

    /// Mix in a random number from outside, so shinies differ from game to game.
    #[func]
    fn stir_random(&mut self, seed: i64) {
        self.game.stir_random(seed as u32);
    }

    /// Events since the last call, oldest first. Each is a dictionary with a "kind" key:
    /// spawned, critical (number, share), killed (gold, boss, count, lucky), shiny_appeared (number), shiny_beaten (number, first), points_found (points),
    /// gift_arrived, gift_opened (gift, amount), job_done (job), virus (number), tower_won (floor, points),
    /// roamer_near / roamer_fight (number), roamer_beaten (number, points), roamer_fled (number, left), zone_opened (zone), hero_joined (number),
    /// hero_evolved (from, number), skill_unlocked (type), boss_failed (auto_was_on), doubled (number),
    /// gym_opened / battle_started / battle_won (first) / battle_lost (region, who), league_reached (region),
    /// region_opened (region).
    #[func]
    fn take_events(&mut self) -> Array<VarDictionary> {
        let mut out = Array::new();
        for e in self.events.drain(..) {
            let mut d = VarDictionary::new();
            match e {
                Event::Spawned => {
                    d.set("kind", "spawned");
                }
                Event::Critical { who, share } => {
                    d.set("kind", "critical");
                    d.set("number", who as i64);
                    d.set("share", share);
                }
                Event::ShinyAppeared(number) => {
                    d.set("kind", "shiny_appeared");
                    d.set("number", number as i64);
                }
                Event::ShinyBeaten { number, first } => {
                    d.set("kind", "shiny_beaten");
                    d.set("number", number as i64);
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
                        Gift::MaxElixir => ("elixir", 0.0),
                        Gift::Points(n) => ("points", n),
                    };
                    d.set("kind", "gift_opened");
                    d.set("gift", what);
                    d.set("amount", amount);
                }
                Event::JobDone(k) => {
                    d.set("kind", "job_done");
                    d.set("job", k as i64);
                }
                Event::Virus(number) => {
                    d.set("kind", "virus");
                    d.set("number", number as i64);
                }
                Event::Medal { kind, level } => {
                    d.set("kind", "medal");
                    d.set("medal", kind as i64);
                    d.set("level", level as i64);
                }
                Event::TowerWon { floor, points } => {
                    d.set("kind", "tower_won");
                    d.set("floor", floor as i64);
                    d.set("points", points);
                }
                Event::RoamerNear(number) => {
                    d.set("kind", "roamer_near");
                    d.set("number", number as i64);
                }
                Event::RoamerFight(number) => {
                    d.set("kind", "roamer_fight");
                    d.set("number", number as i64);
                }
                Event::RoamerBeaten { number, points } => {
                    d.set("kind", "roamer_beaten");
                    d.set("number", number as i64);
                    d.set("points", points);
                }
                Event::RoamerFled { number, left } => {
                    d.set("kind", "roamer_fled");
                    d.set("number", number as i64);
                    d.set("left", left);
                }
                Event::ZoneOpened(z) => {
                    d.set("kind", "zone_opened");
                    d.set("zone", z as i64);
                }
                Event::BossFailed { auto_was_on } => {
                    d.set("kind", "boss_failed");
                    d.set("auto_was_on", auto_was_on);
                }
                Event::Mastered(number) => {
                    d.set("kind", "mastered");
                    d.set("number", number as i64);
                }
                Event::BerryRipe(k) => {
                    d.set("kind", "berry_ripe");
                    d.set("plot", k as i64);
                }
                Event::TreatOver(f) => {
                    d.set("kind", "treat_over");
                    d.set("flavour", f as i64);
                }
                Event::Doubled(number) => {
                    d.set("kind", "doubled");
                    d.set("number", number as i64);
                }
                Event::HeroJoined(number) => {
                    d.set("kind", "hero_joined");
                    d.set("number", number as i64);
                }
                Event::HeroEvolved { from, to } => {
                    d.set("kind", "hero_evolved");
                    d.set("from", from as i64);
                    d.set("number", to as i64);
                }
                Event::SkillUnlocked(t) => {
                    d.set("kind", "skill_unlocked");
                    d.set("type", t as i64);
                }
                Event::GymOpened { region, who } => trainer_event(&mut d, "gym_opened", region, who),
                Event::BattleStarted { region, who } => trainer_event(&mut d, "battle_started", region, who),
                Event::BattleLost { region, who } => trainer_event(&mut d, "battle_lost", region, who),
                Event::BattleWon { region, who, first } => {
                    trainer_event(&mut d, "battle_won", region, who);
                    d.set("first", first);
                }
                Event::LeagueReached(region) => {
                    d.set("kind", "league_reached");
                    d.set("region", region as i64);
                }
                Event::RegionOpened(region) => {
                    d.set("kind", "region_opened");
                    d.set("region", region as i64);
                }
            }
            out.push(&d);
        }
        out
    }

    // ----- player -----

    #[func]
    fn gold(&self) -> f64 {
        self.game.gold
    }
    #[func]
    fn zone(&self) -> i64 {
        self.game.zone as i64
    }
    #[func]
    fn highest_zone(&self) -> i64 {
        self.game.highest as i64
    }
    #[func]
    fn kills(&self) -> i64 {
        self.game.kills as i64
    }
    #[func]
    fn kills_needed(&self) -> i64 {
        self.game.kills_needed() as i64
    }
    #[func]
    fn auto_advance(&self) -> bool {
        self.game.auto_advance
    }
    #[func]
    fn dps(&self) -> f64 {
        self.game.dps(&self.data)
    }

    // ----- the monster in front of you -----

    #[func]
    fn monster_hp(&self) -> f64 {
        self.game.monster.as_ref().map_or(0.0, |m| m.hp.max(0.0).ceil())
    }
    /// How much of its HP is left, from 0 to 1, for the bar.
    #[func]
    fn monster_hp_share(&self) -> f64 {
        self.game.monster.as_ref().map_or(0.0, |m| (m.hp / m.max).clamp(0.0, 1.0))
    }
    #[func]
    fn monster_max_hp(&self) -> f64 {
        self.game.monster.as_ref().map_or(1.0, |m| m.max)
    }
    #[func]
    fn monster_is_boss(&self) -> bool {
        self.game.monster.as_ref().is_some_and(|m| m.boss)
    }
    #[func]
    fn monster_is_dead(&self) -> bool {
        self.game.monster.as_ref().is_some_and(|m| m.dead > 0.0)
    }
    #[func]
    fn boss_time_left(&self) -> f64 {
        self.game.monster.as_ref().map_or(0.0, |m| m.timer.max(0.0))
    }
    #[func]
    fn boss_time_total(&self) -> f64 {
        let zone = if self.game.roaming { self.game.roam_time() } else { self.game.boss_time() };
        self.game.battle.map_or(zone, |b| self.game.battle_time(b.who))
    }
    /// Seconds until a trainer battle begins, 0 once it has.
    #[func]
    fn battle_intro(&self) -> f64 {
        self.game.monster.as_ref().map_or(0.0, |m| m.intro)
    }
    /// Pokédex number (1 to 1025) of the monster.
    #[func]
    fn monster_dex_number(&self) -> i64 {
        self.sp() as i64 + 1
    }
    /// Battle Points the creature on screen carries.
    #[func]
    fn monster_points(&self) -> f64 {
        self.game.points_on_show()
    }
    #[func]
    fn monster_is_shiny(&self) -> bool {
        self.game.monster.as_ref().is_some_and(|m| m.shiny)
    }
    #[func]
    fn monster_name(&self) -> GString {
        let name = match self.game.battle {
            Some(b) if b.region == TOWER => self.data.dex[self.sp()].name.clone(),
            Some(b) => format!("{}'s {}", self.data.regions[b.region].trainers[b.who].name, self.data.dex[self.sp()].name),
            None if self.game.roaming => self.data.dex[self.sp()].name.clone(),
            None if self.monster_is_shiny() => format!("Shiny {}", self.data.display_name(self.game.zone)),
            None => self.data.display_name(self.game.zone),
        };
        GString::from(name.as_str())
    }
    #[func]
    fn monster_types(&self) -> PackedInt32Array {
        self.data.dex[self.sp()].types.iter().map(|&t| t as i32).collect()
    }
    #[func]
    fn monster_stage(&self) -> i64 {
        self.data.dex[self.sp()].stage as i64
    }
    #[func]
    fn monster_family(&self) -> i64 {
        self.data.dex[self.sp()].family as i64
    }
    #[func]
    fn monster_legendary(&self) -> bool {
        self.data.dex[self.sp()].legendary
    }

    // ----- zones -----

    #[func]
    fn is_boss_zone(&self, z: i64) -> bool {
        rules::is_boss(z.max(1) as u32)
    }
    /// Main type of the creature on zone `z`, for colouring the zone strip.
    #[func]
    fn zone_main_type(&self, z: i64) -> i64 {
        self.data.dex[self.data.dex_of(z.max(1) as u32)].types[0] as i64
    }

    // ----- types -----

    #[func]
    fn type_count(&self) -> i64 {
        SKILLS as i64
    }
    /// Whether the player has reached the generation this type first appears in.
    #[func]
    fn type_visible(&self, t: i64) -> bool {
        ok_type(t).is_some_and(|t| TYPE_REGION[t] <= self.data.region_of(self.game.highest))
    }
    #[func]
    fn type_name(&self, t: i64) -> GString {
        GString::from(ok_type(t).map_or("", |t| rules::TYPE_NAMES[t]))
    }
    #[func]
    fn type_colour(&self, t: i64) -> Color {
        Color::from_html(ok_type(t).map_or("#888888", |t| rules::TYPE_COLOURS[t])).unwrap_or(Color::GRAY)
    }

    // ----- type skills -----

    #[func]
    fn skill_unlocked(&self, t: i64) -> bool {
        ok_type(t).is_some_and(|t| self.game.skill_unlocked(t))
    }
    /// Start a type's boost. False if it is locked or recharging.
    #[func]
    fn use_skill(&mut self, t: i64) -> bool {
        ok_type(t).is_some_and(|t| self.game.use_skill(t))
    }
    /// Seconds of boost left (0 when it is not running).
    #[func]
    fn skill_time_left(&self, t: i64) -> f64 {
        ok_type(t).map_or(0.0, |t| self.game.skills[t].on)
    }
    /// Seconds until it can be used again (0 when it is ready).
    #[func]
    fn skill_wait(&self, t: i64) -> f64 {
        ok_type(t).map_or(0.0, |t| self.game.skills[t].wait)
    }
    #[func]
    fn skill_duration(&self) -> f64 {
        rules::SKILL_TIME
    }
    // ----- heroes, by position 0 (the Trainer) to hero_count() - 1 -----

    #[func]
    fn hero_count(&self) -> i64 {
        self.game.heroes.len() as i64
    }
    /// Pokédex number, 0 for the Trainer.
    #[func]
    fn hero_number(&self, i: i64) -> i64 {
        self.ok_hero(i).map_or(0, |i| self.game.heroes[i].number as i64)
    }
    /// Name for a Pokédex number (0: the Trainer).
    #[func]
    fn name_of(&self, number: i64) -> GString {
        let c = u32::try_from(number).ok().filter(|&n| n as usize <= self.data.dex.len()).and_then(|n| self.data.creature(n));
        GString::from(c.map_or(rules::TRAINER_NAME, |c| c.name.as_str()))
    }
    #[func]
    fn hero_types(&self, i: i64) -> PackedInt32Array {
        self.ok_hero(i)
            .and_then(|i| self.data.creature(self.game.heroes[i].number))
            .map_or_else(PackedInt32Array::new, |c| c.types.iter().map(|&t| t as i32).collect())
    }
    #[func]
    fn hero_level(&self, i: i64) -> i64 {
        self.ok_hero(i).map_or(0, |i| self.game.heroes[i].level as i64)
    }
    /// Damage per second before effectiveness, with upgrades and running skills.
    #[func]
    fn hero_dps(&self, i: i64) -> f64 {
        self.ok_hero(i).map_or(0.0, |i| self.game.hero_dps(&self.data, i))
    }
    /// Damage a level adds, before effectiveness.
    #[func]
    fn hero_next_level_gain(&self, i: i64) -> f64 {
        self.ok_hero(i).map_or(0.0, |i| self.game.next_level_gain(&self.data, i))
    }
    /// How well the hero hits the current monster: 2, 4, 1, 0.5, 0.25...
    #[func]
    fn hero_effectiveness(&self, i: i64) -> f64 {
        self.ok_hero(i).map_or(1.0, |i| self.data.hero_effectiveness(self.game.heroes[i].number, self.sp()))
    }
    /// Price of buying `q` levels (0 or less: as many as affordable).
    #[func]
    fn hero_price(&self, i: i64, q: i64) -> f64 {
        self.ok_hero(i).map_or(0.0, |i| self.game.bulk(i, qty(q)).1)
    }
    /// Number of levels `q` would buy (useful for Max).
    #[func]
    fn hero_levels_for(&self, i: i64, q: i64) -> i64 {
        self.ok_hero(i).map_or(0, |i| self.game.bulk(i, qty(q)).0 as i64)
    }
    /// What the Trainer's levels add to the whole team's damage, in percent.
    #[func]
    fn trainer_boost(&self) -> f64 {
        (self.game.trainer_mult() - 1.0) * 100.0
    }
    /// True once after loading a save from before moves and gyms, whose levels were turned back into gold.
    #[func]
    fn take_refunded(&mut self) -> bool {
        std::mem::take(&mut self.game.refunded)
    }

    // ----- moves: numbered as in data/moves.json; the Trainer has none -----

    /// Every move the hero can learn, lowest level first.
    #[func]
    fn hero_moves(&self, i: i64) -> PackedInt32Array {
        let Some(i) = self.ok_hero(i) else { return PackedInt32Array::new() };
        self.game.heroes[i].learns(&self.data).iter().map(|l| l.1 as i32).collect()
    }
    /// How many moves the hero knows from its earlier forms.
    #[func]
    fn inherited_moves(&self, i: i64) -> i64 {
        self.ok_hero(i).and_then(|i| self.data.creature(self.game.heroes[i].number)).map_or(0, |c| c.inherited.len() as i64)
    }
    /// What kind of upgrade it is: 0 the hero's own damage, 1 the whole team, 2 gold.
    #[func]
    fn move_kind(&self, m: i64) -> i64 {
        self.ok_move(m).map_or(0, |m| match self.data.moves[m as usize].kind {
            MoveKind::Attack(_) => 0,
            MoveKind::Team => 1,
            MoveKind::Gold => 2,
        })
    }
    #[func]
    fn move_name(&self, m: i64) -> GString {
        GString::from(self.ok_move(m).map_or("", |m| self.data.moves[m as usize].name.as_str()))
    }
    /// Whether hero `i` gets the bonus for an attack of its own type.
    #[func]
    fn move_same_type(&self, i: i64, m: i64) -> bool {
        self.ok_hero(i).zip(self.ok_move(m)).is_some_and(|(i, m)| self.data.same_type(self.game.heroes[i].number, m))
    }
    /// What learning it does for hero `i`: "+90% Damage".
    #[func]
    fn move_text(&self, i: i64, m: i64) -> GString {
        let number = self.hero_number(i) as u32;
        let text = self.ok_move(m).map_or(String::new(), |m| match self.data.moves[m as usize].kind {
            MoveKind::Attack(_) => {
                let more = format!("+{:.0}% Damage", (self.data.move_mult(number, m) - 1.0) * 100.0);
                if self.data.same_type(number, m) { format!("{more}\nSame Type: x{} Power", rules::SAME_TYPE) } else { more }
            }
            MoveKind::Team => format!("Whole Team +{:.0}% Damage", (rules::TEAM_MOVE - 1.0) * 100.0),
            MoveKind::Gold => format!("+{:.0}% Gold", (rules::GOLD_MOVE - 1.0) * 100.0),
        });
        GString::from(text.as_str())
    }
    /// Hero level needed to learn it.
    #[func]
    fn move_level(&self, i: i64, m: i64) -> i64 {
        self.ok_hero(i).zip(self.ok_move(m)).and_then(|(i, m)| self.game.move_level(&self.data, i, m)).unwrap_or(0) as i64
    }
    #[func]
    fn move_price(&self, i: i64, m: i64) -> f64 {
        self.ok_hero(i).map_or(0.0, |k| self.game.upgrade_price(k, self.move_level(i, m) as u32))
    }
    #[func]
    fn knows_move(&self, i: i64, m: i64) -> bool {
        self.ok_hero(i).zip(self.ok_move(m)).is_some_and(|(i, m)| self.game.heroes[i].knows(m))
    }
    #[func]
    fn can_learn(&self, i: i64, m: i64) -> bool {
        self.ok_hero(i).zip(self.ok_move(m)).is_some_and(|(i, m)| self.game.can_learn(&self.data, i, m))
    }
    #[func]
    fn learn(&mut self, i: i64, m: i64) -> bool {
        self.ok_hero(i).zip(self.ok_move(m)).is_some_and(|(i, m)| self.game.learn(&self.data, i, m))
    }

    /// Upgrades that can be bought now, and buying all of them, the cheapest first (returns how many).
    #[func]
    fn upgrades_ready(&self) -> i64 {
        self.game.upgrades_ready(&self.data) as i64
    }
    #[func]
    fn learn_all(&mut self) -> i64 {
        self.game.learn_all(&self.data) as i64
    }

    /// How often this creature lands a critical hit, from 0 to 1.
    #[func]
    fn critical_chance(&self, number: i64) -> f64 {
        self.ok_number(number).map_or(0.0, |n| self.data.critical_chance(n))
    }
    /// Where the top of its head is in its picture: percent across, percent down, and half the crown's width in
    /// percent of the picture's longer side.
    #[func]
    fn crown(&self, number: i64) -> Vector3 {
        self.ok_number(number).map_or(Vector3::new(50.0, 0.0, 13.0), |n| {
            let [x, y, w] = self.data.crowns[n as usize - 1];
            Vector3::new(x, y, w)
        })
    }

    // ----- the party -----

    /// The party, as positions in the list of heroes.
    #[func]
    fn party(&self) -> PackedInt32Array {
        self.game.party.iter().map(|&i| i as i32).collect()
    }
    #[func]
    fn party_size(&self) -> i64 {
        rules::PARTY as i64
    }
    #[func]
    fn party_boost(&self) -> i64 {
        self.game.party_boost() as i64
    }
    /// Fill the party with the strongest against the creature in front of you. False during a battle.
    #[func]
    fn best_party(&mut self) -> bool {
        self.game.best_party(&self.data)
    }
    /// Put a hero in the party or take it out. False if the party is full, it is the Trainer, or a battle is on.
    #[func]
    fn toggle_party(&mut self, i: i64) -> bool {
        self.ok_hero(i).is_some_and(|i| self.game.toggle_party(i))
    }

    // ----- the Trainer's upgrades: one at level 0, then one every 1,000 levels -----

    #[func]
    fn trainer_boosts(&self) -> i64 {
        self.game.trainer_boosts as i64
    }
    #[func]
    fn trainer_boost_level(&self, k: i64) -> i64 {
        self.game.trainer_boost(k.max(0) as u32).0 as i64
    }
    #[func]
    fn trainer_boost_price(&self, k: i64) -> f64 {
        self.game.trainer_boost(k.max(0) as u32).1
    }
    #[func]
    fn trainer_boost_text(&self) -> GString {
        GString::from(format!("Whole Team x{:.0} Damage", rules::TRAINER_BOOST).as_str())
    }
    #[func]
    fn can_buy_trainer_boost(&self) -> bool {
        self.game.can_buy_trainer_boost()
    }
    #[func]
    fn buy_trainer_boost(&mut self) -> bool {
        self.game.buy_trainer_boost()
    }

    // ----- ascension and held items -----

    /// Battle Points owned. Only these can be spent and raise damage.
    #[func]
    fn points(&self) -> f64 {
        self.game.bp
    }
    /// Battle Points that ascending now would add.
    #[func]
    fn points_waiting(&self) -> f64 {
        self.game.bp_waiting()
    }
    /// How often a Big creature carries points, in percent.
    #[func]
    fn points_chance(&self) -> f64 {
        self.game.bp_chance() * 100.0
    }
    /// The zone to beat for one more.
    #[func]
    fn points_next_zone(&self) -> i64 {
        self.game.bp_next_zone() as i64
    }
    /// Damage each unspent point adds, in percent.
    #[func]
    fn point_percent(&self) -> f64 {
        rules::BP_HELD * 100.0
    }
    #[func]
    fn ascensions(&self) -> i64 {
        self.game.ascensions as i64
    }
    /// Start again from zone 1 and own the waiting points. False if there are none, or during a battle.
    #[func]
    fn ascend(&mut self) -> bool {
        let ok = self.game.ascend();
        if ok {
            self.events.clear();
        }
        ok
    }
    #[func]
    fn item_count(&self) -> i64 {
        rules::ITEMS as i64
    }
    #[func]
    fn item_name(&self, i: i64) -> GString {
        let name = match i as usize {
            rules::LIFE_ORB => "Life Orb",
            rules::AMULET_COIN => "Amulet Coin",
            rules::SCOPE_LENS => "Scope Lens",
            rules::PLATE => PLATE_NAMES[self.game.plate],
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
        GString::from(name)
    }
    /// What the item does at a level, or what one level adds (`each`).
    #[func]
    fn item_text(&self, i: i64, each: bool) -> GString {
        let Some(i) = ok_item(i) else { return GString::new() };
        let x = if each { rules::ITEM_ADDS[i] } else { self.game.item(i) };
        let percent = format_number((x * 100.0).round());
        let text = match i {
            rules::LIFE_ORB => format!("+{percent}% Damage"),
            rules::AMULET_COIN => format!("+{percent}% Gold"),
            rules::SCOPE_LENS => format!("+{percent}% Critical Damage"),
            rules::PLATE => format!("+{percent}% {} Damage", rules::TYPE_NAMES[self.game.plate]),
            rules::FOCUS_BAND => format!("+{x:.0}s To Beat Big Ones And Trainers"),
            rules::POWER_HERB => format!("Skills Recharge {x:.0}s Faster"),
            rules::SHINY_CHARM => format!("+{percent}% Shiny Chance"),
            rules::EXPERT_BELT => format!("-{percent}% HP For Big Ones And Trainers"),
            rules::LUCKY_EGG => format!("-{percent}% On All Gold Prices"),
            rules::LUCK_INCENSE => format!("{percent}% Chance Of x10 Gold"),
            rules::EXP_SHARE => format!("+{x:.0} Poké Job{} At A Time", if x == 1.0 { "" } else { "s" }),
            rules::QUICK_CLAW => format!("{x:.0} Fewer Wins Per Zone"),
            _ => {
                // These multiply with every level
                let times = (1.0 + rules::ITEM_ADDS[i]).powf(if each { 1.0 } else { self.game.items[i] });
                let what = if i == rules::DESTINY_KNOT { "Chance That Big Ones Carry BP" } else { "BP Carried By Big Ones" };
                format!("x{times:.2} {what}")
            }
        };
        GString::from(text.as_str())
    }
    #[func]
    fn item_level(&self, i: i64) -> f64 {
        ok_item(i).map_or(0.0, |i| self.game.items[i])
    }
    #[func]
    fn item_is_done(&self, i: i64) -> bool {
        ok_item(i).is_some_and(|i| self.game.items[i] >= rules::ITEM_MAX[i])
    }
    #[func]
    fn item_levels_for(&self, i: i64, q: i64) -> f64 {
        ok_item(i).map_or(0.0, |i| self.game.item_bulk(i, qty(q)).0)
    }
    #[func]
    fn item_price(&self, i: i64, q: i64) -> f64 {
        ok_item(i).map_or(0.0, |i| self.game.item_bulk(i, qty(q)).1)
    }
    #[func]
    fn buy_item(&mut self, i: i64, q: i64) -> bool {
        ok_item(i).is_some_and(|i| self.game.buy_item(i, qty(q)))
    }
    /// The type the Plate is for.
    #[func]
    fn plate_type(&self) -> i64 {
        self.game.plate as i64
    }
    #[func]
    fn set_plate_type(&mut self, t: i64) {
        if (0..rules::TYPES as i64).contains(&t) {
            self.game.plate = t as usize;
        }
    }

    // ----- weather and abilities -----

    /// 0 to 6 (see `weather_name`), or -1 before there is any.
    #[func]
    fn weather(&self) -> i64 {
        let w = self.game.weather_now();
        if w < WEATHERS { w as i64 } else { -1 }
    }
    #[func]
    fn weather_name(&self, w: i64) -> GString {
        GString::from(mechanics::WEATHER_NAMES.get(w as usize).copied().unwrap_or(""))
    }
    #[func]
    fn weather_types(&self, w: i64) -> PackedInt32Array {
        mechanics::WEATHER_TYPES.get(w as usize).map_or_else(PackedInt32Array::new, |t| t.iter().map(|&t| t as i32).collect())
    }
    #[func]
    fn weather_percent(&self) -> i64 {
        ((self.game.weather_boost() - 1.0) * 100.0).round() as i64
    }
    /// Pokédex number of the party member that brings the weather, or 0.
    #[func]
    fn weather_from(&self) -> i64 {
        self.game.weather_from().map_or(0, |(i, _)| self.game.heroes[i].number as i64)
    }
    /// Seconds until it can change (with the next creature).
    #[func]
    fn weather_left(&self) -> f64 {
        self.game.weather_left.max(0.0)
    }
    #[func]
    fn ability_name(&self, number: i64) -> GString {
        GString::from(self.ok_number(number).and_then(|n| self.data.ability(n)).map_or("", |a| a.name.as_str()))
    }
    /// What it does: "x2 Damage In Rain".
    #[func]
    fn ability_text(&self, number: i64) -> GString {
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
            AbilityKind::Pinch => {
                let types = &self.data.dex[number as usize - 1].types;
                format!("x2 Damage While The {} Skill Is On", types.iter().map(|&t| rules::TYPE_NAMES[t]).collect::<Vec<_>>().join(" Or "))
            }
        });
        GString::from(text.as_str())
    }
    /// Whether hero `i`'s ability is doing something right now (always, for most).
    #[func]
    fn ability_works(&self, i: i64) -> bool {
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
            Some(AbilityKind::Pinch) => self.data.dex[h.number as usize - 1].types.iter().any(|&t| b.skills_on >> t & 1 == 1),
            Some(AbilityKind::Wide) => h.type_factor(&self.data, &std::array::from_fn(|t| self.data.effectiveness(t, self.sp()))) == 1.0,
            _ => true,
        }
    }

    // ----- Mega Evolution, Pokérus -----

    #[func]
    fn has_key_stone(&self) -> bool {
        self.game.has_key_stone()
    }
    #[func]
    fn can_mega(&self, i: i64) -> bool {
        self.ok_hero(i).is_some_and(|i| self.game.can_mega(&self.data, i))
    }
    /// Whether this creature has a Mega form at all.
    #[func]
    fn has_mega(&self, number: i64) -> bool {
        self.ok_number(number).is_some_and(|n| self.data.dex[n as usize - 1].mega)
    }
    #[func]
    fn is_mega(&self, i: i64) -> bool {
        self.ok_hero(i).is_some_and(|i| self.game.heroes[i].mega)
    }
    #[func]
    fn megas_at_once(&self) -> i64 {
        self.game.megas_at_once() as i64
    }
    #[func]
    fn mega_boost(&self) -> i64 {
        mechanics::MEGA_BOOST as i64
    }
    #[func]
    fn toggle_mega(&mut self, i: i64) -> bool {
        self.ok_hero(i).is_some_and(|i| self.game.toggle_mega(&self.data, i))
    }
    #[func]
    fn has_virus(&self, i: i64) -> bool {
        self.ok_hero(i).is_some_and(|i| self.game.heroes[i].virus)
    }
    #[func]
    fn is_away(&self, i: i64) -> bool {
        self.ok_hero(i).is_some_and(|i| self.game.heroes[i].away)
    }

    // ----- natures and berries -----

    /// Hero `i`'s nature, or "" for the Trainer.
    #[func]
    fn nature_name(&self, i: i64) -> GString {
        let n = self.ok_hero(i).map_or(mechanics::NO_NATURE, |i| self.game.heroes[i].nature);
        GString::from(mechanics::NATURES.get(n as usize).copied().unwrap_or(""))
    }
    /// The flavour it likes: 0 to 4, or 5 for none.
    #[func]
    fn flavour_of(&self, i: i64) -> i64 {
        self.ok_hero(i).and_then(|i| self.game.heroes[i].flavour()).unwrap_or(mechanics::FLAVOURS.len()) as i64
    }
    #[func]
    fn flavour_name(&self, f: i64) -> GString {
        GString::from(mechanics::FLAVOURS.get(f as usize).copied().unwrap_or(""))
    }
    /// What its nature does.
    #[func]
    fn nature_text(&self, i: i64) -> GString {
        let Some(i) = self.ok_hero(i) else { return GString::new() };
        let h = &self.game.heroes[i];
        let percent = |x: f64| ((x - 1.0) * 100.0).round();
        let text = match h.flavour() {
            Some(mechanics::SPICY) => format!("+{}% Damage", percent(mechanics::NATURE_POWER)),
            Some(mechanics::SOUR) => format!("+{}% Damage Against Big Ones And Trainers", percent(mechanics::NATURE_BIG)),
            Some(mechanics::DRY) => {
                let types = self.data.creature(h.number).map_or(vec![], |c| c.types.iter().map(|&t| rules::TYPE_NAMES[t]).collect());
                format!("+{}% Damage While The {} Skill Is On", percent(mechanics::NATURE_SKILL), types.join(" Or "))
            }
            Some(mechanics::BITTER) => format!("+{}% Gold While In Your Party", (mechanics::NATURE_GOLD * 100.0).round()),
            Some(_) => format!("x{} Critical Chance", mechanics::NATURE_CRIT.0 as f64 / mechanics::NATURE_CRIT.1 as f64),
            None => "Does Nothing, Like In The Games".into(),
        };
        GString::from(text.as_str())
    }
    /// How often hero `i` lands a critical hit, from 0 to 1.
    #[func]
    fn hero_critical(&self, i: i64) -> f64 {
        self.ok_hero(i).map_or(0.0, |i| self.game.heroes[i].critical_chance(&self.data))
    }
    #[func]
    fn has_patch(&self) -> bool {
        self.game.has_patch()
    }
    #[func]
    fn plots(&self) -> i64 {
        mechanics::PLOTS as i64
    }
    /// What grows in plot `k` (-1 for nothing), and the seconds until it is ripe.
    #[func]
    fn plot_berry(&self, k: i64) -> i64 {
        self.game.patch.get(k as usize).and_then(|p| p.berry).map_or(-1, |b| b as i64)
    }
    #[func]
    fn plot_left(&self, k: i64) -> f64 {
        self.game.patch.get(k as usize).map_or(0.0, |p| p.left)
    }
    #[func]
    fn berry_kinds(&self) -> i64 {
        mechanics::BERRIES.len() as i64
    }
    #[func]
    fn berry_name(&self, b: i64) -> GString {
        GString::from(mechanics::BERRIES.get(b as usize).map_or("", |x| x.0))
    }
    #[func]
    fn berry_hours(&self, b: i64) -> i64 {
        mechanics::BERRIES.get(b as usize).map_or(0, |x| x.1 as i64)
    }
    #[func]
    fn berry_text(&self, b: i64) -> GString {
        let minutes = |s: f64| (s / 60.0).round();
        let text = match b as usize {
            mechanics::LEPPA => "All your skills are ready again at once.".into(),
            mechanics::PINAP => format!("x{:.0} gold for {} minutes.", mechanics::PINAP_GOLD, minutes(mechanics::PINAP_TIME)),
            f => format!("Every monster that likes {} food does +{:.0}% damage for {} minutes.", mechanics::FLAVOURS.get(f).map_or("", |x| x).to_lowercase(), (mechanics::TREAT - 1.0) * 100.0, minutes(mechanics::TREAT_TIME)),
        };
        GString::from(text.as_str())
    }
    #[func]
    fn plant(&mut self, k: i64, berry: i64) -> bool {
        self.game.plant(k as usize, berry as usize)
    }
    /// Eat the ripe berry of plot `k`. Returns which one it was, or -1.
    #[func]
    fn eat(&mut self, k: i64) -> i64 {
        self.game.eat(k as usize).map_or(-1, |b| b as i64)
    }
    /// How many berries are ripe.
    #[func]
    fn berries_ripe(&self) -> i64 {
        self.game.patch.iter().filter(|p| p.berry.is_some() && p.left <= 0.0).count() as i64
    }
    /// Seconds a flavour still works; 5 is the Pinap's gold.
    #[func]
    fn treat_left(&self, f: i64) -> f64 {
        self.game.treats.get(f as usize).copied().unwrap_or(0.0)
    }

    // ----- mystery gifts -----

    #[func]
    fn gifts(&self) -> i64 {
        self.game.gifts as i64
    }
    #[func]
    fn open_gift(&mut self) -> bool {
        self.game.open_gift(&self.data, &mut self.events).is_some()
    }
    /// Seconds of double damage left.
    #[func]
    fn x_attack_left(&self) -> f64 {
        self.game.x_attack
    }

    // ----- Poké Jobs -----

    #[func]
    fn has_jobs(&self) -> bool {
        self.game.has_jobs()
    }
    #[func]
    fn job_count(&self) -> i64 {
        self.game.jobs.len() as i64
    }
    /// Everything about a job: "type", "hours", "points" (pays Battle Points), "name" (a number to pick words with),
    /// "state" (0 on offer, 1 away, 2 back), "left" (seconds), "team" (Pokédex numbers of who is there), "right" (how
    /// many of them have the type), "pay" and "best" (what they bring, and the most it can be).
    #[func]
    fn job(&self, k: i64) -> VarDictionary {
        let mut d = VarDictionary::new();
        let Some(j) = usize::try_from(k).ok().and_then(|k| self.game.jobs.get(k)) else { return d };
        let k = k as usize;
        let open = j.team.is_empty();
        let team = &j.team;
        let numbers: PackedInt32Array = team.iter().map(|&i| self.game.heroes[i].number as i32).collect();
        let right = team.iter().filter(|&&i| self.data.creature(self.game.heroes[i].number).is_some_and(|c| c.types.contains(&j.wants))).count();
        d.set("type", j.wants as i64);
        d.set("hours", mechanics::JOB_HOURS[j.length] as i64);
        d.set("points", j.points);
        d.set("egg", j.egg);
        d.set("name", j.name as i64);
        d.set("state", if open { 0i64 } else if j.left > 0.0 { 1 } else { 2 });
        d.set("left", j.left);
        d.set("team", &numbers);
        d.set("right", right as i64);
        d.set("pay", self.game.job_pay(&self.data, k, j.worth));
        d.set("best", self.game.job_pay(&self.data, k, 1.0));
        d
    }
    /// Who could go, by their place in the list: only the right type, the ones you miss least first.
    #[func]
    fn job_candidates(&self, k: i64) -> PackedInt32Array {
        usize::try_from(k).map_or_else(|_| PackedInt32Array::new(), |k| self.game.job_candidates(&self.data, k).iter().map(|&i| i as i32).collect())
    }
    /// The most jobs there can be at a time.
    #[func]
    fn job_most(&self) -> i64 {
        mechanics::JOBS as i64 + rules::ITEM_MAX[rules::EXP_SHARE] as i64
    }
    /// Who on your team is from the same family (Pokédex numbers).
    #[func]
    fn family_on_team(&self, number: i64) -> PackedInt32Array {
        let Some(n) = self.ok_number(number) else { return PackedInt32Array::new() };
        let family = self.data.dex[n as usize - 1].family;
        self.game.heroes.iter().filter(|h| self.data.creature(h.number).is_some_and(|c| c.family == family)).map(|h| h.number as i32).collect()
    }
    /// How many can go on one job.
    #[func]
    fn job_size(&self) -> i64 {
        mechanics::JOB_TEAM as i64
    }
    /// What these would bring.
    #[func]
    fn job_pay(&self, k: i64, team: PackedInt32Array) -> f64 {
        let team = self.places(&team);
        match usize::try_from(k) {
            Ok(k) if k < self.game.jobs.len() => self.game.job_pay(&self.data, k, self.game.job_worth(&team)),
            _ => 0.0,
        }
    }
    #[func]
    fn send_job(&mut self, k: i64, team: PackedInt32Array) -> bool {
        let team = self.places(&team);
        usize::try_from(k).is_ok_and(|k| self.game.send_job(&self.data, k, &team))
    }
    /// Take what they brought: "gold", "points" and "hatched" (a Pokédex number, or 0). Empty if they are not back.
    #[func]
    fn finish_job(&mut self, k: i64) -> VarDictionary {
        let mut d = VarDictionary::new();
        if let Some((gold, points, hatched)) = usize::try_from(k).ok().and_then(|k| self.game.finish_job(&self.data, k)) {
            d.set("gold", gold);
            d.set("points", points);
            d.set("hatched", hatched as i64);
        }
        d
    }
    /// How many Eggs this creature's family hatched from, and what each adds in percent.
    #[func]
    fn eggs_of(&self, number: i64) -> i64 {
        self.ok_number(number).map_or(0, |n| self.game.eggs_of(self.data.dex[n as usize - 1].family) as i64)
    }
    #[func]
    fn egg_percent(&self) -> i64 {
        (mechanics::EGG_BOOST * 100.0).round() as i64
    }

    // ----- Who's That Pokémon, and tired Big ones -----

    /// Four Pokédex numbers to choose from, then the right one. Empty if it is not time yet.
    #[func]
    fn quiz(&self) -> PackedInt32Array {
        self.game.quiz(&self.data).map_or_else(PackedInt32Array::new, |(right, all)| all.iter().chain([&right]).map(|&n| n as i32).collect())
    }
    /// The gold for a right answer, or 0.
    #[func]
    fn answer_quiz(&mut self, number: i64) -> f64 {
        self.game.answer_quiz(&self.data, number.max(0) as u32).map_or(0.0, |x| x.1)
    }
    #[func]
    fn quiz_streak(&self) -> i64 {
        self.game.stats.streak as i64
    }
    /// HP the Big creature in the way has lost because you are stuck at it, in percent.
    #[func]
    fn tired_percent(&self) -> i64 {
        (self.game.tired() * 100.0).floor() as i64
    }
    /// How many jobs are done and wait to be collected.
    #[func]
    fn jobs_done(&self) -> i64 {
        self.game.jobs.iter().filter(|j| !j.team.is_empty() && j.left <= 0.0).count() as i64
    }

    // ----- Pokédex -----

    #[func]
    fn registered(&self) -> i64 {
        self.game.registered(&self.data) as i64
    }
    /// What all of them add to the whole team's damage, in percent.
    #[func]
    fn dex_percent(&self) -> f64 {
        (self.game.dex_mult(&self.data) - 1.0) * 100.0
    }
    #[func]
    fn types_of(&self, number: i64) -> PackedInt32Array {
        self.ok_number(number).map_or_else(PackedInt32Array::new, |n| self.data.dex[n as usize - 1].types.iter().map(|&t| t as i32).collect())
    }
    /// Types that hit this creature at least twice as hard.
    #[func]
    fn weak_to(&self, number: i64) -> PackedInt32Array {
        let Some(n) = self.ok_number(number) else { return PackedInt32Array::new() };
        (0..rules::TYPES).filter(|&t| self.data.effectiveness(t, n as usize - 1) >= 2.0).map(|t| t as i32).collect()
    }
    /// The level at which every monster gets a boost, and how much its damage is multiplied.
    #[func]
    fn master_level(&self) -> i64 {
        rules::MASTER_LEVEL as i64
    }
    #[func]
    fn master_boost(&self) -> i64 {
        rules::MASTER_BOOST as i64
    }
    /// For its Pokédex page: "category", "height" (m), "weight" (kg), "text", "from" (who it evolves from, or 0) and
    /// "into" (Pokédex numbers).
    #[func]
    fn about(&self, number: i64) -> VarDictionary {
        let mut d = VarDictionary::new();
        let Some(n) = self.ok_number(number) else { return d };
        let (category, height, weight) = &self.data.about[n as usize - 1];
        d.set("category", category.as_str());
        d.set("height", *height);
        d.set("weight", *weight);
        d.set("text", self.data.descriptions.get(n as usize - 1).copied().unwrap_or(""));
        d.set("from", self.data.dex[n as usize - 1].evolves_from as i64);
        let into: PackedInt32Array = (1..=self.data.dex.len()).filter(|&k| self.data.dex[k - 1].evolves_from == n).map(|k| k as i32).collect();
        d.set("into", &into);
        d
    }
    /// Base Attack (the better of the two) and Speed.
    #[func]
    fn base_stats(&self, number: i64) -> Vector2i {
        self.ok_number(number).map_or(Vector2i::ZERO, |n| {
            let c = &self.data.dex[n as usize - 1];
            Vector2i::new(c.attack as i32, c.speed as i32)
        })
    }
    #[func]
    fn is_legendary(&self, number: i64) -> bool {
        self.ok_number(number).is_some_and(|n| self.data.dex[n as usize - 1].legendary)
    }
    #[func]
    fn first_number(&self, r: i64) -> i64 {
        ok_trainer(r, 0).map_or(1, |(r, _)| self.data.region_start(r) as i64)
    }

    // ----- Battle Tower -----

    #[func]
    fn has_tower(&self) -> bool {
        self.game.has_tower()
    }
    #[func]
    fn tower_floors(&self) -> i64 {
        self.game.tower as i64
    }
    #[func]
    fn in_tower(&self) -> bool {
        self.game.battle.is_some_and(|b| b.region == TOWER)
    }
    /// Pokédex numbers of the next floor's team.
    #[func]
    fn tower_team(&self) -> PackedInt32Array {
        self.data.tower_team(self.game.tower + 1).iter().map(|x| x.0 as i32).collect()
    }
    #[func]
    fn tower_points(&self) -> f64 {
        self.data.tower_points(self.game.tower + 1)
    }
    /// Whether the next floor has a Tower Tycoon.
    #[func]
    fn tower_tycoon(&self) -> bool {
        (self.game.tower + 1) % mechanics::TYCOON == 0
    }
    #[func]
    fn fight_tower(&mut self) -> bool {
        self.game.fight_tower(&self.data, &mut self.events)
    }

    // ----- getting ready for a battle: region 0 to 8, 9 for the tower, 10 for a roaming legendary -----

    /// Pokédex numbers of everyone there.
    #[func]
    fn foes(&self, r: i64, who: i64) -> PackedInt32Array {
        self.foes_of(r, who).iter().map(|x| x.0 as i32).collect()
    }
    /// About how many seconds your party needs without skills, and how many there are.
    #[func]
    fn estimate(&self, r: i64, who: i64) -> Vector2 {
        let time = if r == ROAMER as i64 { self.game.roam_time() } else { self.game.battle_time(if r == TOWER as i64 { 0 } else { who.max(0) as usize }) };
        Vector2::new(self.game.seconds_for(&self.data, &self.foes_of(r, who)).min(1e6) as f32, time as f32)
    }
    /// Fill the party with the best against them. For the league (`who` = 8) against all five teams.
    #[func]
    fn best_party_for(&mut self, r: i64, who: i64) -> bool {
        let last = if r < REGIONS as i64 && who == GYMS as i64 { CHAMPION as i64 } else { who };
        let foes: Vec<(u32, f64)> = (who..=last).flat_map(|w| self.foes_of(r, w)).collect();
        self.game.best_party_against(&self.data, &foes, true)
    }

    // ----- the partner -----

    /// The starter chosen for this journey as it looks now, or 0.
    #[func]
    fn partner(&self) -> i64 {
        self.game.partner_now().unwrap_or(0) as i64
    }
    #[func]
    fn partner_type(&self) -> i64 {
        self.game.partner_type(&self.data).map_or(-1, |t| t as i64)
    }
    #[func]
    fn partner_percent(&self) -> i64 {
        ((mechanics::PARTNER_BOOST - 1.0) * 100.0).round() as i64
    }
    /// Who you can choose from.
    #[func]
    fn starters(&self) -> PackedInt32Array {
        self.game.starters(&self.data).iter().map(|&n| n as i32).collect()
    }
    #[func]
    fn choose_partner(&mut self, number: i64) -> bool {
        self.ok_number(number).is_some_and(|n| self.game.choose_partner(&self.data, n))
    }

    // ----- key items, medals and the Hall of Fame -----

    /// Whether key items matter yet: close to the first gym, or later.
    #[func]
    fn has_key_items(&self) -> bool {
        self.game.highest > 100 || self.game.ascensions > 0 || (0..rules::REGIONS).any(|r| self.game.has_key_item(r))
    }
    #[func]
    fn key_item_name(&self, r: i64) -> GString {
        GString::from(mechanics::KEY_ITEMS.get(r as usize).map_or("", |k| k.0))
    }
    #[func]
    fn key_item_text(&self, r: i64) -> GString {
        GString::from(mechanics::KEY_ITEMS.get(r as usize).map_or("", |k| k.1))
    }
    #[func]
    fn medal_kinds(&self) -> i64 {
        mechanics::MEDALS.len() as i64
    }
    /// "name", "what", "have" (medals of this kind), "all", "now" (progress) and "next" (the next goal, 0 if none).
    #[func]
    fn medal(&self, k: i64) -> VarDictionary {
        let mut d = VarDictionary::new();
        let Some((name, what, goals)) = mechanics::MEDALS.get(k as usize) else { return d };
        let have = self.game.medals_of(k as usize);
        d.set("name", *name);
        d.set("what", *what);
        d.set("have", have as i64);
        d.set("all", goals.len() as i64);
        d.set("now", self.game.medal_progress(k as usize));
        d.set("next", goals.get(have as usize).copied().unwrap_or(0.0));
        d
    }
    #[func]
    fn medal_count(&self) -> i64 {
        self.game.medal_count() as i64
    }
    #[func]
    fn medal_percent(&self) -> i64 {
        (mechanics::MEDAL_GOLD * 100.0 * self.game.medal_count() as f64).round() as i64
    }
    /// The Hall of Fame, first Champion first: "region", "seconds", "journey" and "party" (Pokédex numbers).
    #[func]
    fn hall(&self) -> Array<VarDictionary> {
        self.game
            .hall
            .iter()
            .map(|f| {
                let mut d = VarDictionary::new();
                d.set("region", f.region as i64);
                d.set("seconds", f.seconds);
                d.set("journey", f.journey as i64);
                d.set("party", &f.party.iter().map(|&n| n as i32).collect::<PackedInt32Array>());
                d
            })
            .collect()
    }

    // ----- statistics -----

    /// Names and values for the statistics page.
    #[func]
    fn statistics(&self) -> VarDictionary {
        let s = &self.game.stats;
        let mut d = VarDictionary::new();
        d.set("seconds", s.seconds);
        d.set("wins", s.kills);
        d.set("bosses", s.bosses as f64);
        d.set("gold", s.gold_earned);
        d.set("best", self.game.best_ever.max(self.game.highest) as i64);
        d.set("ascensions", self.game.ascensions as i64);
        d.set("points", self.game.bp_earned);
        d.set("shinies", self.game.shinies.len() as i64);
        d.set("badges", self.game.badges.iter().map(|b| b.count_ones() as i64).sum::<i64>());
        d
    }

    // ----- shinies -----

    /// How many times this creature's family was found shiny, in all ascensions.
    #[func]
    fn times_shiny(&self, number: i64) -> i64 {
        self.ok_number(number).map_or(0, |n| self.game.times_shiny(self.data.dex[n as usize - 1].family) as i64)
    }
    /// Whether it was found since the last ascension. It cannot be found again before the next one.
    #[func]
    fn shiny_found(&self, number: i64) -> bool {
        self.ok_number(number).is_some_and(|n| self.game.found.contains(&self.data.dex[n as usize - 1].family))
    }
    /// Whether this creature's family is shiny.
    #[func]
    fn is_shiny(&self, number: i64) -> bool {
        self.ok_number(number).is_some_and(|n| self.game.is_shiny(&self.data, n))
    }
    /// How many families are shiny, in one region or (with -1) in all of them.
    #[func]
    fn shiny_count(&self, region: i64) -> i64 {
        let count = |r: i64| self.families(r).iter().filter(|&&n| self.game.is_shiny(&self.data, n)).count() as i64;
        if region < 0 { self.game.shiny_families() as i64 } else { count(region) }
    }
    /// The final evolution to hunt for every family that can be found shiny in a region.
    #[func]
    fn shiny_families(&self, region: i64) -> PackedInt32Array {
        self.families(region).into_iter().map(|n| n as i32).collect()
    }
    #[func]
    fn hunt_zone(&self, number: i64) -> i64 {
        self.ok_number(number).map_or(1, |n| self.data.hunt_zone(n) as i64)
    }
    /// Go to this family's Big final evolution, where its shiny can appear, and stop Auto.
    #[func]
    fn hunt(&mut self, number: i64) {
        if let Some(n) = self.ok_number(number) {
            self.game.hunt(&self.data, n, &mut self.events);
        }
    }
    #[func]
    fn shiny_odds(&self) -> i64 {
        (rules::SHINY_ODDS as f64 / self.game.shiny_luck()).round() as i64
    }
    /// What all shinies together add to the whole team's damage, in percent.
    #[func]
    fn shiny_boost(&self) -> f64 {
        (rules::SHINY_TEAM.powi(self.game.shiny_families() as i32) - 1.0) * 100.0
    }

    // ----- regions, gyms and leagues -----

    #[func]
    fn region_count(&self) -> i64 {
        REGIONS as i64
    }
    /// The region the best zone is in.
    #[func]
    fn region(&self) -> i64 {
        self.data.region_of(self.game.highest) as i64
    }
    #[func]
    fn region_name(&self, r: i64) -> GString {
        GString::from(ok_trainer(r, 0).map_or("", |(r, _)| self.data.regions[r].name.as_str()))
    }
    #[func]
    fn region_last_zone(&self, r: i64) -> i64 {
        ok_trainer(r, 0).map_or(0, |(r, _)| (self.data.region_ends[r] * rules::PER) as i64)
    }
    #[func]
    fn trainer_name(&self, r: i64, who: i64) -> GString {
        GString::from(ok_trainer(r, who).map_or("", |(r, w)| self.data.regions[r].trainers[w].name.as_str()))
    }
    #[func]
    fn trainer_place(&self, r: i64, who: i64) -> GString {
        GString::from(ok_trainer(r, who).map_or("", |(r, w)| self.data.regions[r].trainers[w].place.as_str()))
    }
    /// The badge, ribbon or trophy for beating them.
    #[func]
    fn trainer_prize(&self, r: i64, who: i64) -> GString {
        GString::from(ok_trainer(r, who).map_or("", |(r, w)| self.data.regions[r].trainers[w].prize.as_str()))
    }
    /// The type their prize boosts, -1 for a Champion.
    #[func]
    fn trainer_type(&self, r: i64, who: i64) -> i64 {
        ok_trainer(r, who).map_or(-1, |(r, w)| self.data.regions[r].trainers[w].kind as i64)
    }
    /// Pokédex numbers of their team, in fighting order.
    #[func]
    fn trainer_team(&self, r: i64, who: i64) -> PackedInt32Array {
        ok_trainer(r, who).map_or_else(PackedInt32Array::new, |(r, w)| self.data.regions[r].trainers[w].team.iter().map(|m| m.0 as i32).collect())
    }
    #[func]
    fn gym_zone(&self, r: i64, who: i64) -> i64 {
        ok_trainer(r, who).filter(|x| x.1 < GYMS).map_or(0, |(r, w)| self.data.gym_zone(r, w) as i64)
    }
    #[func]
    fn has_badge(&self, r: i64, who: i64) -> bool {
        ok_trainer(r, who).is_some_and(|(r, w)| self.game.has_badge(r, w))
    }
    /// Gym badges earned in a region, 0 to 8.
    #[func]
    fn badge_count(&self, r: i64) -> i64 {
        ok_trainer(r, 0).map_or(0, |(r, _)| (self.game.badges[r] & 0xff).count_ones() as i64)
    }
    /// What a prize does: "Rock x2, Everyone +25%".
    #[func]
    fn prize_text(&self, r: i64, who: i64) -> GString {
        let text = ok_trainer(r, who).map_or(String::new(), |(r, w)| {
            let all = (rules::BADGE_ALL - 1.0) * 100.0;
            match usize::try_from(self.data.regions[r].trainers[w].kind) {
                _ if w == CHAMPION => format!("Everyone x{:.0}", rules::TROPHY_ALL),
                Ok(t) => format!("{} x{:.0}, Everyone +{all:.0}%", rules::TYPE_NAMES[t], rules::BADGE_TYPE),
                Err(_) => format!("Everyone +{all:.0}%"),
            }
        });
        GString::from(text.as_str())
    }
    /// Everyone's damage multiplier from all badges, ribbons and trophies together.
    #[func]
    fn badges_all(&self) -> f64 {
        self.game.badge_boosts(&self.data).all
    }
    /// One type's extra multiplier from all of them.
    #[func]
    fn badges_type(&self, t: i64) -> f64 {
        usize::try_from(t).ok().filter(|&t| t < rules::TYPES).map_or(1.0, |t| self.game.badge_boosts(&self.data).by_type[t])
    }
    /// The region whose league is the only thing left to beat, or -1.
    #[func]
    fn at_league(&self) -> i64 {
        self.game.at_league(&self.data).map_or(-1, |r| r as i64)
    }
    #[func]
    fn can_challenge(&self, r: i64, who: i64) -> bool {
        ok_trainer(r, who).is_some_and(|(r, w)| self.game.can_challenge(&self.data, r, w))
    }
    #[func]
    fn challenge(&mut self, r: i64, who: i64) -> bool {
        ok_trainer(r, who).is_some_and(|(r, w)| self.game.challenge(&self.data, r, w, &mut self.events))
    }
    /// Stop the battle and go back to the zone. A roaming legendary gets away.
    #[func]
    fn leave_battle(&mut self) {
        self.game.leave_battle(&self.data, &mut self.events);
    }
    /// In a battle against a trainer or a roaming legendary.
    #[func]
    fn in_battle(&self) -> bool {
        self.game.busy()
    }
    #[func]
    fn is_roaming(&self) -> bool {
        self.game.roaming
    }
    /// The roaming legendary that waits for you, or 0.
    #[func]
    fn roamer_near(&self) -> i64 {
        self.game.roamer_near().map_or(0, |r| r.number as i64)
    }
    /// How much of its HP it has left, in percent (rounded up).
    #[func]
    fn roamer_left(&self) -> i64 {
        self.game.roamer.map_or(100, |r| (r.left * 100.0 - 1e-6).ceil() as i64)
    }
    #[func]
    fn fight_roamer(&mut self) -> bool {
        self.game.fight_roamer(&self.data, &mut self.events)
    }
    #[func]
    fn battle_region(&self) -> i64 {
        self.game.battle.map_or(-1, |b| b.region as i64)
    }
    #[func]
    fn battle_who(&self) -> i64 {
        self.game.battle.map_or(-1, |b| b.who as i64)
    }
    /// How many of the trainer's team are beaten.
    #[func]
    fn battle_beaten(&self) -> i64 {
        self.game.battle.map_or(0, |b| b.mon as i64)
    }

    // ----- saving -----

    #[func]
    fn save_json(&self) -> GString {
        GString::from(self.game.to_json().as_str())
    }
    /// Load a save. Returns false (and keeps the current game) if the text is not a valid save.
    #[func]
    fn load_json(&mut self, s: GString) -> bool {
        match Game::from_json(&self.data, &s.to_string()) {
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
    #[func]
    fn come_back(&mut self, seconds: f64) -> VarDictionary {
        let away = self.game.come_back(&self.data, seconds);
        let list = |v: Vec<u32>| v.into_iter().map(|n| n as i32).collect::<PackedInt32Array>();
        let mut d = VarDictionary::new();
        d.set("gold", away.gold);
        d.set("zones", away.zones as i64);
        d.set("joined", &list(away.joined));
        d.set("points", away.points);
        d.set("shinies", &list(away.shinies));
        d
    }

    // ----- helpers -----

    /// Number for display: 33,840 in full, then 1.46e8 (rounded down).
    #[func]
    fn format_number(&self, n: f64) -> GString {
        GString::from(format_number(n).as_str())
    }

    /// Same as format_number but rounded up, for prices (so "5" never hides a price of 5.35).
    #[func]
    fn format_price(&self, n: f64) -> GString {
        GString::from(format_whole(n, true).as_str())
    }
}

impl IncrementalGame {
    fn ok_hero(&self, i: i64) -> Option<usize> {
        usize::try_from(i).ok().filter(|&i| i < self.game.heroes.len())
    }

    /// Places in the list of monsters. Anything that is not one becomes the Trainer, who can go nowhere.
    fn places(&self, team: &PackedInt32Array) -> Vec<usize> {
        team.as_slice().iter().map(|&i| self.ok_hero(i as i64).unwrap_or(0)).collect()
    }

    fn ok_number(&self, n: i64) -> Option<u32> {
        u32::try_from(n).ok().filter(|&n| n >= 1 && n as usize <= self.data.dex.len())
    }

    fn foes_of(&self, r: i64, who: i64) -> Vec<(u32, f64)> {
        let special = r == TOWER as i64 || r == ROAMER as i64;
        if special || ok_trainer(r, who).is_some() { self.game.foes(&self.data, r as usize, who.max(0) as usize) } else { vec![] }
    }

    fn families(&self, region: i64) -> Vec<u32> {
        let Some((r, _)) = ok_trainer(region, 0) else { return vec![] };
        (self.data.region_start(r)..=self.data.region_ends[r]).filter(|&n| self.data.family_final(n) == n).collect()
    }

    fn ok_move(&self, m: i64) -> Option<u16> {
        u16::try_from(m).ok().filter(|&m| (m as usize) < self.data.moves.len())
    }

    fn sp(&self) -> usize {
        self.game.monster.as_ref().map_or_else(|| self.data.dex_of(self.game.zone), |m| m.sp)
    }
}

/// Number for display, rounded down.
pub fn format_number(n: f64) -> String {
    format_whole(n, false)
}

/// Whole numbers with commas up to 99,999, then scientific notation with three digits: 1.46e8.
pub fn format_whole(n: f64, round_up: bool) -> String {
    if !n.is_finite() {
        return "Infinity".into();
    }
    let n = n.max(0.0);
    let whole = |v: f64| if round_up { (v - 1e-9).ceil().max(0.0) } else { (v + 1e-9).floor() };
    if whole(n) < 100_000.0 {
        return commas(whole(n) as u64);
    }
    let mut e = n.log10().floor() as i32;
    let digits = |e: i32| {
        let v = n / 10f64.powi(e - 2);
        if round_up { (v - 1e-6).ceil() } else { (v + 1e-6).floor() }
    };
    // log10 can be off by a hair next to a power of ten, and rounding up can carry over.
    if digits(e) >= 1000.0 {
        e += 1;
    } else if digits(e) < 100.0 {
        e -= 1;
    }
    let v = digits(e) as u64;
    format!("{}.{:02}e{e}", v / 100, v % 100)
}

fn commas(v: u64) -> String {
    let s = v.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn numbers() {
        use super::{format_number as f, format_whole};
        assert_eq!(f(5.0), "5");
        assert_eq!(f(2.5), "2");
        assert_eq!(f(950.0), "950");
        assert_eq!(f(33_840.0), "33,840");
        assert_eq!(f(99_999.9), "99,999");
        assert_eq!(f(100_000.0), "1.00e5");
        assert_eq!(f(146_700_000.0), "1.46e8");
        assert_eq!(f(9.999e20), "9.99e20");
        assert_eq!(format_whole(9.999e20, true), "1.00e21");
        assert_eq!(format_whole(146_700_000.0, true), "1.47e8");
        assert_eq!(f(1e276), "1.00e276");
        assert_eq!(f(2.75e275), "2.75e275");
        assert_eq!(format_whole(5.35, true), "6");
        assert_eq!(format_whole(5.0, true), "5");
        for e in 5..300 {
            assert_eq!(f(10f64.powi(e)), format!("1.00e{e}"));
        }
    }
}
