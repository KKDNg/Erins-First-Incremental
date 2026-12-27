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
## Names of the Trainer's upgrades, one every 1,000 levels.
const TRAINER_BOOSTS := ["Running Shoes", "Town Map", "Old Rod", "Bicycle", "Good Rod", "Exp. Share", "Super Rod", "Itemfinder", "Vs. Seeker", "Poké Flute", "Silph Scope", "Coin Case", "S.S. Ticket"]
const ITEM_COLOURS := [Color("#b0427a"), Color("#c98a12"), Color("#7d8894"), Color("#4d9e57"), Color("#c2502e"), Color("#5a8f2e"), Color("#3f79c9"), Color("#8c3b2e"), Color("#5fa35a"), Color("#b58a2a"), Color("#8b8f98"), Color("#a8324a"), Color("#4f6fb0"), Color("#3a8fd0")]
const Upgrades := preload("res://scripts/upgrades.gd")
const PLACES := ["Meadow Road", "Cinder Flats", "Brine Shore", "Thunder Ridge", "Greenmeadow", "Frost Hollow",
	"Dojo Steps", "Murk Bog", "Dune Sea", "Sky Ledge", "Dream Garden", "Hive Woods", "Grumble Caves",
	"Hushwood", "Wyrm Peak", "Shadow Alley", "Iron Works", "Fairy Glade"]
const Badge := preload("res://scripts/badge.gd")
const ShinyBall := preload("res://scripts/shiny_ball.gd")
const Icons := preload("res://scripts/icons.gd")
const JobsPage := preload("res://scripts/pages/jobs.gd")
const DexPage := preload("res://scripts/pages/dex.gd")
const Options := preload("res://scripts/pages/options.gd")
const PartnerPage := preload("res://scripts/pages/partner.gd")
const CardPage := preload("res://scripts/pages/card.gd")
const QuizPage := preload("res://scripts/pages/quiz.gd")
const ReadyPage := preload("res://scripts/pages/ready.gd")
const HelpPage := preload("res://scripts/pages/help.gd")
const PickPage := preload("res://scripts/pages/pick.gd")
const KeysPage := preload("res://scripts/pages/keys.gd")
const BerriesPage := preload("res://scripts/pages/berries.gd")
const TOWER := 9  # the Battle Tower, as a region
const UPRIGHT := Vector2i(600, 1066)
const GYMS := 8
const LEAGUE := 13  # trainers in a region: 8 gyms, 4 Elite Four, 1 Champion
const CHAMPION := 12
const ABILITY := -2  # stands for the ability in a row of upgrades
const MASTER := -3  # and this for the boost at level 1000
const NATURE := -4  # and this for its nature
const PLATE := 3  # the held item that is for one type
const STELLAR := 18  # the skill that boosts everyone

@onready var game: IncrementalGame = $Game

var qty_index := 0
var _save_timer := 0.0
var _row_timer := 0.0
var _clock_at := 0.0  # real time of the last frame, to notice time away
var _strip_zone := 0  # zone the strip was last drawn for
var _strip_battle := false  # it shows a battle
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
var roamer_button: Button  # a roaming legendary is waiting
var roamer_picture: TextureRect
var roamer_label: Label
var _roamer_shown := 0
var gear_button: Button
var card_button: Button
var gift_button: Button  # mystery gifts are waiting
var gift_label: Label
var weather_box: PanelContainer
var weather_fx: Control
var _weather_shown := -2
var sounds: Node
var options: RefCounted
var partner_page: RefCounted
var help_page: RefCounted
var pick_page: RefCounted
var keys_page: Control
var berries_page: Control
var tab_keys: Button
var tab_berries: Button
var tabs: HFlowContainer
var _berries_ready := 0
var treat_box: PanelContainer  # berries that are working, under the weather
var _treats_shown := -1
var _treat_times: Array[Label] = []
var card_page: RefCounted
var quiz_page: RefCounted
var ready_page: RefCounted
var quiz_button: Button
var trainer_name := "Erin"
var popup: Control  # a window over the whole game, if one is open
var x_label: Label  # X Attack
var learn_button: Button
var tab_jobs: Button
var tab_dex: Button
var jobs_page: Control
var dex_page: Control
var _jobs_ready := -1
var tower_card: Control
var tower_parts := {}
var trainer_picture: TextureRect
var trainer_aside: TextureRect  # the same trainer, smaller, watching the battle
var strip: HBoxContainer
var fx_layer: Control
var toast_panel: PanelContainer
var toast_label: Label
var _toast_tween: Tween
var _quiet_until := 0  # no new hints before this time, after a message was pressed away
# Left side
var gold_label: Label
var dps_label: Label
var best_label: Label
var qty_row: HBoxContainer
var party_label: Label
var party_slots: Array[Dictionary] = []
var tab_items: Button
# Ascension page
var points_label: Label
var points_note: Label
var points_hint: Label
var waiting_label: Label
var ascend_button: Button
var item_rows: Array[Dictionary] = []
var plate_buttons: Array[Button] = []
var ask_box: Control  # the "are you sure" question
var qty_buttons: Array[Button] = []
var pages := {}  # "heroes", "gyms", "shiny" -> page control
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
var _waiting := {}  # Pokédex number -> small pictures to fill in once it has downloaded


func _ready() -> void:
	theme = _make_theme()
	sounds = preload("res://scripts/sounds.gd").new()
	add_child(sounds)
	options = Options.new(self)
	partner_page = PartnerPage.new(self)
	card_page = CardPage.new(self)
	quiz_page = QuizPage.new(self)
	ready_page = ReadyPage.new(self)
	help_page = HelpPage.new(self)
	pick_page = PickPage.new(self)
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
	if OS.has_feature("web"):
		_web_hooks()
	if game.partner() == 0:
		partner_page.open()


## For tools/web_check.mjs, which opens the finished website in a real browser: window.erinDo("state") and so on.
var _web_hook: JavaScriptObject
func _web_hooks() -> void:
	_web_hook = JavaScriptBridge.create_callback(func(args: Array) -> void:
		var out := ""
		match String(args[0]) if args.size() > 0 else "":
			"state":
				out = JSON.stringify({"zone": game.highest_zone(), "seconds": game.statistics()["seconds"], "fps": Engine.get_frames_per_second(), "gold": game.gold(), "monsters": game.hero_count(),
					"picture": creature.picture != null, "sounds": sounds.count(), "window": popup != null, "gear": _on_page(gear_button), "card": _on_page(card_button)})
			"close": _close_popup()
			"save":
				_save()
				out = "ok"
			"page":
				_show_page(String(args[1]))
		JavaScriptBridge.get_interface("window").erinSays = out)
	JavaScriptBridge.get_interface("window").erinDo = _web_hook
	JavaScriptBridge.eval("document.querySelector('canvas').focus()", true)  # or the first click is lost on doing that


## Where the middle of something is on the web page.
func _on_page(what: Control) -> Array:
	var at := get_viewport().get_final_transform() * what.get_global_rect().get_center() / float(JavaScriptBridge.eval("window.devicePixelRatio", true))
	return [at.x, at.y]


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
	# Keep text a readable size: design for 1280x720 sideways and UPRIGHT upright. Narrow, so it is big enough on a phone.
	var base := Vector2i(1280, 720) if wide else UPRIGHT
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
	# All eight tabs just fit in one row. With several numbers on them they may take two.
	for b: Button in tabs.get_children():
		b.add_theme_font_size_override("font_size", 15 if wide else 16)
		b.custom_minimum_size = Vector2(38, 44)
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
	var px := 42.0 if wide else floorf((UPRIGHT.x - 16.0 - 6.0 * (skills.columns - 1)) / skills.columns)
	for s in skill_slots:
		(s["button"] as Button).custom_minimum_size = Vector2(px, px if wide else minf(px, 52.0))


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
	var gear := Button.new()
	gear.custom_minimum_size = Vector2(44, 44)
	gear.size_flags_horizontal = Control.SIZE_SHRINK_END
	gear.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	gear.tooltip_text = "Options, How It Works And Statistics"
	gear_button = gear
	for look in ["normal", "hover", "pressed"]:
		gear.add_theme_stylebox_override(look, _box(Color("#3a2410") if look != "hover" else Color("#5c3612"), 10, Color("#6b4a2b"), 2, 0))
	var wheel := Icons.make("gear", 28, Color("#e8c98a"))
	wheel.position = Vector2(8, 8)
	gear.add_child(wheel)
	gear.pressed.connect(func() -> void: options.open())
	gold_box.add_child(gear)
	var id_card := gear.duplicate(0) as Button
	for c in id_card.get_children():
		id_card.remove_child(c)
		c.free()
	id_card.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	id_card.tooltip_text = "Trainer Card, Medals And Hall Of Fame"
	card_button = id_card
	var small_card := Icons.make("card", 28, Color("#e8c98a"))
	small_card.position = Vector2(8, 8)
	id_card.add_child(small_card)
	id_card.pressed.connect(func() -> void: card_page.open())
	gold_box.add_child(id_card)
	var gh := HBoxContainer.new()
	gh.alignment = BoxContainer.ALIGNMENT_CENTER
	gh.add_theme_constant_override("separation", 12)
	gh.mouse_filter = Control.MOUSE_FILTER_IGNORE  # it lies over the two buttons
	gold_box.add_child(gh)
	var coin := Panel.new()
	coin.custom_minimum_size = Vector2(40, 40)
	coin.add_theme_stylebox_override("panel", _box(GOLD, 20, Color("#b8860b"), 4))
	coin.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	coin.mouse_filter = Control.MOUSE_FILTER_IGNORE
	gh.add_child(coin)
	gold_label = _label("0", 44, Color.WHITE, HORIZONTAL_ALIGNMENT_LEFT, 6)
	gh.add_child(gold_label)

	# Tabs and buy amount
	tabs = HFlowContainer.new()
	tabs.add_theme_constant_override("h_separation", 3)
	tabs.add_theme_constant_override("v_separation", 4)
	left.add_child(tabs)
	tab_heroes = _tab(tabs, "Monsters", "heroes")
	tab_gyms = _tab(tabs, "Gyms", "gyms")
	tab_jobs = _tab(tabs, "Jobs", "jobs")
	tab_berries = _tab(tabs, "Berries", "berries")
	tab_dex = _tab(tabs, "Dex", "dex")
	tab_shiny = _tab(tabs, "Shiny", "shiny")
	tab_keys = _tab(tabs, "Key Items", "keys")
	tab_items = _tab(tabs, "Ascend", "items")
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
	learn_button = Button.new()
	learn_button.custom_minimum_size = Vector2(0, 32)
	learn_button.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	learn_button.add_theme_font_size_override("font_size", 15)
	learn_button.tooltip_text = "Buy Every Upgrade You Can Afford, The Cheapest First"
	learn_button.visible = false
	_style_button(learn_button, Color("#2e8b46"), Color("#ffd447"), 8)
	learn_button.pressed.connect(func() -> void:
		var n := game.learn_all()
		if n > 0:
			sounds.play("learn")
			_toast("%d upgrade%s learned!" % [n, "" if n == 1 else "s"])
		_refresh_rows())
	totals.add_child(learn_button)
	x_label = _label("", 17, Color("#c2372b"), HORIZONTAL_ALIGNMENT_RIGHT)
	x_label.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	x_label.visible = false
	totals.add_child(x_label)
	best_label = _label("", 20, INK, HORIZONTAL_ALIGNMENT_RIGHT)
	best_label.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	totals.add_child(best_label)
	# How many levels to buy at once, for monsters and held items
	qty_row = HBoxContainer.new()
	qty_row.add_theme_constant_override("separation", 4)
	sv.add_child(qty_row)
	for i in QTYS.size():
		var b := Button.new()
		b.text = QTY_LABELS[i]
		b.custom_minimum_size = Vector2(50, 36)
		b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		b.add_theme_font_size_override("font_size", 16)
		b.pressed.connect(func() -> void:
			qty_index = i
			_refresh_qty()
			_refresh_rows()
			_refresh_items())
		qty_row.add_child(b)
		qty_buttons.append(b)
	jobs_page = JobsPage.new()
	jobs_page.setup(self)
	dex_page = DexPage.new()
	dex_page.setup(self)
	keys_page = KeysPage.new()
	keys_page.setup(self)
	berries_page = BerriesPage.new()
	berries_page.setup(self)
	pages = {"heroes": _build_heroes_page(), "gyms": _build_gyms_page(), "jobs": jobs_page, "berries": berries_page, "dex": dex_page, "shiny": _build_shiny_page(), "keys": keys_page, "items": _build_items_page()}
	for p in pages.values():
		p.size_flags_vertical = Control.SIZE_EXPAND_FILL
		sv.add_child(p)
	_refresh_qty()
	_show_page("heroes")


