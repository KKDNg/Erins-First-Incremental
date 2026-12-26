# images

All the pictures the game uses. This is the only place to add or change them.

- `creatures/`: the 1,025 creatures, named by Pokédex number (`0001.webp` to `1025.webp`). To replace one, add your picture with the same number, like `25.png` or `0025.png`. A PNG or JPG beats the old WebP by itself.
- `shiny/`: the 1,025 shiny pictures, named by Pokédex number like `creatures/`. To replace one, add yours with the same number.
- `types/`: the type icons, named by type (`fire.png`). To replace one, save over it. Kanto uses 15 types; `dark` and `steel` appear with Johto, `fairy` with Kalos and `stellar` with Paldea.
- `badges/`: optional. Add `Boulder Badge.png` (or just `boulder.png`) to replace the drawn badge. The same goes for ribbons (`Lorelei's Ribbon.png`) and trophies (`Kanto Trophy.png`).
- `trainers/`: optional. Add `Brock.png`, `Lorelei.png`, `Blue.png` and so on, and they appear on their gym card and in their battle. All names are in `NAMES.md`.
- `items/`: optional. Held items, like `Life Orb.png`. All names are in `NAMES.md`.
- `skills/`: empty. The skill buttons use the type icons, so nothing is needed here for now.
- `other/`: add `trainer.png` here to give the Trainer (the first monster) a picture. Anything else (backgrounds, coins, buttons, the app icon) can go here too: name it after what it is for and tell Claude.

PNG, WebP or JPG. Transparent backgrounds look best. Size does not matter: the build shrinks big ones.

After adding files, tell Claude, or upload them to GitHub yourself: the website rebuilds with them in about 5 minutes.
