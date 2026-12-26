extends RefCounted
## The Trainer Card: a picture of your progress to keep or share, with your medals and the Hall of Fame behind it.

const PURPLE := Color("#6a2c91")
const GREEN := Color("#1e7e3e")
const LEVELS := ["", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI"]

var m: Control
var game: IncrementalGame
var card: Control


func _init(main: Control) -> void:
	m = main
	game = main.game


func open() -> void:
	var v: VBoxContainer = m._popup(620)
	card = _build_card()
	v.add_child(card)
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 8)
	v.add_child(row)
	m._popup_button(row, "Medals (%d)" % game.medal_count(), Color("#b8860b"), show_medals)
	m._popup_button(row, "Hall Of Fame", Color("#7a3fb0"), show_hall)
	var low := HBoxContainer.new()
	low.add_theme_constant_override("separation", 8)
	v.add_child(low)
	m._popup_button(low, "Save Picture", Color("#3aa0e8"), save_picture)
	m._popup_button(low, "Change Name", Color("#8a5a2b"), ask_name)
	m._popup_button(low, "Close", Color("#6b4a2b"), m._close_popup)


func _build_card() -> Control:
	var ty := game.partner_type()
	var tint: Color = game.type_colour(ty) if ty >= 0 else Color("#5c7fc9")
	var box := PanelContainer.new()
	box.add_theme_stylebox_override("panel", m._box(tint.lerp(Color("#fff8e4"), 0.72), 16, tint.darkened(0.25), 5, 16))
	var v := VBoxContainer.new()
	v.add_theme_constant_override("separation", 6)
	box.add_child(v)
	var head := HBoxContainer.new()
	v.add_child(head)
	head.add_child(m._label("Trainer Card", 24, tint.darkened(0.45)))
	var title: Label = m._label("Erin's First Incremental", 16, tint.darkened(0.35), HORIZONTAL_ALIGNMENT_RIGHT)
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	head.add_child(title)
	var main_row := HBoxContainer.new()
	main_row.add_theme_constant_override("separation", 14)
	v.add_child(main_row)
	var facts := VBoxContainer.new()
	facts.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	facts.add_theme_constant_override("separation", 1)
	main_row.add_child(facts)
	facts.add_child(m._label(m.trainer_name, 32, m.INK))
	var s := game.statistics()
	for line in [["Best Zone", game.format_number(s["best"])], ["Pokédex", "%d Of 1025" % game.registered()], ["Badges And Ribbons", game.format_number(s["badges"])],
			["Shinies Found", game.format_number(s["shinies"])], ["Battle Tower", "Floor %d" % game.tower_floors()], ["Ascensions", game.format_number(s["ascensions"])],
			["Medals", str(game.medal_count())], ["Time Played", m._long_time(s["seconds"]).capitalize()]]:
		var h := HBoxContainer.new()
		facts.add_child(h)
		var l: Label = m._label(line[0], 17, m.SOFT_INK)
		l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		h.add_child(l)
		h.add_child(m._label(line[1], 17, m.INK, HORIZONTAL_ALIGNMENT_RIGHT))
	# Whoever stands for you: your partner, or the first of your party
	var party := game.party()
	var face := game.partner() if game.partner() > 0 else (game.hero_number(party[0]) if party.size() > 0 else 0)
	if face > 0:
		var pic: TextureRect = m._creature_picture(face, 210, game.is_shiny(face))
		main_row.add_child(pic)
	var team := HBoxContainer.new()
	team.alignment = BoxContainer.ALIGNMENT_CENTER
	team.add_theme_constant_override("separation", 8)
	v.add_child(team)
	for k in game.party_size():
		var slot := PanelContainer.new()
		slot.custom_minimum_size = Vector2(78, 78)
		slot.add_theme_stylebox_override("panel", m._box(Color(1, 1, 1, 0.55), 12, tint.darkened(0.15), 2, 3))
		if k < party.size():
			var n := game.hero_number(party[k])
			var small: TextureRect = m._creature_picture(n, 66, game.is_shiny(n))
			small.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
			slot.add_child(small)
		team.add_child(slot)
	var champion := PackedStringArray()
	for r in game.region_count():
		if game.has_badge(r, m.CHAMPION):
			champion.append(game.region_name(r))
	v.add_child(m._label("Champion Of %s" % m._names(champion) if champion.size() > 0 else "On The Way To The First Champion", 17, tint.darkened(0.45), HORIZONTAL_ALIGNMENT_CENTER))
	return box


