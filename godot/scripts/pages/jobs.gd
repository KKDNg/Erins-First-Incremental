extends VBoxContainer
## Poké Jobs: three jobs on offer, more with an Exp. Share. Choose opens a window to pick who goes (pick.gd).

const PURPLE := Color("#6a2c91")
const GREEN := Color("#1e7e3e")
## What the job is, by the type it asks for.
const TITLES := [
	["Delivery Round", "Shop Helpers"], ["Glassworks Furnace", "Bakery Ovens"], ["Harbour Clean-Up", "Fire Brigade"], ["Power Plant Shift", "Lighthouse Repair"],
	["Berry Orchard", "Garden Show"], ["Ice Sculptures", "Cold Storage"], ["Moving Day", "Dojo Training"], ["Medicine Lab", "Pest Control"], ["Tunnel Digging", "Pottery Clay"],
	["Air Mail", "Mountain Rescue"], ["Lost And Found", "Puzzle Testing"], ["Silk Weaving", "Honey Harvest"], ["Quarry Work", "Wall Building"], ["Haunted House", "Night Watch"],
	["Treasure Guard", "Stunt Show"], ["Night Market", "Detective Work"], ["Railway Repair", "Bridge Building"], ["Birthday Party", "Flower Parade"]]

var m: Control  # the main screen
var game: IncrementalGame
var cards: Array[Dictionary] = []


func setup(main: Control) -> void:
	m = main
	game = main.game
	add_child(m._label("Poké Jobs", 24, PURPLE, HORIZONTAL_ALIGNMENT_CENTER))
	add_child(m._wrapped("Send monsters from outside your party to work, also while the game is closed. They can't fight until they are back, and bring gold, Battle Points or an Egg.", 15))
	var made: Array = m._scroll_list(self)
	for k in game.job_most():
		cards.append(_card(made[1], k))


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
	var icon_box := Control.new()
	icon_box.custom_minimum_size = Vector2(46, 46)
	icon_box.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	top.add_child(icon_box)
	var about := VBoxContainer.new()
	about.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	about.add_theme_constant_override("separation", -2)
	top.add_child(about)
	var title: Label = m._label("", 21, PURPLE)
	about.add_child(title)
	var wants: Label = m._label("", 16, m.SOFT_INK)
	about.add_child(wants)
	var pay: Label = m._label("", 17, GREEN)
	about.add_child(pay)
	for l in [title, wants, pay]:
		l.clip_text = true  # long text must not push the panel wider
	var button := Button.new()
	button.custom_minimum_size = Vector2(120, 56)
	button.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	button.pressed.connect(_on_button.bind(k))
	top.add_child(button)
	var low := HBoxContainer.new()
	low.add_theme_constant_override("separation", 6)
	v.add_child(low)
	var who := HBoxContainer.new()
	who.add_theme_constant_override("separation", 4)
	who.custom_minimum_size.y = 54
	low.add_child(who)
	var note: Label = m._label("", 15, m.SOFT_INK)
	note.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	note.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	low.add_child(note)
	var bar: ProgressBar = m._bar(Color("#4caf50"), 14)
	v.add_child(bar)
	return {"card": card, "icon": icon_box, "title": title, "wants": wants, "pay": pay, "button": button, "who": who, "note": note, "bar": bar, "team": PackedInt32Array(), "type": -1}


