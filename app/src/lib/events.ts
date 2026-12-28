import { CHAMPION, g, GYMS, list, num, refresh, s, TOWER } from './state.svelte';
import { coins, critical, flash, float } from './fx';
import { prefetch } from './pics';
import { play } from './sound';
import { LEVELS, longTime, names, s_ } from './text';
import { isQuiet, toast } from './toast';

const name = (n: number) => g.name_of(n);
const bp = (n: number) => float(`+${num(n)} BP`, 0.5, 0.36, '#d9a6ff', 24);
let partner = 0;

/** The creature flinches (Stage.svelte listens). */
export const flinch = new EventTarget();

/** Everything that happened since the last look, as sounds, flying coins and messages. */
export function handleEvents() {
  const events = g.take_events() as any[];
  if (events.length === 0) return;
  let news = '';
  let hold = 4;
  let champion = '';
  let points = ''; // on their own, or a new gym's message would replace them
  let medal = '';
  let changed = false;
  for (const e of events) {
    switch (e.kind) {
      case 'spawned':
        s.monster++;
        s.dead = false;
        prefetch(g.monster_dex_number() + 1);
        break;
      case 'critical':
        critical(e.number, e.share, () => flinch.dispatchEvent(new Event('hit')));
        break;
      case 'killed':
        s.dead = true;
        coins(num(e.gold), e.boss);
        if (e.count > 1) float(`Overkill x${num(e.count)}`, 0.66, 0.45, '#ff9a70', 15);
        if (e.lucky) float('Lucky! x10 Gold', 0.34, 0.42, '#ffcc33', 15);
        break;
      case 'shiny_appeared':
        play('shiny');
        news = `A shiny ${name(e.number)} appeared!`;
        hold = 3;
        break;
      case 'shiny_beaten': {
        const times = g.times_shiny(e.number);
        toast(times < 2 ? `You found a shiny ${name(e.number)}! Its whole family is shiny now, and it dropped ten minutes of gold!\nTwice The Damage, Whole Team +2%`
          : `You found a shiny ${name(e.number)} again! It dropped ten minutes of gold, and its family shines brighter.\nNow x${times + 1} Damage`, 6);
        changed = true;
        break;
      }
      case 'points_found':
        play('points');
        bp(e.points);
        points = `The Big one gave you ${num(e.points)} Battle Point${s_(e.points)}!`;
        break;
      case 'roamer_near':
        play('battle');
        break;
      case 'roamer_fight':
        news = `${name(e.number)} wants to fight!`;
        hold = 2.5;
        break;
      case 'roamer_beaten':
        play('badge');
        bp(e.points);
        news = `You beat the roaming ${name(e.number)}! It dropped five minutes of gold and ${num(e.points)} Battle Point${s_(e.points)}.`;
        hold = 5;
        break;
      case 'roamer_fled':
        play('fail');
        toast(`${name(e.number)} got away with ${Math.ceil(e.left * 100)}% of its HP. It will be back soon, still hurt.`, 5);
        break;
      case 'gym_opened':
        news = `${g.trainer_name(e.region, e.who)}'s gym is open! Look under Gyms.`;
        break;
      case 'league_reached': {
        const left = GYMS - g.badge_count(e.region);
        news = `The Elite Four of ${g.region_name(e.region)} is waiting${left ? `, but you need ${left} more badge${s_(left)}` : ''}! Look under Gyms.`;
        break;
      }
      case 'gift_opened':
        play('gift');
        if (e.gift === 'nugget') toast(`A Nugget! +${num(e.amount)} gold.`, 3.5);
        if (e.gift === 'x_attack') toast('An X Attack! Double damage for a minute.', 3.5);
        if (e.gift === 'points') toast(`${num(e.amount)} Battle Point${s_(e.amount)}! What a gift.`, 3.5);
        break;
      case 'job_done':
        play('points');
        break;
      case 'virus':
        play('shiny');
        news = `${name(e.number)} caught Pokérus! That's a good thing: +50% damage until you ascend, and it can spread in your party.`;
        hold = 5;
        break;
      case 'medal':
        medal = `New Medal: ${(g.medal(e.medal) as any).name} ${LEVELS[e.level]}`;
        break;
      case 'tower_won':
        play('badge');
        bp(e.points);
        news = `Floor ${e.floor} of the Battle Tower is yours! +${num(e.points)} Battle Point${s_(e.points)}`;
        break;
      case 'battle_started':
        play('battle');
        news = e.region === TOWER ? `Battle Tower, Floor ${g.tower_floors() + 1}!` : `${g.trainer_name(e.region, e.who)} wants to battle!`;
        hold = 2.5;
        break;
      case 'battle_won':
        play('badge');
        if (e.first) {
          const ball = g.ball_from(e.who);
          news = `You beat ${g.trainer_name(e.region, e.who)} and won the ${g.trainer_prize(e.region, e.who)}!\n${g.prize_text(e.region, e.who)}${ball >= 0 ? `\nPlus ${ball === 2 ? 'an' : 'a'} ${g.ball_name(ball)}: x${g.ball_boost(ball)} damage for one monster!` : ''}`;
          hold = ball >= 0 ? 7 : 5;
          if (e.who === CHAMPION && e.region === g.region_count() - 1) s.window = { kind: 'finale' };
          if (e.who === CHAMPION) champion = `\nYou also got the ${g.key_item_name(e.region)}: ${g.key_item_text(e.region)}\nPlus a ${g.ball_name(3)}: x${g.ball_boost(3)} damage for one monster!`;
        } else if (e.who < GYMS) {
          news = `You beat ${g.trainer_name(e.region, e.who)} again! ${g.trainer_prize(e.region, e.who)} x${g.times_won(e.region, e.who)}\n${g.prize_text(e.region, e.who)}`;
          hold = 5;
        }
        changed = true;
        break;
      case 'battle_lost':
        play('fail');
        toast(`${e.region === TOWER ? 'The tower' : g.trainer_name(e.region, e.who)} won this time. Get stronger, then try again.`, 4);
        break;
      case 'region_opened': {
        const fresh = Array.from({ length: g.type_count() }, (_, t) => t).filter((t) => g.type_region(t) === e.region).map((t) => g.type_name(t));
        news = `You are the Champion of ${g.region_name(e.region - 1)}! Welcome to ${g.region_name(e.region)}.${fresh.length ? `\nNew Type${s_(fresh.length)}: ${names(fresh)}` : ''}${champion}`;
        hold = 10;
        s.region = e.region;
        break;
      }
      case 'hero_joined':
        play('join');
        news += `${news && '\n'}${name(e.number)} joined you!`;
        changed = true;
        break;
      case 'hero_evolved':
        play('evolve');
        news += `${news && '\n'}${name(e.from)} evolved into ${name(e.number)}!`;
        changed = true;
        setTimeout(() => flash(e.number), 60);
        break;
      case 'boss_failed':
        play('fail');
        toast(e.auto_was_on ? 'Out of time! Auto is off. Get stronger, then try again.' : 'Out of time! The Big one is back at full health.');
        changed = true;
        break;
      case 'berry_ripe':
        play('gift');
        toast(`Your ${g.berry_name(g.plot_berry(e.plot))} is ripe!`, 3);
        break;
      case 'mastered':
        play('evolve');
        toast(`${name(e.number)} reached Level ${num(g.master_level())}: x${g.master_boost()} damage!`, 4);
        break;
    }
  }
  if (points) {
    news = points + (news && `\n${news}`);
    hold = Math.max(hold, 5);
  }
  if (!news && medal && !s.toast) {
    toast(`${medal}  ·  +2% Gold`, 3);
    play('points');
  } else if (news && medal) news += `\n${medal}`;
  if (news) toast(news, hold);
  // The partner evolves on the way
  const p = g.partner();
  if (partner > 0 && p === partner + 1) {
    play('evolve');
    toast(`Your partner ${name(partner)} evolved into ${name(p)}!`, 4);
  }
  partner = p;
  if (changed) refresh();
}

