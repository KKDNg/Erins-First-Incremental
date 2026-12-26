extends RefCounted
## "Choose Your Partner": one of the starters, for this journey. All monsters of its type do more damage until you ascend.

const PURPLE := Color("#6a2c91")

var m: Control
var game: IncrementalGame
var region := 0


func _init(main: Control) -> void:
	m = main
	game = main.game


func open() -> void:
	region = clampi(region, 0, game.region_ever())
	var v: VBoxContainer = m._popup(600)
	v.add_child(m._label("Choose Your Partner", 30, PURPLE, HORIZONTAL_ALIGNMENT_CENTER))
	v.add_child(m._wrapped("Your partner travels with you until you ascend. All monsters of its type do +%d%% damage." % game.partner_percent(), 18))
	if game.region_ever() > 0:
		var head := HBoxContainer.new()
		v.add_child(head)
		var turn := func(step: int) -> void:
			region += step
			open()
		m._plain_button(head, "<", turn.bind(-1)).disabled = region == 0
		var where: Label = m._label(game.region_name(region), 22, PURPLE, HORIZONTAL_ALIGNMENT_CENTER)
		where.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		head.add_child(where)
		m._plain_button(head, ">", turn.bind(1)).disabled = region >= game.region_ever()
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 10)
	v.add_child(row)
	for n in game.starters(region):
		var ty: int = game.types_of(n)[0]
		var col := game.type_colour(ty)
		var b := Button.new()
		b.custom_minimum_size = Vector2(0, 230)
		b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		m._style_button(b, col.lerp(Color("#fbe7b8"), 0.62), col)
		b.pressed.connect(func() -> void: _choose(n))
		row.add_child(b)
		var inside := VBoxContainer.new()
		inside.set_anchors_preset(Control.PRESET_FULL_RECT)
		inside.alignment = BoxContainer.ALIGNMENT_CENTER
		inside.mouse_filter = Control.MOUSE_FILTER_IGNORE
		inside.add_theme_constant_override("separation", 2)
		b.add_child(inside)
		var pic: TextureRect = m._creature_picture(n, 130)
		pic.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
		inside.add_child(pic)
		inside.add_child(m._label(game.name_of(n), 21, m.INK, HORIZONTAL_ALIGNMENT_CENTER))
		var what := HBoxContainer.new()
		what.alignment = BoxContainer.ALIGNMENT_CENTER
		what.mouse_filter = Control.MOUSE_FILTER_IGNORE
		what.add_child(m._type_icon(ty, 24))
		what.add_child(m._label("+%d%%" % game.partner_percent(), 18, Color("#1e7e3e")))
		inside.add_child(what)
	m._popup_button(v, "Later", Color("#6b4a2b"), m._close_popup)


func _choose(n: int) -> void:
	if game.choose_partner(n):
		m.sounds.play("join")
		m._toast("%s is your partner now! %s monsters do +%d%% damage until you ascend." % [game.name_of(n), game.type_name(game.partner_type()), game.partner_percent()], 5.0)
	m._close_popup()
	m._refresh_partner()
	m._refresh_rows()
	m._save()
