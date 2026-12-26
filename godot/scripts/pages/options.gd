extends RefCounted
## The options window: sound, how the game works, statistics and starting over.

const PURPLE := Color("#6a2c91")
const BACKUP := "user://save-backup.json"

var m: Control
var game: IncrementalGame
var _over: Button
var _sure := false


func _init(main: Control) -> void:
	m = main
	game = main.game


func open() -> void:
	_sure = false
	var v: VBoxContainer = m._popup(540)
	v.add_child(m._label("Options", 28, PURPLE, HORIZONTAL_ALIGNMENT_CENTER))
	var sound := HBoxContainer.new()
	sound.add_theme_constant_override("separation", 12)
	v.add_child(sound)
	sound.add_child(m._label("Sound", 20))
	var slider := HSlider.new()
	slider.max_value = 1.0
	slider.step = 0.05
	slider.value = m.sounds.volume
	slider.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	slider.custom_minimum_size.y = 34
	sound.add_child(slider)
	var how_loud: Label = m._label("", 20, m.INK, HORIZONTAL_ALIGNMENT_RIGHT)
	how_loud.custom_minimum_size.x = 60
	sound.add_child(how_loud)
	var tell := func(x: float) -> void: how_loud.text = "Off" if x <= 0.0 else "%d%%" % roundi(x * 100.0)
	tell.call(slider.value)
	slider.value_changed.connect(func(x: float) -> void:
		m.sounds.set_volume(x)
		tell.call(x)
		m.sounds.play("learn"))

	m._popup_button(v, "How It Works", Color("#4caf50"), m.help_page.open)

	v.add_child(m._label("Statistics", 21, PURPLE, HORIZONTAL_ALIGNMENT_CENTER))
	var table := GridContainer.new()
	table.columns = 4
	table.add_theme_constant_override("h_separation", 10)
	table.add_theme_constant_override("v_separation", 2)
	v.add_child(table)
	var s := game.statistics()
	for line in [["Time Played", m._long_time(s["seconds"])], ["Best Zone Ever", game.format_number(s["best"])], ["Wins", game.format_number(s["wins"])],
			["Big Ones Beaten", game.format_number(s["bosses"])], ["Gold Earned", game.format_number(s["gold"])], ["Ascensions", game.format_number(s["ascensions"])],
			["Badges And Ribbons", game.format_number(s["badges"])], ["Battle Points", game.format_number(s["points"])], ["Shinies Found", game.format_number(s["shinies"])],
			["Registered", game.format_number(game.registered())]]:
		var l: Label = m._label(line[0], 16, m.SOFT_INK)
		l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		table.add_child(l)
		var x: Label = m._label(line[1], 16, m.INK, HORIZONTAL_ALIGNMENT_RIGHT)
		x.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		table.add_child(x)

	var last := HBoxContainer.new()
	last.add_theme_constant_override("separation", 8)
	v.add_child(last)
	_over = m._popup_button(last, "Start Over", Color("#a33a2c"), _start_over)
	if FileAccess.file_exists(BACKUP):
		m._popup_button(last, "Undo Last Start Over", Color("#8a5a2b"), _undo)
	m._popup_button(last, "Close", Color("#6b4a2b"), m._close_popup)


# ----- starting over -----

func _back_up() -> void:
	var f := FileAccess.open(BACKUP, FileAccess.WRITE)
	if f:
		f.store_string(m._save_text())


func _start_over() -> void:
	if not _sure:
		_sure = true
		_over.text = "Really? Press Again"
		return
	_back_up()
	game.reset()
	m._close_popup()
	m._redraw_everything()
	m._save()
	m._toast("A new journey begins! Options can undo this once.", 5.0)


func _undo() -> void:
	var text := FileAccess.get_file_as_string(BACKUP)
	if not m._can_load(text):
		return
	_back_up()
	m._load_text(text)
	m._close_popup()
	m._toast("Your earlier game is back.", 4.0)
