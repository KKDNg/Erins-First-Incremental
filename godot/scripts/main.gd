extends Control
## The game screen. Builds the layout, sends taps and purchases to the Rust ThumpGame node,
## and animates what it reports back. Portrait phone layout: the stage on top, the types below.

const SAVE_PATH := "user://save.json"
const QTYS := [1, 10, 25, 100, 0]  # 0 = Max
const QTY_LABELS := ["x1", "x10", "x25", "x100", "Max"]
const INK := Color("#1d1533")
const SOFT_INK := Color("#5a5070")
const PAPER := Color("#f4effe")
const CARD := Color("#ffffff")
const ACCENT := Color("#7b5cf0")
const GOLD := Color("#f2b705")

@onready var game: ThumpGame = $Game

var qty_index := 0
var _save_timer := 0.0
var _row_timer := 0.0
var _paused_at := 0.0

# Stage
var stage: Control
var sky: TextureRect
var ground: Panel
var creature: Control
var name_label: Label
var chips: HBoxContainer
var sub_label: Label
var hp_bar: ProgressBar
var hp_label: Label
var timer_bar: ProgressBar
var gold_label: Label
var rate_label: Label
var auto_button: Button
var strip: HBoxContainer
var fx_layer: Control
var toast_panel: PanelContainer
var toast_label: Label
var hint_label: Label
var layout: BoxContainer
var panel: PanelContainer
# Panel
var qty_buttons: Array[Button] = []
var rows: Array = []  # one Dictionary of controls per type


func _ready() -> void:
	theme = _make_theme()
	_build()
	Pics.scan()
	_load()
	_refresh_monster()
	_refresh_strip()
	_refresh_rows()


# ---------------------------------------------------------------- layout

func _make_theme() -> Theme:
	var t := Theme.new()
	t.default_font_size = 24
	t.set_color("font_color", "Label", INK)
	t.set_color("font_color", "Button", INK)
	t.set_color("font_hover_color", "Button", INK)
	t.set_color("font_pressed_color", "Button", INK)
	t.set_color("font_disabled_color", "Button", Color(INK, 0.4))
	t.set_stylebox("normal", "Button", _box(Color("#ece6fb"), 14))
	t.set_stylebox("hover", "Button", _box(Color("#e2d9fa"), 14))
	t.set_stylebox("pressed", "Button", _box(Color("#d4c7f7"), 14))
	t.set_stylebox("disabled", "Button", _box(Color("#f1eef7"), 14))
	t.set_stylebox("focus", "Button", StyleBoxEmpty.new())
	return t


func _box(col: Color, radius: int, border := Color.TRANSPARENT, border_w := 0) -> StyleBoxFlat:
	var b := StyleBoxFlat.new()
	b.bg_color = col
	b.set_corner_radius_all(radius)
	b.content_margin_left = 12
	b.content_margin_right = 12
	b.content_margin_top = 8
	b.content_margin_bottom = 8
	if border_w > 0:
		b.border_color = border
		b.set_border_width_all(border_w)
	return b


func _label(text: String, size_: int, col := INK, align := HORIZONTAL_ALIGNMENT_LEFT) -> Label:
	var l := Label.new()
	l.text = text
	l.add_theme_font_size_override("font_size", size_)
	l.add_theme_color_override("font_color", col)
	l.horizontal_alignment = align
	return l


func _build() -> void:
	var bg := ColorRect.new()
	bg.color = PAPER
	bg.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(bg)

	var safe := MarginContainer.new()
	safe.set_anchors_preset(Control.PRESET_FULL_RECT)
	var top_inset := _safe_top()
	safe.add_theme_constant_override("margin_top", top_inset)
	add_child(safe)

	layout = BoxContainer.new()
	layout.add_theme_constant_override("separation", 0)
	safe.add_child(layout)

	_build_stage(layout)
	_build_panel(layout)
	get_viewport().size_changed.connect(_fit_layout)
	_fit_layout()


## Tall screens (phones): stage on top, types below. Wide screens (computers): types on the right,
## like Clicker Heroes.
func _fit_layout() -> void:
	var s := get_viewport_rect().size
	var wide := s.x > s.y * 1.1
	layout.vertical = not wide
	stage.size_flags_stretch_ratio = 1.6 if wide else 1.15
	panel.custom_minimum_size = Vector2(minf(820.0, s.x * 0.38), 0) if wide else Vector2.ZERO


