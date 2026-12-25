class_name Pics
## Your own creature pictures, from the res://pics folder.
## The first number in a file name is its Pokédex number: 1.png, 001.png and 25-name.png all work.
## If two files share a number, the one named with just the number wins.

const DIR := "res://pics"
const EXTENSIONS := ["png", "webp", "jpg", "jpeg", "svg"]

static var _paths := {}
static var _cache := {}
static var _scanned := false


static func scan() -> void:
	_paths.clear()
	_cache.clear()
	_scanned = true
	var files := PackedStringArray()
	if ResourceLoader.has_method("list_directory"):
		# Godot 4.4+: lists imported resources correctly in exported games too.
		files = ResourceLoader.list_directory(DIR)
	elif DirAccess.dir_exists_absolute(DIR):
		files = DirAccess.get_files_at(DIR)
	var re := RegEx.create_from_string("(\\d{1,4})")
	var plain := RegEx.create_from_string("^\\D*0*\\d+\\.\\w+$")
	var is_plain := {}
	for f in files:
		var name := f.trim_suffix(".import").trim_suffix(".remap")
		if not EXTENSIONS.has(name.get_extension().to_lower()):
			continue
		var m := re.search(name)
		if m == null:
			continue
		var n := int(m.get_string(1))
		if n < 1 or n > 1025:
			continue
		var p := plain.search(name) != null
		if not _paths.has(n) or (p and not is_plain.get(n, false)):
			_paths[n] = DIR + "/" + name
			is_plain[n] = p


static func count() -> int:
	if not _scanned:
		scan()
	return _paths.size()


## Picture for a Pokédex number, or null to use the drawing.
static func get_picture(dex_number: int) -> Texture2D:
	if not _scanned:
		scan()
	if not _paths.has(dex_number):
		return null
	if not _cache.has(dex_number):
		var tex: Texture2D = load(_paths[dex_number]) as Texture2D
		_cache[dex_number] = tex
	return _cache[dex_number]
