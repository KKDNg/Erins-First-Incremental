class_name Pics
## Your own creature pictures. tools/sync_images.py copies them here from images/creatures and images/shiny.
## A shiny picture is asked for by its Pokédex number plus SHINY.
## The first number in a file name is its Pokédex number: 1.png, 0001.webp and 25-name.png all work.
## If two files share a number, the one named with just the number wins.
##
## Desktop and phone builds pack the pictures into the game (res://pics).
## The website does not, so the first load stays small: the Pages workflow copies them next to the
## game as pics/0001.webp ... with pics/manifest.json, and each one downloads when its creature appears.

const SHINY := 10000
const FOLDERS := {0: "pics", SHINY: "shiny"}  # added to the number -> folder, both in the game and on the website
const EXTENSIONS := ["png", "webp", "jpg", "jpeg", "svg"]

static var _paths := {}  # dex number -> res:// path (packed builds) or file name (website)
static var _cache := {}  # dex number -> Texture2D
static var _pending := {}  # dex number -> true while downloading
static var _scanned := false
static var _host: Node = null
static var _on_ready := Callable()
static var _base_url := ""


static func is_web() -> bool:
	return OS.has_feature("web")


## Call once from the main scene. `on_ready(dex_number)` is called when a downloaded picture arrives
## (and with 0 when the website's picture list has loaded).
static func setup(host: Node, on_ready: Callable) -> void:
	_host = host
	_on_ready = on_ready
	if is_web():
		_scanned = true
		_base_url = str(JavaScriptBridge.eval("new URL('.', document.baseURI).href", true))
		for extra: int in FOLDERS:
			_download(_base_url + FOLDERS[extra] + "/manifest.json", func(body: PackedByteArray) -> void:
				var data = JSON.parse_string(body.get_string_from_utf8())
				if typeof(data) == TYPE_DICTIONARY:
					for k in data:
						_paths[int(k) + extra] = "%s/%s" % [FOLDERS[extra], data[k]]
				_notify(0))
	else:
		scan()


static func scan() -> void:
	_paths.clear()
	_cache.clear()
	_scanned = true
	for extra: int in FOLDERS:
		_scan_folder("res://" + FOLDERS[extra], extra)


static func _scan_folder(dir: String, extra: int) -> void:
	var files := PackedStringArray()
	if ResourceLoader.has_method("list_directory"):
		files = ResourceLoader.list_directory(dir)
	elif DirAccess.dir_exists_absolute(dir):
		files = DirAccess.get_files_at(dir)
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
		if not _paths.has(n + extra) or (p and not is_plain.get(n, false)):
			_paths[n + extra] = dir + "/" + name
			is_plain[n] = p


static func count() -> int:
	if not _scanned:
		scan()
	return _paths.size()


## Picture for a Pokédex number, or null to use the drawing for now.
## On the website this starts a download and returns null; on_ready fires when it arrives.
static func get_picture(dex_number: int) -> Texture2D:
	if not _scanned:
		scan()
	if _cache.has(dex_number):
		return _cache[dex_number]
	if not _paths.has(dex_number):
		return null
	if is_web():
		prefetch(dex_number)
		return null
	var tex: Texture2D = load(_paths[dex_number]) as Texture2D
	_cache[dex_number] = tex
	return tex


## Website only: start downloading a picture ahead of time (does nothing elsewhere).
static func prefetch(dex_number: int) -> void:
	if not is_web() or _cache.has(dex_number) or _pending.has(dex_number) or not _paths.has(dex_number):
		return
	_pending[dex_number] = true
	var file: String = _paths[dex_number]
	_download(_base_url + file, func(body: PackedByteArray) -> void:
		_pending.erase(dex_number)
		var img := Image.new()
		var err := ERR_FILE_UNRECOGNIZED
		match file.get_extension().to_lower():
			"webp": err = img.load_webp_from_buffer(body)
			"png": err = img.load_png_from_buffer(body)
			"jpg", "jpeg": err = img.load_jpg_from_buffer(body)
		if err == OK:
			img.generate_mipmaps()  # so it stays smooth in the heroes list
			_cache[dex_number] = ImageTexture.create_from_image(img)
			_notify(dex_number))


static func _download(url: String, done: Callable) -> void:
	if _host == null:
		return
	var req := HTTPRequest.new()
	# The browser already unzips gzip responses; letting Godot try again fails on the website.
	req.accept_gzip = false
	_host.add_child(req)
	req.request_completed.connect(func(result: int, code: int, _headers: PackedStringArray, body: PackedByteArray) -> void:
		req.queue_free()
		if result == HTTPRequest.RESULT_SUCCESS and code == 200:
			done.call(body))
	if req.request(url) != OK:
		req.queue_free()


static func _notify(dex_number: int) -> void:
	if _on_ready.is_valid():
		_on_ready.call(dex_number)
