extends Control
## A badge, ribbon or trophy: the owner's picture from images/badges if there is one, otherwise a drawn
## medal in the type's colour. Dark until it is earned.

var colour := Color.GRAY
var shape := 0
var earned := false
var times := 0
var gold := false
var icon: Texture2D
var picture: Texture2D


## "Boulder Badge" -> "boulder", so images/badges/boulder.png or "Boulder Badge.png" both work.
static func file_key(prize: String) -> String:
	var out := ""
	for ch in prize.to_lower().replace("badge", ""):
		if (ch >= "a" and ch <= "z") or (ch >= "0" and ch <= "9"):
			out += ch
	return out


## `region` first tells apart badges that several regions have ("Paldea Bug Badge.png").
func setup(region: String, prize: String, colour_: Color, shape_: int, gold_: bool, type_icon: Texture2D) -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS
	colour = colour_
	shape = shape_
	gold = gold_
	icon = type_icon
	for key in [file_key(region + prize), file_key(prize)]:
		var path := "res://badges/%s.png" % key
		if picture == null and ResourceLoader.exists(path):
			picture = load(path)
	resized.connect(queue_redraw)


## How many times it was won. From two on the number shows in the corner.
func set_earned(n: int) -> void:
	if n != times:
		times = n
		earned = n > 0
		queue_redraw()


func _draw() -> void:
	_draw_badge()
	if times > 1:
		var font := get_theme_default_font()
		var text := "x%d" % times
		var at := Vector2(size.x - font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, 18).x, size.y - 1.0)
		draw_string_outline(font, at, text, HORIZONTAL_ALIGNMENT_LEFT, -1, 18, 6, Color("#2b1a05"))
		draw_string(font, at, text, HORIZONTAL_ALIGNMENT_LEFT, -1, 18, Color.WHITE)


func _draw_badge() -> void:
	var c := size / 2.0
	var r := minf(size.x, size.y) / 2.0 - 1.0
	var shade := Color.WHITE if earned else Color(0.28, 0.25, 0.23)
	if picture:
		var s := minf(size.x / picture.get_width(), size.y / picture.get_height())
		var px := picture.get_size() * s
		draw_texture_rect(picture, Rect2(c - px / 2.0, px), false, shade)
		return
	var base := Color("#ffcc33") if gold else colour
	if not earned:
		base = base.lerp(Color("#4a4038"), 0.8)
	_medal(c, r, base.darkened(0.45))
	_medal(c, r * 0.88, base)
	_medal(c + Vector2(-r * 0.05, -r * 0.08), r * 0.66, base.lightened(0.22))
	if icon:
		var half := r * 0.5
		draw_texture_rect(icon, Rect2(c - Vector2(half, half), Vector2(half, half) * 2.0), false, shade)


## Eight different outlines, so the badges of a region do not all look the same. The trophy is a star.
func _medal(c: Vector2, r: float, col: Color) -> void:
	var points: int = 5 if gold else [8, 6, 10, 7, 4, 12, 5, 9][shape % 8]
	var dip: float = 0.55 if gold else [0.92, 0.86, 0.8, 0.9, 0.84, 0.88, 0.74, 0.82][shape % 8]
	var pts := PackedVector2Array()
	for i in points * 2:
		var a := -PI / 2.0 + PI * i / points
		pts.append(c + Vector2.from_angle(a) * (r if i % 2 == 0 else r * dip))
	draw_colored_polygon(pts, col)