func _refresh_qty() -> void:
	for i in qty_buttons.size():
		_style_button(qty_buttons[i], Color("#c07a2c") if i == qty_index else Color("#6b4a2b"), Color("#3a2410"))


func _tab(parent: Control, text: String, name_: String) -> Button:
	var b := Button.new()
	b.text = text
	b.pressed.connect(func() -> void: _show_page(name_))
	parent.add_child(b)
	return b


func _show_page(name_: String) -> void:
	page = name_
	for k in pages:
		pages[k].visible = k == name_
	qty_row.visible = name_ in ["heroes", "items"]
	if name_ == "gyms":
		region_shown = game.region()
		_rebuild_gyms()
	elif name_ == "shiny":
		shiny_region = game.region()
		_rebuild_shiny()
	elif name_ == "items":
		_refresh_items()
	elif name_ == "jobs":
		jobs_page.refresh()
	elif name_ == "dex":
		dex_page.open()
	elif name_ == "keys":
		keys_page.refresh()
	elif name_ == "berries":
		berries_page.refresh()
	if name_ != "heroes":
		learn_button.visible = false
	_refresh_tabs()


## The page you are on is lighter. Gyms turns gold and shows a number when someone can be challenged.
func _refresh_tabs() -> void:
	var on := Color("#c07a2c")
	var off := Color("#6b4a2b")
	var edge := Color("#5c3612")
	_style_button(tab_heroes, on if page == "heroes" else off, edge, 7)
	_style_button(tab_dex, on if page == "dex" else off, edge, 7)
	_style_button(tab_shiny, on if page == "shiny" else off, edge, 7)
	_style_button(tab_items, on if page == "items" else off, edge, 7)
	_style_button(tab_keys, on if page == "keys" else off, edge, 7)
	tab_keys.visible = game.has_key_items()
	tab_berries.visible = game.has_patch()
	_style_button(tab_berries, Color("#b8860b") if _berries_ready > 0 else (on if page == "berries" else off), GOLD if _berries_ready > 0 else edge, 7)
	var done := _jobs_ready > 0
	tab_jobs.visible = game.has_jobs()
	tab_jobs.text = "Jobs (%d)" % _jobs_ready if done else "Jobs"
	_style_button(tab_jobs, Color("#b8860b") if done else (on if page == "jobs" else off), GOLD if done else edge, 7)
	var ready := _gyms_ready > 0
	tab_gyms.text = "Gyms (%d)" % _gyms_ready if ready else "Gyms"
	_style_button(tab_gyms, Color("#b8860b") if ready else (on if page == "gyms" else off), GOLD if ready else edge, 7)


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
	var bar := HBoxContainer.new()
	bar.add_theme_constant_override("separation", 5)
	v.add_child(bar)
	party_label = _label("", 16, Color("#6a2c91"))
	party_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	party_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	party_label.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	bar.add_child(party_label)
	for k in game.party_size():
		var slot := Button.new()
		slot.custom_minimum_size = Vector2(48, 48)
		slot.pressed.connect(func() -> void: _on_party_slot(k))
		var pic := _picture(42)
		pic.position = Vector2(3, 3)
		pic.size = Vector2(42, 42)
		slot.add_child(pic)
		bar.add_child(slot)
		party_slots.append({"button": slot, "picture": pic})
	var best := Button.new()
	best.text = "Best"
	best.custom_minimum_size = Vector2(54, 48)
	best.add_theme_font_size_override("font_size", 15)
	best.tooltip_text = "Fill Your Party With The Strongest Against The One In Front Of You"
	_style_button(best, Color("#6a2c91"), Color("#4a1f73"), 4)
	best.pressed.connect(_on_best_party)
	bar.add_child(best)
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
			_flash(rows[i]["picture"])
	_refresh_rows()
	if added and at_end:  # do not pull the list away from someone reading further up
		_scroll_to_newest()


## A white light that fades, over a monster that just evolved.
func _flash(over: Control) -> void:
	var light := Panel.new()
	light.add_theme_stylebox_override("panel", _box(Color.WHITE, 40))
	light.mouse_filter = Control.MOUSE_FILTER_IGNORE
	light.set_anchors_preset(Control.PRESET_FULL_RECT)
	over.add_child(light)
	light.pivot_offset = Vector2(31, 31)
	var t := create_tween().set_parallel()
	t.tween_property(light, "modulate:a", 0.0, 1.2)
	t.tween_property(light, "scale", Vector2(1.6, 1.6), 1.2)
	t.chain().tween_callback(light.queue_free)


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
	var name_l := _label(game.name_of(number), 22, Color("#6a2c91"))
	top.add_child(name_l)
	var shiny_tag := ShinyBall.new()
	shiny_tag.setup(20)
	top.add_child(shiny_tag)
	for ty in game.hero_types(i):
		var icon := _type_icon(ty, 22)
		icon.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		top.add_child(icon)
	var virus := _label("PKRS", 13, Color("#d13a8a"))
	virus.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	virus.mouse_filter = Control.MOUSE_FILTER_PASS
	virus.tooltip_text = "Pokérus: +50% Damage Until You Ascend"
	virus.visible = false
	var egg := HBoxContainer.new()
	egg.add_theme_constant_override("separation", 0)
	egg.mouse_filter = Control.MOUSE_FILTER_PASS
	egg.visible = false
	egg.add_child(Icons.make("egg", 20))
	var egg_times := _label("", 16, INK)
	egg.add_child(egg_times)
	_on_press(egg, func() -> void: _toast(egg.tooltip_text, 3.0))  # there is no hovering on a phone
	var level_l := _label("", 24, INK, HORIZONTAL_ALIGNMENT_RIGHT)
	level_l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	top.add_child(level_l)
	var detail := _label("", 17, SOFT_INK)
	detail.clip_text = true  # long text must not push the panel wider
	detail.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var low := HBoxContainer.new()
	low.add_theme_constant_override("separation", 6)
	low.mouse_filter = Control.MOUSE_FILTER_IGNORE
	low.add_child(detail)
	low.add_child(egg)
	low.add_child(virus)
	mid.add_child(low)

	# Its moves, as pictures. The names only show on mouse-over.
	var types := game.hero_types(i)
	var colour: Color = game.type_colour(types[0]) if types.size() > 0 else Color("#8a5a2b")
	var upgrades: Control = Upgrades.new()
	upgrades.describe = func(k: int) -> String: return _upgrade_text(i, k)
	upgrades.pressed.connect(func(k: int) -> void: _on_upgrade(i, k))
	mid.add_child(upgrades)

	var side := VBoxContainer.new()
	side.add_theme_constant_override("separation", 2)
	side.alignment = BoxContainer.ALIGNMENT_CENTER
	h.add_child(side)
	var picture := _picture(72 if number == 0 else 62)
	picture.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	side.add_child(picture)
	var party: Button = null
	if number == 0:
		picture.mouse_filter = Control.MOUSE_FILTER_PASS
		picture.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
		picture.gui_input.connect(func(e: InputEvent) -> void:
			if e is InputEventMouseButton and e.button_index == MOUSE_BUTTON_LEFT and not e.pressed:
				_on_partner())
	if number > 0:
		# This button puts the monster in the party or takes it out; so does pressing its picture
		party = Button.new()
		party.custom_minimum_size = Vector2(84, 30)
		party.add_theme_font_size_override("font_size", 15)
		party.mouse_filter = Control.MOUSE_FILTER_PASS
		party.pressed.connect(func() -> void: _on_party(i))
		side.add_child(party)
		picture.mouse_filter = Control.MOUSE_FILTER_PASS
		picture.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
		picture.gui_input.connect(func(e: InputEvent) -> void:
			if e is InputEventMouseButton and e.button_index == MOUSE_BUTTON_LEFT and not e.pressed \
					and Rect2(Vector2.ZERO, picture.size).has_point(e.position):
				_on_party(i))
	var mega: Button = null
	if number > 0:
		mega = Button.new()
		mega.text = "M"
		mega.add_theme_font_size_override("font_size", 15)
		mega.position = Vector2(42, -4)
		mega.size = Vector2(27, 27)
		mega.visible = false
		mega.pressed.connect(func() -> void: _on_mega(i))
		picture.add_child(mega)
	var round_px := 62 if number == 0 else 52
	var stand_in := _letter_badge(game.name_of(number).left(1), colour, round_px)
	picture.add_child(stand_in)
	if mega:
		picture.move_child(mega, -1)
	stand_in.position = Vector2(5, 5)
	stand_in.size = Vector2(round_px, round_px)

	return {"i": i, "number": number, "card": card, "buy": buy, "level": level_l, "detail": detail, "upgrades": upgrades,
		"picture": picture, "stand_in": stand_in, "colour": colour, "party": party, "party_look": -1, "mega": mega, "mega_look": -1, "name": name_l, "virus": virus, "egg": egg, "egg_times": egg_times, "eggs": 0,
		"tag": shiny_tag, "box": cb}


