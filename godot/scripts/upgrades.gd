extends Control
## The moves a hero can learn, as a row of small pictures that wraps. A picture shows what kind of upgrade it is and
## whether you have it; the name only shows on mouse-over. One control draws them all, as there can be hundreds of heroes.

signal pressed(index: int)

enum Kind { ATTACK, TEAM, GOLD, EVOLVED, SAME_TYPE, ABILITY, MASTER, NATURE }  # NATURE + the flavour it likes, 0 to 5  # SAME_TYPE: an attack of the monster's own type
enum State { LOCKED, SAVING, READY, LEARNED, PLAIN }

const PX := 28.0
const GAP := 4.0
const COLOURS := [Color("#d2483a"), Color("#3f79c9"), Color("#c98a12"), Color("#8a4fc0"), Color("#d2483a"), Color("#1f9c94"), Color("#d18b00"),
	Color("#e0562f"), Color("#d9b400"), Color("#5b6fd6"), Color("#4f9a3c"), Color("#e06aa8"), Color("#8f8779")]
const WHITE := Color(1, 1, 1, 0.96)

var kinds := PackedInt32Array()
var states := PackedInt32Array()
## Called with an index; returns the text to show on mouse-over.
var describe := Callable()

var _columns := 1


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_PASS  # so dragging the list still scrolls on a phone
	resized.connect(_fit)


func show_upgrades(new_kinds: PackedInt32Array, new_states: PackedInt32Array) -> void:
	if new_kinds == kinds and new_states == states:
		return
	kinds = new_kinds
	states = new_states
	_fit()
	queue_redraw()


func _fit() -> void:
	_columns = maxi(1, int((size.x + GAP) / (PX + GAP)))
	var lines := ceili(float(kinds.size()) / _columns)
	var height := lines * (PX + GAP) - GAP if lines > 0 else 0.0
	if custom_minimum_size.y != height:
		custom_minimum_size.y = height
	queue_redraw()


func _corner(i: int) -> Vector2:
	return Vector2(i % _columns, i / _columns) * (PX + GAP)


func index_at(at: Vector2) -> int:
	for i in kinds.size():
		if Rect2(_corner(i), Vector2(PX, PX)).grow(GAP * 0.5).has_point(at):
			return i
	return -1


func _get_tooltip(at: Vector2) -> String:
	var i := index_at(at)
	return describe.call(i) if i >= 0 and describe.is_valid() else ""


func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseMotion:
		mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND if index_at(event.position) >= 0 else Control.CURSOR_ARROW
	elif event is InputEventMouseButton and event.button_index == MOUSE_BUTTON_LEFT and not event.pressed:
		var i := index_at(event.position)
		if i >= 0:
			pressed.emit(i)


func _draw() -> void:
	for i in kinds.size():
		var at := _corner(i)
		var state := states[i]
		var tile: Color = COLOURS[kinds[i]]
		var edge := tile.darkened(0.45)
		var ink := WHITE
		match state:
			State.LOCKED:
				tile = Color("#a8977c")
				edge = Color("#87765c")
				ink = Color(1, 1, 1, 0.55)
			State.SAVING:
				tile = tile.lerp(Color("#a8977c"), 0.55)
				ink = Color(1, 1, 1, 0.8)
			State.READY:
				edge = Color("#ffd447")
			State.LEARNED:
				edge = Color("#2e8b46")
		var box := StyleBoxFlat.new()
		box.bg_color = tile
		box.set_corner_radius_all(7)
		box.border_color = edge
		box.set_border_width_all(3 if state in [State.READY, State.LEARNED] else 2)
		if state == State.READY:
			box.shadow_color = Color(1.0, 0.8, 0.2, 0.75)
			box.shadow_size = 3
		draw_style_box(box, Rect2(at, Vector2(PX, PX)))
		var c := at + Vector2(PX, PX) * 0.5
		match kinds[i]:
			Kind.ATTACK: _sword(c, ink)
			Kind.TEAM: _team(c, ink)
			Kind.GOLD: _coin(c, ink)
			Kind.EVOLVED: _arrows(c, ink)
			Kind.ABILITY: _swirl(c, ink)
			Kind.MASTER: _big_star(c, ink)
			_ when kinds[i] >= Kind.NATURE: _heart(c, ink)
			Kind.SAME_TYPE:
				_sword(c + Vector2(1.5, 1.5), ink)
				_star(at + Vector2(8.0, 8.0), Color(Color("#ffe27a"), ink.a))
		if state == State.LEARNED:
			var t := at + Vector2(PX - 6.0, PX - 6.0)
			draw_circle(t, 6.5, Color("#2e8b46"))
			draw_polyline(PackedVector2Array([t + Vector2(-3, 0), t + Vector2(-0.8, 2.6), t + Vector2(3.2, -2.6)]), Color.WHITE, 2.0, true)