func refresh() -> void:
	for k in cards.size():
		var c := cards[k]
		c["card"].visible = k < game.job_count()
		if k >= game.job_count():
			continue
		var j := game.job(k)
		var ty: int = j["type"]
		var state: int = j["state"]
		if c["type"] != ty:
			c["type"] = ty
			for old in c["icon"].get_children():
				old.queue_free()
			var icon: Control = m._type_icon(ty, 46)
			icon.size = Vector2(46, 46)
			c["icon"].add_child(icon)
		c["title"].text = "Day Care" if j["egg"] else TITLES[ty][int(j["name"]) % 2]
		c["wants"].text = "Wants %s  ·  %d Hour%s" % [game.type_name(ty), j["hours"], "" if int(j["hours"]) == 1 else "s"]
		var what := "Battle Point%s" if j["points"] else "Gold"
		var pay: float = maxf(1.0, roundf(j["pay"]) if j["points"] else float(j["pay"]))
		if j["points"]:
			what = what % ("" if pay == 1.0 else "s")
		var team: PackedInt32Array = j["team"]
		if j["egg"]:
			c["pay"].text = "Brings An Egg From A %s Family" % game.type_name(ty)
		elif team.is_empty():
			var most := float(j["best"])
			c["pay"].text = "Up To %s %s" % ([game.format_number(maxf(1.0, roundf(most))), "Battle Points" if roundf(most) > 1.0 else "Battle Point"] if j["points"] else [game.format_number(most), "Gold"])
		else:
			c["pay"].text = "Brings %s %s" % [game.format_number(pay), what]
		if c["team"] != team:
			c["team"] = team
			for old in c["who"].get_children():
				old.queue_free()
			for n in team:
				var box := PanelContainer.new()
				var fits := ty in Array(game.types_of(n))
				box.add_theme_stylebox_override("panel", m._box(Color("#fff0c4"), 8, GREEN if fits else m.ROW_EDGE, 3 if fits else 2, 2))
				box.tooltip_text = game.name_of(n)
				box.add_child(m._creature_picture(n, 44))
				c["who"].add_child(box)
		var b: Button = c["button"]
		c["bar"].visible = state == 1
		c["who"].visible = state != 0
		match state:
			0:
				var free := game.job_candidates(k)
				b.text = "Choose"
				b.disabled = free.is_empty()
				m._style_button(b, Color("#3aa0e8"), Color("#1d5f99"))
				c["note"].text = "No %s monster is free. It needs a level, and must be outside your party." % game.type_name(ty) if free.is_empty() \
					else "%d %s Monster%s Can Go" % [free.size(), game.type_name(ty), "" if free.size() == 1 else "s"]
			1:
				var left: float = j["left"]
				b.text = m._clock_long(left)
				b.disabled = true
				m._style_button(b, Color("#8a5a2b"), Color("#4d3015"))
				c["note"].text = "At Work"
				c["bar"].value = 1.0 - left / (float(j["hours"]) * 3600.0)
			2:
				b.text = "Collect"
				b.disabled = false
				m._style_button(b, Color("#4caf50"), Color("#ffcc33"))
				c["note"].text = "They Are Back!"


func _on_button(k: int) -> void:
	var j := game.job(k)
	if int(j["state"]) == 0:
		m.pick_page.open(k, cards[k]["title"].text)
	elif int(j["state"]) == 2:
		var got := game.finish_job(k)
		m.sounds.play("points")
		if got.is_empty():
			return
		if int(got["hatched"]) > 0:
			m.sounds.play("join")
			show_hatched(got["hatched"])
		elif float(got["points"]) > 0.0:
			m._toast("They brought back %s Battle Point%s!" % [game.format_number(got["points"]), "" if float(got["points"]) == 1.0 else "s"], 4.0)
		else:
			m._toast("They brought back %s gold!" % game.format_number(got["gold"]), 4.0)
	refresh()
	m._count_jobs()


## Who came out of the Egg, and what it does. It stays until it is pressed.
func show_hatched(n: int) -> void:
	var v: VBoxContainer = m._popup(480)
	v.add_child(m._label("The Egg Hatched!", 28, PURPLE, HORIZONTAL_ALIGNMENT_CENTER))
	var pic: Control = m._creature_picture(n, 200, game.is_shiny(n))
	pic.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	v.add_child(pic)
	v.add_child(m._label(game.name_of(n), 28, m.INK, HORIZONTAL_ALIGNMENT_CENTER))
	v.add_child(m._label("+%d%% Damage For Its Whole Family" % game.egg_percent(), 21, GREEN, HORIZONTAL_ALIGNMENT_CENTER))
	var times := game.eggs_of(n)
	if times > 1:
		v.add_child(m._label("Hatched x%d: +%d%% Now" % [times, times * game.egg_percent()], 18, GREEN, HORIZONTAL_ALIGNMENT_CENTER))
	var team := PackedStringArray(Array(game.family_on_team(n)).map(func(k: int) -> String: return game.name_of(k)))
	var who := "Nobody from this family is on your team yet. The bonus waits for them." if team.is_empty() else "It helps %s on your team." % ", ".join(team)
	v.add_child(m._wrapped(who + " You keep it for good, also when you ascend.", 17))
	m._popup_button(v, "Close", Color("#6b4a2b"), m._close_popup)
	m._close_on_press(v)