/** The game went on while it was closed or asleep: play that time now, then say what happened. */
export function timeAway(seconds: number) {
  const got = g.come_back(seconds) as any;
  partner = g.partner();
  s.monster++;
  s.dead = false;
  const shinies = list(got.shinies).map(name);
  if (seconds < 60 && !shinies.length) return;
  const here = Array.from({ length: g.hero_count() }, (_, i) => g.hero_number(i));
  const fresh = here.filter((n) => list(got.joined).includes(n));
  if (seconds >= 600 && (!s.window || s.window.kind === 'welcome')) {
    s.window = { kind: 'welcome', away: { seconds, gold: got.gold, zones: got.zones, points: got.points, joined: fresh, shinies: list(got.shinies) } };
    return;
  }
  let joined = fresh.map(name);
  if (joined.length > 3) joined = [...joined.slice(-2), `${joined.length - 2} More`];
  const lines = [`Welcome back! Your team kept going for ${longTime(seconds)}.`];
  if (got.gold > 0) lines.push(`Gold: +${num(got.gold)}`);
  if (got.zones > 0) lines.push(`New Zones: ${got.zones}`);
  if (g.jobs_done() > 0) lines.push(`Jobs Done: ${g.jobs_done()}`);
  if (g.berries_ripe() > 0) lines.push(`Ripe Berries: ${g.berries_ripe()}`);
  if (got.points > 0) lines.push(`Battle Points Found: ${num(got.points)}`);
  if (joined.length) lines.push(`Joined: ${names(joined)}`);
  if (shinies.length) lines.push(`Now Shiny: ${names(shinies)}`);
  toast(lines.join('\n'), 8);
}

