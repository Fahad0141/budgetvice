# Changes

## 1.0.0 (24 December 2026)

The first version under this name. It continues gtx10-vodka-0.8 v1.0, which "before" means here.

**New**

- `vice.exe`: asks for the game folder, resolution, quality, frame generation, textures, shadows, traffic and full
  screen, prepares the shaders and starts the game. It replaces the installer, the old launcher and the start scripts.
- A newer base: VODKA 0.9.1 and what PascalVODKA added up to 0.9.16.

**Faster and smoother**

- 18.3 instead of 16.1 fps on average, and 9 instead of 23 freezes of 0.1 s or longer on the same route (measured on 23
  December, before the work on loading below; so was the video memory).
- The game's 3D models are drawn with less work: a whole frame takes 58.9 instead of 65.8 ms on the same drive.
- Two sets of fixes for long frames while driving: the worst 1 % rose from 8.0 to 9.4 fps with the first, and from 9.9 to
  11.8 fps with the second.
- Buildings and textures load in time at 150 km/h. This costs 1.6 fps there, half of it because more is drawn.
- Generated pictures reach the screen even when the card is full.
- The game keeps its normal speed down to 10 fps; before, it went into slow motion below 15.

**Better picture**

- Trees: 36 % less flicker while standing in the forest.
- Generated pictures flicker less and keep narrow lights at night (in recorded frames).
- The city's own lights at night, and cleaner light indoors.
- Pieces of the ground that were missing are drawn, and floors, walls and roads are no longer missing while shaders are
  still being prepared.

**Less memory**

- 4,502 instead of 4,977 MB of video memory.

**Taken out**

- What only the base projects needed: their launcher, installer, Linux files, benchmark tools and upkeep documents.

[docs/history.md](docs/history.md) has every change in detail, with who wrote it and how to switch it off.
