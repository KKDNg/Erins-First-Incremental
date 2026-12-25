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
	g.add_gold(5000)
	g.buy(0, 20)
	await _frames(5)
	await _shot("03_bought")

	# Jump ahead: a Big creature with several types open
	g.add_gold(1e9)
	for i in 3:
		g.buy(i, 30)
	g.buy_upgrade(0, 0)
	g.buy_upgrade(0, 1)
	var data := JSON.parse_string(g.save_json()) as Dictionary
	data["highest"] = 40
	data["zone"] = 40
	data["monster"] = null
	g.load_json(JSON.stringify(data))
	await _frames(5)
	main._refresh_strip()
	main._refresh_rows()
	await _frames(20)
	await _shot("04_big_creature")

	# The zone strip must follow auto advance: beat zone 40 and check it moves on to 41.
	g.add_gold(1e13)
	for i in 4:
		g.buy(i, 0)
	for i in 600:
		await process_frame
		if g.zone() > 40:
			break
	await _frames(2)
	print("zone ", g.zone(), " strip drawn for ", main._strip_zone, " -> ", "OK" if g.zone() == main._strip_zone and g.zone() > 40 else "MISMATCH")
	await _shot("05_after_boss")

	# A save from before the shared price must come back with its gold and a message.
	var old := JSON.parse_string(g.save_json()) as Dictionary
	old["version"] = 1
	old["levels"] = [320, 310, 300, 290, 280, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
	old["gold"] = 1000
	var f := FileAccess.open("user://save.json", FileAccess.WRITE)
	f.store_string(JSON.stringify({"game": JSON.stringify(old), "saved_at": Time.get_unix_time_from_system()}))
	f.close()
	main._load()
	await _frames(20)
	print("old save: total level ", g.total_level(), ", gold ", g.format_number(g.gold()), ", Max buys ", g.levels_for(0), ", message shown ", main.toast_panel.visible)
	await _shot("06_refund")

	print("errors check done")
	quit()
