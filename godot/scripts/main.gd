extends Control
## The game screen, laid out like Clicker Heroes: gold and the heroes or gyms on the left, the type
## skills in the middle, the creature on the right. On tall screens (phones held upright) the
## creature goes on top, then the skills, then the list. Game rules live in the Rust IncrementalGame node.

const SAVE_PATH := "user://save.json"
## Optional: add images/other/trainer.png to give the Trainer a picture.
const TRAINER_PICTURE := "res://other/trainer.png"
## The game's first name. Saves live in a folder named after the game, so progress made before the
## rename is read from here once and then saved under the new name.
const OLD_GAME_NAME := "Erin's First Incremental"
const QTYS := [1, 10, 25, 100, 0]  # 0 = Max
const QTY_LABELS := ["x1", "x10", "x25", "x100", "Max"]

const FRAME := Color("#2a1c12")
const FRAME_EDGE := Color("#d9a441")
const PARCHMENT := Color("#fbe7b8")
const ROW := Color("#f9d98a")
const ROW_EDGE := Color("#c8922e")
const INK := Color("#3b2410")
const SOFT_INK := Color("#7a5a35")
const BLUE := Color("#3aa0e8")
const BLUE_EDGE := Color("#1d5f99")
const GOLD := Color("#ffcc33")
const GREEN := Color("#4caf50")

## Place names for the scenery, by the creature's main type.
const PLACES := ["Meadow Road", "Cinder Flats", "Brine Shore", "Thunder Ridge", "Greenmeadow", "Frost Hollow",
	"Dojo Steps", "Murk Bog", "Dune Sea", "Sky Ledge", "Dream Garden", "Hive Woods", "Grumble Caves",
	"Hushwood", "Wyrm Peak", "Shadow Alley", "Iron Works", "Fairy Glade"]
const Badge := preload("res://scripts/badge.gd")
const GYMS := 8
const LEAGUE := 13  # trainers in a region: 8 gyms, 4 Elite Four, 1 Champion
const CHAMPION := 12
const STELLAR := 18  # the skill that boosts everyone

@onready var game: IncrementalGame = $Game

var qty_index := 0
var _save_timer := 0.0
var _row_timer := 0.0
var _clock_at := 0.0  # real time of the last frame, to notice time away
var _strip_zone := 0  # zone the strip was last drawn for
var _evolved := false

var layout: BoxContainer
var left: VBoxContainer
var skills: GridContainer
var skill_slots: Array[Dictionary] = []  # one per type
# Stage
var stage: Control
var scenery: Control
var creature: Control
var place_label: Label
var name_label: Label
var chips: HBoxContainer
var progress_label: Label
var hp_bar: ProgressBar
var hp_label: Label
var timer_bar: ProgressBar
var auto_button: Button
var leave_button: Button
var best_button: Button
var trainer_picture: TextureRect
var strip: HBoxContainer
var fx_layer: Control
var toast_panel: PanelContainer
var toast_label: Label
var _toast_tween: Tween
# Left side
var gold_label: Label
var dps_label: Label
var best_label: Label
var qty_buttons: Array[Button] = []
var pages := {}  # "heroes", "gyms", "shiny", "moves" -> page control
var page := "heroes"
var tab_heroes: Button
var tab_gyms: Button
var tab_shiny: Button
var _gyms_ready := -1  # how many trainers can be challenged; the tab shows it
var hero_scroll: ScrollContainer
var hero_list: VBoxContainer
var rows: Array[Dictionary] = []  # controls of each hero, oldest at the top
# Gyms page
var region_shown := 0
var _gyms_region := -1  # region the page was last built for
var region_label: Label
var region_prev: Button
var region_next: Button
var bonus_box: HFlowContainer
var gym_list: VBoxContainer
var cards: Array[Dictionary] = []
# Shiny page
var shiny_region := 0
var shiny_label: Label
var shiny_bonus: Label
var shiny_prev: Button
var shiny_next: Button
var shiny_grid: GridContainer
var shiny_cells: Array[Dictionary] = []
# Moves page
var moves_title: Label
var moves_list: VBoxContainer
var moves_hero := -1
var move_rows: Array[Dictionary] = []
var _waiting := {}  # Pokédex number -> small pictures to fill in once it has downloaded


func _ready() -> void:
	theme = _make_theme()
	_build()
	Pics.setup(self, _on_picture_ready)
	_load()
	game.stir_random(randi())
	_clock_at = Time.get_unix_time_from_system()
	region_shown = game.region()
	_rebuild_rows()
	_refresh_monster()
	_refresh_strip()
	_refresh_rows()


# ---------------------------------------------------------------- styles

func _make_theme() -> Theme:
	var t := Theme.new()
	t.default_font_size = 22
	t.set_color("font_color", "Label", INK)
	t.set_color("font_color", "Button", Color.WHITE)
	t.set_color("font_hover_color", "Button", Color.WHITE)
	t.set_color("font_pressed_color", "Button", Color.WHITE)
	t.set_color("font_disabled_color", "Button", Color(1, 1, 1, 0.55))
	t.set_color("font_outline_color", "Button", Color(0, 0, 0, 0.35))
	t.set_constant("outline_size", "Button", 3)
	t.set_stylebox("normal", "Button", _box(Color("#8a5a2b"), 10, Color("#4d3015"), 2))
	t.set_stylebox("hover", "Button", _box(Color("#9c6833"), 10, Color("#4d3015"), 2))
	t.set_stylebox("pressed", "Button", _box(Color("#704822"), 10, Color("#4d3015"), 2))
	t.set_stylebox("disabled", "Button", _box(Color("#6b5643"), 10, Color("#4d3015"), 2))
	t.set_stylebox("focus", "Button", StyleBoxEmpty.new())
	t.set_stylebox("panel", "TooltipPanel", _box(Color("#1a110b"), 8, FRAME_EDGE, 2))
	t.set_color("font_color", "TooltipLabel", Color.WHITE)
	return t


func _box(col: Color, radius: int, border := Color.TRANSPARENT, border_w := 0, pad := 10) -> StyleBoxFlat:
	var b := StyleBoxFlat.new()
	b.bg_color = col
	b.set_corner_radius_all(radius)
	b.content_margin_left = pad
	b.content_margin_right = pad
	b.content_margin_top = 6
	b.content_margin_bottom = 6
	if border_w > 0:
		b.border_color = border
		b.set_border_width_all(border_w)
	return b


func _label(text: String, size_: int, col := INK, align := HORIZONTAL_ALIGNMENT_LEFT, outline := 0) -> Label:
	var l := Label.new()
	l.text = text
	l.add_theme_font_size_override("font_size", size_)
	l.add_theme_color_override("font_color", col)
	l.horizontal_alignment = align
	l.mouse_filter = Control.MOUSE_FILTER_IGNORE
	if outline > 0:
		l.add_theme_color_override("font_outline_color", Color(0, 0, 0, 0.75))
		l.add_theme_constant_override("outline_size", outline)
	return l


func _style_button(b: Button, col: Color, edge: Color, pad := 10) -> void:
	b.add_theme_stylebox_override("normal", _box(col, 10, edge, 3, pad))
	b.add_theme_stylebox_override("hover", _box(col.lightened(0.1), 10, edge, 3, pad))
	b.add_theme_stylebox_override("pressed", _box(col.darkened(0.15), 10, edge, 3, pad))
	b.add_theme_stylebox_override("disabled", _box(col.lerp(Color("#8b8b8b"), 0.6), 10, edge.lerp(Color("#555555"), 0.6), 3, pad))


# ---------------------------------------------------------------- layout

func _build() -> void:
	var bg := ColorRect.new()
	bg.color = FRAME
	bg.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(bg)

	var margin := MarginContainer.new()
	margin.set_anchors_preset(Control.PRESET_FULL_RECT)
	for side in ["left", "right", "bottom"]:
		margin.add_theme_constant_override("margin_" + side, 8)
	margin.add_theme_constant_override("margin_top", 8 + _safe_top())
	add_child(margin)

	layout = BoxContainer.new()
	layout.add_theme_constant_override("separation", 8)
	margin.add_child(layout)

	_build_left()
	_build_skills()
	_build_stage()
	get_viewport().size_changed.connect(_fit_layout)
	_fit_layout()


## Wide screens: list left, skills middle, creature right (like Clicker Heroes).
## Tall screens: creature on top, skills in two rows, list below.
func _fit_layout() -> void:
	var win := get_window().size
	var wide := win.x > win.y * 1.05
	# Keep text a readable size: design for 1280x720 sideways, 720x1280 upright.
	var base := Vector2i(1280, 720) if wide else Vector2i(720, 1280)
	if get_window().content_scale_size != base:
		get_window().content_scale_size = base
	layout.vertical = not wide
	if wide:
		layout.move_child(left, 0)
		layout.move_child(skills, 1)
		layout.move_child(stage, 2)
		left.size_flags_stretch_ratio = 1.0
		stage.size_flags_stretch_ratio = 1.15
	else:
		layout.move_child(stage, 0)
		layout.move_child(skills, 1)
		layout.move_child(left, 2)
		stage.size_flags_stretch_ratio = 1.0
		left.size_flags_stretch_ratio = 1.1
	_fit_skills()


