"""Makes the game data spreadsheet from the game itself.

node tools/game_data.mjs > /tmp/game.json && python3 tools/game_data.py /tmp/game.json "Game Data.xlsx"
Then bring the file into the Sheet (link in docs/HANDOVER.md) and delete the sheets it replaces. Needs openpyxl.
"""
import json
import re
import sys
from pathlib import Path

from openpyxl import Workbook
from openpyxl.formatting.rule import CellIsRule
from openpyxl.styles import Alignment, Font, PatternFill
from openpyxl.utils import get_column_letter

ROOT = Path(__file__).resolve().parent.parent
d = json.loads(Path(sys.argv[1]).read_text())
src = (ROOT / "rust/src/rules.rs").read_text() + (ROOT / "rust/src/mechanics.rs").read_text()


def c(name):
    """A number straight from the rules, so this never goes stale."""
    v = re.search(rf"pub const {name}: \w+ = ([\d_.]+);", src).group(1).replace("_", "")
    v = float(v)
    return int(v) if v == int(v) else v


HEAD, YELLOW = PatternFill("solid", fgColor="E9DDF5"), PatternFill("solid", fgColor="FFF4C2")
wb = Workbook()


def sheet(name, heads, rows, widths, edit=(), formats={}, wrap=()):
    ws = wb.create_sheet(name)
    ws.append(heads)
    for r in rows:
        ws.append(r)
    for i, w in enumerate(widths, 1):
        L = get_column_letter(i)
        ws.column_dimensions[L].width = w
        ws[f"{L}1"].fill, ws[f"{L}1"].font = HEAD, Font(bold=True)
        for k in range(2, len(rows) + 2):
            cell = ws[f"{L}{k}"]
            cell.alignment = Alignment(vertical="top", wrap_text=heads[i - 1] in wrap)
            if heads[i - 1] in edit:
                cell.fill = YELLOW
            if heads[i - 1] in formats:
                cell.number_format = formats[heads[i - 1]]
    ws.freeze_panes = "A2"
    ws.auto_filter.ref = f"A1:{get_column_letter(len(heads))}{len(rows) + 1}"
    return ws


BIG = '[<100000]#,##0;0.00E+0'
pct = lambda x: round(x, 4)
region = lambda n: next(r["name"] for r in reversed(d["regions"]) if n >= r["first"])

