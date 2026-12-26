extends VBoxContainer
## The Pokédex: every creature whose Big version you ever beat, by region. Press one to read about it.

const PURPLE := Color("#6a2c91")
const GREEN := Color("#1e7e3e")

var m: Control
var game: IncrementalGame
var region := 0
var head: Label
var bonus: Label
var prev: Button
var next: Button
var grid: GridContainer
var scroll: ScrollContainer
var cells: Array[Dictionary] = []
var _built := -1
var _known := -1


func setup(main: Control) -> void:
	m = main
	game = main.game
	var top := HBoxContainer.new()
	add_child(top)
	var turn := func(step: int) -> void:
		region = clampi(region + step, 0, game.region_count() - 1)
		refresh()
	prev = m._plain_button(top, "<", turn.bind(-1))
	head = m._label("", 24, PURPLE, HORIZONTAL_ALIGNMENT_CENTER)
	head.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	top.add_child(head)
	next = m._plain_button(top, ">", turn.bind(1))
	bonus = m._label("", 17, GREEN, HORIZONTAL_ALIGNMENT_CENTER)
	add_child(bonus)
	add_child(m._wrapped("Beat a Big one once and it is registered for good, with +1% damage for the whole team. Press one to read about it.", 15))
	var made: Array = m._scroll_list(self)
	scroll = made[0]
	grid = GridContainer.new()
	grid.columns = 5
	grid.add_theme_constant_override("h_separation", 5)
	grid.add_theme_constant_override("v_separation", 5)
	made[1].add_child(grid)


func open() -> void:
	region = game.region()
	refresh()


func refresh() -> void:
	var known := game.registered()
	if _built != region or _known != known:
		_built = region
		_known = known
		_build(known)
	var first := game.first_number(region)
	var last := int(game.region_last_zone(region) / 10.0)
	head.text = "%s  ·  %d/%d" % [game.region_name(region), clampi(known - first + 1, 0, last - first + 1), last - first + 1]
	bonus.text = "%s Registered: Whole Team +%s%%" % [game.format_number(known), game.format_number(game.dex_percent())]
	prev.disabled = region == 0
	next.disabled = region >= game.region_count() - 1
	# Pictures only for what is in view, as there can be more than a hundred
	var view := scroll.get_global_rect().grow(150.0)
	for c in cells:
		if c["wait"] and view.intersects(c["cell"].get_global_rect()) and c["cell"].size.y > 0.0:
			c["wait"] = false
			var pic: TextureRect = m._creature_picture(c["number"], 60, game.is_shiny(c["number"]))
			pic.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
			c["box"].add_child(pic)
			c["box"].move_child(pic, 0)
			c["gap"].queue_free()


func _build(known: int) -> void:
	for c in grid.get_children():
		c.queue_free()
	cells.clear()
	scroll.scroll_vertical = 0
	for n in range(game.first_number(region), int(game.region_last_zone(region) / 10.0) + 1):
		var met := n <= known
		var cell := Button.new()
		cell.custom_minimum_size = Vector2(60, 100)
		cell.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		cell.clip_contents = true
		cell.disabled = not met
		var gold := game.is_legendary(n) and met
		var look: StyleBoxFlat = m._box(m.ROW if met else Color("#dccba0"), 9, Color("#d99a00") if gold else m.ROW_EDGE, 3 if gold else 2, 2)
		for s in ["normal", "hover", "pressed", "disabled"]:
			cell.add_theme_stylebox_override(s, look)
		cell.pressed.connect(show_entry.bind(n))
		grid.add_child(cell)
		var v := VBoxContainer.new()
		v.set_anchors_preset(Control.PRESET_FULL_RECT)
		v.alignment = BoxContainer.ALIGNMENT_CENTER
		v.add_theme_constant_override("separation", -3)
		v.mouse_filter = Control.MOUSE_FILTER_IGNORE
		cell.add_child(v)
		var gap: Label = m._label("" if met else "?", 34, Color("#a58c5c"), HORIZONTAL_ALIGNMENT_CENTER)
		gap.custom_minimum_size.y = 60
		gap.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
		v.add_child(gap)
		var title: Label = m._label(game.name_of(n) if met else "", 13, m.INK, HORIZONTAL_ALIGNMENT_CENTER)
		title.clip_text = true
		v.add_child(title)
		v.add_child(m._label("%04d" % n, 12, m.SOFT_INK, HORIZONTAL_ALIGNMENT_CENTER))
		cells.append({"number": n, "cell": cell, "box": v, "gap": gap, "wait": met})


