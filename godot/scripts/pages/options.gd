extends RefCounted
## The options window: sound, how the game works, statistics, save codes and starting over.

const PURPLE := Color("#6a2c91")
const BACKUP := "user://save-backup.json"
const MARK := "ERIN1-"

var m: Control
var game: IncrementalGame
var _over: Button
var _sure := false
var _box: TextEdit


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

	var learn := HBoxContainer.new()
	learn.add_theme_constant_override("separation", 8)
	v.add_child(learn)
	m._popup_button(learn, "How It Works", Color("#4caf50"), m.help_page.open)
	m._popup_button(learn, "Key Items", Color("#b8860b"), m.help_page.open_key_items)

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

	var saves := HBoxContainer.new()
	saves.add_theme_constant_override("separation", 8)
	v.add_child(saves)
	m._popup_button(saves, "Copy Save Code", Color("#3aa0e8"), show_code)
	m._popup_button(saves, "Load Save Code", Color("#3aa0e8"), ask_code)
	var last := HBoxContainer.new()
	last.add_theme_constant_override("separation", 8)
	v.add_child(last)
	_over = m._popup_button(last, "Start Over", Color("#a33a2c"), _start_over)
	if FileAccess.file_exists(BACKUP):
		m._popup_button(last, "Undo Last Load Or Start Over", Color("#8a5a2b"), _undo)
	m._popup_button(last, "Close", Color("#6b4a2b"), m._close_popup)


# ----- save codes -----

func code() -> String:
	return MARK + Marshalls.raw_to_base64(m._save_text().to_utf8_buffer().compress(FileAccess.COMPRESSION_GZIP))


## The save inside a code, or "" if it is not one.
static func read(text: String) -> String:
	var t := text.strip_edges().replace("\n", "").replace(" ", "")
	if not t.begins_with(MARK):
		return ""
	var raw := Marshalls.base64_to_raw(t.trim_prefix(MARK))
	if raw.size() < 20 or raw[0] != 0x1f or raw[1] != 0x8b:
		return ""
	return raw.decompress_dynamic(20_000_000, FileAccess.COMPRESSION_GZIP).get_string_from_utf8()


func show_code() -> void:
	if OS.has_feature("web"):
		_web_window("Your save code. Keep it somewhere safe, or load it on another device.", code(), false)
		return
	var v: VBoxContainer = m._popup(540)
	v.add_child(m._label("Your Save Code", 26, PURPLE, HORIZONTAL_ALIGNMENT_CENTER))
	_text_box(v, code())
	var h := HBoxContainer.new()
	h.add_theme_constant_override("separation", 8)
	v.add_child(h)
	m._popup_button(h, "Copy", Color("#3aa0e8"), func() -> void:
		DisplayServer.clipboard_set(_box.text)
		m._close_popup()
		m._toast("Copied!"))
	m._popup_button(h, "Close", Color("#6b4a2b"), m._close_popup)


func ask_code() -> void:
	if OS.has_feature("web"):
		_web_window("Paste your save code here. It replaces the game in this browser.", "", true)
		return
	var v: VBoxContainer = m._popup(540)
	v.add_child(m._label("Load A Save Code", 26, PURPLE, HORIZONTAL_ALIGNMENT_CENTER))
	v.add_child(m._wrapped("Paste it here. It replaces the game on this device.", 17))
	_text_box(v, "")
	var h := HBoxContainer.new()
	h.add_theme_constant_override("separation", 8)
	v.add_child(h)
	m._popup_button(h, "Load", Color("#4caf50"), func() -> void: load_code(_box.text))
	m._popup_button(h, "Close", Color("#6b4a2b"), m._close_popup)


func _text_box(v: Control, text: String) -> void:
	_box = TextEdit.new()
	_box.custom_minimum_size = Vector2(0, 160)
	_box.wrap_mode = TextEdit.LINE_WRAPPING_BOUNDARY
	_box.add_theme_font_size_override("font_size", 14)
	_box.text = text
	v.add_child(_box)


func load_code(text: String) -> bool:
	var save := read(text)
	if save == "" or not m._can_load(save):
		m._toast("That is not a save code. Copy all of it and try again.", 4.0)
		return false
	_back_up()
	m._load_text(save)
	m._close_popup()
	m._toast("Your save is loaded. Welcome back!", 4.0)
	return true


## On the website a real text box from the browser is used, so copying and pasting work everywhere, phones too.
func _web_window(title: String, text: String, asks: bool) -> void:
	m._close_popup()
	JavaScriptBridge.eval("""
	(function(title, text, asks) {
		var old = document.getElementById('erin-save'); if (old) old.remove();
		window.erinCode = '';
		var shade = document.createElement('div'); shade.id = 'erin-save';
		shade.style.cssText = 'position:fixed;inset:0;background:rgba(0,0,0,.65);display:flex;align-items:center;justify-content:center;z-index:99;font-family:sans-serif';
		var box = document.createElement('div');
		box.style.cssText = 'background:#fbe7b8;border:4px solid #d9a441;border-radius:14px;padding:18px;width:min(560px,90vw);box-sizing:border-box;color:#3b2410';
		var p = document.createElement('p'); p.textContent = title; p.style.cssText = 'margin:0 0 10px;font-size:17px';
		var area = document.createElement('textarea'); area.value = text; area.id = 'erin-code'; area.readOnly = !asks;
		area.style.cssText = 'width:100%%;height:170px;box-sizing:border-box;font:13px monospace;border-radius:8px;border:2px solid #c8922e;padding:8px;user-select:text;-webkit-user-select:text';
		var row = document.createElement('div'); row.style.cssText = 'display:flex;gap:8px;margin-top:10px';
		function button(name, colour, act) {
			var b = document.createElement('button'); b.textContent = name; b.id = 'erin-' + name.toLowerCase().replace(/ /g, '-');
			b.style.cssText = 'flex:1;padding:12px 4px;font-size:16px;font-weight:bold;color:#fff;border:0;border-radius:10px;cursor:pointer;background:' + colour;
			b.onclick = act; row.appendChild(b); return b;
		}
		if (asks) {
			button('Load', '#4caf50', function() { window.erinCode = area.value; shade.remove(); });
		} else {
			var copy = button('Copy', '#3aa0e8', function() {
				area.focus(); area.select();
				var done = function() { copy.textContent = 'Copied!'; };
				if (navigator.clipboard && navigator.clipboard.writeText) { navigator.clipboard.writeText(area.value).then(done, function() { document.execCommand('copy'); done(); }); }
				else { document.execCommand('copy'); done(); }
			});
			button('Save As File', '#3aa0e8', function() {
				var a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([area.value], {type: 'text/plain'}));
				a.download = 'erins-first-incremental-save.txt'; a.click();
			});
		}
		button('Close', '#6b4a2b', function() { shade.remove(); });
		['keydown', 'keyup', 'keypress', 'paste', 'copy', 'pointerdown', 'mousedown', 'touchstart'].forEach(function(e) { shade.addEventListener(e, function(x) { x.stopPropagation(); }); });
		box.append(p, area, row); shade.appendChild(box); document.body.appendChild(shade); area.focus();
	})(%s, %s, %s)
	""" % [JSON.stringify(title), JSON.stringify(text), "true" if asks else "false"], true)
	if asks:
		_wait_for_code()


func _wait_for_code() -> void:
	while bool(JavaScriptBridge.eval("!!document.getElementById('erin-save')", true)):
		await m.get_tree().create_timer(0.2).timeout
	var text = JavaScriptBridge.eval("window.erinCode || ''", true)
	if typeof(text) == TYPE_STRING and text != "":
		load_code(text)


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
