extends VBoxContainer
## The Berries tab: three plots to plant, and berries to eat when they are ripe. Flavours work for the monsters whose
## nature likes them.

const PURPLE := Color("#6a2c91")
const GREEN := Color("#1e7e3e")
const FLAVOURS := 5  # the first five berries have one each

var m: Control
var game: IncrementalGame
var cards: Array[Dictionary] = []


func setup(main: Control) -> void:
	m = main
	game = main.game
	add_child(m._label("Berry Patch", 24, PURPLE, HORIZONTAL_ALIGNMENT_CENTER))
	add_child(m._wrapped("Plant a berry, let it grow, and eat it when you need it: a ripe one waits for you. They grow while the game is closed, too.", 15))
	var list: VBoxContainer = m._scroll_list(self)[1]
	for k in game.plots():
		cards.append(_card(list, k))
	list.add_child(m._wrapped("The heart on a monster's row is its nature, and its colour is the flavour it likes. Pick a party that shares one, and a single berry helps them all.", 15))


func _card(parent: Control, k: int) -> Dictionary:
	var card := PanelContainer.new()
	card.add_theme_stylebox_override("panel", m._box(m.ROW, 10, m.ROW_EDGE, 2))
	parent.add_child(card)
	var v := VBoxContainer.new()
	v.add_theme_constant_override("separation", 6)
	card.add_child(v)
	var top := HBoxContainer.new()
	top.add_theme_constant_override("separation", 10)
	v.add_child(top)
	var box := Control.new()
	box.custom_minimum_size = Vector2(58, 58)
	box.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	box.mouse_filter = Control.MOUSE_FILTER_IGNORE
	top.add_child(box)
	var about := VBoxContainer.new()
	about.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	about.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	about.add_theme_constant_override("separation", -1)
	top.add_child(about)
	var title: Label = m._label("", 21, PURPLE)
	title.clip_text = true
	about.add_child(title)
	var text: Label = m._wrapped("", 15)
	text.horizontal_alignment = HORIZONTAL_ALIGNMENT_LEFT
	about.add_child(text)
	var button := Button.new()
	button.custom_minimum_size = Vector2(112, 56)
	button.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	button.pressed.connect(_on_button.bind(k))
	top.add_child(button)
	var bar: ProgressBar = m._bar(Color("#4caf50"), 14)
	v.add_child(bar)
	return {"box": box, "title": title, "text": text, "button": button, "bar": bar, "look": ""}


func refresh() -> void:
	for k in cards.size():
		var c := cards[k]
		var berry := game.plot_berry(k)
		var left := game.plot_left(k)
		var whole := maxf(1.0, game.berry_hours(berry) * 3600.0 * game.berry_time())
		var look := "soil" if berry < 0 else "ripe%d" % berry if left <= 0.0 else "sprout" if left > whole * 0.5 else "bush%d" % berry
		var b: Button = c["button"]
		if berry >= 0 and left > 0.0:
			b.text = m._clock_long(left)
			c["bar"].value = 1.0 - left / whole
		if c["look"] == look:
			continue
		c["look"] = look
		for old in c["box"].get_children():
			old.queue_free()
		c["box"].add_child(m._berry_picture(berry, 58) if look.begins_with("ripe") else m.Icons.make(look, 58))
		c["bar"].visible = berry >= 0 and left > 0.0
		b.disabled = berry >= 0 and left > 0.0
		if berry < 0:
			c["title"].text = "Empty Plot"
			c["text"].text = "Choose what to plant here."
			b.text = "Plant"
			m._style_button(b, Color("#3aa0e8"), Color("#1d5f99"))
		else:
			c["title"].text = game.berry_name(berry)
			c["text"].text = game.berry_text(berry)
			if left <= 0.0:
				b.text = "Eat"
				m._style_button(b, Color("#4caf50"), Color("#ffcc33"))
			else:
				m._style_button(b, Color("#8a5a2b"), Color("#4d3015"))


func _on_button(k: int) -> void:
	if game.plot_berry(k) < 0:
		choose(k)
		return
	var berry := game.eat(k)
	if berry >= 0:
		m.sounds.play("skill")
		m._toast("%s eaten! %s" % [game.berry_name(berry), game.berry_text(berry)], 4.0)
		m._refresh_rows()
	refresh()
	m._count_berries()


## The window to pick what to plant.
func choose(k: int) -> void:
	var v: VBoxContainer = m._popup(600)
	v.add_child(m._label("What Do You Plant?", 27, PURPLE, HORIZONTAL_ALIGNMENT_CENTER))
	var like := PackedInt32Array()
	var party := PackedInt32Array()
	like.resize(FLAVOURS + 1)
	party.resize(FLAVOURS + 1)
	var chosen := game.party()
	for i in range(1, game.hero_count()):
		like[game.flavour_of(i)] += 1
		if i in chosen:
			party[game.flavour_of(i)] += 1
	var list: VBoxContainer = m.help_page._list(v)
	for b in game.berry_kinds():
		var box := PanelContainer.new()
		box.mouse_filter = Control.MOUSE_FILTER_PASS
		box.add_theme_stylebox_override("panel", m._box(m.ROW, 9, m.ROW_EDGE, 2, 8))
		list.add_child(box)
		var h := HBoxContainer.new()
		h.add_theme_constant_override("separation", 10)
		box.add_child(h)
		h.add_child(m._berry_picture(b, 44))
		var t := VBoxContainer.new()
		t.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		t.add_theme_constant_override("separation", -2)
		h.add_child(t)
		t.add_child(m._label("%s  ·  %s" % [game.berry_name(b), _hours(b)], 18, PURPLE))
		var text: Label = m._wrapped(game.berry_text(b), 15)
		text.horizontal_alignment = HORIZONTAL_ALIGNMENT_LEFT
		t.add_child(text)
		if b < FLAVOURS:
			t.add_child(m._label("Liked By %d, %d In Your Party" % [like[b], party[b]], 15, GREEN))
		var plant: Button = m._popup_button(h, "Plant", Color("#4caf50"), func() -> void:
			if game.plant(k, b):
				m.sounds.play("click")
			m._close_popup()
			refresh())
		plant.size_flags_horizontal = Control.SIZE_SHRINK_END
		plant.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		plant.custom_minimum_size.x = 92
		plant.mouse_filter = Control.MOUSE_FILTER_PASS
	m._popup_button(v, "Not Now", Color("#6b4a2b"), m._close_popup)


## "4 Hours", or the exact time once a Power Herb makes it shorter.
func _hours(b: int) -> String:
	var n := game.berry_hours(b)
	if game.berry_time() < 1.0:
		return m._clock_long(n * 3600.0 * game.berry_time())
	return "%d Hour%s" % [n, "" if n == 1 else "s"]
