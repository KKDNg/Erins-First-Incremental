# pics

Your own creature pictures, one per Pokédex number (currently 0001.webp to 1025.webp). Phone and desktop builds pack them in; the website downloads each one when its creature appears.

The game reads the first number in each file name, so `1.png`, `001.png` and `25-pikachu.png` all work. Numbers 1 to 1025. PNG, WebP, JPG or SVG. If two files share a number, the one named with just the number is used.

Numbers with no picture keep the drawn placeholder. Small pixel-art pictures (160px wide or less) stay sharp when scaled up.

After adding pictures, open the project in Godot once (or export) so it imports them.
