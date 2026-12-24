# History

Every change up to BudgetVice 1.0.0 in detail, with who wrote it. The entries below the first are those of the projects it
continues, kept as they were written; files they name may be gone.

## BudgetVice 1.0.0 (24 December 2026): on VODKA 0.9.1

PascalVODKA 0.9.16 (without its builds for processors that lack AVX2) on VODKA v0.9.1. The shader cache is made again
once.

Against PascalVODKA 0.9.13 (on VODKA 0.7.5), on a GTX 1060 6 GB with a Ryzen 5 3600: the same automatic route at 1664x936 with
FSR 0.8 and the same settings file of the game, one pass each, real frames in a second. "This" is a build of 23 December,
before VODKA 0.9.1 was merged and before the work on driving below; 1.0.0 itself has not run this route yet.

- PascalVODKA ran on 20 December without frame generation, this with MVFG 2x. v1.0 of the 0.9.7 fork ran on both days in the
  same way, without on the 20th and with it on the 23rd, and gave the same average (16.1 fps over all ten views), so neither the
  day nor frame generation explains the difference. Single views differed by up to 13 %, the number of long frames by more.
- PascalVODKA had softer textures (`LARP_MIP_BIAS=1`) and other light. It ran for the first time, with an empty shader cache,
  this with a filled one; both went over the route once before it counted.
- PascalVODKA 0.9.14 to 0.9.16 name no change in speed and were not measured.

| View | PascalVODKA 0.9.13 | this |
|---|---|---|
| Kitchen | 18.3 | 20.4 |
| House and yard | 11.5 | 14.5 |
| Busy road from above | 18.1 | 21.4 |
| Busy road, fast drive | 12.7 | 17.9 (since the work on loading less) |
| City crossing at night | 13.3 | 17.2 |
| City centre from above at night | 15.6 | 21.0 |
| Swamp from above | 12.7 | 16.5 |
| Swamp shacks | 11.8 | 16.0 |
| Average of these eight | 14.3 | 18.1 |
| Worst 1 %, average of the eight | 9.7 | 12.4 |
| Frames of 0.1 s or longer in the eight | 26 | 6 |
| Video memory, median | 5,589 MB | 4,502 MB |
| Over the memory Windows allows the title | 9 of 11 checks | 0 of 12 |

Left out, because PascalVODKA was still preparing many shaders there: the night flight to the city (16.6 and 20.3) and the
fast drive through the city at night (11.4 and 17.8). With them the averages are 14.2 and 18.3.

Against v1.0 of the 0.9.7 fork, on 23 December, before VODKA 0.9.1 was merged and before the work on
driving below: the same automatic route of ten views, one pass each, 1664x936 with FSR 0.8 and MVFG 2x, real frames
counted.

| | 0.9.7 fork (v1.0) | this |
|---|---|---|
| Average | 16.1 fps | 18.3 fps (+14 %), every view faster |
| Fast drives | 17.0 fps | 18.7 fps (+10 %) |
| Frames of 0.1 s or longer | 5 to 23 in four passes | 9 and 10 in two |
| Worst 1 % on the fast drives | 6.1 to 11.2 fps | 6.1 to 12.1 fps (hardly better) |
| Video memory, median | 4,977 MB | 4,502 MB |

Two fast roads (150 km/h) since then, with the fixes switched off and on in turns in the same run. Each run had a route
of its own, so compare within a line only:

| | without | with |
|---|---|---|
| First set of fixes for long frames, with three changes of VODKA 0.9.1: worst 1 % | 8.0 fps | 9.4 fps |
| Second set on top: worst 1 % | 10.0 fps | 11.9 fps |
| Frames of 0.1 s or longer in 10 s, first set, then second | 3.5, then 0.7 | 1.3, then none |
| Pictures on the screen in a second (MVFG 2x), first set | 25 (433 of 870 generated ones) | 38 (1,170 of 1,181) |
| Buildings and objects in full detail | after 2.0 s | after 0.9 s |
| Nine of ten textures sharp | after 2.1 s | after 1.5 s |

The last two have a price: 15.8 instead of 17.4 fps in fast drives, about half of it because more of the world is there
to be drawn. The worst 1 % stay the same (10.1 fps), and standing still is a little faster (19.6 instead of 18.7 fps). With them 31 pictures a second reach the screen in fast drives,
99 % of the generated ones.

**Textures and buildings sooner when driving fast**

Every fix from here on that names a switch is on and goes back to the old way with it.

- The title asks for its whole world through one thread of the lowest priority. While the processor was full it stood
  without one for 0.1 s or longer 44 times a minute, 0.87 s at most; now it never does (`LARP_SMOOTH_LOADER=0`). Found
  by groster17800 (VODKA pull request 260), after marquezinii's 1588, with figures of YGAltberg's 4821.
- The title loads textures in one job of at most 512 at a time, and what is no longer needed goes before what is wanted.
  Now what is wanted goes first and several jobs may start (`LARP_SMOOTH_TEXTURE_JOBS=0`), and the thread that starts
  them runs at normal priority (`LARP_SMOOTH_STREAM_THREAD=0`).
- Above 100 km/h in a car the title itself cuts the detail of small things and buildings. That is left out
  (`LARP_SMOOTH_SPEED_RULE=0`).
- As many shapes are under way as the frames are long: they come 0.35 s sooner at the same frame rate
  (`LARP_SMOOTH_STREAM_PACE=0`).
- A read the title waits for lends its priority to the thread that does it (`LARP_SMOOTH_LOADING=0`), and the thread that
  tidies up the textures' memory no longer holds their table for 5 ms at a stretch (`LARP_SMOOTH_LOCKS=0`).
- Tried and off: `LARP_SMOOTH_STREAM_FIRST=1` (sooner still, but the worst 1 % lose a frame a second) and
  `LARP_LIVE_LOOK_AHEAD=1` (asks for 46 % more and brings nothing).

**Fewer long frames while driving**

- The title's texture updates no longer clear new read buffers on its drawing thread and find what belongs to a texture
  by hash; the worst took 20 to 74 ms (`LARP_SMOOTH_MIP_UPDATES=0`). When many texture jobs pile up in a frame, they are
  spread over up to three (`LARP_SMOOTH_TEXTURE_WORK=0`).
- A burst of texture copies goes up in even parts over at most three frames (`LARP_SMOOTH_TEXTURE_COPIES=0`) and is
  recorded ahead on a thread of its own (`LARP_SMOOTH_TEXTURE_SENDS=0`).
- Bursts of small copies, up to 470 in one list, made a buffer each at 0.23 ms apiece and with them the longest freezes,
  up to 0.25 s. They take slots of a store now, at 0.01 ms (`LARP_SMOOTH_COPY_BURSTS=0`).
- A submission that waits for a translating thread raises that thread (`LARP_SMOOTH_WAITS=0`), and no longer waits for
  copies of the title's memory it does not need (`LARP_SMOOTH_UPLOADS=0`). The title's thread that builds the next frame
  is raised by one step (`LARP_SMOOTH_HANDOVER=0`).
- The threads that read from the drive keep a decoded block only from the second time it is asked for (1 in 21 is) and
  decode the rest right to where it goes (`LARP_SMOOTH_READERS=0`).
- Translating the title's draw lists leaves out look-ups that nearly never found anything and asks for memory ahead of
  using it (`LARP_SMOOTH_TRANSLATION=0`).
- Mesh patch v1.5 (needs its `d3d12.dll`): what it does at every recorded call takes a third of the processor time, 160
  ns a draw instead of 470 in a test of its own. It also saw only a list's first recording begin; every later one
  started with settings of the one before.

**Frame generation**

- The window has a queue of its own at high priority, so generated pictures reach the screen on a full card: 98 to 100 %
  of them in a test window instead of 46 to 66 % (`LARP_SMOOTH_PRESENTS=0`).
- Generated pictures read the two real ones with a sharper filter and choose better where they disagree: in recorded
  frames of a camera turn 58 % less flicker, 22 % less on a drive, at a little more detail (`LARP_LIVE_BETWEEN=0`).
- Lit signs, lamps and trunks before the night sky were missing in generated pictures when they were narrower than their
  way, because they were taken for text on the screen. Now they stay where the scene's own motion explains them. In
  recorded frames of a night turn 5.1 % flicker instead of 15.7 %; not looked at in the title yet (`LARP_LIVE_LETTERS=0`).
- The last pass takes 0.5 ms of the card instead of 0.9 to 1.0, and copies back to the title's memory go through a buffer
  on the card (`LARP_SMOOTH_CARD_WORK=0`).
- A tick of the title that would only wait for the one before it begins later, which makes its picture and your input 1 to
  2 ms younger (`LARP_SMOOTH_PACING=0`).

**Calmer trees**

- AMD's upscaler takes anything that moves by more than about a tenth of a pixel for new, so softly swaying leaves were
  made afresh in every frame. While the camera stands still, sway below that is left out of the motion vectors
  (`LARP_LIVE_FOLIAGE=0`).
- Together with the generated pictures above: standing in the forest, 36 % less flicker over the whole picture and 37 to
  66 % less in the crowns that flickered most, at the same sharpness.
- AMD's tuning values can be set for tests: `LARP_FSR_TUNING=min_disocclusion=0.333,...`.

**Water, two settings for tests (off)**

With a camera that stands still, water does not flicker visibly, with or without them (by 0.10 to 0.16 of 255 steps of
brightness).
`LARP_LIVE_WATER=1` looks for what the water mirrors in 96 steps instead of 24, `LARP_LIVE_WATER_CALM=1` takes the mean of
neighbouring rays where hits and misses mix: 26 % less flicker in mirrored trees, but 18 % less detail.

**Picture**

- Indoor light and reflections without ray tracing: `gloss=`, `shape=` and `raymiss=0` in `ambient-live.txt`, from
  PascalVODKA's branch by dxomg; `scene=` by NexelOfficial. `scene_day=` and `gloss_day=` let these bounds go by day,
  so shaded walls keep their light while lamps and lit windows stay clear at night.
- Floors, walls and roads are no longer missing while mesh shaders are converted (mesh patch v1.3): a model drawn with
  a new surface uses the conversion it already has. If something is missing all the same, the log says how much.
- Pieces of the ground that were missing are drawn. A mesh pipeline that needs the mesh patch's three-step way keeps
  room for it (dxomg), 38 more programs have a one-step form, and indirect draws of the others run in windows of the
  patch's scratch memory.
