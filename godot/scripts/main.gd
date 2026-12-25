extends Control
## The game screen, laid out like Clicker Heroes: gold and the types list on the left, a skills
## column in the middle, the creature on the right. On tall screens (phones held upright) the
## creature goes on top and the list below. Game rules live in the Rust IncrementalGame node.

const SAVE_PATH := "user://save.json"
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
	"Hushwood", "Wyrm Peak"]

@onready var game: IncrementalGame = $Game

var qty_index := 0
var _save_timer := 0.0
var _row_timer := 0.0
var _paused_at := 0.0
var _strip_zone := 0  # zone the strip was last drawn for

var layout: BoxContainer
var left: VBoxContainer
var skills: VBoxContainer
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
var rows: Array = []  # one Dictionary of controls per type


func _ready() -> void:
	theme = _make_theme()
	_build()
	Pics.setup(self, _on_picture_ready)
	_load()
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
## Tall screens: creature on top, list below, skills hidden.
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
		layout.move_child(left, 1)
		stage.size_flags_stretch_ratio = 1.0
		left.size_flags_stretch_ratio = 1.1
	skills.visible = wide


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
	var tab := Button.new()
	tab.text = "Types"
	tab.custom_minimum_size = Vector2(120, 46)
	tab.toggle_mode = true
	tab.button_pressed = true
	_style_button(tab, Color("#c07a2c"), Color("#5c3612"))
	tabs.add_child(tab)
	var spacer := Control.new()
	spacer.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	tabs.add_child(spacer)
	for i in QTYS.size():
		var b := Button.new()
		b.text = QTY_LABELS[i]
		b.custom_minimum_size = Vector2(64, 46)
		b.add_theme_font_size_override("font_size", 18)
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
	sv.add_child(_label("Each level makes every type dearer. Choose where they go.", 15, SOFT_INK))
	(sv.get_child(-1) as Label).autowrap_mode = TextServer.AUTOWRAP_WORD_SMART

	var scroll := ScrollContainer.new()
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	sv.add_child(scroll)
	var list := VBoxContainer.new()
	list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	list.add_theme_constant_override("separation", 6)
	scroll.add_child(list)
	for i in game.type_count():
		rows.append(_build_row(list, i))


func _build_row(parent: Control, i: int) -> Dictionary:
	var card := PanelContainer.new()
	var cb := _box(ROW, 10, ROW_EDGE, 2)
	cb.content_margin_left = 6
	cb.content_margin_right = 6
	card.add_theme_stylebox_override("panel", cb)
	parent.add_child(card)
	var h := HBoxContainer.new()
	h.add_theme_constant_override("separation", 10)
	card.add_child(h)

	var buy := Button.new()
	buy.custom_minimum_size = Vector2(126, 84)
	buy.clip_text = true
	buy.add_theme_font_size_override("font_size", 20)
	_style_button(buy, BLUE, BLUE_EDGE)
	buy.pressed.connect(func() -> void: _on_buy(i))
	buy.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	h.add_child(buy)

	var mid := VBoxContainer.new()
	mid.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	mid.add_theme_constant_override("separation", 2)
	h.add_child(mid)
	var top := HBoxContainer.new()
	mid.add_child(top)
	var name_l := _label(game.type_name(i), 22, Color("#6a2c91"))
	name_l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	top.add_child(name_l)
	var level_l := _label("", 24, INK, HORIZONTAL_ALIGNMENT_RIGHT)
	top.add_child(level_l)
	var detail := _label("", 17, SOFT_INK)
	detail.clip_text = true  # long text must not push the panel wider
	mid.add_child(detail)
	var ups := HBoxContainer.new()
	ups.add_theme_constant_override("separation", 3)
	mid.add_child(ups)
	var up_buttons: Array[Button] = []
	for k in game.upgrade_count():
		var u := Button.new()
		# Equal shares of the row, clipped, so big prices never push the panel wider.
		u.custom_minimum_size = Vector2(30, 40)
		u.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		u.clip_text = true
		u.add_theme_font_size_override("font_size", 12)
		u.add_theme_color_override("font_disabled_color", Color(1, 1, 1, 0.92))
		u.add_theme_color_override("font_outline_color", Color(0, 0, 0, 0.75))
		u.add_theme_constant_override("outline_size", 3)
		u.tooltip_text = "Level %d: %s" % [game.upgrade_level(k), game.upgrade_text(i, k)]
		u.pressed.connect(func() -> void: _on_upgrade(i, k))
		ups.add_child(u)
		up_buttons.append(u)

	var badge := _type_icon(i, 62)
	badge.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	h.add_child(badge)

	return {"card": card, "buy": buy, "level": level_l, "detail": detail, "ups": ups, "up_buttons": up_buttons}


