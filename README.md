# BudgetVice

Plays your own copy of the game on **GTX 10 graphics cards**. Made and tested on a GTX 1060 with 6 GB.

<img src="docs/vice.png" width="468" alt="vice.exe asks for the game folder, resolution, quality, frame generation, textures, shadows, traffic and screen, and has a Play button">

## Play

1. Download **BudgetVice-1.0.0.zip** from [Releases](https://github.com/Fahad0141/budgetvice/releases) and unpack it, for example into `C:\Games`.
2. Start **`vice.exe`** and choose the folder of your copy of the game: the unpacked one, with `game_scarlett_master.exe` in it.
3. Press **Play**. The first time, it prepares the game's shaders, which takes about 15 to 25 minutes. It may ask once for administrator rights, to raise a limit of the NVIDIA driver.

You need Windows 10 or 11, a GTX 10 card with 4 GB or more and a current driver, a processor with AVX2, 16 GB of RAM (leave Windows' page file on automatic) and 20 GB of free disk space. The program is not signed: if Windows warns about it, choose *More info* and *Run anyway*.

In the game: **F10** settings, **F9** frame rate, **Alt+Enter** full screen. Your saves are in the `data` folder.

## What is better

| | Before | BudgetVice |
|---|---|---|
| Average | 16.1 fps | **18.3 fps** |
| Freezes of 0.1 s or longer | 23 | **9** |
| Worst 1 % of frames in fast drives | 9.9 fps | **11.8 fps** |
| Buildings in full detail after | 2.0 s | **0.9 s** |
| Slowest textures sharp after | 2.1 s | **1.5 s** |
| Flicker in trees | | **36 % less** |
| Video memory | 4,977 MB | **4,502 MB** |

- **One simple launcher** instead of an installer and start scripts.
- **Smoother driving:** fewer and shorter freezes, and the world loads in time.
- **Frame generation** (2x) on cards that have none of their own.
- **Calmer picture:** less flicker in trees and in the distance, and city lights at night.
- **No missing roads or walls** while shaders are still being prepared.

*Before* is the previous version, or this one with the fix switched off. Measured on a GTX 1060 6 GB with a Ryzen 5 3600 and 16 GB of RAM, on the same automatic drives at 1664x936; only real frames count. The rows come from different tests with few passes: a guide, not a promise. Average, freezes and video memory were measured on 23 December, before the last work on loading, which costs about 1.6 fps in the fastest drives.

## Build it yourself

Get the [source](https://github.com/Fahad0141/budgetvice), install [Rust](https://rustup.rs) and Visual Studio's C++ build tools with the Windows SDK, then run `Build.cmd`. The result is `dist\BudgetVice`; move it out of the source folder before you play.

## Credits

Built on VODKA, PascalVODKA and other free projects: [CREDITS.md](CREDITS.md) names them, [CHANGELOG.md](CHANGELOG.md) what is new. Licence: GPL-3.0. Made with AI assistance (Claude Code).

No game files are included, and this project has nothing to do with the game's makers.