- Windows keep their colour at night (VODKA #5124, Baboi2), steadier half-resolution shadows (#2259, soranerai), no
  dots in beams of haze (#4018, sanleesam).
- Wet ground, skin and clear coat: the second reflecting layer is bounded like the first (nomesh-lowspec, sazory28).
- Hair gets sun-shadow tiles of its own (larp-more-better 0.8.1).
- A picture larger than the window is scaled to it by the layer, with a filter as wide as the step between the two
  sizes, instead of by Windows: a third less flicker in fine far detail and a little sharper. Off with
  `LARP_FIT_WINDOW=0`.
- `LARP_SIM_STEP_CAP_MS` (off by default): the title no longer runs in slow motion below 15 fps (#5235, VanderlanAlves).

**Speed**

- Emulated mesh shaders are drawn from an index buffer the card fills first, so a corner shared by several triangles is
  worked out once. In a test of its own on a GTX 1060 a draw takes 29 % of the time it took; in the game, both ways in turns over the
  same drive, a frame takes 58.9 ms instead of 65.8 (12 % more fps, more in all ten views). `LARP_MESH_INDEXED=0` turns
  it off (mesh patch v1.4). The passes that fill the index buffer take 7 to 14 % less time than in their first version.
- Pixels of leaves and grass that fail the transparency test leave there, four at a time, as on the console, instead of
  working out the whole material first.
- Compute programs on NVIDIA cards read their constants through tables instead of root views. The driver then reads them
  once instead of once a thread: in a test of its own on a GTX 1060 such reads take no measurable time, against 0.87 ms
  for a million threads before. `LARP_COMPUTE_CONST_TABLES=0` turns it off.
- Cheaper passes for the indoor light. These last three and the shorter index passes were measured together only: an
  average frame of the route takes 55.5 ms, against 58.9 ms the day before them (that run also had the card's timers on).
- Shorter vertex work for emulated mesh shaders: a drawn corner takes 1,448 steps instead of 2,031 (all 4,707 programs
  that can be checked give the same results; 59 of them were also run on a GTX 1060). Based on ideas from PIVOPASCAL
  (lex021).
- Work around rays that always miss is left out: walks over structures nobody builds, a thousand programs that only
  shade hits, the lamps' shadow-ray pass (LumeGX: gabztoo, SonicRaT; nomesh-lowspec: sazory28).
- Shorter fog, final picture and exposure passes (Tequila: nerofrizzy, recompdev; LumeGX: SonicRaT) and a lighter
  screen-probe pass (#3964, Raikzer).
- Decoded plain-zlib results are no longer kept on the drive: at driving speed they were written at 82 to 115 MB a
  second and replaced before anything read them again, for 9 ms of processor time a frame. What an earlier version
  left is removed at the first start (up to 4 GB); textures that take long to decode are kept as before.
  `LARP_DSTORAGE_STORE_ZLIB=1` brings it back.
- Whether a pipeline's draws are left out is worked out once per pipeline, not at every draw (2.3 ms of processor time
  a frame on a Ryzen 5 3600).
- MVFG reads motion only where it takes it from: its first pass takes 0.19 ms instead of 0.30.
- Long heap passes are made ahead (#4651, VGLALALA), cheaper descriptor keys (#5017, #5121, Ibn-batutta), six more
  compute programs on lane pairs (#4613, Jocost4).

**Memory**

- The pool of the title's render targets is laid out in tiles, kind by kind, on cards whose heaps hold one kind of resource:
  889 MB instead of 1,346 on a GTX 1060 (`LARP_ALIAS_TILED_KINDS=0`).
- Small copies take 4 KiB steps instead of 64 KiB where the Direct3D runtime allows it (#3758, SlickAmogus). It needs
  the Agility runtime in `D3D12\`, so the play profile no longer sets `LARP_AGILITY=0`.
- Read buffers are freed when they are idle or too large (#3427, fantastic-candy; #5020, Ibn-batutta).
- MVFG keeps no card memory free for bursts it does not have.
- With little RAM left, two warm upload heaps stay, and none is let go on the thread that draws.

**From VODKA 0.9.1**

- World data is read from the drive in the order the title asked for it, and the reads it waits for go first
  (`LARP_DSTORAGE_BARRIER_PRIO=0` and `LARP_DSTORAGE_SHIELD=0` turn these off).
- The small copies of shader data ahead of a submission are one dispatch on the card instead of thousands of commands
  (#5258, all3n1k; `LARP_SNAPSHOT_SCATTER=0`).
- With little RAM left, unused read and upload buffers are given back step by step (#4963, xicvz).
- No more dark 8x8 tiles in lamp shadows, no rings under headlights on concrete roads, the saved draw distance holds
  after loading, two crashes in story missions are caught.
- Raw reflections need ray tracing and stay off. VODKA now sharpens textures by default; far away that shimmers
  without ray tracing's picture filter, so the play profile keeps them as they were (`LARP_SECONDARY_MIP_BIAS=off`).

**Stability**

- An occlusion query starts on the card with the first thing drawn in it. Before, it could stay empty when its draws were
  left out, and an empty one hung a GTX 1060 for two seconds in a test of its own. Whether that was behind hangs in the
  title is not known.
- Emulated mesh draws wait for the barriers held back before them, and count as work on the card, so a depth copy taken
  behind them is never an old one.
- Loops cut at the limit leave through their own exit, so no group waits until Windows resets the card (#4602,
  VGLALALA, from MrEikka's jaxe; #4534, Bungeetaco).
- With a nearly full drive the first start no longer throws away decoded textures to make room for files it removes a
  moment later, and it counts only what the store really holds.
- If the layer cannot scale a picture made by frame generation, Windows does it from then on.
- Safer save files (#4880, #4881) and memory mappings (#4871), by notgoodatstocks.

**For testing**

- `LARP_LIVE_SWITCHES=<file>`: a file of lines `name=0` or `name=1` that turns the switches above while the title runs.
- `LARP_TAKES=<folder>` and a line `take=<name>` in that file write down what the upscaler and frame generation were given
  and the pictures of the screen.

## 0.9.7 - live F10 lighting presets (Day / indoor and Night / contrast)

- **F10: live Lighting preset** (#97, #98). The F10 settings menu's Picture
  page now has **Lighting preset** (`lighting_preset`):
  - `file` (default) follows `ambient-live.txt` / the launcher's profile, as
    before;
  - `day / indoor` sets `ambient=6`, `night=0.9` (the light, unoccluded fill
    for dark rooms and lamps/TVs/phone glare);
  - `night / contrast` sets `ambient=1`, `night=0.01` (deep outdoor night
    shadows, streetlights and wet-road reflections stand out).

  Switches apply at once without restarting or recompiling shaders, are saved
  in the F10 `settings.ini`, and are read at startup. The two pairs can be
  customized with the new `preset_day=<ambient>,<night>` and
  `preset_night=<ambient>,<night>` keys in `ambient-live.txt` (defaults
  `6,0.9` and `1,0.01`, reloaded live within 0.5 s); other live keys
  (`specular=0`, `raymiss=1`, `self`, `calm`, ...) stay untouched. The shipped
  `ambient-live.txt` and `ambient-live-defaut.txt` include both preset lines.
  Unit tests: `lighting_preset_is_a_live_picture_setting` (larp-game) and
  `lighting_preset_pairs_parse` (larp-gpu).

## 0.9.6 - launcher lighting-profile switch, MVFG allocation cleanup, diagnostics fixes

- **Launcher: the Pascal lighting profile can be switched off** (#88). The
  Game tab has a **Pascal Lighting Profile** toggle (default On). On, Play
  sets `LARP_AMBIENT=0.8`, `LARP_AMBIENT_ASIDE=1`,
  `LARP_AMBIENT_SPECULAR=0` and `LARP_AMBIENT_LIVE=<exe folder>\ambient-live.txt`
  as since 0.9.3. Off, those four stay unset so the title's own lighting runs
  (the 0.9.0 Play look outdoors and at night); `LARP_SKIP_PIPELINES` stays on
  in both modes so the three unbuilt-structure indirect-light programs do not
  leave white grain. `LaunchOptions.pascal_lighting` defaults to true, old
  launcher configs keep the old behaviour, and the new
  `play_can_turn_the_gtx10_lighting_profile_off` unit test covers the off path.
- **MVFG: less per-frame allocation and COM refcount churn** (PR #89 by
  1rayhan-r). The generated-output descriptor-table list is now an inline
  `SmallVec<[D3D12_GPU_DESCRIPTOR_HANDLE; 8]>`, `history.depth` /
  `history.vectors` are borrowed instead of cloned, and the depth/vector
  formats are read once per frame; same descriptors, copies and barriers.
  Covered by `output_tables_stay_inline_and_keep_order` and an in-title MVFG
  3x run on a GTX 1060 6 GB.
- **Diagnostics build restored** (#90, #91 by 1rayhan-r): `larp-gpu` now
  depends on `larp-core` so `--features diagnostics` compiles, and the
  frame-generation diagnostics line reports MVFG's generated-per-second and
  failed-per-frame counters instead of dropping its slot.

## 0.9.5 - delay-load hook pins the mesh proxy against a mod-loaded System32 d3d12.dll

- **The mesh shader proxy stays bound even when a mod loads System32's
  `d3d12.dll`** (#79). 0.9.4 preloaded the proxy by full path, and the
  reporter's 0.9.4 log showed `preloaded ... patch=true`, yet it still logged
  `patch=false` and rendered the empty world whenever `ViceHook`/`Kerosene`
  loaded; renaming `mods\` made it render. Once both modules with base name
  `d3d12.dll` are loaded, a later load by name is not predictable, so the
  layer's delay-loaded `d3d12.dll` imports still bound to System32's module.
  0.9.5 exports the MSVC delay-load notify hook (`__pfnDliNotifyHook2`,
  `apps/larp/src/delayload.rs`): for `d3d12.dll` it returns the proxy's module
  handle loaded by full path (`larp_gpu::mesh_proxy_module`), so every
  delay-loaded D3D12 import resolves through the proxy regardless of mods,
  plugins or overlays. `meshemu::export` reads the same handle. Startup log:
  `mesh shaders: loaded the d3d12.dll beside the exe path=... patch=true`.

## 0.9.4 - mesh shader proxy loads before mods and overlays

- **The mesh shader proxy now loads before any mod, overlay or hook can claim
  `d3d12.dll`** (#76). `vodka.exe` delay-loads `d3d12.dll` by name; Windows'
  loader returns the first-loaded module with that base name. On a GTX 10
  card, if anything loaded System32's `d3d12.dll` first (the reporter's log
  had `ViceHook`/`Kerosene` mods loading at startup and every mesh pipeline
  later refused with `patch=false`), the proxy beside `vodka.exe` was skipped
  even though `d3d12.dll`, `meshemu\` and `tools\meshemu-conv.exe` were all
  present. `main` now preloads the `d3d12.dll` beside the exe by full path
  before `mods::load_mods` and before the title starts, and `meshemu::export`
  checks the `d3d12.dll` the delay-load actually binds to. The log line
  `mesh shaders: preloaded the d3d12.dll beside the exe before mods` (with
  `patch=true`) confirms it.

## 0.9.3 - launcher applies the GTX 10 lighting profile; daylight phone boost halved

- **GUI launcher Play now applies the GTX 10 lighting profile** (#73, also the
  missing piece behind #72). The launcher passed its own paths, upscaler and
  RT settings but not the ambient stand-in (`LARP_AMBIENT=0.8`,
  `LARP_AMBIENT_ASIDE=1`, `LARP_AMBIENT_SPECULAR=0`,
  `LARP_AMBIENT_LIVE=<exe folder>\ambient-live.txt`) or the skip of the three
  unbuilt-structure indirect-light programs (`LARP_SKIP_PIPELINES`), which
  only `Run-Pascal.cmd` set. The reporter's log showed `stand-in ... ran=0`
  and all three programs running with their walks: dark interiors raised the
  title's auto exposure until lamps, TVs and the phone clipped into giant
  star flares and bloom, with blue-white grain specks in dark rooms. Both
  launch paths now set the same five variables.
- **Phone screen no longer over-exposes outdoors on default settings** (#72).
  0.9.2's `max(1/L, L^1.5/1024)` gave a factor of 4 at L 256. With the title's
  default exposure/gamma (exposure 0, gamma 20 - what Run-Pascal.cmd players
  have) bright phone screens clipped to white with a glow around the handset,
  while the GTX 1080 Ti profile with exposure -0.5 / gamma 15 looked fine. The
  scoped phone-screen ramp is now `max(1/L, L^1.5/2048)`: unchanged below
  L = 21 (night), 2 at L 256 (0.10 linear at noon), half the previous boost,
  still well above PR #36's 1/64 cap and still applied only to the
  `(5cbcffe7dfa18da4, 909d7b7af414d9e0)` phone pair.

## 0.9.2 - phone boost scoped to the phone (fixes blown-out lamps / taillights)

- **Daylight phone fix is now applied only to the phone screen.** 0.9.1 applied
  the `max(1/L, L^1.5/1024)` emissive ramp to every pipeline using pixel program
  `909d7b7af414d9e0`, which also draws lamps, taillights and other emissive
  props; bright lights could blow out into huge glare/flare at dusk (reported
  right after 0.9.1). The boost now applies only to the phone's own
  `(mesh 5cbcffe7dfa18da4, pixel 909d7b7af414d9e0)` pipeline pair; every other
  909d draw keeps the title's stock `1/L`. The phone remains readable in
  daylight, and lamps/taillights behave as they should.

## 0.9.1 - flicker and ghosting fix, FSR native at 1080, daylight phone

- **Lighting no longer flickers or leaves ghost silhouettes** (#47, #54, #57).
  The indirect-light stand-in could not find the lighting image on ~3 of 4
  frames: the image sits on a promoted descriptor binding that the lookup
  did not search. Shadows alternated between lit and black, and frame
  smoothing smeared that into dark silhouettes and jagged bands on camera
  turns. `ambient=0` only hid it by turning shadows black; keep `ambient=6`.
  Measured on the GTX 1080 Ti: failed resolves from ~75% to 0. Write-up and
  regression check: `docs/ambient-resolve-regression.md`.
- **FSR native renders the full 1920x1080.** It rendered 1920x1072 (16-pixel
  grid) and stretched it to 1080; it now uses the output size, as DLSS native
  already did.
- **Phone screen readable in daylight again.** PR #36's 1/64 emissive cap left
  `909d7b7af414d9e0` at 4x exposure (~0.0008 linear at noon against 0.205 in
  the evening), so the phone was nearly black in daylight and at bright
  sunsets (#58, #39). (0.9.1 applied this boost to every 909d pipeline, which
  could blow out lamps/taillights; 0.9.2 scopes it to the phone screen pair
  only.) The ramp is restored at half the old pack strength,
  `max(1/L, L^1.5/1024)`: unchanged at night, 4 at L=256 giving about 0.20
  linear at noon (matches evening), half the pack's peak so bright screens do
  not clip. Measured live on the GTX 1080 Ti (7:40 p.m., ambient=6): phone
  screen mean luminance 3.0 -> 47.6 and 99th percentile 9.6 -> 132.6 (0-255).
  Write-up and recovery: `docs/phone-daylight-regression.md`.
- **Unattended benchmark series (PR #34, vp-fraps):** optional `bench\`
  packaging for [vodka-bench](https://github.com/vp-fraps/vodka-bench): 26 fixed
  views along set camera paths, alternating base/control/setting passes, and a
  report view by view. Built into the package only with `-BenchRepo`; no change
  to gameplay.

## 0.9.0 - Upstream VODKA v0.7.5

- **Rebased on upstream VODKA v0.7.5** (103 commits, 300 files over our
  v0.7.0 base), with the Pascal line's features kept: the ambient stand-in,
  the mesh corner batching, the `LARP_RT_MISS` forms, native render scale,
  MVFG, the tuned launchers and the `D3D12\` Agility runtime.
- **From upstream:** the 32-lane particle pairing and shadow fixes; the
  zero-rebuild CPU, streaming and RT wave; the audio crackling/mixer fix;
  scoped copy barriers; the rain `VirtualQuery` cache and opt-in Rain Fix;
  adaptive mip-limit streaming; and the Reflex 2 Frame Warp predictor
  improvements (the upstream NVIDIA path remains opt-in; the layer's own
  MVFG is unchanged).
- **Our launcher stays English-only.** Upstream's launcher UI rework is not
  taken; runtime changes are.
- **Rain Fix on by default**, and the tuned launcher now uses FSR native 1.0,
  MVFG 3x, automatic input prompts and draws all far shadow cascades. The old
  far-cascade skip left stale cells in the shadow atlas, which read as hard
  dark rectangles (issue #37) and as rain/specular sparkle at night; the rain
  override also removes the broken rain particles seen at night.
- **No more reflection ghosting.** The indirect-light stand-in's specular
  reflection estimate (`LARP_AMBIENT_SPECULAR`) draws large black ghost
  silhouettes behind moving objects and sparkles on wet ground at night. It is
  now off (`specular=0` in `ambient-live.txt` and in the launcher); the title's
  own screen-space reflections remain.
- **Warm pipeline cache works with `LARP_KEEP_GRAPHICS_PIPELINES=1` again.**
  The merge had kept `!retain` in `warming`, so every launch rebuilt ~95k
  pipelines. Runtime-only knobs (frame generation, HUDless, turn reset, turn
  limit, shadow-mesh skip, leave-out, ambient tuning) no longer change the
  cache identity, so changing them in F10 does not trigger a rebuild.
- **GTX10 launcher fix:** an explicit `LARP_SKIP_SHADOW_MESH=0` is no longer
  overwritten by the saved `GTX10_OMBRES=far` config; the saved config now
  uses `0` too.
- **Night light flicker (issue #30):** the five local-light shadow-ray miss
  forms returned full visibility for every ray, so every lamp was unshadowed
  and the temporally reprojected volumetric shafts reached through geometry and
  shimmered. Under `LARP_RT_MISS` the shadow-mask atlas now stores 0.25
  visibility (about half after the atlas's sqrt rounding); real ray-tracing
  cards keep 1.0 on a miss. This is the emit/miss-form seam the 0.8.2 note
  called for. The shipped `ambient-live.txt` raises `night` to 0.9 to keep
  night surfaces readable with the attenuated local lights (validated on the
  GTX 1080 Ti at Crossroad Park: signs and storefronts lit, lamp glow compact,
  no starbursts).
- **Phone / lighting cap (PR #36, hofnim):** `909d7b7af414d9e0` (the phone
  screen, `PS_DeferredTextured`) changes its emissive factor from `1/L` to
  `max(1/L, min(L/4096, 1/64))`, capping the old pack's `L^1.5/512` ramp at
  1/64. Applied on top of v0.7.5. This capped daylight too far and is corrected
  in Unreleased above.
- **Tests:** the workspace suite is green. The upstream v0.7.2 golden-hash
  guard is ignored because this fork's translator and replacements
  intentionally differ, and one hardware ray-query test is ignored while the
  game holds the D3D12 device.

## 0.8.2 - A benchmark mode

- **Benchmark mode**: `scripts/bench.ps1` reads a repeatable window from the
  layer's per-frame log (`LARP_HITCH_MS=1`): base fps, p50/p95/p99, 1% low,
  max, draws and the frame-time split. `-Compare a,b` prints the delta and
  warns when the two runs are not the same scene. It ships in the zip.
- **Not taken: the froxel light-march's local-light scale.** That replacement
  (`6697dff15287e544.compute`) is retired since 0.6.1, so it is not shipped or
  loaded; the night shafts come from the title's own shader through the
  translated emit, and that is the seam to change. Issue #30 stays open.

## 0.8.1 - Native rendering: the render scale works with the upscaler off, and FSR's native mode

- **The render scale now counts with the upscaler off.** The title's own
  temporal upscaler wrote its render and resolve sizes from its own 0.6667
  scale over the frame reset's, so the render scale in the settings did
  nothing on that path and 1/1 always rendered 1280x720, upscaled. Both sizes
  are detoured (larp #5288) and the scale the settings - or `LARP_RENDER_SCALE`,
  `1/1`, `2/3`, `0.5` - asks for is applied as a part of the output size.
  Measured on the GTX 1080 Ti: `the title's own renders at 1920x1080 of a
  1920x1080 output`, 20.0 base fps.
- **FSR's native mode takes the same render sizes as DLSS's.** `upscaler_mode=1.0`
  with `LARP_UPSCALER=fsr` silently fell back to Quality (two thirds, upscaled to
  1080p) because native mode was gated to DLSS. The guard is about the render
  target's size and the pools behind it, both verified at 1920x1080, so FSR now
  uses it: 1920x1072 render (16-pixel grid) to a 1920x1080 output, 19.0 base fps,
  (57) shown with the layer's 3x generation.
- **The pack launcher keeps a profile's upscaler choice.** `Jouer-GTX10.cmd`
  forced `LARP_UPSCALER=fsr` over the profile's own value, as it already avoids
  doing for display mode and prompts.
## 0.8.0 - Rebased on VODKA v0.7.0 (Radeon support, background saves, camera controls)

### The rebase
VODKA v0.7.0 is a large upstream release: experimental Radeon support, background saves, first-person FOV, an ultrawide pass, flight controls, trigger handling, pipeline and memory work, and a shadow fix aimed at exactly our artifact class. This fork takes it whole and re-applies the Pascal work on top.

Conflicts resolved by hand, 61 files (the launcher's rework, the shader TMin clamp, the hitch logger, the sweep of the DirectStorage and xmem reworks):
- **Device selection is upstream's now.** `select_device` enumerates by DXGI high-performance preference, skips adapters that cannot make a device, and prefers a discrete card, then sets the vendor flags (`set_host_nvidia`, `set_host_amd`, `set_host_rdna2`) before any worker or cache key exists. This fork's `LARP_ADAPTER` override is not carried; the enumeration covers the case it was added for (an iGPU listed first) and Radeon needs the vendor flags more.
- **Hitch logging stays this fork's.** Upstream replaced the text line with a structured one; this fork's line is what `watch-24-7.ps1` parses for its stall counts, so ours is kept and upstream's `HitchCopies` bookkeeping is kept beside it for the once-a-second copy totals.
- **Launcher stays ours**: English only, update source pointing here.
- **The shader's ray validation stays ours** (`emit_ray_valid`, negative `TMin` clamped): upstream's version compares the endpoints' bits, which is a different fix for the same symptom. Upstream's site-level `clamp_tmin` is kept as well.
- **MVFG stays**: upstream's description match has no MVFG generator, ours does.

### Superseded by upstream (our ports dropped)
- DirectStorage asking a file's length once (#6267): upstream now caches it at open (`File.length`).
- DirectStorage naming the file in a failure (#4955): upstream logs the archive's basename.
- xmem's block-header check: upstream frees only through a live-block registry.
- The TMin clamp in the seven hand-written ray-query replacements: upstream carries it.

### Taken from upstream, of note here
- **Shadow quality on 32-lane GPUs**: local ray-traced shadow sample allocation and shadow-mask handling are corrected — the changes target grainy columns and square blocks in shadows.
- **Radeon support (experimental)**: adapter policy, texture remapping, the car-glass shader on selected RX 6000/7000 cards, and a shader-compiler guard around `amdxc64.dll` read faults. The RX 580 track in ISSUES.md now has upstream work to test against instead of a patch to invent.
- **Background saves**: writes go to a worker, the game keeps rendering, saves stay ordered and report success after the files are committed.
- **First-person FOV**, a 3440x1440 resolution entry, ultrawide back-buffer padding, and overlay resizing.
- **Controls**: keyboard aircraft throttle/pitch/gear, LT/RT held independently (U/O), driving and motorcycle prompt fixes, PlayStation input selection (Auto/Native/SDL), vibration per controller.
- **Pipeline and memory**: smaller texture blocks under a tight GPU budget, memory-limited background pipeline work, scratch reuse, upload waits bounded.
- **Streaming**: archive reads retried, short zlib trailers recovered only when the record and checksum verify.

### Kept from 0.7.8
The sun-shadow tile count and list words, texture D3D12 limits, case-insensitive off words, the sampler's secondary LOD bias (upstream's `sampler::console` now reads only word 11, so `level_bias` is applied there), the slab heap release, the installer converter check, and the contributor files.


## 0.7.8 - Shadow tile counts, texture limits, and the start of the compatibility queue

### From larp (hand-ported; the upstream patches do not apply to this fork)
- Shaders: the sun-shadow tile count is written with group-shared adds instead of wave operations (#6164). The wave count returned far fewer tiles per class than were set (120 in classes 0-17 where 1,386 had their bit set), so the list writer's ranges overlapped and the sun showed in a few 16x16 tiles as flickering squares. The tile list is also read and written as `uint` by the count and by the writer (`b8f3f7979d6bbc50`), which used a `float4` view of the same descriptor and converted the packed word. Upstream's `shadow_tile_count` test pins both sides.
- Textures: a layout request past D3D12's dimension or mip limit is refused at the request (#6288) instead of building an invalid layout that fails later.
- DirectStorage: a file's length is asked once, at the first read, instead of before every read (#6267). Under Wine that ask is a wineserver round trip the storage workers queue on. A decompression failure now names the file and its size (#4955) instead of only the request.
- GPU memory: a slab placement drops the heap it moved off after the pool's lock, not under it (#6276).
- Environment: the readers that take a word beside a value (`LARP_AGILITY=system`, `LARP_FG_HUDLESS=off`) match case-insensitively (#5852), so `OFF` no longer reads as unknown.

### From Darp and the earlier port batch
- Sampler: the console sampler's secondary LOD bias reaches the host (`acf12ab2`). With FSR on, textures were sampled one to two detail levels blurrier than the title asked.
- Shader translator: `readfirstlane` picks the upper half with one select (larp #5912).
- XG: a zero-format 1D tiling probe returns a valid layout (larp #6248).

### Installer and contributing
- `scripts/check-install.ps1` requires `tools\meshemu-conv.exe`, the path the proxy actually loads. It used to pass when the converter existed only under `meshemu\tools\`, so an install could report OK and then drop every mesh draw.
- `AGENTS.md`, `ISSUES.md` and two issue forms (hardware compatibility report, port candidate) set out what a report needs, the four validation stages, AI disclosure without credentials, and the rule that reports are read as text and never executed. The README links them.

### Not taken
- larp #5963 (pager spin-loop throttle): a 1,228-line rewrite of `pager.rs`. Too large to hand-port safely in one step.
- larp #4955's `hint` field: this fork has no `failure_hint`; the file identity is added without it.

## 0.7.7 - Seven hand-ported fixes from larp and sousatrashbin

### From larp (hand-ported; the upstream patches do not apply to this fork)
- Shader translator: an inline float in a 16-bit integer operand is read as its f32 bits (#4916). Changes translated shaders, so the first launch rebuilds the pipeline cache (~53,500 here). The upstream regression test needs a DXIL bitcode reader this fork lacks and is not taken.
- Textures: each thick 3D depth slab gets its whole mip chain again, as addrlib lays it out (#4123, superseding #1436, which broke clouds upstream). Upstream's exact-offset tests replace this fork's two #1436 tests.
- GPU memory: pages past the 4 GiB directory offsets stay unmapped instead of getting a truncated offset (#4974). Only the three new tests are taken; the rest test functions this fork does not have.
- DirectStorage: a file read's range is checked before its size is allocated (#5914), including this fork's side-buffer read path. Test adapted to the two-argument `File::new`.
- xmem: overflowing physical map sizes are refused (#3944), and a free whose header no allocation wrote is refused (the header check from #4929). Upstream's live-block registry from #4929 is not taken: it adds a global lock to every title allocation and free.

### From sousatrashbin
- `3df74962` (#249): the `191ecaed66eea3b1` replacement is skipped on NVIDIA drivers 616.x, where it made the shader compiler run out of memory. Drivers outside 616-620 (582.66 here) are unchanged.

### Not taken
- larp #4620 (heap growth retry): this fork already waits 1 s after `E_OUTOFMEMORY` and retries.
- Own frame warp (camera late-warp on generated frames) stays on a local branch: it cuts the turn onset from 49-100 ms to 2-25 ms with no frame over 100 ms, but leaves edge smear at the screen sides and trails behind moving traffic.
- Screen-space reflection fallback stays parked: a night A/B showed no visible difference.

### Verified on a GTX 1080 Ti / 5950X
- Workspace tests pass except `larp-ultrawide` `output_dump`, which writes to `/tmp` and fails on Windows before and after this change.
- World entry after a full pipeline rebuild, no device removal or panic, no ERROR lines, `with_miss_form=5`, 1-3 draws dropped per frame of ~3,500-4,100 (pipelines still arriving).
- 18.7-19.5 fps base at ~3,800 draws, ~75-78 shown with MVFG 4x, in line with 0.7.6. On-foot turn clip: worst frame 100.4 ms, one frame at 100 ms or over, none at 150 ms (0.7.6 in the same kind of run: 102 ms, one frame).
- Daytime sky and clouds render correctly after the thick 3D layout change.

## 0.7.6 - Mesh proxy without render-thread freezes

### From pascal-gtx10
- `d3d12.dll` (meshemu) rebuilt from the pack's source at `00422be9`. A pipeline whose mesh conversion arrives during play is now built on a builder thread, not on the thread recording draws. The pack measured those builds at 60-875 ms each on a GTX 1080 (3.5 s turning the camera). Its draws are dropped until the build lands, as before the conversion arrived. `meshemu\sync-build.txt` restores the old behaviour. Source and hash are in `third-party/meshemu/README.md`.

### Verified on a GTX 1080 Ti / 5950X
- A/B with the same 800 conversion-cache keys held out (5,595 files) before each run, then the same camera turns: old proxy 37 late builds on the drawing thread, new proxy 42, all off it (slowest 234 ms there).
- Frames over 150 ms: 3 with the old proxy, 2 with the new. Both runs have one ~1.1 s frame at world entry, present on every launch with either proxy. 17.5-19.7 fps base while turning in both, worst turning frame 91 ms.
- On this CPU the late builds on the drawing thread were short, so the gain shows on slower machines; nothing regressed here.

## 0.7.5 - 40 larp fixes from Dec 8-12

### From larp
The fork imports larp by squash, so larp commits landing between VODKA releases were not reaching it. These 40 apply cleanly to 0.7.4 and are taken as-is (`git am`, oldest first). Wine/Linux/Proton-only fixes are left out.
- Shader translator: negative `TMin` clamped before the ordering check and `TraceRayInline` (#3586); VALU scalar destinations of 128 and up refused instead of panicking (#4293); ballot extracts in conditional regions and `WAVE_READ_AT` lane mod 64 (#5604); wave32 implicit dst VGPR reads and DPP `row_mask` (#2096); gfx10 `_g16` image address count and `ds_wrap_rtn_b32` operands (#3641); idle LDS reads in the static sphere emitter (#5329).
- GPU: write-combined allocations tracked only after commit succeeds; GPU-owned constants skipped in diagnostic notes; a rectangle's fourth vertex rounded to f16 ties-to-even (#5323); copy-back subresource and footprint sentinels validated (#5681); table constant fill region checks batched at list close (#5409, perf).
- Loader: checked arithmetic for DIR64 relocation RVAs; `end_other_threads` without heap allocations or loader locks (#5543); title DLL import names kept inside the title folder (#4359); import stub cache flush failure reported (#5676); Agility PE export walk bounded (#5584) and real file version read (#3335).
- DirectStorage: decoded results not stored once the drive is full (#5356); `record_len` summed in u64 (#3517); wait-sample memory bounded (#3056, perf).
- HLE and environment: null and bounds guards in xgameui (#3307), xstore (#5480), xg (#3702), analytics (#5635), registry (#5712) and net lookups (#5128); quoted relaunch arguments (#5632); manifest TitleId and SizeMB parsing (#4222, #3327); padded `LARP_LOG`, numeric and opt-in env values trimmed (#5312, #1274, #5876); lightbar colour only as six hex digits (#5355); haptics ring copied in runs (#2436, perf).
- Skipped: `9d77f0d4` and `7b6c3f9f` repeat fixes already taken; `b2e1a43e` conflicts with the DIR64 relocation fix taken just before it.
- Test helpers the ported tests need (`recording`, `GPU_TEST_LOCK`, `read_u16`) are taken from larp so those tests check real output.
- 299 more Windows-relevant larp commits conflict with the fork and need hand-porting.

### Verified on a GTX 1080 Ti
- Workspace tests pass except `larp-ultrawide` `output_dump`, which writes to `/tmp` and fails on Windows before and after this change.
- World entry after a full pipeline rebuild (~54,000), no device removal, `with_miss_form=5`, 0 draws dropped per frame.
- 18.9-20.0 fps base at ~3,100-3,600 draws, in line with 0.7.4 (18-20 at ~4,000).

## 0.7.4 - 4096 px render-size clamp

### From larp
- `b6326a02` (#6127, issue #6093): the render size is kept within the 256 tiles the title's tiled lighting lists. The title packs a 16 px tile as `y<<8|x` without masking `x`, so past 4096 px wide the right side of the frame wrapped to the left edge and stayed unlit. Applies to DLSS, FSR and native scaling. Hand-ported: the upstream patch does not apply to this fork's `dlss.rs`.
- Only outputs wider than 4096 px at their render scale are affected (5120x1440, 7680-wide). 3440x1440 and below are unchanged.

### Verified
- `cargo test -p larp-gpu --lib dlss`: 16 passed, including the new tile-limit and asked-for-size tests.
## 0.7.3 - Rebased on VODKA v0.6.3

### From upstream v0.6.3
- Responsive startup input: keyboard, pad and mouse work while startup workers drain, instead of waiting for the whole queue.
- Aligned DLSS reflection tiles.

### From larp
- `35746f06` (#4871): negative `TMin` clamped to +0 in the seven hand-written ray-query replacements in `shaders/replace/`, which bypass the translator's own clamp. Applied with fuzz to the fork's copies; all seven compile with dxc. It only matters on ray-tracing tier 1.1 cards: under `LARP_RT_MISS=1` these replacements are not used.

### Kept from the Pascal fork
- The launcher stays English-only: upstream's `controls.ts`, version and localization-test changes are not taken.
- Pipeline retention in `make.rs` now checks `startup_active()`, the flag upstream split out of `holding_input`, so retention behaves as before.
- The 0.7.1 local-light miss forms.

### Verified on a GTX 1080 Ti
- World entry with no device removal and no new errors.
- `with_miss_form=5`.
- 17.3 fps base at ~4,050 draws vs 16.9 for 0.7.2 at the same draw count (4x MVFG → ~70-82 shown). Draws waiting for a host pipeline: 3.3 per frame on average, 3.4 for 0.7.2.
## 0.7.2 - Rebased on VODKA v0.6.2

### From upstream v0.6.2
- Texture-streaming work for the zoom hitch (smoother aiming and scope zoom).
- Series S DLAA, descriptor, draw and mip changes, lower memory while saving pipelines.
- Input fixes and a DirectStorage inflate cache.

### Kept from the Pascal fork
- The launcher stays English-only: upstream's 13 locales and its launcher rework are not taken.
- Pool-heap layout retirement and `prune_layouts`, with upstream's `LARP_ALIAS_LET_GO` view reset added to both paths.
- Pipeline retention in `make.rs`, and the compact perf overlay gate next to upstream's VRAM and DXGI budget rows.
- The 0.7.1 local-light miss forms.

### Verified on a GTX 1080 Ti
- World entry with no device removal and no new errors.
- `with_miss_form=5`, all five local-light shadow passes take their miss form.
- 17-19 fps base at ~3,500-3,700 draws (4x MVFG → ~77 shown), the same as 0.7.1. 1-3 draws per frame wait for a host pipeline, as in 0.7.1.

## 0.7.1 - Local lights at night on cards without ray tracing

### Fixed
- **Black cars, windows and sky edges at night on GTX 10.** Under `LARP_RT_MISS=1` (ray-tracing tier below 1.1) the five `CS_TraceShadowRays_*` replacements bind ray-tracing structures, so the loader passed over them. They have no translation to fall back to, so their dispatches were dropped, the shadow-mask atlas the tiled lighting reads was never written, and every local light's blocks read as shadowed. 0.6.9 and 0.7.0 both logged the five `passed over` warnings.
- Each of the five now has a miss form, `<hash>.compute.miss.dxil`, compiled with `-D LARP_RT_MISS=1`: every shadow ray misses, no ray query is compiled in, and no structure is bound. The layer takes it under `LARP_RT_MISS=1` and refuses one that still binds a structure.
- `apps/larp/build.rs` builds a miss form for any replacement that names `LARP_RT_MISS` (directly or in a local include); `scripts/build-release.ps1` packages them with the same staleness check as the `.dxil` files.

### Verified on a GTX 1080 Ti
- Log: `with_miss_form=5`, draws dropped **0** (was 5).
- Base frame rate unchanged: 18.9-19.2 fps at ~3,500 draws (4x MVFG → ~76 shown), no stalls of 150 ms or more.
- With `ambient-live.txt` back at its shipped values the day looks right again. The earlier higher values only covered the missing pass.

## 0.7.0 - Rebased on VODKA v0.6.1

The Pascal fork now sits on upstream v0.6.1 instead of v0.5.5. This is a real rebase, not the false merge the parked `pascal/v060` branch was: that branch kept the 1.2.x-era `host.rs` (17k lines from v0.6.0's) while taking v0.6.0's new heaps and residency code, which is the most plausible cause of its device removal at world entry.

### From upstream v0.6.0
- Texture-streaming and residency rework (`heaps`, `residency`, `texevents`, `texheap`, `mips`, D3D12MA shim), aimed at stalls when aiming or in busy fights.
- Pipeline preload: non-async and previously drawn pipelines bypass warming so their PSOs load from disk at startup.
- Frame Warp (experimental), allocator tuning, hitch instrumentation.

### Kept from the Pascal fork
- The GTX 10 port: far-shadow skip, phone-by-day fix, `LARP_LEAVE_OUT`, MVFG with `LARP_FG_TURN_RESET`, pipeline retention, F5 reserve, exposure.
- MVFG HUD-less presentation and the layer's own hitch logger beside upstream's.
- The ambient stand-in and its shipped settings, the mesh proxy in both converter locations.
- The Agility SDK 1.620.2 runtime for Windows 10 and older Windows 11.
- `agility::choose()` and the allocator tuning now run together at startup.
# Changelog

## 0.6.9 - Works on Windows 10 and older Windows 11: the Agility runtime ships

0.6.8 only *said* that older Windows lacked the enhanced barriers the layer needs. This makes them work there.

### Changed
- **The package now carries Microsoft's Agility SDK 1.620.2 in `D3D12\`** (redistributable, from `Microsoft.Direct3D.D3D12` on nuget.org). With it beside `vodka.exe` the loader asks for SDK 620 instead of the system's, so `D3D12_OPTIONS12.EnhancedBarriersSupported` and `ID3D12Device10` are there on **Windows 10 1909 and newer**, not only on Windows 11 24H2+.
- **Verified on a GTX 1080 Ti**: device made, world entered at ~4,000 draws, no device removal. The pascal-gtx10 pack's "the Agility SDK crashes GTX 10 at world entry" note predates 1.620.2 and does not reproduce.
- `LARP_AGILITY=0` still opts back to Windows' own runtime, which is slightly faster where it works (Windows 11 24H2+).
- `scripts/check-install.ps1` now reports which runtime will be used, and only fails when neither can provide enhanced barriers.
- README requirements: **Windows 10 1909+**, with the runtime story written out.

## 0.6.8 - Say the Windows requirement out loud

A report showed the layer failing with:

```
ERROR larp_gpu::host: host device: no D3D12 device; command lists will not run
error = the host device has no D3D12 enhanced barriers
        (D3D12_OPTIONS12.EnhancedBarriersSupported), which the layer requires (0x887A0004)
```

with `D3D12 runtime: asking Windows for SDK version 602`. That is a Windows 10 / older-Windows-11 D3D12 runtime: it predates enhanced barriers, and `crates/larp-gpu/src/host.rs` requires them with no fallback. The `copyback ... (WaterTarget): no host copy of the texture; stopping` that follows is only the symptom of there being no device.

### Changed
- **Requirements now state Windows 11 24H2 or newer**, with the reason and the exact error, instead of "Windows 10 or 11".
- `scripts/check-install.ps1` checks the Windows build (and reports the `D3D12Core` version) before launch, so this is a named failure rather than a cryptic device error mid-start.

## 0.6.7 - Dark interiors and the mesh converter, both fixed

Three of the four reports on the tracker are the same two packaging mistakes.

### Fixed
- **Dark interiors (and a crash).** The launcher shipped without the indirect-light stand-in's settings: no `ambient-live.txt`, no `LARP_AMBIENT`, `LARP_AMBIENT_ASIDE` or `LARP_AMBIENT_LIVE`, and `LARP_AMBIENT_SPECULAR=0`. The layer's own defaults leave the stand-in's resolve never running (`stand-in: ... ran=0` in the report), so interiors were lit only by windows, and a CPU-read water target with no host copy aborted the process (`copyback: ... (WaterTarget): no host copy of the texture; stopping`). The package now ships `ambient-live.txt` (the tuned one: `ambient=6 neutral=2 raymiss=1 specular=0.4 calm=0.9`) and `ambient-live-defaut.txt`, and `Run-Pascal.cmd` sets `LARP_AMBIENT=0.8`, `LARP_AMBIENT_ASIDE=1`, `LARP_AMBIENT_LIVE` and `LARP_AMBIENT_SPECULAR=0.4`.
- **"Mesh shader broken" (proxy loaded, world empty).** The proxy looks for `tools\meshemu-conv.exe` next to itself. The package only had `meshemu\tools\`, so on some extracts the proxy logged `no tools\meshemu-conv.exe ... automatic conversion disabled` and skipped every `DispatchMesh`. The converter, `dxcompiler.dll` and its licences now ship in **both** `tools\` and `meshemu\tools\`.
- `scripts/check-install.ps1` checks the converter in either place and checks `ambient-live.txt`, so both failures are caught before launch.

## 0.6.6 - more pixels and more frames: 1728x976 at 81 shown

Measured ladder on the 1080 Ti (4x MVFG, far shadow cascades skipped, night scene, ~3.4k draws):

| Render scale | Internal | Base | Shown | Floor |
|---|---|---|---|---|
| 0.70 (old default) | 1344x752 | 23.1 | 69 | 68 |
| 0.80 | 1536x864 | 21.5 | 86 | 79 |
| 0.85 | 1632x912 | 20.6 | 83 | 79 |
| **0.90 (new default)** | **1728x976** | **20.1** | **81** | **76** |
| 1.00 | 1280x720 | 26.1 | 78 | 76 |

**1.00 is a trap.** It does not mean native: the layer lands on FSR Quality (1280x720), so it is *softer* than 0.9 and only looks faster because it renders fewer pixels. 0.9 is the sharpest setting that holds a floor of 76.

### Changed
- `Run-Pascal.cmd`: render scale 0.7 → **0.9**, MVFG 3x → **4x**, and **`LARP_SKIP_SHADOW_MESH=far`** (distant shadow cascades drop their mesh draws; measured free).
- Net against the old default: **+65% pixels and 69 → 81 shown**.

## 0.6.5 - the installer offers the precompile

First launch compiles ~26k shaders and their pipelines. `Install.cmd` now asks whether to do that during setup, so the first launch is instant for anyone who says yes.

### Added
- **`install.ps1 -Precompile` / `-NoPrecompile`**, and an interactive prompt (`[y/N]`, skipped when `-NoLaunch` is used) that states the cost: 10-30 minutes once, mostly GPU. It runs `vodka.exe prepare-shaders --pipelines "<game folder>"`, which warms the same shader cache and host pipelines `run` will use, and the work done before an interrupt is kept.
- The launcher message at the end now reflects whether the precompile ran.

### Fixed
- The installer treated a non-zero `$LASTEXITCODE` from `import-game.ps1` as a failure even when the import succeeded (a PowerShell script's `exit` does not set it there). It now verifies `game-path.txt` and the executable instead.

## 0.6.4 - One-command install

The README asked for four commands and a path typed twice. Now it is one command, and the README is written around it.

### Added
- **`Install.cmd`** at the package root: double-click it, or drag your game folder onto it, and paste the folder when asked. It calls the installer with the PowerShell policy bypassed, so nothing has to be configured first.
- **`scripts/install.ps1`**: package check (layer, proxy, converter), FSR runtime, game folder, preflight, then launch - stopping at the first step that needs attention and naming it. `-NoLaunch` installs without starting; `-Force` re-imports a different folder.

### Changed
- **README quick start** is now one command plus a table of what each script does, with the by-hand sequence kept underneath for anyone who wants it, and a note on the one-time pipeline compile.

## 0.6.3 - Intro skip, ported from MiniXS

`Run-Pascal.cmd` now goes straight to the menu instead of playing the intro movie. Story cutscenes are untouched.

### Added
- **`LARP_SKIP_INTRO=1`** (default in `Run-Pascal.cmd`): the title's own Bink DLL stays loaded and opens every movie as before, but the intro is put on its last frame before its first is shown, so the title's own end-of-movie check ends it at once. Only the first movie, and only when its size and length are the intro's (3840x2160, 450 frames), so no later movie is skipped. `LARP_SKIP_BINK=1` skips every movie that does not loop (logos, intros) and `all` skips looping ones too; both are opt-in.
- Ported from **MiniXS** (`Androtim/MiniXS`, GPL-3.0-or-later), `crates/larp-hle/src/modules/bink.rs`, with its import-resolver wiring in `apps/larp/src/run.rs`. Adapted to this tree; attribution added to `CREDITS.md`.

### Not taken from MiniXS
- `LARP_DRAWN_PIPELINE_LIMIT` is coupled to MiniXS's warmup/`used-pipelines` subsystem, which this tree does not have: porting it means porting that whole bookkeeping, not a flag.
- The VRAM pressure governor, DXGI stream budget and 6-core scheduler target a footprint problem this build does not have (5.3-5.8 GB of 11 used, 32 cores, GPU draw-bound).

## 0.6.2 - The proxy now sits where the layer looks for it

0.6.1 shipped `bin\d3d12.dll`, but `larp-gpu` loads the patch as `<folder of vodka.exe>\d3d12.dll`
(`meshemu.rs`, `export`). With the exe at the package root and the proxy in `bin\`, the patch reported
`patch=false` and the mesh draws were dropped: a clean extract rendered almost nothing. Found by
running the published ZIP in an empty folder and reading its log.

### Added
- **`scripts\import-game.ps1`**: point it at your game folder once; it checks the executable and data folders and saves the path, so `check-install.ps1` and `Run-Pascal.cmd` need no arguments afterwards.

### Fixed
- **`d3d12.dll` ships beside `vodka.exe`**, with the patch's own **`meshemu\`** folder (skip lists,
  corner list, `tools\meshemu-conv.exe` and `dxcompiler.dll`), which it also expects there.
- `scripts/check-install.ps1` checks those two paths and names them if they are missing.
- The release guard now compares every file in an existing release folder against the exact payload,
  so a stray file is caught instead of a whole folder being waved through.

### Verified
- Clean extract in an empty folder, published ZIP: log reads
  `D3D12 runtime: asking Windows for SDK version 616 (no D3D12\D3D12Core.dll beside larp.exe)`
  and `mesh shaders: ... is loaded: mesh draws are emulated` (`patch=true`).

## 0.6.1 - Install that cannot be got wrong: launcher, preflight, and the truth about LARP_AGILITY

Answers the two questions the 0.6.0 package left open, without the user having to read a changelog.

### Added
- **`Run-Pascal.cmd`** at the package root: sets the tuned Pascal profile (FSR 0.7, MVFG 3x, 60 cap, Xbox prompts, windowed, hitch log) and starts the layer on the game you point it at. No environment variables to type.
- **`scripts/check-install.ps1`**: preflight that names what is missing and the command that fixes it - the layer, the mesh proxy (`bin\d3d12.dll`), the FSR loader, a stray Agility SDK folder, the game path.

### Corrected
- **`LARP_AGILITY` is not needed with this package.** It ships no `D3D12\` folder, so `agility.rs` already asks Windows for its own `D3D12Core.dll` (logged as `no D3D12\D3D12Core.dll beside larp.exe`). The variable is only needed by people who copy the pascal-gtx10 pack over a build, which brings the Agility SDK that crashes GTX 10 at world entry.
- **README says plainly: do not copy the pack's files over this folder.** That replaces the layer instead of patching it; this package is already the patched layer.

## 0.6.0 - Self-contained Pascal release: mesh proxy in the package, versioned updates

### Packaging
- **`bin\d3d12.dll` now ships in the release.** This is the mesh-shader to vertex-shader proxy from the pascal-gtx10 pack (meshemu, JamieTheAnything). On a GTX 10 card the layer cannot make mesh pipelines, so without this file the mesh draws are dropped and the world renders mostly empty. The pack had it; our package did not, so a fresh install could not run. Source, hash and licence are recorded in `third-party/meshemu/README.md`.
- **Plain `0.6.0` version everywhere** (launcher manifests and this changelog). `0.5.5-pascal.1` was a semver pre-release, so a launcher on 0.5.5 was never offered it; from here the launcher's update checker works normally.
- `scripts/build-release.ps1` copies the proxy into `bin\`, includes it in the zip manifest and in the post-zip verification.

### Stability carried in from the working branch
- FSR: a dispatch whose sizes are zero or past the context's, or whose jitter or motion-vector scale is not finite, is refused before it reaches the runtime.
- Frame generation: the previous picture set and generator context are retired before the next is made, so a resolution or generator change never has both on the card.
- Pool heaps: a layout whose last member went releases its heaps.
- Pipeline blobs: a refused blob is kept when the device was lost, and dropped only when the blob itself is bad.
- Mip trimming looks at the card's memory again every 50 ms while a frame stalls.
- Pipeline bind: plain relaxed read before the swap.

## 0.9.1 - Raw reflections, faster driving streaming, road and shadow fixes

⚠️ AMD Radeon support is experimental (RDNA 2 or newer). Even high-end GPUs may crash, show missing textures or fail to start. Start with FSR and frame generation off.

**Upgrading from 0.9.0.** Keep your shader cache. Of 25,904 programs per profile, the verified shader table changes none on NVIDIA, three on RX 6000, four on RX 7000 and one each on RX 9000 and AMD under Wine. Six shipped replacement shaders change (one new road shader and five local-shadow compute shaders) and rebuild in seconds. The new executable refreshes the startup pipeline list. Unchanged translations and compatible driver pipelines are reused.

**Going back to 0.9.0.** Before exporting a profile for the older launcher, turn Raw reflections off, reset the menu and first-person shortcuts and choose Off or Full for the performance overlay. The older launcher cannot select profiles with Raw reflections on, Simple overlay or the new shortcut settings. Keep any backups you want to preserve outside the managed backup folder, because 0.9.0 may prune older copies on its next backup.

### Streaming and memory
- **Faster texture streaming while driving.** Realtime streaming ring queues now drain in submission (FIFO) order while serving polled synchronous packfile reads immediately (`LARP_DSTORAGE_BARRIER_PRIO=0` turns this off), alongside waiting-read worker protection (`LARP_DSTORAGE_SHIELD=0` turns it off). In RTX 3070 focused runs, FIFO draining cut late texture detail per kilometre by about 30% downtown and 22% at 180 km/h (with zero hitches >= 50 ms) on top of the 16% reduction from worker protection. Highway FPS was about 3.5% lower in the isolated FIFO comparison, while full 0.9.1 vs 0.9.0 RTX 3070 runs measured about level downtown (46.3 vs 45.4 FPS, p99 frame time 26.8 vs 28.5 ms) and 41.8 vs 39.4 FPS at 180 km/h (+6.2%, p99 33.7 vs 37.4 ms). An experimental driving-speed limit switch (`LARP_STREAM_SPEED_RULE=soft|off`, idea from Jarvis-69 and the bogdy fork) is also available for testing.
- **GPU batching and upload cleanup.** The GPU can prepare batches of shader data in one dispatch, and the copy path clears padding in larger blocks to reduce work on the submission thread (@all3n1k [#5258](https://github.com/skuza-oss/vodka/pull/5258)).
- **Video memory and resource lifetime.** Changing resolution or upscaling now releases expired render-target views, lowers the priority of retired allocations and limits repeated cleanup attempts (@man4red [#5186](https://github.com/skuza-oss/vodka/pull/5186)). Replaced frame-generation buffers are released outside the pool lock (@HabibX34 [#5237](https://github.com/skuza-oss/vodka/pull/5237)). DLSS-G command lists are released when frame generation stops ([#5407](https://github.com/skuza-oss/vodka/pull/5407)), stale shadow entries are pruned during idle sweeps ([#5432](https://github.com/skuza-oss/vodka/pull/5432)), failed texture-arena allocations recheck space before giving up ([#5377](https://github.com/skuza-oss/vodka/pull/5377)), and geometry uploads without an initial copy are rejected cleanly ([#5129](https://github.com/skuza-oss/vodka/pull/5129), all by @Ibn-batutta).
- **Low-RAM protection.** When system RAM runs low, VODKA gradually returns unused streaming and read buffers, pauses budget growth and limits the initial loss of texture detail to distant surfaces (@xicvz [#4963](https://github.com/skuza-oss/vodka/pull/4963), [#4100](https://github.com/skuza-oss/vodka/pull/4100); read-buffer trimming by @fantastic-candy [#3427](https://github.com/skuza-oss/vodka/pull/3427)). The launcher estimates driver shader cache size and NVIDIA startup checks take available memory into account (@fromthemoonx [#4984](https://github.com/skuza-oss/vodka/pull/4984)).

### Graphics and shaders
- **Raw reflections (new, off by default).** Sharper, fuller reflections, especially on water at night, for a modest FPS and VRAM cost (measured -1.6 FPS / -4.9% and +201 MB alias pool at 1440p Quality on RTX 3070). The game hands its reflections on unfiltered and DLSS Ray Reconstruction denoises them. Turn it on next to Ray Reconstruction in F10 or the launcher, then restart. Requires an NVIDIA RTX card; DLSS and Ray Reconstruction stay locked on while it runs. If a pass fails, the game restores its own reflection filters for the rest of the run. Contributed by @tomk134 ([#5285](https://github.com/skuza-oss/vodka/pull/5285)), based on larp-more-better and Beer from the Foxhound fork (GPL-3.0-or-later), with earlier replacement-mask and shimmer findings by @freyandere ([#5090](https://github.com/skuza-oss/vodka/pull/5090)).
- **DLSS Ray Reconstruction guides.** Reflections on water and wet roads now use the current camera, GPU-resolved reflection distances and a dedicated motion guide. Reflection distance capture adapted from @hodenbaer ([#4029](https://github.com/skuza-oss/vodka/pull/4029)).
- **Road headlight rings fixed.** Replaced the concrete road pixel shader (`d4f7cbbbf181e452`) under Sharp texture filtering (without manual bias) to eliminate concentric moire rings under car headlights with no FPS cost beyond run-to-run variation ([#4431](https://github.com/skuza-oss/vodka/issues/4431), [#5267](https://github.com/skuza-oss/vodka/issues/5267)).
- **Local shadow 8x8 dark tiles fixed.** Fixed cross-wave 8x8 tile reduction and missing barriers in five local-shadow compute shaders (`07c93bfb77fecebb` and sibling atlas shaders) to stop flickering dark shadow blocks ([#1601](https://github.com/skuza-oss/vodka/issues/1601), adapted from @hodenbaer [#2460](https://github.com/skuza-oss/vodka/pull/2460)).
- **Saved draw distance applies on load.** Saved object draw distance and LOD scale are now restored automatically after world initialization instead of resetting to 100% until F10 is reopened. Thanks to @ToLIManl (VIctory-Hydra), @Proudnoob4 ([#292](https://github.com/skuza-oss/vodka/pull/292)) and @Lucaslenny22.
- **PS5 Pro preset upgrades.** Upgraded reflections (`ultra` + full-detail reflections), volumetrics (`high`), texture streaming (`high`), people/prop/weapon texture limits (`ultra`/`ultra`/`high`) and disabled variable-rate shading in the PS5 Pro preset (-0.6 FPS, +77 MB peak VRAM on RTX 3070), while preserving existing 0.9.0 Pro profiles cleanly.
- **Radeon shader fixes.** Keep two night-lighting calculations local on RX 6000, share repeated calculations in selected compute shaders and reuse an early helper-lane check in selected RX 7000 pixel shaders (@JonasGMorsch [#4113](https://github.com/skuza-oss/vodka/pull/4113), @Neutralepflaume [#3586](https://github.com/skuza-oss/vodka/pull/3586), @HombaGay420 [#4629](https://github.com/skuza-oss/vodka/pull/4629), @soothad, @conewaffler).
- **Display, ultrawide and warnings.** Added an optional Series X ultrawide UI plane (`LARP_UW_MAP=plane`, @DavidAlexIlie [#1794](https://github.com/skuza-oss/vodka/pull/1794), @MiB119 [#2510](https://github.com/skuza-oss/vodka/pull/2510), @Iridreth [#5076](https://github.com/skuza-oss/vodka/pull/5076)). Clarified VSync precedence and preserved tearing preferences (@jermsjerms [#4939](https://github.com/skuza-oss/vodka/pull/4939)), and added a paused Frame Warp hint for TAAU plus GPU test coverage (@harkis123 [#4839](https://github.com/skuza-oss/vodka/pull/4839), [#4840](https://github.com/skuza-oss/vodka/pull/4840), [#4842](https://github.com/skuza-oss/vodka/pull/4842)). If HDR10 negotiation fails, the game now sees SDR (@man4red [#4134](https://github.com/skuza-oss/vodka/pull/4134)). A warning appears if ray tracing is off, setup fails or requested scene builds do not arrive.

### Saves, sound, controls and launcher
- **Save discovery and backup safety.** **Saves** can find progress in other installations; **Use this folder** switches in place without copying, and import only copies into an empty destination. Old managed backups are no longer pruned automatically.
- **Steadier sound.** Optional setting for audio dropouts that stays local to this PC and respects custom audio settings, with Windows playback device and mix-format logging (adapted from @JoshTheGameDev [#5286](https://github.com/skuza-oss/vodka/pull/5286)).
- **Overlay, shortcuts and controllers.** The performance overlay remembers Off, Simple or Full across launches and profiles (@silverspell03 [#3980](https://github.com/skuza-oss/vodka/pull/3980)). Move the settings menu to F1 through F4 or keep F10, reassign the overlay key and free F7, or open settings on a controller with View + Menu (@James-bb-ALT [#4440](https://github.com/skuza-oss/vodka/pull/4440)). F8 saves the vehicle camera auto-center mode (@somacoder [#4497](https://github.com/skuza-oss/vodka/pull/4497)). SDL now polls every 16 ms while no gamepad is connected (@HabibX34 [#5225](https://github.com/skuza-oss/vodka/pull/5225), re-uploaded and tested by @adwen-007). Optional high-polling-rate mouse batching (`LARP_MOUSE_RAW_BATCH=1`, @HombaGay420 [#2714](https://github.com/skuza-oss/vodka/pull/2714)) and controller cursor-hiding documentation (`LARP_HIDE_PAD_CURSOR`, @HombaGay420 [#2743](https://github.com/skuza-oss/vodka/pull/2743)) are available. Binding edits detect concurrent changes and preserve fallback bindings (@rdj415 [#4948](https://github.com/skuza-oss/vodka/pull/4948), [#4951](https://github.com/skuza-oss/vodka/pull/4951)), retain validated on-foot routes during incomplete scans (@tckqt [#5050](https://github.com/skuza-oss/vodka/pull/5050), adapted from @troyhayes [#2522](https://github.com/skuza-oss/vodka/pull/2522)) and handle non-US punctuation (@rodziggy [#5260](https://github.com/skuza-oss/vodka/pull/5260)).
- **Launcher, updater and Linux.** Added `git.vodka.build` with CDN download fallback and SHA-256 verification to the updater. On RTX 20 and 30 cards, the DLSS frame-generation unlocker loads only when needed. The launcher detects stale shader-folder overrides, leaves the shader-folder setting blank when the bundled folder is picked (Christopher Sundeby [#4372](https://github.com/skuza-oss/vodka/pull/4372)), retries a briefly busy session, preserves interface zoom (@Ibn-batutta and @fantastic-candy [#4994](https://github.com/skuza-oss/vodka/pull/4994)), improves Linux AMD APU detection and GE-Proton version comparison (@black-reaper000 [#5219](https://github.com/skuza-oss/vodka/pull/5219), [#5021](https://github.com/skuza-oss/vodka/pull/5021); @mdwitr0 [#5217](https://github.com/skuza-oss/vodka/pull/5217)), and fixes Russian and Brazilian Portuguese text (@cergo666 [#4978](https://github.com/skuza-oss/vodka/pull/4978), @rodziggy [#4526](https://github.com/skuza-oss/vodka/pull/4526)). Restored upstream GPL notices and contributor credits (@cuddlyblanket).

### Story missions and diagnostics
- **Crashes in story missions.** Two script faults should no longer end the game: `+0x3de5030` when the in-game console mission starts and `+0x4aad563` during an entity search. Completing the mission afterwards is still unconfirmed. `LARP_SCRIPT_GUARD=0` disables both guards. Based on work in the LinkoArts fork and clancy-larp by ka1qux (GPL-3.0-or-later). Mission crash guidance points to save backups, and the weather option warns that it can block the hurricane mission.
- **Crash reports and diagnostics.** Crash reports distinguish the original fault from the crash reporter breakpoint (@rodziggy [#5197](https://github.com/skuza-oss/vodka/pull/5197)) and include calling scripts, script bytecode, storage backlog (@sanleesam [#3781](https://github.com/skuza-oss/vodka/pull/3781)), GPU wait and stall-watchdog device-removal details (@HombaGay420 [#3966](https://github.com/skuza-oss/vodka/pull/3966)). Planned waits no longer count as stalls. After a graphics failure the launcher collects lighter GPU diagnostics until three clean exits (configurable under Advanced). Added breakdowns for long frames, upload work, video memory pressure, texture requests through display, reflection inputs and mesh hangs (@BeBanana1 [#5194](https://github.com/skuza-oss/vodka/pull/5194), @BoogieWoogie23 [#3683](https://github.com/skuza-oss/vodka/pull/3683), @Ibn-batutta [#5322](https://github.com/skuza-oss/vodka/pull/5322)).

## 0.9.0 - Smooth frame pacing, streaming improvements, live DLSS 5 controls and lighting fixes

**Upgrade from v0.8.1.** Keep your existing shader cache and let the one-time shader update finish on first launch. Unchanged translations and driver pipelines stay warm. Compared with v0.8.1, the verified shader table has updated entries for **10,906 of 25,904 programs on NVIDIA** and **35 of 25,904 per AMD profile**. Both vendors receive road-headlight and ultrawide lighting fixes. The NVIDIA total includes 10,872 programs updated for clothing flicker. Three replacement shaders also change for specular color and local shadows.

⚠️ AMD Radeon support is experimental (RDNA 2 or newer). Even high-end GPUs may crash, show missing textures or fail to start. Start with FSR and frame generation off.

### Frame pacing, Reflex and CPU performance
- **Smooth frame pacing** is on by default. Toggle it live in **F10 → Smoothness and response** or **Launcher → Display → Screen** in all 13 locales, or set `LARP_FRAME_PACING=0/1`. The adaptive pacer reduces alternating short and long CPU-bound frames and resets its history after gaps over 250 ms. It tracks pacing delays separately from the native frame cap for Reflex (@MiB119 and LarpedChimera, [#2566](https://github.com/skuza-oss/vodka/pull/2566)).
- **Frame Generation.** Adaptive flip pacing now yields to DLSS, FSR and XeSS Frame Generation at startup, when resuming from menus and during temporary drops to 1x. This prevents the pacer from keeping generation stuck at 1x ([#4946](https://github.com/skuza-oss/vodka/issues/4946), [#4954](https://github.com/skuza-oss/vodka/issues/4954)). The external overlay flicker reported with XeSS is a separate issue.
- **Reflex auto-sleep.** Reflex now uses a 16-frame window and requires four consecutive GPU utilization readings of at least 96% before re-engaging. Backoff drops from a maximum of 512 frames to 128 and decays during sleep to reduce CPU-bound frame drops.
- **Windows frame timing and Reflex.** Replaced coarse frame-limiter sleeps with a reusable high-resolution Windows waitable timer (`LARP_FRAME_WAITABLE_TIMER=1`, default on), counted GPU work attributed to foreign overlay latency markers (such as RTSS) so Reflex auto-sleep stays accurate with overlays active and ended Reflex simulation at the first frame-heap flip (falling back to tick return, adapted from larp-more-better v0.8.0 GPL-3.0-or-later).
- **Native triple buffering and VSync.** Switched native swapchains to 3 back buffers by default (`LARP_SWAPCHAIN_BUFFERS`) with unified present flight limits and aligned retirement depth and held native VSync caps for exact refresh divisors while adaptive pacing is idle.
- **Frame Generation and F9.** Skipped Streamline startup when DLSS Frame Generation is not requested, reset DLSS-G history after hitches with typed Streamline formats, paced FSR kept frames with an interruptible high-resolution timer, and counted only accepted `S_OK` swapchain presents and matching generated frames in F9 (@justlacia [#4376](https://github.com/skuza-oss/vodka/pull/4376)).
- **Draw calls and descriptors.** Precomputed per-pipeline indirect execution flags, kept valid transient descriptor tables across streaming updates (`LARP_TRANSIENT_KEEP_ON_STREAM=1`), prefetched staged descriptor entries and memo sets (`LARP_STAND_PREFETCH=1`), grouped descriptor sequence counters and sampler copies (`LARP_DESCRIPTOR_COARSE_STRIPES=1`), yielded briefly before parking contended descriptor readers (`LARP_DESC_READ_YIELD`, adapted from larp-more-better v0.8.0 GPL-3.0-or-later) and sized unbound GPU workers cleanly for hybrid CPUs ([#4905](https://github.com/skuza-oss/vodka/issues/4905)).
- **GPU memory and submission.** Packed the fullest fitting direct slab below 14 GiB with bounded backing growth (adapted from larp-more-better v0.8.0 GPL-3.0-or-later), prioritized large speculative recordings (`LARP_THIN_EARLY_LARGE=1`, @Anon0ne [#3164](https://github.com/skuza-oss/vodka/pull/3164)), boosted a single timed-out submission owner across 5 ms stalls (`LARP_THIN_TAIL_BOOST=1`, adapted from @VGLALALA / @ddxsuperman [#3604](https://github.com/skuza-oss/vodka/pull/3604)). Accelerated shadow-memory scans with AVX2 (@akaydesu [#4683](https://github.com/skuza-oss/vodka/pull/4683)), skipped the global private-data lock when empty and removed COM private entries by range (@Nik1313132 [#4696](https://github.com/skuza-oss/vodka/pull/4696)), eliminated redundant translator priority drops, skipped release-only `texevents::left` lookups (@Davery239 [#3592](https://github.com/skuza-oss/vodka/pull/3592)). Streamed disjoint heap snapshots directly into upload staging (@lixonik [#4538](https://github.com/skuza-oss/vodka/pull/4538)) and filtered known views before allocating write-watch intervals (@hodenbaer [#3461](https://github.com/skuza-oss/vodka/pull/3461)).
- **Frame batches.** Expanded the frame batch pool with bounded empty-take retries (@notgoodatstocks [#4882](https://github.com/skuza-oss/vodka/pull/4882) / Vilocity `85e8db98`, @switchboy [#1428](https://github.com/skuza-oss/vodka/pull/1428), @BigBungus1234 [#3402](https://github.com/skuza-oss/vodka/pull/3402)). Broke down long-frame CPU submission time (@hodenbaer [#4915](https://github.com/skuza-oss/vodka/pull/4915)) and added opt-in submission queue coalescing (`LARP_QUEUE_COALESCE=1`, @QuantumOracle [#4089](https://github.com/skuza-oss/vodka/pull/4089)).
- **Profile-guided optimization.** Refreshed the release profile to match the current `larp-gpu` symbols. In RTX 3070 tests, CPU-bound performance rose from 40.0 to 41.3 FPS (42.2 to 42.7 FPS with Reflex off). The 1080p city run went from 35.3 to 36.0 FPS with 4.8% lower p99 frame time.
- **Subrender scheduling.** Worker wakeups now wait until the queue lock is released by default (`LARP_SUBRENDER_DEFER_WAKE=0` disables this). Skipping the recording task yield remains opt-in (`LARP_SUBRENDER_SKIP_YIELD=1`). `LARP_CARD_TIMES` adds transient-demand and compute-bind counters.

### DirectStorage and texture streaming
- **Multi-second freezes while driving.** DirectStorage no longer writes decompressed zlib data to disk during play by default. The 0.9.0 pre-releases kept rewriting that cache once it was full. Three players traced freezes to it, up to 6 seconds long, with 16 to 64 GB of RAM (@Shura1337, @NotADeveloperAtAll and @jordykoppen, [#4993](https://github.com/skuza-oss/vodka/issues/4993)). BCPack caching stays enabled. Set `LARP_DSTORAGE_STORE_ZLIB=1` to turn the zlib cache back on.
- **Cache limits.** When rotation is enabled, the writer evicts the least recently used 256 MiB zlib segments while keeping active reads and existing BCPack entries intact. On systems with 16 GiB or less, rotation defaults off even if you enable zlib caching. At the cap, new zlib writes and live eviction stop (`LARP_DSTORAGE_ZLIB_ROTATE=0|1`). Memory reclamation under RAM pressure is opt-in (`LARP_DSTORAGE_ZLIB_RECLAIM=1`, @LOLQQ1 [#4699](https://github.com/skuza-oss/vodka/pull/4699)).
- **DirectStorage workers.** Opt in to RAM-aware worker counts with `LARP_DSTORAGE_TOPOLOGY_V2=1` (@Koaio [#3318](https://github.com/skuza-oss/vodka/pull/3318) and @andrewpozdnakov7-jpg, with the 13–16 thread cap from @Finesse9x [#4268](https://github.com/skuza-oss/vodka/pull/4268)).
- **Memory pressure and stall diagnostics.** Thanks to @VGLALALA / @ddxsuperman for bounded DirectStorage retries under memory pressure ([#4657](https://github.com/skuza-oss/vodka/pull/4657)) and the stalled texture-read diagnostic adapted from vodka-rdna `5db08082` ([#4608](https://github.com/skuza-oss/vodka/pull/4608)). The diagnostic logs once after two seconds without interrupting the read (`LARP_TEXEVENTS_WAIT_LOG=1`).
- **Texture streaming while driving.** Added per-address texture-read deferral so unrelated textures continue landing while one address settles (`LARP_TEXEVENTS_DEFER_BLOCKED=1`, @lixonik [#2796](https://github.com/skuza-oss/vodka/pull/2796) with wake gating by @andrewpozdnakov7-jpg and @Agellar). Refunded cancelled texture-read upload-budget charges (@Nik1313132 [#4678](https://github.com/skuza-oss/vodka/pull/4678)) and protected polled realtime DirectStorage barrier tails (`LARP_DSTORAGE_BARRIER_PRIO=1`, @nvdw1 [#3791](https://github.com/skuza-oss/vodka/pull/3791)) and aged primary-reader mip landings (`LARP_DSTORAGE_LAND_PROTECT=1`).

### DLSS 5 Neural Rendering controls
- **Live DLSS 5 tuning** (@amazedturnip [#2531](https://github.com/skuza-oss/vodka/pull/2531)). The F10 Experimental menu and launcher offer eight controls backed by `settings.ini`, with VRAM estimates and support for all 13 locales. These include **Style** (`natural`, `standard`, `cinematic`, now defaulting to `natural` to preserve original exposure and avoid crushed shadows), **Strength** (`20%` to `100%`, live linear-light blend across SDR and HDR10), **Detail**, **Local Tone**, **Skin Detail**, **Auto Mask**, **Preset** (`auto`, `A`, `B`), and opt-in **Multi-pass stacking** (`1x` / `2x` / `3x`, default `1x`).
- **Multi-pass VRAM limits.** Stacking is capped at `1x` on 8 GB GPUs. On >8 GB GPUs, severe VRAM pressure gracefully sheds from `3x` to `2x` or `1x` and preserves single-pass rendering through GPU fence retirement and a 300-frame settle window instead of immediately pausing Neural Rendering.

### Visual, rendering and display fixes
- **Specular color (@fromthemoonx [#4684](https://github.com/skuza-oss/vodka/pull/4684)).** Material masks and Ray Reconstruction now both decode G-buffer specular F0 with the title's `x^2 * (2 - x^2)` curve.
- **Local shadows (@Zedjones [#4057](https://github.com/skuza-oss/vodka/pull/4057)).** Both denoiser variants now average nine visibility samples before packing them into the shadow atlas, keeping the result within eight bits.
- **Linear-clamp sampler fallback preservation (@hajrs [#1272](https://github.com/skuza-oss/vodka/pull/1272), originally @ZerefDragnee1l).** Stop null-filling out-of-range sampler slots with point samplers so fallback sampler slots (`128..2047`, such as decals) retain linear-clamp filtering.
- **Shader translation (@Nik1313132 [#4695](https://github.com/skuza-oss/vodka/pull/4695), @Cheetostain [#3920](https://github.com/skuza-oss/vodka/pull/3920)).** The optimizer now accounts for neighboring pixels when handling DXIL derivatives, and generated quad-mask shaders use dynamic constant-buffer rows on NVIDIA. These two changes introduce no further archive translation changes beyond [#3894](https://github.com/skuza-oss/vodka/pull/3894).
- **NVIDIA clothing & character texture flicker (@subbon [#3894](https://github.com/skuza-oss/vodka/pull/3894), adapting @shiroaki193 [#3213](https://github.com/skuza-oss/vodka/pull/3213)).** Keep promoted graphics constant-buffer rows dynamic on NVIDIA to eliminate flickering character and clothing materials, with a regenerated 5-profile verified shader manifest.
- **Hair color grey flashes at 30 FPS & fed frame-heap promoted CBV flicker ([#4932](https://github.com/skuza-oss/vodka/issues/4932), port of [#1881](https://github.com/skuza-oss/vodka/pull/1881), credits @sanleesam, @pedrovl97-netizen, @fromthemoonx, @1tsethan).** Snapshot both hair color lookup tables at recording time across direct and thin front-ends so hair no longer flashes grey when source rows are reused, and preserve fed frame-heap snapshots for unaligned promoted CBVs via batched command-list preludes (zero-padded tail, fail-closed, inline on same-list GPU-written fed ranges, byte-range cross-queue ordering).
- **Sharp textures with upscaling, and a softer choice for shimmer (@ilovetoscam [#1099](https://github.com/skuza-oss/vodka/pull/1099), shimmer switch by @PowerGame2002 [#3853](https://github.com/skuza-oss/vodka/pull/3853)).** The 0.9.0 pre-releases ignored the texture sharpness the game sets for DLSS, FSR, XeSS and its own upscaler. That stopped shimmer on metal grating and fabric, but made clothing, lettering, tires and roads look blurry. The game's own sharpness is back by default. If fine patterns shimmer for you ([#3849](https://github.com/skuza-oss/vodka/issues/3849), [#3960](https://github.com/skuza-oss/vodka/issues/3960)), set the new **Texture sharpness** option to **Soft**, under Detail in the F10 graphics settings or in the launcher's Graphics settings, and restart the game. **Off** brings back the pre-release look. Changing it does not rebuild shaders. If you set a negative Texture LOD bias to sharpen a pre-release, clear it.
- **16x anisotropic filtering, on by default (approach from larp-more-better, asked for by @xdNevermore [#1415](https://github.com/skuza-oss/vodka/issues/1415), earlier work by @hodenbaer [#1578](https://github.com/skuza-oss/vodka/pull/1578)).** Roads, floors and walls stay sharper when seen at a low angle. Only textures the game already filters anisotropically are raised. Its other filter types stay as they are. A few textures the game reads without any smoothing are no longer smoothed. The first start prepares the affected pipelines again. To go back to the game's own level, turn off **16x anisotropic filtering** under Detail in the F10 graphics settings or in the launcher's Graphics settings, and restart the game.
- **Full-detail reflections, off by default (switches found by Beer, by way of larp-more-better and @freyandere [#5090](https://github.com/skuza-oss/vodka/pull/5090)).** The game traces reflections in water and glass at half detail, except on its own Ultra level. This option uses full detail on every level, without the other costs of Ultra. Reflections look sharper. It costs some FPS. Turn on **Full-detail reflections** under Detail in the F10 graphics settings or in the launcher's Graphics settings, then restart the game. No shaders are rebuilt.
- **Calmer water reflections with Ray Reconstruction (idea from larp-more-better).** At night, city lights on water looked speckled and flickered with DLSS Ray Reconstruction on. The game draws water late, so Ray Reconstruction only knew the ground below it and kept the noise. It now gets the shape and depth of the water's surface. In a night test by the dock, flicker of the reflections dropped by nearly half, with no measurable FPS cost. It is on whenever Ray Reconstruction is. Set `LARP_RR_WATER=0` to turn it off.
- **DLSS model by mode and card.** With **DLSS model preset** on Auto, RTX 40 and 50 cards now use model M for Performance and model L for Ultra Performance, as NVIDIA recommends. Quality, Balanced and DLAA keep model K. Other cards, RTX 20 and 30 among them, use K in every mode, because M and L run slowly on them. A model you choose yourself still applies to every mode. A DLSS override in the NVIDIA app replaces all of these.
- **Faster Ray Reconstruction on RTX 20 and 30.** The launcher now suggests DLSS INT8 acceleration when Ray Reconstruction is on with one of these cards. In a test on an RTX 3070 at 1440p Quality, it raised Ray Reconstruction from 31 to 34 FPS.
- **Road headlight speckles (@rison1337 [#1566](https://github.com/skuza-oss/vodka/pull/1566)).** Use explicit texture-coordinate gradients (`SampleGrad`) in the road normal shader so headlights no longer produce bright speckled artifacts on wet and tiled roads.
- **Distant night window flicker (@BUZZARDGTA [#4360](https://github.com/skuza-oss/vodka/pull/4360), barrier design by @Obuk0).** Order distant-window culling before indirect draws so distant building windows no longer stay white or flash at night ([#3340](https://github.com/skuza-oss/vodka/issues/3340)).
- **Night glass flicker.** Building glass no longer flickers at night when lighting work runs on several threads. One lighting part could set up shared reflection data while another was using it. @Baboi2 traced the cause ([#5123](https://github.com/skuza-oss/vodka/pull/5123), from larp-ultimate v0.7). This version makes the second part wait for the first instead of restoring its bindings afterwards.
- **Native 5120×2160 ultrawide lighting tiles (@challi1337 [#3916](https://github.com/skuza-oss/vodka/pull/3916), adapted from fablinoo/kelvaroq GPL-3.0-or-later).** Widen lighting tile column packing to 9 bits across native and replacement shaders so pixels past horizontal coordinate 4095 retain proper sunlight and lighting.
- **Rain Fix is on by default** in free roam. The launcher turns it on once when you upgrade to 0.9.0, then remembers your choice. Turn it off in the launcher or F10, or use `LARP_RAIN_FIX=0` for direct launches. Rainy skies now match precipitation intensity (@CUWF [#4407](https://github.com/skuza-oss/vodka/pull/4407)).
- Added a live **Yellow-cast reduction** control (default `0%`, linear-light SDR & HDR10 across all 13 locales, @somacoder [#3069](https://github.com/skuza-oss/vodka/pull/3069)) and opt-in cinematic letterbox removal (`LARP_NO_LETTERBOX`, default off, @weedude12 [#340](https://github.com/skuza-oss/vodka/pull/340)).

### Ray tracing, VRAM and GPU stability
- **RTX 50 (Blackwell) prebuilt RT compaction containment ([#4149](https://github.com/skuza-oss/vodka/issues/4149), [#4322](https://github.com/skuza-oss/vodka/issues/4322)).** Disable automatic `LARP_RT_COMPACT_PREBUILT` by default on NVIDIA Blackwell GPUs (keeping RTX 20/30/40 enabled and preserving explicit `=0`/`=1` overrides), plus harden `Landed::drop` retirement and block compaction while a reader is pinned.
- **Radeon ray tracing (@Vados2343 [#3699](https://github.com/skuza-oss/vodka/pull/3699)).** Promote Radeon TLAS updates to full builds with matching scratch sizing (overridable via `LARP_RT_FULL_TLAS=0`), settle pending BLAS builds before submission so far TLAS instances are not dropped, and register `LARP_GUARD_RT_DISPATCH` as runtime-only.
- **Radeon ray tracing hangs.** Only RDNA 2 now uses the extra position-copy ordering, four-build batch cap and zero-initialized post-build staging in VRAM (`LARP_RT_STAGE_POST_BUILD=0|1`). This resolved the reported hang on RDNA 3 and 4 ([#4979](https://github.com/skuza-oss/vodka/issues/4979)). RDNA 2 hangs remain under investigation. The crash when switching saves from the menu still needs retesting ([#4983](https://github.com/skuza-oss/vodka/issues/4983)).
- **Ray Reconstruction camera cuts and bounded Super Resolution retention (@Rohan03x [#4251](https://github.com/skuza-oss/vodka/pull/4251)).** Keep the newest G-buffer binding across camera cuts to reduce unnecessary 650 MB SR fallback allocations and hitches, and release idle Super Resolution with a bounded 60 s to 10 min hold backoff (floored under severe pressure to avoid thrashing on 8 GB cards).
- **Ray Reconstruction car-glass transparency mask (@Finesse9x [#4265](https://github.com/skuza-oss/vodka/pull/4265), adapted from recompdev/tequila `531b151`).** Combined the title transparency mask (`0x108`) into the RR reactive guide inside the Wine-safe in-code convert pass (`LARP_DLSS_MASK_COMBINE`), and flushed pending barriers before DLSS evaluate calls.
- **Lighting split Part C vs Part A1 shadow-flicker race (@iPixzl [#3666](https://github.com/skuza-oss/vodka/pull/3666), @ZakME larp-more-better #245).** Hold 4-way lighting Part C until Part A1 exits while keeping Part A1 inside the wave hoist budget and preserving strict FIFO order for unhoisted tasks (`LARP_LIGHTING_A1_SYNC`).
- **Descriptor slot leak, NVIDIA first-bind PSO crash, heapfeed race and NPC fade flash.** Fixed fed raw-SRV L1 slot leakage (@HombaGay420 [#3999](https://github.com/skuza-oss/vodka/pull/3999)), serialized a host PSO's first `SetPipelineState` across threads (@HombaGay420 [#2656](https://github.com/skuza-oss/vodka/pull/2656), `LARP_PSO_FIRST_BIND_LOCK`), fixed the `Shard::snapshot` and heap-init stale-bytes races in `heapfeed`, hid faint fade-in draws only while their quad mask variant is pending compilation (adapted from recompdev/tequila `e3a51c1`/`e39ba54`), and added cached adapter VRAM lookup with opt-in `LARP_KEPT_HOLES_CREDIT=0` trimming (adapted from recompdev/tequila `f4227ff`, keeping hole credit on by default).
- **Ray Reconstruction.** Release idle DLSS Super Resolution allocations when memory pressure climbs during Ray Reconstruction holds ([#4575](https://github.com/skuza-oss/vodka/issues/4575)), guard DLSS RR preset F on NVIDIA drivers below `580.00`, compile the Ray Reconstruction conversion pass in the background to reduce cold-cache startup stalls (@fromthemoonx [#4471](https://github.com/skuza-oss/vodka/pull/4471)), hold the last RR picture across brief 1–2 present misses (@ryakos [#4202](https://github.com/skuza-oss/vodka/pull/4202)) and use a lightweight bilinear pass during menus/loading screens (`LARP_RR_MENU_PLAIN=1`, adapted from @Rohan03x [#4251](https://github.com/skuza-oss/vodka/pull/4251)) so menus don't spawn a 650 MB SR feature.
- **Frame Generation and VRAM.** Release DLSS-G resources when disabling or switching frame generators ([#4814](https://github.com/skuza-oss/vodka/issues/4814)), reserve VRAM headroom for initialized stacked NGX/FG features (@lixonik [#3351](https://github.com/skuza-oss/vodka/pull/3351)) and keep that reserve across pauses. When only the burst reserve is in use, preserve nearby texture detail (Schiffer, [#4928](https://github.com/skuza-oss/vodka/issues/4928)). Sustained streaming pressure can still trigger trimming, and budget restrictions ease as pressure drops (@pitxyqq [#3040](https://github.com/skuza-oss/vodka/pull/3040)).
- **VRAM cleanup.** Retire placed texture views when their last owning texture drops and reap fence-pinned evictions each frame ([#4053](https://github.com/skuza-oss/vodka/issues/4053)), add opt-in WDDM idle-texture priority lowering (`LARP_RESIDENCY_IDLE_LOW=1`, adapted from @Rohan03x [#4251](https://github.com/skuza-oss/vodka/pull/4251)), avoid cascading HDR tiled-alias detachments (@yadavsachinX [#4803](https://github.com/skuza-oss/vodka/pull/4803)) and bind null SRVs / invalidate refused host heap views cleanly.
- **Global illumination after Ultra.** Going back from Ultra to a lower level no longer breaks reflections into squares or keeps costing extra GPU time until you restart (@man4red [#5189](https://github.com/skuza-oss/vodka/pull/5189), [#5188](https://github.com/skuza-oss/vodka/pull/5188), checked on an RX 9070 XT by @BUZZARDGTA).
- **Ray-traced local shadows.** A change now applies at the next start. Switching between Low and a higher level during play could crash the game (@man4red [#5185](https://github.com/skuza-oss/vodka/pull/5185)).
- **Descriptor slots and Ray Reconstruction memory.** @HabibX34 returned the slot of a view with the wrong shape instead of taking a new one on every bind ([#5222](https://github.com/skuza-oss/vodka/pull/5222), checked by @BUZZARDGTA and @Alexofbulgaria), and released Ray Reconstruction's textures (about 60 to 100 MB) when you switch away from DLSS ([#5238](https://github.com/skuza-oss/vodka/pull/5238)).
- **Neural Rendering.** Allow atomic `bindings.ini` saves while Neural Rendering holds model directories open (@rdj415 [#4710](https://github.com/skuza-oss/vodka/pull/4710), fixes [#4700](https://github.com/skuza-oss/vodka/issues/4700)), recognize **RTX PRO 5000 48GB/72GB Blackwell** (@ripsnortntear [#3200](https://github.com/skuza-oss/vodka/pull/3200), fixes [#3150](https://github.com/skuza-oss/vodka/issues/3150)), and allow RTX 50 Blackwell to run NVIDIA's verified signed NR model directly when NGX omits feature 18 capabilities (@mfolofy [#3219](https://github.com/skuza-oss/vodka/pull/3219)).

### Runtime reliability and diagnostics
- **NVIDIA driver crash workaround ([#1176](https://github.com/skuza-oss/vodka/issues/1176)).** Some players crash inside the NVIDIA driver while it recompiles shaders in the background. With Windows Developer Mode on, `LARP_D3D12_BG_MODE=no-work` stops that work. In one player's tests the crash came in 9 of 18 runs without it and in none of 12 with it. It may cost some FPS, so it stays off by default. The README says how to use it.
- **GPU waits and tests.** @Ibn-batutta skipped waits on a later heap pass ([#5121](https://github.com/skuza-oss/vodka/pull/5121)). @rodziggy made the blob writer flush test independent of system load ([#5165](https://github.com/skuza-oss/vodka/pull/5165)), and @hodenbaer made the texture cleanup test wait for an in-flight reaper ([#4917](https://github.com/skuza-oss/vodka/pull/4917)).
- **Panic locations and log privacy.** @hodenbaer preserved the original panic location when Rust aborts during unwinding ([#5111](https://github.com/skuza-oss/vodka/pull/5111)). @rdj415 redacted IPv6 addresses in copied diagnostics ([#5097](https://github.com/skuza-oss/vodka/pull/5097)). @jarifais added a reminder to redact attached logs before filing a bug ([#5162](https://github.com/skuza-oss/vodka/pull/5162)).
- **GPU resource cleanup.** Deferred D3D12 heap, upload arena, ray-tracing buffer, and completed submission-hold destructions off recording/submission locks onto the bounded background release queue and rolled back unpublished D3D12 heap slices cleanly on `SetPrivateDataInterface` failure (adapted from larp-more-better v0.8.0 GPL-3.0-or-later).
- **Upscaling.** Preserved camera jitter by suppressing `taa=0` while an external temporal upscaler (DLSS/FSR/XeSS) is active (`LARP_ALLOW_TAA_OFF=1` overrides, adapted from larp-more-better v0.8.0).
- **Resource lifetime.** Continued texture release cleanly after the flag-`0x40` assertion (@smasimar [#4312](https://github.com/skuza-oss/vodka/pull/4312)), unified virtual/long path normalization (@Selene0623 [#4044](https://github.com/skuza-oss/vodka/pull/4044)), moved in-place title reads to per-thread watch slots (@KurepaBoss [#3431](https://github.com/skuza-oss/vodka/pull/3431)), kept mip readback resources alive until their copy fence completes, matched standalone card comparisons to the active submission queue type, and retried failed descriptor heap creation while skipping incomplete binds (@harkis123 [#4840](https://github.com/skuza-oss/vodka/pull/4840), [#4841](https://github.com/skuza-oss/vodka/pull/4841), [#4842](https://github.com/skuza-oss/vodka/pull/4842)).
- **Frame Warp and queue ordering.** Skipped direct and DLSS-G Frame Warp passes when no UI plane exists (@R0hl1k [#4887](https://github.com/skuza-oss/vodka/pull/4887), adapting the single-plane guard from @lixonik [#2808](https://github.com/skuza-oss/vodka/pull/2808)) and added the CPU-read/GPU-write overlap guard to opt-in queue coalescing (@QuantumOracle [#4089](https://github.com/skuza-oss/vodka/pull/4089)).
- **Primitive conversion.** CPU corner coordinates now round to the nearest even half-float on ties and preserve signed NaNs. Original code and tests by MrEikka/JAXE (`735b23a27d`, GPL-3.0-or-later), ported by @notgoodatstocks ([#4879](https://github.com/skuza-oss/vodka/pull/4879)).
- **GPU correctness.** @notgoodatstocks kept four runtime switches out of warm manifest keys ([#4759](https://github.com/skuza-oss/vodka/pull/4759)), hardened rectangle bounds, descriptor reuse, sparse buffer arithmetic and reallocation accounting ([#4760](https://github.com/skuza-oss/vodka/pull/4760), [#4761](https://github.com/skuza-oss/vodka/pull/4761), [#4762](https://github.com/skuza-oss/vodka/pull/4762), [#4763](https://github.com/skuza-oss/vodka/pull/4763)), and corrected sign extension for 48-bit DRED fault addresses ([#4764](https://github.com/skuza-oss/vodka/pull/4764)).
- **Runtime checks.** Rejected null queue handles in `XTaskQueueGetPort` (@Nik1313132 [#5061](https://github.com/skuza-oss/vodka/pull/5061)) and added frame-batch recovery diagnostics and controls (`LARP_FRAME_BATCH_POOL`, `LARP_FRAME_BATCH_RECOVERY`, [#4993](https://github.com/skuza-oss/vodka/issues/4993)).
- **Crash reporting.** Rate-limited repeated first-chance access-violation crash logs while preserving fatal heap-corruption and stack-overflow reports (@HombaGay420 [#4782](https://github.com/skuza-oss/vodka/pull/4782)). Preserved concurrent crash records and aligned upscaler env mode parsing (@tckqt [#4641](https://github.com/skuza-oss/vodka/pull/4641), [#4642](https://github.com/skuza-oss/vodka/pull/4642)). Added opt-in RT build serialization/logging (@HombaGay420 [#4781](https://github.com/skuza-oss/vodka/pull/4781)) and title hash-probe stall diagnostics + opt-in bounded-probe guard (`LARP_TITLE_WATCHDOG=table-probe`, [#4766](https://github.com/skuza-oss/vodka/issues/4766)).
- **Runtime diagnostics.** Updated long-frame VRAM budget tracking (@justlacia [#4378](https://github.com/skuza-oss/vodka/pull/4378), [#4381](https://github.com/skuza-oss/vodka/pull/4381)) and distinguished unavailable Reflex Auto GPU-share readings from 0% (@hodenbaer [#5093](https://github.com/skuza-oss/vodka/pull/5093)).
- **Memory and barriers.** Fixed `wcdemand` failed-commit accounting while keeping shared neighbour pages protected (@Nik1313132 [#4691](https://github.com/skuza-oss/vodka/pull/4691)), kept split barrier halves when `LARP_BARRIER_MERGE=0` (@manustik [#4719](https://github.com/skuza-oss/vodka/pull/4719)) and cleared stale XeSS FG multipliers (@justlacia [#4687](https://github.com/skuza-oss/vodka/pull/4687)).
- **Logging and file handling.** Handled UTF-8 BOMs in pipeline history files and overflowing mip MiB overrides (@justlacia [#4686](https://github.com/skuza-oss/vodka/pull/4686), [#4689](https://github.com/skuza-oss/vodka/pull/4689)). Kept draining log flush acknowledgments after urgent errors (@amazedturnip [#3656](https://github.com/skuza-oss/vodka/pull/3656)), warned with a repair hint when audio MMCSS registration fails (@bmarcnhii1-max [#3208](https://github.com/skuza-oss/vodka/pull/3208)). Added per-frame inline card-copy/barrier telemetry and fixed Windows CRLF/tracing test stability (@fromthemoonx [#4966](https://github.com/skuza-oss/vodka/issues/4966)). Fixed Windows drive-root/long-path and 8.3 short-path handling (@Kal0s-design [#3585](https://github.com/skuza-oss/vodka/pull/3585), @hodenbaer [#4730](https://github.com/skuza-oss/vodka/pull/4730)).
- **Package manifest detection & zero-ID save recovery.** Resolve `MicrosoftGame.config` case-insensitively and fall back to `MicrosoftGame.Config.txt` (or the recognized build title ID `7952987A`) across `vodka.exe`, offline shader preparation, ultrawide detection and the launcher, and non-destructively recover any existing `data/00000000` saves (remapping the zero-ID `00000000-0000-0000-0000-000000000000` save container folder to `00000000-0000-0000-0000-00007952987a`) and storage into `data/7952987A` while keeping the original `00000000` folder and existing launcher `settings.ini` intact.

### Launcher, overlays and controls
- **Display settings.** The launcher and Benchmark now offer 24 verified output resolutions. Filter by **Aspect ratio** (Auto, 16:9, 16:10, 21:9, 32:9, 3:2 or 4:3) and see the expected Auto aspect, black bars and downsampling for your display. Explicit resolutions take precedence over **Ultrawide options (uw-options.ini)**.
- **Launcher menus.** Keyboard-accessible dropdowns now match all nine themes, support right-to-left layouts and group resolutions under aspect headers. Long translated reset labels wrap inside the Settings inspector.
- **F10 VRAM display.** @hodenbaer labeled the VRAM target and corrected the bar when the target is zero ([#5092](https://github.com/skuza-oss/vodka/pull/5092)).
- **Launcher settings.** @maxxcleiton cleared the changed-setting dot when first-person view is off ([#5132](https://github.com/skuza-oss/vodka/pull/5132), fixes [#5126](https://github.com/skuza-oss/vodka/issues/5126)) and prevented stale path picker results from replacing newer choices ([#5135](https://github.com/skuza-oss/vodka/pull/5135)).
- **Bindings and settings files.** @rdj415 prevented duplicate bindings when capturing a hexadecimal key alias ([#5073](https://github.com/skuza-oss/vodka/pull/5073)), added `MB4`, `MB5` and `Bksp` support in `bindings.ini` ([#4944](https://github.com/skuza-oss/vodka/pull/4944)), and preserved inline comments when F10 updates `settings.ini` ([#4949](https://github.com/skuza-oss/vodka/pull/4949)).
- **Ultrawide and launcher help.** @tckqt protected unreadable `uw-options.ini` files from being overwritten ([#4929](https://github.com/skuza-oss/vodka/pull/4929)). @screw-44 corrected Chinese help for dark screen edges and TAAU render scale ([#5081](https://github.com/skuza-oss/vodka/pull/5081)).
- **Official website.** The README, launcher header in all 13 locales and Windows installer now identify [vodka.build](https://vodka.build/) as VODKA's only official website.
- **Shader pack compatibility** ([#4902](https://github.com/skuza-oss/vodka/issues/4902)). The launcher checks `shader-replace` against the selected `vodka.exe` and warns before launch. Startup rejects known older 8-bit lighting-tile shaders with repair instructions. The updated `STRUCTURED_SHADOW` digest keeps the fast `-O3` path on RTX 50-series drivers 616–620.
- **NVIDIA startup driver-cache safeguards** ([#4708](https://github.com/skuza-oss/vodka/issues/4708), [#4984](https://github.com/skuza-oss/vodka/issues/4984), credit @fromthemoonx). Added `LARP_DRIVER_CACHE_WARM=0|1|auto` (default `auto`) so systems with limited free RAM skip forcing a blocking DXCache CRC walk when the cache is not already mapped, probed secondary unmapped NVIDIA DXCache files on repeat launches when headroom allows (falling back to non-inline worker clamp compilation on tight RAM), always created the indirect-draw clamp pipeline inside the watchdog-protected startup hold even when `LARP_DRIVER_CACHE_TRIM=0` or warming is disabled, kept the startup hold and watchdog feeder active across live probes, and paused cache-view trimming while a probe runs.
- **Overlay hotkey and saved settings.** Made the performance overlay hotkey configurable in F10 and the launcher ([#4204](https://github.com/skuza-oss/vodka/issues/4204)) with overlay key-conflict protection. Automatically repaired invalid saved settings across active and inactive launcher profiles instead of blocking saves (@Cuk-o [#3375](https://github.com/skuza-oss/vodka/pull/3375), adapted by @tckqt [#4893](https://github.com/skuza-oss/vodka/pull/4893)).
- **Mouse look that turned choppy.** When an overlay (such as NVIDIA's) briefly took over raw mouse input, mouse look stayed choppy until you restarted: the camera stopped and then jumped ahead, most visibly at a 30 FPS cap. VODKA now takes the mouse back once the overlay lets go and the window has focus (@Gaetarra [#4069](https://github.com/skuza-oss/vodka/pull/4069), reviewed by @Kal0s-design, reported in [#4921](https://github.com/skuza-oss/vodka/issues/4921)).
- **One bad line in `bindings.ini`.** A key the file cannot read no longer turns keyboard and mouse off. VODKA skips it, names the line in the log and keeps the rest (@j5bak928-a11y [#5182](https://github.com/skuza-oss/vodka/pull/5182), reported in [#5134](https://github.com/skuza-oss/vodka/issues/5134)).
- **Trim to fit.** The launcher now turns Neural Rendering, Ray Reconstruction or Frame Warp off first when that is enough to fit your graphics memory, before it lowers the preset (@HabibX34 [#5226](https://github.com/skuza-oss/vodka/pull/5226)).
- **Keyboard walk.** Added an optional keyboard slow-walk key (`Walk` and `WalkScale` in `bindings.ini`, default off, @Catts1 / XH4 [#3862](https://github.com/skuza-oss/vodka/pull/3862), closes [#3866](https://github.com/skuza-oss/vodka/issues/3866)).
- **XMem and VKD3D.** Cleared stale XMem reservations on reuse or release. Clarified that `VKD3D_CONFIG=fault` ends card waits after 5 s (@Bungeetaco [#4896](https://github.com/skuza-oss/vodka/pull/4896)).
- **Crash guidance.** Warned specifically on `RTSS.exe` instead of MSI Afterburner alone (@rinsrevenge [#3906](https://github.com/skuza-oss/vodka/pull/3906), closes [#3765](https://github.com/skuza-oss/vodka/issues/3765)). Added targeted `RTSS + DLSS FG` crash diagnosis (with localized Play crash card and advisory runtime warning, [#4897](https://github.com/skuza-oss/vodka/issues/4897)) and corrupted-`.rpf` zlib assertion detection (`+0x1330a44`/`+0x1330a4a`, [#4904](https://github.com/skuza-oss/vodka/issues/4904)).
- **Windows launcher.** Suppressed duplicate Windows native caption controls and requested rounded corners (@1tsethan [#4862](https://github.com/skuza-oss/vodka/pull/4862), fixes [#4846](https://github.com/skuza-oss/vodka/issues/4846)). Maximized windows now track the active monitor work area so the taskbar stays visible ([#4972](https://github.com/skuza-oss/vodka/issues/4972), refit adapted from @luciforge-sh [#4980](https://github.com/skuza-oss/vodka/pull/4980)). Painted the Windows 11 launcher border and caption to match the active theme and retained chrome across system theme updates ([#5063](https://github.com/skuza-oss/vodka/issues/5063)).
- **Launcher files and overlays.** Preserved unreadable `launcher-config.json` files into a `.bak` backup before overwriting (@tckqt [#5043](https://github.com/skuza-oss/vodka/pull/5043)), kept retired shader files out of foreign-file cleanup (@Ibn-batutta [#5059](https://github.com/skuza-oss/vodka/pull/5059), related work by @Altroo [#628](https://github.com/skuza-oss/vodka/pull/628)), stopped repeating dismissed memory warnings in the compact F9 overlay (@rdj415 [#5051](https://github.com/skuza-oss/vodka/pull/5051), [#4975](https://github.com/skuza-oss/vodka/issues/4975)) and kept warm shader manifests valid across overlay presentation changes (@Ibn-batutta [#5057](https://github.com/skuza-oss/vodka/pull/5057)). Skipped downloading Reflex 2 Frame Warp when active settings block it (@harkis123 [#4839](https://github.com/skuza-oss/vodka/pull/4839)).
- **Profiles and preparation.** Avoided duplicate Default-profile copies and hardened failure history, cancellation and panic teardown (@Mattouriste [#4746](https://github.com/skuza-oss/vodka/pull/4746), [#4748](https://github.com/skuza-oss/vodka/pull/4748), [#4825](https://github.com/skuza-oss/vodka/pull/4825), [#4850](https://github.com/skuza-oss/vodka/pull/4850)). Detected dropped stderr failures in shader preparation (@openmubr [#4584](https://github.com/skuza-oss/vodka/pull/4584)).
- **Controls.** Added configurable aircraft roll/fire and separated yaw from phone actions while preserving all existing custom bindings (@dsh38 [#1603](https://github.com/skuza-oss/vodka/pull/1603)). Dropped queued wheel presses on scroll reversal (@amazedturnip [#3589](https://github.com/skuza-oss/vodka/pull/3589)) and preserved wheel releases across repeated late polls (@Kal0s-design [#3702](https://github.com/skuza-oss/vodka/pull/3702)). Honored Native input when SDL lists a PlayStation controller (@rdj415 [#4726](https://github.com/skuza-oss/vodka/pull/4726)).
- **System checks.** Checked DXR against the runner's Agility SDK on Windows 10 (@HombaGay420 [#4816](https://github.com/skuza-oss/vodka/pull/4816), fixes [#4774](https://github.com/skuza-oss/vodka/issues/4774)). Surfaced failed game file checks cleanly in the footer (@hodenbaer [#4729](https://github.com/skuza-oss/vodka/pull/4729), reported by @AlanLivingston).
- **Input and prompts.** Preserved on-foot keyboard layout on F10 key rebinding (@rdj415 [#4716](https://github.com/skuza-oss/vodka/pull/4716)), kept the pad icon fallback when a remapped key sprite is missing (@rdj415 [#4704](https://github.com/skuza-oss/vodka/pull/4704)) and retried failed DualSense trigger releases once (@yadavsachinX [#4703](https://github.com/skuza-oss/vodka/pull/4703)). Rejected non-ASCII/signed hex consistently in bindings and DualSense lightbar parsing (@Kal0s-design [#2074](https://github.com/skuza-oss/vodka/pull/2074), [#2078](https://github.com/skuza-oss/vodka/pull/2078)).
- **Settings and localization.** Clarified Simplified Chinese HAGS status text (@HombaGay420 [#3784](https://github.com/skuza-oss/vodka/pull/3784)), enforced a 512 MB budget floor across active and saved profiles (@ripsnortntear [#2557](https://github.com/skuza-oss/vodka/pull/2557)), restored pre-Pro values when leaving PS5 Pro (@Mattouriste [#4564](https://github.com/skuza-oss/vodka/pull/4564)) and asked the game window to close cleanly on Stop (@DeerL1o [#4409](https://github.com/skuza-oss/vodka/pull/4409)). Filled in missing DLSS 5 locale descriptions across all 13 locales.
- **Shader cache.** Kept worker-count and compiler-throttling switches out of warm shader manifest keys (@fantastic-candy [#2793](https://github.com/skuza-oss/vodka/pull/2793), @andrewpozdnakov7-jpg [#3588](https://github.com/skuza-oss/vodka/pull/3588)).

### Benchmark
- **Built-in VIrage Benchmark tab (@enzofrnt [#4733](https://github.com/skuza-oss/vodka/pull/4733)).** Added a **Benchmark** sub-tab under **System** (Windows) powered by VIrage with automated warm-up/repeats, multi-variant runs, full mod isolation (`LARP_MODS_DIR_ONLY=1`), automatic Frame Generation / VSync / Smooth Frame Pacing handling for uncapped runs, run history management (open folder / delete), and 1–3 run VODKA-themed PNG comparison reports across all 13 locales.
- **Benchmark update (source-built VIrage 0.7.3.post1).** Built directly from audited VIrage v0.7.3 source (hosted on VODKA's own GitHub and `git.gtahub.st` releases with pinned SHA-256 verification), including startup load-counter waiting ([#112](https://github.com/VIrage-bench/VIrage/issues/112)), detection fixes ([#92](https://github.com/VIrage-bench/VIrage/issues/92), [#95](https://github.com/VIrage-bench/VIrage/issues/95)), shutdown-before-unlink ordering with bounded retries to eliminate `Access is denied` errors removing `virage.dll`, and continuous warmup freeze holding to fix pass 6/6 `fast-drive` `flight_position_mismatch`.

### Wine, Proton and Linux
- **Linux GPU and runner selection.** Selected the discrete GPU on Linux when an iGPU is also present (@mito551 [#4869](https://github.com/skuza-oss/vodka/pull/4869)), preferred installed GE-Proton runners before Experimental and scoped Wayland troubleshooting guidance (@maxxcleiton [#4713](https://github.com/skuza-oss/vodka/pull/4713), [#4714](https://github.com/skuza-oss/vodka/pull/4714)), preserved explicit cache-directory overrides across Linux profile reloads (@hodenbaer [#3883](https://github.com/skuza-oss/vodka/pull/3883)) and avoided black launcher windows on NVIDIA X11 (@8yteWizard [#4485](https://github.com/skuza-oss/vodka/pull/4485)).
- **Wine and Proton.** Added clean `ExitProcess` shutdown under Wine/Proton (when Streamline/FG are inactive) so NVIDIA shader caches persist cleanly (@HombaGay420 [#3844](https://github.com/skuza-oss/vodka/pull/3844)), defaulted `PROTON_NVIDIA_NVCUDA=1` when `LARP_MFG_UNLOCKER` is set (@maxxcleiton [#4712](https://github.com/skuza-oss/vodka/pull/4712)) and expanded Linux path, packaging, legacy-config and shortcut test coverage (@maxxcleiton [#4732](https://github.com/skuza-oss/vodka/pull/4732), [#4754](https://github.com/skuza-oss/vodka/pull/4754), [#4756](https://github.com/skuza-oss/vodka/pull/4756), [#4851](https://github.com/skuza-oss/vodka/pull/4851)).
- **Linux compatibility.** Added opt-in NVIDIA Wine static sampler priming (`LARP_WINE_STATIC_SAMPLER_ORDER=1`, @KurepaBoss [#3377](https://github.com/skuza-oss/vodka/pull/3377)) and compute-run splitting (`LARP_COMPUTE_RUN`, @OpusOfRivia [#3517](https://github.com/skuza-oss/vodka/pull/3517)) through `HostPolicy`, and cfg-gated Win32 screen-size queries so ultrawide tests link on Linux (@tckqt [#4702](https://github.com/skuza-oss/vodka/pull/4702)).

## 0.8.1 - Launcher startup crash fix with mod proxies and native Ultrawide Auto resolution

**Upgrade from v0.8.0.** Keep your shader cache. Zero shader or runtime changes (all 25,904 verified programs and existing driver pipelines stay 100% warm).

### Launcher hotfixes
- **Ignore stray game mod proxy DLLs on Windows startup:** Restrict `vodka-launcher.exe` DLL loading strictly to Windows `System32` (`/DEPENDENTLOADFLAG:0x800` and process-local `SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32)`) so third-party proxy DLLs such as `winmm.dll` (language patches, ViceHook, older unlockers) sitting beside `vodka.exe` no longer crash the launcher on startup, while child `vodka.exe` keeps normal DLL search so mods continue to work.
- **Keep native resolution for Auto + Ultrawide:** Stop forcing `LARP_RESOLUTION=3440x1440` when **Resolution** is set to **Auto** and **Ultrawide** is enabled on displays such as `3840x1600`, `5120x2160` and `5120x1440`, restoring native ultrawide output and `uw-options.ini` settings alongside matching VRAM estimates and resolution previews.

## 0.8.0 - Major CPU and VRAM gains, AMD RDNA 4 crash fixes, redesigned launcher and overlays

**Upgrade from v0.7.7.** Keep your shader cache. Across all 25,904 verified programs, 194 NVIDIA shader outputs (99.25% unchanged) and 9,073 to 9,863 AMD shader outputs (61.9% to 65.0% unchanged, due to the global AMD plain-branch terrain fix and ray-query hit guards) differ from v0.7.7, so compatible cached translations and driver pipelines stay reusable. Allow a brief first-launch pass to prepare the changed shaders and 13 updated ray-query replacement shaders.

### Launcher, overlays and controls
- Press **F9** for the redesigned compact translucent performance overlay: displayed FPS is the hero readout with real FPS beside it when Frame Generation is active, and both Compact and Full modes include a smoothed 12-second color-highlighted frame-time graph.
- Press **F10** for the compact translucent mouse-friendly in-game settings overlay (with TrueKeys and Alt-key mouse-capture fixes) to switch between **Graphics**, **Display**, **Controls**, **Key bindings** and **Advanced**. Adjust **Overlay Opacity** (`40%` to `100%`, default `80%`, alpha-blended across SDR, HDR10, scRGB and DLSS Frame Generation with smooth rounded corners), **F9 Position** (all four corners), and **F10 Size** (`75%` to `115%`) live under **Display**. Low-opacity text contrast and glyph backing now scale cleanly with **F10 Size**, **F9** stays visible whenever it does not overlap **F10**, and performance advice waits one extra sample at the frame cap before warning of a CPU or GPU bottleneck; press **F11** to dismiss warnings.
- On Windows, warn when the launcher and selected VODKA core come from different builds so portable updates offer a one-click switch to the matching bundled core (or keep a custom core) before automatic runtime installation, and clarify shader preparation CLI mismatch errors and navigation paths across all 13 locales.
- The redesigned single-window launcher opens with VODKA branding, the Dawn startup splash, and six distinct themes (**VODKA**, **Obsidian**, **Paper**, **Vice**, **Ocean** and one more) synced with the window chrome and in-game overlays across all 13 locales. Find resolution and HDR in **Settings → Display** and game, save and cache paths in **Settings → Launcher → Folders**.
- Profile JSON imports now name profiles from the JSON `"name"` field when present and report the exact invalid field and rejected value when validation fails. User-facing window titles and runtime messages now consistently display **VODKA**.
- In **Settings → Graphics**, choose **Console quality** (Series S, Series X or PS5 Pro) independently of the **Quality preset** (Max FPS, Performance, Balanced or Quality). **Undo** restores only the settings affected by the last console profile or preset change in the current session.
- Settings pages use one layout: presets on top, all settings below and an info panel that says what the selected setting does to FPS, VRAM and input lag. Open the **VRAM** card to see what uses the most and jump to that setting. **Trim to fit** appears when the total is too high.
- See the installed version and check for updates at the bottom left on every page.
- Automatically install missing runtimes recommended for your GPU. Review optional downloads and repair existing files under **System → Runtimes**.
- On Windows, **Auto** resolution accounts for the primary monitor and console profile. When reducing draw distance, keep object LOD at or above 0.5 unless the game already uses a lower value. Add a **120 FPS** cap.
- Pass `--console` to offline shader preparation so Series S prepares the same pipelines it uses in game. Clear stale frame generation overrides on Linux. At startup, rotate `launcher.log` to `launcher.log.1` when it exceeds 5 MiB.
- Add Windows checks for DXR and the page file under **System → Health → PC recommendations**, with an undoable NVAPI repair. Fix a false shader warning ([#3733](https://github.com/skuza-oss/vodka/issues/3733)) and show the exact `shader-replace` folder next to the selected executable when files are missing (@HombaGay420 [#3806](https://github.com/skuza-oss/vodka/pull/3806)).
- Accept verified mirror redirects to `lucia.st` ([#2490](https://github.com/skuza-oss/vodka/issues/2490)) and fall back to the matching GitHub release archive and checksums if a mirror update times out or fails (@HombaGay420 [#3956](https://github.com/skuza-oss/vodka/pull/3956), [#3937](https://github.com/skuza-oss/vodka/issues/3937)). Compare prerelease versions correctly so the launcher can update from a prerelease to the corresponding stable release. Handle UTF-8 byte order marks in launcher files.
- Map the exact center value of 128 to zero on both DualSense and DualShock 4 sticks over USB and Bluetooth. Return map navigation to the keyboard on a new key press after moving the mouse (@HombaGay420 via VGLALALA / @ddxsuperman [RDNA #323](https://github.com/VGLALALA/vodka-rdna/pull/323), [#4179](https://github.com/skuza-oss/vodka/issues/4179)).

### VRAM estimates and the Last run badge
- Show estimated VRAM use as a range rounded to one decimal place. The launcher and in-game advisor share a calibrated model in `vram-model.json`. It uses separate pool sizes for budgets below 10 GiB and budgets of 10 GiB or more.
- Account for internal and output megapixels separately. Adjust estimates for Ray Reconstruction, Frame Generation, Frame Warp, neural rendering, PS5 Pro detail, texture quality and AMD RDNA.
- For a matching GPU and settings, the **Last run** badge uses `vram-observed.json` to show measured peak usage against the available budget and whether the game encountered memory pressure.

### Ray-traced reflections, lighting and sharpening
- Turn `LARP_PINGPONG_EXCHANGE` off by default to fix doubled, smeared or ghosted reflections on NVIDIA Wave32 since v0.7.2 and the `CS_IrradianceCache_Shade` slowdown (@HombaGay420 [#2835](https://github.com/skuza-oss/vodka/pull/2835), reports [#2264](https://github.com/skuza-oss/vodka/issues/2264), [#2222](https://github.com/skuza-oss/vodka/issues/2222), [#2662](https://github.com/skuza-oss/vodka/issues/2662), [#2789](https://github.com/skuza-oss/vodka/issues/2789) and [#2185](https://github.com/skuza-oss/vodka/issues/2185)). Prevent `coalesce_exchanges` from moving `ReadOnly` loads ahead of a barrier.
- Restore light from distant streetlamps by sampling their profiles as cube arrays (PandaChanMan). Fix black squares in sunlight with corrected tile packing (nerofrizzy/Whiskey) and sun-shadow atlas sampling. Correct how underwater volumetric lighting divides work across columns (larp-more-better via recompdev/tequila).
- Preserve bright HDR highlights and bloom with RCAS and CAS. Add selectable **NVIDIA Image Scaling** (NIS) sharpening in linear HDR, including support for FSR without double sharpening.
- Correct Format 26 (`R11G11B10_FLOAT`) alias-pool accounting to prevent blue or cyan artifacts. Check overlapping tiled resources and synchronize reads and writes when textures share memory across formats (recompdev/tequila, ka1qux/Clancy and nerofrizzy).
- Resolve FSR inputs and finish mask copies before transitioning resources. Restore their previous states even when a dispatch fails or is skipped. Thanks to VGLALALA (@ddxsuperman) for [#3606](https://github.com/skuza-oss/vodka/pull/3606).
- Keep hair shadow sampling local to each NVIDIA Wave32 half while preserving the final reductions (motixo [#1850](https://github.com/skuza-oss/vodka/pull/1850)).
- Apply the AMD plain-branch rewrite (`br i1 (xor i1 c, true)` → swapped targets) across all AMD shaders to fix black terrain and stretched mud/ground geometry on RDNA GPUs while leaving NVIDIA unchanged (@silverspell03 [#3969](https://github.com/skuza-oss/vodka/pull/3969)).
- Guard all DXR committed-triangle ray-query getters behind `COMMITTED_TRIANGLE_HIT` in both the shader translator (slashkeyvalue via `vodka-rdna` / @ddxsuperman, ported by FrancescoGrazioso in [#2060](https://github.com/skuza-oss/vodka/pull/2060)) and across all 13 affected replacement compute shaders (38 sites, expanded from Vados2343 [#3699](https://github.com/skuza-oss/vodka/pull/3699) and LiquidChrist's RGD analysis) to prevent AMD RDNA 4 out-of-bounds ray-query GPU hangs and device losses.
- Fix dark, gray or patchy reflections in bathroom and full-length mirrors on NVIDIA and AMD when split lighting is on. The lighting and Phase 11 splits are enabled by default, and the mirror's temporal filter weights now carry over to the context that resolves it in the 2-way, 3-way and 4-way splits (@CHampppppppp [#3543](https://github.com/skuza-oss/vodka/pull/3543), report [#3270](https://github.com/skuza-oss/vodka/issues/3270)).

### DLSS 5 (openNR) and Frame Generation
- Restore openNR with native 2× DLSS Frame Generation on RTX 40. The guard checks the requested and active frame counts. With MFGUnlocker at 3× or 4×, openNR stays paused to avoid a known GPU hang (@HombaGay420 [#3790](https://github.com/skuza-oss/vodka/pull/3790), [#2435](https://github.com/skuza-oss/vodka/issues/2435) and [#3756](https://github.com/skuza-oss/vodka/issues/3756)). Return `nr/timing.rs` GPU timing logs to `DEBUG`.
- Use native DLSS Frame Generation on RTX 50 and native 2× on RTX 40 without loading MFGUnlocker. On RTX 20/30, choosing the INT8 path sets `LARP_DLSS_INT8_FG=1` without loading the unlocker ([#3798](https://github.com/skuza-oss/vodka/issues/3798)). Warn before launch when the combination will pause openNR ([#3797](https://github.com/skuza-oss/vodka/issues/3797)).
- On RTX 20/30, load DLSS Frame Generation with the game when **Unlock frame generation** or DLSS INT8 is selected, even while frame generation is off, so you can turn it on in **F10** without a restart. The launcher now includes the packages this needs in the recommended runtimes. If openNR is on and DLSS Frame Generation is not selected, the unlocker stays out. Switching to or from XeSS still needs a restart.
- **F10** now says when the selected frame generation cannot run and tracks actual live generation across DLSS, FSR and XeSS (clearing stale observations on pause, focus loss, resize or XeSS status errors). The row shows a warning such as **Restart required**, the info panel explains the reason and names a generator that works now, **Auto** shows the generator it uses, and a rate above the supported maximum shows the rate that really runs.
- Show the Frame Generation provider and estimated multiplier in the full F9 overlay. Stop Reflex sleeps and markers when Reflex is off. Delay recreating an unused DLSS Super Resolution standby while Ray Reconstruction is active (@Foam0 [#3238](https://github.com/skuza-oss/vodka/pull/3238)). Serialize the Ray Reconstruction conversion root signature on the host so Ray Reconstruction initializes cleanly under Proton (@hodenbaer [#4047](https://github.com/skuza-oss/vodka/pull/4047), [#4041](https://github.com/skuza-oss/vodka/issues/4041)).

### Runtime stability and memory
- Under Wine and Proton, prepare streamed texture views before use and synchronize ray-tracing acceleration structure copies to help prevent reported NVIDIA GPU hangs (@ddm-j and @vanya890, ported by XmYx in [#2424](https://github.com/skuza-oss/vodka/pull/2424)). Prefer the game window when creating the swap chain so tiny 1x1 native overlay or trainer windows cannot cause a white screen at startup (@HombaGay420 [#3996](https://github.com/skuza-oss/vodka/pull/3996), [#3989](https://github.com/skuza-oss/vodka/issues/3989)).
- Split oversized indirect trail and scattering dispatches so indirect compute work stays within D3D12's 65,535-group limit (@Vukolak, @CoverRat and @mirjomi [#4224](https://github.com/skuza-oss/vodka/pull/4224)) and flush pending barriers before recording indirect clamps (recompdev/tequila). Repair incomplete streamed 2D textures on complete reads (@Htaie [#4020](https://github.com/skuza-oss/vodka/pull/4020)), preserve unused descriptor ranges across bundle refills (@Htaie [#4007](https://github.com/skuza-oss/vodka/pull/4007)), identify comparison samplers via filter reduction bits for mip bias (@akaydesu [#4160](https://github.com/skuza-oss/vodka/pull/4160)), and retry failed zlib DirectStorage reads (up to 4 MiB) without the Windows file cache before falling back to buffered reads (@faisalkindi, recompdev/tequila [#8](https://github.com/recompdev/tequila/pull/8)).
- Fix the draw-record pool exhaustion crash at `+0x4f3fc13`. Expand the pool to 40,000 records and redirect overflow writes to thread-local scratch space. An affected draw may temporarily lack textures until its record is rebuilt (@sanleesam [#3802](https://github.com/skuza-oss/vodka/pull/3802)).
- Release idle sharpening textures when sharpening is disabled. For Frame Warp, this covers only the output, margin and distortion-field textures (@NebulaeTUT [#3741](https://github.com/skuza-oss/vodka/pull/3741)). Detect NVIDIA DXCache folders relocated through junctions or symbolic links (@HombaGay420 [#3816](https://github.com/skuza-oss/vodka/pull/3816)).
- Evict unmapped placed textures in batches to prevent memory buildup and stale texture flashes on long drives. Keep resources alive through pending work, retire slots in stages and clamp direct compute dispatches to 65,535 groups per axis (recompdev/tequila and larp-more-better).
- Use smaller geometry allocations on tight budgets. Correct ray-tracing spill handling and prevent traces from using unsubmitted acceleration structures (@necrobytes [#3295](https://github.com/skuza-oss/vodka/pull/3295)).
- Improve scratch reuse, 3D mip sizing, VRAM budget tracking, frame pacing and pipeline stall reporting (@andrewpozdnakov7-jpg, @hodenbaer and @Kal0s-design in [#3546](https://github.com/skuza-oss/vodka/pull/3546), [#3680](https://github.com/skuza-oss/vodka/pull/3680), [#3555](https://github.com/skuza-oss/vodka/pull/3555), [#3674](https://github.com/skuza-oss/vodka/pull/3674), [#3584](https://github.com/skuza-oss/vodka/pull/3584) and [#3685](https://github.com/skuza-oss/vodka/pull/3685)).
- Group command recording and close command lists on worker threads. Reuse descriptor and pipeline lookups, keep texture updates from invalidating unrelated buffer caches and refine worker scheduling (@andrewpozdnakov7-jpg [#3579](https://github.com/skuza-oss/vodka/pull/3579)). Reduce redundant DirectStorage wakeups and update Opus and XMA decoding.
- Major CPU, streaming and VRAM optimization pass: parallelize subrender lighting and post-pass splits with per-role viewport isolation and scene-UAV tracking (@uttogg [#3051](https://github.com/skuza-oss/vodka/pull/3051), @iPixzl [#3186](https://github.com/skuza-oss/vodka/pull/3186)), replace global descriptor-table mutex stalls with per-block RwLocks, batch promoted descriptor reads, optimize `WaitOnAddress` heap gates, list reset/translation, AVX2 SafeCopy/Opus SILK, and add adaptive NVAPI Reflex low-latency pausing when CPU-bound (`NvAPI_D3D_GetLatency`). Add single-pass CPU-readable mip-0 detiling and direct plain-file DirectStorage reads into held mip buffers (EmanuelErnesto, [larp-more-better #219](https://github.com/larp-more-better/larp-more-better/pull/219), GPL-3.0-or-later), per-slice mask tracking for streamed mip completions (@fantastic-candy [#2764](https://github.com/skuza-oss/vodka/pull/2764)), shared 4 KiB pager slot protection during pending DirectStorage writes (@v8816 [#4232](https://github.com/skuza-oss/vodka/pull/4232)), recycled `HostList` reset fast path and clean submission ranges (@lixonik [#4111](https://github.com/skuza-oss/vodka/pull/4111)), submission list reservation fix (@akaydesu [#4159](https://github.com/skuza-oss/vodka/pull/4159)), bounded 1,024-shard `texture_layout` CPU cache (joshdude/[PengVIn](https://git.gtahub.st/joshdude/PengVIn), GPL-3.0-or-later), re-entry-safe shadow refresh scratch reuse and fast range hashing (@Finesse9x [#4270](https://github.com/skuza-oss/vodka/pull/4270)), atomic descriptor-teardown registry filtering with overlap-safe claims (@QuantumOracle [#4088](https://github.com/skuza-oss/vodka/pull/4088)), and warm startup pipeline worker scaling (@liandraraiane [#2997](https://github.com/skuza-oss/vodka/pull/2997)). Add VRAM-aware copy-slab retirement, 2 MiB ray-tracing slabs, lazy depth-plane twins, small-buffer packing and faster VRAM pressure recovery.

### Preparation and diagnostics
- Skip previously prepared pipelines only after a driver cache check succeeds. Reuse shader validation across GPU profiles and limit lockfile hashing to shader dependencies. Release builds check shader keys and the replacement pack checksum. Trim large clean file-backed scan working sets once under RAM pressure during offline preparation so 16 GB and 32 GB systems avoid false `COMPILE_LIMIT` throttling.
- Improve GPU residency and allocation diagnostics (@icalx212 [#3693](https://github.com/skuza-oss/vodka/pull/3693)). Clarify the `LARP_FRAME_RATE=0` warning to document the valid 1 to 1000 FPS range. Release telemetry and experiments with asynchronous texture uploads, scoped barriers, heap placement and ray-tracing allocation remain opt-in.
- On Linux, check PCIe link width, upstream bridge width and CPU-visible VRAM (Resizable BAR) per supported GPU under **System → Health**, and strip ANSI formatting from launcher log search, highlighting and copied text while preserving raw diagnostic logs (adapted from joshdude/[PengVIn](https://git.gtahub.st/joshdude/PengVIn), GPL-3.0-or-later).
- Collect DRED breadcrumbs and page-fault reports once across generic GPU removal, relay-fence, DLSS/FSR Frame Generation and DLSS Neural Rendering failures without losing the removal reason or active submission lists when several threads fail together. Distinguish prebuilt vs title ray-tracing compactions and report free space per placed-buffer heap kind in memory summaries, and distinguish queue vs post-resume gaps in deferred-list traces (@YusufDemirtasGit [#3716](https://github.com/skuza-oss/vodka/pull/3716)).
- Align Streamline Reflex with NVIDIA's SDK, Tequila (`0704de8a`, `cbae3edd`) and LarpCity (`#4643`). Default `use_markers_to_optimize` off (`LARP_SL_REFLEX_MARKERS_OPT=1` opts in), end RenderSubmit before blocking flip-pacing waits, tightly bracket DXGI `Present()` with `PresentStart`/`PresentEnd`, rebase per-event-kind flip deadlines on missed blocking waits (`LARP_FLIP_REBASE=0` disables), and add opt-in missed frame-cap tick recovery on short waits (`LARP_FRAME_CATCH_UP=1`, @HombaGay420 and @iGlideForever [#4108](https://github.com/skuza-oss/vodka/pull/4108)). In the default `LARP_SL_REFLEX_SLEEP=auto` mode, bypass `slReflexSleep` during unlocked DLSS Frame Generation unless the Streamline limiter (`LARP_SL_REFLEX_LIMIT`) is active. Set `LARP_SL_REFLEX_SLEEP=1` to force sleep or `=0` to disable it. Add opt-in `RUNTIME_ONLY` diagnostics `LARP_SL_REFLEX_LIMIT`, `LARP_REFLEX_WITH_XEFG`, `LARP_PRESENT_MAX_INFLIGHT` and `LARP_D3D12_BG_MODE`, and surface significant Reflex sleeps and mismatch counters at `INFO`.

## 0.7.7 - Shareable profiles, Photo Mode PNGs and GPU-specific shader caching

**Upgrade from v0.7.6.** Keep the cache and allow one shader translation pass, pipeline preparation and a startup manifest refresh. VSH5 translations use new keys. Compatible driver PSO blobs remain reusable. With matching verified GPU profiles, future releases can keep unchanged shader outputs warm. Water replacements, pixel discard cleanup and Radeon translation changes can require new pipelines.

### Launcher, controls and captures
- Create, rename, switch, import and export settings profiles. Preserve local paths and DLC choices across profiles. Add profile strings in 13 locales (@kenmadev [#521](https://github.com/skuza-oss/vodka/pull/521)). Clarify preparation, texture bias, decoration, streaming and VRAM guidance.
- Log driver versions per adapter, query live Windows GPU scheduling status (@PowerGame2002 [#3192](https://github.com/skuza-oss/vodka/pull/3192)) and retry a reset update connection once before reading the body (@HombaGay420 [#2283](https://github.com/skuza-oss/vodka/pull/2283)).
- Tune sensitivity and response curves for each stick (@60un [#2812](https://github.com/skuza-oss/vodka/pull/2812)), respect Windows button swapping (@Kal0s-design [#1994](https://github.com/skuza-oss/vodka/pull/1994)) and correct XMA quantization extension bounds and accumulation (@blurzzd [#1020](https://github.com/skuza-oss/vodka/pull/1020)).
- Save full-resolution SDR PNGs from Photo Mode, including HDR10 conversion (@itzdaimy [#1756](https://github.com/skuza-oss/vodka/pull/1756)). Correct non-16:9 phone photo and thumbnail pitch (Aintor, [RDNA #118](https://github.com/VGLALALA/vodka-rdna/pull/118)).

### Translation, lighting and preparation
- Unify host and translator policy and effective settings for preparation and Play. Add checked per-profile output digests adapted from ka1qux / Clancy. Skip nested output during discovery (@fantastic-candy [#3028](https://github.com/skuza-oss/vodka/pull/3028)), distinguish cache activity in the startup banner and journal interrupted offline and startup PSO work (issue [#3182](https://github.com/skuza-oss/vodka/issues/3182)).
- Share water transmission code across the full grid and local-light tiles (@Elijah-J [#2585](https://github.com/skuza-oss/vodka/pull/2585)). Deduplicate pixel discards with identical conditions (@cesar51 [#2512](https://github.com/skuza-oss/vodka/pull/2512)). Retry over-budget root signatures one stage at a time where possible (@HombaGay420 [#2810](https://github.com/skuza-oss/vodka/pull/2810)). Extend coverage for the existing sun-tile guard (@ripsnortntear [#2571](https://github.com/skuza-oss/vodka/pull/2571)).
- Mask Wave32 pixel lane IDs on wider waves (popgirl993 via @LiquidChrist [#2573](https://github.com/skuza-oss/vodka/pull/2573)). Narrow the tinted-glass exception (@LiquidChrist [#1928](https://github.com/skuza-oss/vodka/pull/1928), EdouardSence [RDNA #87](https://github.com/VGLALALA/vodka-rdna/pull/87)). Skip empty joins by default on native AMD (Aintor / cool_fox, [RDNA #164](https://github.com/VGLALALA/vodka-rdna/pull/164)). Keep loop-exit and first-lane experiments opt-in (Aintor's [RDNA #159](https://github.com/VGLALALA/vodka-rdna/pull/159) proposal and cool_fox).
- Keep native rendering within stock host buffer budgets (@hodenbaer [#2451](https://github.com/skuza-oss/vodka/pull/2451)). Make lighting and Phase 11 splitting opt-in as a reflection mitigation (@HombaGay420 [#2751](https://github.com/skuza-oss/vodka/pull/2751), reports [#2696](https://github.com/skuza-oss/vodka/issues/2696) and [#2862](https://github.com/skuza-oss/vodka/issues/2862)). Add an optional fixed instance-list guard (@sanleesam [#3217](https://github.com/skuza-oss/vodka/pull/3217), report [#2700](https://github.com/skuza-oss/vodka/issues/2700)).

### GPU memory, pacing and stability
- Compact eligible prebuilt BLAS on native NVIDIA by default (ka1qux / Clancy), including eligible leased non-updatable compactable title BLAS spills. Track RT memory and use dedicated 4 MiB RT slabs. Release stale RT tables and streamline geometry retirement (@fantastic-candy [#2892](https://github.com/skuza-oss/vodka/pull/2892), [#2844](https://github.com/skuza-oss/vodka/pull/2844)). Retire late alias views (@hodenbaer [#1532](https://github.com/skuza-oss/vodka/pull/1532)).
- Replace bump-only 16 MiB copy slabs with slot-reusing 4 MiB producer-segregated slabs (`LARP_COPY_SLAB_REUSE`), GPU zero-fill on reuse, fence-retired freed slots, and dynamic per-bin `Bind` spare caps (`32 MiB` on tight cards) with two-window cold trimming. Isolate 16 MiB `CardGeometryTiles` heaps and 32 MiB small card heaps, unmap over-budget sparse tiles at 0.5 s, add elastic pager shrink ([#3521](https://github.com/skuza-oss/vodka/pull/3521)) and bounded pager refusal backoff, and allow opt-in AMD tiled aliasing (`LARP_ALIAS_SHARE=1`).
- Keep owned resources alive through delayed barriers and release recordings outside locks. Saturate subresource ends and validate cube ranges (mynzjerko and MrEikka / jaxe via ByBogdy). Reclaim descriptor snapshots and staging slots (@fantastic-candy [#2886](https://github.com/skuza-oss/vodka/pull/2886), [#2855](https://github.com/skuza-oss/vodka/pull/2855)).
- Use absolute frame-cap deadlines, fence frame-generation inputs, defer retirement after disabling FG (@fantastic-candy [#2918](https://github.com/skuza-oss/vodka/pull/2918)), recover XeSS, XeFG and Reflex state, and fence Frame Warp timing. Guard Neural Rendering sessions, GPU headroom and direct mode (report [#3123](https://github.com/skuza-oss/vodka/issues/3123)).
- Collect device-removal details without blocking a failed signal path (@HombaGay420 [#2752](https://github.com/skuza-oss/vodka/pull/2752)). Harden heap-corruption logging, spatial audio fallback and controller diagnostics.

### CPU, textures and storage
- Optimize CPU draw, descriptor, command-list, upload and audio hot paths (Waves 1-3 + LLVM PGO release build): L1 `StagedMemo`, batched stripe table snapshots, `TransientTableCache`, `FlatBundleCache`, `BundleRecordCache`, static-only Root Signature 1.1 `Sent` invalidation, empty thin-list short-circuit, ordered mixed barrier coalescing, restored async-compute overlap, single-flush `CopyBatch` / `CardClock`, adaptive `sendprep` splitting, batched texture descriptor remakes, persistent plain-ZLIB DirectStorage decode store (8 GiB cap), AVX2+FMA DSP convolver/FFT, `larp-opus` AVX2 RTCD, and 64-bit XMA SIMD decoding.
- Spread aligned texture reads across workers (ending3729 [RDNA #99](https://github.com/VGLALALA/vodka-rdna/pull/99)). Drain pending uploads in order (report [#2612](https://github.com/skuza-oss/vodka/issues/2612)), rotate texture checks and honor secondary sampler bias (@ilovetoscam [#1099](https://github.com/skuza-oss/vodka/pull/1099)). Reduce heap-range lock contention and cache per-list descriptor lookups.
- Account for uploads during preparation, streamline fixed-size command recording and batch adjacent DirectStorage writes (@fantastic-candy [#3009](https://github.com/skuza-oss/vodka/pull/3009), [#2737](https://github.com/skuza-oss/vodka/pull/2737), [#2826](https://github.com/skuza-oss/vodka/pull/2826)). Group scans, evict decoded data outside locks, retry allocation and retain scratch across bursts. Skip empty XMem clears.
- Trim idle bind and indirect buffers, reserve room on constrained cards and add optional copy slab bins (@likecrank-dotcom [#2008](https://github.com/skuza-oss/vodka/pull/2008)), CBV scratch reuse (@hodenbaer [#2469](https://github.com/skuza-oss/vodka/pull/2469)) and asynchronous command-list close.

Thanks to VGLALALA (@ddxsuperman) for maintaining [vodka-rdna](https://github.com/VGLALALA/vodka-rdna) and sharing the texture, capture and shader work above.

### RTX 3070 8 GB verification (Windows, driver 621.47, 6C/12T CPU)
- **VIrage `vodka-gate` (`1080q-60`, Series S, indoor shadows + downtown + 180 km/h `fast-drive`, clean mod-free PGO binaries, `shader_misses=0`):**
  - `first house`: **41.04 FPS** vs 38.58 FPS (**+6.4%**), 0 hitches >= 50 ms.
  - `city downtown`: **40.34 FPS** vs 37.88 FPS (**+6.5%**), p99 **35.74 ms** vs 36.87 ms, 0 hitches >= 50 ms.
  - `fast-drive` (180 km/h): **36.78 FPS** vs 32.55 FPS (**+13.0%**), p99 **42.88 ms** vs 59.20 ms (**-27.6%**), hitches >= 50 ms **10** vs 135 (**-92.6%**), hitches >= 100 ms **0** vs 6, worst frame **74.2 ms** vs 3,410.7 ms.
  - VRAM: `card_mb` median **5,655 MB** vs 6,572 MB (**-917 MB**), `Copies` peak **746 MB** vs 1,194 MB (**-448 MB**), `RayTracing` peak **391 MB** vs 729 MB (**-338 MB**), `Bind` peak **136 MB** vs 232 MB (**-96 MB**), **0 VRAM pressure events** (`+438 MB` min headroom vs 11 pressure events / `-56 MB` in v0.7.6).
- **Separate visual + MP4 video gate (`vodka-gate` + `vodka-rain-gate`, `shader_misses=0`):** Confirmed lit bathroom mirror reflections, clean open-water transmission (`#2585`), sharp highway signs (`#1099`), clean overcast rain reflections, and zero VRAM-full banner during downtown and fast-drive runs.

## 0.7.6 - Driving texture streaming & freeze fix, promoted-cache hardening, SMT/hybrid audio hardening, Auto Perf Alerts & stability fixes

**Upgrading from v0.7.2, v0.7.3, v0.7.4, or v0.7.5?** Keep your existing shader cache. v0.7.6 preserves **100% of existing CPU VSH5 shader translations and cached PSO blobs** with **zero full shader rebuild**.

### Driving texture streaming & freeze fix (`#1896`)
- **Stop fast-driving freezes and late texture pop-in without disabling deferred lists:** Fix CPU oversubscription and priority starvation between `subrender`, `larp-list-*` translators, `pipeline::make`, and DirectStorage/mip/texevent streaming workers on 6C-12T CPUs (and eliminate `LARP_DEFER_LISTS=0` workarounds).
  - Add Dekker-epoch priority inheritance in `pipeline::make` so requested pipelines run promptly without stranding compiler threads at elevated priority.
  - Elevate `Rewriting` writers in `thin.rs`, demote excess and external-queue translators, add copy/compute queue fairness, and add an opt-in topology-gated streaming-pressure shedding mode (`LARP_THIN_STREAM_YIELD=1`, off by default after VIrage A/B testing showed default-off delivers +7.2% `fast-drive` FPS and -41% severe hitches without extra RT/Bind VRAM retention).
  - Add urgent DirectStorage reader boost, bounded Win32 error 1450 retry, and decoded-cache reclamation under memory pressure. Thanks to [@Elijah-J](https://github.com/skuza-oss/vodka/pull/2619).

### CPU prep & frame-pacing overhaul (PIX-guided, zero shader rebuild)
- **Non-blocking async logger (`logging.rs`, `crash.rs`, `threads.rs`):** Move log formatting and stderr/file writes off the frame submission thread onto a bounded background drainer (`LARP_SYNC_LOG=1` to revert), with clean shutdown flush hooks across title exits and lock-free file-first SEH crash draining so console/file I/O stalls no longer hitch gameplay.
- **Bulk heap upload staging, pre-warmed query chunks & batched GPU detiling (`heapfeed.rs`, `query.rs`, `detile_gpu.rs`):** Stage sharded heap writes through a 256 KiB cached-RAM buffer into single contiguous write-combined copies, pool and reset D3D12 query chunks instead of creating/destroying resources mid-frame, and batch non-overlapping GPU detile dispatches with hoisted PSO/root-signature binding (`VODKA_BATCH_DETILE=0` kill-switch).
- **Coalesced copy-queue batches & lower submit-thread overhead (`host.rs`, `sendprep.rs`):** Coalesce upload copy batches within each submission phase, expand per-list held/used texture tracking caches (`HELD_LATELY` 2-way 128-slot, `USED_LATELY` 32-slot), gate diagnostic-only `sendprep` post-checks, and keep deferred command-list close as default (`LARP_DEFER_CLOSE=0` for eager close).
- **Faster promoted descriptor & raw SRV reuse (`draw.rs`, `descriptor/stage.rs`, `texevents.rs`):** Cache constant-record raw buffer SRVs with publication-aware placeholder retries, upgrade `PromotedStageCache` to 64 two-way MRU sets with live-prefix copies, and use inline `SmallVec` bundle cache keys to cut translator CPU overhead.

### HDR picture settings
- F10 now keeps core display, upscaling and performance settings on **Picture** and groups HDR, camera, screen effects, title render options and overlay settings on **HDR & FX**.
- Adjust **HDR peak brightness** (`hdr_peak_brightness`, 400 to 4000 nits), **black level** (`hdr_black_level`, 0 to 100), **brightness** (`hdr_brightness`, 0 to 100) and **HUD brightness** (`hdr_paper_white`, 80 to 500 nits) in `settings.ini`, the launcher or **F10 → HDR & FX**. F10 changes apply immediately. The launcher includes all 13 translations and dims the sliders while HDR10 is off. Thanks to [@somacoder](https://github.com/skuza-oss/vodka/pull/1287) for the controls and startup refresh.
- To address dim HDR at startup, the game receives a one-frame black level adjustment after the world starts drawing. Set `LARP_HDR_REFRESH=0` to disable it. The launcher clears inherited `LARP_HDR_PAPER_WHITE` values, so use the HUD brightness slider there.
- Thanks to [@hodenbaer](https://github.com/skuza-oss/vodka/pull/1538) for keeping paper white out of the pipeline cache identity. We extended this to `LARP_HDR_MAX_NITS` and `LARP_HDR_REFRESH`. These controls require no shader or PSO rebuild.

### Rendering, descriptor & GPU memory hardening
- **Fix 8 GB VRAM spill when using DLSS Ray Reconstruction (`dlss.rs`, `overlay/advisor.rs`):** On GPUs under 10 GiB DXGI budget (or under 1 GiB free budget), automatically release the fallback DLSS Super Resolution feature after 3 seconds of steady Ray Reconstruction instead of keeping both SR and RR permanently resident after pause-menu or cutscene fallbacks (with a 15-second thrash backoff, plus `LARP_DLSS_KEEP_SR=1|0` override). Also log a neutral startup/alert `config_fit` line in the runtime log to make VRAM budget triage instant.
- **Eliminate multi-second in-world NVIDIA DXCache freezes (`drivercache.rs`, `pipeline/make.rs`):** Warm-map and trim NVIDIA's driver shader cache at startup so the first uncached in-world pipeline no longer triggers a 4 to 12 second lazy DXCache mapping freeze during gameplay, wake the trimmer proactively, and bound in-world waits for uncached non-cull graphics pipelines while keeping startup and culling waits exact.
- **Fix split-lighting striping, banding, Phase 11 RT flag leak, and LPT wait convoys (`#2784`):** Default split-lighting sync to `Past46`, restore Part A2's retail `dil` predicate without clobbering B/C's `rdi`, clear Phase 11 Part A's leaked `gctx+0x1237c` RT-active flag, and schedule lighting producers ahead of Part C in both 4-way and 3-way modes to fix striping and banding over lit surfaces and prevent LPT wait convoys (`#2676`, `#2704`, `#2747`; may also address missing sunlight/shadows reports `#2690`/`#2820`/`#2696`, pending confirmation). Thanks to [@lixonik](https://github.com/skuza-oss/vodka/pull/2784).
- **Apply sun-tile unpromoted compute guard across all GPU vendors (`#2571`):** Remove the NVIDIA-only gate on the two 16x16 sun-tile compute shaders (`2f03a2df10503cef`, `9991e29feaa26e3e`) to address sun-tile black blocks on AMD and Intel GPUs (`#2516`, `#2436`, `#2206`) while leaving NVIDIA byte-identical (AMD and Intel translate those two compute shaders once on first launch). Thanks to [@ripsnortntear](https://github.com/skuza-oss/vodka/pull/2571).
- **Series S default Quality upscaler mode:** Default Series S `Auto` upscaling to **Quality** (2/3 scale, giving exact `1280x720` internal rendering at `1920x1080`) across DLSS, FSR, and XeSS while keeping strict 16-pixel reflection-buffer alignment (`#807`), explicit Performance (`960x544`), Series X defaults (`1920x1088` at 4K), and native TAAU unchanged.
- **Fix promoted-stage descriptor cache poisoning (`draw.rs`, `descriptor/host.rs`):** Never cache recoverable fallback placeholders, refused/gone views, or unready first-bind raw buffer SRVs in `table_srv_slot_cache` or `LARP_PROMOTED_STAGE_CACHE`, while keeping intentional descriptor-defined nulls fast. Synchronize dynamic descriptor accounting under the allocator lock, eliminate oversized bundle reservations, and add atomic peak-slot telemetry.
- **Descriptor & memory stability fixes:** Return unused held descriptor slots on batch completion (thanks to [@Anon0ne](https://github.com/skuza-oss/vodka/pull/2453), [#2454](https://github.com/skuza-oss/vodka/pull/2454)), clear stale descriptor table entries safely on release (thanks to [@BUZZARDGTA](https://github.com/skuza-oss/vodka/pull/2414)), harden host lease/pool lifetime and zero-DXGI-budget pressure guards (thanks to [@Vikitore11](https://github.com/skuza-oss/vodka/pull/2329), [#2327](https://github.com/skuza-oss/vodka/pull/2327), and [@HombaGay420](https://github.com/skuza-oss/vodka/pull/2311)), and add opt-in Wine/RADV command-allocator retirement (`LARP_ALLOCATOR_RESETS`, off by default on Windows; thanks to [@DevilRange](https://github.com/skuza-oss/vodka/pull/2375)).

### SMT & hybrid CPU audio hardening (`#416`)
- **Keep audio workers off E-cores and EcoQoS throttling:** Bind `larp-apu-*`, `larp-dsp-*`, and `larp XMA decoder` threads to fast/P-cores (`LARP_AUDIO_CORES=fast|primary|all`), apply Windows EcoQoS opt-out to audio pools and title `TIME_CRITICAL` audio threads, and size `Pool::Dsp` by physical fast core count to reduce wakeup contention on 6P+8E and 8C/16T CPUs. Add opt-in `LARP_AUDIO_MMCSS=1` (off by default to prevent hybrid/6C priority inversion, while preserving existing XMA `LARP_AUDIO_PRIORITY` behavior).

### Auto Perf Alerts (`F11`) & live `Limiter:` advisor
- **Live bottleneck & memory alerts:** Add an on-screen `Perf Alerts` banner (`Auto`, `Always`, `Off` in F10 and the launcher across all 13 locales; press `F11` to dismiss) and a live `Limiter:` readout in F9/F10 showing whether FPS is capped, GPU-bound, CPU-bound, VRAM/RAM-constrained, or waiting on shader compilation. `Auto` only alerts on sustained real impairment and avoids overlapping F9/F10 panels. Adapted from [Darner](https://github.com/TrustNo1/Darner) (`04007a3`, GPL-3.0-or-later).

### Reflex 2 Frame Warp, controls, launcher & regression guards
- **Launcher VRAM fit guide, Experimental badges & 1-click Trim-to-fit (13 locales):** Add GPU architecture detection, a shared VRAM fit estimator aligned with the in-game advisor, subtle context-sensitive `Experimental` / `Heavy VRAM` row badges, a segmented `Approx. VRAM fit` bar in Graphics & Performance, an inline dismissible `Trim to fit` helper with 1-click `Undo` on the Play card (never blocks Play, never touches the FPS cap), and a neutral `Config fit:` triage line in copied launcher diagnostics.
- **Reflex 2 Frame Warp (stays off by default):** Lazily initialize the unpadded NGX Latewarp backend only when needed, skip input sampling with zero cost when Frame Warp is off or blocked, and smooth right-stick jitter via pad-span velocity averaging and discontinuity guards. Thanks to [@tomk134](https://github.com/skuza-oss/vodka/pull/2629) ([#2633](https://github.com/skuza-oss/vodka/pull/2633)).
- **Fix intermittent HUD scaling loss when Windows loads the game at high ASLR addresses (`#2830`):** Search executable stub memory below the game image as well as above it (with wrapped negative RVAs) so HUD scaling and page-pool stubs still attach when Windows maps the image near the top of user address space. Thanks to [@60un](https://github.com/skuza-oss/vodka/pull/2830).
- **Launcher, crash diagnostics & community fixes:** Harden `shader-replace/` sidecar migration so custom/older packs are never mixed with mismatched sidecars (`#2623`), preserve primary same-child exception codes separately from terminal CRT abort codes in crash reports (`#2624`), and integrate community fixes for texevent worker sizing, spatial audio fallback, window state restore, MnK bindings, settings search, and DLSS 5 locale entries. Thanks to [@hodenbaer](https://github.com/skuza-oss/vodka/pull/2600) ([#2581](https://github.com/skuza-oss/vodka/pull/2581), [#2052](https://github.com/skuza-oss/vodka/pull/2052)), [@KelboLive](https://github.com/skuza-oss/vodka/pull/2625), [@BUZZARDGTA](https://github.com/skuza-oss/vodka/pull/2413), [@CHampppppppp](https://github.com/skuza-oss/vodka/pull/2608), and [@lenigmacedo](https://github.com/skuza-oss/vodka/pull/2520).
- **Deterministic regression gates:** Add unit/source guards for zero-`VirtualQuery` steady-state rain ticks (`rain.rs`), scoped buffer barriers (`barriers.rs`), and an automated release gate (`scripts/verify-release-gate.ps1`) with pinned VIrage v0.7.0 moving-route support.

## 0.7.5 - 1-click Reflex 2 Frame Warp runtime installer

**Upgrading from v0.7.2, v0.7.3, or v0.7.4?** Keep your existing shader cache. v0.7.5 preserves **100% of existing CPU VSH5 shader translations and cached PSO blobs** with **zero full shader rebuild**.

### 1-click Reflex 2 Frame Warp runtime (`nvngx_latewarp.dll`)
- **Get Runtimes integration:** Add `NVIDIA Reflex 2 Frame Warp 310.7` (`dlss-latewarp`, ~0.9 MB, NVIDIA Authenticode-signed `nvngx_latewarp.dll` 310.7.0.0 hosted on `skuza-oss/vodka-runtimes` and verified strictly by SHA-256) to **System -> Get Runtimes** in the launcher and to `scripts/get-runtimes.ps1` (`-Components DLSSLATEWARP`).
- **Automatic recommendation:** Enabling **Reflex 2 Frame Warp** on an NVIDIA RTX GPU now automatically includes `dlss-latewarp` in the launcher's recommended runtimes list so players can install it in one click.
- **Clearer guidance across all 13 locales:** Update the in-game F9/F10 missing-DLL status text, `docs/frame-warp.md`, and all 13 launcher translations to point directly to **Get Runtimes**.

## 0.7.4 - Zero-rebuild CPU & streaming overhaul, falling rain fix, Reflex 2 Frame Warp upgrade, MnK & stability fixes

**Upgrading from v0.7.2 or v0.7.3?** Keep your existing shader cache — v0.7.4 preserves **100% of existing CPU VSH5 shader translations and cached PSO blobs** with **zero full shader rebuild** (only the startup manifest index refreshes quickly on first launch from cached PSO blobs).

### Falling rain particles fix & opt-in Rain Fix
- **Fix missing falling rain streaks on promoted shaders:** Replace legacy D3D12 UAV barriers in `HostList::card_srv_padded()` and `HostList::card_constants_at()` with tightly scoped Enhanced Buffer Barriers (`shader_sync | SYNC_CLEAR_UAV | SYNC_COPY`, `ACCESS_UNORDERED_ACCESS | ACCESS_COPY_DEST` for sources; `SYNC_DRAW | SYNC_ALL_SHADING` for direct-list `DATA_STATIC_WHILE_SET_AT_EXECUTE` destinations — no `SYNC_ALL` or `ACCESS_COMMON` full-GPU drains) so 4-byte GPU-written weather particle counters are visible to `CopyBufferRegion`. Also handle raw-SRV reinterpretation of shape-10 typed buffers in `draw.rs`. Verified live on stock shaders with full airborne rain streaks and splashes.
- **Opt-in Rain Fix (`LARP_RAIN_FIX`, off by default):** Add a live F10 / launcher toggle (all 13 locales) that remaps non-mission seasonal wet weather presets to working rainy presets and keeps falling-rain intensity synchronized with weather blends while preserving scripted mission/cutscene weather and external FX overrides. Cache verified committed memory regions in a 16-slot `MappedCache` (invalidated on root pointer changes) so steady-state weather ticks make zero `VirtualQuery` syscalls and avoid Windows VAD lock contention (**35.90 FPS / 99% GPU** vs **35.80 FPS / 98% GPU** off on `city-spin`). Ported from [#2326](https://github.com/skuza-oss/vodka/pull/2326) (originally [#1652](https://github.com/skuza-oss/vodka/pull/1652) by `@kGierek`, adapted from Enlil / KetcappDev).

### Reflex 2 Frame Warp upgrade (Experimental, off by default)
- **Adaptive controller & mouse prediction:** Replace fixed-gain right-stick calibrators with adaptive `cam_rate` velocity tracking, smooth slow-pan mouse velocity blending, `even`/`span` timing normalization, `slow_fade` deadband, input-delay parity, and hardened reset/reversal suppression. Eliminates `"calibrating camera..."` dropouts on eased controller pans.
- **Sane opt-in defaults & DLSS Frame Generation pairing:** Keep `frame_warp` off by default, while enabling `WITH_FG`, `FG_FIELD`, pure-rotation `ORBIT=0`, `PITCH=0`, and 96 px mirrored `EDGE_PAD` when opted in (all remain env-overridable) on top of VODKA's analytic `RotationField` (`field.rs`), bounded fence-leased `margin.rs`, and strict Streamline tag-failure guards.
- **Live F10, reach control & honest telemetry:** Expose **Reflex 2 Frame Warp** and **Frame Warp reach** (`1.0°–4.0°`, default `1.9°`, `LARP_FRAME_WARP_MAX_DEG`) live in F10 and the launcher, unblock Frame Warp alongside 2×/3×/4× DLSS Frame Generation (keeping FSR/XeSS FG blocked with localized hints across all 13 locales), and show exact `WarpState` status in F9/F10.
- Adapted from [tomk134/vodka-fw](https://github.com/tomk134/vodka-fw) (Build 21, `0ede3b2`, GPL-3.0-or-later). Thanks to `tomk134` (`tomgks#1371`).

### CPU, streaming, ray tracing & audio performance (zero cache rebuild)
- **Command recording & draw hot paths:** Lock-free `List::state` and direct `thin::translate()` dispatch, 16-shard `LIST_COUNTERS`, stack `BARRIER_GROUPS`, `PromotedStageCache` with direct-CBV and cross-slot invalidation, yielding `read_record` spin budget (`128` spins with yield at `64`, adapted from `larpcity/larp#1419`), lock-free `HostHeap` bitsets (`larpcity/larp#888`), and `replay.rs` dirty fast-path.
- **Render-phase scheduling & 8C/16T audio stability:** Restore `Auto` `subrender_workers` in the launcher (preserving 6C/12T core-aware worker scaling), 4,096-slot `track_cell`, and Dynamic LPT scheduling + 4-way Lighting & Phase 11 splits + critical-path priority boost (`ABOVE_NORMAL` default, strictly below `+2` Opus/DSP & `+15` XMA/mixer) with CET-safe stubs and drain guards (scheduling and splits from REA's `larpalpatin/LarpCeption` v2 `35bfab6` via `cuddlyblanket/larp-frontier` and `larp-more-better`, GPL-3.0-or-later). Restore `(logical / 4).clamp(1, 4)` Opus worker scaling and extend streaming/submission guardrails (`mips`, `dstorage`, `sendprep`) through `<= 16T` to eliminate audio crackling and `prep_ms` priority inversion on 8C/16T CPUs.
- **D3D12 host, RT/BVH & memory:** Lock-free `titleviews` seqlock + `SectionIndex`, release `safecopy::Step` elision (`larpcity/larp#1260`), non-target `TARGET_VIEW_EPOCH` filtering, collapsed `Host::submit` scans, `boost_mmcss_games` guard, sharded `heaps::POOLS`, single-pass RT `heap_structures` + 4-entry live cache + batched `publish_builds` + scoped UAV barriers (`larpcity/larp#6757`) + BVH TLS scratch, 3-level 64 KiB `PageBits` radix table in `watch.rs`, and opt-in `LARP_HEAP_DIRECT=1` direct GPU upload path (thanks to `@ddxsuperman` / `VGLALALA/vodka-rdna#79`).
- **Streaming, audio, HLE & build:** DirectStorage fast-driving starvation fix + 16-shard index + over-cap CRC32 skip, 6C/8C-safe FIFO sharded `texevents` + bounded mip/detile pools, Stream Pager refusal yield + bounded LIFO `WarmPool` + off-lock `VirtualFree` (`larpcity/larp#6659`, `#6758`), 32-shard `xmem` registry, shared-read XMA heap + active-slot bitsets + lock-free XApu slots + bit-exact AVX2 XMA FFT/overlap-add, default EcoQoS disable (`LARP_DISABLE_ECOQOS=0` to opt out) with independent `IGNORE_TIMER_RESOLUTION` fallback so the 5.3 ms audio mixer never silently loses timer-throttling opt-out, and release `codegen-units = 1`.

### Controls, display, stability & launcher UX
- **Keyboard & mouse fixes (`#1380`):** Discriminate safe-drilling from weightlifting via the drill control signature (adapted from `@Strykus` PR `#1084`) so gym clicks respond immediately while safe drills keep smooth analog pressure and survive transient F10/pause overlays; clarify the default `V` binding as **Map / View** with Quick Navigation (`D-Pad Down` + `Space`) and `F7` camera hints across all 13 locales; add NPC dialogue prompt/input regression coverage across Standard, Classic, and custom layouts.
- **Hardening & diagnostics (adapted from [Beer-by-Foxhound](https://github.com/readmet3xt-lab/Beer-by-Foxhound), GPL-3.0-or-later):**
  - Alt+Enter DXGI fullscreen hardening & automatic exclusive-fullscreen recovery across both plain and Streamline-wrapped DXGI factories (`b001b2f`).
  - Native 5K2K (`5120×2160`) indirect final-gather lighting split `SPLIT = 6` (`1f0317d`).
  - Controller **View + Menu** chord to toggle the in-game F10 overlay (`58ac30e`).
  - Process & system RAM/commit telemetry (`ram_mb`, `committed_mb`, `pc_ram_free_mb`, `pc_commit_free_mb`) in the 30-second `cardmem` summary (`8605958`).
  - Named camera-hook `abort_lost_return` crash logging to tracing and `crashes.log` (`9b40356`).
  - Atomic `settings.ini` and `bindings.ini` persist retry on transient Windows antivirus `PermissionDenied` locks (`7cfbd14`).
  - Deterministic `prepare-shaders` skipped-shader breakdown by normalized reason with hash prefixes (`3a862ed`).
- **Launcher, DLSS 5 & localization:** Add Japanese (`ja`) localization (bringing total to 13 languages), DLSS 5 **25%** scale preset, workstation RTX DLSS 5 support (`#2255`), and 18 zero-rebuild community PRs covering shader discovery, streaming, Windows checks, and Linux launcher scripts.

## 0.7.3 - Zero-rebuild RTX 40 tile fix, all-RTX DLSS 5, streaming & CPU pacing, unified Linux launcher

**Upgrading from v0.7.2?** Keep your existing shader cache — v0.7.3 preserves all v0.7.2 CPU shader translations and cached pipelines with **zero full shader rebuild** (only the two guarded NVIDIA sun-tile compute pipelines compile once in milliseconds and stay cached).

**Upgrading straight from v0.7.1 via the launcher?** v0.7.3 automatically restores any missing promoted shader sidecar files skipped by the older v0.7.1 updater on startup and before launch.

### RTX 40 dark 16×16 tile hotfix & `shader-replace/` protection
- Route the two affected NVIDIA sun-tile compute shaders (`2f03a2df10503cef` depth processor and `9991e29feaa26e3e` sun-tile classifier) through unpromoted bindings (`lean = true`) on NVIDIA without altering global shader translations or rebuilding the rest of the pipeline cache, keeping v0.7.2's promoted-binding FPS gains everywhere else. Thanks to `@PandaChanMan` for isolating `2f03a2df10503cef`.
- Fix promoted-binding runtime cache and write-ordering bugs in `draw.rs` and `host.rs`: expire CPU-padded piece snapshots on GPU writes, use exact range-aware pending-write overlap checks for same-list GPU writes, prevent unrelated barriers from forcing uncached CBV copies, and refresh texture readiness without evicting cached buffer descriptors.
- Harden `shader-replace/` integrity end-to-end: reject incompatible resource dimensions, conflicting shift fields, corrupt bundled DXIL, and mismatched promoted sidecars at runtime; verify the bundled pack against its SHA-256 fingerprint in PC Setup; quarantine stale files with rollback on update failure; auto-restore missing v0.7.2+ promoted sidecars on upgrades from v0.7.1; and use a safe explicit sidecar allowlist for future launcher updates.

### Experimental DLSS 5 Neural Rendering on all RTX GPUs (RTX 20 / 30 / 40 / 50)
- Add a dual native Neural Rendering backend (opt-in, off by default):
  - **RTX 50:** Uses NVIDIA's signed NGX runtime (`dlss/nvngx_dlssnr.dll`).
  - **RTX 20 / 30 / 40:** Uses a strict SHA-256-pinned direct openNR compatibility loader (`dlss-nr-compat/nvngx_dlssnr.dll`, `310.9.16.0`, requires NVIDIA driver 610.88+ and native Windows) with zero global Authenticode weakening and no OptiScaler proxy.
- Wire optional 1-click **DLSS 5 Neural Rendering** downloads into **Get Runtimes**, extracting only the SHA-256-verified DLL for each backend. Updated launcher UI, F10 overlay text, and all 12 translations.
- Thanks to [clshortfuse](https://github.com/clshortfuse/openNR) for openNR, [ShyVortex](https://github.com/ShyVortex/dlss-unlocked/releases/tag/NR-v0.10.11) for the packaged binaries, and `@Git-Uzair` / `@morphberry` for the earlier compatibility investigation.

### Streaming, driving stutter & CPU/frame-pacing improvements
- **GPU detile scratch pool (`#1310`):** Expand card-heap scratch arenas to 16 MiB (covering 4096×4096 BC7 mips), add VRAM-aware burst caps, fix the arena re-pinning livelock across in-flight frames, and trim idle arenas. Add opt-in `VODKA_BATCH_DETILE=1` wave batching.
- **2× faster BCPack decompression (`#470`):** Integrate pinned `fast-bcpack 0.2.0` with byte-identical `dstorage` cache keys and batched `store.rs` writes (16 MiB cap). Thanks to [SergeAx](https://github.com/skuza-oss/vodka/pull/470).
- **DirectStorage & mip maintenance:** Add up to two below-normal overflow burst workers on ≤12-thread CPUs, convert the mip map lock to `RwLock` with atomic kept-byte tracking, default mip compaction to background worker slices with deadline cursor advancement, and offload GPU heap teardown to `larp-heap-release` (capped at 256 MiB pending and bypassed under memory pressure).
- **CPU scheduling & `thin_wait_ms` tail latency (`#2091`):** Switch command-list translator priority to demand-driven inheritance (`PriorityMode::Demand`) so translators stop preempting title workers on CPU-bound rigs, enable early-priority and largest-first dispatch by default (`WORKER_QUANTUM=1`), move `back_list()` off the queue lock, and apply core-aware subrender worker defaults (6 on ≤12T, 7 on 14T, 8 on ≥16T). Matched prologue tests on Ryzen 5 7600 + RTX 3070 measured **+4.4% heavy-scene FPS, −14.3% median p99 frame time, and −34 MiB Bind VRAM** vs v0.7.2.
- **Host D3D12 barriers & descriptor safety:** Fix descriptor sweep publication timestamp ordering, reduce barrier/cleanup allocations, and add opt-in `VODKA_SCOPED_BARRIERS=1` scoped waits (adapted from [@frizzynero](https://github.com/nerofrizzy)'s Whiskey work).

### Audio, Linux & stability
- **Unified cross-platform Linux launcher:** Retire the legacy Python/Tk `linux/launcher.py` and make the shared Tauri `vodka-launcher` the single launcher on Windows and Linux (preserving `run.sh`, `common.sh`, Proton logging, and settings migration). Thanks to [dim-ghub](https://github.com/skuza-oss/vodka/pull/1820).
- **SMT audio stability (`#416`):** Fix XMA buffer lifetime, atomic context updates, independently pinned decoder input ranges, and strict overlap rejection so synchronous audio notifications no longer stall the mixer.
- **Proton/Wine watchdog diagnostics (`#1889`):** Add opt-in `LARP_TITLE_WATCHDOG=lock-retry` backoff and semaphore diagnostics.
- **RDNA review:** Reviewed [vodka-rdna](https://github.com/VGLALALA/vodka-rdna) through `v1.4.1-pre.2` (`20b03d55`) and confirmed existing VRAM pressure and ray-tracing lifetime changes remain covered. Thanks to `@ddxsuperman` (VGLALALA).

## 0.7.2 - Launcher redesign, shader performance, memory use and ray tracing stability

**Upgrading from v0.7.1 on Windows?** Run `VODKA-Setup.exe` or extract the full `vodka-win64.zip`, including `shader-replace/`. The v0.7.1 updater skips the new shader binding files. If you already used it, v0.7.2 automatically uses translated shaders for incomplete replacements. Install the full package to restore all four optimized shaders.

The v0.7.2 launcher includes `.cbvs`, `.srvs`, `.tsrvs` and `.tuavs` in future updates and checks for missing files. The Linux archive includes them too.

### GPU and shader performance
- Bind eligible shader resources directly through the D3D12 root signature. Set `LARP_PROMOTE_BINDINGS=0` to disable promotion. Update four replacement compute shaders and their binding sidecars to match. Thanks to [@frizzynero](https://github.com/nerofrizzy) for the direct bindings and shader work in [Whiskey v0.1.1](https://github.com/nerofrizzy/Whiskey/releases/tag/v0.1.1).
- Share constant buffers across command lists through `CardConstPool`. Keep at most 32 MiB of spare buffers and cache up to 48 lightweight lists per queue type. This avoids roughly 600 MiB of extra Bind VRAM seen with per-list buffers in development tests.
- Recover early depth testing for eligible pixel shaders (`LARP_EARLY_DEPTH_RECOVER`). Select compiler profiles per shader and skip wave and lighting work when no lane needs it.
- Pair lanes in selected shadow shaders. Thanks to [megafist-dragon](https://github.com/skuza-oss/vodka/pull/468) for the local shadow work and @frizzynero for the paired versions.
- Combine adjacent texture transitions and compatible barriers on the same command list (`LARP_TRANSITION_RUNS` and `LARP_COALESCE_LIST_BARRIERS`). Track each depth texture and its color copy separately so writing one pair leaves unrelated copies in sync.
- Read consecutive `s_buffer_load` values in groups of up to four while preserving address wraparound. Adapted from [Arkenoz](https://github.com/skuza-oss/vodka/pull/1088).
- Restore shader compiler settings after a translation failure so the next shader on the same worker starts with its own settings. Thanks to [hodenbaer](https://github.com/skuza-oss/vodka/pull/1505).
- Store promoted bindings in the VSH5 shader cache and check each entry against a BLAKE3 digest before loading it. Upgrading from 0.7.1 rebuilds CPU shader translations once. Keep your existing cache.

### VRAM, memory and streaming
- Check streamed memory releases against the pages actually committed. Thanks to [borxR](https://github.com/skuza-oss/vodka/pull/1689).
- Limit the pager to 64 MiB of returned pages by default on PCs with 16 GiB of RAM or less. Trim spare heaps sooner on systems with less RAM. Thanks to [JamesCicada](https://github.com/skuza-oss/vodka/pull/1675).
- Compact textures only when a fuller heap in the same pool has room for them. Skip repeatedly refused moves without holding up other textures. Thanks to [JamesCicada](https://github.com/skuza-oss/vodka/pull/1675), [hodenbaer](https://github.com/skuza-oss/vodka/pull/1580) and [HailLucifer666](https://github.com/skuza-oss/vodka/pull/1678).
- Let streaming pressure reach level 4 when VRAM use exceeds the budget. This allows nearby textures to drop detail under pressure and releases eligible spare heaps after one second of inactivity. Thanks to [allanmst4-source](https://github.com/skuza-oss/vodka/issues/1905) for the RX 6600M report, [Testgithub-cpu](https://github.com/skuza-oss/vodka/pull/1377), [hodenbaer](https://github.com/skuza-oss/vodka/pull/1541) and [VGLALALA](https://github.com/VGLALALA/vodka-rdna/releases/tag/v1.4.1-pre.1).
- Check for cold NVIDIA driver cache pages after bursts of pipeline compilation during gameplay on Windows. Trimming these pages frees RAM and leaves the cache files on disk intact.
- Set `LARP_DSTORAGE_PRIORITY=match` to let storage workers match the command list translators' priority. Set `LARP_ADAPTIVE_MIP_LIMITS=1` to adjust texture job limits together when frames fall behind. Both options are off by default. Thanks to [marquezinii](https://github.com/skuza-oss/vodka/pull/1276) for the priority change and [adaptive limits](https://github.com/skuza-oss/vodka/pull/1296).
- Add opt-in tests for preloading cutscene and related pipelines (`LARP_CUT_PSO_PRELOAD=1` and `LARP_WARM_SIBLINGS=1`), splitting descriptor cleanup across passes (`LARP_STRIPED_SWEEP=1`) and reusing spare space at the end of upload buffers (`LARP_UPLOAD_TAILS=1`).

### Ray tracing and D3D12 stability
- Keep each generation of ray tracing data unchanged and available while the GPU can still use it. Publish a rebuilt top-level acceleration structure only after its GPU fence completes. Restore missing UAV barriers around geometry decoding, builds and copies. Thanks to [Bebew31](https://github.com/skuza-oss/vodka/issues/1568) for the RX 7900 XTX report.
- Release replaced GPU heaps after dropping the allocation lock so other workers can continue while the driver frees memory. Thanks to [VGLALALA](https://github.com/skuza-oss/vodka/pull/1644), [Yahiake](https://github.com/larpcity/larp/pull/6276) and [VictoryX-dev](https://github.com/VictoryX-dev/Revive/pull/110).
- Thanks to [@ddxsuperman (VGLALALA)](https://github.com/VGLALALA) for the ray tracing lifetime, barrier and VRAM pressure work in vodka-rdna. Reviewed [v1.4.1-pre.1](https://github.com/VGLALALA/vodka-rdna/releases/tag/v1.4.1-pre.1) (`9cd83d07`) and [main at `098203d4`](https://github.com/VGLALALA/vodka-rdna/commit/098203d4).
- Skip compaction of updatable ray tracing structures on NVIDIA under Wine and Proton. Thanks to [lysergia25](https://github.com/larpcity/larp/pull/6204) and [dekrom](https://github.com/larpcity/larp/pull/4021).
- Release DXIL validator COM objects before unloading their DLL. Thanks to [Assaf112](https://github.com/skuza-oss/vodka/pull/1711).
- Use the correct D3D12 layout values when mapping barriers for compute command lists. Thanks to [kench3n](https://github.com/skuza-oss/vodka/pull/1659).

### Experimental DLSS 5 Neural Rendering
- Add Neural Rendering for GeForce RTX 50 cards on native Windows. It is disabled by default and costs FPS and VRAM. Enable DLSS, FSR or XeSS upscaling and supply an NVIDIA-signed `dlss/nvngx_dlssnr.dll` locally. VODKA does not bundle or download the model.
- Render to a separate output texture, handle HDR10 highlights in the conversion shaders and preserve Frame Warp. Adjust Neural Rendering in the launcher or F10 in all 12 languages. GPU timing stays local. Neural Rendering sends no remote telemetry.
- Adapted from [bangforyourbuck-sudo](https://github.com/skuza-oss/vodka/pull/479) with capability checks, debouncing of settings changes and local timing from [somacoder](https://github.com/skuza-oss/vodka/pull/272). Thanks to [Git-Uzair](https://github.com/larpcity/larp/pull/579) and [morphberry](https://github.com/larpcity/larp/pull/3157) for the original work, [Giuseppe Barchetta (giuseppe99barchetta)](https://github.com/larpcity/larp/pull/3190) for HDR and [Jx275](https://github.com/larpcity/larp/pull/5231) for resolution scaling.

### Launcher and Linux
- Guide first-run setup through folder checks, save imports and shader preparation. See what still needs attention on Play, search Settings and check conflicting bindings. The redesigned launcher is available in all 12 languages.
- Check your PC and installed components in System. Preview save slots before importing, back up saves and restore a previous backup from Saves.
- Filter Logs, see recovery steps on Play after a crash and review diagnostics with private details redacted locally.
- Add a Quick Play desktop shortcut, remember window placement between launches and open Fluxer and Ko-fi from the sidebar.
- Share the Windows Tauri launcher with an optional native Linux preview. Platform adapters handle paths, setup and launching through Proton or Wine. Tk remains the default on Linux. In archives that include the preview, run `./vodka-launcher-native` to try it. Adapted from [dim-ghub](https://github.com/skuza-oss/vodka/pull/1820).
- Guard the launcher's Update action while another operation is running. Keep a `last-run.log` when Proton drops console output. Override the log path with `LARP_LOG_FILE`. Thanks to YusufDemirtasGit for the [updater](https://github.com/skuza-oss/vodka/pull/1898) and [Proton logging](https://github.com/skuza-oss/vodka/pull/1890) changes.
- Reuse the warm pipeline list after changing the frame rate cap or memory logging. Thanks to [sanleesam](https://github.com/skuza-oss/vodka/pull/1873).

### Keyboard and controls
- Keep actions reachable when `AutoPadLayout` would assign the same key twice. The launcher and game now read older custom bindings literally unless the file explicitly enables automatic layout changes.
- Keep the current action and prompt until you release a held key if a layout rescan would move it.
- Recover each key separately after closing F10. Limit how long a missed release can block that key while letting unrelated keys work immediately.

### Prologue measurements (diagnostic)

Ryzen 5 7600 and RTX 3070 8 GiB at 1080p with DLSS Quality, hardware ray tracing, a 60 FPS cap and frame generation off. We compared two candidate runs with a saved v0.7.1 run. Times start at the first DLSS frame.

| Scene | v0.7.1 FPS | v0.7.2 median FPS | Second run (F1_02) FPS | Mean GPU busy time per frame, baseline to candidate median |
| --- | ---: | ---: | ---: | ---: |
| Prologue, 15–75 s | 52.07 | 56.42 (+8.4%) | 56.77 (+9.0%) | 19.12 → 16.63 ms (−13.0%) |
| Heavy exterior, 15–40 s | 45.44 | 51.44 (+13.2%) | 52.20 (+14.9%) | 21.81 → 18.53 ms (−15.1%) |

Peak VRAM stayed close to v0.7.1. The second run used 6,880 MiB overall and 144 MiB for Bind, compared with 6,889 MiB and 142 MiB on v0.7.1. The first run peaked at 6,910 MiB overall and 153 MiB for Bind.

**These results are preliminary.** Both runs had outstanding pipelines and the separate visual check dropped an indirect execution. We couldn’t confirm matching rendering. The first run’s 1% low fell from 32.72 to 28.37 FPS and the second reached 33.87 FPS. Peak resident RAM rose from 10,317 MiB to 21,973 and 18,438 MiB. These runs don’t establish a repeatable performance gain.

## 0.7.1 - Particle fix, Linux launcher, shader preparation and stability

### Startup, streaming and audio
- Keep the previous complete texture visible if an in-place detail change runs out of GPU memory or fails to load every requested array slice. A complete later read can restore missing levels.
- Show a launcher hint when repeated zero-filled archive reads precede the matching game crash. Thanks to [sabir00311](https://github.com/skuza-oss/vodka/issues/1346) for the bridge report.
- Reject inconsistent or oversized save reads before returning data to the game. Thanks to [borxR](https://github.com/skuza-oss/vodka/pull/1324).
- Show the missing DLL and function in the launcher when a fatal import error stops Play. Thanks to [YCX81](https://github.com/skuza-oss/vodka/pull/1327).
- Stop before gameplay if Direct3D 12 initialization fails. The launcher reports the device error and distinguishes missing enhanced barriers from a failed capability query.
- Preserve the untouched end of an archive read when a verified retry returns fewer bytes than the failed decode.
- Reserve space for early game allocations on Windows and release it on demand. If Windows denies access to NVIDIA's model cache, skip Streamline initialization and keep DLSS upscaling available. Thanks to [DriifterSelf](https://github.com/larpcity/larp/pull/736) and timorjay (#979).
- Count uncompressed file reads against the streaming memory limit. Reuse bounded scratch buffers and command storage between requests. Thanks to [eyyun](https://github.com/larpcity/larp/pull/1544), [suicidal](https://github.com/larpcity/larp/pull/1984) and [erdtreefaithful](https://github.com/larpcity/larp/pull/339).
- Avoid dropping texture detail while the streaming pool is growing to meet demand. Read back only uploaded texture levels and slices, including when textures move. Skip optional cache cleanup when a streaming worker is busy. Thanks to Ki4o112 (#1199, #962).
- Keep audio decode commands in order, handle overlapping audio buffers and prevent invalid samples from contaminating reverb. Thanks to [JonasGMorsch](https://github.com/larpcity/larp/pull/3858) and [liam-mcelhaney122](https://github.com/larpcity/larp/pull/5132). Crackling on some SMT systems remains under investigation.

### Frame pacing and shader preparation
- Use the same graphics settings for Balanced shader preparation and Play when identifying warm pipelines.
- Keep offline WARP shader validation on the software device when loading draw history and cached shaders.
- Fix a compiler error in two replacement shaders on versions of DXC that reserve the name `matrix`. Thanks to [CreativeNa](https://github.com/skuza-oss/vodka/issues/1323) and [phantrieu2006-blip](https://github.com/skuza-oss/vodka/pull/1343).
- Keep separate lists of warm pipelines for up to eight configurations that share a cache. Switching back to a previous configuration can reuse its list. Thanks to [wh0am-i](https://github.com/skuza-oss/vodka/pull/1314).
- Keep translated shaders usable when the disk cache cannot save them. Prepare Shaders reports incomplete writes, and gameplay keeps the bytecode in memory until a matching copy is available on disk. Thanks to [@frizzynero](https://github.com/nerofrizzy) for the in-memory fallback in [Whiskey v0.1.1](https://github.com/nerofrizzy/Whiskey/releases/tag/v0.1.1).
- On NVIDIA GPUs under Windows, check for cold driver shader cache pages sooner when startup runs low on physical RAM. This leaves the cache files on disk intact.
- Resume preloading graphics pipelines when memory recovers so a brief dip in available RAM no longer pushes all remaining work into gameplay.
- Add opt-in Frame Warp experiments for camera prediction, screen edges and DLSS frame generation. Frame Warp remains disabled by default. Thanks to [tomk134](https://github.com/tomk134/vodka-fw/tree/02792df2492a711c77b4903384f251dcb30741f6).
- Check for fragmented texture heaps sooner when the GPU approaches its placement limit. Thanks to Arkenoz (#1008).
- Preserve shader precision through divisions and their inputs when computing positions, depth or checks for nonfinite values. Adapted from Arkenoz (#1141).
- Skip redundant zero checks when scaling integer color channels in shaders. Thanks to Arkenoz for identifying the cost of these checks (#1065).
- Reuse buffer address limits across shader reads while keeping bounds checks on each offset.
- Keep the shader scan progress moving while workers process a full queue. Resume discovery when memory recovers, even if a busy driver has yet to finish a pipeline.
- Let rendering workers keep reading existing buffers while another worker allocates a new one. Recheck memory ownership before sharing it and keep alternate views alive while they are in use.
- Let shader workers resume as memory recovers even if other workers are still inside the driver. Report which pipelines are still pending during a long startup. Thanks to hodenbaer (#1201).
- Keep shader preparation controls and errors visible during setup. Check the shader cache subfolder before starting and flag empty scans or a completely failed pipeline pass as incomplete.
- Keep an explicit 40 FPS cap when the game requests a 60 Hz interval at startup or after a display change. Thanks to Anon0ne (#1073, #1023).
- Reset FSR history on the next successful frame after a missed upscale. Discard stale frame generation inputs when recording stops or a command list is reused. Thanks to ilovetoscam (#1143).
- Show when low available RAM or Windows commit capacity limits compilation workers during startup and shader preparation. The limit lifts as memory recovers (#1195).
- Preserve pipeline history after an interrupted write. Reuse warm pipelines when changing resource placement or command recording options. Thanks to Shweepsi (#1188), ilovetoscam (#1097) and mihalij (LarpCity #6192).
- Allow troubleshooting GPU copy allocations with `LARP_COPY_SLAB=0`. The default stays enabled. Thanks to [VGLALALA](https://github.com/skuza-oss/vodka/pull/1634).

### Controls and launcher
- Keep R and Ctrl separate when the Standard on-foot layout temporarily hides reload. The interaction prompt follows your existing binding. No binding reset is needed.
- Use the displayed keyboard buttons on the vehicle radial wheel without triggering lean or handbrake shortcuts.
- Clear scripted trigger pressure and unread keyboard and mouse taps after a brief focus loss, including when the game regains focus between input polls.
- Disable automatic on-foot layout changes in Controls or F10 if your custom bindings already account for the game's pad layout. Vehicle controls remain independent. Preserve quick map clicks when mouse messages arrive late. Thanks to hodenbaer (#1201, #1202, #218).
- Return control after closing F10 even if stick drift or an unrelated held key prevents neutral input. Keep blocking the closing press until release. Thanks to oVolkra (#1118) and chooranBaba (#1078).
- Release mouse buttons when the window misses a button-up event. Show the direct A binding before the sprint shortcut on shared prompts. Thanks to Kal0s-design (#1125) and the reporter of #1137.
- Edit the bindings Play actually uses, preserve Focus when saving older layouts and detect external edits before overwriting them. Thanks to Shweepsi (#1110, #1180).
- Wait for GPU detection when selecting an automatic frame generator. Correct unavailable multipliers and improve translated setup, shader and update messages. Thanks to Shweepsi (#1187, #1181, #1131).

### Radeon
- Add an opt-in check for five pixel shaders linked to Radeon device hangs. Set `LARP_KILLS_GO_ON=rdna-exclusions` to let discarded pixels exit early in those shaders. Thanks to [VGLALALA](https://github.com/VGLALALA/vodka-rdna/pull/63). Hardware validation is pending.
- Skip the car glass shader on RX 6000 during preparation and play to avoid a reported driver hang near the end of startup. Car windows may appear dark or flicker on affected cards. Selected RX 7000 cards keep the shader. Thanks to [VGLALALA and the vodka-rdna contributors](https://github.com/VGLALALA/vodka-rdna/releases/tag/v1.3.0).
- Apply the RDNA 3 shader defaults to the Radeon RX 7600M XT, whose device ID falls inside the older RDNA 2 range.
- Use more conservative lighting math on Radeon while keeping v0.7.0's default optimization passes on RX 9000 devices with IDs `7550` and `7590`. Use `LARP_AMD_FAST_FP=0` to force conservative math on those cards. Thanks to [VGLALALA](https://github.com/VGLALALA/vodka-rdna/pull/76) for identifying the device-specific behavior.
- Adjust shadow classification, animated geometry and ray-tracing updates. Adapted from [larp-amd via vodka-rdna](https://github.com/VGLALALA/vodka-rdna/commit/6b35050b130eefdf4b68892ef5d2a2736d383bab) and [LeagueRaINi's work](https://github.com/iceboerg00/larp-amd/pull/1026).
- Keep buffer views available while the GPU can still read them. Check buffer types and strides before loading data. Thanks to [lemonteaau](https://github.com/iceboerg00/larp-amd/pull/209) and [vodka-rdna](https://github.com/VGLALALA/vodka-rdna/commit/1d86ea3ea2bd69f633267c6d9b104220730f236f).
- Use per-lane resource selection in one shader on RDNA 2 to avoid a reported driver crash. Adapted from [Clancy](https://github.com/ka1qux/clancy-larp/tree/d2050385f5f13f4beded0bcc384a51bb8c446dd9).
- Add a facial animation shader for compatible Radeon Wave64 devices on Proton and Wine. Thanks to [iws322112](https://github.com/larpcity/larp/pull/183), [lanjak](https://github.com/larpcity/larp/pull/5459), [lucasreis1](https://github.com/VGLALALA/vodka-rdna/pull/51) and m0rsec for the matching source and RX 7900 GRE test (#1192). These Radeon changes still need hardware verification in VODKA.

### CPU and rendering
- Keep particle emitters matched to their own textures and positions on 32-lane GPUs by pairing single-wave compute shaders that update multiple group-memory counters in order, eliminating intermittent blinking and wrong-textured particle cards (such as flashing smoke plumes).
- Avoid a possible GPU hang when two halves of a compute wave reach different numbers of barriers in a loop. Keep the existing decal replacement available when those lanes cannot run together. Thanks to [brunofgmag](https://github.com/larpcity/larp/pull/4326), [lysergia25](https://github.com/larpcity/larp/pull/6131), [christopear](https://github.com/larpcity/larp/pull/6131#pullrequestreview-6313566458) and [Yahiake](https://github.com/larpcity/larp/pull/6509). This translator change refreshes the CPU shader cache once.
- Correct the layout of 3D textures that span multiple depth blocks, including cloud textures. Match the depth of each streamed mip level to its source. Thanks to [oVolkra](https://github.com/skuza-oss/vodka/pull/991) for the layout fix.
- Keep an existing complete 3D texture visible when a streaming request leaves part of its replacement unwritten.
- Keep submissions together when the game needs to read a texture back from the GPU. This targets exposure flashes. Thanks to CUWF (#1048).
- Preserve broader GPU memory access when combining barriers. Thanks to Adham (@DoMaBOY, #1320).
- Stop padded fog tiles from taking slots needed by visible tiles. Thanks to [geektechniquestudios](https://github.com/larpcity/larp/pull/2998) and [rinsrevenge](https://github.com/skuza-oss/vodka/pull/404).
- Add an opt-in test for sun-shadow tile flags with `LARP_SUN_TILE_PACK=1`. Thanks to [@frizzynero](https://github.com/nerofrizzy) for the packing correction in [Whiskey v0.1.1](https://github.com/nerofrizzy/Whiskey/releases/tag/v0.1.1). It remains off by default pending visual checks.
- Batch checks for overlapping memory writes and reuse command list storage during submission. Thanks to victorportelada for the batching idea (#1019).
- Size ray-tracing geometry for a full rebuild if an update no longer fits the previous layout. Recheck that the backing memory is available before building.
- Skip redundant buffer descriptor checks while keeping later writes visible. Batch adjacent reads of table constants when a single range check covers them safely. Adapted from [larp-amd](https://github.com/iceboerg00/larp-amd/commit/9fc9808c00c3ed28ab7eeccb53e10101b77e18b3), larp-amd-refined and [SnakeD's work](https://github.com/larpcity/larp/pull/5409).
- Combine repeated GPU checksum work without expanding the ranges copied back to memory. Release idle buffer copies in batches and reuse matching pipeline keys at startup. Thanks to [Xyzstk](https://github.com/larpcity/larp/pull/3392), [ExzoTikStyle](https://github.com/larpcity/larp/pull/6291), ZerefDragnee1l and [mlmarcus](https://github.com/larpcity/larp/pull/2905).
- Allow rendering workers to look up existing memory windows concurrently. Creation and invalidation stay serialized. Adapted from [Jardiim's work in Clancy](https://github.com/ka1qux/clancy-larp/commit/b51bd24aae2f928233ba80d99d30b49026e88532).
- Extend the optional direct-upload paths to the first write on supported hardware. Keep queued uploads when a copy is pending or the GPU cannot map the buffer. Adapted from Clancy's [buffer](https://github.com/ka1qux/clancy-larp/commit/b7352bf0) and [heap](https://github.com/ka1qux/clancy-larp/commit/25f21397) changes.
- Full and Balanced shader preparation now check the replacements selected for gameplay, including screen-effect settings. The original translations stay cached.
- Add two opt-in CPU settings for testing. `LARP_RECORD_PRIORITY=1` raises the priority of threads during render recording within the existing title priority cap. `LARP_TEXTURE_AT_CACHE=1` lets each worker reuse recent texture lookups. Both default to off. Thanks to [ka1qux](https://github.com/ka1qux/clancy-larp/commit/9be9ccfce900fce2cf2a6fd839461632db4b7141) and [Bud-Open](https://github.com/larpcity/larp/pull/1279).

### Water reflections
- Keep full-resolution coordinates when sampling previous water reflections and split large full-resolution dispatches at the GPU group limit. Thanks to PoolBoyVI for the history correction (#1285).
- Keep the scene color used by water separate from other render targets when the GPU memory budget allows. This targets colored dots near waterlines. Thanks to [Clancy](https://github.com/ka1qux/clancy-larp/commit/adae0edb2aa023db6ed8b7077fefecb594787cb6).
- Prepare the game's reactive mask for DLSS and restore its original state after upscaling or Ray Reconstruction. Adapted from [ZerefDragnee1l's work](https://github.com/larpcity/larp/pull/1558). Shimmer in bright nighttime reflections remains under investigation.
- Check the game's invalid-ray flag before using fallback colors and prevent overlapping writes in the full-resolution water pass. This targets bright fringes near water at night. Thanks to TibixDev ([larp-amd #720](https://github.com/iceboerg00/larp-amd/pull/720)).
- Correct the full-resolution water dispatch and tile coordinates at Ultra global illumination, and restore finite reflection ranges for the supported 1.0.2.1 build. Thanks to aqu1nex (#533), Nerr and sov87.
- Keep your shader cache. Shader translations rebuild once after this update. Compatible driver pipeline blobs can still be reused.

### Linux
- Launch from an x86-64 Linux desktop with a dedicated portable archive. Select Proton or Wine, configure graphics, check the installation, install the verified shader compiler and export recent logs. The game runtime still runs through Proton or Wine. Linux gameplay compatibility varies by GPU and driver.
- Prepare shaders from the desktop or terminal in Full, Balanced or Fast mode using the same prefix and cache as Play. The desktop reports skipped shaders and pipeline failures.
- Prefer recent GE-Proton installations across Steam and system directories, then Proton Experimental. Explicit `PROTONPATH` still takes priority. Thanks to HadesX23 (#1103) and XiRIseven (#204).

## 0.7.0 - Camera controls, background saves and experimental Radeon support

### Camera and launcher
- Resize the F9 performance overlay from Graphics or F10 → Picture to keep more of the HUD visible. Thanks to Christopher-Sundeby (#936).
- Accept both `vodka nv-profile` and `vodka nvprofile` so third-party launchers can use either spelling. Thanks to rinsrevenge (#906).
- Suggest verifying game files when repeated `packs.rpf` read failures immediately precede the matching crash (#927).
- Include the interface and tile padding when expanding Series X ultrawide back buffers. At 5440×1440 the output alone exceeded the old budget by 512 KiB (#940).
- Choose 3440×1440 directly in Resolution. VODKA applies the ultrawide fixes automatically. Thanks to pskocir (#933).
- F10 saves Reflection Quality changes for the next launch to avoid a live renderer reset reported before a crash (#931). Ultra remains available.
- Roll back to a previous stable VODKA release from Game & Paths. Verify the download and matching launcher and runtime before replacing files. If file replacement fails or Windows cannot start the new launcher process, the updater tries to restore the previous files.
- Choose Full, Balanced or Fast shader preparation. Show progress during discovery, explain incompatible processors, and offer optional GPU crash details.
- Adjust first-person FOV in Graphics or the F10 menu on the supported 1.0.2.1 game executable. Use Default for the original view. The slider uses horizontal degrees at 16:9.
- Manage native mods and detected VISE plugins and scripts from **Mods**. Check folder conflicts and disable native mods separately.
- Added shortcuts to repair Direct3D 12 or choose a supported game folder when startup fails. Opening the shader cache now waits for folder changes to save. Thanks to Altroo (#602, #634).
- Start on Play, review PC recommendations in the background, and find save imports and shader files directly from Game & Paths. Check required paths before preparing shaders.
- Use consistent switches, keyboard navigation and localized labels. Runtime recommendations follow graphics settings and flag files that need repair.
- Detect incomplete bundled shader packs, retain shader preparation results, and prevent multiple keys on single-key actions. Keep existing save locations and recognize more save folder layouts.
- Increased the default worker stack on Windows to prevent stack overflows during shader translation and gameplay. Thanks to rinsrevenge (#905).
- Scan large shader files in smaller chunks to limit memory use during preparation.
- Windows Setup now estimates its size from the packaged files, skipping scans of installed mods and caches. The updater writes all files before replacement and preserves files changed by another program during rollback.
- Release scripts check for NSIS early, handle bracketed checkout paths, restore unset build variables in PowerShell 7 and stop before pushing to the mirror if GitHub release lookup fails.

### Compatibility preview
- Added experimental Radeon support based on [VGLALALA/vodka-rdna](https://github.com/VGLALALA/vodka-rdna/tree/e096f26), with contributions from SousaTrashBin, ReVictory-RDNA3, shadow9owo and LarpCity. Shader preparation and play use the same adapter policy.
- Backported [reflection and ray tracing fixes](https://github.com/VGLALALA/vodka-rdna/pull/39) from [vodka-rdna v1.2.3](https://github.com/VGLALALA/vodka-rdna/tree/v1.2.3), including mythical's SSR ray pre-pass and idle LDS read rules (larpcity/larp #4059) via cuddlyblanket/larp-frontier and SousaTrashBin/larp.
- Restored the [car glass shader](https://github.com/VGLALALA/vodka-rdna/pull/27) on selected RX 6000 and 7000 cards. It stays off by default on RX 9000 and unrecognized Radeon cards. Radeon texture remapping now waits for outstanding GPU copies.
- Added a [Radeon shader compiler safeguard](https://github.com/VGLALALA/vodka-rdna/commit/bbd26617eb06106b210224801d970312bcc14ff9) from iceboerg00 and vodka-rdna. On native Windows, certain read faults in `amdxc64.dll` during shader preparation or play now return a pipeline creation error. Affected effects may still be missing.
- Added experimental Linux command-line support through Proton with umu or Wine with vkd3d-proton. A compute test passed on integrated Radeon graphics under Windows. Gameplay on Linux and Radeon still needs testing.
- CPU shader translations will rebuild once. Keep your existing cache so unaffected driver pipelines can be reused.

### Stability and controls
- Correct the allocation of local ray-traced shadow samples and the handling of shadow masks on GPUs that process 32 lanes at a time. These changes target grainy columns and square blocks in shadows.
- Prepare the Super Resolution fallback when Ray Reconstruction first succeeds and enough GPU memory is available. Discard old reflection inputs on a camera reset.
- Reduce repeated work when checking large NVIDIA shader-cache mappings, preparing graphics descriptors and waiting for command lists.
- Reuse GPU scratch buffers by size within the existing memory limit. Thanks to Altroo (#909).
- Release the audio mixer lock when no output is available. Thanks to SlyWater (#930) and larpcity/larp#211.
- Skip redundant Ray Reconstruction work and refresh its inputs when a complete set of render targets follows an incomplete one. Thanks to Altroo (#695).
- Limit how long upload requests wait for another thread to reserve memory. Thanks to otormund (#677).
- Control aircraft throttle with W/S and pitch with Shift/Ctrl. Press G for landing gear. Rebind these controls from the launcher or F10.
- Reuse command buffers and free pending uploads when a recording is discarded. Avoid reading a released resource when clearing a graphics descriptor (#910).
- Prevent delayed work from running on a newer request after the game reuses an asynchronous operation. Thanks to s3lverd (larpcity/larp#4913).
- Reduce repeated work when uploading data and looking up texture descriptors. Release excess temporary storage after large batches.
- Added an optional memory threshold for extra GPU copies. Thanks to dazacode (#919), larpcity/larp#1162 and Kelvaroq.
- Use smaller texture memory blocks when the GPU budget is tight. This reduces unused space without lowering texture detail.
- Identify crashes inside the AMD shader compiler during shader preparation when Windows reports the faulting module.
- Keep the original crash report when C++ exception details are missing or unreadable, or when the launcher closes its log pipe (#894).
- Include copy time and data volume in individual hitch reports to help investigate frame drops (#315).
- Prevent copied button prompts from reusing character IDs and handle cache folders with missing path components.
- Auto now accepts PlayStation input alongside idle controllers and sends vibration to one controller at a time. Thanks to rinsrevenge (#898).
- Hold and adjust LT and RT independently on the keyboard, including in single-trigger minigames. Use U for LT and O for RT. Add Alt outside detected trigger pairs. Thanks to joldibaev (#667) and fuloskop (larpcity/larp#1579) for the analog trigger work and ideas (#619, #650, #891).
- Driving and motorcycle prompts now account for handbrake, horn and lean bindings. On the standard layout, use **X** for controller X and **E + X** for Right + X. Space remains the handbrake (#920).
- When the launcher detects an existing TrueKeys installation, Play routes mouse input through the game window unless you chose a different route. Thanks to rinsrevenge (#400).
- Choose **Auto**, **Native** or **SDL** under **Controls → DualSense Controller → PlayStation input**. Try SDL if your controller stops responding (#862, #924). Thanks to Altroo (#635).
- Write saves on a separate worker so the game can keep rendering during disk writes. Save operations stay in order and report success only after the files are committed.
- Preserve old saves during migration, keep deleted slots from reappearing and rank imports by the newest readable save. F10 keeps unrelated settings and lets you retry failed saves.
- Limit background pipeline work when memory runs low, check memory separately for used and unseen pipelines, and wake workers that can run queued jobs. Count failed jobs so compilation can finish after a worker error.
- Shut down the game when its window closes or disappears to reduce crashes on exit.
- Apply mouse sensitivity shortcuts only after saving succeeds. Preserve edits made in the settings file.
- Log a warning when save storage or quota checks fail, without including file paths or player identifiers (#942).
- Check each listed save file before pruning an older version. Stop imports with unreadable save containers and show which ones need another backup (#886).
- Allow Shift to trigger repeated taps on foot when assigned to both Run and Auto-Sprint. Keep Enter available for menus.
- Follow the active controller layout for keyboard and mouse play. Keep menu confirmation separate and use N for the horn by default so leaning with Ctrl stays quiet.
- Respect zero Vibration & Haptics Strength and clear queued controller effects. Improve mouse input during long frames.
- Retry failed archive reads and recover short zlib trailers only when the full record and checksum verify. Thanks to ifaftertime for the report (#827).
- Fixed a cause of striped reflections when Global Illumination is set to Ultra. Thanks to MarkPorohnja (#902) and zeldapkmn (larpcity/larp#5225).
- Corrected ray start distances, shader rounding and texture detail queries for array textures. Thanks to Jaerin (#893).
- Extended the indirect lighting dispatch limit to cover native 4K. Thanks to jokinclown1 (#502), KleynArt (#601) and upstream LarpCity. Diagnostic builds flag oversized lighting requests when command lists are reused. Thanks to rinsrevenge (#904).
- Reduced memory use during pipeline preparation, removed redundant work, and fixed stale descriptor handling. Rewrote the tiled shadow shader to address runaway driver memory use on Blackwell. Older and unrecognized packs retain the workaround on Windows drivers 616.00 through 620.99. Thanks to ly05010419 (#939), jstBRA (larpcity/larp#5603) and KleynArt (#585).
- Improved save recovery, storage checks, audio fallback, Windows startup errors and ultrawide output handling. On the supported Series X 1.0.2.1 executable, enable the optional parachute recovery guard with `LARP_PARACHUTE_GUARD=1`.
- Improved driving input, short clicks, trigger minigames, and the accuracy of frame-time and frame-generation readouts.

### Contributors
- Shadow rendering, upscaler fallback and CPU optimizations adapted from Xmarc / recompdev's [Tequila v0.2.0](https://github.com/recompdev/tequila/tree/94e3ef884a2abf9ed48337ca2a23569587bf26ed). Thanks to Hoernchen (larpcity/larp#3958), megafist-dragon (#468), ZerefDragnee1l (larpcity/larp#3765) and vaststudios (#641, #669).
- Windows ultrawide tests — fromthemoonx (#564). Linux build testing — portastorta.
- Keyboard tap tests — mihalij (larpcity/larp#3596) and byburak3525 (larpcity/larp#3364). Camera research references — ChuangHoward902 and erfet.
- Keyboard flight controls — Altroo (#656) and rinsrevenge (#896).
- Deferred command recording and recycling — Altroo (#844, #889).
- Launcher translations and coverage tests (#842) and log attachment checks from #830 — kstaff123.
- Upload batching and descriptor lookups — Altroo (#758, #870) and parts of mpea3’s overlap handling (#435).
- Texture memory sizing — adapted from huesss (#793), with measurements informed by x0sman (#547) and the hospital report (#871).
- Paths, cache and decoder tests, prompt graphics and crash reporting — kstaff123 (#834, #835, #836, #837, #861).
- Installer, release scripts, updates and save recovery — kstaff123 (#828, #829, #858, #859) and SovietBearz0r (#848).
- Pipeline preparation and shutdown — kstaff123 (#857), Altroo (#743, #854), rinsrevenge (#385, #402) and vaststudios (worker scheduling from #670).
- Shader preparation, diagnostics and launcher fixes — v8816 (#805, #806), Altroo (#737, #804), MaybeMeibeMaybi (#819), rinsrevenge (#411) and kstaff123 (#838, #839, #840).
- Launcher, packaging and saves — Nickollasgarroio (#790), Yoshi-233 (#749, #752, #755, #776), Altroo (#600, #612, #613, #628, #634), druvrmenon (#788) and rinsrevenge (#399).
- Linux and graphics — XiRIseven (#204), freasy (#356), theolindqvistcode (#745, #746), justr4mzi (#527), KleynArt (#585, #591), Robilol (#598), Altroo and outcome (#651), adwen-007 (#729), rison1337 (#443), OmarAlaaeldein (#721), and vaststudios (#641).
- Pipelines and shaders — Altroo (#698, #701, #708, #716, #726, #765, #780, #783), Yoshi-233 (#754, #766, #767, #768, #771, #773, #774) and brunofgmag (#503).
- Input and stability — borxR (#802), LarpCity, aqu1nex (#528, #532), joldibaev (#667), Yoshi-233 (#769), Sans0001010 (#719) and bakdakonusuruz (#556). Some contributions were adapted or used for regression coverage.

## 0.6.3 - First menu input and reflections

- Fixed the first menu ignoring keyboard, mouse and controller input during startup compilation on supported builds. Thanks to the players who reported this in #756 and #781.
- Loading still waits for queued graphics work before gameplay. Unsupported builds retain the earlier startup check.
- Restored 16-pixel alignment for scaled DLSS to address lines on reflective surfaces (#807). At 3440×1440, Balanced now uses 2000×832 again. Native DLAA stays at the selected resolution.
- The shader pack is unchanged. Shader translation cache invalidation is 0%.

## 0.6.2 - Smoother aiming, Series S DLAA and Arabic support

### Smoother camera zoom
- Fixed a recurring hitch when zooming in to aim. The game now reuses recently decoded textures and avoids making rendering threads wait on unrelated texture updates.
- In our 11-zoom test on one PC, the median of the slowest frame per zoom fell from 62.8 ms to 45.1 ms. Over the full 44 seconds, frames slower than 60 ms fell from 14 to zero. We used the same 1080p DLSS Quality settings in both runs. Other causes of stutter can still occur.

### Easier setup
- The launcher follows your Windows display language on first use. Choose a different language in Settings → Game & Paths. Existing language choices stay in place.
- Added Arabic with a right-to-left layout. Translated more settings, PC checks, progress messages and buttons across all 13 launcher languages. Raw logs stay in their original language.
- Shortened setting descriptions. Moved detailed DLSS tuning and the sharpening filter to Advanced.
- Save imports check the new files before moving your saves and keep a backup. A blank `vodka-portable.txt` beside the launcher enables portable settings.
- PC Setup checks the game executable and counts pagefiles across drives. A declined administrator prompt is reported as a failure. The pagefile button changes only the pagefile.
- Crash notices preserve GPU error codes and distinguish internal errors from low video memory. The launcher can recover from a missing custom bindings file. It reloads settings if saving fails.

### Graphics and controls
- Texture streaming improvements include work by [s3lverd, LarpCity #4910](https://github.com/larpcity/larp/pull/4910), [qwe4559999, LarpCity #5400](https://github.com/larpcity/larp/pull/5400) and [MrHumanRebel, LarpCity #5698](https://github.com/larpcity/larp/pull/5698).
- Renamed Off to Game Default (TAAU). This keeps the built-in upscaler. Existing settings stay the same.
- Added experimental Series S DLAA through **2560×1440** with DLSS. If memory checks fail, the renderer uses Quality. Both profiles now use pixel-accurate DLSS sizes. The launcher previews each mode’s input resolution and F9 shows the actual input and output.
- Reduced memory use when saving pipelines and avoided unnecessary work when binding textures. The game can reclaim more video memory after switching DLSS modes. Frame generation now reports when it fails to restart.
- Addressed crashes involving texture data and simultaneous memory allocations. F9 now distinguishes video memory use, target and budget.
- Fixed vehicle radio and horn controls, controller prompts, duplicate controller input and mouse clicks when switching back to the game. Saved keyboard bindings reload during play.
- Keep your shader cache. This update invalidates 0% of translated shaders and leaves replacement shaders unchanged. The warm-start list refreshes for the new executable.

### Other fixes
- Shader preparation reports progress during discovery and skips unrelated files on the second pass ([Altroo, #690](https://github.com/skuza-oss/vodka/pull/690)). Existing shader and pipeline caches remain valid.
- The van door minigame now recognizes mouse movement without holding Alt ([joldibaev, #683](https://github.com/skuza-oss/vodka/pull/683)).
- PC Setup leaves shader removal to its own button. Cleanup and updates preserve notes, backups and unrelated files. The updater checks for missing or empty executables before writing files ([rinsrevenge, #398](https://github.com/skuza-oss/vodka/pull/398), [Altroo, #632](https://github.com/skuza-oss/vodka/pull/632) and [#637](https://github.com/skuza-oss/vodka/pull/637)).

### Development
- Added Windows checks for pull requests and local builds, parallelized replacement shader compilation and tightened release package checks. The launcher permits esbuild's install step with pnpm 11 ([rinsrevenge, #353](https://github.com/skuza-oss/vodka/pull/353)).

### Community contributions
Thanks to everyone who contributed fixes, translations and testing. This build adapts work from the following pull requests.

- Altroo — [#603](https://github.com/skuza-oss/vodka/pull/603), [#614](https://github.com/skuza-oss/vodka/pull/614), [#615](https://github.com/skuza-oss/vodka/pull/615), [#616](https://github.com/skuza-oss/vodka/pull/616), [#629](https://github.com/skuza-oss/vodka/pull/629), [#630](https://github.com/skuza-oss/vodka/pull/630), [#631](https://github.com/skuza-oss/vodka/pull/631), [#633](https://github.com/skuza-oss/vodka/pull/633), [#652](https://github.com/skuza-oss/vodka/pull/652), [#653](https://github.com/skuza-oss/vodka/pull/653), [#654](https://github.com/skuza-oss/vodka/pull/654), [#655](https://github.com/skuza-oss/vodka/pull/655), [#657](https://github.com/skuza-oss/vodka/pull/657), [#659](https://github.com/skuza-oss/vodka/pull/659), [#682](https://github.com/skuza-oss/vodka/pull/682), [#688](https://github.com/skuza-oss/vodka/pull/688)
- Anon0ne — [#664](https://github.com/skuza-oss/vodka/pull/664)
- aqu1nex — [#529](https://github.com/skuza-oss/vodka/pull/529)
- bangforyourbuck-sudo — [#467](https://github.com/skuza-oss/vodka/pull/467), [#472](https://github.com/skuza-oss/vodka/pull/472)
- Bauboy — [#558](https://github.com/skuza-oss/vodka/pull/558)
- cergo666 — [#313](https://github.com/skuza-oss/vodka/pull/313)
- ChildishKauai — [#692](https://github.com/skuza-oss/vodka/pull/692)
- Dark3581 — [#345](https://github.com/skuza-oss/vodka/pull/345)
- Excaliburcccc — [#276](https://github.com/skuza-oss/vodka/pull/276)
- Fentom — [#703](https://github.com/skuza-oss/vodka/pull/703)
- Kal0s-design — [#363](https://github.com/skuza-oss/vodka/pull/363), [#364](https://github.com/skuza-oss/vodka/pull/364)
- rinsrevenge — [#360](https://github.com/skuza-oss/vodka/pull/360), [#367](https://github.com/skuza-oss/vodka/pull/367), [#369](https://github.com/skuza-oss/vodka/pull/369), [#370](https://github.com/skuza-oss/vodka/pull/370), [#371](https://github.com/skuza-oss/vodka/pull/371), [#373](https://github.com/skuza-oss/vodka/pull/373), [#376](https://github.com/skuza-oss/vodka/pull/376), [#377](https://github.com/skuza-oss/vodka/pull/377), [#384](https://github.com/skuza-oss/vodka/pull/384), [#386](https://github.com/skuza-oss/vodka/pull/386), [#387](https://github.com/skuza-oss/vodka/pull/387), [#388](https://github.com/skuza-oss/vodka/pull/388), [#389](https://github.com/skuza-oss/vodka/pull/389), [#390](https://github.com/skuza-oss/vodka/pull/390), [#391](https://github.com/skuza-oss/vodka/pull/391), [#392](https://github.com/skuza-oss/vodka/pull/392), [#393](https://github.com/skuza-oss/vodka/pull/393), [#394](https://github.com/skuza-oss/vodka/pull/394), [#396](https://github.com/skuza-oss/vodka/pull/396), [#397](https://github.com/skuza-oss/vodka/pull/397)
- xiuyanawa — [#294](https://github.com/skuza-oss/vodka/pull/294)
- Zerohoon00 — [#281](https://github.com/skuza-oss/vodka/pull/281)

Additional thanks to megumiss for the original Simplified Chinese translation, SlickAmogus for alias-pool work, fromthemoonx for save import testing, and rtho782, deebsy and vMohammad24 for upstream texture and allocation fixes.

## 0.6.1 - Nightclub lighting and aiming stutter

- Fixed bright blocks in nightclub fog by restoring the original lighting shader. Updates also ignore the affected file left by 0.6.0 ([#663](https://github.com/skuza-oss/vodka/issues/663), [#675](https://github.com/skuza-oss/vodka/issues/675)).
- Reduced texture loading stalls that can cause frame drops when aiming or during gunfights ([#680](https://github.com/skuza-oss/vodka/issues/680)). Thanks to [iPixzl](https://github.com/iPixzl/larp/tree/ba78cbcbebeb9a236ac6ce1632a5e6ca3cdfb484) for the texture streaming work adapted for VODKA.
- Keep your shader cache. Only pipelines that used the affected shader need to rebuild.

## 0.6.0 - Frame pacing, streaming and cutscene transitions

### Rendering and memory
- VODKA keeps DLSS Super Resolution available while Ray Reconstruction runs. When the first upscale uses Ray Reconstruction and the GPU has enough spare memory, VODKA prepares the fallback early. This reduces the risk of a pause when a cutscene needs Super Resolution. The renderer still checks that lighting and surface data are current.
- Fixed a startup race that could discard previously used graphics pipelines. Lazy Pipeline Compilation now prepares compute pipelines and previously drawn graphics during loading to reduce the risk of the opening cutscene dropping into an unfinished world during a long stall.
- Previously drawn pipelines and shadow casters load ahead of gameplay while memory permits. The runtime checks free RAM and Windows commit headroom before retaining more. Some startup work may take longer in exchange for fewer pipeline builds during play.
- Added GPU texture detiling, sparse texture allocation on supported hardware and compaction under VRAM pressure. Released unused shader data after warmup and reduced redundant graphics barriers.
- Reduced heap creation during busy transitions by allocating textures in larger blocks when VRAM permits. Limited GPU detiling scratch space to 16 MiB. Bursts can fall back to CPU detiling. Optional texture compaction now checks memory pressure before inspecting heaps and skips busy streaming queues.
- Fixed copy-queue and texture mapping races, shoreline color fringes and invalid ray-tracing geometry. Updated the volumetric lighting shader.

### Scheduling and diagnostics
- Fixed a delay where waiting on a CPU fence could start graphics-device initialization before there was any GPU work to finish.
- Adjusted command-list translation priority and CPU power policy. On supported hybrid CPUs, background decompression and in-game pipeline workers can use a separate set of efficiency cores. Worker counts now account for the processors available to the frame threads.
- Added timing details for long frames and reasons for DLSS Frame Generation pauses. The timing fields can overlap across threads. See the README for tuning and troubleshooting.
- These changes target stalls. Results depend on scene, driver, available memory and cache state.

### Installation and cache
- Use **VODKA-Setup.exe** for a per-user Windows install or **vodka-win64.zip** for a portable install. Verify either download with **SHA256SUMS.txt**. Existing portable installations can continue using the launcher updater.
- **Keep your existing cache.** The shader translator is unchanged from 0.5.5. The new executable refreshes the warm pipeline manifest and changed shaders can rebuild affected pipelines. The first launch can take longer.

### Credits
Thanks to the upstream larp and LarpCity contributors, OceanDrive, DarlingLucia, rison1337 for the shoreline fix (#443), and Xmarc / [recompdev](https://github.com/recompdev/tequila) for Tequila's scheduling, pipeline retention and hitch diagnostics work. VODKA adapts those changes with its own memory limits and camera-data checks.

## 0.5.5 — Warm Pipeline Manifest, Red Smoke Compiler Fix, Ray Reconstruction Moiré Fix, 16:10, Languages & Launcher Polish

> **First launch after upgrading (~5–7 min one-time, >92% cache preserved):** Fixing the `narrow_guarded_selects` shader compiler bug triggers a one-time CPU DXIL re-translation and recompiles only the ~5% of pipelines (`~5,520` of `107,356`) whose DXIL actually changed — **over 92% of your existing D3D12 pipeline blobs remain cached on disk**. Every launch after that uses the new **Warm Pipeline Manifest** (`warm-manifest-v1.bin`) and completes startup in **~10 seconds**.

### Startup Speed & Pipeline Caching
- **Near-instant warm launches via `warm-manifest-v1.bin` (ported from `larpcity/larp`):**
  - Persists a validated mapping from title pipeline keys to on-disk blob hashes (`crates/larp-gpu/src/pipeline/manifest.rs`), skipping ~97% of already-cached graphics pipelines (`~104,665` of `107,356` in ~70 ms) without re-translating shaders or rebuilding host descriptions (`LARP_WARM_MANIFEST=0|1|verify`, default on).
- **Hide "Compiling pipelines" banner option (#223):**
  - Added **Hide Compiling Pipelines Banner** in **Settings → Graphics** (`LARP_HIDE_PIPELINE_BANNER=1`) to hide the top-of-screen banner while background compilation continues.

### Visual & Shader Fixes
- **Fixed red/orange smoke & explosions at night and indoors (#222 — huge credit to Heyguys34 for isolating `6a17862db2c70793` and the `FOLD` pass):**
  - Fixed a live-arm corruption bug in `narrow_guarded_selects()` (`crates/larp-shader/src/emit/bitcode/opt.rs`) where dead `select` instructions (`uses == 0`) mutated operands shared with live arms during the backward pass, stripping the `Texture3D` volumetric ambient Red channel on `ptfx_PS_alphathreshold_mv_uvdistort` and ~5,500 affected pipeline permutations.
- **Fixed bright screen-door moiré in DLSS Ray Reconstruction (PR #242 by @Jaerin):**
  - Preserved the signed normal-to-view dot product in `crates/larp-gpu/src/rr/convert.rs` and clamped `saturate(abs(NoV))` inside `EnvBRDFApprox2` so back-facing normals no longer collapse to grazing angles.
- **Cleaned retired shader overrides from the release package (#227):**
  - Excluded 13 retired `.dxil` files from `vodka-win64.zip` (now ships 163 active shaders instead of 176).

### Frame Generation & Display
- **Fixed `frame_generator = xess` in `settings.ini` silently falling back to DLSS FG (#265):**
  - `dlssfg::ask_generator()` now retains `3` (`xess`) and `xefg::asked()` falls back to `settings.ini` when `LARP_XESS_FG` is unset.
- **Cleaner DLSS-G re-arm & fewer sync-present mutex skips (#227):**
  - Split `dlssg_rearm()` into a clean two-frame `Off → On` transition to eliminate same-frame duplicate `slDLSSGSetOptions` calls.
- **16:10 resolutions & auto-ultrawide support (PR #233 by @SixEyedVixen):**
  - Added `3840×2400`, `2560×1600`, `1920×1200`, `1680×1050`, and `1280×800` presets with automatic `larp-ultrawide` scaling and proper UI plane backbuffer budgeting.
- **Dynamic Default resolution label (#227):**
  - Resolution dropdown now shows `Default (3840×2160 · Series X)` or `Default (1920×1080 · Series S)` dynamically based on the active console profile.

### Languages, Controls & Launcher Quality-of-Life
- **In-game Language selector + 12-language Launcher UI (#231, building on PR #137 by @megumiss):**
  - Added **Game Language** in **Settings → Game & Paths** (`LARP_GAME_LANGUAGE`, supporting all 13 title locales via `GetUserDefaultLocaleName` and `XPackageGetUserLocale`).
  - Added **Launcher Language** selector supporting 12 languages: English, Simplified Chinese, Traditional Chinese, Spanish, Portuguese (Brazil), French, German, Russian, Italian, Polish, Turkish, and Korean.
- **Auto-minimize launcher while playing:**
  - Automatically minimizes `vodka-launcher.exe` when the game starts and restores it on exit (default on; helps prevent WebView2 from interfering with NVIDIA Instant Replay / ShadowPlay).
- **Configurable Texture Retention Cache Budget in Launcher (#263):**
  - Exposed **Texture Retention Cache Budget (MiB)** (`LARP_KEPT_MIPS_MB`) under **Settings → Advanced** so 16–32 GB GPUs can keep more streamed texture mips resident in VRAM.
- **Right-stick minigame KBM prompts & control-enabled detection:**
  - Replaced `(R)` right-stick prompt glyphs in KBM mode with `Mouse` / directional mouse labels (`crates/larp-game/src/prompts.rs`) and upgraded `native_actions.rs` to check the title's per-control resolved enabled bit (`[control + 0x158] & 2`).

## 0.5.4 — 8 GB VRAM DLSS Frame Gen Hotfix, 32 GB Compile RAM Guard & PC Setup Pagefile Fix (No Shader Recompile)

Drop-in hotfix over `v0.5.3` with **zero shader or pipeline cache invalidation** (all `v0.5.3` compiled shaders and pipelines stay intact):

- **Fixed DLSS Frame Generation shutting itself off past ~7 GB VRAM on 8 GB GPUs:**
  - Accepted `sl::Result::eWarnOutOfVRAM` (`39`) in `slDLSSGGetState` alongside `slDLSSGSetOptions` (`dlssg_result_ok`). Previously, Streamline's non-fatal VRAM warning made `dlssg_state()` return `None`, causing the stuck-FG watchdog to shut off working DLSS Frame Generation every 90 frames.
- **Fixed physical RAM exhaustion / pagefile thrashing during startup pipeline compilation on 32 GB PCs (#239):**
  - `wait_for_commit_headroom` now monitors both virtual commit (`ullAvailPageFile`) and available physical RAM (`ullAvailPhys`), throttling extra bulk compile workers whenever either drops below 2 GiB until both recover above 3 GiB, and caps default 32 GB RAM worker concurrency at 8.
- **Fixed false PC Setup pagefile free-space warning when the pagefile is on a non-`C:` drive (#236):**
  - PC Setup now reads the actual configured drive(s) from Windows `PagingFiles` / `ExistingPageFiles` instead of always checking free space on `C:`.

## 0.5.3 — Stability, Mouse Smoothness, Visual Fixes, GPU Crash Prevention & Faster Startup Compiles

> **Partial pipeline rebuild on first launch:** The mirror makeup shader fix (`larpcity/larp` #3260 + #3261) triggers a quick one-time CPU DXIL re-translation and rebuilds ~6,000 affected pipelines through the GPU driver (~93% of existing pipeline blobs remain cached on disk). Startup worker scaling has also been upgraded to speed up that rebuild.

### Mouse & Camera Smoothness
- **Fixed mouse camera stepping/stutter at locked frame rates:**
  - Spawned a dedicated `HWND_MESSAGE` raw-input thread (`vodka-raw-mouse`, `RIDEV_INPUTSINK`) so raw mouse reports accumulate in real time instead of beating against the title's once-per-frame `PeekMessageA` pump (`LARP_MOUSE_RAW_THREAD=0` opt-out, automatic fallback).
  - Packed `(dx, dy)` into an indivisible lock-free `AtomicPair` and extended multi-camera latch sharing across the same engine tick (`ENGINE_TIME_MS`).
- **Fixed fast mouse-turn motion-vector breakup (#117 — ported from `larpcity/larp` PR #3362 / SASKOMANDO):**
  - Removed the title's ~330 deg/s camera turn-rate clamp (`0x87_52D4`, opt-out `LARP_TURN_LIMIT=1`) so DLSS/XeSS and Frame Generation get accurate motion vectors during quick flicks.

### Visual Fixes
- **Fixed mirror makeup turning faces dark and glossy (#199 — ported from `larpcity/larp` PRs #3260 + #3261 by @iPixzl):**
  - Routed compact pixel exports to the enabled `SV_Target` rows (`CB_SHADER_MASK`) and bounded the decoration blur's scalar table SRV reads so out-of-bounds reads return zero as on console.
- **Fixed blue/red/purple haloing & outlines around water and edges (#215 — ported from `larpcity/larp` #1816 by @hasmangreg & @ivorycrayon):**
  - Bounded host alias-pool overlaps to each pair's common console bytes scaled to host size (`LARP_ALIAS_OVERLAP_LIMIT`, default on).

### Stability, Crashes & GPU Device-Removed Prevention
- **Fixed GPU device-removed (`0x887A0005` / `0x887A0006`) & async-compute illegal state barriers (#206, #165, #220):**
  - Stopped `PreludeWork::Fills`, `card_constants_at`, and `own_use`/`own_back` from emitting graphics-only resource states (`GENERIC_READ`, `PIXEL_SHADER_RESOURCE`, etc.) on `D3D12_COMMAND_LIST_TYPE_COMPUTE` command lists, hardened compute enhanced-barrier sanitization, and added an **Async Compute Queue** toggle in **Settings → Advanced** (`LARP_ASYNC_COMPUTE=0` when off).
  - Ported 11 upstream stability fixes from `larp` / Clancy `v1.7.1`: cross-queue RT ordering (`rt_read`/`rt_write` in `Touch::meet`), `PERFORM_UPDATE` BLAS geometry/flag validation (`#5464`), owned `Shifts<B>` backing buffers + `VIEW_SLACK = 4096` for typed buffer views (`#5488`/`#5522`), post-refresh `HeapPass` stamp publication (`#5504`), relay-merge `write_mapped`/`take_stored` + off-lock shadow retirement (`#5122`/`#5470`), `wcheap` read-lock unlock guard (`#5466`), unaligned `Bytecode` reads in `create_stream` (`#5473`), `QueuedRequest` `IDStorageFile` lifetime pins (`#5461`), and `xasync` completion queue/routine retention (`#5490`).
- **Fixed pipeline compilation worker deadlock on low commit headroom (PR #209 adapted, thanks @Ioneelll):**
  - Moved `wait_for_commit_headroom` before popping work so workers `>= 2` never sleep while holding queued pipelines, exiting cleanly once bulk startup finishes (`COMMIT_LOW_BYTES = 2 GiB`, `RESUME_BYTES = 3 GiB`).
- **Faster & safer startup pipeline compilation (ported from `larpcity/larp`):**
  - Scales startup menu-hold workers up to 100% of logical cores capped by installed RAM (4 on 16 GB, 6 on 24 GB, 12 on 32 GB, 16 on 64 GB, 24 on >64 GB; extra burst threads exit once gameplay begins) and accepts `LARP_PRELOAD_THREADS` / `LARP_PRELOAD_CPU` alongside `LARP_PIPELINE_WORKERS`.
- **Fixed 8 GB VRAM FPS collapse after 15–20 minutes (#210 — PR #186 by @Pharex38):**
  - Restored `D3D12_RESIDENCY_PRIORITY_HIGH` on alias-pool heaps for `<10 GiB` GPUs (`LARP_RESIDENCY_ALIAS_POOL`, default on).
- **Fixed XeSS FG + NVIDIA Reflex sleeper contention (#224):**
  - Automatically pauses raw NVAPI Reflex while Intel XeSS Frame Generation runs its own XeLL pacer (`LARP_REFLEX_WITH_XEFG=1` opt-in override).
- **Fixed DLSS-G stuck recovery & out-of-VRAM error code (#205, thanks @ghosted111):**
  - Corrected `RESULT_WARN_OUT_OF_VRAM` from `24` (`eErrorExceptionHandler`) back to `39` (`eWarnOutOfVRAM`), fed persistent `dlssg_state() == None` failures into stuck-FG recovery, and logged `dlssg_rearm()` results.
- **Fixed MFG-Unlocker 3×/4× detection on RTX 20/30/40 (#198, thanks @ancodctrl):**
  - Detects loaded MFG-Unlocker DLLs so 3×/4× stays selectable on older RTX cards (`LARP_MFG_STREAMLINE_MOST=1` opt-out, while still honoring `stepped_down_max`).
- **Fixed live F10 frame-rate cap changes applying the previous value (#219, thanks @41437y):**
  - `apply_live_fps()` now applies the new interval immediately and guards against stale `SetFrameIntervalX` calls from the title during commit.
- **Fixed DirectStorage audio/streaming slowdown on busy CPUs (#185, thanks @zaafonin):**
  - Restored decompression worker priority to `THREAD_PRIORITY_NORMAL` (while keeping audio threads protected at `HIGHEST` / `TIME_CRITICAL`).
- **Slab backing for oversized ray-tracing BLAS (#158 — RT fix from PR #178 by @Jaerin):**
  - Added dedicated slab backing for oversized bottom-level RT acceleration structures while keeping `LARP_WAIT_PIPELINES` non-blocking by default.
- **Fixed 1 px-short borderless window when tearing is disabled (#207 — PR #196 by @endcerro):**
  - Stopped `LARP_NO_TEARING` and oversized swap chains from forcing the 1 px-short composed borderless mode (`LARP_BORDERLESS_COMPOSED=1` opt-in).
- **Cross-platform release zip entry paths (PR #179 by @endcerro):**
  - Release archives now use forward-slash `/` paths cleanly on Windows PowerShell 5.1.

## 0.5.2 — DLSS Frame Gen Pacing Fix, Explicit VSync, Deferred-List Crash Fix, RT Compaction, Weather Fix & Community PRs (No Full Shader Recompile)

Drop-in update over `v0.5.0`/`v0.5.1` with **zero shader-translator cache invalidation** (all `v0.5.0` compiled shaders stay intact; only the single particle light-atlas replacement shader `2561af9577c47289` recompiles):

- **Fixed DLSS Frame Generation pacing, camera jumpiness, random cut-outs & inflated FPS overlay (#156, #157, #161):**
  - Restored the proven Streamline 2-buffer swap-chain and tagging path (re-enabling RTX 50 hardware flip metering and eliminating the `v0.5.0` sync-present mutex sawtooth), with optional `LARP_SL_BUFFERS` (`2..=8`, default `2`).
  - Expanded the DLSS-G input copy ring (`COPY_SLOTS = 12`), persisted `slDLSSGSetOptions` step-down so Ada/Ampere cards never churn options per present, auto-promoted Reflex `Off -> On` while DLSS FG is active, disabled Streamline debug text, cleanly disabled DLSS-G during `ResizeBuffers`, and replaced fabricated generated-frame counts with a honest 5-present post-rearm grace window.
- **Explicit VSync toggle + Streamline DLSS-G VSync support (#145, thanks @thesedperson):**
  - Added a dedicated **VSync** toggle (`LARP_VSYNC=1`) beside **Allow Tearing** in **Settings → Graphics**.
  - Wired `is_vsync_support_available` from `slDLSSGGetState` and switched presents to `Present(1, 0)` when VSync is on and supported (including Streamline DLSS-G), logging `tearing`, `vsync`, and `sync_interval`.
- **Fixed background / minimized crash in `nvwgf2umx.dll` on deferred list threads (`0xC0000005`):**
  - Pinned every COM object pointer (`Pipeline`, `Resource`, `Heap`, `Signature`, query heaps, barriers, copy textures) recorded into deferred command lists (`thin.rs`) via `IUnknown::AddRef` until translation finishes or drops.
- **Fixed cars vanishing when shot/crashed & RT copy refusals (#158, #66, #164 — PR #154 by @NAJEMWEHBE):**
  - Preserved `Structure::compactable` across in-place RT acceleration-structure updates, kept custom user `LARP_*` environment overrides intact (#57), and added `pnpm` preflight checks to `build-release.ps1` (#128).
- **Fixed 32 GB RAM exhaustion during shader/pipeline compilation (#149, #129 — PR #153 by @NAJEMWEHBE):**
  - Bounded the pipeline blob writer queue (`min(256 MiB, commit_headroom / 8)`) with Condvar backpressure and shared a single D3D12 device across offline shader preparation.
- **Ray Reconstruction descriptor ring & tight-budget VRAM headroom (#114, #99 — PR #150 by @NAJEMWEHBE):**
  - Replaced per-frame `CreateDescriptorHeap` + destroy in RR G-buffer conversion with a persistent shader-visible descriptor heap ring, lazy optional guides, and reserved tight-budget VRAM headroom.
- **DLSS / CPU polish (#67, #88, #40 — PR #151 by @NAJEMWEHBE) & particle light-atlas `precise` restore (#106 — PR #152 by @NAJEMWEHBE):**
  - Monotonic `DLSS_MOST` (never transiently drops 4× on resume), non-finite/non-positive `pre_exposure` sanitization, direct `list7.OMSetDepthBounds` (no per-call `QueryInterface`), zero-alloc stack tag arrays in `streamline::tag()`, and restored 1,721 `precise` qualifiers on `2561af9577c47289.compute.hlsl`.
- **Automatic foreign `shader-replace` safety & PC Setup cleanup:**
  - Automatically falls back to the unreplaced translated shader if D3D12 refuses a root signature or PSO using a foreign/stale `shader-replace` override, and flags foreign shader packs in **PC Setup** with one-click **Remove foreign shaders**.
- **Experimental Dynamic Weather Fix (opt-in, off by default):**
  - Ported from `sov87/larp-weather-fix` & LarpCity PR #3715 (`@sov87`, `@maxdoorman`, GPL-3.0-or-later) with atomic 11-hook install and full rollback on partial failure. Enable under **Settings → Game → Dynamic Weather Fix (Experimental)** (`LARP_WEATHER_FIX=1`).
- **Launcher & XeSS UX polish:**
  - Clarified Intel's hardware 2× cap for XeSS Frame Generation on NVIDIA/AMD GPUs (3×/4× require Intel Arc), auto-clamped 3×/4× to 2× in the launcher for FSR and non-Intel XeSS, and removed the broken `Ray Tracing: Off` toggle (migrating legacy `rt: "off"` configs to hardware RT).

## 0.5.1 — Audio Crackling & Frame-Pacing Hotfix (No Shader Recompile)

Drop-in hotfix over `v0.5.0` with **zero shader-cache or PSO-cache invalidation** (all `v0.5.0` compiled shaders stay intact):

- **Fixed audio crackling regression on 6-core / busy CPUs:**
  - `placement::SetThreadPriority` now always preserves `THREAD_PRIORITY_TIME_CRITICAL` so the game's real-time audio mixer is never clamped down to `ABOVE_NORMAL` on `<=12T` CPUs.
  - Restored `THREAD_PRIORITY_HIGHEST` for `larp-apu` (Opus audio decode) and `larp-dsp` (FFT convolution reverb) on all CPUs so heavy render/translator threads never preempt audio.
- **Fixed frame pacing & micro-stutter across 30/40/60 FPS caps and 8C+ CPUs:**
  - Restored frame-cap `SPIN_MARGIN` from `250 µs` back to `1500 µs` (`1.5 ms`) to absorb Windows `sleep()` timer overshoot for smooth capped frame pacing.
  - Restored `larp-relay` (GPU submit) and `larp-land` (fence landing) worker priority to `ABOVE_NORMAL` on `<=12T` CPUs and full MMCSS `"Games"` on `>12T` CPUs instead of dropping them to `NORMAL`.
  - Ported LarpCity `#5602`: raised `fence_wait_detour` `WaitOnAddress` safety-net timeout from `1 ms` to `25 ms`, eliminating tens of thousands of spurious 1 ms OS timer wakeups per session.
  - Restored DirectStorage decompression workers to `BELOW_NORMAL` priority so streaming bursts never preempt frame submission or audio.

## 0.5.0 — Massive City CPU Speedup (+27%), Intel XeSS 3.0.2 (SR & FG), RTX 50 White Cutscenes Fix & NVIDIA Visual Overhaul

> **One-time shader recompile:** This release includes DXIL compiler optimizations and the RTX 50 auto-exposure fix, so your shader cache will rebuild once after updating (click **Prepare Shaders** before playing). All saves, settings, and runtimes stay intact.

### Major Performance (+27.1% CPU-bound City FPS)
Measured in symmetric alternating A/B runs vs `v0.4.15` on an RTX 3070 + 6C/12T CPU (Series S, RT Hardware):
- **City Spin (CPU-bound, 720p DLSS Ultra Perf):** `30.60 → 38.90 FPS` (**+27.1%**), 1% low `28.10 → 34.80 FPS` (**+23.8%**), median CPU frame prep `9.00 → 5.90 ms` (**−34.4%**).
- **City Spin (1080p DLSS Quality):** `28.70 → 31.20 FPS` (**+8.7%**), 1% low `26.00 → 28.70 FPS` (**+10.4%**), median CPU frame prep `9.60 → 5.10 ms` (**−46.9%**).
- **Prologue (GPU-bound, 1080p DLSS Quality):** `50.20 → 51.40 FPS` (**+2.4%**).
- **What's under the hood:**
  - Multi-threaded deferred command lists + true async compute queue enabled by default, batch-stealing `thin::submitted` with priority promotion, lock-free `HostHeap::make_from` / `resource::hosted` / `DONE_WAITERS`, and `WaitOnAddress` fence waits.
  - Zero-copy standing descriptor table fast path, `byte_views` SRV cache (~2,500 SRVs/frame), `HostList` MRU/dirty-mask tracking, minimal-span `SetRoot32BitConstants`, sharded barrier-aware heap-feed coalescing, O(1) wave-batched `mips_send`, and 128-byte unrolled AVX2 `safecopy`.
  - 6-core scheduler pack (bounded watch backoff, empirical 6-translator default, 4-class DirectStorage priority, ToolHelp32 D3D Background Thread throttling, `NtQuery` overlay telemetry) and 8 GB VRAM shield (cold-residency tuning + fixed `0x887A0001` illegal `SetResidencyPriority` on placed mips).
  - Shader compiler upgrades: OceanDrive `fold_simple_diamonds` + 4-lane descriptor loads, CFG simplification (`#3758`), parallel shader indexing, and cold-compile dedup (`#4434`).

### Intel XeSS 3.0.2 Super Resolution & Frame Generation (2×–4×)
- **Full Intel XeSS 3.0.2 support:** Works on **NVIDIA GPUs** as well as Intel/AMD. Includes **XeSS Super Resolution** and **XeSS Frame Generation (2×, 3×, 4×)** with **1-click Install XeSS** in the launcher (Play, Settings, and Runtimes, verified via pinned SHA-256).
- **Recommended Frame Generation:** In testing on NVIDIA GPUs, **XeSS Frame Generation** currently delivers the smoothest frame pacing and cleanest horizontal camera pans compared to DLSS FG and FSR FG.
- **Streamline DLSS-G overhaul:** Upgraded Streamline swap chains to 4 back buffers (`LARP_SL_BUFFERS`, default `4`), proxied direct command queue + DXGI factory, automatic NVIDIA Reflex On when DLSS FG is active, `use_markers_to_optimize = false`, `VALID_UNTIL_PRESENT` tagging, and validated camera/projection constants (`LARP_SLFG_NO_CAMERA=1` toggle) + Alt-Tab and map-screen auto re-arm (`#67`).

### Visual & Stability Fixes
- **RTX 50 white cutscenes / auto-exposure runaway fixed (PR #142 by @nuntax; fixes #39, #40, #54, #90, #115, #146):** Stops `narrow_raw_loads` from shifting leading components on wide `rawBufferLoad` calls, fixing solid-white 21:9 letterboxed cutscenes on Blackwell / 610.x drivers while keeping trailing-component trimming.
- **NVIDIA black objects, tree model swapping & flickering fixed (#109, #31, #63):** Retired 13 hand-written graphics-stage shader replacements that lacked the `#2811` `USER_ZERO` fix and added automatic stale-shader pruning during launcher updates (all 92 compute replacements remain active).
- **Unbounded commit charge during shader/pipeline compilation fixed (#129):** Throttles bulk pipeline compilation workers automatically whenever Windows available commit headroom runs low (plus `LARP_PIPELINE_WORKERS` override).
- **Ray-traced sunlight leaks indoors fixed (#66):** Applied `fast_trace_flags` only to TLAS ray queries instead of BLAS geometry.
- **Prevent display sleep & zombie headless window (#96, #121):** Keeps the display awake during gamepad play (`SetThreadExecutionState`) and exits cleanly if the game window handle is destroyed externally.
- **20-second stall stack dumps & clearer crash diagnostics (#122, #119, os error 1455):** Captures thread stacks at 20 s (before the title's 30 s watchdog kills the process), classifies `0xC0000005` watchdog exits and Windows pagefile OOM (`os error 1455`) accurately, and moves noisy `RT-HOST` messages off stderr (`#42`).

### New Launcher Controls & Polish
- **World & Performance sliders (applied live):** Draw Distance, Crowd Density, and Traffic Density under **Settings → Graphics** to cut CPU load in the city.
- **Allow Tearing toggle (#145):** Turn Off under **Settings → Graphics** (`LARP_NO_TEARING=1`) if you see horizontal tearing on non-VRR or hybrid laptop displays.
- **20 FPS cap option (#144):** Added `20` to FPS Cap choices (Play, Graphics, and F10 menu) for lower-end CPUs pairing a 20 FPS base with 2×/3× Frame Generation.
- **Subrender Workers clamped to 5–8 (#95):** Matches the runtime bitmask cap so selecting higher values never silently falls back to 5.
- **Launcher fixes:** Clear `Experimental` badges (`#79`), `dataDir` path warning (`#60`), fixed failure banner action buttons (`refineFailureNotice`), and merged community PRs `#74` (window restore) and `#82` (runtime download polish).

## 0.4.15 — Fixed v0.4.14 Package (Correct Game Executable)

- **v0.4.14 shipped an old `vodka.exe`:** the v0.4.14 download had the new launcher but a game executable from before v0.4.12. Ultrawide, DualSense triggers and haptics, DLAA / Ultra Quality, the City CPU Pack, the NVIDIA black-objects fix and the `mods` folder did not work, even though the launcher showed their options. This release ships the right `vodka.exe` with everything listed for 0.4.12–0.4.14. Update and everything works as described; no settings change is needed.
- **Release check:** both programs now carry a build ID, and the release script refuses to package an executable from any other build, so this cannot happen again. `vodka.exe` writes its build ID at the top of its log.
- **VI-Ultrawide credits** are back in `licenses\` (left out of the v0.4.14 zip).

## 0.4.14 — City CPU Pack (+7% FPS), DualSense Adaptive Triggers & Haptics, DLAA / Ultra Quality, Simple F9 Overlay

Drop-in update over `v0.4.13` with **zero shader-cache or PSO-cache invalidation**:

- **City CPU Performance Pack (+2.25 fps / +7.4% median in city A/B benchmark on RTX 3070, even larger on CPU-bound setups):**
  - **8-shard fed graphics heap (`#3859`):** eliminates global mutex contention across worker threads and copies upload bytes outside the lock.
  - **Pager refusal spin-loop backoff (`#3746`):** stops streaming threads from burning a full CPU core when VRAM budget saturates in the city.
  - **Intel `CLZERO` load-time binary patching (`#4648`):** replaces Xbox `clzero` zeroing loops with native x86-64 thunks on Intel CPUs instead of trapping via Windows VEH exceptions.
  - **Multi-threaded row-band texture detile (`#3635`):** splits large (>= 16 MiB) texture detiles across up to 4 threads.
  - **Faster decompression, audio & memory:** `libdeflate 1.27` (3x faster zlib), `libopus 1.5.2`, XMA 2-level O(1) VLC + `quant_table()`, and 256 MB arena page retention (`LARP_ARENA_KEEP`, default 256 MB).
  - **Direct GPU alias copies (`LARP_ALIAS_DIRECT`):** copies same-family aliased textures directly on the GPU; opt-in `LARP_ASYNC_COMPUTE=1` for true compute queue.
- **DualSense adaptive triggers, PS5 rumble, light bar & USB haptics (#48, #52, #55):** ported from LarpCity (`#1525`, `#840`, `#1380`, `#1672`) with launcher controls under **Controls** (adaptive triggers, trigger strength, light bar, USB haptics).
- **Native / DLAA and Ultra Quality upscaler modes (PR #46 by @endcerro):**
  - **Native / DLAA (1.0):** renders at full output resolution (DLAA on DLSS, Native AA on FSR). Series X only (hidden and safely clamped to Quality on Series S).
  - **Ultra Quality (0.77):** 1472x832 at 1080p, between Quality and Native, works on both profiles.
- **Simple F9 Performance Overlay:** pressing **F9** now cycles **Off → Simple** (compact 2-row corner HUD: FPS, frame-gen rate, frame time, and 1% low) **→ Full** (graph, lows, GPU, CPU, busiest thread, RAM, VRAM breakdown, pipelines) **→ Off**. `LARP_PERF_OVERLAY=mini` starts in Simple mode.
- **Controller tutorial pop-ups fix:** detects connected Xbox/XInput controllers at startup (matching PlayStation detection) so tutorial pop-ups show controller prompts instead of keyboard keys.
- **Smarter crash banner & launcher guard (#32):** GPU reset (`0x887A0005`) banners only suggest fixes not yet applied in PC Setup (with 1-click **Apply missing fixes** / **Open Graphics Settings** / **Open Logs Folder** buttons), and the launcher refuses to spawn `vodka-launcher.exe` recursively if mistakenly selected instead of `vodka.exe`.

## 0.4.13 — Ultrawide, CPU in the Overlay

- **Ultrawide support (#35):** new **Ultrawide** toggle in the Graphics page. With it on, the game renders at your monitor's own resolution (21:9 such as 3440x1440, 32:9 such as 5120x1440, or any other shape) with the HUD, menus and loading art laid out for it. This is [VI-Ultrawide](https://github.com/outcome/VI-Ultrawide) v0.1.9 by **outcome**, built into `vodka.exe`; thanks to outcome for it. Options (fixed resolution, FOV, HUD size) are in `ultrawide\uw-options.ini`. Off by default.
- **CPU in the performance overlay (F9):** VODKA's CPU use, the whole PC's, and the busiest thread as a share of one core (shown in orange from 90 %, where that thread limits the frame rate).

## 0.4.12 — Black Textures Fix, PC Setup, Mods Folder

- **Fewer black or flashing cars, faces, props and terrain on NVIDIA (#31, #36, #38):** ported LarpCity's fix (PR #2811) for an NVIDIA driver bug that hands some shaders an older draw's data, which got worse over a session and happens on every VRAM size. The shader cache is rebuilt once after updating.
- **New PC Setup page:** checks pagefile, NVIDIA shader cache profile, the GPU used on two-GPU PCs, hardware-accelerated GPU scheduling, driver, game files, controller remappers, overlays, RAM and disk, and the right settings for your VRAM (Series S; texture detail −2 on 6 GB cards). **Apply all recommended** fixes them in one go. Opens once on first start.
- **Import saves from LarpCity:** PC Setup finds LarpCity saves (or a folder you pick) and copies them in, backing up your VODKA saves first.
- **Mods folder:** `.dll` / `.asi` mods in `mods\` beside `vodka.exe` load before the game starts (ported from LarpCity; `.asi` files beside ViceHook are left to it; `LARP_NO_MODS=1` turns it off).
- **MFG-Unlocker menu no longer pops up on first start:** VODKA already configures it; open it with its hotkey when you need it.
- **Clearer crash messages:** `0xE06D7363` crashes now say what failed with a hint, and crashes while preparing shaders get their own advice (click Prepare Shaders again; it continues where it stopped).
- **NVIDIA only:** VODKA is now stated as NVIDIA-only. AMD users: please use LarpCity's AMD build.

## 0.4.11 — Series S at 4K Crash Fix

- **Series S no longer crashes at start with a 4K output (`0x80000003` at `+0x247af2d`):** switching the console profile to Series S after playing on Series X (which saves a 3840x2160 output), or choosing 4K on Series S, crashed the game right away. VODKA now sizes the title's back-buffer memory for 4K on both profiles.

## 0.4.10 — Update Mirror

- **Updates keep working when GitHub is down:** the launcher checks GitHub first and falls back to the mirror at [git.gtahub.st/skuza/vodka](https://git.gtahub.st/skuza/vodka) when GitHub cannot be reached or the download fails. Each download is still checked against the `SHA256SUMS.txt` of the release it came from.

## 0.4.9 — Foliage Vertex Explosion Fix

- **No more vertex explosions on palms, plants and ground cover (#16):** the four hand-written mesh shader replacements added in v0.4.6 (`adc5c689`, `89a62261` foliage, `a6a6702e` ground cover, `b7a81f5b` PBR mesh) are no longer shipped, and `vodka.exe` skips them even if an older copy is still in `shader-replace\` (the launcher update only adds files); the layer's own translated shaders are used for them again. The foliage ones mixed up meshlets in packed groups, so some triangles joined vertices from the wrong meshlet. Thanks to @dliedke for narrowing it down.

- **Clearer crash message (#12, #15):** when VODKA itself stops on an internal error, the launcher now says so and shows where, instead of blaming VRAM, the pagefile or the GPU choice.

## 0.4.8 — Borderless Letterboxing on 16:10 & Ultrawide, Community & Support Links

- **Borderless fullscreen keeps the picture's shape (PR #22 by @SixEyedVixen):** on monitors that are not 16:9 (16:10 such as 2560x1600 or 1920x1200, ultrawide such as 3440x1440), borderless mode no longer stretches the 16:9 picture. The game window is sized to the picture and centred, with black bars over the rest of the monitor; the bars hide when the game is minimized and follow the window to another monitor or after a display or scaling change. 16:9 monitors behave as before. `LARP_BORDERLESS_STRETCH=1` brings back the stretched picture. Not applied under Wine.
- **Launcher:** new **Join Fluxer** (VODKA community server) and **Support VODKA** (Ko-fi) buttons at the bottom of the sidebar, above the version card. They open in your default browser.
- **README:** links to the [VODKA Fluxer server](https://fluxer.gg/KWtkSeP9) and [Ko-fi](https://ko-fi.com/skuza).

## 0.4.7 — AMD RX 9070 XT `amdxc64.dll` Crash Fix, Async Opus/DSP Audio Crackling Cure, O(1) XMA Cursor & Fixed Launcher Crash Log Reader

Drop-in stability & audio hotfix over `v0.4.6` built with **Fat LTO (`x86-64-v3`)** and `vodka-launcher.exe` `0.4.7`:

- **AMD RDNA4 / RX 9070 XT `amdxc64.dll+0x861b9f` Crash Fix (Issue #8, LarpCity `#1723`):**
  - `getDimensions` on descriptor-heap buffers now uses a dedicated non-uniform handle (`size_view_handle` in `lower.rs`), `merge()` keeps uniform and non-uniform heap-handle indices apart (`heap_index_kinds` in `opt.rs`), and `fold_uniform_wave_reads` no longer clears `nonUniformIndex` on handles feeding `getDimensions`. Fixes the repeatable `0xC0000005` (`read 0x8`) crash in `amdxc64.dll` during shader compilation on RX 9070 XT (Adrenalin 25.x / 26.x).
- **Audio Crackling Fix — Async Opus Decode & DSP Reverb + O(1) XMA Reads (Issue #7, LarpCity `#3858` & `#3828`):**
  - **Async Opus & DSP Convolution (`apu.rs`, `dsp.rs`, `LARP_AUDIO_ASYNC`, default on):** Moves Opus packet decoding (`1..=4` `THREAD_PRIORITY_HIGHEST` workers) and 1024-frame FFT convolution reverb (`1..=2` `THREAD_PRIORITY_HIGHEST` workers) off the title's real-time audio mixing thread, preventing audio crackles during frame pacing or streaming spikes.
  - **O(1) Sequential XMA Frame Cursor (`xma.rs`, `audio.rs`):** Adds `PacketCursor` to carry the within-packet frame index across sequential XMA reads instead of rescanning from `first_frame_bit` on every frame (`O(N^2)` → `O(1)`).
- **Fixed Launcher Crash Log Lookup (`launcher/src-tauri/src/process.rs`, Issue #9):**
  - Fixed `read_recent_crash_tail` resolving `data\data\7952987A\crashes.log` instead of `data\7952987A\crashes.log`, so exact `0x80000003` offsets (like `+0x2237178` missing/corrupt `appdata0.rpf`) and faulting DLLs are now diagnosed reliably.

## 0.4.6 — Live Mid-Game KBM/PS5/Xbox Button Prompts, Native PS5/DS4 Controller Support (No SDL3 Needed), Crash Diagnostics & LarpCity Stability/Streaming PRs (0% Shader & PSO Cache Impact)

Drop-in update over `v0.4.5` with **0% DXIL shader-cache and 0% PSO-cache invalidation** (all cached shaders, pipelines, saves, settings, and runtimes stay intact). Built with **Fat LTO (`x86-64-v3`)** and `vodka-launcher.exe` `0.4.6`:

- **Live Mid-Game Auto-Switching Button Prompts (`Prompts = auto` — KBM ↔ PS5 ↔ Xbox, ported from LarpCity `#3135`):**
  - Embeds PC key caps, PlayStation symbols, and stock Xbox icons together into a single live Scaleform icon movie (`larp_live.LiveIcon`) with an `ApplicationDomain.getDefinition` detour, so **every prompt already on screen** (HUD, instructional buttons bar, weapon wheel, map, settings, doors, vehicles, QTEs) switches live on the very next frame based on the last active input device, with stick-drift filtering and a 4-count raw mouse motion threshold so bumping the desk doesn't flip prompts.
- **Native Windows HID PlayStation Controller Support (`gameinput/playstation.rs`):**
  - DualSense, DualSense Edge, DualShock 4, and Sony Wireless Adapter now work out of the box over **USB and Bluetooth** with **zero `SDL3.dll` required** (automatically falls back to native HID whenever SDL3 is not installed or doesn't claim the pad), fixing "No controller input" reports on PS5/PS4 pads.
- **Ported LarpCity Stability & Streaming PRs:**
  - **`#3033` (`fence.rs`, `queue.rs`):** Held queue `Wait`/`Signal` entries now retain a COM reference (`FenceRef`), preventing `0xC0000005` use-after-free crashes when a fence is released while queued.
  - **`#3951` (`dstorage.rs`):** Per-worker `ReOpenFile` handle pool eliminates Windows `FILE_OBJECT` lock serialization across storage workers (~4× faster parallel archive reads during loading and driving).
- **Friendly Crash Diagnostics in VODKA Launcher (`launcher/src-tauri/src/process.rs`):**
  - Automatically reads `data\7952987A\crashes.log` on non-zero exit and displays plain-English causes & fixes for `0xC0000005`, `0x887A0005`/`0x887A0006` (GPU device removed), `0xC0000409` (`WaterTarget`/iGPU/pagefile), `0x80000003` (exact `+0x...` game assertion offsets), and exit `78` (unsupported GPU).
- **Known Issue:**
  - **Glass RT reflections (#5):** the character's body and clothes are missing in glass ray-traced reflections (only hair/cap/beard silhouette appears); tracked in [#5](https://github.com/skuza-oss/vodka/issues/5).

## 0.4.5 — HDR10 Output, Ray Tracing Off Moved to Advanced & Missing `shader-replace` Pre-Launch Guard (0% Shader & PSO Cache Impact)

Drop-in update over `v0.4.4` with **0% DXIL shader-cache and 0% PSO-cache invalidation** (all cached shaders, pipelines, saves, settings, and runtimes stay intact). Built with **Fat LTO (`x86-64-v3`)** and `vodka-launcher.exe` `0.4.5`:

- **HDR10 Output (`hdr = on` / `LARP_HDR=1`, ported from Darner/bandaid):**
  - Queries Windows HDR display luminance via `IDXGIOutput6` (`XDisplayTryEnableHdrMode`), sets `DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020` + HDR10 static metadata on 10-bit swap chains, and falls back cleanly to SDR when Windows HDR is off.
  - Handles two-plane HDR10 presentation (Series S HUD plane over HDR10 scene) with sRGB→BT.2020→PQ UI conversion at configurable paper white (`LARP_HDR_PAPER_WHITE`, default 150 nits), PQ-encodes the in-game `F9`/`F10` overlays, and wires `TRANSFER_PQ` into FSR Frame Generation.
  - Selectable via **VODKA Launcher** (**Settings → Graphics → HDR10**), the in-game **F10 → Picture** menu, `settings.ini` (`hdr = on | off`), or `LARP_HDR=1`.
- **Moved Ray Tracing Off to Advanced (`launcher`):**
  - Removed **Ray tracing** from the **Play** screen Quick Settings and moved it to **Settings → Advanced** with a clear warning, since the title relies on hardware RTGI/reflections and turning RT Off causes broken indoor lighting and blown-out bloom.
- **Friendly Missing `shader-replace` Pre-Launch Check (`launcher`):**
  - Validates that the `shader-replace` folder exists beside `vodka.exe` before launching and shows a clear message telling users to extract the full `vodka-win64.zip` archive instead of failing with exit code 1.

## 0.4.4 — Redesigned VODKA Launcher UI (Downhill Revived-Style Shell, Archivo Typography & Interface Scaling) (0% Shader & PSO Cache Impact)

Drop-in launcher update over `v0.4.3` with **0% DXIL shader-cache and 0% PSO-cache invalidation** (all cached shaders, pipelines, saves, settings, and runtimes stay intact; `vodka.exe` runtime is identical to `v0.4.3` Fat LTO `x86-64-v3`):

- **New Downhill Revived-Style Launcher Shell (`launcher/src/shell.css`, `main.ts`):**
  - Clean sidebar rail with the VODKA wordmark and a persistent footer bar holding live status, **Prepare Shaders**, and the **Play / Stop** button.
  - Bundled **Archivo** webfont (`archivo-latin.woff2` / `archivo-italic-latin.woff2`, SIL OFL) and rebuilt layout strictly using the 14 existing theme tokens so every color theme continues to sync seamlessly.
  - Redesigned **Play** screen quick-settings rows, live FPS/stats panel, unified page headers, and cleaner **Settings** tab bar.
- **Interface Size / WebView Zoom (`Appearance → Interface size`):**
  - Added live UI scaling powered by Tauri's `getCurrentWebview().setZoom(...)` (with `core:webview:allow-set-webview-zoom` capability) and updated default window dimensions (`1040×700`, minimum `820×560`, dark `#0c0b0a` background on startup to prevent white flash).

## 0.4.3 — HDR-Safe AMD RCAS/CAS Sharpening (Replacing NIS) + Native Hybrid PC Keyboard & Mouse + PC Key-Cap Prompts (0% Shader & PSO Cache Impact)

Drop-in update over `v0.4.2` with **0% DXIL shader-cache and 0% PSO-cache invalidation** (all cached shaders, pipelines, saves, settings, and runtimes stay intact). Built with **Fat LTO (`x86-64-v3`)**, `_Mtx_init_in_situ` verified, `384/384` unit tests passing, and `vodka-launcher.exe` `0.4.3`:

- **HDR-Safe AMD RCAS & CAS Sharpening (`larp-gpu/sharpen.rs`, replaces NVIDIA NIS):**
  - Dropped NVIDIA NIS (`nis/` removed) and added native compute shaders for **AMD FidelityFX RCAS** (default — analytical anti-ringing lobe bounds + single-pixel denoise damping for RT/DLSS) and **AMD FidelityFX CAS** (3×3 contrast-adaptive micro-contrast), selectable live via **VODKA Launcher** (**Settings → Upscaling & Frame Gen**), the in-game **F10 overlay**, `settings.ini` (`upscaler_sharpener = rcas | cas`), or `LARP_SHARPENER`.
  - Both shaders wrap linear pre-tonemap HDR in a hue-preserving perceptual Reinhard transform with a local neighborhood radiance ceiling, eliminating NIS's dark halos, shimmering midtones, and bloom blowups.
  - Default upscaler sharpening is now subtle **`0.2` HDR-safe RCAS** (`Auto (0.2)`), easily adjustable (`0.1`–`1.0`) or disabled (`Off`) live.
- **Native Hybrid PC Keyboard & Mouse Support (ported from `CNF-Mouse-Keyboard`, `Night6767/NativeKeyboardandMouse`, `Darner`, and `larpcity/larp`, GPL-3.0-or-later):**
  - **Surgical Native RAGE Action Bridge (`larp-hle/native_actions.rs`):** Scroll-wheel weapon switching (`WheelUp`/`WheelDown` on foot and in Weapon Wheel, leaving Map zoom & Menus untouched), `H` headlights without ducking, `G` quick-throw / detonate explosives, `X` swap camera shoulder while aiming (suppresses jump), `Ctrl` underwater dive, `RMB` car/boat drive-by aim without braking or opening Weapon Wheel, and **0 ms** instant minigame right-stick detection (lockpicking, hotwiring, fishing).
  - **Per-Seat Driving, Boats, Aircraft & Smart Camera Auto-Center (`larp-hle/vehicle.rs`, `mouselook.rs`):** Land vehicles (`W`/`S` gas/brake, `Shift`/`Ctrl` lean, `Space` handbrake, `LMB` fire, `RMB` aim), boats (`Space` stays boat-to-boat jump), Cinematic Camera (`Space` Auto Drive, `LMB`/`RMB` speed), aircraft (`Q`/`E` rudder yaw, `Space` fire), wheelchair detection, and `VehicleAutoCenter = auto` (1.5 s of free look first, `F8` cycles live).
  - **PC Keyboard Key-Cap & PlayStation Button Prompts (`larp-game/prompts.rs`, `Prompts = auto`):** Replaces on-screen Xbox icons with crisp vector PC key caps dynamically matching `bindings.ini` (switchable to `auto`, `keys`, `xbox`, or `playstation`).
  - **Live `F10 → Controls` Editor & Upgraded Launcher Keybinds Tab (`menu.rs`, `bindings.rs`, `launcher`):** Live in-game rebinding (including `Mouse1`–`Mouse5` and `CapsLock`) with atomic saves, `0xE000` extended scan codes, Settings header/separator hover skip & scroll-edge clipping, controller coexistence without stationary mouse stealing focus, automatic default `bindings.ini` creation, and `Classic` in-game controller scheme reminders.

## 0.4.2 — Borderless Fullscreen Default, Window Modes & Alt-Tab Pipeline Compilation Fix (0% Shader & PSO Cache Impact)

Drop-in update over `v0.4.1` with **0% DXIL shader-cache and 0% PSO-cache invalidation** (all cached shaders, pipelines, saves, settings, and runtimes stay intact). Built with **Fat LTO (`x86-64-v3`)**, `_Mtx_init_in_situ` verified, `274/274` unit tests passing, and `vodka-launcher.exe` `0.4.2`:

- **Window Modes (`Borderless Fullscreen` default + `Windowed`) — ported from `larpcity/larp` (`#116`, `#804`, `#1650`, `#2533`):**
  - Launches into **Borderless Fullscreen** by default with Direct Flip / Independent Flip (MPO), G-SYNC/VRR support, and instant Alt+Tab.
  - Added **Window mode** (`Borderless` | `Windowed`) to the **VODKA Launcher** (**Settings → Graphics**), the in-game **F10 overlay** (live switching, `When::Now`), `settings.ini` (`display_mode`), and `LARP_DISPLAY_MODE` env var, while keeping **Alt+Enter** instant toggling in sync.
  - Added **Per-Monitor DPI v2** borderless placement (`PerMonitorDpiAwareness`) so 125%/150%/200% Windows scaling places borderless windows at exact physical monitor pixels, plus oversized-swapchain / Composed Flip `WM_ACTIVATE` topmost Z-order handling so Alt+Tab never gets trapped behind the game.
- **Fixed Alt-Tab Pipeline Compilation Slowdown on Windows 11 (`larp-hle/runtime.rs`, `larp-gpu/pipeline/make.rs`):**
  - Opted the process out of `PROCESS_POWER_THROTTLING_EXECUTION_SPEED` (Windows 11 EcoQoS / background CPU throttling) in addition to `PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION`.
  - Opted `larp-pipelines-*` compile workers out of `THREAD_POWER_THROTTLING_EXECUTION_SPEED` and kept them at `THREAD_PRIORITY_NORMAL` during bulk startup/loading pipeline compilation (`HOLD` / `AT_PHASES`), automatically dropping back to `THREAD_PRIORITY_BELOW_NORMAL` once gameplay begins so Alt-Tabbing to a browser no longer starves pipeline builds.

## 0.4.1 — Fixed Warm-Start & Startup Blocky Shadows + DLSS Ray Reconstruction Car-Window & Denoiser Fixes (0% Shader Cache Impact)

Drop-in update over `v0.4.0` with **0% DXIL shader-cache invalidation** (all 25,689 translated shaders stay cached; static-sampler PSO blobs re-save once on first launch via NVIDIA's driver cache). Built with **Fat LTO (`x86-64-v3`)**, `_Mtx_init_in_situ` verified, `211/211` `larp-gpu` + `larp-game` unit tests passing, and `vodka-launcher.exe` `0.4.1`:

- **Warm-Start Blocky Shadows & Scrambled Static Samplers Fix (ported `larpcity/larp` `#1858` + `#3431`):**
  - Added `crates/larp-gpu/src/pipeline/samplers.rs` priming all **27** static samplers in a fixed deterministic order right after `D3D12CreateDevice` on Windows NVIDIA and hashing their hardware table places into PSO blob names — permanently fixing warm-start blocky shadows and sampler mismatches across launches.
- **First-30s Blocky / Missing Shadows Fix (`pipeline/host.rs`):**
  - Kept depth-only shadow-map / static shadow-cache passes (`NumRenderTargets == 0`) synchronous while leaving depth-tested color world geometry (`NumRenderTargets > 0`) asynchronous, preventing dropped shadow casters during initial shadow-cache population.
- **DLSS Ray Reconstruction Car-Window Red Artifact & Shadow Grain Fix (`run.rs`, `larp-game`, `dlss.rs`, `rr.rs`, `rr/convert.rs`):**
  - Stopped automatically disabling the title's shadow and reflection spatial denoisers under `ray_reconstruction = on` (eliminating red/salmon car-window reflection blotches, stationary shadow grain, and `-16%` to `-34%` reflective-scene GPU regressions; `LARP_TITLE_DENOISERS=0` / `=reflections` kept as opt-in switches).
  - Wired `DLSS.Input.Bias.Current.Color.Mask` into DLSS Ray Reconstruction (preferring the title's reactive transparency mask with a computed `R8_UNORM` bright-specular reactive fallback).

## 0.4.0 — Open-World Performance Sprint (+19.7% City FPS vs LarpCity v1.2.6-rc.2), DLSS Ray Reconstruction, Lock-Free Recording & Water Foam Fix

Major performance, visual quality, and correctness release built with **Fat LTO (`x86-64-v3`)** and `_Mtx_init_in_situ` verified:

> **Note:** Because `v0.4.0` includes the `#3145` DXIL optimizer and water-foam shader fixes, shaders will re-translate once on first launch (or ahead of time via `vodka.exe prepare-shaders`). Your saves, settings, and runtimes are untouched.

- **Open-World CPU & GPU Performance Sprint (`larp-gpu`, `larp-formats`, `larp-hle`, `apps/larp`):**
  - **Lock-Free Recording & Sharded Hot Maps (`subrender.rs`, `draw.rs`, `list.rs`, `passes.rs`, `texevents.rs`):** Sharded hot lookup maps, cached `DispatchMesh` List7 recording paths, and eliminated recording-thread mutex contention — cutting dense open-world City CPU frame prep by **38.1%** (`3.9 ms` vs `6.3 ms` on `LarpCity v1.2.6-rc.2`).
  - **GPU Queue Overlap & Coalesced Uploads (`host.rs`, `heapfeed.rs`, `fence.rs`, `mips.rs`):** Coalesced graphics uploads, early copy-fence dispatch, deferred detiling, `mimalloc` global allocator, **AVX2 BCPack** texture decompression, and 2-worker XMA audio decoding (`#2458`).
  - **DXIL Shader Optimizer (`larpcity/larp` `#3145`, `#3096`, `#3121`, `#1965`):** Multi-pass bitcode optimizer (`opt.rs`) + updated hand-written compute shader replacements (`111` signed `.dxil` total, including `b1317a69b11072be`).
- **DLSS Ray Reconstruction & RTX 20/30 INT8 Acceleration (`larp-gpu`, `vodka-launcher.exe` `0.4.0`):**
  - Ported **DLSS Ray Reconstruction** (`PR #930`, `rr.rs` + G-buffer conversion) and RTX 20/30 **INT8 DLSS-G acceleration (`dlssg_sm86`)** with full launcher & `scripts/get-runtimes.ps1` support.
- **Expanding Water Foam Bug Fix & Upstream Water/SSR Fixes (`larp-shader`):**
  - **Water Foam Simulation Fix (`bitcode.rs`, `lower.rs`):** Guarded `v_mul_legacy_f32` (`0.0 * ±Inf` / `0.0 * NaN` always returns `0.0`), expanded `strict_fp_insts()` across the full backward dataflow cone of `dx.op.isSpecialFloat.*` / `ORD` / `UNO` and non-finite producers/consumers (`ShallowWaterSim:CS_SweepX/Y/Sweep`, `PS_FoamIntensity`, `PS_InteractionFoam`), and preserved the `< 1.0` clamp in `fract()` under `fast_fp` (`ShallowWaterSim:CS_AdvectionStep`) — fixing the expanding white foam band covering open water.
  - **Upstream Water/SSR Fixes:** Ported `larpcity/larp` `#3251` (`rcp_quantized`/`rcp_rounded`, fixing 4×4 water/glass SSR squares on NVIDIA) and `#3531` (`CS_CullWaterPatchesUsingCalmingInfo` + plane-shot idle LDS read fault). All `148/148` `larp-shader` unit tests pass.

### Benchmark Summary (`v0.4.0` vs `LarpCity v1.2.6-rc.2` — Back-to-Back Warm Runs)
Measured on **RTX 3070 8 GB + Ryzen 5 7600**, Xbox Series S preset, **1920×1080 DLSS Quality (Preset K)**, **Hardware Ray Tracing ON**, **Native / Frame Generation OFF**, 8 workers, `-NoCardTimes`:

| Benchmark | **VODKA v0.4.0** | LarpCity `v1.2.6-rc.2` (`06c7b857`) | Gain |
| --- | ---: | ---: | ---: |
| **City — Median (120 s open world)** | **`30.4 fps`** (`33.0 ms`) | `25.4 fps` (`39.4 ms`) | **+19.7%** (`+5.0 fps` / `-6.4 ms`) |
| **City — Matched Draws (`8.4k–9.1k`)** | **`29.8 fps`** | `26.0 fps` | **+14.6%** (`+3.8 fps`) |
| **City — 1% Low (p99 frametime)** | **`23.4 fps`** (`42.8 ms`) | `20.4 fps` (`49.1 ms`) | **+14.7%** (`+3.0 fps`) |
| **City — CPU Frame Prep** | **`3.9 ms`** | `6.3 ms` | **-38.1%** (`-2.4 ms`) |
| **Prologue — Median (best of 2 `rc.2`)** | **`47.0 fps`** | `43.2 fps` | **+8.8%** (`+3.8 fps`) |
| **Prologue — 1% Low (p99 frametime)** | **`36.2 fps`** | `33.0 fps` | **+9.7%** (`+3.2 fps`) |
| **Prologue — Peak VRAM** | **`6,122 MB`** | `6,414 MB` | **-292 MB** |

## 0.3.2 — Phone/Map/Shirt Streaming Fix, DLSS MIP Bias, Boxon CPU/Bandwidth Turbo, First-Person View & DualSense Touchpad (0% Shader & PSO Cache Impact)

Drop-in update over `v0.3.1` with **0% shader-cache and 0% PSO-cache invalidation** (keeps your entire warm shader/PSO cache, saves, settings, and runtimes). Built with **Fat LTO (`x86-64-v3`)**, `_Mtx_init_in_situ` verified, and **234+ unit tests passing**:

- **Phone/Map Stall & Stuck Low-Res Shirt/Textures Fix (`larpcity/larp` `#2411`, fixes `#2026` & `#2062`):**
  - Preserves the native `3977 MB` total streaming pool on 8 GB GPUs while still scaling category targets (`2416 MB`), reserves large-block costs before allocation, and allows existing small-page slots to be reused at the budget limit — fixing black/delayed in-game phone & map screens and character clothing/world textures getting stuck blurry.
- **Automatic DLSS/FSR Texture Sharpness (`larpcity/larp` `#2018`, `LARP_MIP_BIAS`):**
  - Applies NVIDIA's official `log2(render_w / display_w) - 1.0` sampler LOD bias (`auto`, `auto-soft`, or explicit float; `LARP_MIP_BIAS=0` to disable) while DLSS/FSR is active so textures stay crisp under DLSS Quality.
- **Black Phone Photos & Heap Leak Fixes (`larpcity/larp` `#2259`, `#1836`, `#1903`):**
  - Brackets `copy_into_block` readbacks with `COPY_SOURCE` Enhanced Barriers (fixing black in-game phone camera photos on AMD), evicts per-heap caches when descriptor heaps are destroyed (`#1836`), and computes F9 1%/0.1% frame-time lows consistently in O(N) (`#1903`).
- **City CPU, Write-Watch & Copy-Queue Turbo (`Androtim/MiniXS` `#482` / `CaullenOmdahl/Boxon` + `larpcity/larp` `#1066`, `#1073`, `#1161`, `#1566`, `#1602`, `#1926`, `#2158`, `#2159`, `#2167`):**
  - 64-way address-striped `watch.rs` (`JOURNALS[64]`, `WRITE_WATCH_LOCKS[64]`, two-level lock-free `PUBLISHED` bitmap, off-lock VEH block opening) + single-pass mapped-view alias lookup (`#1926`).
  - 4 KiB sub-page dirty tracking (`LARP_DIRTY_4K`) + 2 MiB `cold_skip` (`LARP_COLD_SKIP`) cutting shadow upload bandwidth, plus hybrid 1.5 ms frame-pacing spin tail (`frame.rs`) and dynamic `avrt.dll` MMCSS `"Games"` worker boost (zero static import).
  - Early copy-fence signaling during prep (`#1161`), preordered disjoint copy streaming (`#1066`/`#1073`), coalesced `heapfeed` copy regions (`#1602`), seqlock `finals` bounds (`#1566`), sorted-cursor RT instance scan (`#2167`), and retained allocator/query capacities (`#2158`/`#2159`).
  - **Measured gains (even before Fat LTO):** Prologue 1% low jumped to **`36.70 fps`** (new all-time record, **+11.30 FPS vs v0.2.2**), `3000–4500` draws broke **`40.70 fps`**, `cpu_med` hit **`2.90 ms`**, and City `7000+` draws 1% low jumped to **`27.60 fps`** (with `LARP_CARD_TIMES=1`).
- **HLE Stability & QOL Pack (`larpcity/larp` `#86`, `#2151`, `#2215`, `#2217`, `#2287`, `#2392`, `#2485`, `#2514`):**
  - **First-Person View Toggle (`#86`):** Toggle first-person camera via **`F7`**, the **`F10` menu**, or `LARP_FIRST_PERSON=1` (diagnostic capture moved to `F6`).
  - **DualSense / DualShock 4 Touchpad (`#2485`):** Touchpad click now maps cleanly to `VIEW` (camera/interaction).
  - **Keep Compiled Pipelines on Exit/Restart (`#2514`)**, zero-alloc keyboard polling (`#2151`), `ID3D12Fence::SetEventOnCompletion(NULL)` blocking (`#2215`), `XTaskQueueTerminate` & `XAsyncGetStatus` race fixes (`#2217`/`#2287`), and `xmem` placeholder joins (`#2392`).

## 0.3.1 — Black Close-Up Terrain & Streamed Texture Fixes (0% Shader Cache Impact)

Fixes black ground/terrain textures appearing up close (and intermittent black placed-texture slots) with **zero shader-cache invalidation**:

- **First-Filled Mip Level View Clamping (`LARP_FILLED_LEVELS`, default ON; `=0` to disable) — ported from `DropItLikeItsHot` (`RicerBoy/DropItLikeItsHot`) / `larpcity/larp` `#764`:**
  - When a placed texture's finer mip levels (`mip 0`/`mip 1`) have unmapped pages that would otherwise sample as zeros (rendering normal from afar on coarse mips, then black up close), views now clamp to the first mip level whose bytes are all present (`shown_from`) and re-check every 8 frames (`filled_watch`) to automatically upgrade the slot once finer mips arrive.
- **Placed Descriptor Remake & Pending Heap Queue Fix — ported from `larpcity/larp` `#939` + `Androtim/MiniXS` `#469` / `#471`:**
  - Fixes a `normalize_placed_desc()` interaction where re-placing a texture of the same shape at the same address reused the prior normalized descriptor key, causing `mirror` / `texture_drain` to skip rebuilding the D3D12 SRV before `unmake_shown` nulled the old texture's slot (black squares/ground patches).
  - `placed_record()` and `texture_drain()` now force `descriptor::remake()`, and `remake()` shares `with_host_or_pending()` so slots written before a shader-visible heap materializes are queued in `heap.pending` instead of silently dropped.
- **DirectStorage Unrun Mip-Read Cleanup — ported from `larpcity/larp` `#2231`:**
  - Calls `larp_gpu::mips::landed(into, false)` whenever unrun mip reads are dropped in `close_lane` or early-return `queue`, preventing leaked transient mip buffers and stuck `reads_pending` state.

## 0.3.0 — Major FPS & 1% Low Overhaul, Audio Crackling Cure, RAM/VRAM Leak Fixes, Fat LTO + PGO & Themed Overlays

Massive performance, stability, audio, memory, and UX release built with **Fat LTO + real Prologue/City Profile-Guided Optimization (`x86-64-v3`)**, integrating verified fixes from upstream `larpcity/larp` (GPL-3.0-or-later) and **GIMZZY v3.0.0** (GPL-3.0-or-later):

- **Audio Crackling Cure (`larp-hle` — ported from GIMZZY v3.0.0):**
  - Elevated the XMA decoder thread to `THREAD_PRIORITY_TIME_CRITICAL` with Windows MMCSS `"Pro Audio"` registration (`critical=true mmcss=true`) and preserved Windows wake priority boosts (`LARP_PRIORITY_BOOST=keep`).
  - Enabled x86_64 MXCSR Flush-to-Zero + Denormals-Are-Zero (`0x8040`, default ON; `LARP_DENORMALS=keep` to opt out) on all title and audio threads to eliminate denormal CPU spikes.
  - Added a 60 ms decoded-ahead XMA lead buffer, pooled `(VecDeque<i16>, Vec<i16>, Vec<u8>)` audio scratch wired to VODKA's `xma::read_frame_into()`, non-blocking `try_lock()` instant refill in `advance_read()` (with ring wrap fix), 50 ms `dry_since` underrun hold + `refill` resume, and pooled `OpusDecoder` instances in `apu.rs`.
- **RAM & VRAM Leak Fixes + Hitch Elimination (`larp-gpu`, `larp-hle` — GIMZZY v3.0.0 + upstream `#1017`, `#1403`, `#1549`, `#1585`, `#1717`):**
  - Added NVIDIA DXCache working-set trimmer (`drivercache.rs`, `LARP_DRIVER_CACHE_TRIM`, default ON) using `VirtualUnlock` — reclaimed up to **2,992 MB (~3.0 GB)** of system RAM working set in live open-world runs.
  - Added non-blocking `sweepfree` retirement (`LARP_SWEEP`, `LARP_BURY_LAG=64`) eliminating multi-second GPU settle hitches, and `cardwait` (`LARP_CARD_WAIT`) with 1 s wait slices and device-removal watchdog.
  - Gated diagnostic `PLACED_RAW`/`PLACED_TWINS` tables behind `#[cfg(feature = "diagnostics")]`, normalized placed descriptors with an unconditional 1M ownerless cap, and added a lock-free epoch-validated per-frame placed-view shape ring (`LARP_VIEW_SHAPES`).
  - Ported size-segregated texture heaps (`#1017`, preserving VODKA's 32 MiB compact mode), 16 MiB GPU-owned copy slabs (`#1717` `ownedslab.rs`), 4-arena idle staging cap (`#1403`), DirectStorage RAM-capped workers & exact 48-byte store keys (`#1549` + GIMZZY `dstorage/store.rs`), and BCPack/XMA/Opus/DSP scratch reductions (`#1585`).
  - Peak Prologue VRAM dropped by **>1.0 GB** (`7428 MB` → **`6415 MB`**); City open-world peak VRAM sits at **`5867 MB`** on RTX 3070 8 GB with Hardware RT ON.
- **CPU, GPU, DXR & Compute RT Performance (`larp-gpu`, `larp-formats`, `shaders/replace`):**
  - Optimized **81 compute-only RT & shadow HLSL replacements** (removed release `u252` counter atomics in all 6 `RaytraceVBuffer` shaders — dropping the #1 RT shader `6d7fe7745ab9c6d8` from `1.442 ms peak / 0.425 ms avg` to `< 0.10 ms`; added 253 `RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES` flags across 48 `RayQuery` shaders; kept all vertex/mesh/pixel `SV_Position` untouched). All 110 `.dxil` validated with Windows SDK `dxil.dll`.
  - Ported `#1444` 2 MiB VRAM `LiveSlab` + `RwLock` fast path + `INSTANCES` `Load4` + scoped UAV barriers, plus `LARP_RT_FAST_TRACE` (`PREFER_FAST_TRACE` for TLAS & static BLAS).
  - Ported scoped Enhanced `D3D12_BUFFER_BARRIER`s, `#1477` 64→1 group-aggregated clamp atomics, `#1437`/`#1447`/`#1459`/`#1526`/`#1713`/`#1716` (CLOCK-pinned RTV/DSV cache, seqlock `regions.rs`, `OnceLock` plans, macro-tile LUT detile/tile), `#1712` pre-decoded `[u64; 4]` records & lock-free `mirror_sampler_fast`, `#1432` chunk-stealing `WideBatch`, `#1400` `IN_AIR` fast path, `#1700` single-pass store classifier, `#1640` non-blocking quad-mask base-PSO fallback, and `#1684`/`#1719` sharded parallel PSO blob writers + 256-bucket `DiskIndex` (**world entry dropped from `52.4 s` → `42.4 s`**).
  - Ported GIMZZY `sendprep` (`LARP_SEND_AS_PREPARED`, splitting heavy submissions into up to 3 dependency-closed groups for up to **1.29 ms/frame** of CPU/GPU overlap and **+4–7 FPS 1% low**) and `placeline` (`LARP_PLACE_MOVE`, promoting hot spilled read-only shadows back into VRAM up to 64 MiB/frame). Ported `cullfirst` from RicerBoy/DropItLikeItsHot (DILIH's `DILIH_CULL_FIRST`, GPL-3.0-or-later) to prevent depth-pyramid and culling PSO skips.
- **Shader Translator & Correctness Fixes (`larp-shader`, `larp-gpu`, `larp-hle`):**
  - Ported GIMZZY `meshexact`/`meshcounts` (`LARP_MESH_EXACT`, exact `setMeshOutputCounts`), `interphigh` (`LARP_INTERP_HIGH_HALF`, fixing `v_interp_p2_f16` high half/clamp/omod), and `f16native` (`LARP_F16_NATIVE`), plus upstream `#1092`, `#1140`, `#1769`/`#1874`, `#1860`, `#1837` (signed overflow SCC), and `#1465` (barrier widening guard).
  - Ported `#1418` purple-outline NaN/visibility guards (`7c649c422f6208e4`, `b96880482a17f632`, `c4183d3cbee28e8e`) and 9 upstream stability/correctness fixes (`#1436` thick 3D mip layout, `#1127` APU checked bounds, `#1864` null staged SRVs, `#1755` `stage::changed`, `#1735` slot recycle race, `#1820` typed buffer validation, `#1818` neutral gray waiting texture fallback, `#1774` readback seqlock race, `#1679` zero-alloc replacement hash lookup).
- **Themed In-Game Overlays & Launcher UX (`vodka-launcher.exe` `0.3.0`):**
  - Synchronized all 3 in-game overlays (`F9` performance HUD, `F10` menu, Compiling Pipelines banner) to the launcher's active palette via `LARP_OVERLAY_THEME` (default Ember dark + orange).
  - Moved Palette Studio into **Settings → Game & Paths**, added an interactive **Settings → Keybinds** tab backed by `bindings.ini` (`bindings.rs`), and added a Lazy Pipelines visual-stutter warning.
- **Fat LTO + Profile-Guided Optimization (`vodka.exe`, `x86-64-v3`):**
  - Built with `lto = "fat"`, `codegen-units = 1`, and a merged `9.71 MB` LLVM PGO profile (`31,246` functions, `539B` counter hits) trained across both Prologue and dense 7000+ draw City — delivering an extra **+4.10 FPS median / +4.50 FPS on `500–2000` draws / −0.50 ms CPU prep** on top of Round 3.5 thin-LTO, with `_Mtx_init_in_situ` verified for full VC++ Redistributable compatibility.

### Benchmark Summary (`v0.3.0` — RTX 3070 8 GB + Ryzen 5 7600, 1080p Series S, DLSS Quality, Hardware RT ON, Native / No FG)

- **Apples-to-Apples Same-Path `v0.2.2` → `v0.3.0` (`LARP_CARD_TIMES=1`, `-Fast`):**
  - Overall Median: `38.70` → **`50.00 fps` (`20.00 ms`, +29.2% / +11.30 FPS)**
  - Overall Mean: `39.67` → **`47.14 fps` (+7.47 FPS)** · 1% Low: `25.40` → **`33.40 fps` (+31.5% / +8.00 FPS)**
  - CPU Prep Median: `6.20 ms` → **`3.00 ms` (>2× faster)** · `500–2000` draws: `49.50` → **`55.70 fps`** · `3000–4500` draws: `30.20` → **`37.60 fps`**
- **Full 120 s Prologue (`-NoCardTimes`):** `49.70 fps` median, **`47.11 fps` mean**, `55.20 fps` (`500–2000`), `38.60 fps` (`3000–4500`), `36.90 fps` (`4500–7000`), **`42.4 s` world entry (−10.0 s vs v0.2.2)**, **`6415 MB` peak VRAM (−1,013 MB vs v0.2.2)**.
- **Full 120 s City (`-NoCardTimes`, 7000+ draws):** **`33.00 fps` median**, **`32.96 fps` mean**, `37.70 fps` (`3000–4500`), `33.10 fps` (`4500–7000`), `32.00 fps` (`7000+`), **`48.4 s` world entry**, **`5867 MB` peak VRAM**.

## 0.2.2 — NVIDIA Shadow, Water & Reflection Fixes + GPU/CPU Perf Pack

Ported battle-tested shadow, graphics, ray-tracing, and CPU/GPU performance fixes from Community Enhanced larp (`gamingwithhomie/larp`, GPL-3.0-or-later):

- **Tiled Sun, Hair & Local-Light Shadow Fixes (`#432`, `#1249`, `1903165`, `b7a19c6`, `eae4837`, `11db1ac`, `4e4e005`):**
  - Fixed 16×16 blocky/staircase local-light shadows (`CS_ShadowRenderTiledMiscCB`) and dark square sun/hair shadows on 32-lane NVIDIA GPUs (`9` `CS_ShadowRenderTiled*` programs now translate in exact wave-exchanged form with `LOOPS_OPEN` + Darner's `CS_TransmissionVolumetrics_Tiled` stall guard).
  - Fixed `R32_UINT` shadow classifier UAV typing, cascade tile-list scalar `UINT` SRV reads (`191ecaed66eea3b1.compute.hlsl`), and heap-picked buffer atomics on typed `R32_UINT`/`R32_SINT` views.
- **Water Mosaic, Car/Window Reflections & Shader Correctness (`#1090`, `#1293`, `#1347`, `#1691`):**
  - Added hand-written `1aa247ed3653b616.compute.hlsl` (`CS_TransmissionVolumetrics_GenerateTiles`) fixing the dark water tile mosaic near lights on NVIDIA (110 replacement shaders total).
  - Fixed approximate wave32 reflection/probe/shadow passes (`CS_GenerateShadowMasks*`, `CS_DeferredFallback_*`, `CS_Gather_Reference`, `CS_ResolveVBuffer_Voxels`, `CS_IrradianceCache_Shade*`, `CS_TV_Tiled*`) for cleaner vehicle paint and glass reflections.
  - Emitted `textureLoad.i32` for integer `image_load` views and widened/non-uniformed scalar descriptors joined across per-lane skips.
- **Ray-Tracing Stability & Performance (`7e0a7f0`, `d6fd4bf`, `#1690`):**
  - Added `RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES` to translated `RayQuery` calls for faster hardware triangle traversal.
  - Stripped `ALLOW_COMPACTION` on in-place BLAS updates to prevent NVIDIA `Xid 109` / 10 s `CardWait` hangs.
  - Guarded heap-indexed RT light records with `SHIFT_STRUCTURE` (`shows_structure`) to prevent RDNA 2 world-entry crashes.
- **GPU/CPU Hot-Path Optimizations (`#1587`, `#1576`, `#1683`, `#1223`, `#1642`):**
  - Zero-allocation write-watch clean-guard scan, binary-searched ahead runs, and single-block VEH fast path (`watch.rs`).
  - Stamped prefix cursor in `slotfree.rs` eliminating $O(N^2)$ deferred-free rescans.
  - In-place resting-block settlement in `pager.rs`, lock-free `peek_host_pipeline()` for read-only draw probes, and symmetric dual-CCD L3 domain pinning in `placement.rs`.

## 0.2.1 — Zero-Stutter Async PSO Compilation, Auto `nvprofile` & Series S TAAU Fallback

- **Async Geometry / Shadow / Depth-Only / Quad-Mask PSO Compilation** *(ported from OceanDrive by SpaYco)*: Non-lasting depth-tested world geometry, depth-only/shadow, and quad-mask geometry pipelines now compile asynchronously on background workers instead of stalling the render thread, eliminating almost all mid-gameplay shader-compilation stutters while keeping compute, bake, fullscreen lighting, post-processing, and UI passes synchronous. Set `LARP_WAIT_PIPELINES=1` to force synchronous compilation for deterministic benchmarks.
- **Slow PSO Stall Telemetry:** Any remaining synchronous `wait_for` pipeline stall `>= 50 ms` now logs its duration, kind (`compute`, `bake`, `graphics_depth`, `graphics_no_depth`), render-target count, and whether it compiled inline.
- **Automatic NVIDIA Shader-Heap Profile (`nvprofile`) on Play:** On NVIDIA GPUs, `vodka-launcher.exe` now silently ensures the driver shader-heap profile is registered for `vodka.exe` before launching (prompting UAC once only if administrator permission is needed, and continuing cleanly if declined).
- **Series S Native TAAU Fallback:** Hooks `frame_upscaler_pick_mode` even when DLSS/FSR is off or unavailable so Series S cleanly falls back from `FFX_FSR4` to the title's native TAAU instead of stalling or failing on unsupported Xbox FSR4 shaders.

## 0.2.0 — Auto-Updater & `vodka.exe` Rename

- **GitHub Releases Auto-Updater:** `vodka-launcher.exe` now checks `skuza-oss/vodka` GitHub Releases automatically on startup (plus a manual **Check updates** button in the sidebar footer). When a newer release is available, clicking **Update & Restart** downloads `vodka-win64.zip`, verifies its SHA-256 digest against `SHA256SUMS.txt`, updates `vodka.exe`, `shader-replace/`, `scripts/`, and self-replaces `vodka-launcher.exe` atomically while preserving saves (`data/`), `settings.ini`, shader caches, and installed runtimes.
- **Renamed Core Executable to `vodka.exe`:** Renamed the core runner binary from `larp.exe` to `vodka.exe` across Cargo packaging, release builds, and the launcher UI. Existing `launcher-config.json` files pointing to `larp.exe` automatically migrate to `vodka.exe` on load.

## 0.1.1 — Heat Haze Toggle, App Icon & MSVC Compatibility Fix

- **Heat Haze Toggle (`heat_haze` / `LARP_HEAT_HAZE=0`):** Added an experimental **Heat Haze** toggle in **VODKA → Settings → Graphics → Post-Processing & Screen Effects**, `settings.ini`, and the in-game `F10` menu. Patches the 4 `PS_EarlyComposite_HeatHaze_*` pixel shaders and 2 `CS_*ApplyDiffusionInScattering_HeatHaze` compute shaders to take their built-in zero-heat-haze paths — skipping heat shimmer distortion, motion-vector perturbation, and 6–8 spherical noise texture samples per pixel while keeping sky and atmospheric in-scattering intact.
- **Fixed `0xc0000005` in `MSVCP140.dll!_Mtx_lock` on older VC++ Redistributables:** Compiled `D3D12MemAlloc.cpp` with `_DISABLE_CONSTEXPR_MUTEX_CONSTRUCTOR` so `larp.exe` initializes `std::mutex` safely on every Visual C++ 2015–2022 Redistributable version (`< 14.40` and `>= 14.40`).
- **VODKA `V` App Icon:** Replaced the launcher executable icon with a multi-resolution (`16×16`–`256×256`) Ember dark + orange `V` icon.

## 0.1.0 — VODKA (by skuza)

First standalone Windows x64 release of **VODKA**. It includes an x86-64-v3 core binary (`larp.exe`), the custom-titlebar **VODKA** Tauri v2 desktop launcher (`vodka-launcher.exe`) with the default dark + ember-orange theme, 109 compiled replacement shaders, a SHA-256 manifest, and a verified runtime downloader (`scripts/get-runtimes.ps1`).

| Sprint | Changes |
| --- | --- |
| 1 | Removed recurring draw, barrier, and range allocations, reduced lock and COM traffic, and added 1080p output and DLSS controls. |
| 2 | Coalesced copy-queue drains, reduced descriptor allocation overhead, cached root signatures, and added integer-range DXIL optimizations. |
| 3 | Hoisted redundant descriptor operations, vectorized raw buffer loads, simplified sampler and lane operations, and added depth-of-field and foliage replacements. |
| 4 | Bypassed a redundant geometry-shader path, deferred state replay, and improved depth-twin and barrier handling. Added fast-math and native DXIL operations where applicable. |
| 5 | Coalesced command lists and batched ray-tracing BVH barriers. Widened more raw loads and added native SM 6.6 replacements for classification, terrain, and deferred lighting. |
| 6 | Coalesced maintenance lists, reused ray-tracing work, and made NIS sharpening zero-copy. Added native floating-point class tests, fold optimizations, and post-processing and foliage replacements. |
| 7 | Extended copy-back coalescing and read-only depth-twin synchronization. Removed redundant bitcasts, widened more loads, and added native SM 6.6 replacements for mesh and global illumination shaders. |
| 8 | Coalesced trailing copy-back and comparison work, tightened depth-twin subresource synchronization, and trimmed a 128 MiB spare DEFAULT heap. Added guarded select elimination and further Wave32 replacements for material masks, pedestrian meshes, cloud, and hair shaders. |
| Release Polish | Fixed `DepthFunc = EQUAL` Z-fighting black spots on character skin/clothing below the neck by keeping RDNA2 unfused `v_mad_*` / `v_mac_*` as separate `fmul + fadd` (disabling `FMad` contraction and LLVM `fast` `UnsafeAlgebra` flags in `larp-shader`, and using exact `precise` unfused `SV_Position` math in `ped_mesh_common.hlsli`). Restored `precise` qualifiers on the 83 stock RT/compute replacement shaders. Added `larp prepare-shaders` for offline disk cache prewarming with live progress output. Built the player-first minimal monochrome Tauri v2 launcher with instant auto-save, clean underline settings tabs, contextual option dimming, quick graphics controls on Play, built-in **Universal MFG-Unlocker v1.7.3** (`dashdogy/MFG-Unlocker`) for native RTX 20/30/40 Streamline DLSS Frame Generation + Reflex, live palette studio, and verified runtime manager. Fixed `LARP_CAPTURE` (`note_gpu_work`) so full-res 1080p PNG captures work reliably. |
| Community Fixes | Ported 16 verified stability, accuracy, VRAM, and performance fixes from [gamingwithhomie/larp](https://github.com/gamingwithhomie/larp): save-slot recovery & identity checks (`d522834`, `4a13f4b`), unfilled indirect draw/mesh record guards (`037e2b7`), rebound descriptor stride-table lifetime retention (`a3eef66`), GPU-owned buffer copy synchronization (`c2821e4`), disjoint GPU write-range readback preservation (`eb7ea1f`), byte-exact BC7 dictionary index decoding (`7aecddd`), `Wait32BitValueX` guest mask enforcement (`7f6b7a3`), Chapter 1 boat/binoculars view-finish hang fix (`cf2ef8f`), per-submission buffer upload deduplication (`a7b8618`), auto-lowered stream budget on `<10 GiB` GPUs (`a086408`), earlier unused mip & idle upload arena reclamation (`e159429`), 64 MiB shadow snapshot pool cap with lock-free drops (`ed3d31d`), `RwLock` on RT structure map + cached `empty_gpu`/`counts_gpu` addresses (`da4376e`), hoisted 3×4 transform loads in the RT `TRIANGLES` compute shader (`8a84753`), and idle `query::drawn` fast-path + diagnostics-gated `halves` atomics (`de3ab30`). |

| Post-Processing | Ported experimental post-processing screen-effect toggles from Darner `v2026.12.04.01` / VIda / ZiZc3 VI-Patch & `gamingwithhomie/larp` PR #591: **Depth of Field** (`depth_of_field`), **Vignette** (`vignette`), **Aim & Speed Vignette** (`aim_vignette`, build 1.0.2.1), and **Dark Screen Edges** (`dark_edges`), with per-program shader cache keying (so only the ~10–13 modified shaders re-translate when toggled off), composite shader-replacement bypass when stripped, in-game `F10` menu entries, and dedicated **Post-Processing & Screen Effects** toggles in **VODKA → Settings → Graphics**. |

D3D12 submissions fell from **152.5 to 78 command lists per frame**. Level 1–5 DXIL compiler optimizations removed **more than 28,000 static DXIL instructions** from the benchmark shader corpus.

### Benchmark Summary (Prologue Cutscene — RTX 3070 8 GB, 1080p, Series S, DLSS Quality, Hardware RT ON, Native / No FG, 8 workers, Warm Cache)

- **Original `cnf` v2 (`ce75e9b`):** `40.20 fps` median (`25.60 ms`), `36.34 fps` mean, `60.5 s` load, `7511 MB` peak VRAM.
- **VODKA Final (`x86-64-v3`):** **`49.70 fps` median (`20.10 ms`, +23.6%)**, **`45.59 fps` mean (+25.5%)**, **`52.4 s` load (-13.4%)**, **`7428 MB` peak VRAM (-83 MB)**.
  - `500–2000` draws: `43.80` → **`52.50 fps`** (+19.9%)
  - `2000–3000` draws: `32.70` → **`47.90 fps`** (+46.5%)
  - `3000–4500` draws: `27.60` → **`35.90 fps`** (+30.1%)
  - `4500–7000` draws: `31.50` → **`35.90 fps`** (+14.0%)

The project is GPL-3.0-or-later and credits VIctory, XCL, Darner, larp (CNF build), and community contributors in the README. The source and release archives contain no game files, game code, game assets, or proprietary SDK binaries. See LICENSE for the distribution terms.

### The first launch after this build
The shader translator changed, so every pipeline is re-translated once. With upstream's default worker count that took about 15 minutes on the 5950X here; with `LARP_PIPELINE_WORKERS=24` it took about 6. The tuned launcher sets that and `LARP_PRELOAD_THREADS=16`, and leaves the in-world worker cap at its default. Later launches reuse the cache.
