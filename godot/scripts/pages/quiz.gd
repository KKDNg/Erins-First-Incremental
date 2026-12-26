extends RefCounted
## Who's That Pokémon? A shadow and four names. A right answer pays gold, and more for every one in a row.

const NAVY := Color("#1d3f8f")

var m: Control
var game: IncrementalGame


func _init(main: Control) -> void:
	m = main
	game = main.game


func open() -> void:
	var ask := game.quiz()
	if ask.size() < 5:
		return
	var right := ask[4]
	var v: VBoxContainer = m._popup(560)
	v.add_child(m._label("Who's That Pokémon?", 30, Color("#c2372b"), HORIZONTAL_ALIGNMENT_CENTER))
	var stage := PanelContainer.new()
	stage.add_theme_stylebox_override("panel", m._box(Color("#5aa7ee"), 14, NAVY, 4, 8))
	stage.mouse_filter = Control.MOUSE_FILTER_PASS
	v.add_child(stage)
	var burst := Burst.new()
	burst.custom_minimum_size = Vector2(0, 250)
	stage.add_child(burst)
	var pic: TextureRect = m._creature_picture(right, 220)
	pic.modulate = Color(0.03, 0.05, 0.16)
	pic.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	stage.add_child(pic)
	var note: Label = m._label("%d Right In A Row" % game.quiz_streak() if game.quiz_streak() > 0 else "A Right Answer Pays Two Minutes Of Gold", 17, m.SOFT_INK, HORIZONTAL_ALIGNMENT_CENTER)
	v.add_child(note)
	var grid := GridContainer.new()
	grid.columns = 2
	grid.add_theme_constant_override("h_separation", 8)
	grid.add_theme_constant_override("v_separation", 8)
	v.add_child(grid)
	var buttons := {}
	for n in ask.slice(0, 4):
		buttons[n] = m._popup_button(grid, game.name_of(n), NAVY, func() -> void: _answer(n, right, buttons, pic, note, v))


func _answer(n: int, right: int, buttons: Dictionary, pic: TextureRect, note: Label, v: Control) -> void:
	if buttons.is_empty():
		return
	var gold := game.answer_quiz(n)
	var t := pic.create_tween()
	t.tween_property(pic, "modulate", Color.WHITE, 0.35)
	m._style_button(buttons[right], Color("#3e9e49"), m.GOLD)
	if n != right:
		m._style_button(buttons[n], Color("#a33a2c"), Color("#5a1d15"))
	m.sounds.play("badge" if n == right else "fail")
	if n == right:
		note.text = "It's %s! +%s Gold  ·  %d Right In A Row" % [game.name_of(right), game.format_number(gold), game.quiz_streak()]
	else:
		note.text = "It's %s! Better luck next time." % game.name_of(right)
	note.add_theme_color_override("font_color", Color("#1e7e3e") if n == right else Color("#a33a2c"))
	buttons.clear()
	m._popup_button(v, "Close", Color("#6b4a2b"), m._close_popup)
	m._close_on_press(v)


## Rays behind the shadow.
class Burst extends Control:
	func _draw() -> void:
		var c := size * 0.5
		var far := size.length()
		for i in 12:
			var a := TAU * i / 12.0
			draw_colored_polygon(PackedVector2Array([c, c + Vector2.from_angle(a) * far, c + Vector2.from_angle(a + TAU / 24.0) * far]), Color(1, 1, 1, 0.16))

	func _ready() -> void:
		clip_contents = true
		mouse_filter = Control.MOUSE_FILTER_IGNORE
