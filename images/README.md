# images

Drop new pictures here, then tell Claude they are there. Claude resizes them, puts them in the game and uploads them.

- `creatures/`: named by Pokédex number, like `25.png` or `0025.png`. Replaces the picture that number has now.
- `types/`: named by type, like `fire.png` or `fire.svg`.
- `skills/`: pictures for the skill slots in the middle column. Any clear name.
- `other/`: anything else (backgrounds, coins, buttons, the app icon). Name it after what it is for.

PNG, WebP, JPG or SVG. Transparent backgrounds look best.

Nothing in this folder is used by the game directly. The game reads `godot/pics` and `godot/types`.
