# The Black Chicken

The Black Chicken is a personal, local port ("our own port") of the
LarpMoreBetter runtime. It keeps the graphics of LarpMoreBetter 0.8.1 and folds
in Vodka 0.8.1's population/traffic/draw-distance controls so a low-VRAM RTX
30-series laptop can hold Vodka-like frame rates with much better picture
quality.

Not affiliated with, endorsed by, or supported by the LarpMoreBetter or Vodka
authors. All upstream copyright notices, `LICENSE` (GPL-3.0-or-later) and
`CREDITS.md` lineage apply in full. The source of this port is the working tree
this file lives in; the engine is `crates/` + `apps/larp`, the launcher is
`launcher/`.

## What is in this port

Base: LarpMoreBetter 0.8.1 (engine commit `ec5b73a`, launcher `dae869d`),
GPL-3.0-or-later.

Carried over from Vodka 0.8.1 (GPL-3.0-or-later), one piece at a time:

- **Population hooks**: `crates/larp-hle/src/population.rs` with the hook
  entry in `crates/larp-game/src/hooks.rs` and the install call in
  `apps/larp/src/run.rs` (`apps/larp/src/hooks.rs::population`).
- **Draw scale / crowd density / traffic density**: live settings
  `draw_scale`, `crowd_density`, `traffic_density` (env `LARP_DRAW_SCALE`,
  `LARP_CROWD_DENSITY`, `LARP_TRAFFIC_DENSITY`) wired through
  `crates/larp-game/src/settings.rs`, `crates/larp-hle/src/settings.rs`,
  `crates/larp-settings-core/src/registry.rs`, the F10 menu
  (`crates/larp-ingame-ui/src/settings.rs`, `canon.rs`) and `lmb.toml`
  `[graphics]` (`crates/larp-hle/src/settings/lmb_config.rs`).

Carried over from Vodka 0.9.1 (GPL-3.0-or-later), re-implemented on
LarpMoreBetter's dstorage scheduler (`crates/larp-hle/src/modules/dstorage.rs`):

- **Realtime FIFO ring drain** (`LARP_DSTORAGE_BARRIER_PRIO`, default on) and
  **polled-realtime sync override**: an older realtime request already being
  waited on wins the lane over newer realtime slots, with a fair-turn cap
  (`MAX_BARRIER_OVERRIDES`) so arrivals at the winner's clock are not starved.
  Status entries record their first pending poll once per generation so a
  synchronous read that is polled at all is recognised as realtime.
- **Waiting-read shield** (`LARP_DSTORAGE_SHIELD`, default on unless
  `LARP_DSTORAGE_PRIORITY` is set): workers run at below-normal priority and
  only lift to above-normal (or normal) for urgent jobs (realtime class or
  `Destination::Buffer`) while a shield is active.

Still not ported from Vodka 0.9.1: Radeon-only fixes, the bundled shader
replacement (road headlight rings, local-shadow 8x8), the PS5 Pro preset,
Raw reflections (needs shader packs), ultrawide/map/first-person options,
mission script guards, and DLSS-G command-list release (no FG command-list hook
in this tree). HDR10 -> SDR fallback already exists in
`crates/larp-gpu/src/hdr.rs`.

Deliberately **not** carried over:

- Vodka's DLSS INT8 runtime (`LARP_DLSS_INT8`, `dlssg_sm86.dll` package).
- Vodka's bundled shader-replace DXIL set. LarpMoreBetter 0.8.1 ships none.
- External MFG Unlocker DLLs: use your own copy (for example
  `bin\mfg\MFGUnlocker.dll`) through `mfg_unlocker` / `LARP_MFG_UNLOCKER`.

The Black Chicken changes on top:

- **Branding**: launcher window title, header badge/title, setup banner, desktop
  shortcut (`The Black Chicken (game).lnk`) and Steam shortcut name, launcher
  icon and version resource, and the F10 header now read "The Black Chicken".
  Internal crate/file names (`larp.exe`, `larp-launcher.exe`, `lmb.toml`) are
  unchanged so saves, caches and existing installs keep working.
- **Upstream updates disabled** (`updater::UPSTREAM_UPDATES = false` in
  `launcher/apps/larp-launcher/src/updater.rs`, checked in
  `gui.rs::start_update_check`): nothing may overwrite the merged engine.
- **FPS card and loading screen look** (`crates/larp-ingame-ui/src/paint.rs`,
  `prewarm.rs`): Modern HUD style is a glass card with a sunset stripe, a big
  health-coloured FPS number, FPS unit/FG tag, the `THE BLACK CHICKEN` brand
  column over frame time, and a specs/details block. The boot/loading screen
  paints the brand above the heading with a sunset rule, a sunset gradient
  progress bar with a bright tip, and a matching pill bar.