rules = [
    ["Zones", "Wins to clear a zone", c("KILLS_NEEDED"), "wins", "How many creatures you beat to open the next zone; zones 1 to 9 take only as many as their number"],
    ["Zones", "Zones per creature", c("PER"), "zones", "The last of them has the Big one"],
    ["Zones", "Time to beat a Big one", c("BOSS_TIME"), "seconds", ""],
    ["Zones", "HP of a Big one", c("BOSS_HP"), "times", "Compared with a normal one in the same zone"],
    ["Zones", "HP of a Big legendary", c("LEGENDARY_HP"), "times", "On top of the line above"],
    ["Zones", "Tired walls", c("TIRED"), "of its HP an hour", "What a Big one, or a region's gym leaders and Elite Four, loses while it stands in your way"],
    ["Damage", "Your own damage", c("BASE_DPS"), "damage a second", "Before you have any monsters"],
    ["Damage", "Price of the next level", c("COST_GROWTH"), "times", "Every level costs 7% more than the one before"],
    ["Damage", "Damage doubles every", c("DOUBLE"), "levels", "Of that monster"],
    ["Damage", "Level with a big boost", c("MASTER_LEVEL"), "level", "Every monster gets it once"],
    ["Damage", "That boost", c("MASTER_BOOST"), "times", ""],
    ["Damage", "Moves come at", c("MOVE_LEVELS"), "times their real level", ""],
    ["Damage", "Move of a monster's own type", c("SAME_TYPE"), "times its power", ""],
    ["Damage", "Moves that are not attacks", c("TEAM_MOVE"), "times", "For the whole team"],
    ["Damage", "Moves that give gold", c("GOLD_MOVE"), "times the gold", "Pay Day, Make It Rain, Happy Hour"],
    ["Damage", "Legendaries", c("LEGENDARY_DAMAGE"), "times", "Damage of a legendary on your team"],
    ["Damage", "Critical hits", c("CRITICAL"), "times", "The chance is Speed divided by 512, every second"],
    ["Damage", "A type that would do nothing", c("NO_EFFECT"), "times", "So nobody is ever useless"],
    ["Trainer", "Boost for the whole team", c("TRAINER_TEAM"), "a level", "The levels add up"],
    ["Trainer", "Upgrade every", c("TRAINER_STEP"), "levels", ""],
    ["Trainer", "Each upgrade", c("TRAINER_BOOST"), "times", "Damage of the whole team"],
    ["Party", "Places", c("PARTY"), "monsters", ""],
    ["Party", "Boost", c("PARTY_BOOST"), "times", ""],
    ["Party", "Mega Evolution", c("MEGA_BOOST"), "times", "One monster at a time, two with the Mega Ring"],
    ["Party", "Partner", c("PARTNER_BOOST"), "times", "For all monsters of its type, until you ascend"],
    ["Party", "Weather", c("WEATHER_BOOST"), "times", "For the types it helps"],
    ["Gyms", "Time for a gym", c("GYM_TIME"), "seconds", "For the whole team"],
    ["Gyms", "Time for each Elite Four member and Champion", c("LEAGUE_TIME"), "seconds", ""],
    ["Gyms", "Badge: damage of its type", c("BADGE_TYPE"), "times", "x3, x4 and so on when you win it again after ascending"],
    ["Gyms", "Badge: damage of everyone", c("BADGE_ALL"), "times", "Counts once for each gym"],
    ["Gyms", "Champion's trophy", c("TROPHY_ALL"), "times", "Damage of everyone"],
    ["Shinies", "Chance", c("SHINY_ODDS"), "1 in", "Only Big final evolutions, each family once per ascension"],
    ["Shinies", "Gold", c("SHINY_TREASURE"), "seconds of gold", ""],
    ["Shinies", "Damage of its family", c("SHINY_BOOST"), "more each time", "x2, x3, x4..."],
    ["Shinies", "Damage of the whole team", c("SHINY_TEAM"), "times", "For every family that is shiny"],
    ["Battle Points", "First one after zone", c("BP_ZONE"), "zone", "Points are (zones beaten / 100) to the power of the next line"],
    ["Battle Points", "Power", c("BP_POWER"), "", ""],
    ["Battle Points", "Big ones carry extra", c("BP_CHANCE"), "chance", "From zone 100 on, the first time you beat them"],
    ["Battle Points", "Each unspent point", c("BP_HELD"), "more damage", ""],
    ["Roaming legendaries", "From zone", c("ROAM_ZONE"), "zone", ""],
    ["Roaming legendaries", "Time to beat one", c("ROAM_TIME"), "seconds", "If it gets away it stays hurt"],
    ["Roaming legendaries", "Shortest wait for the next", c("ROAM_WAIT"), "seconds", "At most twice that; three wait for you"],
    ["Gifts", "From zone", c("GIFT_ZONE"), "zone", ""],
    ["Gifts", "Shortest wait", c("GIFT_WAIT"), "seconds", "At most twice that; three wait for you"],
    ["Gifts", "Nugget", c("NUGGET"), "seconds of gold", ""],
    ["Gifts", "X Attack", c("X_ATTACK_TIME"), "seconds", "Twice the damage"],
    ["Who's That Pokémon", "Shortest wait", c("QUIZ_WAIT"), "seconds", "At most twice that"],
    ["Who's That Pokémon", "Gold", c("QUIZ_GOLD"), "seconds of gold", "10% more for every right one in a row, up to twice as much"],
    ["Poké Jobs", "From zone", c("JOB_ZONE"), "zone", ""],
    ["Poké Jobs", "Jobs at a time", c("JOBS"), "jobs", "More with the Exp. Share"],
    ["Poké Jobs", "Monsters for each job", c("JOB_TEAM"), "monsters", "Only of the type it wants"],
    ["Poké Jobs", "Egg", c("EGG_BOOST"), "more damage", "For its whole family, for good, every time"],
    ["Berries", "From zone", c("BERRY_ZONE"), "zone", ""],
    ["Berries", "Plots", c("PLOTS"), "plots", ""],
    ["Pokédex", "Every creature met", c("DEX_BONUS"), "more damage", "For the whole team, for good"],
    ["Medals", "Every medal", c("MEDAL_GOLD"), "more gold", ""],
    ["Pokérus", "Boost", c("VIRUS_BOOST"), "times", "1 win in 21,845 gives it to a party member"],
]
# From `cargo run --release --example spread -- 1 60 240 720 1440` and the tuner; measure again after a retune
# From `--example spread -- 4 0 60 240 720 1440`, the average
journey = [
    ["Perfect play, all day and night", 1, 6, 20, 42, 104, 134, 201, 265, 384],
    ["15 minutes, then an hour away", 2, 9, 32, 67, 141, 204, 252, 405, 500],
    ["15 minutes, then 4 hours away", 7, 21, 61, 131, 289, 410, 513, 762, 941],
    ["15 minutes, twice a day", 17, 51, 146, 290, 602, 922, 1055, 1712, 1949],
    ["15 minutes, once a day", 46, 96, 242, 477, 975, 1403, 1701, 2653, 3151],
]