## Only the types that exist so far are shown: Dark and Steel join in Gen 2, Fairy in Gen 6, Stellar in Gen 9.
func _fit_skills() -> void:
	var wide := not layout.vertical
	var shown := 0
	for ty in skill_slots.size():
		var on := game.type_visible(ty)
		skill_slots[ty]["button"].visible = on
		shown += int(on)
	skills.columns = (1 if shown <= 15 else 2) if wide else (8 if shown <= 16 else 10)
	var px := 42.0 if wide else (80.0 if shown <= 16 else 63.0)
	for s in skill_slots:
		(s["button"] as Button).custom_minimum_size = Vector2(px, px if wide else 58.0)


func _safe_top() -> int:
	if OS.has_feature("web"):
		return 0
	var safe := DisplayServer.get_display_safe_area()
	var screen := DisplayServer.screen_get_size()
	if screen.y <= 0 or safe.position.y <= 0:
		return 0
	return int(safe.position.y * get_viewport_rect().size.y / float(screen.y))


func _build_left() -> void:
	left = VBoxContainer.new()
	left.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	left.size_flags_vertical = Control.SIZE_EXPAND_FILL
	left.add_theme_constant_override("separation", 6)
	layout.add_child(left)

	# Gold bar
	var gold_box := PanelContainer.new()
	gold_box.add_theme_stylebox_override("panel", _box(Color("#140c07"), 12, FRAME_EDGE, 3))
	left.add_child(gold_box)
	var gh := HBoxContainer.new()
	gh.alignment = BoxContainer.ALIGNMENT_CENTER
	gh.add_theme_constant_override("separation", 12)
	gold_box.add_child(gh)
	var coin := Panel.new()
	coin.custom_minimum_size = Vector2(40, 40)
	coin.add_theme_stylebox_override("panel", _box(GOLD, 20, Color("#b8860b"), 4))
	coin.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	gh.add_child(coin)
	gold_label = _label("0", 44, Color.WHITE, HORIZONTAL_ALIGNMENT_LEFT, 6)
	gh.add_child(gold_label)

	# Tabs and buy amount
	var tabs := HBoxContainer.new()
	tabs.add_theme_constant_override("separation", 4)
	left.add_child(tabs)
	tab_heroes = _tab(tabs, "Heroes", "heroes")
	tab_gyms = _tab(tabs, "Gyms", "gyms")
	tab_shiny = _tab(tabs, "Shiny", "shiny")
	var spacer := Control.new()
	spacer.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	tabs.add_child(spacer)
	for i in QTYS.size():
		var b := Button.new()
		b.text = QTY_LABELS[i]
		b.custom_minimum_size = Vector2(50, 46)
		b.add_theme_font_size_override("font_size", 16)
		b.pressed.connect(func() -> void:
			qty_index = i
			_refresh_rows())
		tabs.add_child(b)
		qty_buttons.append(b)

	# Parchment area: totals line, then the list
	var sheet := PanelContainer.new()
	sheet.size_flags_vertical = Control.SIZE_EXPAND_FILL
	var sb := _box(PARCHMENT, 12, FRAME_EDGE, 3)
	sb.content_margin_left = 8
	sb.content_margin_right = 8
	sheet.add_theme_stylebox_override("panel", sb)
	left.add_child(sheet)
	var sv := VBoxContainer.new()
	sv.add_theme_constant_override("separation", 6)
	sheet.add_child(sv)

	var totals := HBoxContainer.new()
	sv.add_child(totals)
	var tl := VBoxContainer.new()
	tl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	tl.add_theme_constant_override("separation", -4)
	totals.add_child(tl)
	dps_label = _label("", 26)
	tl.add_child(dps_label)
	best_label = _label("", 20, INK, HORIZONTAL_ALIGNMENT_RIGHT)
	best_label.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	totals.add_child(best_label)
	pages = {"heroes": _build_heroes_page(), "gyms": _build_gyms_page(), "shiny": _build_shiny_page(), "moves": _build_moves_page()}
	for p in pages.values():
		p.size_flags_vertical = Control.SIZE_EXPAND_FILL
		sv.add_child(p)
	_show_page("heroes")


func _tab(parent: Control, text: String, name_: String) -> Button:
	var b := Button.new()
	b.text = text
	b.custom_minimum_size = Vector2(80, 46)
	b.add_theme_font_size_override("font_size", 19)
	b.pressed.connect(func() -> void: _show_page(name_))
	parent.add_child(b)
	return b


func _show_page(name_: String) -> void:
	page = name_
	for k in pages:
		pages[k].visible = k == name_
	for b in qty_buttons:
		b.visible = name_ == "heroes"
	if name_ == "gyms":
		region_shown = game.region()
		_rebuild_gyms()
	elif name_ == "shiny":
		shiny_region = game.region()
		_rebuild_shiny()
	_refresh_tabs()


## The page you are on is lighter. Gyms turns gold and shows a number when someone can be challenged.
func _refresh_tabs() -> void:
	var on := Color("#c07a2c")
	var off := Color("#6b4a2b")
	_style_button(tab_heroes, off if page in ["gyms", "shiny"] else on, Color("#5c3612"))
	_style_button(tab_shiny, on if page == "shiny" else off, Color("#5c3612"))
	var ready := _gyms_ready > 0
	tab_gyms.text = "Gyms (%d)" % _gyms_ready if ready else "Gyms"
	_style_button(tab_gyms, Color("#b8860b") if ready else (on if page == "gyms" else off), GOLD if ready else Color("#5c3612"))


# ---------------------------------------------------------------- heroes page

func _scroll_list(parent: Control) -> Array:
	var scroll := ScrollContainer.new()
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	parent.add_child(scroll)
	var list := VBoxContainer.new()
	list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	list.add_theme_constant_override("separation", 6)
	scroll.add_child(list)
	return [scroll, list]


func _build_heroes_page() -> Control:
	var v := VBoxContainer.new()
	v.add_child(_label("Beat a Big creature and it joins you as a hero.", 15, SOFT_INK))
	var made := _scroll_list(v)
	hero_scroll = made[0]
	hero_list = made[1]
	return v


## Fill the list with your heroes in the order they joined: the Trainer at the top, the newest at the bottom.
func _rebuild_rows() -> void:
	for c in hero_list.get_children():
		c.queue_free()
	rows.clear()
	for i in game.hero_count():
		rows.append(_build_row(i))
	_refresh_rows()
	_scroll_to_newest()


## New heroes go at the bottom, and an evolved one stays where it was.
func _update_rows() -> void:
	var bar := hero_scroll.get_v_scroll_bar()
	var at_end := bar.value >= bar.max_value - bar.page - 60.0
	var added := false
	for i in game.hero_count():
		if i >= rows.size():
			rows.append(_build_row(i))
			added = true
		elif rows[i]["number"] != game.hero_number(i):
			rows[i]["card"].queue_free()
			rows[i] = _build_row(i)
			hero_list.move_child(rows[i]["card"], i)
	_refresh_rows()
	if added and at_end:  # do not pull the list away from someone reading further up
		_scroll_to_newest()


func _scroll_to_newest() -> void:
	await get_tree().process_frame
	await get_tree().process_frame
	hero_scroll.scroll_vertical = int(hero_scroll.get_v_scroll_bar().max_value)