- **Rooster icon**: `app-icon.ico` (derived from the Black Chicken artwork) is
  embedded in `larp.exe` and `larp-launcher.exe` as resource id 1 and set as
  the game window's class icon (`crates/larp-gpu/src/host.rs`).
- **Window caption / fps readout**: the game window's title bar reads
  `Americas | The Black Chicken - <fps> FPS (<ms> ms/frame, <draws> draws/frame)`
  (`crates/larp-gpu/src/host.rs`).
- **Cull-area far corners in double precision** (ported from PengVIn 0.3.1,
  GPL-3.0-or-later; `apps/larp/src/run/cull_area.rs`, wired in
  `apps/larp/src/run.rs` next to the letterbox hook): the cull view build's
  eight calls to the viewport-corner function (`title+0x55CA220`) go through
  a shim that lets the title's function run and then recomputes the depth-1
  corner in f64 from the same camera / projection / viewport matrices. The
  title's f32 inverse is ill-conditioned (far plane ~10,000 units, near plane
  0.05), so the far corners swing by hundreds of units with a still camera and
  nearby objects at the detail-area edge (flowers beside the player) drop out
  for single frames. `LARP_CULL_AREA_FIX=0` turns it off.
- Build fix: `crates/larp-hle/build.rs` strips the `\\?\` verbatim prefix from
  the canonicalized opus root so clang-cl resolves quoted includes
  (`x86/x86cpu.h`) on Windows.

## Build (Windows x64)

Engine (needs DXC 6.10):

```powershell
cd D:\lmb-merge
$env:DXC = "D:\tools\dxc\bin\x64\dxc.exe"
$env:LARP_DXIL = "D:\tools\dxc\bin\x64\dxil.dll"
$env:DXC_6_10 = $env:DXC
cargo build --release -p larp
```

Launcher:

```powershell
cd D:\lmb-merge\launcher
cargo build --release -p larp-launcher
```

Outputs: `target\release\larp.exe` and `launcher\target\release\larp-launcher.exe`.
Tests: `cargo test -p larp-ingame-ui`, `cargo test -p larp-game -p larp-settings-core`,
`cargo test -p larp-hle --lib settings:: -- --test-threads=1`, and
`cargo test -p larp-launcher` from `launcher/`.

## DLSS 5 Neural Rendering (experimental, RTX 20/30/40)

The engine carries the present-stage DLSS 5 Neural Rendering path with the
opt-in openNR direct loader (from LooNiEOG/LMB-LooN `opennr-ada`, Vodka and the
openNR community work; see CREDITS.md). It is off by default. Enable it with
`LARP_DLSS_NR=1 LARP_DLSS_NR_BUILD=fp16 LARP_NR_OPENNR_DIRECT=1` (the TBC
launcher's "DLSS 5 Neural Rendering (experimental, RTX 20/30/40)" checkbox
sets these). Requirements:

- NVIDIA RTX 20/30/40 on native Windows and driver **610.88 or newer**
  (older drivers refuse the direct route; forcing it is not supported).
- `bin\dlssnr\fp16\nvngx_dlssnr.dll`: the NVIDIA-signed 310.9.16 model
  (SHA-256 `2bc19bc0...`, from the GraphicsMods `nvngx_dlssnr_2026_10_16.7z`).
- `bin\dlss-nr-compat\nvngx_dlssnr.dll`: the openNR 310.9.16 FP16 compat image
  (SHA-256 `cdfa6c1e...`, from the GraphicsMods
  `nvngx_dlssnr_compat-fp16-310_9_16-cuda13_4_3.7z`). Both files are hashed
  and checked before loading; nothing is downloaded or bundled.
- DLSS upscaling on (depth/motion guides come from the DLSS dispatch) and
  Frame Generation off or 2x (direct NR pauses on 3x and above).

No matching GPU/driver/model, or a missing hash match, simply turns NR off
for the run with a warning in `play.log`. On 8 GB and smaller cards expect a
large VRAM cost and a significant fps drop; treat it as experimental.

## Practical tips

- Ghost trails behind fast cars come from frame generation when the real
  (pre-FG) frame rate is low. 4x on an RTX 3050 with ~15 real fps is the worst
  case; 3x in F10 -> Graphics usually looks cleaner at the same shown FPS.
- Turning the title's Motion blur off (F10 -> Graphics) removes one source of
  smear that frame generation amplifies.
- `Insert` opens the external MFG Unlocker's own overlay when it is loaded.
