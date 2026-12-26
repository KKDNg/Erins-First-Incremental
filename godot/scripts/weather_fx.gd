extends Control
## The weather on the stage, drawn in front of the creature: rain, snow, sand, fog, wind and sunlight. Light enough to
## see everything through it. `kind` is the weather's number in the rules (0 clear skies ... 6 strong winds), or -1.

var kind := -1:
	set(v):
		if v != kind:
			kind = v
			_strength = 0.0
			visible = v > 0
			queue_redraw()

var _t := 0.0
var _strength := 0.0
var _seeds := PackedVector3Array()


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	visible = false
	var rng := RandomNumberGenerator.new()
	rng.seed = 5
	for i in 70:
		_seeds.append(Vector3(rng.randf(), rng.randf(), rng.randf()))


func _process(delta: float) -> void:
	if not visible:
		return
	_t += delta
	_strength = minf(1.0, _strength + delta)
	queue_redraw()


func _draw() -> void:
	var w := size.x
	var h := size.y
	var a := _strength
	match kind:
		1:  # sunlight: a warm glow and slow rays from the top left
			draw_rect(Rect2(0, 0, w, h), Color(1.0, 0.82, 0.35, 0.07 * a))
			for i in 5:
				var turn := 0.28 + i * 0.24 + 0.05 * sin(_t * 0.4 + i)
				var from := Vector2(-w * 0.05, -h * 0.05)
				var far := maxf(w, h) * 1.5
				var ray := PackedVector2Array([from, from + Vector2.from_angle(turn) * far, from + Vector2.from_angle(turn + 0.10) * far])
				draw_colored_polygon(ray, Color(1.0, 0.9, 0.5, (0.07 + 0.03 * sin(_t * 0.8 + i * 1.7)) * a))
		2:  # rain
			draw_rect(Rect2(0, 0, w, h), Color(0.2, 0.35, 0.6, 0.10 * a))
			for s in _seeds:
				var y := fposmod(s.y + _t * (1.3 + s.z * 0.5), 1.1) * h
				var x := fposmod(s.x - y / h * 0.12, 1.0) * w
				draw_line(Vector2(x, y), Vector2(x - 4, y + 18 + 10 * s.z), Color(0.75, 0.87, 1.0, (0.25 + 0.25 * s.z) * a), 1.6)
		3:  # sandstorm
			draw_rect(Rect2(0, 0, w, h), Color(0.8, 0.62, 0.3, 0.14 * a))
			for s in _seeds:
				var x := fposmod(s.x + _t * (0.5 + s.z * 0.7), 1.1) * w
				var y := (s.y + 0.02 * sin(_t * 3.0 + s.x * 20.0)) * h
				draw_line(Vector2(x, y), Vector2(x - 14 - 26 * s.z, y + 2), Color(0.95, 0.8, 0.5, (0.15 + 0.3 * s.z) * a), 1.5 + 1.5 * s.z)
		4:  # snow
			for s in _seeds:
				var y := fposmod(s.y + _t * (0.07 + s.z * 0.09), 1.05) * h
				var x := fposmod(s.x + 0.03 * sin(_t * (0.5 + s.z) + s.x * 30.0), 1.0) * w
				draw_circle(Vector2(x, y), 1.6 + 2.6 * s.z, Color(1, 1, 1, (0.45 + 0.4 * s.z) * a))
		5:  # fog
			for i in 14:
				var s := _seeds[i]
				var x := (fposmod(s.x + _t * (0.012 + 0.02 * s.z), 1.5) - 0.25) * w
				var y := (0.3 + 0.65 * s.y) * h
				for k in 4:
					draw_circle(Vector2(x, y), (0.22 - k * 0.045) * w, Color(0.82, 0.82, 0.92, 0.028 * a))
		6:  # strong winds
			for i in 12:
				var s := _seeds[i]
				var x := fposmod(s.x + _t * (0.35 + 0.3 * s.z), 1.4) * w - 0.2 * w
				var y := (0.12 + 0.75 * s.y) * h
				var pts := PackedVector2Array()
				for k in 14:
					pts.append(Vector2(x - k * 9.0, y + 9.0 * sin(k * 0.35 + s.z * 9.0)))
				draw_polyline(pts, Color(1, 1, 1, 0.22 * a), 2.0, true)