func _build_row(i: int) -> Dictionary:
	var number := game.hero_number(i)
	var card := PanelContainer.new()
	var cb := _box(ROW, 10, ROW_EDGE, 2)
	cb.content_margin_left = 6
	cb.content_margin_right = 6
	card.add_theme_stylebox_override("panel", cb)
	hero_list.add_child(card)
	var h := HBoxContainer.new()
	h.add_theme_constant_override("separation", 10)
	card.add_child(h)

	var buy := Button.new()
	buy.custom_minimum_size = Vector2(126, 84)
	buy.clip_text = true
	buy.add_theme_font_size_override("font_size", 20)
	_style_button(buy, BLUE, BLUE_EDGE)
	buy.pressed.connect(func() -> void: _on_buy(i, card))
	buy.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	h.add_child(buy)

	var mid := VBoxContainer.new()
	mid.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	mid.add_theme_constant_override("separation", 2)
	h.add_child(mid)
	var top := HBoxContainer.new()
	top.add_theme_constant_override("separation", 5)
	mid.add_child(top)
	top.add_child(_label(game.name_of(number), 22, Color("#6a2c91")))
	var shiny_tag := _label("Shiny", 15, Color("#b8860b"))
	shiny_tag.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	top.add_child(shiny_tag)
	for ty in game.hero_types(i):
		var icon := _type_icon(ty, 22)
		icon.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		top.add_child(icon)
	var level_l := _label("", 24, INK, HORIZONTAL_ALIGNMENT_RIGHT)
	level_l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	top.add_child(level_l)
	var detail := _label("", 17, SOFT_INK)
	detail.clip_text = true  # long text must not push the panel wider
	mid.add_child(detail)

	# Moves: how many it knows (opens the full list), then the next two to learn.
	var types := game.hero_types(i)
	var colour: Color = game.type_colour(types[0]) if types.size() > 0 else Color("#8a5a2b")
	var moves := HBoxContainer.new()
	moves.add_theme_constant_override("separation", 4)
	mid.add_child(moves)
	var all_button := _move_button(moves, 0.62)
	all_button.pressed.connect(func() -> void: _open_moves(i))
	_style_button(all_button, Color("#8a5a2b"), Color("#4d3015"), 1)
	var next: Array[Button] = []
	for k in 2:
		var b := _move_button(moves, 1.0)
		b.pressed.connect(func() -> void: _on_learn(i, int(b.get_meta("move", -1))))
		next.append(b)

	var picture := _picture(72)
	h.add_child(picture)
	var stand_in := _letter_badge(game.name_of(number).left(1), colour, 62)
	picture.add_child(stand_in)
	stand_in.position = Vector2(5, 5)
	stand_in.size = Vector2(62, 62)

	return {"i": i, "number": number, "card": card, "buy": buy, "level": level_l, "detail": detail, "moves": moves,
		"all": all_button, "next": next, "picture": picture, "stand_in": stand_in, "colour": colour,
		"tag": shiny_tag}


func _move_button(parent: Control, share: float) -> Button:
	var b := Button.new()
	# Shares of the row, clipped, so long names never push the panel wider.
	b.custom_minimum_size = Vector2(30, 40)
	b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	b.size_flags_stretch_ratio = share
	b.clip_text = true
	b.add_theme_font_size_override("font_size", 13)
	b.add_theme_constant_override("line_spacing", -3)
	b.add_theme_color_override("font_disabled_color", Color(1, 1, 1, 0.95))
	b.add_theme_color_override("font_outline_color", Color(0, 0, 0, 0.75))
	parent.add_child(b)
	return b


func _picture(px: int) -> TextureRect:
	var r := TextureRect.new()
	r.custom_minimum_size = Vector2(px, px)
	r.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	r.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	r.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	r.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS  # smooth when shrunk
	r.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return r


## A creature's picture, the shiny one if asked for. Null while it downloads (website) or if there is none.
func _creature_texture(number: int, shiny: bool) -> Texture2D:
	var tex: Texture2D = Pics.get_picture(number + Pics.SHINY) if shiny else null
	return tex if tex else Pics.get_picture(number)


## A small picture of a creature. On the website it fills in when the download arrives.
func _creature_picture(number: int, px: int, shiny := false) -> TextureRect:
	var r := _picture(px)
	r.texture = _creature_texture(number, shiny)
	var key := number + (Pics.SHINY if shiny else 0)
	if Pics.get_picture(key) == null:
		if not _waiting.has(key):
			_waiting[key] = []
		_waiting[key].append(r)
	return r


## Show the hero's picture, or a coloured letter until it has downloaded (or if there is none).
func _set_row_picture(row: Dictionary) -> void:
	var tex: Texture2D = null
	if row["number"] > 0:
		tex = _creature_texture(row["number"], game.is_shiny(row["number"]))
	elif ResourceLoader.exists(TRAINER_PICTURE):
		tex = load(TRAINER_PICTURE)
	row["picture"].texture = tex
	row["stand_in"].visible = tex == null


func _type_texture(i: int) -> Texture2D:
	var path := "res://types/%s.png" % game.type_name(i).to_lower()
	return load(path) if ResourceLoader.exists(path) else null


## The owner's icon for type `i` (images/types/<name>.png), or a coloured letter if it is missing.
func _type_icon(i: int, px: int) -> Control:
	var tex := _type_texture(i)
	if tex:
		var r := _picture(px)
		r.texture = tex
		return r
	return _letter_badge(game.type_name(i).left(1), game.type_colour(i), px)


func _letter_badge(text: String, colour: Color, px: int) -> Control:
	var badge := Panel.new()
	badge.custom_minimum_size = Vector2(px, px)
	badge.add_theme_stylebox_override("panel", _box(colour, px / 2, colour.darkened(0.4), 3))
	badge.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var letter := _label(text, int(px * 0.47), Color.WHITE, HORIZONTAL_ALIGNMENT_CENTER, 4)
	letter.set_anchors_preset(Control.PRESET_FULL_RECT)
	letter.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	badge.add_child(letter)
	return badge


# ---------------------------------------------------------------- moves page

func _build_moves_page() -> Control:
	var v := VBoxContainer.new()
	var head := HBoxContainer.new()
	head.add_theme_constant_override("separation", 10)
	v.add_child(head)
	var back := Button.new()
	back.text = "Back"
	back.custom_minimum_size = Vector2(90, 44)
	back.pressed.connect(func() -> void: _show_page("heroes"))
	head.add_child(back)
	moves_title = _label("", 24, Color("#6a2c91"))
	head.add_child(moves_title)
	moves_list = _scroll_list(v)[1]
	return v


func _open_moves(i: int) -> void:
	moves_hero = i
	moves_title.text = "%s's Moves" % game.name_of(game.hero_number(i))
	for c in moves_list.get_children():
		c.queue_free()
	move_rows.clear()
	var ids := game.hero_moves(i)
	if ids.is_empty():
		moves_list.add_child(_label("%s learns no moves." % game.name_of(game.hero_number(i)), 18, SOFT_INK))
	for m in ids:
		var card := PanelContainer.new()
		card.add_theme_stylebox_override("panel", _box(ROW, 10, ROW_EDGE, 2))
		moves_list.add_child(card)
		var h := HBoxContainer.new()
		card.add_child(h)
		var v := VBoxContainer.new()
		v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		v.add_theme_constant_override("separation", -2)
		h.add_child(v)
		v.add_child(_label(game.move_name(m), 20))
		v.add_child(_label(game.move_text(m), 16, Color("#1e7e3e")))
		var b := Button.new()
		b.custom_minimum_size = Vector2(130, 44)
		b.add_theme_font_size_override("font_size", 18)
		b.pressed.connect(func() -> void: _on_learn(i, m))
		h.add_child(b)
		move_rows.append({"id": m, "button": b})
	_refresh_moves()
	_show_page("moves")


func _refresh_moves() -> void:
	for r in move_rows:
		var m: int = r["id"]
		_paint_move(r["button"], moves_hero, m, "")


## A move button: green when learned, coloured with its price when you can learn it, grey before its level.
func _paint_move(b: Button, i: int, m: int, title: String) -> void:
	var level := game.move_level(i, m)
	var state := "Level %d" % level
	if game.knows_move(i, m):
		state = "Learned"
		b.disabled = true
		b.add_theme_stylebox_override("disabled", _box(GREEN, 10, GREEN.darkened(0.45), 2, 1))
	elif game.hero_level(i) >= level:
		state = game.format_price(game.move_price(i, m))
		b.disabled = not game.can_learn(i, m)
		var col: Color = rows[i]["colour"]
		_style_button(b, col, GOLD if not b.disabled else col.darkened(0.4), 1)
	else:
		b.disabled = true
		b.add_theme_stylebox_override("disabled", _box(Color("#a08a6a"), 10, Color("#6b5a40"), 2, 1))
	b.text = state if title == "" else "%s\n%s" % [title, state]


# ---------------------------------------------------------------- gyms page

func _build_gyms_page() -> Control:
	var v := VBoxContainer.new()
	var head := HBoxContainer.new()
	v.add_child(head)
	region_prev = _arrow(head, "<", -1)
	region_label = _label("", 24, Color("#6a2c91"), HORIZONTAL_ALIGNMENT_CENTER)
	region_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	head.add_child(region_label)
	region_next = _arrow(head, ">", 1)
	bonus_box = HFlowContainer.new()
	bonus_box.add_theme_constant_override("h_separation", 8)
	bonus_box.add_theme_constant_override("v_separation", 0)
	v.add_child(bonus_box)
	gym_list = _scroll_list(v)[1]
	return v


func _arrow(parent: Control, text: String, step: int) -> Button:
	var b := Button.new()
	b.text = text
	b.custom_minimum_size = Vector2(48, 40)
	b.pressed.connect(func() -> void:
		region_shown = clampi(region_shown + step, 0, game.region_count() - 1)
		_rebuild_gyms())
	parent.add_child(b)
	return b