## One creature: picture, what it is, its types, a few words about it, what it is weak to, ability and base stats.
func show_entry(n: int) -> void:
	var a := game.about(n)
	var v: VBoxContainer = m._popup(560)
	var top := HBoxContainer.new()
	top.add_theme_constant_override("separation", 14)
	v.add_child(top)
	top.add_child(m._creature_picture(n, 180, game.is_shiny(n)))
	var about := VBoxContainer.new()
	about.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	about.alignment = BoxContainer.ALIGNMENT_CENTER
	about.add_theme_constant_override("separation", 2)
	top.add_child(about)
	about.add_child(m._label("No. %04d" % n, 16, m.SOFT_INK))
	about.add_child(m._label(game.name_of(n), 30, PURPLE))
	about.add_child(m._label(a["category"], 18, m.SOFT_INK))
	about.add_child(_types("", game.types_of(n), 30))
	about.add_child(m._label("%s m  ·  %s kg" % [_size(a["height"]), _size(a["weight"])], 18))
	var stats := game.base_stats(n)
	about.add_child(m._label("Attack %d  ·  Speed %d" % [stats.x, stats.y], 18))
	about.add_child(m._label("%d%% Critical" % roundi(game.critical_chance(n) * 100.0), 18))
	var page := PanelContainer.new()
	page.mouse_filter = Control.MOUSE_FILTER_PASS
	page.add_theme_stylebox_override("panel", m._box(Color("#fff8e4"), 9, m.ROW_EDGE, 2, 12))
	v.add_child(page)
	var text: Label = m._wrapped(a["text"], 18)
	text.add_theme_color_override("font_color", m.INK)
	page.add_child(text)
	var family := PackedStringArray()
	if int(a["from"]) > 0:
		family.append("Evolves From %s" % game.name_of(a["from"]))
	if a["into"].size() > 0:
		family.append("Evolves Into %s" % m._names(PackedStringArray(Array(a["into"]).map(func(k: int) -> String: return game.name_of(k)))))
	if family.size() > 0:
		v.add_child(m._wrapped("  ·  ".join(family), 17))
	v.add_child(_types("Weak To", game.weak_to(n), 26))
	var ability: Label = m._wrapped("%s: %s" % [game.ability_name(n), game.ability_text(n)], 18)
	ability.add_theme_color_override("font_color", GREEN)
	v.add_child(ability)
	var more := PackedStringArray()
	if game.is_legendary(n):
		more.append("Legendary")
	if game.has_mega(n):
		more.append("Can Mega Evolve")
	if game.times_shiny(n) > 0:
		more.append("Found Shiny x%d" % game.times_shiny(n))
	if game.eggs_of(n) > 0:
		more.append("Hatched x%d: +%d%%" % [game.eggs_of(n), game.eggs_of(n) * game.egg_percent()])
	if more.size() > 0:
		v.add_child(m._label("  ·  ".join(more), 18, Color("#b8860b"), HORIZONTAL_ALIGNMENT_CENTER))
	m._popup_button(v, "Close", Color("#6b4a2b"), m._close_popup)
	m._close_on_press(v)


## 0.7 stays 0.7, 90.0 becomes 90.
func _size(x: float) -> String:
	return str(int(x)) if x == floorf(x) else "%.1f" % x


func _types(text: String, types: PackedInt32Array, px: int) -> Control:
	var h := HFlowContainer.new()
	h.add_theme_constant_override("h_separation", 5)
	if text != "":
		h.alignment = FlowContainer.ALIGNMENT_CENTER
		h.add_child(m._label(text, 18))
	for t in types:
		var icon: Control = m._type_icon(t, px)
		icon.tooltip_text = game.type_name(t)
		h.add_child(icon)
	return h