## The hero's upgrades: first one for everything its earlier forms could learn, if it evolved, then its own moves.
## The Trainer has its own: every one bought so far and the next, numbered from 0.
func _upgrade_ids(i: int) -> PackedInt32Array:
	if game.hero_number(i) == 0:
		return PackedInt32Array(range(game.trainer_boosts() + 1))
	var ids := game.hero_moves(i)
	if game.inherited_moves(i) > 0:
		ids.insert(0, -1)
	ids.insert(0, NATURE)
	ids.insert(0, ABILITY)
	ids.append(MASTER)
	return ids


func _upgrade_text(i: int, k: int) -> String:
	var ids := _upgrade_ids(i)
	if k >= ids.size():
		return ""
	var m := ids[k]
	if game.hero_number(i) == 0:
		var status := "Learned"
		if m >= game.trainer_boosts():
			var at := game.trainer_boost_level(m)
			status = "Price %s" % game.format_price(game.trainer_boost_price(m)) if game.hero_level(i) >= at else "Needs Level %d" % at
		return "%s\n%s\n%s" % [TRAINER_BOOSTS[m] if m < TRAINER_BOOSTS.size() else "Training %d" % (m + 1), game.trainer_boost_text(), status]
	if m == ABILITY:
		var number := game.hero_number(i)
		return "%s (Ability)\n%s\n%s" % [game.ability_name(number), game.ability_text(number), "Working Now" if game.ability_works(i) else "Not Working Right Now"]
	if m == NATURE:
		var f := game.flavour_of(i)
		return "%s Nature\n%s\n%s" % [game.nature_name(i), game.nature_text(i), "Likes %s Berries" % game.flavour_name(f) if f < 5 else "Likes No Berries"]
	if m == MASTER:
		var there := game.hero_level(i) >= game.master_level()
		return "Level %d\nx%d Damage\n%s" % [game.master_level(), game.master_boost(), "Reached" if there else "Comes By Itself At That Level"]
	if m < 0:
		var n := game.inherited_moves(i)
		return "Evolution\nKnows %s Its Earlier Forms Could Learn" % ("The 1 Move" if n == 1 else "All %d Moves" % n)
	var state := "Learned"
	if not game.knows_move(i, m):
		var level := game.move_level(i, m)
		state = "Price %s" % game.format_price(game.move_price(i, m)) if game.hero_level(i) >= level else "Needs Level %d" % level
	return "%s\n%s\n%s" % [game.move_name(m), game.move_text(i, m), state]


func _refresh_upgrades(row: Dictionary) -> void:
	var i: int = row["i"]
	var kinds := PackedInt32Array()
	var states := PackedInt32Array()
	if row["number"] == 0:
		for k in _upgrade_ids(i):
			kinds.append(Upgrades.Kind.TEAM)
			if k < game.trainer_boosts():
				states.append(Upgrades.State.LEARNED)
			elif game.can_buy_trainer_boost():
				states.append(Upgrades.State.READY)
			else:
				states.append(Upgrades.State.SAVING if game.hero_level(i) >= game.trainer_boost_level(k) else Upgrades.State.LOCKED)
		row["upgrades"].show_upgrades(kinds, states)
		return
	for m in _upgrade_ids(i):
		if m == ABILITY:
			kinds.append(Upgrades.Kind.ABILITY)
			states.append(Upgrades.State.LEARNED if game.ability_works(i) else Upgrades.State.SAVING)
			continue
		if m == NATURE:
			var f := game.flavour_of(i)
			kinds.append(Upgrades.Kind.NATURE + f)
			states.append(Upgrades.State.READY if f < 5 and game.treat_left(f) > 0.0 else Upgrades.State.PLAIN)  # it glows while a berry works
			continue
		if m == MASTER:
			kinds.append(Upgrades.Kind.MASTER)
			states.append(Upgrades.State.LEARNED if game.hero_level(i) >= game.master_level() else Upgrades.State.LOCKED)
			continue
		kinds.append(Upgrades.Kind.EVOLVED if m < 0 else (Upgrades.Kind.SAME_TYPE if game.move_same_type(i, m) else game.move_kind(m)))
		if m < 0 or game.knows_move(i, m):
			states.append(Upgrades.State.LEARNED)
		elif game.can_learn(i, m):
			states.append(Upgrades.State.READY)
		else:
			states.append(Upgrades.State.SAVING if game.hero_level(i) >= game.move_level(i, m) else Upgrades.State.LOCKED)
	row["upgrades"].show_upgrades(kinds, states)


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
	elif game.partner() > 0:
		tex = _creature_texture(game.partner(), game.is_shiny(game.partner()))
		row["picture"].tooltip_text = "Your Partner: %s Monsters +%d%% Damage" % [game.type_name(game.partner_type()), game.partner_percent()]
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
	tower_card = _build_tower()
	v.add_child(tower_card)
	gym_list = _scroll_list(v)[1]
	return v


## The Battle Tower, once the first Champion is beaten: one floor after another, for Battle Points.
func _build_tower() -> Control:
	var card := PanelContainer.new()
	card.add_theme_stylebox_override("panel", _box(Color("#d9c7f0"), 10, Color("#7a3fb0"), 2, 8))
	card.visible = false
	var h := HBoxContainer.new()
	h.add_theme_constant_override("separation", 8)
	card.add_child(h)
	var about := VBoxContainer.new()
	about.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	about.add_theme_constant_override("separation", -2)
	h.add_child(about)
	var title := _label("", 19, Color("#4a1f73"))
	about.add_child(title)
	var pay := _label("", 15, Color("#1e7e3e"))
	about.add_child(pay)
	var team := HBoxContainer.new()
	team.add_theme_constant_override("separation", 2)
	h.add_child(team)
	var b := Button.new()
	b.text = "Battle"
	b.custom_minimum_size = Vector2(90, 44)
	b.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	_style_button(b, Color("#d9532c"), GOLD)
	b.pressed.connect(func() -> void: ready_page.open(TOWER, 0))
	h.add_child(b)
	tower_parts = {"title": title, "pay": pay, "team": team, "button": b, "floor": -1}
	return card


func _refresh_tower() -> void:
	tower_card.visible = game.has_tower()
	if not tower_card.visible:
		return
	tower_parts["button"].disabled = game.in_battle()
	var floor_ := game.tower_floors() + 1
	if tower_parts["floor"] == floor_:
		return
	tower_parts["floor"] = floor_
	var points := game.tower_points()
	tower_parts["title"].text = "Battle Tower  ·  Floor %d" % floor_
	tower_parts["pay"].text = "%s%s Battle Point%s" % ["Tower Tycoon: " if game.tower_tycoon() else "+", game.format_number(points), "" if points == 1.0 else "s"]
	for c in tower_parts["team"].get_children():
		c.queue_free()
	for n in game.tower_team():
		tower_parts["team"].add_child(_creature_picture(n, 40))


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
	# What the Champion gives you besides the trophy
	var gift := PanelContainer.new()
	var have := game.has_badge(r, CHAMPION)
	gift.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	gift.tooltip_text = "Press To See All Key Items"
	gift.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	gift.mouse_filter = Control.MOUSE_FILTER_PASS  # so dragging still scrolls on a phone
	gift.gui_input.connect(func(e: InputEvent) -> void:
		if e is InputEventMouseButton and not e.pressed and e.button_index == MOUSE_BUTTON_LEFT:
			_show_page("keys"))
	gift.add_theme_stylebox_override("panel", _box(Color("#ffe9a8") if have else ROW, 10, GOLD.darkened(0.2) if have else ROW_EDGE, 3 if have else 2, 8))
	grid.add_child(gift)
	var gv := VBoxContainer.new()
	gv.add_theme_constant_override("separation", 0)
	gift.add_child(gv)
	gv.add_child(_label("Your Key Item" if have else "Key Item From The Champion", 14, SOFT_INK))
	gv.add_child(_label(game.key_item_name(r), 18, Color("#6a2c91")))
	var what := _wrapped(game.key_item_text(r), 13)
	what.horizontal_alignment = HORIZONTAL_ALIGNMENT_LEFT
	what.add_theme_color_override("font_color", Color("#1e7e3e"))
	gv.add_child(what)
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
	badge.setup(game.region_name(r), game.trainer_prize(r, w), game.type_colour(kind) if kind >= 0 else GOLD, w, w == CHAMPION, _type_texture(kind) if kind >= 0 else null)
	h.add_child(badge)
	var about := VBoxContainer.new()
	about.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	about.add_theme_constant_override("separation", -3)
	h.add_child(about)
	for line in [[game.trainer_prize(r, w), 18, INK], ["%s, %s" % [game.trainer_name(r, w), game.trainer_place(r, w)], 14, SOFT_INK],
			[game.prize_text(r, w).replace("Everyone", "Team"), 13, Color("#1e7e3e")]]:
		var l := _label(line[0], line[1], line[2])
		l.clip_text = true
		about.add_child(l)
	var face := _trainer_texture(r, w)
	if face:
		badge.custom_minimum_size = Vector2(46, 46)
		var who := _picture(32)
		who.custom_minimum_size.y = 56
		who.texture = face
		h.add_child(who)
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
	v.add_child(_wrapped("Only Big final evolutions can be shiny, each family once per ascension. A shiny drops ten minutes of gold, and its family gets +100% damage every time. The ball counts how often you found it. Press one to hunt it.", 15))
	var list: VBoxContainer = _scroll_list(v)[1]
	shiny_grid = GridContainer.new()
	shiny_grid.columns = 4
	shiny_grid.add_theme_constant_override("h_separation", 6)
	shiny_grid.add_theme_constant_override("v_separation", 6)
	list.add_child(shiny_grid)
	return v


# ---------------------------------------------------------------- ascension and held items