func _safe_top() -> int:
	if OS.has_feature("web"):
		return 0
	var safe := DisplayServer.get_display_safe_area()
	var screen := DisplayServer.screen_get_size()
	if screen.y <= 0 or safe.position.y <= 0:
		return 0
	# Convert device pixels to our 720-wide canvas.
	return int(safe.position.y * get_viewport_rect().size.y / float(screen.y))


func _build_stage(parent: Control) -> void:
	stage = Control.new()
	stage.size_flags_vertical = Control.SIZE_EXPAND_FILL
	stage.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	stage.size_flags_stretch_ratio = 1.15
	stage.clip_contents = true
	stage.mouse_filter = Control.MOUSE_FILTER_STOP
	stage.gui_input.connect(_on_stage_input)
	parent.add_child(stage)

	sky = TextureRect.new()
	sky.set_anchors_preset(Control.PRESET_FULL_RECT)
	sky.stretch_mode = TextureRect.STRETCH_SCALE
	sky.mouse_filter = Control.MOUSE_FILTER_IGNORE
	stage.add_child(sky)

	ground = Panel.new()
	ground.anchor_left = -0.1
	ground.anchor_right = 1.1
	ground.anchor_top = 0.72
	ground.anchor_bottom = 1.2
	ground.mouse_filter = Control.MOUSE_FILTER_IGNORE
	stage.add_child(ground)

	creature = preload("res://scripts/creature.gd").new()
	creature.anchor_left = 0.18
	creature.anchor_right = 0.82
	creature.anchor_top = 0.37
	creature.anchor_bottom = 0.84
	stage.add_child(creature)

	var top := VBoxContainer.new()
	top.set_anchors_preset(Control.PRESET_TOP_WIDE)
	top.offset_left = 20
	top.offset_right = -20
	top.offset_top = 12
	top.mouse_filter = Control.MOUSE_FILTER_IGNORE
	top.add_theme_constant_override("separation", 6)
	stage.add_child(top)

	var bar := HBoxContainer.new()
	bar.mouse_filter = Control.MOUSE_FILTER_IGNORE
	top.add_child(bar)
	var money := VBoxContainer.new()
	money.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	money.mouse_filter = Control.MOUSE_FILTER_IGNORE
	money.add_theme_constant_override("separation", -4)
	bar.add_child(money)
	gold_label = _label("0", 44, INK)
	money.add_child(gold_label)
	rate_label = _label("", 20, SOFT_INK)
	money.add_child(rate_label)
	auto_button = Button.new()
	auto_button.toggle_mode = true
	auto_button.text = "Auto"
	auto_button.custom_minimum_size = Vector2(120, 56)
	auto_button.toggled.connect(func(on: bool) -> void:
		game.set_auto_advance(on)
		_refresh_auto())
	bar.add_child(auto_button)

	strip = HBoxContainer.new()
	strip.alignment = BoxContainer.ALIGNMENT_CENTER
	strip.add_theme_constant_override("separation", 6)
	top.add_child(strip)

	name_label = _label("", 36, INK, HORIZONTAL_ALIGNMENT_CENTER)
	top.add_child(name_label)
	chips = HBoxContainer.new()
	chips.alignment = BoxContainer.ALIGNMENT_CENTER
	chips.mouse_filter = Control.MOUSE_FILTER_IGNORE
	top.add_child(chips)
	sub_label = _label("", 20, SOFT_INK, HORIZONTAL_ALIGNMENT_CENTER)
	top.add_child(sub_label)

	var bottom := VBoxContainer.new()
	bottom.anchor_left = 0.12
	bottom.anchor_right = 0.88
	bottom.anchor_top = 1.0
	bottom.anchor_bottom = 1.0
	bottom.offset_top = -78
	bottom.offset_bottom = -14
	bottom.mouse_filter = Control.MOUSE_FILTER_IGNORE
	bottom.add_theme_constant_override("separation", 6)
	stage.add_child(bottom)
	timer_bar = _bar(Color("#ffb020"), 10)
	bottom.add_child(timer_bar)
	hp_bar = _bar(Color("#ef4f6c"), 34)
	bottom.add_child(hp_bar)
	hp_label = _label("", 20, Color.WHITE, HORIZONTAL_ALIGNMENT_CENTER)
	hp_label.set_anchors_preset(Control.PRESET_FULL_RECT)
	hp_label.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	hp_label.add_theme_color_override("font_outline_color", Color(0, 0, 0, 0.45))
	hp_label.add_theme_constant_override("outline_size", 4)
	hp_bar.add_child(hp_label)

	hint_label = _label("Tap to attack!", 26, INK, HORIZONTAL_ALIGNMENT_CENTER)
	hint_label.anchor_left = 0.25
	hint_label.anchor_right = 0.75
	hint_label.anchor_top = 0.8
	hint_label.anchor_bottom = 0.8
	hint_label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	stage.add_child(hint_label)

	fx_layer = Control.new()
	fx_layer.set_anchors_preset(Control.PRESET_FULL_RECT)
	fx_layer.mouse_filter = Control.MOUSE_FILTER_IGNORE
	stage.add_child(fx_layer)

	toast_panel = PanelContainer.new()
	toast_panel.add_theme_stylebox_override("panel", _box(Color(INK, 0.92), 16))
	toast_panel.anchor_left = 0.08
	toast_panel.anchor_right = 0.92
	toast_panel.anchor_top = 1.0
	toast_panel.anchor_bottom = 1.0
	toast_panel.offset_top = -150
	toast_panel.offset_bottom = -96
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
	b.add_theme_stylebox_override("background", _box(Color(0, 0, 0, 0.18), h / 2))
	var fill := _box(col, h / 2)
	fill.content_margin_top = 0
	fill.content_margin_bottom = 0
	b.add_theme_stylebox_override("fill", fill)
	return b