ws = wb.active
ws.title = "Start Here"
for r in [["Erin's First Incremental: Game Data"], [], ["Made from the game itself on 28 December 2026, so these are the numbers it really uses."],
          ["Want something different? Change a yellow cell, then tell Claude \"update the game from the sheet\" and what you changed."], [], ["Tab", "What it holds"],
          ["Rules", "The main numbers, sorted by part of the game"], ["Creatures", "All 1,025: where they live, HP, stats, ability and Pokédex text"], ["Gyms", "Every gym leader, Elite Four member and Champion with their team and prize"],
          ["Moves", "Every move, what it does and how strong it is"], ["Items", "Held items, key items, balls and berries"], ["Natures", "The 25 natures and what each one helps with"], ["Abilities", "What every ability does, and how many creatures have it"],
          ["Weather", "Which types each kind of weather helps"], ["Medals", "What earns a medal"], ["Type Chart", "How much damage each type does to every other type"], ["Journey", "The day each Champion falls, for different ways to play"]]:
    ws.append(r)
ws["A1"].font = Font(bold=True, size=16)
ws["A6"].fill = ws["B6"].fill = HEAD
ws["A6"].font = ws["B6"].font = Font(bold=True)
ws.column_dimensions["A"].width, ws.column_dimensions["B"].width = 16, 80

sheet("Rules", ["Part", "Rule", "Value", "Unit", "Good To Know"], rules, [21, 40, 11, 22, 62], edit=["Value"], formats={"Value": "#,##0.##"}, wrap=["Good To Know"])
sheet("Creatures", ["No.", "Name", "Type 1", "Type 2", "Region", "First Zone", "HP", "HP Of The Big One", "Attack", "Speed", "Critical", "Evolves From", "Ability", "What The Ability Does", "Legendary", "Mega", "Moves", "First Level Costs", "Category", "Pokédex Text"],
      [[x["n"], x["name"], x["types"][0], (x["types"] + [""])[1] or None, region(x["n"]), x["from"], x["hp"], x["big"], x["attack"], x["speed"], pct(x["crit"]), x["after"] or None, x["ability"], x["does"], "Yes" if x["legendary"] else None, "Yes" if x["mega"] else None, x["moves"], x["cost"], x["category"], x["text"]] for x in d["creatures"]],
      [7, 16, 10, 10, 10, 11, 12, 18, 9, 9, 9, 15, 17, 48, 11, 8, 8, 17, 22, 70], edit=["Name", "Pokédex Text"], formats={"HP": BIG, "HP Of The Big One": BIG, "First Level Costs": BIG, "Critical": "0%", "First Zone": "#,##0"}, wrap=["What The Ability Does", "Pokédex Text"])
jobs = ["Gym"] * 8 + ["Elite Four"] * 4 + ["Champion"]
sheet("Gyms", ["Region", "What", "Trainer", "Type", "Prize", "What It Does", "From Zone", "Ball", "Team", "HP Of The Team", "Place"],
      [[r["name"], f"Gym {w + 1}" if w < 8 else jobs[w], t["name"], t["type"] or None, t["prize"], t["gives"], t["zone"], t["ball"] or None, ", ".join(t["team"]), sum(d["teams"][ri][w]), t["place"]] for ri, r in enumerate(d["regions"]) for w, t in enumerate(r["trainers"])],
      [10, 12, 20, 11, 24, 28, 11, 13, 56, 16, 24], edit=["Team"], formats={"HP Of The Team": BIG, "From Zone": "#,##0"}, wrap=["Team"])
