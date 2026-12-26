"""Makes data/dex.json (types), chart.json, moves.json, move_types.json, attack.json, speed.json, abilities.json, mega.json, about.json and leagues.json.

    python3 tools/data/make_data.py <folder with the PokeAPI CSV files>

CSV files: https://github.com/PokeAPI/pokeapi/tree/master/data/v2/csv
Teams in leagues.txt come from pokemondb.net's gym leader pages (first battles); Galar's cup from samurai-gamers.com.
A Pokemon has the types it had in the generation it first appeared in, so Fairy first shows up in Gen 6.
"""
import csv, json, sys, unicodedata, pathlib, re
D = pathlib.Path(sys.argv[1]); HERE = pathlib.Path(__file__).parent; OUT = HERE.parent.parent / "data"
R = lambda f: list(csv.DictReader(open(D / (f + ".csv"), encoding="utf-8")))
ENDS = (151, 251, 386, 493, 649, 721, 809, 905, 1025)
gen = lambda i: next(g for g, m in enumerate(ENDS, 1) if i <= m)
TYPES = "normal fire water electric grass ice fighting poison ground flying psychic bug rock ghost dragon dark steel fairy".split()
tid = {r["id"]: r["identifier"] for r in R("types")}

now, past = {}, {}
for r in R("pokemon_types"):
    if int(r["pokemon_id"]) <= 1025: now.setdefault(int(r["pokemon_id"]), {})[int(r["slot"])] = TYPES.index(tid[r["type_id"]])
for r in R("pokemon_types_past"):
    if int(r["pokemon_id"]) <= 1025: past.setdefault(int(r["pokemon_id"]), {}).setdefault(int(r["generation_id"]), {})[int(r["slot"])] = TYPES.index(tid[r["type_id"]])
def types(i):
    # Past types hold up to and including their generation: take the earliest entry that covers the debut.
    old = [g for g in sorted(past.get(i, {})) if g >= gen(i)]
    t = past[i][old[0]] if old else now[i]
    return [t[k] for k in sorted(t)]
dex = json.load(open(OUT / "dex.json", encoding="utf-8"))
for i, e in enumerate(dex, 1):
    t = types(i); e[1] = t[0]; e[2] = t[1] if len(t) > 1 else -1
json.dump(dex, open(OUT / "dex.json", "w", encoding="utf-8"), ensure_ascii=False, separators=(",", ":"))

chart = [[1.0] * 18 for _ in TYPES]
for r in R("type_efficacy"):
    a, b = tid.get(r["damage_type_id"]), tid.get(r["target_type_id"])
    if a in TYPES and b in TYPES: chart[TYPES.index(a)][TYPES.index(b)] = int(r["damage_factor"]) / 100
json.dump(chart, open(OUT / "chart.json", "w"), separators=(",", ":"))

mv = {r["id"]: r for r in R("moves")}
mname = {r["move_id"]: r["name"].replace("\u2019", "'") for r in R("move_names") if r["local_language_id"] == "9"}
from_ = json.load(open(OUT / "evolves_from.json"))
versions = {1: ["1"], 2: ["3"], 3: ["5"], 4: ["8"], 5: ["11"], 6: ["15"], 7: ["17", "18", "19"], 8: ["20", "25"], 9: ["25"]}
raw, start = {}, {}
for r in R("pokemon_moves"):
    i = int(r["pokemon_id"])
    if i <= 1025 and r["pokemon_move_method_id"] == "1":
        d = (raw if int(r["level"]) > 1 else start).setdefault((i, r["version_group_id"]), {}); d[r["move_id"]] = min(int(r["level"]), d.get(r["move_id"], 999))
own = {}
for i in range(1, 1026):
    own[i] = next((raw[(i, v)] for v in versions[gen(i)] if raw.get((i, v))), None)
first = {i: next(({m: 1 for m in start[(i, v)]} for v in versions[gen(i)] if start.get((i, v))), {}) for i in range(1, 1026)}
# Saves store moves by position in this list, so moves already in it must keep their place: new ones go at the end.
old = json.load(open(OUT / "moves.json", encoding="utf-8"))["moves"] if (OUT / "moves.json").exists() else []
id_of = {n: m for m, n in mname.items() if int(m) < 10000}
index, moves, learn = {id_of[n]: k for k, (n, _) in enumerate(old)}, [[n, 0] for n, _ in old], []
kind = lambda m: 0 if mv[m]["damage_class_id"] == "1" else int(mv[m]["power"] or 60)
for m, k in index.items(): moves[k][1] = kind(m)
for i in range(1, 1026):
    s = i
    while s and not own[s]: s = from_[s - 1]   # stone evolutions learn what their earlier form does
    row = []
    # Caterpie, Metapod, Abra, Ditto and so on never learn anything by level: they get what they start with.
    for m, l in sorted((own[s] if s else first[i]).items(), key=lambda x: (x[1], int(x[0]))):
        if m not in index:
            index[m] = len(moves)
            moves.append([mname[m], kind(m)])
        row.append([l, index[m]])
    learn.append(row)
