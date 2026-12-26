extends SceneTree
## Presses thousands of random buttons at several points of the journey and lets time pass in between. Anything that
## breaks shows up as a SCRIPT ERROR. Make the saves first, as for look.gd:
##   godot --path . --script res://tests/monkey.gd -- /tmp/saves [seed]

func _initialize() -> void:
	_run.call_deferred()


func _run() -> void:
	var args := OS.get_cmdline_user_args()
	var rng := RandomNumberGenerator.new()
	rng.seed = int(args[1]) if args.size() > 1 else 1
	DirAccess.remove_absolute(ProjectSettings.globalize_path("user://save.json"))
	var main = load("res://scenes/main.tscn").instantiate()
	root.add_child(main)
	var pressed := 0
	var names := {}
	for z in [0, 15, 110, 330, 900, 1600, 4000, 10200]:
		if z > 0:
			main._load_text(JSON.stringify({"game": FileAccess.get_file_as_string(args[0].path_join("z%d.json" % z)), "name": "Erin"}))
		for turn in 220:
			await process_frame
			var from: Node = main.popup if main.popup else main
			var all := from.find_children("*", "Button", true, false).filter(func(b: Button) -> bool: return b.is_visible_in_tree() and not b.disabled)
			if all.is_empty():
				continue
			var b: Button = all[rng.randi() % all.size()]
			names[b.text if b.text != "" else b.tooltip_text] = true
			b.pressed.emit()
			pressed += 1
			if rng.randf() < 0.3:
				main.game.tick(1.0)
			if rng.randf() < 0.04:
				main._time_away(rng.randf_range(60.0, 90000.0))
			if rng.randf() < 0.05 and main.rows.size() > 1:
				var row: Dictionary = main.rows[rng.randi() % main.rows.size()]
				main._on_upgrade(row["i"], rng.randi() % 6)
		print("zone %d (now %d, %d monsters): %d presses so far, %d kinds of buttons" % [z, main.game.highest_zone(), main.game.hero_count(), pressed, names.size()])
	quit()
