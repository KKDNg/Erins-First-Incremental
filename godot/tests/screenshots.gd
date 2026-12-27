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


## Gifts, weather, abilities, Mega Evolution, jobs, the Pokédex, the tower and the options window.
func _new_mechanics() -> void:
	main.hints_seen = main.HINTS.keys()
	main._show_page("heroes")
	main.hero_scroll.scroll_vertical = 0
	_edit(func(d: Dictionary) -> void:
		for h in d["heroes"]:
			h["level"] = maxi(int(h["level"]), 5)
		d["roam_wait"] = 5000.0
		d["roamer"] = null
		d["gifts"] = 2
		d["badges"][0] = 0x1fff
		d["weather"] = 2
		d["weather_left"] = 500.0
		d["jobs"] = []
		d["party"] = [])
	main._redraw_everything()
	main.toast_panel.visible = false
	await _frames(30)
	_check("two gifts wait", main.gift_button.visible and main.gift_label.text == "2 Gifts")
	_check("it rains", g.weather() == 2 and main.weather_box.visible and main.weather_fx.visible)
	await _shot("20_rain_and_gifts")
	await _click(main.gift_button)
	await _frames(5)
	_check("a gift: " + main.toast_label.text, g.gifts() == 1)
	await _shot("20b_gift_open")
	_check("the message leaves the buttons free", not main.toast_panel.get_global_rect().intersects(main.gift_button.get_global_rect()))
	main.toast_panel.visible = false
	# Mega Evolution: one at a time
	main.hero_scroll.scroll_vertical = 0
	await _frames(20)
	var venusaur: Dictionary = main.rows[1]
	var alone: float = g.hero_dps(1)
	_check("the Mega button shows for Venusaur", venusaur["mega"].visible and main.game.has_mega(3))
	await _click(venusaur["mega"])
	await _frames(20)
	_check("Mega Venusaur does three times the damage: " + main.toast_label.text, g.is_mega(1) and absf(g.hero_dps(1) / alone - 3.0) < 0.01 and venusaur["name"].text == "Mega Venusaur")
	main.toast_panel.visible = false
	await _shot("21_mega")
	for w in [1, 3, 4, 5, 6, 0]:
		_edit(func(d: Dictionary) -> void:
			d["weather"] = w
			d["weather_left"] = 500.0)
		await _frames(75)
		_check("weather %d shows" % w, g.weather() == w and main.weather_fx.kind == w)
		await _shot("22_weather_%d" % w)
	# Jobs
	_check("the Jobs tab is there", main.tab_jobs.visible)
	var most := {}
	for i in range(1, g.hero_count()):
		if g.hero_level(i) > 0 and not g.is_mega(i):
			for t in g.types_of(g.hero_number(i)):
				most[t] = int(most.get(t, 0)) + 1
	var wanted: int = most.keys().reduce(func(a: int, b: int) -> int: return a if most[a] >= most[b] else b)
	_edit(func(d: Dictionary) -> void: d["jobs"][0] = {"wants": wanted, "length": 1, "points": false, "egg": false, "name": 3, "team": [], "worth": 0.0, "left": 0.0})
	await _click(main.tab_jobs)
	await _frames(20)
	await _shot("23_jobs")
	var before: float = g.gold()
	await _click(main.jobs_page.cards[0]["button"])
	await _frames(20)
	_check("a window to choose who goes", main.popup != null and main.pick_page.cells.size() == g.job_candidates(0).size())
	await _shot("23e_job_choose")
	await _click(_button("Pick For Me"))
	var suggested: PackedInt32Array = main.pick_page.chosen.duplicate()
	_check("three picked: " + main.pick_page.pay.text, suggested.size() == 3 and "Brings" in main.pick_page.pay.text)
	_check("only the right type is there", Array(main.pick_page.free).all(func(i: int) -> bool: return wanted in Array(g.types_of(g.hero_number(i)))))
	await _click(main.pick_page.cells[3]["cell"])  # a fourth takes the place of the first
	await _click(main.pick_page.cells[1]["cell"])  # and this one stays home after all
	var mine := PackedInt32Array([suggested[2], main.pick_page.free[3]])
	_check("your own choice: " + main.pick_page.send.text, main.pick_page.chosen == mine)
	await _frames(5)
	await _shot("23f_job_chosen")
	await _click(main.pick_page.send)
	await _frames(20)
	_check("the two you picked are at work", main.popup == null and int(g.job(0)["state"]) == 1 and g.job(0)["team"] == PackedInt32Array(Array(mine).map(func(i: int) -> int: return g.hero_number(i))))
	await _shot("23b_jobs_sent")
	_edit(func(d: Dictionary) -> void: d["jobs"][0]["left"] = 0.5)
	for k in 2:
		g.tick(1.0)
	await _frames(20)
	_check("they are back: " + main.tab_jobs.text, main.tab_jobs.text == "Jobs (1)")
	await _shot("23c_jobs_done")
	await _click(main.jobs_page.cards[0]["button"])
	await _frames(5)
	_check("collected: " + main.toast_label.text, "brought back" in main.toast_label.text and int(g.job(0)["state"]) == 0 and g.gold() >= before)
	main.toast_panel.visible = false
	# Natures and berries
	await _click(main.tab_berries)
	await _frames(20)
	_check("three empty plots", main.berries_page.cards.size() == 3 and main.berries_page.cards[0]["button"].text == "Plant")
	await _shot("34_berries")
	await _click(main.berries_page.cards[0]["button"])
	await _frames(10)
	await _shot("34b_choose_berry")
	var liked := 0
	while not range(1, g.hero_count()).any(func(i: int) -> bool: return g.flavour_of(i) == liked):
		liked += 1
	await _click(main.popup.find_children("*", "Button", true, false).filter(func(b: Button) -> bool: return b.text == "Plant")[liked])
	_check("planted", main.popup == null and g.plot_berry(0) == liked and g.plot_left(0) > 14000.0)
	_edit(func(d: Dictionary) -> void:
		d["patch"][0]["left"] = 5000.0
		d["patch"][1] = {"berry": 6, "left": 6000.0}
		d["patch"][2] = {"berry": 5, "left": 0.0})
	await _frames(20)
	await _shot("34c_growing")
	_edit(func(d: Dictionary) -> void:
		d["patch"][0]["left"] = 0.4
		d["patch"][1]["left"] = 0.0)
	g.tick(1.0)
	await _frames(20)
	_check("ripe: " + main.toast_label.text, "ripe" in main.toast_label.text and g.berries_ripe() == 3)
	await _shot("34d_ripe")
	var fan: int = range(1, g.hero_count()).filter(func(i: int) -> bool: return g.flavour_of(i) == liked)[0]
	var plain_dps: float = g.hero_dps(fan)
	await _click(main.berries_page.cards[0]["button"])
	_check("eaten: " + main.toast_label.text, absf(g.hero_dps(fan) / plain_dps - 1.5) < 0.001 and g.plot_berry(0) == -1)
	await _click(main.berries_page.cards[1]["button"])
	main.toast_panel.visible = false
	await _frames(20)
	_check("the times show under the weather", main.treat_box.visible and main._treat_times.size() == 2 and main._treat_times[0].text.left(3) in ["29:", "30:"])
	await _shot("34e_eaten")
	await _click(main.tab_heroes)
	await _frames(20)
	main._refresh_upgrades(main.rows[fan])
	print(main._upgrade_text(fan, 1).replace("\n", " / "))
	_check("a nature on every row, and it glows", main.rows[fan]["upgrades"].kinds[1] == 7 + liked and main.rows[fan]["upgrades"].states[1] == 2)
	await _shot("34f_hearts")
	await _click(main.tab_keys)
	await _frames(20)
	await _shot("35_key_items")
	await _click(main.tab_jobs)
	await _frames(10)
	# An Egg from the Day Care
	_edit(func(d: Dictionary) -> void:
		d["jobs"][0] = {"wants": 1, "length": 2, "points": false, "egg": true, "name": 3, "team": [], "worth": 0.0, "left": 0.0})
	await _frames(20)
	await _shot("23d_egg_job")
	_edit(func(d: Dictionary) -> void:
		d["jobs"][0]["team"] = [2]
		d["jobs"][0]["worth"] = 1.0)
	await _frames(20)
	await _click(main.jobs_page.cards[0]["button"])
	await _frames(5)
	_check("a window for the Egg", main.popup != null and g.statistics()["shinies"] == 0)
	await _shot("23g_hatched")
	await _click(main.popup.find_children("*", "TextureRect", true, false)[0])
	_check("a press closes it", main.popup == null)
	_edit(func(d: Dictionary) -> void: d["eggs"] = [1, 1, 4])
	await _click(main.tab_heroes)
	await _frames(20)
	_check("eggs on the rows: " + main.rows[1]["egg"].tooltip_text, main.rows[1]["egg"].visible and main.rows[1]["egg"].tooltip_text == "Hatched x2: +50% Damage" and main.rows[1]["egg_times"].text == "x2")
	await _shot("23h_egg_rows")
	# Who's That Pokémon
	_edit(func(d: Dictionary) -> void: d["quiz_wait"] = 0.0)
	await _frames(5)
	_check("a shadow waits", main.quiz_button.visible)
	await _click(main.quiz_button)
	await _frames(20)
	await _shot("32_quiz")
	var ask: PackedInt32Array = g.quiz()
	var gold_was: float = g.gold()
	await _click(main.popup.find_children("*", "Button", true, false).filter(func(b: Button) -> bool: return b.text == String(g.name_of(ask[4])))[0])
	await _frames(40)
	_check("named it", g.gold() > gold_was and g.quiz_streak() == 1 and g.quiz().is_empty())
	await _shot("32b_quiz_right")
	await _click(main.popup.find_children("*", "TextureRect", true, false)[0])
	_check("a press on the answer closes it", main.popup == null)
	await _frames(5)
	_check("the button is gone", not main.quiz_button.visible)
	# A Big one that got tired
	_edit(func(d: Dictionary) -> void:
		d["zone"] = d["highest"]
		d["kills"] = 0
		d["stuck"] = 3600.0 * 25.5
		d["monster"] = null)
	await _frames(10)
	print("stuck: ", main.progress_label.text, " in zone ", g.zone(), " of ", g.highest_zone())
	await _shot("33_tired")
	# Pokédex
	await _click(main.tab_dex)
	await _frames(40)
	_check("registered: " + main.dex_page.bonus.text, g.registered() > 20 and main.dex_page.cells.size() == 151)
	await _shot("24_dex")
	await _click(main.dex_page.cells[5]["cell"])
	await _frames(20)
	_check("Charizard's page opens", main.popup != null)
	await _shot("24b_dex_entry")
	await _click(main.popup.find_children("*", "TextureRect", true, false)[0])
	_check("a press on the page closes it", main.popup == null)
	await _frames(5)
	# Trainer Card, medals and the Hall of Fame
	_edit(func(d: Dictionary) -> void:
		d["party"] = [1, 2, 3, 4, 5, 6]
		d["partner"] = 4
		d["hall"] = [{"region": 0, "seconds": 200000.0, "journey": 2, "party": [3, 6, 9, 12, 15, 18]}])
	await _frames(20)
	await _click(main.card_button)
	await _frames(20)
	_check("the Trainer Card opens with a click", main.popup != null)
	await _shot("27_card")
	await main.card_page.save_picture()
	_check("the card is saved: " + main.toast_label.text, FileAccess.file_exists("user://trainer-card.png"))
	var picture := Image.load_from_file("user://trainer-card.png")
	picture.save_png(out_dir.path_join("27b_saved_card.png"))
	main.toast_panel.visible = false
	await _click(main.popup.find_children("*", "Button", true, false).filter(func(b: Button) -> bool: return b.text.begins_with("Medals"))[0])
	await _frames(10)
	await _shot("28_medals")
	await _click(_button("Back"))
	await _click(_button("Hall Of Fame"))
	await _frames(10)
	await _shot("28b_hall")
	main._close_popup()
	await _frames(3)
	# The partner
	main._show_page("heroes")
	main.hero_scroll.scroll_vertical = 0
	await _frames(20)
	_check("the partner evolved with the journey", g.partner() in [5, 6])
	await _shot("29_partner_on_the_row")
	_edit(func(d: Dictionary) -> void: d["partner"] = null)
	main.partner_page.open()
	await _frames(20)
	await _shot("29b_choose_partner")
	await _click(main.popup.find_children("*", "Button", true, false).filter(func(b: Button) -> bool: return b.custom_minimum_size.y == 230.0)[2])
	await _frames(10)
	_check("a partner: " + main.toast_label.text, g.partner() in [158, 159, 160] and main.popup == null)
	_check("the starters of the furthest region, and Pikachu", g.starters() == PackedInt32Array([152, 155, 158, 25]))
	main.toast_panel.visible = false
	for hour in [12.0, 18.0, 0.0]:
		main.scenery.time_of_day = hour
		main.scenery.queue_redraw()
		await _frames(5)
		await _shot("30_hour_%d" % int(hour))
	main.scenery.time_of_day = -1.0
	# Learn All
	_edit(func(d: Dictionary) -> void:
		d["gold"] = 1e42
		for h in d["heroes"].slice(1):
			h["level"] = 250)
	await _frames(20)
	var ready: int = g.upgrades_ready()
	_check("upgrades wait: " + main.learn_button.text, ready > 10 and main.learn_button.visible)
	await _shot("31_learn_all")
	await _click(main.learn_button)
	await _frames(20)
	_check("learned: " + main.toast_label.text, g.upgrades_ready() == 0 and not main.learn_button.visible)
	main.toast_panel.visible = false
	# Hints for new features come one at a time
	main.hints_seen = []
	await _frames(40)
	_check("a hint: " + main.toast_label.text, main.toast_panel.visible and main.hints_seen.size() == 1)
	await _click(main.toast_panel)
	_check("a press closes the message and nothing behind it opens", not main.toast_panel.visible and main.popup == null)
	await _frames(40)
	_check("the next hint waits a moment", not main.toast_panel.visible and main.hints_seen.size() == 1)
	main.hints_seen = main.HINTS.keys()
	main.toast_panel.visible = false
	# Best party
	_edit(func(d: Dictionary) -> void: d["party"] = [])
	await _click(main.hero_scroll.get_parent().find_children("*", "Button", true, false).filter(func(b: Button) -> bool: return b.text == "Best")[0])
	await _frames(5)
	_check("the strongest six: " + main.toast_label.text, g.party().size() == 6)
	main.toast_panel.visible = false
	# Tower
	await _click(main.tab_gyms)
	await _frames(20)
	_check("the tower is open: " + main.tower_parts["title"].text, main.tower_card.visible)
	await _shot("25_tower")
	await _click(main.tower_parts["button"])
	await _frames(20)
	await _shot("25c_get_ready")
	await _click(_button("Best"))
	await _frames(10)
	await _shot("25d_ready_best")
	await _click(_button("Battle!"))
	await _frames(20)
	_check("a floor begins: " + main.toast_label.text, g.in_tower() and main.place_label.text == "Battle Tower, Floor 1")
	for k in 5:
		g.tick(1.0)
	await _frames(10)
	await _shot("25b_tower_fight")
	g.leave_battle()
	await _frames(10)
	_check("left the tower: " + main.toast_label.text, not g.in_battle() and g.tower_floors() == 0)
	main.toast_panel.visible = false
	# Options, how it works, and starting over
	await _click(main.gear_button)
	await _frames(5)
	_check("the options open with a click", main.popup != null)
	await _click(_button("How It Works"))
	await _frames(10)
	await _shot("26b_how_it_works")
	await _click(_button("Back"))
	await _frames(20)
	await _shot("26_options")
	var zone: int = g.highest_zone()
	main.options._start_over()
	_check("one press does not start over", g.highest_zone() == zone)
	main.options._over = Button.new()
	main.options._sure = true
	main.options._start_over()
	await _frames(5)
	_check("start over", g.highest_zone() == 1 and main.rows.size() == 1)
	main.options._undo()
	await _frames(5)
	_check("and undo", g.highest_zone() == zone and main.rows.size() == g.hero_count())
	main.toast_panel.visible = false
	_edit(func(d: Dictionary) -> void:
		d["megas"] = []
		d["party"] = []
		d["trainer_boosts"] = 0
		d["jobs"] = [])
	main.hints_seen = main.HINTS.keys()


