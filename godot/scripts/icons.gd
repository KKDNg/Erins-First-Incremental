extends Control
## Small drawn pictures: a gear, a wrapped present and the weathers.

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


func _draw() -> void:
	var r := minf(size.x, size.y) * 0.5
	var c := size * 0.5
	match what:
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