func _build_items_page() -> Control:
	var v := VBoxContainer.new()
	v.add_theme_constant_override("separation", 4)
	var pools := HBoxContainer.new()
	pools.add_theme_constant_override("separation", 6)
	v.add_child(pools)
	var made: Array[Label] = []
	for title in ["Battle Points Owned", "Yours When You Ascend"]:
		var box := PanelContainer.new()
		box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		box.add_theme_stylebox_override("panel", _box(ROW, 10, ROW_EDGE, 2))
		pools.add_child(box)
		var b := VBoxContainer.new()
		b.add_theme_constant_override("separation", -4)
		box.add_child(b)
		b.add_child(_label(title, 15, SOFT_INK, HORIZONTAL_ALIGNMENT_CENTER))
		var number := _label("0", 30, Color("#6a2c91"), HORIZONTAL_ALIGNMENT_CENTER)
		b.add_child(number)
		var note := _label("", 14, Color("#1e7e3e"), HORIZONTAL_ALIGNMENT_CENTER)
		b.add_child(note)
		made.append_array([number, note])
	points_label = made[0]
	points_note = made[1]
	waiting_label = made[2]
	waiting_label.set_meta("note", made[3])
	ascend_button = Button.new()
	ascend_button.custom_minimum_size = Vector2(0, 44)
	ascend_button.pressed.connect(_ask_ascend)
	v.add_child(ascend_button)
	points_hint = _wrapped("", 15)
	v.add_child(points_hint)
	var list: VBoxContainer = _scroll_list(v)[1]
	for i in game.item_count():
		list.add_child(_build_item(i))
	return v


func _build_item(i: int) -> Control:
	var card := PanelContainer.new()
	var cb := _box(ROW, 10, ROW_EDGE, 2)
	cb.content_margin_left = 6
	cb.content_margin_right = 6
	card.add_theme_stylebox_override("panel", cb)
	var all := VBoxContainer.new()
	card.add_child(all)
	var h := HBoxContainer.new()
	h.add_theme_constant_override("separation", 10)
	all.add_child(h)
	var buy := Button.new()
	buy.custom_minimum_size = Vector2(126, 58)
	buy.clip_text = true
	buy.add_theme_font_size_override("font_size", 18)
	_style_button(buy, BLUE, BLUE_EDGE)
	buy.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	buy.pressed.connect(func() -> void:
		game.buy_item(i, QTYS[qty_index])
		_refresh_items()
		_refresh_rows())
	h.add_child(buy)
	var mid := VBoxContainer.new()
	mid.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	mid.add_theme_constant_override("separation", 0)
	h.add_child(mid)
	var top := HBoxContainer.new()
	mid.add_child(top)
	var title := _label("", 21, Color("#6a2c91"))
	top.add_child(title)
	var level := _label("", 21, INK, HORIZONTAL_ALIGNMENT_RIGHT)
	level.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	top.add_child(level)
	var text := _label("", 16, SOFT_INK)
	text.clip_text = true
	mid.add_child(text)
	var file := "res://items/%s.png" % Badge.file_key("Silk Scarf" if i == PLATE else game.item_name(i))
	if ResourceLoader.exists(file):
		var pic := _picture(50)
		pic.texture = load(file)
		h.add_child(pic)
	else:
		var letter := _letter_badge(game.item_name(i).left(1), ITEM_COLOURS[i], 46)
		letter.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		h.add_child(letter)
	if i == PLATE:
		# Pick the type it is for
		var types := HFlowContainer.new()
		types.add_theme_constant_override("h_separation", 3)
		types.add_theme_constant_override("v_separation", 3)
		all.add_child(types)
		for ty in STELLAR:
			var b := Button.new()
			b.custom_minimum_size = Vector2(27, 27)
			b.tooltip_text = game.type_name(ty)
			var icon := _type_icon(ty, 23)
			icon.position = Vector2(2, 2)
			icon.size = Vector2(23, 23)
			b.add_child(icon)
			b.pressed.connect(func() -> void:
				game.set_plate_type(ty)
				_refresh_items()
				_refresh_rows())
			types.add_child(b)
			plate_buttons.append(b)
	item_rows.append({"buy": buy, "title": title, "level": level, "text": text})
	return card


func _refresh_items() -> void:
	var own := game.points()
	var waiting := game.points_waiting()
	points_label.text = game.format_number(own)
	points_hint.text = "From zone 100 on, Big ones have a %d%% chance to carry more points, and roaming legendaries bring some too. Held items are yours for good." % roundi(game.points_chance())
	points_note.text = "Unspent: +%s%% Damage" % game.format_number(own * game.point_percent()) if own > 0.0 else "Unspent: +%d%% Damage Each" % int(game.point_percent())
	waiting_label.text = game.format_number(waiting)
	(waiting_label.get_meta("note") as Label).text = "Next One After Zone %d" % game.points_next_zone()
	ascend_button.disabled = waiting < 1.0 or game.in_battle()
	ascend_button.text = "Ascend For %s Battle Point%s" % [game.format_number(waiting), "" if waiting == 1.0 else "s"] if waiting >= 1.0 else "Beat Zone %d To Ascend" % game.points_next_zone()
	_style_button(ascend_button, Color("#7a3fb0"), GOLD)
	for i in item_rows.size():
		var r := item_rows[i]
		var n := game.item_levels_for(i, QTYS[qty_index])
		var price := game.item_price(i, QTYS[qty_index])
		var done := game.item_is_done(i)
		r["title"].text = game.item_name(i)
		r["level"].text = "Lvl %s" % game.format_number(game.item_level(i))
		r["text"].text = game.item_text(i, false) if game.item_level(i) > 0.0 else "%s/Lvl" % game.item_text(i, true)
		r["buy"].disabled = done or price > own
		r["buy"].text = "MAX" if done else "LVL UP%s\n%s BP" % ["" if n == 1.0 else " x" + game.format_number(n), game.format_number(price)]
	for ty in plate_buttons.size():
		var on := ty == game.plate_type()
		plate_buttons[ty].visible = game.type_visible(ty) or on
		for look in ["normal", "hover", "pressed"]:
			plate_buttons[ty].add_theme_stylebox_override(look, _box(GOLD if on else Color("#8a6a45"), 7, Color("#b8860b") if on else Color("#5c3612"), 2, 0))


## Make sure, because the journey starts again.
func _ask_ascend() -> void:
	if ask_box:
		return
	ask_box = ColorRect.new()
	ask_box.color = Color(0, 0, 0, 0.6)
	ask_box.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(ask_box)
	var middle := CenterContainer.new()
	middle.set_anchors_preset(Control.PRESET_FULL_RECT)
	ask_box.add_child(middle)
	var panel := PanelContainer.new()
	panel.custom_minimum_size = Vector2(520, 0)
	panel.add_theme_stylebox_override("panel", _box(PARCHMENT, 14, FRAME_EDGE, 4, 18))
	middle.add_child(panel)
	var v := VBoxContainer.new()
	v.add_theme_constant_override("separation", 12)
	panel.add_child(v)
	var n := game.points_waiting()
	v.add_child(_label("Ascend For %s Battle Point%s?" % [game.format_number(n), "" if n == 1.0 else "s"], 26, Color("#6a2c91"), HORIZONTAL_ALIGNMENT_CENTER))
	for line in ["You start again at zone 1 with only your Trainer. Gold, monsters, levels and upgrades are gone.",
			"You keep your badges, key items, shinies, Pokédex, medals, tower floors, held items and Battle Points. Then you choose a new partner."]:
		var l := _wrapped(line, 18)
		l.custom_minimum_size.x = 480
		v.add_child(l)
	var h := HBoxContainer.new()
	h.add_theme_constant_override("separation", 12)
	v.add_child(h)
	for choice in [["Not Yet", Color("#6b4a2b"), false], ["Ascend", Color("#7a3fb0"), true]]:
		var b := Button.new()
		b.text = choice[0]
		b.custom_minimum_size = Vector2(0, 50)
		b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		_style_button(b, choice[1], GOLD)
		b.pressed.connect(_answer_ascend.bind(choice[2]))
		h.add_child(b)


func _answer_ascend(yes: bool) -> void:
	ask_box.queue_free()
	ask_box = null
	var n := game.points_waiting()
	if not yes or not game.ascend():
		return
	sounds.play("evolve")
	_redraw_everything()
	_save()
	_toast("You ascended! %s Battle Point%s for held items." % [game.format_number(n), " is ready" if n == 1.0 else "s are ready"], 5.0)
	partner_page.open()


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
		var ball := ShinyBall.new()
		ball.setup(22)
		ball.position = Vector2(6, 6)
		cell.add_child(ball)
		shiny_cells.append({"number": first, "cell": cell, "picture": pic, "title": title, "state": state, "ball": ball, "now": ""})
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
		var times := game.times_shiny(first)
		c["ball"].show_times(times)
		if game.shiny_found(first):
			now = "Found"
		elif game.highest_zone() < zone:
			now = "Zone %d" % zone
		elif not game.in_battle() and not game.auto_advance() and game.zone() == zone:
			now = "Hunting..."
		elif times > 0:
			now = "Hunt Again"
		if c["now"] == now:
			continue
		c["now"] = now
		c["state"].text = now
		c["state"].add_theme_color_override("font_color", Color("#b8860b") if now == "Found" else (Color("#1e7e3e") if now.begins_with("Hunt") else SOFT_INK))
		var met := game.highest_zone() >= zone
		c["picture"].modulate = Color.WHITE if met else Color(0, 0, 0, 0.45)
		c["title"].text = game.name_of(first) if met else "?"
		c["cell"].disabled = not met or now == "Found"
		var look := _box(Color("#fff0b0") if now == "Found" else (ROW if met else Color("#dccba0")), 10, GOLD if now == "Found" else (GREEN if now == "Hunting..." else ROW_EDGE), 3 if now in ["Found", "Hunting..."] else 2, 2)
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
	var who := "all your monsters" if ty == STELLAR else "%s monsters" % game.type_name(ty)
	return "%s hit twice as hard for %d seconds." % [who, int(game.skill_duration())]


func _skill_help(ty: int) -> String:
	return "This unlocks with the last region." if ty == STELLAR else "Get a %s monster to unlock this skill." % game.type_name(ty)


