# Credits

BudgetVice is free software (GPL-3.0) and most of it is other people's work. This file names the projects it comes from; the authors of single changes are in [docs/history.md](docs/history.md) and in the code.

## This project

- **BudgetVice**, maintained by Fahad Hussain, with AI assistance (Claude Code): the launcher, and the work on speed, stutters, loading, flicker and video memory for 6 GB cards that [CHANGELOG.md](CHANGELOG.md) lists. It continues gtx10-vodka-0.8, a fork of PascalVODKA on a newer VODKA. What was taken from pull requests and other forks is named in [docs/history.md](docs/history.md), each with its author and number, and in the code it went into.

## The fork it is based on

- **PascalVODKA** — maintained by CheatoOfficial and contributors: [CheatoOfficial/pascalvodka](https://github.com/CheatoOfficial/pascalvodka).
  - Ported the GTX 10 pack onto VODKA.
  - Ported MVFG (multi-frame generation on any card, by Omnicrash; see [below](#where-mvfg-comes-from)) and `LARP_FG_TURN_RESET` (camera-turn reset).
  - Added the Windows system D3D12 runtime selector (`LARP_AGILITY=0`), the `exposure` setting, optional full pipeline retention at startup, the MVFG HUD-less capture, `LARP_HITCH_MS` hitch logging, and `LARP_RESERVE_F5` for the Kerosene trainer.

## Base fork

- **VODKA** — by skuza and contributors (GPL-3.0-or-later): [skuza-oss/vodka](https://github.com/skuza-oss/vodka).
  - The high-performance Windows x64 fork of larp that this repository builds on: its CPU-side speed work, launcher, D3D12 submission path, shader replacements, ultrawide support, controls and PC setup.
  - VODKA's own credit list is reproduced [below](#other-upstream-projects-credited-by-vodka) and remains in force.

## GTX 10 pack (source of the Pascal port)

- **pascal-gtx10** — by cicicitroen and contributors (GPL-3.0): [cicicitroen/pascal-gtx10](https://github.com/cicicitroen/pascal-gtx10).
  - Mesh-shader emulation integration (meshemu corner batches, skip lists, async conversion).
  - The indirect-light stand-in and its live tuning file (`ambient-live.txt`).
  - Clean ray misses (`LARP_RT_MISS`), barycentric/16-bit lowering, and the TEX LAYOUT hang skip.
  - The phone-screen-by-day fix, the far-cascade shadow skip (`GTX10_OMBRES`), the `LARP_LEAVE_OUT` skip list, and the pack launcher.

### Where the GTX 10 code comes from

pascal-gtx10 names the projects its changes came from or were adapted from, and the ported code cites their commits. They are credited here as their licenses require:

- **larp** — the Xbox Series compatibility layer; GPL-3.0. [larpcity/larp](https://github.com/larpcity/larp).
- **FF7:Rebirth Mesh-Shaderless patch** ("meshemu") — first written by **JamieTheAnything**; GPL-3.0. The `d3d12.dll` proxy and shader converter that emulate mesh shaders, which `meshemu.rs` drives. Its handling of draws that overflow its working buffer follows **lonewolf0622**'s [DirectMesh](https://github.com/lonewolf0622/Mesh-Shaders-for-Rdna-1-). [JimmyMcThiccus/FF7-Rebirth-Mesh-Shaderless-patch](https://github.com/JimmyMcThiccus/FF7-Rebirth-Mesh-Shaderless-patch).
- **AMRIATO** — by **3amriiato**; GPL-3.0. The corner draws for indirect mesh dispatches, the hardware-adapter choice for two-card systems, the NaN scrub and the preset of left-out mesh programs (`LARP_LEAVE_OUT`). [3amriiato/AMRIATO](https://github.com/3amriiato/AMRIATO).
- **VIctory-NVIDIA** — by **trustno1-coder**; GPL-3.0-or-later. The NaN scrub's origin (`77e13a9`), by way of AMRIATO. The repository is no longer online.
- **VIctory-Hydra** — by **ToLIMan**; GPL-3.0. The indirect-light stand-in (`ambient.rs`) and its hook after the title's dispatches (`60d36c72`). [ToLIManl/VIctory-Hydra](https://github.com/ToLIManl/VIctory-Hydra).
- **VIctory-Belobug-AMD** — by **beloooo**; GPL-3.0-or-later. Where a stand-in for the traced indirect light can go, and its shading in creases (`06031237`, `4f45ab88`, `cd9f78ce`). The original repository is gone; a mirror is at [Dxhiio/VIctory-Belobug-AMD](https://github.com/Dxhiio/VIctory-Belobug-AMD).
- **VIctory-7900XTX** — by **avatarmanz**; GPL-3.0-or-later. The stand-in's light band (`77137b9`, `126acb3`). The repository is no longer online.
- **darner-nomesh-patch** (now larp-nomesh-patch) — by **cgz12345**. The far-cascade shadow skip (`GTX10_OMBRES`) and the barycentric fallback method. [cgz12345/larp-nomesh-patch](https://github.com/cgz12345/larp-nomesh-patch).

### Where MVFG comes from

- **MVFG** — written by **Omnicrash** for larpcity/larp ([#98](https://github.com/larpcity/larp/pull/98), `8f9b63f`), ported from the PS5 frame generator of the same title.
- **ps5-mvfg** — by **Swordpdf** and contributors; GPL-3.0. That PS5 frame generator, where MVFG's rules and their numbers were tuned. [Swordpdf/ps5-mvfg](https://github.com/Swordpdf/ps5-mvfg).
- **`LARP_FG_TURN_RESET`** — first written for pascal-gtx10 in [cicicitroen/pascal-gtx10#27](https://github.com/cicicitroen/pascal-gtx10/pull/27).

## Other upstream projects credited by VODKA

VODKA's own credit list, from its README. The code, fixes or reference behavior of these projects are part of the base this fork inherits.

- **VIctory**, by Marvisak and contributors, provides the original Xbox Series compatibility layer. [VIctory](https://github.com/Marvisak/VIctory).
- **XCL**, by ivall and contributors, served as a reference for title behavior. The resulting fixes were written in VIctory's code. [XCL](https://github.com/ivall/xcl).
- **Darner**, by TrustNo1 and contributors, provided mouse and keyboard bindings, 1:1 mouse look, map and menu hooks, and post-processing shader/hook strips (`depth_of_field`, `vignette`, `aim_vignette`, `dark_edges`, originally by way of VIda and ZiZc3's VI-Patch) ported from `v2026.12.04.01`. Darner also provided the benchmark baseline. [Darner](https://git.gtahub.st/TrustNo1/Darner).
- **larp (CNF build)** by roystonfernz21 and its contributors provided the direct source base for this fork.
- **Community Enhanced larp** (`gamingwithhomie/larp`) and its contributors provided several ported correctness, stability, performance, and screen-effect toggles (save recovery, indirect-record validation, BC7 dictionary decoding, GPU buffer sync/readback, `Wait32BitValueX` mask, Chapter 1 hang fix, upload deduplication, VRAM/RT/query optimizations, and PR #591 screen-effect wiring). [gamingwithhomie/larp](https://github.com/gamingwithhomie/larp).
- **VI-Ultrawide**, by outcome (MIT, Copyright (c) 2026 PicaroDL), provides ultrawide and any-resolution support with a scaled HUD (v0.1.9, built in as `crates/larp-ultrawide`). [outcome/VI-Ultrawide](https://github.com/outcome/VI-Ultrawide).
- **Universal MFG-Unlocker** (`dashdogy/MFG-Unlocker`), not part of this project, unlocks native Streamline DLSS Frame Generation on RTX 20/30/40 GPUs. [dashdogy/MFG-Unlocker](https://github.com/dashdogy/MFG-Unlocker).
- **OceanDrive**, by SpaYco and contributors (GPL-3.0), provided async depth-tested geometry / depth-only / shadow / quad-mask PSO compilation, slow PSO stall diagnostics, Series S native TAAU upscaler fallback, and automatic NVIDIA shader-heap profile setup. [OceanDrive](https://oceanport.site/SpaYco/OceanDrive).
- **Upstream `larpcity/larp`** contributors (GPL-3.0-or-later) provided dozens of ported CPU/GPU/DXR/shader/correctness improvements integrated across `v0.3.0`–`v0.4.0` (including `#930`, `#1017`, `#1092`, `#1127`, `#1140`, `#1400`, `#1403`, `#1418`, `#1432`, `#1436`, `#1437`, `#1444`, `#1447`, `#1459`, `#1465`, `#1477`, `#1526`, `#1549`, `#1585`, `#1640`, `#1679`, `#1684`, `#1700`, `#1712`, `#1713`, `#1716`, `#1717`, `#1719`, `#1735`, `#1755`, `#1769`, `#1774`, `#1818`, `#1820`, `#1837`, `#1860`, `#1864`, `#1874`, `#1965`, `#2458`, `#3096`, `#3121`, `#3145`, `#3251`, `#3531`). [larpcity/larp](https://github.com/larpcity/larp).
- **GIMZZY** (`GimzzyLarpSrcV3.0.0`, GPL-3.0-or-later) provided the audio crackling fix suite (MMCSS `"Pro Audio"` + `THREAD_PRIORITY_TIME_CRITICAL`, x86_64 MXCSR FTZ+DAZ denormal flushing, 60 ms XMA decoded-ahead lead buffer, pooled XMA/Opus buffers, non-blocking refill, 50 ms dry-hold), RAM/VRAM leak & settle-hitch cures (`drivercache` NVIDIA DXCache working-set trimmer, `sweepfree`, `cardwait`, placed-view shape ring & descriptor normalization), GPU overlap/RT improvements (`sendprep`, `placeline`, `cullfirst`, `LARP_RT_FAST_TRACE`), and `larp-shader` passes (`meshexact`, `interphigh`, `f16native`).
- **DropItLikeItsHot** (`RicerBoy/DropItLikeItsHot`, GPL-3.0-or-later), **MiniXS** (`Androtim/MiniXS`, GPL-3.0-or-later), and **Boxon** (`CaullenOmdahl/Boxon`, GPL-3.0-or-later) provided `LARP_FILLED_LEVELS` (`#764`), the `descriptor::remake` / `with_host_or_pending` fixes (`#469`/`#471`), 64-way address-striped `watch.rs` + 4 KiB dirty tracking + 2 MiB `cold_skip` + hybrid `frame.rs` spin-sleep + dynamic MMCSS `"Games"` worker boost (`MiniXS #482`).

## Files and code of others under their own licences

- **In the package:** FSR (AMD), SDL3 (zlib), the DirectX Shader Compiler (LLVM and Microsoft) and the Direct3D 12 Agility SDK (Microsoft). The texts are in `engine\licenses`, `engine\fsr` and `engine\meshemu\tools`; Microsoft's terms for the Agility SDK (`D3D12Core.dll`) are on the page of its package, [Microsoft.Direct3D.D3D12](https://www.nuget.org/packages/Microsoft.Direct3D.D3D12/1.620.2).
- **In the engine:** the Rust libraries listed in `engine\licenses\rust-libraries.txt`, the D3D12 Memory Allocator and NIS (MIT), Opus (BSD), libdeflate (MIT) and the Archivo font (OFL). The sound decoder for XMA follows FFmpeg (LGPL-2.1-or-later), and the texture layouts follow AMD's addrlib (MIT).

## Game files

No files of the game, saves or caches are in this repository; supply your own copy of the title. The replacement shaders in `shaders/replace` were written by hand after the title's own programs or made from them; the read-me there says how.
