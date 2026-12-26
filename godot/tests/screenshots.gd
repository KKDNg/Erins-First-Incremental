extends SceneTree
## Plays the game briefly, checks what the screen says and saves screenshots. Run from the godot folder:
##   godot --path . --resolution 1280x720 --script res://tests/screenshots.gd -- <out_dir>
## Uses a throwaway save, so it never touches a real one. Prints "FAILED" for anything wrong.

var out_dir := "/tmp"
var main: Node
var g: Node


func _initialize() -> void:
	var args := OS.get_cmdline_user_args()
	if args.size() > 0:
		out_dir = args[0]
	if FileAccess.file_exists("user://save.json"):
		DirAccess.remove_absolute(ProjectSettings.globalize_path("user://save.json"))
	_run.call_deferred()


func _frames(n: int) -> void:
	for i in n:
		await process_frame


## Wait until `done` returns true, at most `seconds`.
func _until(what: String, done: Callable, seconds := 12.0) -> void:
	var t0 := Time.get_ticks_msec()
	while not done.call():
		if Time.get_ticks_msec() - t0 > seconds * 1000.0:
			_check(what, false)
			return
		await process_frame


func _check(what: String, ok: bool) -> void:
	print("ok      " if ok else "FAILED  ", what)


func _shot(name: String) -> void:
	await _frames(4)
	root.get_texture().get_image().save_png(out_dir.path_join(name + ".png"))


## Change the running game through its save.
func _edit(change: Callable) -> void:
	var d := JSON.parse_string(g.save_json()) as Dictionary
	change.call(d)
	_check("edited save loads", g.load_json(JSON.stringify(d)))


func _jump(zone: int, kills := 0) -> void:
	_edit(func(d: Dictionary) -> void:
		d["zone"] = zone
		d["highest"] = maxi(zone, int(d["highest"]))
		d["kills"] = kills
		d["monster"] = null
		d["battle"] = null)


func _names() -> Array:
	return main.rows.map(func(r: Dictionary) -> String: return g.name_of(r["number"]))