func _sword(c: Vector2, ink: Color) -> void:
	draw_colored_polygon(PackedVector2Array([c + Vector2(8, -8), c + Vector2(8, -4), c + Vector2(-1.5, 5), c + Vector2(-5, 1.5), c + Vector2(4, -8)]), ink)
	draw_line(c + Vector2(-7, 0), c + Vector2(0, 7), ink, 2.4, true)
	draw_line(c + Vector2(-3.5, 3.5), c + Vector2(-8, 8), ink, 2.8, true)


func _team(c: Vector2, ink: Color) -> void:
	for side in [-1, 1]:
		draw_circle(c + Vector2(side * 6.5, -2.5), 2.6, Color(ink, ink.a * 0.75))
		_shoulders(c + Vector2(side * 6.5, 6.0), 3.8, Color(ink, ink.a * 0.75))
	draw_circle(c + Vector2(0, -4.5), 3.6, ink)
	_shoulders(c + Vector2(0, 7.0), 5.2, ink)


## A swirl, for the ability.
func _swirl(c: Vector2, ink: Color) -> void:
	for side in 2:
		var pts := PackedVector2Array()
		for k in 14:
			pts.append(c + Vector2.from_angle(PI * side + k * 0.33) * (9.5 - k * 0.62))
		draw_polyline(pts, ink, 2.8, true)


## A heart, for the nature.
func _heart(c: Vector2, ink: Color) -> void:
	for side in [-1.0, 1.0]:
		draw_circle(c + Vector2(side * 4.0, -2.6), 4.7, ink, true, -1.0, true)
	draw_colored_polygon(PackedVector2Array([c + Vector2(-8.2, -0.6), c + Vector2(8.2, -0.6), c + Vector2(0, 9.0)]), ink)


## Five points, for level 1000.
func _big_star(c: Vector2, ink: Color) -> void:
	var pts := PackedVector2Array()
	for k in 10:
		pts.append(c + Vector2(0, 0.5) + Vector2.from_angle(-PI / 2 + PI * k / 5.0) * (10.0 if k % 2 == 0 else 4.4))
	draw_colored_polygon(pts, ink)


## Four points, for the bonus of the same type.
func _star(c: Vector2, ink: Color) -> void:
	var pts := PackedVector2Array()
	for k in 8:
		pts.append(c + Vector2.from_angle(PI * k / 4.0) * (6.0 if k % 2 == 0 else 2.1))
	draw_colored_polygon(pts, ink)


func _shoulders(c: Vector2, r: float, ink: Color) -> void:
	var pts := PackedVector2Array()
	for k in 11:
		pts.append(c + Vector2.from_angle(PI + PI * k / 10.0) * Vector2(r, r * 1.2))
	draw_colored_polygon(pts, ink)


func _coin(c: Vector2, ink: Color) -> void:
	draw_circle(c, 9.0, ink)
	draw_circle(c, 6.6, Color("#c98a12"))
	draw_circle(c, 5.2, ink)


func _arrows(c: Vector2, ink: Color) -> void:
	for y in [-4.0, 4.0]:
		draw_polyline(PackedVector2Array([c + Vector2(-6.5, y + 3.0), c + Vector2(0, y - 3.5), c + Vector2(6.5, y + 3.0)]), ink, 3.2, true)