## 3:04:05
func _clock_long(seconds: float) -> String:
	var s := ceili(seconds)
	return "%d:%02d:%02d" % [s / 3600, s / 60 % 60, s % 60]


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

	weather_fx = preload("res://scripts/weather_fx.gd").new()
	weather_fx.set_anchors_preset(Control.PRESET_FULL_RECT)
	stage.add_child(weather_fx)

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
	weather_box = PanelContainer.new()
	weather_box.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	weather_box.mouse_filter = Control.MOUSE_FILTER_PASS
	weather_box.visible = false
	top.add_child(weather_box)
	treat_box = PanelContainer.new()
	treat_box.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	treat_box.mouse_filter = Control.MOUSE_FILTER_PASS
	treat_box.visible = false
	treat_box.tooltip_text = "Berries That Are Working"
	var chip := _box(Color(0.08, 0.06, 0.1, 0.72), 13, Color(1, 1, 1, 0.25), 1)
	chip.content_margin_top = 1
	chip.content_margin_bottom = 1
	treat_box.add_theme_stylebox_override("panel", chip)
	top.add_child(treat_box)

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

	# Mystery gifts that are waiting. Press to open one.
	gift_button = Button.new()
	gift_button.offset_left = 12
	gift_button.offset_right = 92
	gift_button.offset_top = 188
	gift_button.offset_bottom = 278
	gift_button.visible = false
	gift_button.tooltip_text = "Mystery Gift: Press To Open"
	_style_button(gift_button, Color("#3f7d4e"), GOLD)
	gift_button.pressed.connect(_on_gift)
	var parcel := Icons.make("gift", 54)
	parcel.position = Vector2(13, 6)
	gift_button.add_child(parcel)
	gift_label = _label("", 15, Color.WHITE, HORIZONTAL_ALIGNMENT_CENTER, 4)
	gift_label.position = Vector2(0, 62)
	gift_label.size = Vector2(80, 24)
	gift_button.add_child(gift_label)
	stage.add_child(gift_button)

	# Who's That Pokémon?
	quiz_button = Button.new()
	quiz_button.offset_left = 12
	quiz_button.offset_right = 92
	quiz_button.offset_top = 286
	quiz_button.offset_bottom = 376
	quiz_button.visible = false
	quiz_button.tooltip_text = "Who's That Pokémon?"
	_style_button(quiz_button, Color("#2f62c4"), GOLD)
	quiz_button.pressed.connect(func() -> void: quiz_page.open())
	var mark := _label("?", 46, Color("#ffd447"), HORIZONTAL_ALIGNMENT_CENTER, 8)
	mark.position = Vector2(0, -2)
	mark.size = Vector2(80, 60)
	quiz_button.add_child(mark)
	var whos := _label("Who's That?", 13, Color.WHITE, HORIZONTAL_ALIGNMENT_CENTER, 4)
	whos.position = Vector2(0, 62)
	whos.size = Vector2(80, 24)
	quiz_button.add_child(whos)
	stage.add_child(quiz_button)

	# A roaming legendary that is near. Press it to fight.
	roamer_button = Button.new()
	roamer_button.anchor_left = 1.0
	roamer_button.anchor_right = 1.0
	roamer_button.offset_left = -132
	roamer_button.offset_right = -12
	roamer_button.offset_top = 188
	roamer_button.offset_bottom = 318
	roamer_button.visible = false
	roamer_button.tooltip_text = "A Roaming Legendary Is Near: Press To Fight"
	_style_button(roamer_button, Color("#5b2f8f"), GOLD)
	roamer_button.pressed.connect(_on_roamer)
	var rv := VBoxContainer.new()
	rv.set_anchors_preset(Control.PRESET_FULL_RECT)
	rv.alignment = BoxContainer.ALIGNMENT_CENTER
	rv.add_theme_constant_override("separation", 0)
	rv.mouse_filter = Control.MOUSE_FILTER_IGNORE
	roamer_button.add_child(rv)
	roamer_picture = _picture(72)
	roamer_picture.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	rv.add_child(roamer_picture)
	roamer_label = _label("", 15, Color.WHITE, HORIZONTAL_ALIGNMENT_CENTER, 4)
	rv.add_child(roamer_label)
	stage.add_child(roamer_button)

	# Optional: images/trainers/brock.png shows Brock while his battle is about to start.
	trainer_picture = _picture(0)
	trainer_picture.anchor_left = 0.25
	trainer_picture.anchor_right = 0.75
	trainer_picture.anchor_top = 0.24
	trainer_picture.anchor_bottom = 0.74
	trainer_picture.visible = false
	stage.add_child(trainer_picture)
	trainer_aside = _picture(0)
	trainer_aside.anchor_left = 0.01
	trainer_aside.anchor_right = 0.24
	trainer_aside.anchor_top = 0.34
	trainer_aside.anchor_bottom = 0.72
	trainer_aside.visible = false
	stage.add_child(trainer_aside)
	stage.move_child(trainer_aside, creature.get_index())

	# Press the creature or its types to read about it: what it is weak to and so on
	var about := Button.new()
	about.anchor_left = 0.3
	about.anchor_right = 0.7
	about.anchor_top = 0.3
	about.anchor_bottom = 0.88
	about.tooltip_text = "Press To Read About It"
	about.focus_mode = Control.FOCUS_NONE
	for look in ["normal", "hover", "pressed"]:
		about.add_theme_stylebox_override(look, StyleBoxEmpty.new())
	about.pressed.connect(func() -> void: dex_page.show_entry(game.monster_dex_number()))
	stage.add_child(about)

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
	toast_panel.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	_on_press(toast_panel, func() -> void:
		_hide_toast()
		_quiet_until = Time.get_ticks_msec() + 10000)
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
		sounds.play("click")
		card.modulate = Color(1.2, 1.2, 1.0)
		create_tween().tween_property(card, "modulate", Color.WHITE, 0.3)
		_handle_events()
		_refresh_rows()


func _on_skill(ty: int) -> void:
	var type_name := game.type_name(ty)
	if game.use_skill(ty):
		sounds.play("skill")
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


## Buy an upgrade by clicking its picture. If you can't have it yet, say what it is, as a phone has no mouse-over.
func _on_upgrade(i: int, k: int) -> void:
	var ids := _upgrade_ids(i)
	if k >= ids.size():
		return
	var bought := false
	if game.hero_number(i) == 0:
		bought = k == game.trainer_boosts() and game.buy_trainer_boost()
	elif ids[k] >= 0:
		bought = game.learn(i, ids[k])
	if bought:
		sounds.play("learn")
	else:
		_toast(_upgrade_text(i, k))
	_refresh_rows()


func _on_party(i: int) -> void:
	if game.toggle_party(i):
		sounds.play("click")
	elif game.is_away(i):
		_toast("%s is at work. See Jobs." % game.name_of(game.hero_number(i)))
	else:
		_toast("You can't change your party during a battle." if game.in_battle() else "Your party is full. Press one of the %d at the top to take it out." % game.party_size())
	_refresh_rows()


func _on_best_party() -> void:
	if game.best_party():
		sounds.play("click")
		_toast("Your strongest six against %s." % game.name_of(game.monster_dex_number()))
	else:
		_toast("You can't change your party during a battle." if game.in_battle() else "You have no monsters with a level yet.")
	_refresh_rows()


## Mega Evolve this monster, or turn it back.
func _on_mega(i: int) -> void:
	var name_ := game.name_of(game.hero_number(i))
	if not game.toggle_mega(i):
		_toast("%s can't Mega Evolve right now." % name_)
	elif game.is_mega(i):
		sounds.play("evolve")
		_toast("%s Mega Evolved! x%d damage, %s at a time." % [name_, game.mega_boost(), "one monster" if game.megas_at_once() == 1 else "two monsters"], 3.0)
	_refresh_rows()


func _refresh_mega(r: Dictionary) -> void:
	var b: Button = r["mega"]
	if b == null:
		return
	var look := 0 if not game.can_mega(r["i"]) else 2 if game.is_mega(r["i"]) else 1
	if r["mega_look"] == look:
		return
	r["mega_look"] = look
	b.visible = look > 0
	b.tooltip_text = "Press To Turn It Back" if look == 2 else "Mega Evolve: x%d Damage, %d At A Time" % [game.mega_boost(), game.megas_at_once()]
	var base := game.name_of(r["number"])
	r["name"].text = "Mega " + base if look == 2 else base
	r["name"].add_theme_color_override("font_color", Color("#c2257a") if look == 2 else Color("#6a2c91"))
	var col := Color("#e0418f") if look == 2 else Color("#8d7bb0")
	for st in ["normal", "hover", "pressed"]:
		var gem := _box(col.lightened(0.12) if st == "hover" else col, 14, Color("#ffd447") if look == 2 else col.darkened(0.4), 2, 0)
		gem.content_margin_top = 0
		gem.content_margin_bottom = 0
		b.add_theme_stylebox_override(st, gem)
	b.size = Vector2(27, 27)


func _on_partner() -> void:
	if game.partner() == 0:
		partner_page.open()
	else:
		_toast("%s is your partner: %s monsters do +%d%% damage until you ascend." % [game.name_of(game.partner()), game.type_name(game.partner_type()), game.partner_percent()], 4.0)


var _partner_shown := 0
## The partner stands on the Trainer's row, and evolves on the way.
func _refresh_partner() -> void:
	var n := game.partner()
	if n == _partner_shown or rows.is_empty():
		return
	if _partner_shown > 0 and n == _partner_shown + 1:
		sounds.play("evolve")
		_toast("Your partner %s evolved into %s!" % [game.name_of(_partner_shown), game.name_of(n)], 4.0)
	_partner_shown = n
	_set_row_picture(rows[0])


func _on_party_slot(k: int) -> void:
	var party := game.party()
	if k < party.size():
		_on_party(party[k])
	else:
		_toast("Press + Party on a monster in the list to add it.")


## Purple: press to add it. Gold: it is in. Grey: the party is full, or a battle is on.
func _refresh_party_button(r: Dictionary, chosen: bool, closed: bool) -> void:
	var b: Button = r["party"]
	var away := game.is_away(r["i"])
	var look := 3 if away else 1 if chosen else 2 if closed else 0
	if b == null or r["party_look"] == look:
		return
	r["party_look"] = look
	b.text = "At Work" if away else "In Party" if chosen else "+ Party"
	b.tooltip_text = "Press To Take Out Of Your Party" if chosen else "Press To Add To Your Party: x%d Damage" % game.party_boost()
	var col: Color = [Color("#6a2c91"), Color("#c98a00"), Color("#a2927a"), Color("#8a5a2b")][look]
	for s in ["normal", "hover", "pressed"]:
		b.add_theme_stylebox_override(s, _box(col.lightened(0.12) if s == "hover" else col, 8, col.darkened(0.35), 2, 4))


