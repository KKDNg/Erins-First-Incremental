extends RefCounted
## "Get Ready": before a gym, the league, a floor of the Battle Tower or a roaming legendary. Who is there, what they are
## weak to, your party, and about how long it would take.

const PURPLE := Color("#6a2c91")
const GREEN := Color("#1e7e3e")
const RED := Color("#b23a2a")
const TOWER := 9
const ROAMER := 10

var m: Control
var game: IncrementalGame
var _region := 0
var _who := 0


func _init(main: Control) -> void:
	m = main
	game = main.game


func open(region: int, who: int) -> void:
	_region = region
	_who = who
	var league: bool = region < TOWER and who == m.GYMS
	var foes := game.foes(region, who)
	if foes.is_empty() or game.in_battle():
		return
	var v: VBoxContainer = m._popup(600)
	var title := "Battle Tower, Floor %d" % (game.tower_floors() + 1) if region == TOWER else "Roaming %s" % game.name_of(foes[0]) if region == ROAMER \
		else "Elite Four Of %s" % game.region_name(region) if league else "%s, %s" % [game.trainer_name(region, who), game.trainer_place(region, who)]
	v.add_child(m._label(title, 27, PURPLE, HORIZONTAL_ALIGNMENT_CENTER))

	# Who is there, and what works against them
	var top := HBoxContainer.new()
	top.add_theme_constant_override("separation", 10)
	v.add_child(top)
	var face: Texture2D = m._trainer_texture(region, who) if region < TOWER else null
	if face:
		var pic: TextureRect = m._picture(110)
		pic.texture = face
		top.add_child(pic)
	var about := VBoxContainer.new()
	about.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	about.alignment = BoxContainer.ALIGNMENT_CENTER
	top.add_child(about)
	var team := HFlowContainer.new()
	team.alignment = FlowContainer.ALIGNMENT_CENTER
	about.add_child(team)
	for n in foes:
		var pic: TextureRect = m._creature_picture(n, 130 if foes.size() == 1 else 64)
		pic.tooltip_text = game.name_of(n)
		team.add_child(pic)
	var all := foes
	if league:
		for w in range(m.GYMS + 1, m.LEAGUE):
			all += game.foes(region, w)
	var count := {}
	for n in all:
		for t in game.weak_to(n):
			count[t] = int(count.get(t, 0)) + 1
	var types := count.keys()
	types.sort_custom(func(a: int, b: int) -> bool: return count[a] > count[b])
	var weak := HBoxContainer.new()
	weak.alignment = BoxContainer.ALIGNMENT_CENTER
	weak.add_theme_constant_override("separation", 6)
	about.add_child(weak)
	weak.add_child(m._label("Weak To", 18))
	for t in types.slice(0, 6):
		if game.type_visible(t):
			var icon: Control = m._type_icon(t, 28)
			icon.tooltip_text = "%s: Works Against %d Of %d" % [game.type_name(t), count[t], all.size()]
			weak.add_child(icon)

	# Your party
	v.add_child(m._label("Your Party", 19, PURPLE, HORIZONTAL_ALIGNMENT_CENTER))
	var row := HBoxContainer.new()
	row.alignment = BoxContainer.ALIGNMENT_CENTER
	row.add_theme_constant_override("separation", 6)
	v.add_child(row)
	var party := game.party()
	for k in game.party_size():
		var slot := PanelContainer.new()
		slot.custom_minimum_size = Vector2(68, 68)
		slot.add_theme_stylebox_override("panel", m._box(m.ROW if k < party.size() else Color("#e3cf9f"), 9, Color("#b8860b") if k < party.size() else m.ROW_EDGE.lightened(0.2), 2, 2))
		if k < party.size():
			var n := game.hero_number(party[k])
			slot.tooltip_text = game.name_of(n)
			slot.add_child(m._creature_picture(n, 60, game.is_shiny(n)))
		row.add_child(slot)
	var best: Button = m._popup_button(row, "Best", PURPLE, func() -> void:
		if game.best_party_for(_region, _who):
			m.sounds.play("click")
		m._refresh_rows()
		open(_region, _who))
	best.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	best.custom_minimum_size = Vector2(76, 68)

	# How it would go
	if league:
		for w in range(m.GYMS, m.LEAGUE):
			v.add_child(_estimate(game.trainer_name(region, w), game.estimate(region, w), 17))
	else:
		v.add_child(_estimate("", game.estimate(region, who), 20))
	v.add_child(m._wrapped("That is without type skills. They can make the difference: press them when the battle starts.", 14))
	var last := HBoxContainer.new()
	last.add_theme_constant_override("separation", 8)
	v.add_child(last)
	m._popup_button(last, "Battle!", Color("#d9532c"), _go)
	m._popup_button(last, "Not Yet", Color("#6b4a2b"), m._close_popup)


func _estimate(name_: String, e: Vector2, px: int) -> Control:
	var have := int(e.y)
	var text := "Takes Over An Hour, You Have %d Seconds" % have if e.x > 3600.0 else "Takes About %d Of %d Seconds" % [ceili(e.x), have]
	if name_ != "":
		text = "%s: %s" % [name_, "Over An Hour" if e.x > 3600.0 else "%d Of %d Seconds" % [ceili(e.x), have]]
	return m._label(text, px, GREEN if e.x <= e.y else RED, HORIZONTAL_ALIGNMENT_CENTER)


func _go() -> void:
	m._close_popup()
	var ok := game.fight_tower() if _region == TOWER else game.fight_roamer() if _region == ROAMER else game.challenge(_region, _who)
	if ok:
		m._handle_events()