## A button in the window that is open, by its text.
func _button(text: String) -> Button:
	return main.popup.find_children("*", "Button", true, false).filter(func(b: Button) -> bool: return b.text == text)[0]


func _click(on: Control) -> void:
	var at := on.get_global_transform_with_canvas() * (on.size / 2.0)  # once: the press may close it
	for down in [true, false]:
		var e := InputEventMouseButton.new()
		e.button_index = MOUSE_BUTTON_LEFT
		e.pressed = down
		e.position = at
		e.global_position = e.position
		root.push_input(e)
		await _frames(2)


func _check(what: String, ok: bool) -> void:
	print("ok      " if ok else "FAILED  ", what)


func _shot(name: String) -> void:
	await _frames(4)
	_all_buttons_can_be_pressed(name)
	root.get_texture().get_image().save_png(out_dir.path_join(name + ".png"))


## Every button in view must get the mouse when it points at it: nothing may lie on top. (Calling what a button does, as
## some tests here do, would never notice.)
func _all_buttons_can_be_pressed(where: String) -> void:
	var from: Node = main.popup if main.popup else main.ask_box if main.ask_box else main
	var blocked := PackedStringArray()
	for b: Button in from.find_children("*", "Button", true, false):
		var at: Vector2 = b.get_global_rect().get_center()
		var seen := b.is_visible_in_tree() and not b.disabled and root.get_visible_rect().has_point(at)
		var up := b.get_parent()
		while seen and up:
			if up is ScrollContainer and not up.get_global_rect().has_point(at):
				seen = false
			up = up.get_parent()
		if not seen:
			continue
		var e := InputEventMouseMotion.new()
		e.position = b.get_global_transform_with_canvas() * (b.size / 2.0)
		e.global_position = e.position
		root.push_input(e)
		var got := root.gui_get_hovered_control()
		var first := got
		while got and got != b and got.mouse_filter == Control.MOUSE_FILTER_PASS:
			got = got.get_parent() as Control
		if first and got != b and first != main.toast_panel:  # nothing at all: a tooltip is there
			blocked.append("%s at %s (under %s)" % [(b.text if b.text != "" else b.tooltip_text).replace("\n", " "), at, first])
	if blocked.size() > 0:
		_check("%s: these buttons can't be pressed: %s" % [where, ", ".join(blocked)], false)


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
	main.hints_seen = main.HINTS.keys()  # they have their own test
	await _frames(10)
	_check("a new game starts with choosing a partner", main.popup != null)
	await _shot("00_partner")
	main._close_popup()
	await _frames(5)
	await _shot("01_start")

	# HP falls in a straight line at the DPS shown, with no numbers flying off.
	g.add_gold(5)
	g.buy(0, 1)
	_jump(9)
	await _frames(20)
	var bar := []
	for k in 40:
		await process_frame
		bar.append(main.hp_bar.value)
	var steps := 0
	for k in 39:
		steps += int(bar[k + 1] < bar[k])
	_check("the HP bar moves in every frame (%d of 39)" % steps, steps >= 38)
	_check("no numbers on the creature", main.fx_layer.get_children().all(func(n: Node) -> bool: return not n is Label))
	_jump(1)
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
	g.add_gold(1e15)
	g.buy(2, 100)
	g.buy(1, 100)
	await _frames(20)
	var ember: int = g.hero_moves(2)[0]
	_check("Charmander's first move is Ember at level 90", g.move_name(ember) == "Ember" and g.move_level(2, ember) == 90)
	var was: float = g.hero_dps(2)
	main._on_upgrade(2, 2)
	_check("Ember adds 60%, as Charmander is Fire too", absf(g.hero_dps(2) / was - 1.6) < 0.001)
	await _frames(20)
	print("rows: ", main.rows.map(func(r: Dictionary) -> String: return r["detail"].text))
	_check("the Trainer boosts the team by 1%% a level (%s)" % main.rows[0]["detail"].text,
		main.rows[0]["detail"].text.begins_with("Whole Team +%d%%" % g.hero_level(0)))
	await _shot("02_heroes")
	# Upgrades are pictures; the name only shows on mouse-over.
	var strip: Control = main.rows[1]["upgrades"]
	print("Venusaur, first upgrade: ", strip._get_tooltip(Vector2(5, 5)).replace("\n", " / "))
	_check("Venusaur's ability comes first", strip._get_tooltip(Vector2(5, 5)).begins_with("Overgrow (Ability)"))
	_check("Venusaur knows what its earlier forms could learn", strip._get_tooltip(strip._corner(2) + Vector2(5, 5)).begins_with("Evolution"))
	var ch: Control = main.rows[2]["upgrades"]
	print("Charmander: ", range(ch.kinds.size()).map(func(k: int) -> String: return main._upgrade_text(2, k).replace("\n", " / ")))
	_check("Ember's picture shows it is learned", ch.states[2] == 3 and ch.kinds[2] == 4 and ch.kinds[4] == 0 and ch.kinds[0] == 5 and ch.kinds[1] >= 7)
	var click := InputEventMouseButton.new()
	click.button_index = MOUSE_BUTTON_LEFT
	click.position = ch._corner(3) + Vector2(10, 10)
	ch._gui_input(click)
	_check("clicking one you can't have says what it is: " + main.toast_label.text.replace("\n", " / "), "Needs Level" in main.toast_label.text or ch.states[3] == 3)
	var move := InputEventMouseMotion.new()
	move.position = ch.get_global_transform_with_canvas() * Vector2(15, 15)
	move.global_position = move.position
	root.push_input(move)
	await _frames(30)
	await _shot("03_upgrades")

	# Overkill, without a limit, in a zone far below you.
	g.set_auto_advance(false)
	g.go_zone(3)
	await _frames(60)
	_check("Best Zone button when farming lower down", main.best_button.visible)
	var over: Array = main.fx_layer.get_children().filter(func(n: Node) -> bool: return n is Label and n.text.begins_with("Overkill x"))
	_check("overkill has no limit", over.size() > 0 and float(over[-1].text.trim_prefix("Overkill x").replace(",", "")) > 1000.0)
	if over.size() > 0:
		print(over[-1].text)
	await _shot("03b_overkill")
	# Hunt Big Venusaur from the Shiny page, and let the next one be shiny.
	main._show_page("shiny")
	await _frames(3)
	main._on_hunt(3)
	await _frames(20)
	_check("hunting Big Venusaur in zone 30: %s, %s" % [main.shiny_label.text, main.name_label.text], g.zone() == 30 and not g.auto_advance() and main.name_label.text.ends_with("Big Venusaur"))
	await _shot("03d_shiny_page")
	_edit(func(d: Dictionary) -> void:
		d["monster"] = null
		d["heroes"][1]["nature"] = 24  # one that does nothing, not even against Big ones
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
	for i in g.hero_count():
		g.add_gold(1e42)
		g.buy(i, 0)
	await _until("Brock's gym opens", func() -> bool: return g.can_challenge(0, 0))
	main._show_page("gyms")
	await _frames(20)
	_check("the tab counts it: " + main.tab_gyms.text, main.tab_gyms.text == "Gyms (1)")
	await _shot("04_gyms")
	main._on_challenge(0, 0)
	await _frames(5)
	main.ready_page._go()
	await _frames(30)
	_check("battle: %s, %s, %s" % [main.place_label.text, main.name_label.text, main.progress_label.text],
		main.place_label.text == "Pewter City Gym" and main.name_label.text == "Brock's Geodude" and main.leave_button.visible and not main.auto_button.visible)
	await _shot("05_battle")
	await _until("the battle starts", func() -> bool: return g.battle_intro() <= 0.0)
	await _frames(6)
	await _shot("05b_battle_on")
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
	await _frames(5)
	await _shot("07b_league_ready")
	main.ready_page._go()
	await _until("Lorelei is beaten and Bruno is next", func() -> bool: return g.battle_who() == 9, 40.0)
	await _frames(10)
	await _shot("08_elite_four")
	await _until("the Champion", func() -> bool: return g.highest_zone() > 1510, 90.0)
	await _frames(5)
	print("message: ", main.toast_label.text.replace("\n", " / "))
	_check("Dark and Steel appear with Johto", "Dark" in main.toast_label.text and "Steel" in main.toast_label.text)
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
	main._rebuild_rows()
	await _frames(20)
	print("old save: ", _names(), ", gold ", g.format_number(g.gold()), ", best zone ", g.highest_zone())
	_check("old save message", main.toast_panel.visible and g.highest_zone() == 131)
	await _shot("11_old_save")
	# Closed for 3 hours: the game went on.
	_edit(func(d: Dictionary) -> void:
		d["heroes"][0]["level"] = 1500
		d["zone"] = d["highest"]
		d["auto_advance"] = true)
	main._save()
	var saved := JSON.parse_string(FileAccess.get_file_as_string("user://save.json")) as Dictionary
	saved["saved_at"] -= 3 * 3600
	f = FileAccess.open("user://save.json", FileAccess.WRITE)
	f.store_string(JSON.stringify(saved))
	f.close()
	var reached: int = g.highest_zone()
	main._load()
	await _frames(20)
	print("away: ", main.toast_label.text.replace("\n", " / "))
	_check("zones were won while closed", g.highest_zone() > reached and "3 hours" in main.toast_label.text)
	_check("the list caught up", main.rows.size() == g.hero_count())
	await _shot("12_away")
	await _new_mechanics()
	# A roaming legendary waits behind a button, gets away hurt, and comes back.
	main._show_page("heroes")
	var pick := func(d: Dictionary, wait: float) -> void:
		d["roam_wait"] = wait
		d["roamer"] = {"number": 150, "left": 0.0002 if d["roamer"] and float(d["roamer"]["left"]) < 1.0 else 1.0, "max": 0.0}
	_edit(func(d: Dictionary) -> void: pick.call(d, 0.0))
	main.toast_panel.visible = false
	await _frames(20)
	_check("the legendary's button shows", main.roamer_button.visible and "Nearby" in main.roamer_label.text)
	await _shot("17_roamer_near")
	await _click(main.roamer_button)
	await _frames(10)
	await _shot("17f_ready")
	await _click(_button("Battle!"))
	await _frames(20)
	_check("the fight starts: " + main.toast_label.text, g.is_roaming() and not main.roamer_button.visible and main.name_label.text == "Mewtwo")
	await _shot("17b_roamer_intro")
	for k in 8:
		g.tick(1.0)
	await _frames(10)
	main.toast_panel.visible = false
	await _shot("17c_roamer_fight")
	_check("nobody else shows up in the fight", not main.trainer_aside.visible and not main.trainer_picture.visible)
	await _click(main.leave_button)
	await _frames(10)
	_check("it got away: " + main.toast_label.text, not g.is_roaming() and g.roamer_left() < 100 and "got away" in main.toast_label.text)
	_edit(func(d: Dictionary) -> void: pick.call(d, 0.0))
	await _frames(20)
	_check("it is back: " + main.roamer_label.text.replace("\n", " "), "HP Left" in main.roamer_label.text)
	await _shot("17d_roamer_back")
	_check("the message leaves its button free", main.toast_panel.visible and not main.toast_panel.get_global_rect().intersects(main.roamer_button.get_global_rect()))
	await _click(main.roamer_button)
	await _frames(10)
	await _shot("17f_ready")
	await _click(_button("Battle!"))
	var had_points: float = g.points_waiting()
	for k in 6:
		g.tick(1.0)
	await _frames(10)
	_check("beaten: " + main.toast_label.text, "roaming Mewtwo" in main.toast_label.text and g.points_waiting() > had_points)
	await _shot("17e_roamer_beaten")
	for k in 3:
		g.tick(1.0)
	await _frames(5)
	_check("back in the zone, and so is the zone strip", not g.is_roaming() and main.auto_button.visible and main.strip.get_child_count() == 7)
	# Shinies from before can be hunted again, with a count of how often they were found.
	_edit(func(d: Dictionary) -> void:
		d["shinies"] = [1, 1, 1]  # Bulbasaur's family
		d["found"] = [1])
	main._show_page("shiny")
	main.shiny_region = 0
	main._rebuild_shiny()
	await _frames(10)
	main.toast_panel.visible = false
	print("found: ", main.shiny_cells.filter(func(c: Dictionary) -> bool: return c["ball"].times > 0).map(func(c: Dictionary) -> String: return "%s %s %s" % [c["title"].text, c["now"], c["ball"].tooltip_text.replace("\n", " / ")]))
	_check("found this time, so not again before ascending", main.shiny_cells.any(func(c: Dictionary) -> bool: return c["now"] == "Found" and c["cell"].disabled and c["ball"].times == 3))
	await _shot("18_shiny_found")
	_edit(func(d: Dictionary) -> void: d.erase("found_right"))
	await _frames(20)
	_check("an old save can hunt again", main.shiny_cells.any(func(c: Dictionary) -> bool: return c["now"] == "Hunt Again" and not c["cell"].disabled))
	await _shot("18b_shiny_again")
	# The Trainer's own upgrades, and ascending.
	main._show_page("heroes")
	_edit(func(d: Dictionary) -> void:
		for h in d["heroes"].slice(1):
			h["level"] = 5)
	var alone: float = g.hero_dps(2)
	for i in range(1, 9):
		main._on_party(i)
	_check("a party of 6, x3: " + main.toast_label.text, g.party().size() == 6 and absf(g.hero_dps(2) / alone - 3.0) < 0.01)
	main.hero_scroll.scroll_vertical = 0
	await _frames(20)
	# The same with real mouse clicks: the slot at the top, the button on the row, and the picture.
	var first: int = g.party()[0]
	await _click(main.party_slots[0]["button"])
	_check("clicking a slot takes it out", g.party().size() == 5 and first not in g.party())
	await _click(main.rows[first]["party"])
	_check("clicking + Party puts it in", first in g.party() and main.rows[first]["party"].text == "In Party")
	await _click(main.rows[first]["party"])
	_check("clicking In Party takes it out", first not in g.party() and main.rows[first]["party"].text == "+ Party")
	await _click(main.rows[first]["picture"])
	_check("clicking the picture puts it in", first in g.party())
	await _click(main.rows[2]["party"])
	main.toast_panel.visible = false
	await _frames(5)
	await _shot("12b_party")
	_edit(func(d: Dictionary) -> void:
		d["gold"] = 1e42
		d["badges"][0] = 1)
	var had: float = g.hero_dps(0)
	main._on_upgrade(0, 0)
	_check("the Trainer's first upgrade needs no level: " + main._upgrade_text(0, 0).replace("\n", " / "), g.trainer_boosts() == 1 and absf(g.hero_dps(0) / had - 2.0) < 0.01)
	print("next: ", main._upgrade_text(0, 1).replace("\n", " / "))
	main.hero_scroll.scroll_vertical = 0
	await _frames(20)
	await _shot("13_trainer_upgrades")
	g.set_auto_advance(false)
	# A Big one that carries points says so, and how many it gave. Zone 170 also opens a gym.
	var before_points: String = g.save_json()
	_edit(func(d: Dictionary) -> void:
		d["zone"] = 170
		d["highest"] = 170
		d["kills"] = 0
		d["monster"] = null
		d["battle"] = null
		d["carries"] = [170, 3.0])
	g.tick(0.001)
	_edit(func(d: Dictionary) -> void:  # tough enough to stay for a picture
		d["monster"]["hp"] = 1e90
		d["monster"]["max"] = 1e90)
	main._refresh_monster()
	await _frames(10)
	_check("it shows what it carries", g.monster_points() == 3.0)
	await _shot("36_carries_points")
	_edit(func(d: Dictionary) -> void: d["monster"]["hp"] = 1.0)
	for k in 200:
		if g.highest_zone() > 170:
			break
		g.tick(0.2)
	await _frames(5)
	_check("and what it gave: " + main.toast_label.text.replace("\n", " / "), "gave you 3 Battle Points" in main.toast_label.text)
	await _shot("36b_gave_points")
	_check("back", g.load_json(before_points))
	await _frames(10)
	var waiting: float = g.points_waiting()
	_check("points are waiting and none are owned (%s)" % waiting, waiting > 1.0 and g.points() == 0.0)
	main._show_page("items")
	main.toast_panel.visible = false
	await _frames(20)
	await _shot("14_ascend_page")
	main._ask_ascend()
	await _frames(5)
	await _shot("15_ascend_question")
	main._answer_ascend(true)
	await _frames(20)
	print("ascended: ", main.toast_label.text, " roster: ", _names())
	_check("ascended to zone 1 with the points", g.highest_zone() <= 2 and g.points() == waiting and main.rows.size() == 1 and g.has_badge(0, 0))
	for i in g.item_count():
		g.buy_item(i, 1)
	g.set_plate_type(2)
	g.buy_item(0, 0)
	await _frames(20)
	_check("all points spent", g.points() == 0.0)
	for r in main.item_rows:
		print("   ", r["title"].text, " ", r["level"].text, ": ", r["text"].text, " [", r["buy"].text.replace("\n", " "), "]")
	main._close_popup()
	await _frames(5)
	await _shot("16_items")
	# On the second journey the gyms open again when their zone is reached, and a badge counts more every time.
	main._close_popup()
	_check("no gym is open right after ascending", not g.can_challenge(0, 0) and g.times_won(0, 0) == 1)
	_edit(func(d: Dictionary) -> void:
		d["highest"] = 400
		d["badges"][0] = int(d["badges"][0]) | 2
		d["again"][0][1] = 1)
	main._show_page("gyms")
	await _frames(20)
	_check("Brock and Misty can be beaten again: " + main.tab_gyms.text, g.can_challenge(0, 0) and g.can_challenge(0, 1) and main.tab_gyms.text == "Gyms (2)")
	_check("Misty's badge does more: " + main.cards[1]["prize"].text, main.cards[1]["prize"].text == "Water x3, Team +25%" and main.cards[1]["badge"].times == 2)
	await _shot("29_gyms_again")
	_edit(func(d: Dictionary) -> void: d["highest"] = 2)
	main._show_page("heroes")
	# Crowns on a few heads.
	_edit(func(d: Dictionary) -> void:
		for h in d["heroes"]:
			h["level"] = 0)
	main.toast_panel.modulate = Color.TRANSPARENT
	for z in [30, 60, 180, 250, 1300, 1490]:
		_jump(z)
		main.toast_panel.visible = false
		await _frames(25)
		await _shot("crown_%d" % z)
	print("done")
	quit()