func _rebuild_gyms() -> void:
	for c in gym_list.get_children():
		c.queue_free()
	if _gyms_region != region_shown:
		_gyms_region = region_shown
		(gym_list.get_parent() as ScrollContainer).scroll_vertical = 0
	cards.clear()
	var r := region_shown
	var grid := _card_grid()
	for w in GYMS:
		_build_card(grid, r, w)
	gym_list.add_child(_label("Elite Four And Champion", 20, Color("#6a2c91"), HORIZONTAL_ALIGNMENT_CENTER))
	gym_list.add_child(_wrapped("One team after another. Lose, and you start again from the first, but every ribbon you have won stays.", 15))
	var go := Button.new()
	go.custom_minimum_size = Vector2(0, 48)
	go.pressed.connect(func() -> void: _on_challenge(r, GYMS))
	gym_list.add_child(go)
	cards.append({"who": -1, "button": go})
	grid = _card_grid()
	for w in range(GYMS, LEAGUE):
		_build_card(grid, r, w)
	_refresh_gyms()


func _wrapped(text: String, size_: int) -> Label:
	var l := _label(text, size_, SOFT_INK, HORIZONTAL_ALIGNMENT_CENTER)
	l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	return l


func _card_grid() -> GridContainer:
	var g := GridContainer.new()
	g.columns = 2
	g.add_theme_constant_override("h_separation", 6)
	g.add_theme_constant_override("v_separation", 6)
	gym_list.add_child(g)
	return g


## One trainer: their badge, who and where they are, what the badge does, their team, and a Battle button.
func _build_card(parent: Control, r: int, w: int) -> void:
	var card := PanelContainer.new()
	card.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var cb := _box(ROW, 10, ROW_EDGE, 2)
	cb.content_margin_left = 6
	cb.content_margin_right = 6
	card.add_theme_stylebox_override("panel", cb)
	parent.add_child(card)
	var v := VBoxContainer.new()
	v.add_theme_constant_override("separation", 2)
	card.add_child(v)
	var h := HBoxContainer.new()
	h.add_theme_constant_override("separation", 6)
	v.add_child(h)
	var kind := game.trainer_type(r, w)
	var badge := Badge.new()
	badge.custom_minimum_size = Vector2(54, 54)
	badge.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	badge.setup(game.trainer_prize(r, w), game.type_colour(kind) if kind >= 0 else GOLD, w, w == CHAMPION, _type_texture(kind) if kind >= 0 else null)
	h.add_child(badge)
	var about := VBoxContainer.new()
	about.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	about.add_theme_constant_override("separation", -3)
	h.add_child(about)
	for line in [[game.trainer_prize(r, w), 18, INK], ["%s, %s" % [game.trainer_name(r, w), game.trainer_place(r, w)], 14, SOFT_INK],
			[game.prize_text(r, w), 14, Color("#1e7e3e")]]:
		var l := _label(line[0], line[1], line[2])
		l.clip_text = true
		about.add_child(l)
	var foot := HBoxContainer.new()
	foot.add_theme_constant_override("separation", 1)
	v.add_child(foot)
	var team := HBoxContainer.new()
	team.add_theme_constant_override("separation", 0)
	team.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	foot.add_child(team)
	for n in game.trainer_team(r, w):
		team.add_child(_creature_picture(n, 27))
	var state := _label("", 14, SOFT_INK, HORIZONTAL_ALIGNMENT_RIGHT)
	state.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	foot.add_child(state)
	var b := Button.new()
	b.text = "Battle"
	b.custom_minimum_size = Vector2(84, 36)
	b.add_theme_font_size_override("font_size", 18)
	_style_button(b, Color("#d9532c"), GOLD)
	b.pressed.connect(func() -> void: _on_challenge(r, w))
	foot.add_child(b)
	cards.append({"who": w, "button": b, "state": state, "badge": badge, "box": cb})


func _refresh_gyms() -> void:
	var r := region_shown
	region_label.text = "%s  ·  Badges %d/%d" % [game.region_name(r), game.badge_count(r), GYMS]
	region_prev.disabled = r == 0
	region_next.disabled = r >= game.region_count() - 1
	var open := r <= game.region()
	for c in cards:
		var w: int = c["who"]
		var b: Button = c["button"]
		if w < 0:
			var beaten := game.has_badge(r, CHAMPION)
			b.disabled = not game.can_challenge(r, GYMS)
			if beaten:
				b.text = "%s Champion!" % game.region_name(r)
			elif not b.disabled:
				b.text = "Challenge The Elite Four"
			elif game.in_battle() and game.at_league() == r and game.badge_count(r) == GYMS:
				b.text = "Battle Going On"
			elif game.at_league() == r:
				b.text = "Needs %d More Badges" % (GYMS - game.badge_count(r))
			else:
				b.text = "Opens After Zone %d" % game.region_last_zone(r)
			_style_button(b, Color("#b8860b") if beaten else Color("#d9532c"), GOLD)
			continue
		var has := game.has_badge(r, w)
		var can := w < GYMS and game.can_challenge(r, w)
		c["badge"].set_earned(has)
		c["box"].bg_color = Color("#ffe9a8") if has else (ROW if open else Color("#dccba0"))
		b.visible = can
		c["state"].visible = not can
		c["state"].add_theme_color_override("font_color", Color("#1e7e3e") if has else SOFT_INK)
		if has:
			c["state"].text = "Earned"
		elif w >= GYMS:
			c["state"].text = ""
		elif game.highest_zone() >= game.gym_zone(r, w):
			c["state"].text = "Battle Going On"
		else:
			c["state"].text = "Zone %d" % game.gym_zone(r, w)
	# What all badges together do
	for c in bonus_box.get_children():
		c.queue_free()
	var everyone := roundf((game.badges_all() - 1.0) * 100.0)
	bonus_box.add_child(_label("Your Badges: Everyone +%s%%" % game.format_number(everyone) if everyone > 0.0 else "Win Badges To Boost Your Team", 16, Color("#1e7e3e") if everyone > 0.0 else SOFT_INK))
	for ty in game.type_count() - 1:
		var x := game.badges_type(ty)
		if x > 1.0:
			var h := HBoxContainer.new()
			h.add_theme_constant_override("separation", 2)
			h.add_child(_type_icon(ty, 20))
			h.add_child(_label("x%s" % game.format_number(x), 16, Color("#1e7e3e")))
			bonus_box.add_child(h)


# ---------------------------------------------------------------- shiny page

func _build_shiny_page() -> Control:
	var v := VBoxContainer.new()
	var head := HBoxContainer.new()
	v.add_child(head)
	var turn := func(step: int) -> void:
		shiny_region = clampi(shiny_region + step, 0, game.region_count() - 1)
		_rebuild_shiny()
	shiny_prev = _plain_button(head, "<", turn.bind(-1))
	shiny_label = _label("", 24, Color("#6a2c91"), HORIZONTAL_ALIGNMENT_CENTER)
	shiny_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	head.add_child(shiny_label)
	shiny_next = _plain_button(head, ">", turn.bind(1))
	shiny_bonus = _label("", 16, Color("#1e7e3e"), HORIZONTAL_ALIGNMENT_CENTER)
	v.add_child(shiny_bonus)
	v.add_child(_wrapped("Only a Big final evolution can be shiny. Beat a shiny one and its whole family turns shiny: twice the damage, and the whole team gets +2%. Press one to hunt it.", 15))
	var list: VBoxContainer = _scroll_list(v)[1]
	shiny_grid = GridContainer.new()
	shiny_grid.columns = 4
	shiny_grid.add_theme_constant_override("h_separation", 6)
	shiny_grid.add_theme_constant_override("v_separation", 6)
	list.add_child(shiny_grid)
	return v


func _plain_button(parent: Control, text: String, pressed: Callable) -> Button:
	var b := Button.new()
	b.text = text
	b.custom_minimum_size = Vector2(48, 40)
	b.pressed.connect(pressed)
	parent.add_child(b)
	return b