## The owner's icon for type `i` (images/types/<name>.png), or a coloured letter if it is missing.
func _type_icon(i: int, px: int) -> Control:
	var path := "res://types/%s.png" % game.type_name(i).to_lower()
	if ResourceLoader.exists(path):
		var r := TextureRect.new()
		r.texture = load(path)
		r.custom_minimum_size = Vector2(px, px)
		r.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
		r.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
		r.mouse_filter = Control.MOUSE_FILTER_IGNORE
		return r
	var colour := game.type_colour(i)
	var badge := Panel.new()
	badge.custom_minimum_size = Vector2(px, px)
	badge.add_theme_stylebox_override("panel", _box(colour, px / 2, colour.darkened(0.4), 3))
	badge.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var letter := _label(game.type_name(i).left(1), int(px * 0.47), Color.WHITE, HORIZONTAL_ALIGNMENT_CENTER, 4)
	letter.set_anchors_preset(Control.PRESET_FULL_RECT)
	letter.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	badge.add_child(letter)
	return badge


func _build_skills() -> void:
	skills = VBoxContainer.new()
	skills.custom_minimum_size = Vector2(60, 0)
	skills.add_theme_constant_override("separation", 6)
	skills.alignment = BoxContainer.ALIGNMENT_CENTER
	layout.add_child(skills)
	for k in 9:
		var slot := Panel.new()
		slot.custom_minimum_size = Vector2(60, 60)
		slot.add_theme_stylebox_override("panel", _box(Color("#3d2a1a"), 10, Color("#6b4a2b"), 2))
		slot.tooltip_text = "Skill slot: skills arrive in a later update"
		skills.add_child(slot)
		var q := _label("?", 26, Color(1, 1, 1, 0.25), HORIZONTAL_ALIGNMENT_CENTER)
		q.set_anchors_preset(Control.PRESET_FULL_RECT)
		q.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
		slot.add_child(q)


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

	fx_layer = Control.new()
	fx_layer.set_anchors_preset(Control.PRESET_FULL_RECT)
	fx_layer.mouse_filter = Control.MOUSE_FILTER_IGNORE
	stage.add_child(fx_layer)

	toast_panel = PanelContainer.new()
	toast_panel.add_theme_stylebox_override("panel", _box(Color(0.08, 0.05, 0.03, 0.92), 12, FRAME_EDGE, 2))
	toast_panel.anchor_left = 0.08
	toast_panel.anchor_right = 0.92
	toast_panel.anchor_top = 0.3
	toast_panel.anchor_bottom = 0.3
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

func _on_buy(i: int) -> void:
	if game.buy(i, QTYS[qty_index]):
		var card: PanelContainer = rows[i]["card"]
		card.modulate = Color(1.2, 1.2, 1.0)
		create_tween().tween_property(card, "modulate", Color.WHITE, 0.3)
		_handle_events()
		_refresh_rows()


func _on_upgrade(i: int, k: int) -> void:
	if game.buy_upgrade(i, k):
		_toast("Upgrade: " + game.upgrade_text(i, k))
		_refresh_rows()


func _on_zone(z: int) -> void:
	game.go_zone(z)
	_handle_events()
	_refresh_strip()


# ---------------------------------------------------------------- loop