json.dump([TYPES.index(tid[mv[m]["type_id"]]) for m in sorted(index, key=index.get)], open(OUT / "move_types.json", "w"), separators=(",", ":"))
json.dump({"moves": moves, "learn": learn}, open(OUT / "moves.json", "w", encoding="utf-8"), ensure_ascii=False, separators=(",", ":"))

S = {}
for r in R("pokemon_stats"):
    if int(r["pokemon_id"]) <= 1025: S.setdefault(int(r["pokemon_id"]), {})[r["stat_id"]] = int(r["base_stat"])
json.dump([max(S[i]["2"], S[i]["4"]) for i in range(1, 1026)], open(OUT / "attack.json", "w"), separators=(",", ":"))
json.dump([S[i]["6"] for i in range(1, 1026)], open(OUT / "speed.json", "w"), separators=(",", ":"))

# For the Pokedex pages: category, height in metres and weight in kilograms. The texts are in data/descriptions.txt.
genus = {int(r["pokemon_species_id"]): r["genus"].replace("\u2019", "'") for r in R("pokemon_species_names") if r["local_language_id"] == "9"}
size = {int(r["id"]): (int(r["height"]) / 10, int(r["weight"]) / 10) for r in R("pokemon") if int(r["id"]) <= 1025}
json.dump([[genus[i], *size[i]] for i in range(1, 1026)], open(OUT / "about.json", "w", encoding="utf-8"), ensure_ascii=False, separators=(",", ":"))

# Abilities: one per creature. Weather makers first, then a few famous ones, then its first ability.
aname = {r["ability_id"]: r["name"].replace("\u2019", "'") for r in R("ability_names") if r["local_language_id"] == "9"}
kinds = {}
for line in open(HERE / "abilities.txt", encoding="utf-8"):
    if line.strip() and not line.startswith("#"):
        k, names = line.split(":")
        for n in names.split(","): kinds[n.strip()] = (k.split() + ["0"])[:2]
has = {}
for r in R("pokemon_abilities"):
    if int(r["pokemon_id"]) <= 1025: has.setdefault(int(r["pokemon_id"]), []).append((int(r["slot"]), aname[r["ability_id"]]))
FAMOUS = {"Huge Power", "Pure Power", "Adaptability", "Tinted Lens", "Super Luck", "Technician"}
def ability(i):
    a = [n for _, n in sorted(has[i])]; open_ = [n for s, n in sorted(has[i]) if s < 3]
    return next((n for n in a if kinds.get(n, [""])[0] == "brings"), next((n for n in open_ if n in FAMOUS), a[0]))
of = [ability(i) for i in range(1, 1026)]
names = sorted(set(of))
json.dump({"abilities": [[n, kinds.get(n, ["power", "130"])[0], int(kinds.get(n, ["power", "130"])[1])] for n in names], "of": [names.index(n) for n in of]},
          open(OUT / "abilities.json", "w", encoding="utf-8"), ensure_ascii=False, separators=(",", ":"))
species = {r["id"]: int(r["species_id"]) for r in R("pokemon")}
json.dump(sorted({species[f["pokemon_id"]] for f in R("pokemon_forms") if f["is_mega"] == "1" or "primal" in f["form_identifier"]}), open(OUT / "mega.json", "w"), separators=(",", ":"))

plain = lambda s: re.sub(r"[^a-z0-9]", "", unicodedata.normalize("NFKD", s).encode("ascii", "ignore").decode().lower())
number = {plain(e[0]): i for i, e in enumerate(dex, 1)}
out, region = [], None
for line in open(HERE / "leagues.txt", encoding="utf-8"):
    line = line.strip()
    if not line or line.startswith("#"): continue
    if line.startswith("="):
        region = {"region": line[1:].strip(), "trainers": []}; out.append(region); continue
    who, place, prize, typ, team = [x.strip() for x in line.split("|")]
    t = []
    for p in team.split(","):
        n, l = p.strip().rsplit(" ", 1)
        k = number[plain(n)]
        assert k <= ENDS[len(out) - 1], (who, n)
        t.append([k, int(l)])
    region["trainers"].append({"name": who, "place": place, "prize": prize, "type": TYPES.index(typ.lower()) if typ != "-" else -1, "team": t})
assert len(out) == 9 and all(len(r["trainers"]) == 13 for r in out), [(r["region"], len(r["trainers"])) for r in out]
json.dump(out, open(OUT / "leagues.json", "w", encoding="utf-8"), ensure_ascii=False, separators=(",", ":"))
print("moves", len(moves), "learned", sum(map(len, learn)), "most", max(map(len, learn)), "average attack", sum(json.load(open(OUT / "attack.json"))) / 1025)
print("no moves:", [dex[i][0] for i in range(1025) if not learn[i]])
from collections import Counter
for g in range(1, 10): print(g, out[g-1]["region"], Counter(TYPES[t] for i in range(1, 1026) if gen(i) == g for t in types(i)).most_common()[-4:], [r for r in ("dark","steel","fairy") if any(TYPES.index(r) in types(i) for i in range(1,1026) if gen(i)==g)])
