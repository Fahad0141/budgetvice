# Changes

## Unreleased (pv-fixes)

**Fixed**

- The game no longer closes about five seconds after a start (0x80000003 at title+0x31F50): a call that would take
  memory from a frame heap the game has not laid out yet now returns having done nothing. With the race forced, 10 of
  10 starts stopped without the fix and 0 of 10 with it. From PascalVODKA PR #5; see docs/startup-frame-heap-race.md.
- The sun is no longer missing in about one launch in three: the lighting split (`LARP_LIGHTING_SPLIT`) is now off
  unless set to `1` (34 of 87 launches without the sun with it on, 0 of 86 with it off; no measured fps cost).
- No dark red shade on sunny orange ground: the indirect-light stand-in now adds the missing brightness as a whole
  colour instead of taking the larger value per channel (clearly reddened shade 17-25 % of the yard before, 5 % after;
  no frame cost). `LARP_AMBIENT_WHOLE=0`, or `whole=0` in `ambient-live.txt` while playing, brings the old way back.
  From PascalVODKA 284c2bd7.
- Runs on CPUs without AVX2: the engine is built for x86-64-v3 (AVX2, FMA), so such a CPU stopped at once. The package
  now also holds `engine\vodka-v2.exe`, built for x86-64-v2, and `vice.exe` starts it on a CPU without AVX2 or FMA
  (about 39 MB more in the download; `build.ps1 -NoAvx2Engine` leaves it out).

## 1.0.0 (24 December 2026)

The first version under this name. It is built on PascalVODKA. Where a number is not compared with PascalVODKA by name, it
is from this program without and with the change.

**New**

- `vice.exe`: asks for the game folder, resolution, quality, frame generation, textures, shadows, traffic and full
  screen, prepares the shaders and starts the game. It replaces the installer, the old launcher and the start scripts.
- A newer base: VODKA 0.9.1 and what PascalVODKA added up to 0.9.16.

**Faster and smoother**

- A test build of 23 December made 18.1 fps on average where PascalVODKA 0.9.13 made 14.3, and 6 frames of 0.1 s or longer
  instead of 26 (eight views, one run each; the video memory below is from the same runs). It did not have the fixes for
  stutter and loading below yet.
- The game's 3D models are drawn with less work: a whole frame takes 58.9 instead of 65.8 ms on the same route. The patch
  behind it, meshemu by JamieTheAnything and cicicitroen, was reworked for this: [what is new in
  it](https://github.com/Fahad0141/budgetvice/blob/main/third-party/meshemu/CHANGELOG.md).
- Two sets of fixes for long frames while driving: the worst 1 % rose from 8.0 to 9.4 fps with the first (together with
  three changes of VODKA 0.9.1), and from 10.0 to 11.9 fps with the second.
- Buildings and textures load sooner at 150 km/h: buildings typically have their full detail after 0.9 s instead of 2.0. This
  costs 1.6 fps there, a little less than half of it because more is drawn.
- Generated pictures reach the screen even when the card is full: 99 % of them in fast drives instead of 50 %.
- The game keeps its normal speed down to 10 fps; without this it goes into slow motion below 15.

**Better picture**

- Trees: 36 % less flicker while standing in the forest, with frame generation on.
- Generated pictures flicker less and keep narrow lights at night (in recorded frames).
- The city's own lights at night, and cleaner light indoors.
- Pieces of the ground that were missing are drawn, and far fewer floors, walls and roads are missing while shaders are
  still being prepared.

**Less memory**

- 4,502 MB of video memory where PascalVODKA 0.9.13 takes 5,589, and in 12 checks never over what Windows allows it
  (PascalVODKA: in 9 of 11). The pool for the game's render targets takes 889 MB instead of 1,346.

**Taken out**

- What only the base projects needed: their launcher, installer, Linux files, benchmark tools and upkeep documents.

[docs/history.md](docs/history.md) has every change in detail, with who wrote it and how to switch it off.