func _process(delta: float) -> void:
	game.tick(delta)
	_handle_events()
	_update_hud(delta)
	_row_timer += delta
	if _row_timer > 0.25:
		_row_timer = 0.0
		_refresh_rows()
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


func _handle_events() -> void:
	for e in game.take_events():
		match String(e["kind"]):
			"spawned":
				_refresh_monster()
				hp_bar.value = 1.0
				if game.zone() != _strip_zone:
					_refresh_strip()
			"hit":
				_show_hit(float(e["damage"]))
			"killed":
				creature.defeat()
				_coins(float(e["gold"]), bool(e["boss"]))
			"zone_opened":
				_refresh_strip()
			"type_opened":
				_toast("%s type unlocked!" % game.type_name(int(e["type"])))
				_refresh_rows()
			"boss_failed":
				if bool(e["auto_was_on"]):
					_toast("Out of time! Auto is off. Get stronger, then try again.")
				else:
					_toast("Out of time! The Big one is back at full health.")
				_refresh_auto()
				_refresh_strip()
			"doubled":
				_toast("Total level %d: all types now hit twice as hard!" % game.total_level())


func _update_hud(delta: float) -> void:
	gold_label.text = game.format_number(game.gold())
	dps_label.text = "%s DPS" % game.format_number(game.dps())
	best_label.text = "Total level %s\nBest zone %d" % [game.format_number(game.total_level()), game.highest_zone()]
	var hp := game.monster_hp()
	var mx := game.monster_max_hp()
	# The number drops at once; the bar slides down to it quickly so each hit is easy to see.
	var target := clampf(hp / mx, 0.0, 1.0) if mx > 0.0 else 0.0
	hp_bar.value = lerpf(hp_bar.value, target, 1.0 - exp(-18.0 * delta))
	hp_label.text = "%s HP" % game.format_number(ceilf(hp))
	var z := game.zone()
	if game.monster_is_boss():
		var left_s := game.boss_time_left()
		timer_bar.visible = true
		timer_bar.value = left_s / game.boss_time_total()
		progress_label.text = "%d seconds left" % ceili(left_s)
	else:
		timer_bar.visible = false
		if z == game.highest_zone():
			progress_label.text = "%d of %d defeated" % [game.kills(), game.kills_needed()]
		else:
			progress_label.text = "Farming"


func _refresh_monster() -> void:
	var types := game.monster_types()
	var main := game.type_colour(types[0])
	var second := game.type_colour(types[1]) if types.size() > 1 else main
	var dex := game.monster_dex_number()
	var pic := Pics.get_picture(dex)
	creature.set_creature(main, second, types.size() > 1, game.monster_stage(), game.monster_family(), game.monster_is_boss(), pic)
	_set_filter(pic)
	# Website: fetch the next creature's picture while this one is on screen.
	Pics.prefetch(dex % 1025 + 1)
	scenery.set_tint(main)
	place_label.text = "%s  ·  Zone %d" % [PLACES[types[0]], game.zone()]
	name_label.text = "%s, Zone %d" % [game.monster_name(), game.zone()]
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


## A downloaded picture arrived (website). Swap it in if it belongs to the creature on screen.
func _on_picture_ready(dex: int) -> void:
	var current := game.monster_dex_number()
	if dex != 0 and dex != current:
		return
	var pic := Pics.get_picture(current)
	if pic:
		creature.set_picture(pic)
		_set_filter(pic)


func _refresh_strip() -> void:
	for c in strip.get_children():
		c.queue_free()
	var z := game.zone()
	_strip_zone = z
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


func _refresh_auto() -> void:
	var on := game.auto_advance()
	auto_button.set_pressed_no_signal(on)
	var col := GREEN if on else Color("#8a5a2b")
	for s in ["normal", "pressed", "hover"]:
		auto_button.add_theme_stylebox_override(s, _box(col if s != "hover" else col.lightened(0.1), 12, col.darkened(0.45), 3))
	auto_button.text = "Auto on" if on else "Auto off"


