extends Control
## Draws the monster: your own picture if one is in res://pics, otherwise a placeholder
## blob coloured by its types. Also plays the bob, hit, defeat and appear animations.

var main_colour := Color("#43a047")
var second_colour := Color("#9b4fc4")
var has_second := false
## 0 basic, 1 first evolution, 2 second evolution.
var stage := 0
var family := 1
var big := false
## Where the top of the head is in the picture: across, down and the crown's half width, in percent.
var crown := Vector3(50, 0, 13)
var shiny := false:
	set(v):
		if v and not shiny:
			_burst = 0.8
		shiny = v
var picture: Texture2D = null

var _t := 0.0
var _hit := 0.0
var _dead := 0.0
var _appear := 0.0
var _burst := 0.0  # sparkles flying out when a shiny appears
var _shape := 0
var _bumps := PackedFloat32Array()


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE


func set_creature(main: Color, second: Color, two_types: bool, stage_: int, family_: int, big_: bool, pic: Texture2D) -> void:
	main_colour = main
	second_colour = second
	has_second = two_types
	stage = stage_
	family = family_
	big = big_
	picture = pic
	_dead = 0.0
	_appear = 0.25
	# Same family, same shape: seeded by family id.
	var rng := RandomNumberGenerator.new()
	rng.seed = family * 7919 + 13
	_shape = rng.randi_range(0, 3)
	_bumps.clear()
	for i in 12:
		_bumps.append(rng.randf_range(-0.05, 0.05))
	queue_redraw()


## Swap in a picture without restarting the appear animation (used when a download finishes).
func set_picture(pic: Texture2D) -> void:
	picture = pic
	queue_redraw()


func hit() -> void:
	_hit = 0.15


func defeat() -> void:
	_dead = 0.32


func _process(delta: float) -> void:
	_t += delta
	_hit = maxf(0.0, _hit - delta)
	_appear = maxf(0.0, _appear - delta)
	_burst = maxf(0.0, _burst - delta)
	if _dead > 0.0:
		_dead = maxf(0.0001, _dead - delta)
	queue_redraw()


func _draw() -> void:
	_draw_creature()
	if shiny:
		draw_set_transform(Vector2.ZERO)
		_draw_sparkles()


## Little stars twinkling around a shiny, and a ring of them flying out when it appears.
func _draw_sparkles() -> void:
	var s := minf(size.x, size.y)
	var c := Vector2(size.x * 0.5, size.y * 0.55)
	for i in 9:
		var twinkle := maxf(0.0, sin(_t * 2.6 + i * 2.1))
		var a := i * 2.4 + 0.4
		var at := c + Vector2(cos(a) * s * (0.3 + 0.03 * (i % 4)), sin(a) * s * (0.26 + 0.05 * (i % 3)))
		_star(at, s * 0.045 * twinkle, Color(1.0, 0.95, 0.55, twinkle))
	if _burst > 0.0:
		var k := 1.0 - _burst / 0.8
		for i in 10:
			_star(c + Vector2.from_angle(TAU * i / 10.0 + 0.3) * s * (0.1 + 0.5 * k), s * 0.07 * (1.0 - k), Color(1, 1, 0.8, 1.0 - k))


func _star(at: Vector2, r: float, col: Color) -> void:
	if r < 0.5:
		return
	var pts := PackedVector2Array()
	for i in 8:
		pts.append(at + Vector2.from_angle(PI * i / 4.0) * (r if i % 2 == 0 else r * 0.28))
	draw_colored_polygon(pts, col)