func _refresh_party() -> void:
	var party := game.party()
	party_label.text = "Party %d/%d\nx%d Damage" % [party.size(), game.party_size(), game.party_boost()] if party.size() > 0 else "Pick 6 For\nx%d Damage" % game.party_boost()
	for k in party_slots.size():
		var b: Button = party_slots[k]["button"]
		var pic: TextureRect = party_slots[k]["picture"]
		var on := k < party.size()
		pic.texture = null
		b.tooltip_text = ""
		if on:
			var n := game.hero_number(party[k])
			pic.texture = _creature_texture(n, game.is_shiny(n))
			b.tooltip_text = "%s: Press To Take Out" % game.name_of(n)
		for look in ["normal", "hover", "pressed"]:
			b.add_theme_stylebox_override(look, _box(ROW if on else Color("#e3cf9f"), 8, Color("#b8860b") if on else ROW_EDGE.lightened(0.2), 2, 0))


func _on_challenge(r: int, w: int) -> void:
	if game.can_challenge(r, w):
		ready_page.open(r, w)


func _on_gift() -> void:
	if game.open_gift():
		_handle_events()
		_refresh_skills()
		_refresh_rows()


func _refresh_gifts() -> void:
	var n := game.gifts()
	gift_button.visible = n > 0
	quiz_button.visible = not game.in_battle() and game.quiz().size() > 0
	if n > 0:
		gift_label.text = "Gift" if n == 1 else "%d Gifts" % n
		gift_button.get_child(0).position.y = 6.0 - 4.0 * absf(sin(Time.get_ticks_msec() / 300.0))
	var x := game.x_attack_left()
	x_label.visible = x > 0.0
	if x > 0.0:
		x_label.text = "X Attack %d   " % ceili(x)


## The chip under the place name, and the weather itself.
func _refresh_weather() -> void:
	var w := game.weather()
	var key := w * 2000 + game.weather_from()
	if key == _weather_shown:
		return
	_weather_shown = key
	weather_fx.kind = w
	weather_box.visible = w >= 0
	for c in weather_box.get_children():
		weather_box.remove_child(c)
		c.queue_free()
	if w < 0:
		return
	var sb := _box(Color(0.08, 0.06, 0.1, 0.72), 13, Color(1, 1, 1, 0.25), 1)
	sb.content_margin_top = 2
	sb.content_margin_bottom = 2
	weather_box.add_theme_stylebox_override("panel", sb)
	var h := HBoxContainer.new()
	h.mouse_filter = Control.MOUSE_FILTER_IGNORE
	h.add_theme_constant_override("separation", 6)
	weather_box.add_child(h)
	h.add_child(Icons.make("weather%d" % w, 22))
	h.add_child(_label(game.weather_name(w), 16, Color.WHITE))
	for t in game.weather_types(w):
		if game.type_visible(t):
			h.add_child(_type_icon(t, 20))
	h.add_child(_label("+%d%%" % game.weather_percent(), 16, Color("#9fe0a8")))
	var from := game.weather_from()
	weather_box.tooltip_text = "Brought By %s" % game.name_of(from) if from > 0 else "Changes Every Ten Minutes"


## Berries that are working, with the time left.
func _refresh_treats() -> void:
	var on := 0
	for f in 6:
		if game.treat_left(f) > 0.0:
			on |= 1 << f
	if on != _treats_shown:
		_treats_shown = on
		treat_box.visible = on > 0
		_treat_times.clear()
		for c in treat_box.get_children():
			treat_box.remove_child(c)
			c.queue_free()
		var h := HBoxContainer.new()
		h.mouse_filter = Control.MOUSE_FILTER_IGNORE
		h.add_theme_constant_override("separation", 5)
		treat_box.add_child(h)
		for f in 6:
			if on >> f & 1:
				h.add_child(_berry_picture(f if f < 5 else 6, 22))
				var l := _label("", 16, Color.WHITE)
				l.set_meta("treat", f)
				_treat_times.append(l)
				h.add_child(l)
	for l in _treat_times:
		var text := _clock(game.treat_left(l.get_meta("treat")))
		if l.text != text:
			l.text = text


## The picture of an item from images/items, or its first letter if there is none.
func _item_picture(name_: String, colour: Color, px: int) -> Control:
	var file := "res://items/%s.png" % Badge.file_key(name_.replace("é", "e"))
	if ResourceLoader.exists(file):
		var pic := _picture(px)
		pic.texture = load(file)
		return pic
	var letter := _letter_badge(name_.left(1), colour, px)
	letter.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	return letter


func _berry_picture(b: int, px: int) -> Control:
	var file := "res://items/%s.png" % Badge.file_key(game.berry_name(b))
	if ResourceLoader.exists(file):
		var pic := _picture(px)
		pic.texture = load(file)
		return pic
	return Icons.make("berry%d" % b, px)


func _on_roamer() -> void:
	ready_page.open(ReadyPage.ROAMER, 0)


## The button for the legendary that is near. It glows softly, and says how hurt it is after a first fight.
func _refresh_roamer() -> void:
	var n := game.roamer_near() if not game.in_battle() else 0
	roamer_button.visible = n > 0
	if n == 0:
		_roamer_shown = 0
		return
	var glow := 1.0 + 0.12 * sin(Time.get_ticks_msec() / 350.0)
	roamer_button.self_modulate = Color(glow, glow, glow)
	if n == _roamer_shown:
		return
	_roamer_shown = n
	roamer_picture.texture = _creature_texture(n, false)
	if roamer_picture.texture == null:
		_waiting.get_or_add(n, []).append(roamer_picture)
	roamer_label.text = "Legendary\nNearby" if game.roamer_left() >= 100 else "It Is Back\n%d%% HP Left" % game.roamer_left()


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
	_update_hud()
	_refresh_roamer()
	_refresh_gifts()
	_refresh_weather()
	_refresh_treats()
	_fit_toast()
	_row_timer += delta
	if _row_timer > 0.25:
		_row_timer = 0.0
		match page:
			"heroes": _refresh_rows()
			"shiny": _refresh_shiny()
			"items": _refresh_items()
			"jobs": jobs_page.refresh()
			"dex": dex_page.refresh()
			"berries": berries_page.refresh()
		_count_gyms()
		_count_jobs()
		_count_berries()
		_refresh_partner()
		_look_for_hints()
	_save_timer += delta
	if _save_timer > 10.0:
		_save_timer = 0.0
		_save()


## A critical hit: this hero does double damage for a second. Its row lights up, and a big one makes the creature flinch.
func _show_critical(number: int, share: float) -> void:
	if share >= 0.1:
		_spark(creature.position + creature.size * Vector2(randf_range(0.35, 0.65), randf_range(0.35, 0.6)))
		creature.hit()
	for r in rows:
		if r["number"] == number:
			var card: Control = r["card"]
			card.modulate = Color(1.0, 0.86, 0.45)
			create_tween().tween_property(card, "modulate", Color.WHITE, 0.6)


func _show_new_shiny(name_: String, number: int) -> void:
	var times := game.times_shiny(number)
	if times < 2:
		_toast("You found a shiny %s! Its whole family is shiny now, and it dropped ten minutes of gold!\nTwice The Damage, Whole Team +2%%" % name_, 6.0)
	else:
		_toast("You found a shiny %s again! It dropped ten minutes of gold, and its family shines brighter.\nNow x%d Damage" % [name_, times + 1], 6.0)
	for row in rows:
		_set_row_picture(row)
	if page == "shiny":
		_rebuild_shiny()
	_refresh_rows()


## Keep the number on the Gyms tab right.
func _count_gyms() -> void:
	var r := game.region()
	var n := int(game.can_challenge(r, GYMS))
	_refresh_tower()
	for w in GYMS:
		n += int(game.can_challenge(r, w))
	if n != _gyms_ready:
		_gyms_ready = n
		_refresh_tabs()
		if page == "gyms":
			_refresh_gyms()


## Keep the number on the Jobs tab right.
func _count_jobs() -> void:
	var n := game.jobs_done()
	if n != _jobs_ready or tab_jobs.visible != game.has_jobs():
		_jobs_ready = n
		_refresh_tabs()


func _count_berries() -> void:
	var n := game.berries_ripe()
	if n != _berries_ready or tab_berries.visible != game.has_patch() or tab_keys.visible != game.has_key_items():
		_berries_ready = n
		_refresh_tabs()


## Every feature says hello once, when it first appears. `hints_seen` is saved with the game.
const HINTS := {
	"gift": "A Mystery Gift! Press the parcel to open it. Up to three wait for you, also while you are away.",
	"weather": "The weather is changing! It makes some types stronger for a while. The bar under the place name shows which.",
	"quiz": "Who's That Pokémon? Press the question mark and name the shadow. Right answers pay gold.",
	"tired": "Stuck? A Big one loses 1% of its HP for every hour it stands in your way. Try again later!",
	"jobs": "Poké Jobs are open! Under Jobs you can send monsters away to earn gold and Battle Points.",
	"roamer": "A roaming legendary is near! It waits for you. Pick a good party first, then press its button.",
	"party": "You have a team now! Put six monsters in your party for x3 damage: press + Party on their rows, or Best.",
	"ascend": "You can ascend now! Look under Ascend: you start again, but Battle Points make you stronger for good.",
	"mega": "The Key Stone is yours! Press the M on a monster's picture to Mega Evolve it.",
	"nature": "Every monster has a nature: the heart on its row. Press one to see what it does, and which berries it likes.",
	"berries": "You have a berry patch! Look under Berries: plant one, and eat it when it is ripe.",
	"tower": "The Battle Tower is open! You find it under Gyms. Every floor pays Battle Points once.",
}
var hints_seen: Array = []


func _look_for_hints() -> void:
	if toast_panel.visible or popup or game.in_battle() or Time.get_ticks_msec() < _quiet_until:
		return
	var now := {"party": game.hero_count() > 4, "nature": game.hero_count() > 3, "berries": game.has_patch(), "gift": game.gifts() > 0, "weather": game.weather() >= 0, "jobs": game.has_jobs(), "ascend": game.points_waiting() >= 1.0,
		"roamer": game.roamer_near() > 0, "mega": game.has_key_stone(), "tower": game.has_tower(), "quiz": quiz_button.visible, "tired": game.tired_percent() >= 1}
	for k in now:
		if now[k] and k not in hints_seen:
			hints_seen.append(k)
			_toast(HINTS[k], 7.0)
			sounds.play("learn")
			return


func _names(items: PackedStringArray) -> String:
	if items.size() < 2:
		return "".join(items)
	return "%s And %s" % [", ".join(items.slice(0, -1)), items[-1]]