func _refresh_rows() -> void:
	if rows.is_empty():
		return
	for i in qty_buttons.size():
		var sel := i == qty_index
		_style_button(qty_buttons[i], Color("#c07a2c") if sel else Color("#6b4a2b"), Color("#3a2410"))
	var q: int = QTYS[qty_index]
	var gold := game.gold()
	for i in rows.size():
		var r: Dictionary = rows[i]
		var open := game.type_is_open(i)
		var lvl := game.type_level(i)
		var card: PanelContainer = r["card"]
		var buy: Button = r["buy"]
		card.modulate = Color(1, 1, 1, 1.0) if open else Color(0.75, 0.7, 0.65, 0.8)
		if not open:
			r["level"].text = ""
			r["detail"].text = "Unlocks after zone %d" % game.type_unlock_zone(i)
			buy.text = "LOCKED"
			buy.disabled = true
			r["ups"].visible = false
			continue
		var eff := game.type_effectiveness(i)
		r["level"].text = "Lvl %d" % lvl
		if lvl == 0:
			r["detail"].text = "%s  ·  +%s a level" % [_eff_text(eff), game.format_number(game.type_next_level_gain(i))]
		else:
			r["detail"].text = "%s  ·  %s DPS" % [_eff_text(eff), game.format_number(game.type_dps(i) * eff)]
		r["detail"].add_theme_color_override("font_color", _eff_colour(eff))
		var n := game.levels_for(q)
		var price := game.level_price(q)
		buy.text = "%s\n%s" % [("HIRE" if lvl == 0 else "LVL UP") + ("" if n == 1 else " x%d" % n), game.format_price(price)]
		buy.disabled = price > gold
		var ups: Array[Button] = r["up_buttons"]
		for k in ups.size():
			var u := ups[k]
			var owned := game.upgrade_owned(i, k)
			var reached := lvl >= game.upgrade_level(k)
			if owned:
				u.text = "OK"
				u.disabled = false
				_style_button(u, GREEN, GREEN.darkened(0.45), 1)
			elif reached:
				u.text = game.format_price(game.upgrade_price(k))
				u.disabled = not game.upgrade_affordable(i, k)
				_style_button(u, game.type_colour(i), GOLD if not u.disabled else game.type_colour(i).darkened(0.4), 1)
			else:
				u.text = str(game.upgrade_level(k))
				u.disabled = true
				u.add_theme_stylebox_override("disabled", _box(Color("#a08a6a"), 10, Color("#6b5a40"), 2, 1))
		r["ups"].visible = lvl >= 1


func _eff_text(e: float) -> String:
	if e >= 4.0:
		return "Super effective x4"
	if e >= 2.0:
		return "Super effective x2"
	if e <= 0.25:
		return "Barely works x0.25"
	if e < 1.0:
		return "Not very effective x%s" % str(e)
	return "Normal damage"


func _eff_colour(e: float) -> Color:
	if e >= 2.0:
		return Color("#1e7e3e")
	if e < 1.0:
		return Color("#b3261e")
	return SOFT_INK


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
	_give_offline_gold(Time.get_unix_time_from_system() - float(data.get("saved_at", 0.0)))
	if game.take_refunded():
		_toast("New rule: every level now makes all types dearer. Your gold is back, so choose where to spend it!", 9.0)


func _give_offline_gold(seconds: float) -> void:
	if seconds < 60.0:
		return
	var g := game.offline_gold(seconds)
	if g > 0.0:
		game.add_gold(g)
		_toast("Welcome back! You earned %s gold while away." % game.format_number(g))


func _notification(what: int) -> void:
	match what:
		NOTIFICATION_APPLICATION_PAUSED, NOTIFICATION_APPLICATION_FOCUS_OUT:
			_paused_at = Time.get_unix_time_from_system()
			if is_node_ready():
				_save()
		NOTIFICATION_APPLICATION_RESUMED:
			if _paused_at > 0.0:
				_give_offline_gold(Time.get_unix_time_from_system() - _paused_at)
				_paused_at = 0.0
		NOTIFICATION_WM_CLOSE_REQUEST:
			if is_node_ready():
				_save()
