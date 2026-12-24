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

BudgetVice is built on PascalVODKA. The same automatic test with both, on a GTX 1060 6 GB:

| | PascalVODKA 0.9.13 | BudgetVice (test build, 23 December) |
|---|---|---|
| Average | 14.3 fps | **18.1 fps** |
| Worst 1 % of frames | 9.7 fps | **12.4 fps** |
| Frames of 0.1 s or longer, in 2 minutes | 26 | **6** |
| Video memory | 5,589 MB | **4,502 MB** |
| Over the memory Windows allows it | 9 of 11 checks | **0 of 12** |

## What we changed

- **3D models:** we reworked meshemu, the patch that lets GTX 10 cards draw them. One of the changes alone takes a frame from 65.8 to 58.9 ms. Far fewer roads and walls are missing while shaders are being prepared.
- **Frame generation:** in fast drives, half of the generated pictures never reached the screen. Now 99 % do.
- **Stutter:** two sets of fixes for long frames. In its test, the second raised the worst 1 % in fast drives from 10.0 to 11.9 fps.
- **Loading:** at 150 km/h, buildings typically have their full detail after 0.9 s instead of 2.0.
- **Trees:** 36 % less flicker while you stand still in the forest, with frame generation on.
- **Game speed:** no slow motion between 10 and 15 fps.
- **Newer base:** VODKA 0.9.1 instead of 0.7.5.
- **Launcher:** one small window in place of the installer, the old launcher and the start scripts.

*How it was measured:* with a Ryzen 5 3600 and 16 GB of RAM, at 1664x936 with FSR, one run each, real frames only. Most of the views stand still. Eight of ten count; in the other two PascalVODKA was still preparing shaders. It ran on 20 December without frame generation, BudgetVice with it. Version 1.0.0 is newer than the test build and has not run this test yet: it loads the world sooner, which costs about 1.6 fps in fast drives. The numbers in the list are from BudgetVice without and with the change. [All numbers](docs/history.md)

## Build it yourself

Get the [source](https://github.com/Fahad0141/budgetvice), install [Rust](https://rustup.rs) and Visual Studio's C++ build tools with the Windows SDK, then run `Build.cmd`. The result is `dist\BudgetVice`; move it out of the source folder before you play.

## Credits

Built on VODKA, PascalVODKA and other free projects: [CREDITS.md](CREDITS.md) names them, [CHANGELOG.md](CHANGELOG.md) what is new. Licence: GPL-3.0. Made with AI assistance (Claude Code).

No game files are included, and this project has nothing to do with the game's makers.