func _draw_creature() -> void:
	var s := minf(size.x, size.y)
	var scale_by_stage: float = [0.72, 0.86, 1.0][clampi(stage, 0, 2)]
	if big:
		scale_by_stage *= 1.12
	var r := s * 0.4 * scale_by_stage
	var foot := Vector2(size.x * 0.5, size.y * 0.92)

	var sx := 1.0
	var sy := 1.0 + sin(_t * 3.6) * 0.025
	if _hit > 0.0:
		var k := _hit / 0.15
		sx += 0.1 * k
		sy -= 0.14 * k
	if _appear > 0.0:
		var a := 1.0 - _appear / 0.25
		sx *= a
		sy *= a
	var alpha := 1.0
	if _dead > 0.0:
		var d := _dead / 0.32
		sx *= 1.0 + 0.35 * (1.0 - d)
		sy *= d
		alpha = d
	draw_set_transform(foot, 0.0, Vector2(sx, sy))
	modulate.a = alpha

	# Shadow
	draw_set_transform(foot, 0.0, Vector2(sx, 1.0))
	_draw_ellipse(Vector2(0, -2), Vector2(r * 0.85, r * 0.16), Color(0, 0, 0, 0.16))
	draw_set_transform(foot, 0.0, Vector2(sx, sy))

	if picture:
		var tex_size := picture.get_size()
		var fit := minf(r * 2.3 / tex_size.x, r * 2.3 / tex_size.y)
		var w := tex_size * fit
		draw_texture_rect(picture, Rect2(Vector2(-w.x * 0.5, -w.y), w), false)
		if big:
			var half := maxf(w.x, w.y) * crown.z / 100.0
			_draw_crown(Vector2(w.x * (crown.x / 100.0 - 0.5), w.y * (crown.y / 100.0 - 1.0) - half * 0.45), half)
		return

	var centre := Vector2(0, -r)
	var body := main_colour
	var belly := second_colour if has_second else main_colour.lightened(0.45)
	var outline := body.darkened(0.45)

	# Ears, spikes or crest by family
	match _shape:
		1:
			for side in [-1, 1]:
				var base := centre + Vector2(side * r * 0.45, -r * 0.6)
				_tri(base + Vector2(-r * 0.2, r * 0.1), base + Vector2(side * r * 0.12, -r * 0.55), base + Vector2(r * 0.2, r * 0.1), body, outline)
		2:
			for i in 3:
				var x: float = (i - 1) * r * 0.38
				var base := centre + Vector2(x, -r * 0.82)
				_tri(base + Vector2(-r * 0.16, r * 0.12), base + Vector2(0, -r * 0.4), base + Vector2(r * 0.16, r * 0.12), belly, outline)
		3:
			for side in [-1, 1]:
				_draw_ellipse(centre + Vector2(side * r * 1.0, -r * 0.05), Vector2(r * 0.32, r * 0.18), body.darkened(0.12))

	# Body blob
	var pts := PackedVector2Array()
	var n := 48
	var tall := 1.08 if _shape == 3 else 1.0
	for i in n:
		var a := TAU * i / n
		var wob := 1.0 + _bumps[i % _bumps.size()] * (1.0 if i % 4 == 0 else 0.5)
		pts.append(centre + Vector2(cos(a) * r * wob, sin(a) * r * 0.92 * tall * wob))
	draw_colored_polygon(pts, body)
	pts.append(pts[0])
	draw_polyline(pts, outline, maxf(2.0, r * 0.04), true)

	# Belly
	_draw_ellipse(centre + Vector2(0, r * 0.35), Vector2(r * 0.55, r * 0.42), belly)

	# Feet
	for side in [-1, 1]:
		_draw_ellipse(centre + Vector2(side * r * 0.48, r * 0.86), Vector2(r * 0.22, r * 0.12), body.darkened(0.15))

	# Eyes: blink every few seconds
	var blink := fmod(_t + family * 0.37, 4.0) < 0.12
	for side in [-1, 1]:
		var e := centre + Vector2(side * r * 0.34, -r * 0.18)
		if blink:
			draw_line(e + Vector2(-r * 0.12, 0), e + Vector2(r * 0.12, 0), Color("#1d1533"), maxf(2.0, r * 0.05), true)
		else:
			draw_circle(e, r * 0.15, Color.WHITE)
			draw_circle(e + Vector2(r * 0.03, r * 0.03), r * 0.075, Color("#1d1533"))
			draw_circle(e + Vector2(r * 0.0, -r * 0.03), r * 0.025, Color.WHITE)
	# Mouth
	var m := centre + Vector2(0, r * 0.08)
	draw_arc(m, r * 0.12, 0.2, PI - 0.2, 12, Color("#1d1533"), maxf(2.0, r * 0.035), true)

	if big:
		_draw_crown(centre + Vector2(0, -r * 1.12), r * 0.32)


func _draw_ellipse(c: Vector2, radii: Vector2, col: Color) -> void:
	var pts := PackedVector2Array()
	for i in 32:
		var a := TAU * i / 32.0
		pts.append(c + Vector2(cos(a) * radii.x, sin(a) * radii.y))
	draw_colored_polygon(pts, col)


func _tri(a: Vector2, b: Vector2, c: Vector2, fill: Color, line: Color) -> void:
	draw_colored_polygon(PackedVector2Array([a, b, c]), fill)
	draw_polyline(PackedVector2Array([a, b, c, a]), line, 2.0, true)


func _draw_crown(c: Vector2, w: float) -> void:
	var pts := PackedVector2Array([
		c + Vector2(-w, w * 0.5), c + Vector2(-w, -w * 0.3), c + Vector2(-w * 0.5, w * 0.1),
		c + Vector2(0, -w * 0.6), c + Vector2(w * 0.5, w * 0.1), c + Vector2(w, -w * 0.3), c + Vector2(w, w * 0.5)])
	draw_colored_polygon(pts, Color("#ffd447"))
	pts.append(pts[0])
	draw_polyline(pts, Color("#b8860b"), 2.0, true)
