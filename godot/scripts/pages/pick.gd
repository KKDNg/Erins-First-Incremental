extends RefCounted
## "Who Goes?": choose up to three monsters for a Poké Job.

const PURPLE := Color("#6a2c91")
const GREEN := Color("#1e7e3e")

var m: Control
var game: IncrementalGame
var job := 0
var type := 0
var chosen := PackedInt32Array()  # places in the list of monsters
var free := PackedInt32Array()
var cells: Array[Dictionary] = []
var scroll: ScrollContainer
var pay: Label
var send: Button


func _init(main: Control) -> void:
	m = main
	game = main.game


func open(k: int, title: String) -> void:
	var j := game.job(k)
	if j.is_empty() or int(j["state"]) != 0:
		return
	job = k
	type = j["type"]
	chosen.clear()
	free = game.job_candidates(k)
	var v: VBoxContainer = m._popup(600)
	v.add_child(m._label(title, 27, PURPLE, HORIZONTAL_ALIGNMENT_CENTER))
	v.add_child(m._wrapped("Pick up to %d %s monsters for %d hour%s. The more go, the more they bring. They can't fight until they are back." % [game.job_size(), game.type_name(type), j["hours"], "" if int(j["hours"]) == 1 else "s"], 16))
	scroll = ScrollContainer.new()
	scroll.custom_minimum_size.y = minf(330.0, m.get_viewport_rect().size.y - 330.0)
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	v.add_child(scroll)
	var grid := GridContainer.new()
	grid.columns = 5
	grid.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	grid.add_theme_constant_override("h_separation", 5)
	grid.add_theme_constant_override("v_separation", 5)
	scroll.add_child(grid)
	cells.clear()
	for i in free:
		cells.append(_cell(grid, i))
	if free.is_empty():
		v.add_child(m._wrapped("Nobody is free. Only monsters of this type with a level and outside your party can go.", 17))
	pay = m._label("", 18, GREEN, HORIZONTAL_ALIGNMENT_CENTER)
	v.add_child(pay)
	var low := HBoxContainer.new()
	low.add_theme_constant_override("separation", 8)
	v.add_child(low)
	send = m._popup_button(low, "Send", Color("#4caf50"), _send)
	m._popup_button(low, "Pick For Me", Color("#3aa0e8"), _pick_for_me).disabled = free.is_empty()
	m._popup_button(low, "Not Now", Color("#6b4a2b"), m._close_popup)
	scroll.get_v_scroll_bar().value_changed.connect(func(_x: float) -> void: _load_pictures())
	_refresh()
	for wait in 2:  # until the window has its size
		await m.get_tree().process_frame
	_load_pictures()


func _cell(grid: Control, i: int) -> Dictionary:
	var n := game.hero_number(i)
	var b := Button.new()
	b.custom_minimum_size = Vector2(60, 122)
	b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	b.mouse_filter = Control.MOUSE_FILTER_PASS  # so dragging still scrolls on a phone
	b.pressed.connect(_toggle.bind(i))
	grid.add_child(b)
	var v := VBoxContainer.new()
	v.set_anchors_preset(Control.PRESET_FULL_RECT)
	v.alignment = BoxContainer.ALIGNMENT_CENTER
	v.add_theme_constant_override("separation", -2)
	v.mouse_filter = Control.MOUSE_FILTER_IGNORE
	b.add_child(v)
	var space := Control.new()
	space.custom_minimum_size.y = 58
	space.mouse_filter = Control.MOUSE_FILTER_IGNORE
	v.add_child(space)
	var title: Label = m._label(game.name_of(n), 13, m.INK, HORIZONTAL_ALIGNMENT_CENTER)
	title.clip_text = true
	v.add_child(title)
	v.add_child(m._label("%s DPS" % game.format_number(game.hero_dps(i)), 12, m.SOFT_INK, HORIZONTAL_ALIGNMENT_CENTER))
	var types := HBoxContainer.new()
	types.alignment = BoxContainer.ALIGNMENT_CENTER
	types.mouse_filter = Control.MOUSE_FILTER_IGNORE
	types.add_theme_constant_override("separation", 3)
	v.add_child(types)
	for t in game.types_of(n):
		types.add_child(m._type_icon(t, 18))
	return {"i": i, "number": n, "cell": b, "space": space, "wait": true, "right": type in Array(game.types_of(n)), "look": -1}


## Pictures only for what is in view, as there can be hundreds.
func _load_pictures() -> void:
	if not is_instance_valid(scroll):
		return
	var view := scroll.get_global_rect().grow(130.0)
	for c in cells:
		if c["wait"] and view.intersects(c["cell"].get_global_rect()):
			c["wait"] = false
			var pic: TextureRect = m._creature_picture(c["number"], 58, game.is_shiny(c["number"]))
			pic.set_anchors_preset(Control.PRESET_FULL_RECT)
			c["space"].add_child(pic)


func _toggle(i: int) -> void:
	if i in chosen:
		chosen.remove_at(chosen.find(i))
	else:
		if chosen.size() >= game.job_size():
			chosen.remove_at(0)  # the first one makes room
		chosen.append(i)
	m.sounds.play("click")
	_refresh()


func _pick_for_me() -> void:
	chosen = free.slice(0, game.job_size())
	scroll.scroll_vertical = 0
	m.sounds.play("click")
	_refresh()


func _refresh() -> void:
	for c in cells:
		var look := (2 if c["i"] in chosen else 0) + (1 if c["right"] else 0)
		if c["look"] == look:
			continue
		c["look"] = look
		var box: StyleBoxFlat = m._box(Color("#ffdf7e") if look >= 2 else m.ROW, 9, Color("#d99a00") if look >= 2 else (GREEN if c["right"] else m.ROW_EDGE), 4 if look >= 2 else 2, 2)
		for s in ["normal", "hover", "pressed"]:
			c["cell"].add_theme_stylebox_override(s, box)
	var j := game.job(job)
	if j.is_empty() or int(j["state"]) != 0:  # the job is gone, after loading another save for example
		m._close_popup()
		return
	send.disabled = chosen.is_empty()
	send.text = "Send" if chosen.is_empty() else "Send %d" % chosen.size()
	if j["egg"]:
		pay.text = "Brings An Egg From A %s Family" % game.type_name(type)
		return
	var full: float = j["best"]
	var now := game.job_pay(job, chosen)
	if j["points"]:
		pay.text = "Up To About %s Battle Points" % game.format_number(maxf(1.0, roundf(full))) if chosen.is_empty() else "Brings About %s Of %s Battle Points" % [game.format_number(maxf(1.0, roundf(now))), game.format_number(maxf(1.0, roundf(full)))]
	else:
		pay.text = "Up To %s Gold" % game.format_number(full) if chosen.is_empty() else "Brings %s Of %s Gold" % [game.format_number(now), game.format_number(full)]


func _send() -> void:
	if game.send_job(job, chosen):
		m.sounds.play("skill")
	else:
		m._toast("Somebody is busy by now. Pick again.")
	m._close_popup()
	m.jobs_page.refresh()
	m._count_jobs()
	m._refresh_rows()