func _build_panel(parent: Control) -> void:
	panel = PanelContainer.new()
	panel.size_flags_vertical = Control.SIZE_EXPAND_FILL
	panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var pb := _box(PAPER, 0)
	pb.content_margin_left = 14
	pb.content_margin_right = 14
	pb.content_margin_top = 12
	pb.content_margin_bottom = 12
	panel.add_theme_stylebox_override("panel", pb)
	parent.add_child(panel)

	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 10)
	panel.add_child(col)

	var head := HBoxContainer.new()
	col.add_child(head)
	var title := _label("Types", 30)
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	head.add_child(title)
	for i in QTYS.size():
		var b := Button.new()
		b.text = QTY_LABELS[i]
		b.custom_minimum_size = Vector2(76, 52)
		b.add_theme_font_size_override("font_size", 20)
		b.pressed.connect(func() -> void:
			qty_index = i
			_refresh_rows())
		head.add_child(b)
		qty_buttons.append(b)

	var scroll := ScrollContainer.new()
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	col.add_child(scroll)
	var list := VBoxContainer.new()
	list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	list.add_theme_constant_override("separation", 10)
	scroll.add_child(list)

	for i in game.type_count():
		rows.append(_build_row(list, i))


func _build_row(parent: Control, i: int) -> Dictionary:
	var colour := game.type_colour(i)
	var card := PanelContainer.new()
	card.add_theme_stylebox_override("panel", _box(CARD, 18))
	parent.add_child(card)
	var v := VBoxContainer.new()
	v.add_theme_constant_override("separation", 8)
	card.add_child(v)

	var h := HBoxContainer.new()
	h.add_theme_constant_override("separation", 12)
	v.add_child(h)

	var badge := Panel.new()
	badge.custom_minimum_size = Vector2(64, 64)
	badge.add_theme_stylebox_override("panel", _box(colour, 16))
	h.add_child(badge)
	var letter := _label(game.type_name(i).left(1), 30, Color.WHITE, HORIZONTAL_ALIGNMENT_CENTER)
	letter.set_anchors_preset(Control.PRESET_FULL_RECT)
	letter.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	badge.add_child(letter)

	var info := VBoxContainer.new()
	info.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	info.add_theme_constant_override("separation", 0)
	h.add_child(info)
	var line1 := HBoxContainer.new()
	info.add_child(line1)
	var name_l := _label(game.type_name(i), 26)
	line1.add_child(name_l)
	var tag := _label("", 18, SOFT_INK)
	tag.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	line1.add_child(tag)
	var detail := _label("", 18, SOFT_INK)
	info.add_child(detail)

	var buy := Button.new()
	buy.custom_minimum_size = Vector2(150, 72)
	buy.add_theme_font_size_override("font_size", 20)
	buy.pressed.connect(func() -> void: _on_buy(i))
	h.add_child(buy)

	var ups := HBoxContainer.new()
	ups.add_theme_constant_override("separation", 6)
	v.add_child(ups)
	var up_buttons: Array[Button] = []
	for k in game.upgrade_count():
		var u := Button.new()
		u.custom_minimum_size = Vector2(0, 48)
		u.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		u.add_theme_font_size_override("font_size", 16)
		u.tooltip_text = game.upgrade_text(i, k)
		u.pressed.connect(func() -> void: _on_upgrade(i, k))
		ups.add_child(u)
		up_buttons.append(u)

	return {"card": card, "badge": badge, "tag": tag, "detail": detail, "buy": buy, "ups": ups, "up_buttons": up_buttons, "name": name_l}