## One cell per evolution family, shown as its final evolution, which is the one to hunt.
func _rebuild_shiny() -> void:
	for c in shiny_grid.get_children():
		c.queue_free()
	shiny_cells.clear()
	(shiny_grid.get_parent().get_parent() as ScrollContainer).scroll_vertical = 0
	for first in game.shiny_families(shiny_region):
		var cell := Button.new()
		cell.custom_minimum_size = Vector2(60, 118)
		cell.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		cell.clip_contents = true
		cell.pressed.connect(func() -> void: _on_hunt(first))
		shiny_grid.add_child(cell)
		var v := VBoxContainer.new()
		v.set_anchors_preset(Control.PRESET_FULL_RECT)
		v.alignment = BoxContainer.ALIGNMENT_CENTER
		v.add_theme_constant_override("separation", -2)
		v.mouse_filter = Control.MOUSE_FILTER_IGNORE
		cell.add_child(v)
		var pic := _creature_picture(first, 66, game.is_shiny(first))
		v.add_child(pic)
		var title := _label(game.name_of(first), 14, INK, HORIZONTAL_ALIGNMENT_CENTER)
		title.clip_text = true
		v.add_child(title)
		var state := _label("", 14, SOFT_INK, HORIZONTAL_ALIGNMENT_CENTER)
		v.add_child(state)
		shiny_cells.append({"number": first, "cell": cell, "picture": pic, "title": title, "state": state, "now": ""})
	_refresh_shiny()


func _refresh_shiny() -> void:
	var r := shiny_region
	shiny_label.text = "%s  ·  Shiny %d/%d" % [game.region_name(r), game.shiny_count(r), shiny_cells.size()]
	shiny_prev.disabled = r == 0
	shiny_next.disabled = r >= game.region_count() - 1
	var n := game.shiny_count(-1)
	shiny_bonus.text = "Your %d Shin%s: Whole Team +%s%%" % [n, "y" if n == 1 else "ies", game.format_number(roundf(game.shiny_boost()))] if n > 0 \
		else "1 In %s Big Final Evolutions Is Shiny" % game.format_number(game.shiny_odds())
	for c in shiny_cells:
		var first: int = c["number"]
		var zone := game.hunt_zone(first)
		var now := "Hunt"
		if game.is_shiny(first):
			now = "Shiny"
		elif game.highest_zone() < zone:
			now = "Zone %d" % zone
		elif not game.in_battle() and not game.auto_advance() and game.zone() == zone:
			now = "Hunting..."
		if c["now"] == now:
			continue
		c["now"] = now
		c["state"].text = now
		c["state"].add_theme_color_override("font_color", Color("#b8860b") if now == "Shiny" else (Color("#1e7e3e") if now.begins_with("Hunt") else SOFT_INK))
		var met := game.highest_zone() >= zone
		c["picture"].modulate = Color.WHITE if met else Color(0, 0, 0, 0.45)
		c["title"].text = game.name_of(first) if met else "?"
		c["cell"].disabled = not met or now == "Shiny"
		var look := _box(Color("#fff0b0") if now == "Shiny" else (ROW if met else Color("#dccba0")), 10, GOLD if now == "Shiny" else (GREEN if now == "Hunting..." else ROW_EDGE), 3 if now in ["Shiny", "Hunting..."] else 2, 2)
		for style in ["normal", "hover", "pressed", "disabled"]:
			c["cell"].add_theme_stylebox_override(style, look)


func _on_hunt(first: int) -> void:
	if game.in_battle():
		_toast("Finish the battle first.")
		return
	game.hunt(first)
	_handle_events()
	_refresh_strip()
	_refresh_shiny()
	_toast("Hunting for a shiny Big %s. Auto is off, so you stay here." % game.name_of(first), 3.0)


# ---------------------------------------------------------------- type skills

## One button per type. "?" until you have a hero of the type; then press it to boost all heroes of
## the type for a while. Shows seconds left while running, and the wait while recharging.
func _build_skills() -> void:
	skills = GridContainer.new()
	skills.add_theme_constant_override("h_separation", 6)
	skills.add_theme_constant_override("v_separation", 4)
	skills.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	skills.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	layout.add_child(skills)
	for ty in game.type_count():
		var b := Button.new()
		b.pressed.connect(func() -> void: _on_skill(ty))
		skills.add_child(b)
		var icon := _type_icon(ty, 0)
		icon.set_anchors_preset(Control.PRESET_FULL_RECT)
		icon.offset_left = 4
		icon.offset_top = 4
		icon.offset_right = -4
		icon.offset_bottom = -4
		b.add_child(icon)
		var time := _label("", 15, Color.WHITE, HORIZONTAL_ALIGNMENT_CENTER, 6)
		time.set_anchors_preset(Control.PRESET_FULL_RECT)
		time.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
		b.add_child(time)
		skill_slots.append({"button": b, "icon": icon, "time": time, "state": ""})


func _refresh_skills() -> void:
	for ty in skill_slots.size():
		var s := skill_slots[ty]
		var left_s := game.skill_time_left(ty)
		var wait := game.skill_wait(ty)
		var state := "locked"
		if game.skill_unlocked(ty):
			state = "on" if left_s > 0.0 else ("wait" if wait > 0.0 else "ready")
		var time: Label = s["time"]
		match state:
			"locked": time.text = "?"
			"on": time.text = str(ceili(left_s))
			"wait": time.text = _clock(wait)
			"ready": time.text = ""
		if s["state"] == state:
			continue
		s["state"] = state
		var icon: Control = s["icon"]
		icon.visible = state != "locked"
		icon.modulate = Color(0.45, 0.45, 0.45) if state == "wait" else Color.WHITE
		time.add_theme_font_size_override("font_size", 24 if state in ["locked", "on"] else 15)
		time.add_theme_color_override("font_color", Color(1, 1, 1, 0.3) if state == "locked" else Color.WHITE)
		var edge: Color = {"locked": Color("#6b4a2b"), "on": GREEN, "wait": Color("#6b4a2b"), "ready": GOLD}[state]
		for style in ["normal", "hover", "pressed"]:
			(s["button"] as Button).add_theme_stylebox_override(style, _box(Color("#3d2a1a"), 10, edge, 4 if state == "on" else 2, 2))
		var type_name := game.type_name(ty)
		(s["button"] as Button).tooltip_text = _skill_help(ty) if state == "locked" else \
			"%s Boost: %s" % [type_name, _skill_effect(ty)]


func _skill_effect(ty: int) -> String:
	var who := "all your heroes" if ty == STELLAR else "%s heroes" % game.type_name(ty)
	return "%s hit twice as hard for %d seconds." % [who, int(game.skill_duration())]


func _skill_help(ty: int) -> String:
	return "This unlocks with the last region." if ty == STELLAR else "Get a %s hero to unlock this skill." % game.type_name(ty)


## 4:05 or 38
func _clock(seconds: float) -> String:
	var s := ceili(seconds)
	return "%d:%02d" % [s / 60, s % 60] if s >= 60 else str(s)


