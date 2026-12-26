extends VBoxContainer
## The Key Items tab: all nine, what each does, and whose Champion has it.

const PURPLE := Color("#6a2c91")
const GREEN := Color("#1e7e3e")

var m: Control
var game: IncrementalGame
var list: VBoxContainer


func setup(main: Control) -> void:
	m = main
	game = main.game
	add_child(m._label("Key Items", 24, PURPLE, HORIZONTAL_ALIGNMENT_CENTER))
	add_child(m._wrapped("Beat a region's Champion to get one. You keep it for good, also when you ascend, and it works by itself.", 15))
	list = m._scroll_list(self)[1]


func refresh() -> void:
	for c in list.get_children():
		c.queue_free()
	for r in game.region_count():
		var have := game.has_badge(r, m.CHAMPION)
		var box := PanelContainer.new()
		box.mouse_filter = Control.MOUSE_FILTER_PASS
		box.add_theme_stylebox_override("panel", m._box(Color("#ffe9a8") if have else m.ROW, 10, Color("#d99a00") if have else m.ROW_EDGE, 3 if have else 2, 8))
		list.add_child(box)
		var h := HBoxContainer.new()
		h.add_theme_constant_override("separation", 10)
		box.add_child(h)
		var pic: Control = m._item_picture(game.key_item_name(r), Color("#8a4fc0") if have else Color("#a8977c"), 46)
		pic.modulate.a = 1.0 if have else 0.55
		h.add_child(pic)
		var v := VBoxContainer.new()
		v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		v.add_theme_constant_override("separation", -1)
		h.add_child(v)
		var top := HBoxContainer.new()
		v.add_child(top)
		var title: Label = m._label(game.key_item_name(r), 20, PURPLE)
		title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		top.add_child(title)
		top.add_child(m._label("Yours" if have else "%s's Champion" % game.region_name(r), 15, GREEN if have else m.SOFT_INK))
		var text: Label = m._wrapped(game.key_item_text(r), 16)
		text.horizontal_alignment = HORIZONTAL_ALIGNMENT_LEFT
		text.add_theme_color_override("font_color", m.INK)
		v.add_child(text)