# ---------------------------------------------------------------- input

func _on_stage_input(e: InputEvent) -> void:
	var pressed := false
	var pos := Vector2.ZERO
	if e is InputEventMouseButton and e.pressed and e.button_index == MOUSE_BUTTON_LEFT:
		pressed = true
		pos = e.position
	if not pressed:
		return
	if game.monster_is_dead():
		return
	var d := game.tap()
	if d > 0.0:
		hint_label.visible = false
		creature.hit()
		_float_text(game.format_number(d), pos + Vector2(randf_range(-20, 20), -30), Color.WHITE, 30)
		_spark(pos)
		_handle_events()


func _on_buy(i: int) -> void:
	if game.buy(i, QTYS[qty_index]):
		var card: PanelContainer = rows[i]["card"]
		var tw := create_tween()
		card.modulate = Color(1.15, 1.15, 0.85)
		tw.tween_property(card, "modulate", Color.WHITE, 0.3)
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
	_update_hud()
	_row_timer += delta
	if _row_timer > 0.25:
		_row_timer = 0.0
		_refresh_rows()
	_save_timer += delta
	if _save_timer > 10.0:
		_save_timer = 0.0
		_save()


func _handle_events() -> void:
	for e in game.take_events():
		match String(e["kind"]):
			"spawned":
				_refresh_monster()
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
				_toast("%s damage doubled!" % game.type_name(int(e["type"])))


func _update_hud() -> void:
	gold_label.text = game.format_number(game.gold())
	rate_label.text = "%s DPS  ·  %s per tap" % [game.format_number(game.dps()), game.format_number(game.tap_damage())]
	var hp := game.monster_hp()
	var mx := game.monster_max_hp()
	hp_bar.value = clampf(hp / mx, 0.0, 1.0) if mx > 0.0 else 0.0
	hp_label.text = "%s HP" % game.format_number(ceilf(hp))
	var z := game.zone()
	if game.monster_is_boss():
		var left := game.boss_time_left()
		timer_bar.visible = true
		timer_bar.value = left / game.boss_time_total()
		sub_label.text = "Zone %d  ·  %.1f seconds" % [z, left]
	else:
		timer_bar.visible = false
		if z == game.highest_zone():
			sub_label.text = "Zone %d  ·  %d of %d defeated" % [z, game.kills(), game.kills_needed()]
		else:
			sub_label.text = "Zone %d  ·  farming" % z


