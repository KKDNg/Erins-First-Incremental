extends Control
## Small drawn pictures: a gear, a wrapped present, the weathers and the berry patch.

var what := "gear"
var ink := Color.WHITE


static func make(what_: String, px: float, ink_ := Color.WHITE) -> Control:
	var c: Control = load("res://scripts/icons.gd").new()
	c.what = what_
	c.ink = ink_
	c.custom_minimum_size = Vector2(px, px)
	c.size = Vector2(px, px)
	c.mouse_filter = Control.MOUSE_FILTER_IGNORE
	c.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	c.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	return c


func become(what_: String) -> void:
	if what_ != what:
		what = what_
		queue_redraw()


func _cloud(c: Vector2, r: float, col: Color) -> void:
	draw_circle(c + Vector2(-r * 0.55, r * 0.1), r * 0.5, col, true, -1.0, true)
	draw_circle(c + Vector2(r * 0.55, r * 0.12), r * 0.46, col, true, -1.0, true)
	draw_circle(c + Vector2(0, -r * 0.18), r * 0.62, col, true, -1.0, true)
	draw_rect(Rect2(c + Vector2(-r * 0.55, r * 0.05), Vector2(r * 1.1, r * 0.53)), col)


const BERRIES := [Color("#e0562f"), Color("#e3c22a"), Color("#5b6fd6"), Color("#6fb04a"), Color("#ee83b8"), Color("#c93a3a"), Color("#f0a830")]


func _leaves(c: Vector2, r: float) -> void:
	for side in [-1.0, 1.0]:
		draw_colored_polygon(PackedVector2Array([c, c + Vector2(side * 0.3, -0.34) * r, c + Vector2(side * 0.72, -0.3) * r, c + Vector2(side * 0.42, 0.02) * r]), Color("#4f9a3c") if side < 0 else Color("#66b54c"))


func _soil(c: Vector2, r: float) -> void:
	var pts := PackedVector2Array()
	for k in 13:
		pts.append(c + Vector2(0, 0.85) * r + Vector2.from_angle(PI + PI * k / 12.0) * Vector2(0.95, 0.42) * r)
	draw_colored_polygon(pts, Color("#7a4a24"))


func _berry(c: Vector2, r: float, kind: int) -> void:
	var col: Color = BERRIES[kind]
	draw_circle(c + Vector2(0, 0.16) * r, r * 0.68, col.darkened(0.3), true, -1.0, true)
	draw_circle(c + Vector2(0, 0.14) * r, r * 0.6, col, true, -1.0, true)
	draw_circle(c + Vector2(-0.2, -0.08) * r, r * 0.17, col.lightened(0.5), true, -1.0, true)
	_leaves(c + Vector2(0, -0.42) * r, r * 0.8)