func _build_stage() -> void:
	stage = Control.new()
	stage.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	stage.size_flags_vertical = Control.SIZE_EXPAND_FILL
	stage.clip_contents = true
	stage.mouse_filter = Control.MOUSE_FILTER_IGNORE
	layout.add_child(stage)

	scenery = preload("res://scripts/scenery.gd").new()
	scenery.set_anchors_preset(Control.PRESET_FULL_RECT)
	stage.add_child(scenery)

	creature = preload("res://scripts/creature.gd").new()
	creature.anchor_left = 0.22
	creature.anchor_right = 0.78
	creature.anchor_top = 0.24
	creature.anchor_bottom = 0.74
	stage.add_child(creature)

	var top := VBoxContainer.new()
	top.set_anchors_preset(Control.PRESET_TOP_WIDE)
	top.offset_top = 6
	top.mouse_filter = Control.MOUSE_FILTER_IGNORE
	top.add_theme_constant_override("separation", 2)
	stage.add_child(top)
	var strip_box := PanelContainer.new()
	strip_box.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	strip_box.add_theme_stylebox_override("panel", _box(Color("#5a3a1e"), 14, FRAME_EDGE, 3))
	top.add_child(strip_box)
	strip = HBoxContainer.new()
	strip.alignment = BoxContainer.ALIGNMENT_CENTER
	strip.add_theme_constant_override("separation", 6)
	strip_box.add_child(strip)
	place_label = _label("", 30, Color.WHITE, HORIZONTAL_ALIGNMENT_CENTER, 6)
	top.add_child(place_label)

	var bottom := VBoxContainer.new()
	bottom.anchor_left = 0.12
	bottom.anchor_right = 0.88
	bottom.anchor_top = 1.0
	bottom.anchor_bottom = 1.0
	bottom.offset_top = -200
	bottom.offset_bottom = -10
	bottom.alignment = BoxContainer.ALIGNMENT_END
	bottom.mouse_filter = Control.MOUSE_FILTER_IGNORE
	bottom.add_theme_constant_override("separation", 2)
	stage.add_child(bottom)
	name_label = _label("", 28, Color.WHITE, HORIZONTAL_ALIGNMENT_CENTER, 6)
	bottom.add_child(name_label)
	chips = HBoxContainer.new()
	chips.alignment = BoxContainer.ALIGNMENT_CENTER
	chips.mouse_filter = Control.MOUSE_FILTER_IGNORE
	bottom.add_child(chips)
	hp_label = _label("", 26, Color("#ff4d4d"), HORIZONTAL_ALIGNMENT_CENTER, 6)
	bottom.add_child(hp_label)
	hp_bar = _bar(Color("#e03a3a"), 22)
	bottom.add_child(hp_bar)
	timer_bar = _bar(Color("#ffb020"), 10)
	bottom.add_child(timer_bar)
	progress_label = _label("", 18, Color(1, 1, 1, 0.85), HORIZONTAL_ALIGNMENT_CENTER, 4)
	bottom.add_child(progress_label)

	auto_button = Button.new()
	auto_button.toggle_mode = true
	auto_button.custom_minimum_size = Vector2(120, 50)
	auto_button.anchor_left = 1.0
	auto_button.anchor_right = 1.0
	auto_button.offset_left = -132
	auto_button.offset_right = -12
	auto_button.offset_top = 130
	auto_button.offset_bottom = 180
	auto_button.toggled.connect(func(on: bool) -> void:
		game.set_auto_advance(on)
		_refresh_auto())
	stage.add_child(auto_button)
	leave_button = Button.new()
	leave_button.text = "Leave"
	leave_button.anchor_left = 1.0
	leave_button.anchor_right = 1.0
	leave_button.offset_left = -132
	leave_button.offset_right = -12
	leave_button.offset_top = 130
	leave_button.offset_bottom = 180
	leave_button.visible = false
	leave_button.pressed.connect(func() -> void:
		game.leave_battle()
		_handle_events())
	stage.add_child(leave_button)

	best_button = Button.new()
	best_button.text = "Best Zone"
	best_button.offset_left = 12
	best_button.offset_right = 132
	best_button.offset_top = 130
	best_button.offset_bottom = 180
	best_button.add_theme_font_size_override("font_size", 20)
	_style_button(best_button, Color("#e8a317"), Color("#7a4d0a"))
	best_button.pressed.connect(func() -> void:
		game.set_auto_advance(true)
		_on_zone(game.highest_zone()))
	stage.add_child(best_button)

	# Optional: images/trainers/brock.png shows Brock while his battle is about to start.
	trainer_picture = _picture(0)
	trainer_picture.anchor_left = 0.25
	trainer_picture.anchor_right = 0.75
	trainer_picture.anchor_top = 0.24
	trainer_picture.anchor_bottom = 0.74
	trainer_picture.visible = false
	stage.add_child(trainer_picture)

	fx_layer = Control.new()
	fx_layer.set_anchors_preset(Control.PRESET_FULL_RECT)
	fx_layer.mouse_filter = Control.MOUSE_FILTER_IGNORE
	stage.add_child(fx_layer)

	toast_panel = PanelContainer.new()
	toast_panel.add_theme_stylebox_override("panel", _box(Color(0.08, 0.05, 0.03, 0.92), 12, FRAME_EDGE, 2))
	toast_panel.anchor_left = 0.08
	toast_panel.anchor_right = 0.92
	toast_panel.offset_top = 190  # below the Auto button
	toast_panel.offset_bottom = 190
	toast_panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	toast_panel.visible = false
	stage.add_child(toast_panel)
	toast_label = _label("", 22, Color.WHITE, HORIZONTAL_ALIGNMENT_CENTER)
	toast_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	toast_panel.add_child(toast_label)


func _bar(col: Color, h: int) -> ProgressBar:
	var b := ProgressBar.new()
	b.show_percentage = false
	b.custom_minimum_size = Vector2(0, h)
	b.max_value = 1.0
	b.step = 0.0
	b.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var back := _box(Color(0, 0, 0, 0.55), h / 2, Color("#1a1a1a"), 2)
	back.content_margin_top = 0
	back.content_margin_bottom = 0
	b.add_theme_stylebox_override("background", back)
	var fill := _box(col, h / 2)
	fill.content_margin_top = 0
	fill.content_margin_bottom = 0
	b.add_theme_stylebox_override("fill", fill)
	return b


# ---------------------------------------------------------------- input

func _on_buy(i: int, card: Control) -> void:
	if game.buy(i, QTYS[qty_index]):
		card.modulate = Color(1.2, 1.2, 1.0)
		create_tween().tween_property(card, "modulate", Color.WHITE, 0.3)
		_handle_events()
		_refresh_rows()


func _on_skill(ty: int) -> void:
	var type_name := game.type_name(ty)
	if game.use_skill(ty):
		_toast("%s boost! %s" % [type_name, _capital(_skill_effect(ty))])
	elif not game.skill_unlocked(ty):
		_toast(_skill_help(ty))
	elif game.skill_time_left(ty) > 0.0:
		_toast("%s boost is running." % type_name)
	else:
		_toast("%s is ready again in %s." % [type_name, _clock(game.skill_wait(ty))])
	_refresh_skills()
	_refresh_rows()


func _capital(s: String) -> String:
	return s.left(1).to_upper() + s.substr(1)


func _on_learn(i: int, m: int) -> void:
	if game.learn(i, m):
		_toast("%s learned %s! %s." % [game.name_of(game.hero_number(i)), game.move_name(m), game.move_text(m)])
		_refresh_rows()
		_refresh_moves()


func _on_challenge(r: int, w: int) -> void:
	if game.challenge(r, w):
		_handle_events()


func _on_zone(z: int) -> void:
	game.go_zone(z)
	_handle_events()
	_refresh_strip()


# ---------------------------------------------------------------- loop

func _process(delta: float) -> void:
	# A hidden browser tab or a sleeping phone stops the game: make up for the time it missed.
	var now := Time.get_unix_time_from_system()
	if now - _clock_at > 5.0:
		_time_away(now - _clock_at)
	_clock_at = now
	game.tick(delta)
	_handle_events()
	_update_hud(delta)
	_row_timer += delta
	if _row_timer > 0.25:
		_row_timer = 0.0
		match page:
			"heroes": _refresh_rows()
			"moves": _refresh_moves()
			"shiny": _refresh_shiny()
		_count_gyms()
	_save_timer += delta
	if _save_timer > 10.0:
		_save_timer = 0.0
		_save()


## A hit landed (once a second): pop up its damage and make the creature flinch.
func _show_hit(damage: float) -> void:
	var at := creature.position + creature.size * Vector2(randf_range(0.35, 0.65), randf_range(0.35, 0.6))
	_float_text(game.format_number(damage), at, Color.WHITE, 30)
	_spark(at)
	creature.hit()


func _show_new_shiny(name_: String) -> void:
	_toast("You found a shiny %s! Its whole family is shiny now.\nTwice The Damage, Whole Team +2%%" % name_, 6.0)
	for row in rows:
		_set_row_picture(row)
	if page == "shiny":
		_rebuild_shiny()
	_refresh_rows()


## Keep the number on the Gyms tab right.
func _count_gyms() -> void:
	var r := game.region()
	var n := int(game.can_challenge(r, GYMS))
	for w in GYMS:
		n += int(game.can_challenge(r, w))
	if n != _gyms_ready:
		_gyms_ready = n
		_refresh_tabs()
		if page == "gyms":
			_refresh_gyms()


func _names(items: PackedStringArray) -> String:
	if items.size() < 2:
		return "".join(items)
	return "%s And %s" % [", ".join(items.slice(0, -1)), items[-1]]