func _refresh_monster() -> void:
	var types := game.monster_types()
	var main := game.type_colour(types[0])
	var second := game.type_colour(types[1]) if types.size() > 1 else main
	var pic := Pics.get_picture(game.monster_dex_number())
	creature.set_creature(main, second, types.size() > 1, game.monster_stage(), game.monster_family(), game.monster_is_boss(), pic)
	creature.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST if pic and pic.get_width() <= 160 else CanvasItem.TEXTURE_FILTER_LINEAR
	name_label.text = game.monster_name()
	for c in chips.get_children():
		c.queue_free()
	for t in types:
		var chip := PanelContainer.new()
		var sb := _box(game.type_colour(t), 12)
		sb.content_margin_top = 2
		sb.content_margin_bottom = 2
		chip.add_theme_stylebox_override("panel", sb)
		chip.mouse_filter = Control.MOUSE_FILTER_IGNORE
		chip.add_child(_label(game.type_name(t), 18, Color.WHITE))
		chips.add_child(chip)
	# Scenery follows the creature's main type.
	var g := Gradient.new()
	g.set_color(0, main.lerp(Color.WHITE, 0.82))
	g.set_color(1, main.lerp(Color.WHITE, 0.55))
	var gt := GradientTexture2D.new()
	gt.gradient = g
	gt.fill_from = Vector2(0, 0)
	gt.fill_to = Vector2(0, 1)
	sky.texture = gt
	var gb := _box(main.lerp(Color("#3d6b35"), 0.45), 400)
	ground.add_theme_stylebox_override("panel", gb)
	_refresh_rows()


func _refresh_strip() -> void:
	for c in strip.get_children():
		c.queue_free()
	var z := game.zone()
	var hz := game.highest_zone()
	var first := maxi(1, z - 3)
	var prev := Button.new()
	prev.text = "‹"
	prev.custom_minimum_size = Vector2(44, 64)
	prev.disabled = z <= 1
	prev.pressed.connect(func() -> void: _on_zone(z - 1))
	strip.add_child(prev)
	for n in range(first, first + 7):
		var b := Button.new()
		b.text = ("★" if game.is_boss_zone(n) else "") + str(n)
		b.custom_minimum_size = Vector2(72, 64)
		b.add_theme_font_size_override("font_size", 20)
		var col := game.type_colour(game.zone_main_type(n)).lerp(Color.WHITE, 0.35)
		if n == z:
			b.add_theme_stylebox_override("normal", _box(Color.WHITE, 14, INK, 3))
			b.add_theme_stylebox_override("hover", _box(Color.WHITE, 14, INK, 3))
		elif n > hz:
			b.disabled = true
			b.add_theme_stylebox_override("disabled", _box(Color(col, 0.35), 14))
		else:
			b.add_theme_stylebox_override("normal", _box(col, 14))
			b.add_theme_stylebox_override("hover", _box(col.lightened(0.1), 14))
		b.pressed.connect(func() -> void: _on_zone(n))
		strip.add_child(b)
	var next := Button.new()
	next.text = "›"
	next.custom_minimum_size = Vector2(44, 64)
	next.disabled = z >= hz
	next.pressed.connect(func() -> void: _on_zone(z + 1))
	strip.add_child(next)
	_refresh_auto()


func _refresh_auto() -> void:
	auto_button.set_pressed_no_signal(game.auto_advance())
	var on := game.auto_advance()
	auto_button.add_theme_stylebox_override("normal", _box(Color("#2fb36a") if on else Color("#ece6fb"), 14))
	auto_button.add_theme_stylebox_override("pressed", _box(Color("#2fb36a"), 14))
	auto_button.add_theme_stylebox_override("hover", _box(Color("#36c476") if on else Color("#e2d9fa"), 14))
	auto_button.add_theme_color_override("font_color", Color.WHITE if on else INK)
	auto_button.add_theme_color_override("font_pressed_color", Color.WHITE)
	auto_button.add_theme_color_override("font_hover_color", Color.WHITE if on else INK)
	auto_button.text = "Auto on" if on else "Auto off"