func _handle_events() -> void:
	var news := ""
	var champion_news := ""
	var points_news := ""  # on its own, or a new gym's message would replace it
	var medal_news := ""
	var hold := 4.0
	var new_skills := PackedStringArray()
	for e in game.take_events():
		match String(e["kind"]):
			"spawned":
				_refresh_monster()
				if game.zone() != _strip_zone or game.in_battle() or _strip_battle:
					_refresh_strip()
			"critical":
				_show_critical(int(e["number"]), float(e["share"]))
			"killed":
				creature.defeat()
				_coins(float(e["gold"]), bool(e["boss"]))
				if float(e["count"]) > 1.0:
					_float_text("Overkill x%s" % game.format_number(e["count"]), creature.position + creature.size * Vector2(0.86, 0.42), Color("#ff8a5c"), 24)
				if bool(e["lucky"]):
					_float_text("Lucky! x10 Gold", creature.position + creature.size * Vector2(0.2, 0.3), GOLD, 24)
			"shiny_appeared":
				sounds.play("shiny")
				news = "A shiny %s appeared!" % game.name_of(int(e["number"]))
				hold = 3.0
			"shiny_beaten":
				var name_ := game.name_of(int(e["number"]))
				_show_new_shiny(name_, int(e["number"]))
			"points_found":
				sounds.play("points")
				var n := float(e["points"])
				_float_text("+%s BP" % game.format_number(n), creature.position + creature.size * Vector2(0.5, 0.15), Color("#d9a6ff"), 34)
				points_news = "The Big one gave you %s Battle Point%s!" % [game.format_number(n), "" if n == 1.0 else "s"]
			"roamer_near":
				sounds.play("battle")
			"roamer_fight":
				news = "%s wants to fight!" % game.name_of(int(e["number"]))
				hold = 2.5
			"roamer_beaten":
				sounds.play("badge")
				var n := float(e["points"])
				_float_text("+%s BP" % game.format_number(n), creature.position + creature.size * Vector2(0.5, 0.15), Color("#d9a6ff"), 34)
				news = "You beat the roaming %s! It dropped five minutes of gold and %s Battle Point%s." % [game.name_of(int(e["number"])), game.format_number(n), "" if n == 1.0 else "s"]
				hold = 5.0
			"roamer_fled":
				sounds.play("fail")
				_toast("%s got away with %d%% of its HP. It will be back soon, still hurt." % [game.name_of(int(e["number"])), ceili(float(e["left"]) * 100.0)], 5.0)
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
			"gift_opened":
				sounds.play("gift")
				match String(e["gift"]):
					"nugget": _toast("A Nugget! +%s gold." % game.format_number(e["amount"]), 3.5)
					"x_attack": _toast("An X Attack! Double damage for a minute.", 3.5)
					"elixir": _toast("A Max Elixir! All your skills are ready again.", 3.5)
					"points": _toast("%s Battle Point%s! What a gift." % [game.format_number(e["amount"]), "" if float(e["amount"]) == 1.0 else "s"], 3.5)
			"job_done":
				sounds.play("points")
				_count_jobs()
			"virus":
				news = "%s caught Pokérus! That's a good thing: +50%% damage until you ascend, and it can spread in your party." % game.name_of(int(e["number"]))
				hold = 5.0
				sounds.play("shiny")
			"medal":
				var medal := game.medal(e["medal"])
				medal_news = "New Medal: %s %s" % [medal["name"], CardPage.LEVELS[int(e["level"])]]
			"tower_won":
				sounds.play("badge")
				var n := float(e["points"])
				_float_text("+%s BP" % game.format_number(n), creature.position + creature.size * Vector2(0.5, 0.15), Color("#d9a6ff"), 34)
				news = "Floor %d of the Battle Tower is yours! +%s Battle Point%s" % [int(e["floor"]), game.format_number(n), "" if n == 1.0 else "s"]
				_refresh_tower()
			"battle_started":
				sounds.play("battle")
				news = "%s wants to battle!" % game.trainer_name(e["region"], e["who"]) if int(e["region"]) != TOWER else "Battle Tower, Floor %d!" % (game.tower_floors() + 1)
				hold = 2.5
			"battle_won":
				sounds.play("badge")
				if bool(e["first"]):
					news = "You beat %s and won the %s!\n%s" % [game.trainer_name(e["region"], e["who"]),
						game.trainer_prize(e["region"], e["who"]), game.prize_text(e["region"], e["who"])]
					hold = 5.0
					if int(e["who"]) == CHAMPION:
						champion_news = "\nYou also got the %s: %s" % [game.key_item_name(e["region"]), game.key_item_text(e["region"])]
				if page == "gyms":
					_refresh_gyms()
			"battle_lost":
				sounds.play("fail")
				_toast("%s won this time. Get stronger, then try again." % ("The tower" if int(e["region"]) == TOWER else game.trainer_name(e["region"], e["who"])), 4.0)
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
				news += champion_news
				hold = 10.0
				_fit_skills()
				_refresh_strip()
				if page == "gyms":
					region_shown = game.region()
					_rebuild_gyms()
			"hero_joined":
				sounds.play("join")
				news = ("" if news == "" else news + "\n") + "%s joined you!" % game.name_of(int(e["number"]))
			"hero_evolved":
				sounds.play("evolve")
				news = ("" if news == "" else news + "\n") + "%s evolved into %s!" % [game.name_of(int(e["from"])), game.name_of(int(e["number"]))]
				_evolved = true
			"skill_unlocked":
				new_skills.append(game.type_name(int(e["type"])))
			"boss_failed":
				sounds.play("fail")
				if bool(e["auto_was_on"]):
					_toast("Out of time! Auto is off. Get stronger, then try again.")
				else:
					_toast("Out of time! The Big one is back at full health.")
				_refresh_auto()
				_refresh_strip()
			"berry_ripe":
				_toast("Your %s is ripe!" % game.berry_name(game.plot_berry(int(e["plot"]))), 3.0)
				sounds.play("gift")
			"mastered":
				_toast("%s reached Level %d: x%d damage!" % [game.name_of(int(e["number"])), game.master_level(), game.master_boost()], 4.0)
				sounds.play("evolve")
			"doubled":
				_toast("%s now does twice the damage!" % game.name_of(int(e["number"])))
	if points_news != "":
		news = points_news + ("" if news == "" else "\n" + news)
		hold = maxf(hold, 5.0)
	if news == "" and medal_news != "" and not toast_panel.visible:
		_toast("%s  ·  +2%% Gold" % medal_news, 3.0)
		sounds.play("points")
	elif news != "" and medal_news != "":
		news += "\n" + medal_news
	if news != "":
		if new_skills.size() > 0:
			news += "\nNew Skill%s: %s" % ["s" if new_skills.size() > 1 else "", _names(new_skills)]
		_toast(news, hold)
	if rows.size() != game.hero_count() or _evolved:
		_evolved = false
		_update_rows()


func _update_hud() -> void:
	gold_label.text = game.format_number(game.gold())
	dps_label.text = "%s DPS" % game.format_number(game.dps())
	best_label.text = "Best Zone %d" % game.highest_zone()
	_refresh_skills()
	var hp := game.monster_hp()
	hp_bar.value = game.monster_hp_share()
	hp_label.text = "%s HP" % game.format_number(hp)
	var z := game.zone()
	if game.monster_is_boss():
		var left_s := game.boss_time_left()
		timer_bar.visible = not game.monster_is_shiny()
		timer_bar.value = left_s / game.boss_time_total()
		progress_label.text = "Starts In %d" % ceili(game.battle_intro()) if game.battle_intro() > 0.0 else "%d Seconds Left" % ceili(left_s)
		if game.monster_is_shiny():
			progress_label.text = "No Time Limit"
		elif z == game.highest_zone() and not game.in_battle() and game.tired_percent() > 0:
			progress_label.text += "  ·  Tired: -%d%% HP" % game.tired_percent()
		trainer_picture.visible = game.in_battle() and trainer_picture.texture != null and game.battle_intro() > 0.0
		trainer_aside.visible = game.in_battle() and trainer_aside.texture != null and not trainer_picture.visible
		creature.visible = not trainer_picture.visible
	else:
		trainer_picture.visible = false
		trainer_aside.visible = false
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
	creature.crown = game.crown(dex)
	creature.shiny = shiny
	_set_filter(pic)
	# Website: fetch the next creature's picture while this one is on screen.
	Pics.prefetch(dex % 1025 + 1)
	scenery.set_tint(main)
	var fighting := game.in_battle()
	place_label.text = PLACES[types[0]]
	if game.is_roaming():
		place_label.text = "Roaming Legendary"
	elif game.in_tower():
		place_label.text = "Battle Tower, Floor %d" % (game.tower_floors() + 1)
	elif fighting:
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
	var carried := game.monster_points()
	if carried > 0.0:
		var chip := PanelContainer.new()
		chip.add_theme_stylebox_override("panel", _box(Color("#6a2c91"), 14, GOLD, 2))
		chip.mouse_filter = Control.MOUSE_FILTER_IGNORE
		chip.add_child(_label("Carries %s Battle Point%s" % [game.format_number(carried), "" if carried == 1.0 else "s"], 16, GOLD, HORIZONTAL_ALIGNMENT_CENTER, 3))
		chips.add_child(chip)
	_refresh_rows()


func _set_filter(pic: Texture2D) -> void:
	creature.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST if pic and pic.get_width() <= 160 else CanvasItem.TEXTURE_FILTER_LINEAR


## A downloaded picture arrived (website). `key` is a Pokédex number, plus Pics.SHINY for a shiny one, or 0
## when a list of pictures has loaded. Swap it in wherever it belongs.
func _on_picture_ready(key: int) -> void:
	var dex := key % Pics.SHINY
	for row in rows:
		if key == 0 or row["number"] == dex or (row["number"] == 0 and game.partner() == dex):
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
	_strip_battle = game.in_battle()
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


## The owner's picture of a gym leader, Elite Four member or Champion (images/trainers), or null.
func _trainer_texture(r: int, w: int) -> Texture2D:
	var file := "res://trainers/%s.png" % Badge.file_key(game.trainer_name(r, w))
	return load(file) if ResourceLoader.exists(file) else null