func _handle_events() -> void:
	var news := ""
	var hold := 4.0
	var new_skills := PackedStringArray()
	for e in game.take_events():
		match String(e["kind"]):
			"spawned":
				_refresh_monster()
				hp_bar.value = game.monster_hp() / maxf(1.0, game.monster_max_hp())  # overkill may have hurt it already
				if game.zone() != _strip_zone or game.in_battle() or leave_button.visible:
					_refresh_strip()
			"hit":
				_show_hit(float(e["damage"]))
			"killed":
				creature.defeat()
				_coins(float(e["gold"]), bool(e["boss"]))
				if int(e["count"]) > 1:
					_float_text("Overkill x%d" % int(e["count"]), creature.position + creature.size * Vector2(0.86, 0.42), Color("#ff8a5c"), 24)
			"shiny_appeared":
				news = "A shiny %s appeared!" % game.name_of(int(e["number"]))
				hold = 3.0
			"shiny_beaten":
				var name_ := game.name_of(int(e["number"]))
				if bool(e["first"]):
					_show_new_shiny(name_)
				else:
					_toast("Another shiny %s! It dropped 100 times the gold." % name_, 4.0)
			"zone_opened":
				_refresh_strip()
				if page == "gyms":
					_refresh_gyms()
			"gym_opened":
				news = "%s's gym is open! Look under Gyms." % game.trainer_name(e["region"], e["who"])
			"league_reached":
				var left_n := GYMS - game.badge_count(e["region"])
				news = "The Elite Four of %s %s! Look under Gyms." % [game.region_name(e["region"]),
					"is waiting" if left_n == 0 else "is waiting, but you need %d more badge%s" % [left_n, "" if left_n == 1 else "s"]]
				_refresh_strip()
			"battle_started":
				news = "%s wants to battle!" % game.trainer_name(e["region"], e["who"])
				hold = 2.5
			"battle_won":
				if bool(e["first"]):
					news = "You beat %s and won the %s!\n%s" % [game.trainer_name(e["region"], e["who"]),
						game.trainer_prize(e["region"], e["who"]), game.prize_text(e["region"], e["who"])]
					hold = 5.0
				if page == "gyms":
					_refresh_gyms()
			"battle_lost":
				_toast("%s won this time. Get stronger, then try again." % game.trainer_name(e["region"], e["who"]), 4.0)
				if page == "gyms":
					_refresh_gyms()
			"region_opened":
				var fresh := PackedStringArray()
				for ty in game.type_count():
					if game.type_visible(ty) and not skill_slots[ty]["button"].visible:
						fresh.append(game.type_name(ty))
				news = "You are the Champion of %s! Welcome to %s." % [game.region_name(int(e["region"]) - 1), game.region_name(e["region"])]
				if fresh.size() > 0:
					news += "\nNew Type%s: %s" % ["s" if fresh.size() > 1 else "", _names(fresh)]
				hold = 8.0
				_fit_skills()
				_refresh_strip()
				if page == "gyms":
					region_shown = game.region()
					_rebuild_gyms()
			"hero_joined":
				news = "%s joined you!" % game.name_of(int(e["number"]))
			"hero_evolved":
				news = "%s evolved into %s!" % [game.name_of(int(e["from"])), game.name_of(int(e["number"]))]
				_evolved = true
			"skill_unlocked":
				new_skills.append(game.type_name(int(e["type"])))
			"boss_failed":
				if bool(e["auto_was_on"]):
					_toast("Out of time! Auto is off. Get stronger, then try again.")
				else:
					_toast("Out of time! The Big one is back at full health.")
				_refresh_auto()
				_refresh_strip()
			"doubled":
				_toast("%s now hits twice as hard!" % game.name_of(int(e["number"])))
	if news != "":
		if new_skills.size() > 0:
			news += "\nNew Skill%s: %s" % ["s" if new_skills.size() > 1 else "", _names(new_skills)]
		_toast(news, hold)
	if rows.size() != game.hero_count() or _evolved:
		_evolved = false
		_update_rows()


func _update_hud(delta: float) -> void:
	gold_label.text = game.format_number(game.gold())
	dps_label.text = "%s DPS" % game.format_number(game.dps())
	best_label.text = "Best Zone %d" % game.highest_zone()
	_refresh_skills()
	var hp := game.monster_hp()
	var mx := game.monster_max_hp()
	# The number drops at once; the bar slides down to it quickly so each hit is easy to see.
	var target := clampf(hp / mx, 0.0, 1.0) if mx > 0.0 else 0.0
	hp_bar.value = lerpf(hp_bar.value, target, 1.0 - exp(-18.0 * delta))
	hp_label.text = "%s HP" % game.format_number(ceilf(hp))
	var z := game.zone()
	if game.monster_is_boss():
		var left_s := game.boss_time_left()
		timer_bar.visible = not game.monster_is_shiny()
		timer_bar.value = left_s / game.boss_time_total()
		progress_label.text = "Starts In %d" % ceili(game.battle_intro()) if game.battle_intro() > 0.0 else "%d Seconds Left" % ceili(left_s)
		if game.monster_is_shiny():
			progress_label.text = "No Time Limit"
		trainer_picture.visible = game.in_battle() and trainer_picture.texture != null and game.battle_intro() > 0.0
		creature.visible = not trainer_picture.visible
	else:
		trainer_picture.visible = false
		creature.visible = true
		timer_bar.visible = false
		if z == game.highest_zone():
			progress_label.text = "%d Of %d Defeated" % [game.kills(), game.kills_needed()]
		else:
			progress_label.text = "Farming"


func _refresh_monster() -> void:
	var types := game.monster_types()
	var main := game.type_colour(types[0])
	var second := game.type_colour(types[1]) if types.size() > 1 else main
	var dex := game.monster_dex_number()
	var shiny := game.monster_is_shiny()
	var pic := _creature_texture(dex, shiny)
	creature.set_creature(main, second, types.size() > 1, game.monster_stage(), game.monster_family(), game.monster_is_boss(), pic)
	creature.shiny = shiny
	_set_filter(pic)
	# Website: fetch the next creature's picture while this one is on screen.
	Pics.prefetch(dex % 1025 + 1)
	scenery.set_tint(main)
	var fighting := game.in_battle()
	place_label.text = PLACES[types[0]]
	if fighting:
		var w := game.battle_who()
		place_label.text = game.trainer_place(game.battle_region(), w) + (" Gym" if w < GYMS and game.battle_region() != 6 else "")
	name_label.text = game.monster_name()
	name_label.add_theme_color_override("font_color", GOLD if shiny else Color.WHITE)
	auto_button.visible = not fighting
	leave_button.visible = fighting
	best_button.visible = not fighting and game.zone() < game.highest_zone() - 1
	for c in chips.get_children():
		c.queue_free()
	for t in types:
		var chip := PanelContainer.new()
		var sb := _box(game.type_colour(t), 14, game.type_colour(t).darkened(0.4), 2)
		sb.content_margin_left = 3
		sb.content_margin_top = 2
		sb.content_margin_bottom = 2
		chip.add_theme_stylebox_override("panel", sb)
		chip.mouse_filter = Control.MOUSE_FILTER_IGNORE
		var ch := HBoxContainer.new()
		ch.add_theme_constant_override("separation", 5)
		ch.mouse_filter = Control.MOUSE_FILTER_IGNORE
		chip.add_child(ch)
		ch.add_child(_type_icon(t, 24))
		ch.add_child(_label(game.type_name(t), 16, Color.WHITE, HORIZONTAL_ALIGNMENT_CENTER, 3))
		chips.add_child(chip)
	_refresh_rows()


func _set_filter(pic: Texture2D) -> void:
	creature.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST if pic and pic.get_width() <= 160 else CanvasItem.TEXTURE_FILTER_LINEAR


## A downloaded picture arrived (website). `key` is a Pokédex number, plus Pics.SHINY for a shiny one, or 0
## when a list of pictures has loaded. Swap it in wherever it belongs.
func _on_picture_ready(key: int) -> void:
	var dex := key % Pics.SHINY
	for row in rows:
		if key == 0 or row["number"] == dex:
			_set_row_picture(row)
	for k in ([key] if key != 0 else _waiting.keys()):
		var tex := Pics.get_picture(k) if _waiting.has(k) else null
		if tex:
			for r in _waiting[k]:
				if is_instance_valid(r):
					r.texture = tex
			_waiting.erase(k)
	var current := game.monster_dex_number()
	if key != 0 and dex != current:
		return
	var pic := _creature_texture(current, game.monster_is_shiny())
	if pic:
		creature.set_picture(pic)
		_set_filter(pic)


func _refresh_strip() -> void:
	for c in strip.get_children():
		c.queue_free()
	var z := game.zone()
	_strip_zone = z
	if game.in_battle():
		_team_strip()
		return
	var hz := game.highest_zone()
	var first := maxi(1, z - 2)
	var prev := Button.new()
	prev.text = "<"
	prev.custom_minimum_size = Vector2(48, 58)
	prev.disabled = z <= 1
	_style_button(prev, Color("#e8a317"), Color("#7a4d0a"))
	prev.pressed.connect(func() -> void: _on_zone(z - 1))
	strip.add_child(prev)
	for n in range(first, first + 5):
		var b := Button.new()
		b.text = str(n)
		var boss := game.is_boss_zone(n)
		if boss:
			b.tooltip_text = "Big creature: beat it within the time limit"
		b.custom_minimum_size = Vector2(70, 58)
		b.add_theme_font_size_override("font_size", 20)
		var col := game.type_colour(game.zone_main_type(n)).darkened(0.25)
		# Big-creature zones get a red edge; the current zone a gold one.
		var edge := GOLD if n == z else (Color("#e53935") if boss else col.darkened(0.45))
		if n == z:
			_style_button(b, col.lightened(0.25), edge)
			b.add_theme_stylebox_override("normal", _box(col.lightened(0.25), 10, edge, 4))
		elif n > hz:
			b.disabled = true
			b.add_theme_stylebox_override("disabled", _box(Color(col.darkened(0.5), 0.8), 10, Color("#e53935", 0.6) if boss else Color("#3a2a1a"), 3 if boss else 2))
		else:
			_style_button(b, col, edge)
		b.pressed.connect(func() -> void: _on_zone(n))
		strip.add_child(b)
	var next := Button.new()
	next.text = ">"
	next.custom_minimum_size = Vector2(48, 58)
	next.disabled = z >= hz
	_style_button(next, Color("#e8a317"), Color("#7a4d0a"))
	next.pressed.connect(func() -> void: _on_zone(z + 1))
	strip.add_child(next)
	_refresh_auto()


