extends Control
## Background for the stage: a dark backdrop tinted by the creature's main type, rocks behind,
## and a floating grassy island the creature stands on.

var tint := Color("#43a047")
var _rocks := PackedFloat32Array()
var _stars := PackedVector3Array()
## For tests: a fixed hour instead of the real one.
var time_of_day := -1.0


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	var rng := RandomNumberGenerator.new()
	rng.seed = 42
	for i in 9:
		_rocks.append(rng.randf_range(0.55, 1.0))
	for i in 60:
		_stars.append(Vector3(rng.randf(), rng.randf(), rng.randf()))
	resized.connect(queue_redraw)


## 0 at night, 1 by day, in between from 5 to 7 in the morning and from 17 to 19 in the evening.
func daylight() -> float:
	var hour := time_of_day
	if hour < 0.0:
		var t := Time.get_time_dict_from_system()
		hour = float(t["hour"]) + float(t["minute"]) / 60.0
	return clampf(minf((hour - 5.0) / 2.0, (19.0 - hour) / 2.0), 0.0, 1.0)


func set_tint(c: Color) -> void:
	tint = c
	queue_redraw()


## Where the creature's feet go, in this control's coordinates.
func island_top() -> Vector2:
	return Vector2(size.x * 0.5, size.y * 0.7)


func _draw() -> void:
	var w := size.x
	var h := size.y
	var top := tint.darkened(0.82)
	var bottom := tint.darkened(0.6)
	# The sky follows the real time of day: light by day, warm at dawn and dusk, stars and a moon at night
	var sun := daylight()
	top = top.lerp(tint.lerp(Color("#7fb8ea"), 0.65).darkened(0.35), sun)
	bottom = bottom.lerp(tint.lerp(Color("#cfe6f7"), 0.5).darkened(0.28), sun)
	var warm := 1.0 - absf(sun - 0.5) * 2.0
	bottom = bottom.lerp(Color("#d9793f").darkened(0.25), warm * 0.6)
	# Backdrop gradient in bands
	var bands := 12
	for i in bands:
		var c := top.lerp(bottom, float(i) / (bands - 1))
		draw_rect(Rect2(0, h * i / bands, w, h / bands + 1), c)
	if sun < 0.5:
		for s in _stars:
			draw_circle(Vector2(s.x * w, s.y * h * 0.55), 0.8 + s.z, Color(1, 1, 1, (0.35 + 0.5 * s.z) * (1.0 - sun * 2.0)))
		var moon := Vector2(w * 0.13, h * 0.13)
		draw_circle(moon, 20.0, Color(1.0, 0.97, 0.82, 0.9 * (1.0 - sun * 2.0)), true, -1.0, true)
		draw_circle(moon + Vector2(8, -5), 17.0, top, true, -1.0, true)
	# Rock columns behind
	for i in _rocks.size():
		var x := w * (i + 0.5) / _rocks.size()
		var rh := h * 0.55 * _rocks[i]
		var rw := w * 0.09
		var c := tint.darkened(0.72).lerp(Color.BLACK, 0.2).lerp(tint.darkened(0.45), sun)
		var pts := PackedVector2Array([
			Vector2(x - rw, h * 0.62), Vector2(x - rw * 0.7, h * 0.62 - rh * 0.7),
			Vector2(x - rw * 0.2, h * 0.62 - rh), Vector2(x + rw * 0.4, h * 0.62 - rh * 0.85),
			Vector2(x + rw, h * 0.62)])
		draw_colored_polygon(pts, c)
	# Water around the island
	var water := tint.lerp(Color("#2f8fe0"), 0.6).darkened(0.35)
	draw_rect(Rect2(0, h * 0.62, w, h * 0.38), water)
	for i in 6:
		var y := h * (0.66 + i * 0.06)
		draw_line(Vector2(w * 0.05 + i * 23 % 60, y), Vector2(w * 0.2 + i * 37 % 80, y), Color(1, 1, 1, 0.12), 2.0)
		draw_line(Vector2(w * 0.75 - i * 19 % 50, y + 8), Vector2(w * 0.95 - i * 11 % 40, y + 8), Color(1, 1, 1, 0.12), 2.0)
	# Island: dirt side, then grass top
	var c := island_top()
	var rx := minf(w * 0.4, h * 0.62)
	var ry := rx * 0.32
	var dirt := Color("#7a5230").lerp(tint, 0.15)
	_ellipse(c + Vector2(0, ry * 0.55), Vector2(rx * 0.98, ry * 1.05), dirt.darkened(0.25))
	draw_rect(Rect2(c.x - rx * 0.98, c.y, rx * 1.96, ry * 0.55), dirt.darkened(0.25))
	_ellipse(c + Vector2(0, ry * 0.25), Vector2(rx, ry), dirt)
	var grass := Color("#5fae3e").lerp(tint, 0.35)
	_ellipse(c, Vector2(rx, ry), grass)
	_ellipse(c + Vector2(-rx * 0.15, -ry * 0.15), Vector2(rx * 0.7, ry * 0.6), grass.lightened(0.12))


func _ellipse(c: Vector2, r: Vector2, col: Color) -> void:
	var pts := PackedVector2Array()
	for i in 40:
		var a := TAU * i / 40.0
		pts.append(c + Vector2(cos(a) * r.x, sin(a) * r.y))
	draw_colored_polygon(pts, col)
