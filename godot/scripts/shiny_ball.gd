extends Control
## How many times a family was found shiny: a ball with the number next to it. The ball is the owner's picture
## (images/items/Master Ball.png) if there is one, otherwise a plain purple one with a sparkle.

const PICTURE := "res://items/masterball.png"

var times := 0
var _ball := 20.0
var _picture: Texture2D


func setup(ball_px: float) -> void:
	_ball = ball_px
	mouse_filter = Control.MOUSE_FILTER_PASS
	texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS
	size_flags_vertical = Control.SIZE_SHRINK_CENTER
	if ResourceLoader.exists(PICTURE):
		_picture = load(PICTURE)
	visible = false


func show_times(n: int) -> void:
	if n == times:
		return
	times = n
	visible = n > 0
	tooltip_text = "Found Shiny %s\nx%d Damage" % ["Once" if n == 1 else "%d Times" % n, n + 1]
	custom_minimum_size = Vector2(_ball + 3.0 + _text_size().x, _ball)
	size = custom_minimum_size
	queue_redraw()


func _font_px() -> int:
	return int(_ball * 0.85)


func _text_size() -> Vector2:
	return get_theme_default_font().get_string_size("x%d" % times, HORIZONTAL_ALIGNMENT_LEFT, -1, _font_px())


func _draw() -> void:
	if times == 0:
		return
	var c := Vector2(_ball, _ball) * 0.5
	if _picture:
		draw_texture_rect(_picture, Rect2(Vector2.ZERO, Vector2(_ball, _ball)), false)
	else:
		draw_circle(c, _ball * 0.5, Color("#4a1f73"), true, -1.0, true)
		draw_circle(c, _ball * 0.42, Color("#8b46c9"), true, -1.0, true)
		draw_circle(c - Vector2(0.12, 0.14) * _ball, _ball * 0.24, Color(1, 1, 1, 0.18), true, -1.0, true)
		var pts := PackedVector2Array()
		for k in 8:
			pts.append(c + Vector2.from_angle(PI * k / 4.0) * _ball * (0.34 if k % 2 == 0 else 0.11))
		draw_colored_polygon(pts, Color("#ffe27a"))
	var font := get_theme_default_font()
	var at := Vector2(_ball + 3.0, c.y + font.get_ascent(_font_px()) * 0.5 - font.get_descent(_font_px()) * 0.5)
	draw_string_outline(font, at, "x%d" % times, HORIZONTAL_ALIGNMENT_LEFT, -1, _font_px(), 6, Color("#fff6da"))
	draw_string(font, at, "x%d" % times, HORIZONTAL_ALIGNMENT_LEFT, -1, _font_px(), Color("#6a2c91"))
