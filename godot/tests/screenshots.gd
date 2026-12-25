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


func _tap(main: Node, times: int) -> void:
	for i in times:
		var e := InputEventMouseButton.new()
		e.button_index = MOUSE_BUTTON_LEFT
		e.pressed = true
		e.position = main.stage.size * Vector2(0.5, 0.6)
		main._on_stage_input(e)
		await _frames(2)


func _run() -> void:
	var main: Node = load("res://scenes/main.tscn").instantiate()
	root.add_child(main)
	await _frames(10)
	await _shot("01_start")

	await _tap(main, 12)
	await _shot("02_tapping")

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

	print("errors check done")
	quit()
