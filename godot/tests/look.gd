extends SceneTree
## Shows saves from all through the journey, with how long the screen takes to draw them. First make the saves:
##   cd rust && cargo run --release --example dump -- /tmp/saves
##   cd godot && godot --path . --resolution 1280x720 --script res://tests/look.gd -- /tmp/saves
## Writes a picture next to every save. Uses a throwaway save, like screenshots.gd.

var folder := "/tmp/saves"


func _initialize() -> void:
	if OS.get_cmdline_user_args().size() > 0:
		folder = OS.get_cmdline_user_args()[0]
	_run.call_deferred()
func _run() -> void:
	DirAccess.remove_absolute(ProjectSettings.globalize_path("user://save.json"))
	var main = load("res://scenes/main.tscn").instantiate()
	root.add_child(main)
	main._close_popup()
	main.hints_seen = main.HINTS.keys()
	for z in [15, 45, 110, 330, 900, 1600, 4000, 7500, 10200]:
		var text := JSON.stringify({"game": FileAccess.get_file_as_string(folder.path_join("z%d.json" % z)), "name": "Erin"})
		main._load_text(text)
		main._show_page("heroes")
		for k in 30: await process_frame
		main.toast_panel.visible = false
		var g = main.game
		var t := Time.get_ticks_usec()
		for k in 20: main._refresh_rows()
		var rows_ms := (Time.get_ticks_usec() - t) / 20000.0
		t = Time.get_ticks_usec()
		for k in 60: g.tick(0.0167)
		var tick_ms := (Time.get_ticks_usec() - t) / 60000.0
		t = Time.get_ticks_usec()
		for k in 20: main._update_hud(); main._refresh_gifts(); main._refresh_roamer(); main._refresh_weather()
		var hud_ms := (Time.get_ticks_usec() - t) / 20000.0
		t = Time.get_ticks_usec()
		main._rebuild_rows()
		var build_ms := (Time.get_ticks_usec() - t) / 1000.0
		print("zone %d: %d monsters, rows %.1f ms, tick %.2f ms, hud %.2f ms, build list %.0f ms, save %d letters" % [z, g.hero_count(), rows_ms, tick_ms, hud_ms, build_ms, main.options.code().length()])
		for k in 10: await process_frame
		root.get_texture().get_image().save_png(folder.path_join("z%d.png" % z))
	quit()
