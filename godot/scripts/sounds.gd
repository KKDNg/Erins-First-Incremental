extends Node
## Plays the short sounds in res://sounds (made by tools/make_sounds.py). The volume is kept in user://settings.json,
## apart from the game itself. The same sound never plays twice within a moment, however much happens at once.

const SETTINGS := "user://settings.json"
const NAMES := ["click", "learn", "join", "evolve", "badge", "shiny", "gift", "points", "battle", "fail", "skill"]

var volume := 0.4  # 0 = off
var _streams := {}
var _players: Array[AudioStreamPlayer] = []
var _last := {}


func _ready() -> void:
	for n in NAMES:
		var file := "res://sounds/%s.wav" % n
		if ResourceLoader.exists(file):
			_streams[n] = load(file)
	for i in 4:
		var p := AudioStreamPlayer.new()
		add_child(p)
		_players.append(p)
	var saved = JSON.parse_string(FileAccess.get_file_as_string(SETTINGS)) if FileAccess.file_exists(SETTINGS) else null
	if typeof(saved) == TYPE_DICTIONARY:
		volume = clampf(float(saved.get("volume", volume)), 0.0, 1.0)


## How many sounds were found.
func count() -> int:
	return _streams.size()


func set_volume(v: float) -> void:
	volume = clampf(v, 0.0, 1.0)
	var f := FileAccess.open(SETTINGS, FileAccess.WRITE)
	if f:
		f.store_string(JSON.stringify({"volume": volume}))


func play(sound: String) -> void:
	if volume <= 0.0 or not _streams.has(sound):
		return
	var now := Time.get_ticks_msec()
	if now - int(_last.get(sound, -1000)) < 90:
		return
	_last[sound] = now
	var free: AudioStreamPlayer = _players[0]
	for p in _players:
		if not p.playing:
			free = p
			break
	free.stream = _streams[sound]
	free.volume_db = linear_to_db(volume)
	free.play()