## During a trainer battle: their whole team, with the beaten ones faded and the current one in gold.
func _team_strip() -> void:
	var now := game.battle_beaten()
	var team := PackedInt32Array([game.monster_dex_number()])
	if game.is_roaming() or game.in_tower():
		trainer_picture.texture = null
		if game.in_tower():
			team = game.tower_team()
	else:
		trainer_picture.texture = _trainer_texture(game.battle_region(), game.battle_who())
		team = game.trainer_team(game.battle_region(), game.battle_who())
	trainer_aside.texture = trainer_picture.texture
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
	_refresh_party()
	var ready := game.upgrades_ready() if page == "heroes" else 0
	learn_button.visible = ready > 0
	learn_button.text = "Learn All (%d)" % ready
	var in_party := game.party()
	var q: int = QTYS[qty_index]
	var gold := game.gold()
	var view := hero_scroll.get_global_rect().grow(120.0)
	for r in rows:
		var card: Control = r["card"]
		if card.size.y > 0.0 and not view.intersects(card.get_global_rect()):
			continue  # out of sight: there can be hundreds
		if r["picture"].texture == null:
			_set_row_picture(r)
		r["tag"].show_times(game.times_shiny(r["number"]))
		var chosen: bool = r["i"] in in_party
		r["box"].border_color = Color("#d99a00") if chosen else ROW_EDGE
		r["box"].bg_color = Color("#ffe9a8") if chosen else ROW
		r["box"].set_border_width_all(4 if chosen else 2)
		_refresh_party_button(r, chosen, in_party.size() >= game.party_size() or game.in_battle())
		_refresh_mega(r)
		r["picture"].self_modulate = Color(0.45, 0.45, 0.5) if game.is_away(r["i"]) else Color.WHITE
		var i: int = r["i"]
		var lvl := game.hero_level(i)
		var buy: Button = r["buy"]
		var eff := game.hero_effectiveness(i)
		r["level"].text = "Lvl %d" % lvl
		var does := "+%s/Lvl" % game.format_number(game.hero_next_level_gain(i) * eff) if lvl == 0 else \
			"%s DPS  ·  %d%% Critical" % [game.format_number(game.hero_dps(i) * eff), roundi(game.hero_critical(i) * 100.0)]
		if r["number"] == 0:
			does = "Whole Team +1%/Lvl" if lvl == 0 else "Whole Team +%s%%  ·  %s DPS" % [game.format_number(roundf(game.trainer_boost())), game.format_number(game.hero_dps(i) * eff)]
		r["detail"].text = does
		r["virus"].visible = game.has_virus(i)
		var eggs := game.eggs_of(r["number"]) if r["number"] > 0 else 0
		if eggs != r["eggs"]:
			r["eggs"] = eggs
			r["egg"].visible = eggs > 0
			r["egg"].tooltip_text = "Hatched x%d: +%d%% Damage" % [eggs, eggs * game.egg_percent()]
			r["egg_times"].text = "x%d" % eggs if eggs > 1 else ""
		var n := game.hero_levels_for(i, q)
		var price := game.hero_price(i, q)
		buy.text = "%s\n%s" % [("HIRE" if lvl == 0 else "LVL UP") + ("" if n == 1 else " x%d" % n), game.format_price(price)]
		buy.disabled = price > gold
		r["upgrades"].visible = lvl >= 1 or r["number"] == 0
		if r["upgrades"].visible:
			_refresh_upgrades(r)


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
	tw.tween_callback(_hide_toast)


## Messages can be pressed, so they must not lie over the buttons at the sides of the stage.
func _fit_toast() -> void:
	var edge := stage.size.x * 0.08  # see its anchors
	var left := maxf(0.0, 100.0 - edge) if gift_button.visible or quiz_button.visible else 0.0
	var right := minf(0.0, edge - 140.0) if roamer_button.visible else 0.0
	if toast_panel.offset_left != left or toast_panel.offset_right != right:
		toast_panel.offset_left = left
		toast_panel.offset_right = right
		toast_panel.offset_bottom = toast_panel.offset_top


func _hide_toast() -> void:
	if _toast_tween:
		_toast_tween.kill()
	toast_panel.visible = false


## Runs `what` when the player clicks or presses `on`. The mouse wheel does not count.
func _on_press(on: Control, what: Callable) -> void:
	on.gui_input.connect(func(e: InputEvent) -> void:
		if e is InputEventMouseButton and e.pressed and e.button_index == MOUSE_BUTTON_LEFT:
			on.accept_event()
			what.call())


# ---------------------------------------------------------------- saving

func _save_text() -> String:
	return JSON.stringify({"game": game.save_json(), "saved_at": Time.get_unix_time_from_system(), "name": trainer_name, "hints": hints_seen})


func _save() -> void:
	var f := FileAccess.open(SAVE_PATH, FileAccess.WRITE)
	if f:
		f.store_string(_save_text())


func _load() -> void:
	var path := SAVE_PATH
	if not FileAccess.file_exists(path):
		path = OS.get_user_data_dir().get_base_dir().path_join(OLD_GAME_NAME).path_join("save.json")
		if not FileAccess.file_exists(path):
			return
	if _load_game(FileAccess.get_file_as_string(path)) and game.take_refunded():
		_toast("Big update! Monsters now learn real moves, and there are gyms to beat. You keep your zone and your team, and your levels are back as gold to spend again.", 12.0)


## Load a save made by `_save_text`, and play the time since then.
func _load_game(text: String) -> bool:
	var data = JSON.parse_string(text)
	if typeof(data) != TYPE_DICTIONARY or not data.has("game") or not game.load_json(String(data["game"])):
		return false
	trainer_name = String(data.get("name", trainer_name)).left(14)
	hints_seen = data.get("hints", [])
	var now := Time.get_unix_time_from_system()
	_time_away(now - float(data.get("saved_at", now)))
	return true


func _can_load(text: String) -> bool:
	var data = JSON.parse_string(text)
	var inner = JSON.parse_string(String(data["game"])) if typeof(data) == TYPE_DICTIONARY and data.has("game") else null
	return typeof(inner) == TYPE_DICTIONARY and inner.has("version") and inner.has("highest")


## The same for a save code, while the game is running.
func _load_text(text: String) -> void:
	if _load_game(text):
		_redraw_everything()
		_save()


## After loading, ascending or starting over.
func _redraw_everything() -> void:
	region_shown = game.region()
	_gyms_ready = -1
	_jobs_ready = -1
	_weather_shown = -2
	_partner_shown = 0
	tower_parts["floor"] = -1
	_rebuild_rows()
	game.tick(0.0)
	_handle_events()
	_refresh_monster()
	_refresh_strip()
	_refresh_auto()
	_fit_skills()
	_refresh_items()
	_show_page(page if (page == "jobs" and game.has_jobs()) or (page == "berries" and game.has_patch()) or page == "items" else "heroes")


# ---------------------------------------------------------------- windows

## A window over the whole game. Returns the box to fill; there is one at a time.
func _popup(width: float) -> VBoxContainer:
	_close_popup()
	popup = ColorRect.new()
	popup.color = Color(0, 0, 0, 0.6)
	popup.set_anchors_preset(Control.PRESET_FULL_RECT)
	popup.gui_input.connect(func(e: InputEvent) -> void:
		if e is InputEventMouseButton and e.pressed:
			_close_popup())
	add_child(popup)
	var middle := CenterContainer.new()
	middle.set_anchors_preset(Control.PRESET_FULL_RECT)
	middle.mouse_filter = Control.MOUSE_FILTER_IGNORE
	popup.add_child(middle)
	var panel := PanelContainer.new()
	var room := get_viewport_rect().size.x - 16.0
	panel.custom_minimum_size = Vector2(minf(width, room), 0)
	panel.add_theme_stylebox_override("panel", _box(PARCHMENT, 14, FRAME_EDGE, 4, 18 if width < room else 10))
	middle.add_child(panel)
	var v := VBoxContainer.new()
	v.add_theme_constant_override("separation", 9)
	panel.add_child(v)
	return v


## For windows with nothing to choose: a press anywhere on them closes them too. `v` is what _popup returned.
func _close_on_press(v: Control) -> void:
	_on_press(v.get_parent(), _close_popup)


func _close_popup() -> void:
	if popup:
		popup.visible = false  # at once, so it can't catch a click any more
		popup.queue_free()
		popup = null


func _popup_button(parent: Control, text: String, col: Color, pressed: Callable) -> Button:
	var b := Button.new()
	b.text = text
	b.custom_minimum_size = Vector2(0, 46)
	b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	b.add_theme_font_size_override("font_size", 18)
	_style_button(b, col, GOLD)
	b.pressed.connect(pressed)
	parent.add_child(b)
	return b


## The game went on while it was closed or asleep: play that time now, then say what happened.
func _time_away(seconds: float) -> void:
	var got := game.come_back(seconds)
	var joined := PackedStringArray()
	for i in game.hero_count():
		if game.hero_number(i) in got["joined"]:
			joined.append(game.name_of(game.hero_number(i)))
	if joined.size() > 3:
		joined = joined.slice(-2) + PackedStringArray(["%d More" % (joined.size() - 2)])
	var shinies := PackedStringArray()
	for n in got["shinies"]:
		shinies.append(game.name_of(n))
	if is_node_ready():  # when starting up, everything is drawn right after this anyway
		_refresh_monster()
		_refresh_strip()
		_refresh_auto()
		_evolved = true  # makes the list of heroes catch up
		if shinies.size() > 0:
			for row in rows:
				_set_row_picture(row)
			if page == "shiny":
				_rebuild_shiny()
	if seconds < 60.0 and shinies.is_empty():
		return
	var news := "Welcome back! Your team kept going for %s." % _long_time(seconds)
	if float(got["gold"]) > 0.0:
		news += "\nGold: +%s" % game.format_number(got["gold"])
	if int(got["zones"]) > 0:
		news += "\nNew Zones: %d" % int(got["zones"])
	if game.jobs_done() > 0:
		news += "\nJobs Done: %d" % game.jobs_done()
	if game.berries_ripe() > 0:
		news += "\nRipe Berries: %d" % game.berries_ripe()
	if float(got["points"]) > 0.0:
		news += "\nBattle Points Found: %s" % game.format_number(got["points"])
	if joined.size() > 0:
		news += "\nJoined: %s" % _names(joined)
	if shinies.size() > 0:
		news += "\nNow Shiny: %s" % _names(shinies)
	_toast(news, 8.0)


func _long_time(seconds: float) -> String:
	var minutes := int(seconds / 60.0)
	if minutes < 1:
		return "a moment"
	if minutes < 120:
		return "%d minute%s" % [minutes, "" if minutes == 1 else "s"]
	return "%d hours" % (minutes / 60) if minutes < 48 * 60 else "%d days" % (minutes / 1440)


func _notification(what: int) -> void:
	match what:
		NOTIFICATION_APPLICATION_PAUSED, NOTIFICATION_APPLICATION_FOCUS_OUT, NOTIFICATION_WM_CLOSE_REQUEST:
			if is_node_ready():
				_save()
