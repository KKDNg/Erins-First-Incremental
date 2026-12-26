extends RefCounted
## "How It Works": every part of the game in a sentence or two. Only what you have reached so far is listed.

const PURPLE := Color("#6a2c91")

var m: Control
var game: IncrementalGame


func _init(main: Control) -> void:
	m = main
	game = main.game


## Title, text, and whether it is in the game yet.
func topics() -> Array:
	var zone := game.highest_zone()
	var again: bool = game.statistics()["ascensions"] > 0
	return [
		["Your Team", "Beat a Big one and it joins you. Levels make it stronger. When it evolves it keeps its level and knows everything its earlier form could learn.", true],
		["Small Pictures On A Row", "Everything a monster can learn. A sword is more damage for itself (with a star: a move of its own type, which counts x1.5), three people is more for the whole team, a coin is more gold. Grey needs a level, a gold edge can be bought, a tick is learned.", true],
		["Abilities", "The first picture on a row. Every monster has its real ability, and it works by itself. Many are simply more damage. Some only count in one weather, against Big ones and trainers, or while a skill of its type is on. Others give more gold, more critical hits, or more damage for the whole team. Press the picture to read it.", true],
		["Level %d" % game.master_level(), "Every monster that reaches it does x%d damage from then on. The star at the end of its row lights up." % game.master_boost(), true],
		["Types", "A monster hits harder or softer depending on its type and the type of what is in front of it. Press the creature on the island to see what it is weak to.", true],
		["Skills", "The round buttons in the middle. Press one, and all monsters of that type do x%d damage for 30 seconds." % (3 if game.has_badge(6, m.CHAMPION) else 2), true],
		["Critical Hits", "Every second each monster has a chance to do double damage. The faster it is in the games, the bigger the chance.", true],
		["Party", "Pick six monsters for x%d damage. You can change them at any time, except in a battle." % game.party_boost(), game.hero_count() > 4 or again],
		["Partner", "The one you chose at the start. All monsters of its type do +%d%% damage until you ascend. The further you have been, the newer the ones to choose from." % game.partner_percent(), true],
		["Weather", "It changes every ten minutes and makes some types stronger. The bar under the place name shows which.", zone > 30 or again],
		["Shinies", "Big final evolutions are shiny 1 time in 4,096. A shiny pays ten minutes of gold, and its whole family does more damage for good, every time you find it. Once per ascension for each family.", true],
		["Mystery Gifts And Who's That Pokémon", "Both turn up by themselves on the left of the island. Up to three gifts wait for you.", zone > 10 or again],
		["Poké Jobs", "Send up to three monsters to work under Jobs. They can't fight meanwhile, and bring back gold, Battle Points or an Egg. An Egg makes one family stronger for good.", game.has_jobs()],
		["Gyms And League", "A gym is a whole team on one timer. Its badge makes your team stronger for good. With all eight you can take on the Elite Four and the Champion, who open the next region.", true],
		["Key Items", "Every region's Champion gives you one, and you keep it for good. It works by itself: there is nothing to switch on. The Gyms page shows what each one does.", zone > 170 or again],
		["Mega Evolution", "The Key Stone lets one monster Mega Evolve for x%d damage. Press the round M on its picture. Only the ones that can in the games have it." % game.mega_boost(), game.has_key_stone()],
		["Roaming Legendaries", "One comes near every hour or two and waits until you fight it. If it gets away it stays hurt, so try again later.", zone > 100 or again],
		["Pokérus", "A rare and friendly virus: 1 win in 21,845 gives it to a monster in your party, which then does +50% damage until you ascend. For four hours it can spread to the others in the party. Look for PKRS on the row.", zone > 100 or again],
		["Battle Tower", "One floor after another, under Gyms. Every floor pays Battle Points once.", game.has_tower()],
		["Stuck?", "The Big one in your way loses 1% of its HP every hour, up to 60%. The game goes on while it is closed, so come back later.", true],
		["Ascending", "You start again at zone 1, but the Battle Points you found become yours. Spend them on held items: that always beats keeping them. Badges, shinies, key items and the Pokédex stay.", zone > 60 or again],
	].filter(func(t: Array) -> bool: return t[2])


func open() -> void:
	var v: VBoxContainer = m._popup(600)
	v.add_child(m._label("How It Works", 28, PURPLE, HORIZONTAL_ALIGNMENT_CENTER))
	var list := _list(v)
	for t in topics():
		list.add_child(m._label(t[0], 19, PURPLE))
		list.add_child(_text(t[1], 16))
	m._popup_button(v, "Back", Color("#6b4a2b"), m.options.open)


## All nine key items: what they do, and whose Champion has them.
func open_key_items() -> void:
	var v: VBoxContainer = m._popup(600)
	v.add_child(m._label("Key Items", 28, PURPLE, HORIZONTAL_ALIGNMENT_CENTER))
	v.add_child(m._wrapped("Beat a region's Champion to get one. You keep it for good, also when you ascend, and it works by itself.", 16))
	var list := _list(v)
	for r in game.region_count():
		var have := game.has_badge(r, m.CHAMPION)
		var box := PanelContainer.new()
		box.mouse_filter = Control.MOUSE_FILTER_PASS
		box.add_theme_stylebox_override("panel", m._box(Color("#ffe9a8") if have else Color("#e8d6ab"), 9, Color("#d99a00") if have else m.ROW_EDGE.lightened(0.2), 2, 10))
		list.add_child(box)
		var in_ := VBoxContainer.new()
		in_.add_theme_constant_override("separation", -1)
		box.add_child(in_)
		var top := HBoxContainer.new()
		in_.add_child(top)
		var title: Label = m._label(game.key_item_name(r), 19, PURPLE)
		title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		top.add_child(title)
		top.add_child(m._label("Yours" if have else "%s's Champion" % game.region_name(r), 15, Color("#1e7e3e") if have else m.SOFT_INK))
		in_.add_child(_text(game.key_item_text(r), 16))
	m._popup_button(v, "Close", Color("#6b4a2b"), m._close_popup)


func _list(v: Control) -> VBoxContainer:
	var scroll := ScrollContainer.new()
	scroll.custom_minimum_size.y = minf(560.0, m.get_viewport_rect().size.y - 230.0)
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	v.add_child(scroll)
	var list := VBoxContainer.new()
	list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	list.add_theme_constant_override("separation", 5)
	scroll.add_child(list)
	return list


func _text(text: String, px: int) -> Label:
	var l: Label = m._wrapped(text, px)
	l.horizontal_alignment = HORIZONTAL_ALIGNMENT_LEFT
	l.add_theme_color_override("font_color", m.INK)
	return l
