extends SceneTree
## Plays the game briefly and saves screenshots. Run from the godot folder:
##   godot --path . --resolution 720x1280 --script res://tests/screenshots.gd -- <out_dir>
## Uses a throwaway save, so it never touches a real one.

var out_dir := "/tmp"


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


func _shot(name: String) -> void:
	await _frames(3)
	var img := root.get_texture().get_image()
	img.save_png(out_dir.path_join(name + ".png"))
	print("saved ", name)


func _jump(g: Node, zone: int) -> void:
	var d := JSON.parse_string(g.save_json()) as Dictionary
	d["zone"] = zone
	d["highest"] = maxi(zone, int(d["highest"]))
	d["monster"] = null
	g.load_json(JSON.stringify(d))


func _run() -> void:
	var main: Node = load("res://scenes/main.tscn").instantiate()
	root.add_child(main)
	await _frames(10)
	await _shot("01_start")

	# Each hit must take exactly the DPS label off the HP label, once a second.
	main.game.add_gold(5)
	main.game.buy(0, 1)
	var log := []
	var before: String = main.hp_label.text
	var t0 := Time.get_ticks_msec()
	while log.size() < 3 and Time.get_ticks_msec() - t0 < 8000:
		await process_frame
		if main.hp_label.text != before:
			log.append("%.2fs %s -> %s" % [(Time.get_ticks_msec() - t0) / 1000.0, before, main.hp_label.text])
			before = main.hp_label.text
	print("hits with ", main.dps_label.text, ": ", log)
	await _shot("02_fighting")

	var g = main.game
	# Beat Big Bulbasaur, Ivysaur, Venusaur and Charmander for real, one after another.
	for z in [10, 20, 30, 40]:
		g.add_gold(1e12)
		g.buy(0, 0)
		_jump(g, z)
		for i in 400:
			await process_frame
			if g.highest_zone() > z:
				break
		await _frames(3)
		var names := []
		for i in g.hero_order():
			names.append(g.name_of(g.hero_number(i)))
		print("beat zone ", z, ": heroes ", names, " | message: ", main.toast_label.text.replace("\n", " / "))
		if z == 10:
			await _frames(20)
			await _shot("03_joined")
	# The zone strip must follow auto advance.
	for i in 200:
		await process_frame
		if g.zone() > 40:
			break
	await _frames(2)
	print("zone ", g.zone(), " strip drawn for ", main._strip_zone, " -> ", "OK" if g.zone() == main._strip_zone and g.zone() > 40 else "MISMATCH")

	# Level the heroes, then press skills: Grass is unlocked, Water is not.
	g.add_gold(1e13)
	for i in g.hero_count():
		g.buy(i, 25)
		g.buy_upgrade(i, 0)
	await _frames(3)
	var dps_before: float = g.dps()
	main._on_skill(4)
	print("Grass skill: DPS ", g.format_number(dps_before), " -> ", g.format_number(g.dps()), " | ", main.toast_label.text)
	main._on_skill(2)
	print("Water skill: ", main.toast_label.text)
	main._on_skill(1)
	g.pass_skill_time(40)
	main._on_skill(1)
	print("Fire again: ", main.toast_label.text)
	main._on_skill(7)
	await _frames(40)
	await _shot("04_heroes")
	_jump(g, 40)
	await _frames(20)
	await _shot("05_big")

	# A save from when types were the heroes must come back with heroes, gold and a message.
	var old := {"version": 1, "zone": 48, "highest": 49, "kills": 3, "gold": 1000.0, "auto_advance": true, "monster": null,
		"levels": [320, 310, 300, 290, 280, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], "upgrades": [3, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
		"stats": {"taps": 0, "kills": 1, "bosses": 4, "gold_earned": 5.0, "seconds": 9.0}}
	var f := FileAccess.open("user://save.json", FileAccess.WRITE)
	f.store_string(JSON.stringify({"game": JSON.stringify(old), "saved_at": Time.get_unix_time_from_system()}))
	f.close()
	main._load()
	main._rebuild_rows()
	await _frames(20)
	print("old save: ", g.hero_count(), " heroes, gold ", g.format_number(g.gold()), ", zone ", g.zone(), ", message shown ", main.toast_panel.visible)
	await _shot("06_old_save")

	print("errors check done")
	quit()