func _refresh_rows() -> void:
	if rows.is_empty():
		return
	for i in qty_buttons.size():
		var sel := i == qty_index
		qty_buttons[i].add_theme_stylebox_override("normal", _box(INK if sel else Color("#ece6fb"), 14))
		qty_buttons[i].add_theme_color_override("font_color", Color.WHITE if sel else INK)
	var q: int = QTYS[qty_index]
	var gold := game.gold()
	for i in rows.size():
		var r: Dictionary = rows[i]
		var open := game.type_is_open(i)
		var lvl := game.type_level(i)
		var card: PanelContainer = r["card"]
		var buy: Button = r["buy"]
		card.modulate.a = 1.0 if open else 0.55
		if not open:
			r["tag"].text = ""
			r["detail"].text = "Unlocks after zone %d" % game.type_unlock_zone(i)
			buy.text = "Locked"
			buy.disabled = true
			r["ups"].visible = false
			continue
		var eff := game.type_effectiveness(i)
		r["tag"].text = "  " + _eff_text(eff)
		r["tag"].add_theme_color_override("font_color", _eff_colour(eff))
		if lvl == 0:
			r["detail"].text = "Not trained yet  ·  +%s DPS a level" % game.format_number(game.type_next_level_gain(i))
		else:
			r["detail"].text = "Level %d  ·  %s DPS" % [lvl, game.format_number(game.type_dps(i) * eff)]
		var n := game.type_levels_for(i, q)
		var price := game.type_price(i, q)
		buy.text = "%s\n%s gold" % [("Train" if lvl == 0 else "Level up") + ("" if n == 1 else " x%d" % n), game.format_number(price)]
		buy.disabled = price > gold
		var any_shown := false
		var ups: Array[Button] = r["up_buttons"]
		for k in ups.size():
			var u := ups[k]
			var owned := game.upgrade_owned(i, k)
			var reached := lvl >= game.upgrade_level(k)
			if owned:
				u.text = "✓"
				u.disabled = true
				u.add_theme_stylebox_override("disabled", _box(game.type_colour(i).lerp(Color.WHITE, 0.55), 12))
			elif reached:
				u.text = game.format_number(game.upgrade_price(k))
				u.disabled = not game.upgrade_affordable(i, k)
				u.add_theme_stylebox_override("normal", _box(GOLD.lerp(Color.WHITE, 0.4), 12))
			else:
				u.text = "Lv %d" % game.upgrade_level(k)
				u.disabled = true
				u.remove_theme_stylebox_override("disabled")
			any_shown = any_shown or lvl >= 1
		r["ups"].visible = any_shown


func _eff_text(e: float) -> String:
	if e >= 4.0:
		return "super effective x4"
	if e >= 2.0:
		return "super effective x2"
	if e <= 0.25:
		return "barely works x0.25"
	if e < 1.0:
		return "not very effective x%s" % str(e)
	return "normal damage"


func _eff_colour(e: float) -> Color:
	if e >= 2.0:
		return Color("#1e9e57")
	if e < 1.0:
		return Color("#c0392b")
	return SOFT_INK


# ---------------------------------------------------------------- effects

func _float_text(text: String, at: Vector2, col: Color, size_: int) -> void:
	var l := _label(text, size_, col, HORIZONTAL_ALIGNMENT_CENTER)
	l.add_theme_color_override("font_outline_color", Color(INK, 0.8))
	l.add_theme_constant_override("outline_size", 6)
	l.position = at - Vector2(60, 20)
	l.size = Vector2(120, 40)
	l.mouse_filter = Control.MOUSE_FILTER_IGNORE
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
	var from := creature.position + creature.size * Vector2(0.5, 0.6)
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
		tw.tween_property(c, "position", to, 0.4).set_trans(Tween.TRANS_QUAD).set_ease(Tween.EASE_IN)
		tw.tween_callback(c.queue_free)
	_float_text("+" + game.format_number(gold), from + Vector2(0, -40), GOLD, 28)


func _toast(text: String) -> void:
	toast_label.text = text
	toast_panel.visible = true
	toast_panel.modulate.a = 1.0
	var tw := create_tween()
	tw.tween_interval(2.4)
	tw.tween_property(toast_panel, "modulate:a", 0.0, 0.3)
	tw.tween_callback(func() -> void: toast_panel.visible = false)


# ---------------------------------------------------------------- saving

func _save() -> void:
	var f := FileAccess.open(SAVE_PATH, FileAccess.WRITE)
	if f == null:
		return
	f.store_string(JSON.stringify({"game": game.save_json(), "saved_at": Time.get_unix_time_from_system()}))


func _load() -> void:
	if not FileAccess.file_exists(SAVE_PATH):
		return
	var data = JSON.parse_string(FileAccess.get_file_as_string(SAVE_PATH))
	if typeof(data) != TYPE_DICTIONARY or not data.has("game"):
		return
	if not game.load_json(String(data["game"])):
		return
	_give_offline_gold(Time.get_unix_time_from_system() - float(data.get("saved_at", 0.0)))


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