/** Every feature says hello once, when it first appears. `s.hints` is saved with the game. */
const HINTS: Record<string, [string, () => boolean]> = {
  party: ['You have a team now! Put six monsters in your party for x3 damage: press + Party on their rows, or Best.', () => g.hero_count() > 4],
  nature: ['Every monster has a nature: the heart on its row. Press one to see what it does, and which berries it likes.', () => g.hero_count() > 3],
  berries: ['You have a berry patch! Look under More, then Berries: plant one, and eat it when it is ripe.', () => g.has_patch()],
  gift: ['A Mystery Gift! Press the parcel to open it. Up to three wait for you, also while you are away.', () => g.gifts() > 0],
  weather: ['The weather is changing! It makes some types stronger for a while. The bar under the place name shows which.', () => g.weather() >= 0],
  jobs: ['Poké Jobs are open! Under Jobs you can send monsters away to earn gold and Battle Points.', () => g.has_jobs()],
  ascend: ['You can ascend now! Look under Ascend: you start again, but Battle Points make you stronger for good.', () => g.points_waiting() >= 1],
  roamer: ['A roaming legendary is near! It waits for you. Pick a good party first, then press its button.', () => g.roamer_near() > 0],
  mega: ["The Key Stone is yours! Press the M on a monster's picture to Mega Evolve it.", () => g.has_key_stone()],
  balls: ['A ball! Press the ball at the bottom, and give it to the monster you like best.', () => [0, 1, 2, 3].some((k) => g.balls_free(k) > 0)],
  tower: ['The Battle Tower is open! You find it under Gyms. Every floor pays Battle Points once.', () => g.has_tower()],
  quiz: ["Who's That Pokémon? Press the question mark and name the shadow. Right answers pay gold.", () => g.quiz().length > 0],
  tired: ['Stuck? Whoever stands in your way loses 2% of its HP every hour. Try again later!', () => g.tired_percent() >= 2 || g.trainers_tired_percent(g.at_league()) >= 2],
};

export function lookForHints() {
  if (isQuiet() || s.window || g.in_battle()) return;
  for (const [k, [text, there]] of Object.entries(HINTS)) {
    if (!s.hints.includes(k) && there()) {
      s.hints.push(k);
      toast(text, 7);
      play('learn');
      return;
    }
  }
}