## During a trainer battle: their whole team, with the beaten ones faded and the current one in gold.
func _team_strip() -> void:
	var r := game.battle_region()
	var w := game.battle_who()
	var now := game.battle_beaten()
	var file := "res://trainers/%s.png" % Badge.file_key(game.trainer_name(r, w))
	trainer_picture.texture = load(file) if ResourceLoader.exists(file) else null
	var team := game.trainer_team(r, w)
	for k in team.size():
		var slot := PanelContainer.new()
		slot.add_theme_stylebox_override("panel", _box(Color("#2a1c12"), 10, GOLD if k == now else Color("#1a110b"), 3 if k == now else 2, 4))
		var pic := _creature_picture(team[k], 46)
		pic.modulate = Color(0.35, 0.35, 0.35, 0.6) if k < now else Color.WHITE
		slot.add_child(pic)
		strip.add_child(slot)


func _refresh_auto() -> void:
	var on := game.auto_advance()
	auto_button.set_pressed_no_signal(on)
	var col := GREEN if on else Color("#8a5a2b")
	for s in ["normal", "pressed", "hover"]:
		auto_button.add_theme_stylebox_override(s, _box(col if s != "hover" else col.lightened(0.1), 12, col.darkened(0.45), 3))
	auto_button.text = "Auto On" if on else "Auto Off"


func _refresh_rows() -> void:
	if rows.is_empty():
		return
	for i in qty_buttons.size():
		var sel := i == qty_index
		_style_button(qty_buttons[i], Color("#c07a2c") if sel else Color("#6b4a2b"), Color("#3a2410"))
	var q: int = QTYS[qty_index]
	var gold := game.gold()
	var view := hero_scroll.get_global_rect().grow(120.0)
	for r in rows:
		var card: Control = r["card"]
		if card.size.y > 0.0 and not view.intersects(card.get_global_rect()):
			continue  # out of sight: there can be hundreds
		if r["picture"].texture == null:
			_set_row_picture(r)
		r["tag"].visible = game.is_shiny(r["number"])
		var i: int = r["i"]
		var lvl := game.hero_level(i)
		var buy: Button = r["buy"]
		var eff := game.hero_effectiveness(i)
		r["level"].text = "Lvl %d" % lvl
		var does := "+%s/Lvl" % game.format_number(game.hero_next_level_gain(i) * eff) if lvl == 0 else \
			"%s DPS" % game.format_number(game.hero_dps(i) * eff)
		if r["number"] == 0:
			does = "Whole Team +1%/Lvl" if lvl == 0 else "Whole Team +%s%%  ·  %s" % [game.format_number(roundf(game.trainer_boost())), does]
		r["detail"].text = does
		var n := game.hero_levels_for(i, q)
		var price := game.hero_price(i, q)
		buy.text = "%s\n%s" % [("HIRE" if lvl == 0 else "LVL UP") + ("" if n == 1 else " x%d" % n), game.format_price(price)]
		buy.disabled = price > gold
		var ids := game.hero_moves(i)
		r["moves"].visible = lvl >= 1 and ids.size() > 0
		if not r["moves"].visible:
			continue
		var known := 0
		var next_ids := PackedInt32Array()
		for m in ids:
			if game.knows_move(i, m):
				known += 1
			elif next_ids.size() < 2:
				next_ids.append(m)
		r["all"].text = "Moves\n%d/%d" % [known, ids.size()]
		for k in 2:
			var b: Button = r["next"][k]
			b.visible = k < next_ids.size()
			if b.visible:
				var m := next_ids[k]
				b.set_meta("move", m)
				b.tooltip_text = "%s: %s" % [game.move_name(m), game.move_text(m)]
				_paint_move(b, i, m, game.move_name(m))


# ---------------------------------------------------------------- effects

func _float_text(text: String, at: Vector2, col: Color, size_: int) -> void:
	var l := _label(text, size_, col, HORIZONTAL_ALIGNMENT_CENTER, 6)
	l.position = at - Vector2(80, 20)
	l.size = Vector2(160, 40)
	fx_layer.add_child(l)
	var tw := create_tween().set_parallel()
	tw.tween_property(l, "position:y", l.position.y - 90, 0.7).set_trans(Tween.TRANS_QUAD).set_ease(Tween.EASE_OUT)
	tw.tween_property(l, "modulate:a", 0.0, 0.7).set_delay(0.2)
	tw.chain().tween_callback(l.queue_free)


func _spark(at: Vector2) -> void:
	for i in 6:
		var p := ColorRect.new()
		p.color = Color("#fff3b0")
		p.size = Vector2(8, 8)
		p.position = at
		p.mouse_filter = Control.MOUSE_FILTER_IGNORE
		fx_layer.add_child(p)
		var dir := Vector2.from_angle(randf() * TAU) * randf_range(30, 70)
		var tw := create_tween().set_parallel()
		tw.tween_property(p, "position", at + dir, 0.25)
		tw.tween_property(p, "modulate:a", 0.0, 0.25)
		tw.chain().tween_callback(p.queue_free)


func _coins(gold: float, big: bool) -> void:
	var from := creature.position + creature.size * Vector2(0.5, 0.75)
	var to := gold_label.global_position - fx_layer.global_position + Vector2(20, 20)
	var n := 10 if big else 5
	for i in n:
		var c := Panel.new()
		c.size = Vector2(26, 26)
		c.add_theme_stylebox_override("panel", _box(GOLD, 13, Color("#b8860b"), 3))
		c.position = from
		c.mouse_filter = Control.MOUSE_FILTER_IGNORE
		fx_layer.add_child(c)
		var hop := from + Vector2(randf_range(-120, 120), randf_range(-90, -20))
		var tw := create_tween()
		tw.tween_property(c, "position", hop, 0.25).set_trans(Tween.TRANS_QUAD).set_ease(Tween.EASE_OUT)
		tw.tween_interval(0.1 + i * 0.03)
		tw.tween_property(c, "position", to, 0.45).set_trans(Tween.TRANS_QUAD).set_ease(Tween.EASE_IN)
		tw.tween_callback(c.queue_free)
	_float_text("+" + game.format_number(gold), from + Vector2(0, -40), GOLD, 28)


func _toast(text: String, seconds := 2.4) -> void:
	toast_label.text = text
	toast_panel.offset_bottom = toast_panel.offset_top  # shrink back after a longer message
	toast_panel.visible = true
	toast_panel.modulate.a = 1.0
	if _toast_tween:
		_toast_tween.kill()
	_toast_tween = create_tween()
	var tw := _toast_tween
	tw.tween_interval(seconds)
	tw.tween_property(toast_panel, "modulate:a", 0.0, 0.3)
	tw.tween_callback(func() -> void: toast_panel.visible = false)


# ---------------------------------------------------------------- saving

func _save() -> void:
	var f := FileAccess.open(SAVE_PATH, FileAccess.WRITE)
	if f == null:
		return
	f.store_string(JSON.stringify({"game": game.save_json(), "saved_at": Time.get_unix_time_from_system()}))


func _load() -> void:
	var path := SAVE_PATH
	if not FileAccess.file_exists(path):
		path = OS.get_user_data_dir().get_base_dir().path_join(OLD_GAME_NAME).path_join("save.json")
		if not FileAccess.file_exists(path):
			return
	var data = JSON.parse_string(FileAccess.get_file_as_string(path))
	if typeof(data) != TYPE_DICTIONARY or not data.has("game"):
		return
	if not game.load_json(String(data["game"])):
		return
	_time_away(Time.get_unix_time_from_system() - float(data.get("saved_at", 0.0)))
	if game.take_refunded():
		_toast("Big update! Heroes now learn real moves, and there are gyms to beat. You keep your zone and your team, and your levels are back as gold to spend again.", 12.0)


func _time_away(seconds: float) -> void:
	var got := game.come_back(seconds)
	var shiny := int(got["shiny"])
	if shiny > 0:
		_show_new_shiny(game.name_of(shiny))
	elif seconds >= 60.0 and float(got["gold"]) > 0.0:
		_toast("Welcome back! You earned %s gold while away." % game.format_number(got["gold"]))


func _notification(what: int) -> void:
	match what:
		NOTIFICATION_APPLICATION_PAUSED, NOTIFICATION_APPLICATION_FOCUS_OUT, NOTIFICATION_WM_CLOSE_REQUEST:
			if is_node_ready():
				_save()