## Cut the card out of what is on screen, and download it (website) or put it next to the save.
func save_picture() -> void:
	await RenderingServer.frame_post_draw
	var on_screen: Rect2 = card.get_viewport().get_final_transform() * card.get_global_rect()
	var image := card.get_viewport().get_texture().get_image()
	var area := Rect2i(on_screen).intersection(Rect2i(Vector2i.ZERO, image.get_size()))
	var png := image.get_region(area).save_png_to_buffer()
	if OS.has_feature("web"):
		JavaScriptBridge.download_buffer(png, "trainer-card.png", "image/png")
		m._toast("Your Trainer Card is in your downloads.")
	else:
		var f := FileAccess.open("user://trainer-card.png", FileAccess.WRITE)
		if f:
			f.store_buffer(png)
			m._toast("Saved as %s" % ProjectSettings.globalize_path("user://trainer-card.png"), 5.0)


func ask_name() -> void:
	if OS.has_feature("web"):
		var said = JavaScriptBridge.eval("window.prompt('What is your name?', %s) || ''" % JSON.stringify(m.trainer_name), true)
		_rename(String(said) if said != null else "")
		return
	var v: VBoxContainer = m._popup(420)
	v.add_child(m._label("What Is Your Name?", 24, PURPLE, HORIZONTAL_ALIGNMENT_CENTER))
	var line := LineEdit.new()
	line.text = m.trainer_name
	line.max_length = 14
	v.add_child(line)
	line.text_submitted.connect(func(t: String) -> void: _rename(t))
	m._popup_button(v, "OK", Color("#4caf50"), func() -> void: _rename(line.text))
	line.grab_focus()


func _rename(to: String) -> void:
	if to.strip_edges() != "":
		m.trainer_name = to.strip_edges().left(14)
		m._save()
	open()


func show_medals() -> void:
	var v: VBoxContainer = m._popup(600)
	v.add_child(m._label("Medals", 28, PURPLE, HORIZONTAL_ALIGNMENT_CENTER))
	v.add_child(m._label("%d Medals: +%d%% Gold" % [game.medal_count(), game.medal_percent()], 18, GREEN, HORIZONTAL_ALIGNMENT_CENTER))
	var grid := GridContainer.new()
	grid.columns = 2
	grid.add_theme_constant_override("h_separation", 8)
	grid.add_theme_constant_override("v_separation", 6)
	v.add_child(grid)
	for k in game.medal_kinds():
		var d := game.medal(k)
		var have: int = d["have"]
		var box := PanelContainer.new()
		box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		box.add_theme_stylebox_override("panel", m._box(Color("#ffe9a8") if have > 0 else Color("#e8d6ab"), 9, Color("#d99a00") if have > 0 else m.ROW_EDGE.lightened(0.2), 2, 8))
		grid.add_child(box)
		var h := HBoxContainer.new()
		h.add_theme_constant_override("separation", 8)
		box.add_child(h)
		var medal: Control = m.Icons.make("medal%d" % (0 if have == 0 else clampi(ceili(3.0 * have / float(d["all"])), 1, 3)), 34)
		h.add_child(medal)
		var t := VBoxContainer.new()
		t.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		t.add_theme_constant_override("separation", -4)
		h.add_child(t)
		t.add_child(m._label("%s %s" % [d["name"], LEVELS[have]], 17, m.INK))
		var what: Label = m._label(d["what"], 12, m.SOFT_INK)
		what.clip_text = true
		t.add_child(what)
		var goal: Label = m._label("%s / %s" % [game.format_number(d["now"]), game.format_number(d["next"])] if float(d["next"]) > 0.0 else "All Done!", 13, GREEN)
		t.add_child(goal)
	m._popup_button(v, "Back", Color("#6b4a2b"), open)


func show_hall() -> void:
	var v: VBoxContainer = m._popup(600)
	v.add_child(m._label("Hall Of Fame", 28, PURPLE, HORIZONTAL_ALIGNMENT_CENTER))
	var hall := game.hall()
	if hall.is_empty():
		v.add_child(m._wrapped("Beat a Champion, and the party that did it is remembered here for good.", 18))
	for f in hall:
		var box := PanelContainer.new()
		box.add_theme_stylebox_override("panel", m._box(Color("#ecdcff"), 10, Color("#7a3fb0"), 2, 10))
		v.add_child(box)
		var h := HBoxContainer.new()
		box.add_child(h)
		var t := VBoxContainer.new()
		t.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		t.add_theme_constant_override("separation", -2)
		h.add_child(t)
		t.add_child(m._label("Champion Of %s" % game.region_name(f["region"]), 18, Color("#4a1f73")))
		t.add_child(m._label("After %s  ·  Journey %d" % [m._long_time(f["seconds"]).capitalize(), f["journey"]], 14, m.SOFT_INK))
		for n in f["party"]:
			h.add_child(m._creature_picture(n, 44, game.is_shiny(n)))
	m._popup_button(v, "Back", Color("#6b4a2b"), open)