func _run() -> void:
	main = load("res://scenes/main.tscn").instantiate()
	root.add_child(main)
	g = main.game
	await _frames(10)
	await _shot("01_start")

	# Each hit must take exactly the DPS label off the HP label, once a second.
	g.add_gold(5)
	g.buy(0, 1)
	var log := []
	var before := [main.hp_label.text]  # in an array, because lambdas copy plain variables
	await _until("three hits", func() -> bool:
		if main.hp_label.text != before[0]:
			log.append("%s -> %s" % [before[0], main.hp_label.text])
			before[0] = main.hp_label.text
		return log.size() >= 3)
	print("hits with ", main.dps_label.text, ": ", log)
	_check("no zone number under the strip or by the name", not ("Zone" in main.place_label.text or "Zone" in main.name_label.text))

	# Beat Big Bulbasaur, Ivysaur, Venusaur and Charmander for real, one after another.
	for z in [10, 20, 30, 40]:
		g.add_gold(1e12)
		g.buy(0, 0)
		_jump(z)
		await _until("beat zone %d" % z, func() -> bool: return g.highest_zone() > z)
		await _frames(3)
	print("roster, top to bottom: ", _names())
	_check("the Trainer is on top and the newest hero at the bottom", _names() == ["Trainer", "Venusaur", "Charmander"])
	await _until("the strip follows auto advance", func() -> bool: return g.zone() > 40 and g.zone() == main._strip_zone)

	# Moves: Charmander learns Ember at level 90.
	g.add_gold(1e13)
	g.buy(2, 100)
	g.buy(1, 100)
	await _frames(20)
	var ember: int = g.hero_moves(2)[0]
	_check("Charmander's first move is Ember at level 90", g.move_name(ember) == "Ember" and g.move_level(2, ember) == 90)
	var was: float = g.hero_dps(2)
	main._on_learn(2, ember)
	_check("Ember adds 80%% (%s)" % main.toast_label.text, absf(g.hero_dps(2) / was - 1.8) < 0.001)
	main._on_skill(4)
	_check("Grass boost: " + main.toast_label.text, g.skill_time_left(4) > 0.0)
	main._on_skill(2)
	_check("Water locked: " + main.toast_label.text, g.skill_time_left(2) == 0.0)
	_check("15 type skills in Kanto", main.skill_slots.filter(func(s: Dictionary) -> bool: return s["button"].visible).size() == 15)
	await _frames(20)
	print("rows: ", main.rows.map(func(r: Dictionary) -> String: return r["detail"].text))
	_check("the Trainer boosts the team by 1%% a level (%s)" % main.rows[0]["detail"].text,
		main.rows[0]["detail"].text.begins_with("Whole Team +%d%%" % g.hero_level(0)))
	await _shot("02_heroes")
	main._open_moves(2)
	await _shot("03_moves")
	main._show_page("heroes")

	# Overkill: 10 at a time in a zone far below you.
	g.set_auto_advance(false)
	g.go_zone(3)
	await _frames(60)
	_check("Best Zone button when farming lower down", main.best_button.visible)
	_check("overkill beats 10 at a time", main.fx_layer.get_children().any(func(n: Node) -> bool: return n is Label and n.text == "Overkill x10"))
	await _shot("03b_overkill")
	# Hunt Big Venusaur from the Shiny page, and let the next one be shiny.
	main._show_page("shiny")
	await _frames(3)
	main._on_hunt(3)
	await _frames(20)
	_check("hunting Big Venusaur in zone 30: %s, %s" % [main.shiny_label.text, main.name_label.text], g.zone() == 30 and not g.auto_advance() and main.name_label.text == "Big Venusaur")
	await _shot("03d_shiny_page")
	_edit(func(d: Dictionary) -> void:
		d["monster"] = null
		for s in d["skills"]:  # so no boost runs out while comparing damage
			s["on"] = 0
		d["next"] = {"zone": 30, "shiny": true, "carry": 0})
	was = g.hero_dps(1)
	await _until("a shiny appears", func() -> bool: return g.monster_is_shiny())
	await _frames(2)
	_check("it is named: %s, %s" % [main.name_label.text, main.progress_label.text], main.name_label.text == "Shiny Big Venusaur")
	_check("it has its own picture", main.creature.picture != null and main.creature.picture == load("res://shiny/0003.webp"))
	await _shot("03c_shiny")
	await _until("Venusaur is shiny", func() -> bool: return g.is_shiny(3))
	await _frames(10)
	_check("twice the damage and 2%% for the team: %s" % main.toast_label.text.replace("\n", " / "), absf(g.hero_dps(1) / was - 2.04) < 0.001)
	await _shot("03f_shiny_page_done")
	main.best_button.pressed.emit()
	_check("back to the best zone", g.zone() == g.highest_zone() and g.auto_advance())
	main._show_page("heroes")
	await _frames(20)
	await _shot("03e_shiny_hero")

	# Brock opens at zone 170.
	_jump(169, 9)
	g.add_gold(1e30)
	for i in g.hero_count():
		g.buy(i, 0)
		g.buy(i, 200)
	await _until("Brock's gym opens", func() -> bool: return g.can_challenge(0, 0))
	main._show_page("gyms")
	await _frames(20)
	_check("the tab counts it: " + main.tab_gyms.text, main.tab_gyms.text == "Gyms (1)")
	await _shot("04_gyms")
	main._on_challenge(0, 0)
	await _frames(30)
	_check("battle: %s, %s, %s" % [main.place_label.text, main.name_label.text, main.progress_label.text],
		main.place_label.text == "Pewter City Gym" and main.name_label.text == "Brock's Geodude" and main.leave_button.visible and not main.auto_button.visible)
	await _shot("05_battle")
	await _until("the Boulder Badge", func() -> bool: return g.has_badge(0, 0), 70.0)
	await _frames(5)
	print("message: ", main.toast_label.text.replace("\n", " / "))
	_check("back in the zone", main.auto_button.visible and not main.leave_button.visible and g.badges_type(12) == 2.0)
	await _shot("06_badge")

	# The Elite Four and the Champion, then Johto with its new types.
	_edit(func(d: Dictionary) -> void:
		d["zone"] = 1510
		d["highest"] = 1510
		d["kills"] = 1
		d["badges"][0] = 255
		d["heroes"][0]["level"] = 3500
		d["monster"] = null)
	await _frames(20)
	_check("the league is open: " + main.tab_gyms.text, g.can_challenge(0, 8))
	main._show_page("gyms")
	main.gym_list.get_parent().scroll_vertical = 700
	await _shot("07_league")
	main._on_challenge(0, 8)
	await _until("Lorelei is beaten and Bruno is next", func() -> bool: return g.battle_who() == 9, 40.0)
	await _frames(10)
	await _shot("08_elite_four")
	await _until("the Champion", func() -> bool: return g.highest_zone() > 1510, 90.0)
	await _frames(5)
	print("message: ", main.toast_label.text.replace("\n", " / "))
	_check("Dark and Steel appear with Johto", main.skill_slots.filter(func(s: Dictionary) -> bool: return s["button"].visible).size() == 17)
	_check("Johto's gyms are shown", main.region_shown == 1)
	await _shot("09_johto")
	main._show_page("heroes")
	await _frames(20)
	await _shot("10_johto_heroes")

	# A save from before moves and gyms keeps its zone and team.
	var old := {"version": 3, "zone": 129, "highest": 131, "kills": 3, "gold": 5e25, "auto_advance": true, "monster": null,
		"heroes": [{"number": 0, "level": 300, "upgrades": 0}, {"number": 3, "level": 600, "upgrades": 127}], "skills_unlocked": 144,
		"skills": [{"on": 0.0, "wait": 0.0}], "stats": {"kills": 1, "bosses": 4, "gold_earned": 5.0, "seconds": 9.0}}
	var f := FileAccess.open("user://save.json", FileAccess.WRITE)
	f.store_string(JSON.stringify({"game": JSON.stringify(old), "saved_at": Time.get_unix_time_from_system()}))
	f.close()
	main._load()
	main._fit_skills()
	main._rebuild_rows()
	await _frames(20)
	print("old save: ", _names(), ", gold ", g.format_number(g.gold()), ", best zone ", g.highest_zone())
	_check("old save message", main.toast_panel.visible and g.highest_zone() == 131)
	await _shot("11_old_save")
	print("done")
	quit()