func _draw() -> void:
	var r := minf(size.x, size.y) * 0.5
	var c := size * 0.5
	if what.begins_with("berry"):
		_berry(c, r, int(what.right(1)))
		return
	if what.begins_with("bush"):
		_soil(c, r)
		draw_line(c + Vector2(0, 0.5) * r, c + Vector2(0, -0.3) * r, Color("#4f9a3c"), r * 0.12, true)
		_leaves(c + Vector2(0, 0.25) * r, r)
		_berry(c + Vector2(0, -0.45) * r, r * 0.5, int(what.right(1)))
		return
	match what:
		"egg":
			var shell := PackedVector2Array()
			for k in 25:
				var a := TAU * k / 24.0
				shell.append(c + Vector2(sin(a) * 0.68, -cos(a) * (0.92 if cos(a) > 0.0 else 0.76) + 0.1) * r)
			draw_colored_polygon(shell.slice(0, 24), Color("#fff6dc"))
			draw_polyline(shell, Color("#8a6a3c"), maxf(1.0, r * 0.14), true)
			for spot in [Vector2(-0.24, -0.22), Vector2(0.26, 0.08), Vector2(-0.16, 0.42)]:
				draw_circle(c + spot * r, r * 0.17, Color("#4faf5c"), true, -1.0, true)
		"soil":
			_soil(c, r)
		"sprout":
			_soil(c, r)
			draw_line(c + Vector2(0, 0.5) * r, c + Vector2(0, 0.05) * r, Color("#4f9a3c"), r * 0.12, true)
			_leaves(c + Vector2(0, 0.1) * r, r)
		"gear":
			for i in 8:
				var d := Vector2.from_angle(TAU * i / 8.0)
				draw_line(c + d * r * 0.5, c + d * r * 0.95, ink, r * 0.34)
			draw_circle(c, r * 0.66, ink, true, -1.0, true)
			draw_circle(c, r * 0.28, Color("#3a2410"), true, -1.0, true)
		"gift":
			var red := Color("#d9433f")
			var bow := Color("#ffd447")
			draw_rect(Rect2(c + Vector2(-0.72, -0.1) * r, Vector2(1.44, 0.95) * r), red)
			draw_rect(Rect2(c + Vector2(-0.84, -0.36) * r, Vector2(1.68, 0.34) * r), red.lightened(0.15))
			draw_rect(Rect2(c + Vector2(-0.14, -0.36) * r, Vector2(0.28, 1.21) * r), bow)
			for side in [-1.0, 1.0]:
				draw_arc(c + Vector2(side * 0.3, -0.58) * r, r * 0.24, 0, TAU, 20, bow, r * 0.14, true)
		"card":
			draw_rect(Rect2(c + Vector2(-0.95, -0.68) * r, Vector2(1.9, 1.36) * r), ink)
			draw_circle(c + Vector2(-0.45, -0.16) * r, r * 0.22, Color("#3a2410"), true, -1.0, true)
			draw_rect(Rect2(c + Vector2(-0.75, 0.14) * r, Vector2(0.6, 0.3) * r), Color("#3a2410"))
			for i in 3:
				draw_line(c + Vector2(0.1, -0.35 + 0.33 * i) * r, c + Vector2(0.75, -0.35 + 0.33 * i) * r, Color("#3a2410"), r * 0.13)
		"medal0", "medal1", "medal2", "medal3":
			var metal: Color = {"medal0": Color("#b5a37c"), "medal1": Color("#cd8a4b"), "medal2": Color("#c3ccd6"), "medal3": Color("#ffcf3f")}[what]
			for side in [-1.0, 1.0]:
				draw_colored_polygon(PackedVector2Array([c + Vector2(side * 0.1, -0.1) * r, c + Vector2(side * 0.75, -1.0) * r, c + Vector2(side * 0.3, -1.0) * r, c + Vector2(-side * 0.2, -0.2) * r]),
					Color("#a89a7c") if what == "medal0" else Color("#4a7fd0") if side < 0 else Color("#d9433f"))
			draw_circle(c + Vector2(0, 0.28) * r, r * 0.68, metal.darkened(0.3), true, -1.0, true)
			draw_circle(c + Vector2(0, 0.28) * r, r * 0.56, metal, true, -1.0, true)
			var star := PackedVector2Array()
			for k in 10:
				star.append(c + Vector2(0, 0.28) * r + Vector2.from_angle(TAU * k / 10.0 - PI / 2.0) * r * (0.4 if k % 2 == 0 else 0.17))
			draw_colored_polygon(star, metal.lightened(0.45))
		"weather0", "weather1":
			var sun := Color("#ffcf3f") if what == "weather1" else Color("#ffe9a0")
			for i in 8:
				var d := Vector2.from_angle(TAU * i / 8.0)
				draw_line(c + d * r * 0.62, c + d * r * (1.0 if what == "weather1" else 0.85), sun, r * 0.16, true)
			draw_circle(c, r * 0.48, sun, true, -1.0, true)
		"weather2":
			_cloud(c + Vector2(0, -0.25) * r, r * 0.8, Color("#c9d6e6"))
			for i in 3:
				var at := c + Vector2(-0.45 + 0.45 * i, 0.4) * r
				draw_line(at, at + Vector2(-0.12, 0.45) * r, Color("#6db4ff"), r * 0.15, true)
		"weather3":
			for i in 4:
				var y := c.y + (-0.6 + 0.4 * i) * r
				var x := c.x + (0.15 if i % 2 == 0 else -0.15) * r
				draw_line(Vector2(x - 0.7 * r, y), Vector2(x + 0.7 * r, y), Color("#e3bb6b"), r * 0.19, true)
		"weather4":
			for i in 3:
				var d := Vector2.from_angle(PI * i / 3.0 + PI / 2.0)
				draw_line(c - d * r * 0.85, c + d * r * 0.85, Color("#dff4ff"), r * 0.15, true)
			draw_circle(c, r * 0.2, Color("#dff4ff"), true, -1.0, true)
		"weather5":
			_cloud(c + Vector2(0, -0.3) * r, r * 0.75, Color("#a9a7bd"))
			for i in 2:
				var y := c.y + (0.35 + 0.35 * i) * r
				draw_line(Vector2(c.x - 0.75 * r, y), Vector2(c.x + 0.75 * r, y), Color("#a9a7bd"), r * 0.17, true)
		"weather6":
			for i in 3:
				var y := c.y + (-0.5 + 0.45 * i) * r
				var reach: float = [0.45, 0.75, 0.3][i]
				draw_line(Vector2(c.x - 0.85 * r, y), Vector2(c.x + reach * r, y), Color("#d5efe6"), r * 0.15, true)
				draw_arc(Vector2(c.x + reach * r, y - 0.17 * r), r * 0.17, -PI * 0.5 - 1.2, PI * 0.5, 12, Color("#d5efe6"), r * 0.13, true)