mv = json.loads((ROOT / "data/moves.json").read_text())
types = [t["name"] for t in d["types"]]
mt = json.loads((ROOT / "data/move_types.json").read_text())
learners = [0] * len(mv["moves"])
for l in mv["learn"]:
    for _, m in l:
        learners[m] += 1
gold = {"Pay Day", "Make It Rain", "Happy Hour"}
sheet("Moves", ["Move", "Type", "Power", "What It Does", "Creatures That Learn It"],
      [[m[0], types[mt[i]] if 0 <= mt[i] < 18 else None, m[1] or None, "+25% Gold" if m[0] in gold else (f"+{m[1]}% Damage For Itself" if m[1] else "+1% Damage For The Whole Team"), learners[i]] for i, m in enumerate(mv["moves"])],
      [26, 12, 9, 32, 25], edit=["Power"])
items = [["Held Item", x["name"], x["each"] + " For Every Level", f"{x['first']}, then {x['second']}, and so on", x["max"], x["full"] or None] for x in d["items"]]
items += [["Key Item", r["key"], r["keyText"], f"Beat the Champion of {r['name']}", None, None] for r in d["regions"]]
where = ["1st gym of every region", "4th gym of every region", "8th gym of every region", "Champion of every region"]
items += [["Ball", b[0], f"x{b[1]:g} Damage For One Monster", where[i], 9, "They come back when you ascend"] for i, b in enumerate(d["balls"])]
items += [["Berry", b[0], b[2], f"Grows in {b[1]} hour{'s' if b[1] != 1 else ''}", None, None] for b in d["berries"]]
sheet("Items", ["Kind", "Name", "What It Does", "Price Or Where From", "Most", "At Its Most"], items, [12, 18, 62, 36, 10, 44], edit=["What It Does"], wrap=["What It Does", "At Its Most"])
sheet("Natures", ["Nature", "What It Does", "Flavour It Likes"], d["natures"], [14, 48, 18], edit=["What It Does"])
ab = {}
for x in d["creatures"]:
    ab.setdefault(x["ability"], [x["ability"], x["does"], 0, x["name"]])[2] += 1
sheet("Abilities", ["Ability", "What It Does", "Creatures", "For Example"], sorted(ab.values()), [22, 66, 11, 18], edit=["What It Does"])
sheet("Weather", ["Weather", "Helps These Types", "Boost"], [[a, b, p / 100] for a, b, p in d["weather"]], [18, 30, 9], edit=["Helps These Types"], formats={"Boost": "+0%"})
sheet("Medals", ["Medal", "Counts", "Goals"], [[a, b, ",  ".join(f"{g:,.0f}" if g < 1e6 else f"{g:.0e}".replace("e+0", "e").replace("e+", "e") for g in goals)] for a, b, goals in d["medals"]], [18, 34, 90], edit=["Goals"], wrap=["Goals"])
chart = json.loads((ROOT / "data/chart.json").read_text())
get = (lambda a, b: chart[a][b]) if isinstance(chart, list) else (lambda a, b: chart["chart"][a][b])
ws = sheet("Type Chart", ["Attacker"] + types, [[types[a]] + [get(a, b) for b in range(18)] for a in range(18)], [12] + [10] * 18, edit=types)
ws.auto_filter.ref = None
ws.freeze_panes = "B2"
area = "B2:S19"
for v, col in ((2, "BFE5B8"), (0.5, "F6C6BD"), (0, "CFCFCF")):
    ws.conditional_formatting.add(area, CellIsRule(operator="equal", formula=[str(v)], fill=PatternFill("solid", bgColor=col)))
sheet("Journey", ["How You Play"] + [f"{r['name']}, Day" for r in d["regions"]], journey, [32] + [13] * 9, formats={f"{r['name']}, Day": "#,##0" for r in d["regions"]})
wb.save(sys.argv[2])
print({w.title: w.dimensions for w in wb})
