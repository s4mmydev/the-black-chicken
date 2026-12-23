# The Black Chicken

A Windows x64 compatibility port for GTA VI (Xbox Series build). One engine exe,
one launcher, one `lmb.toml` - a small personal build, not a rewrite.

> No game files, keys or copyrighted title assets are hosted here. You need
> your own legally owned copy of the title directory.

## What it is

The Black Chicken ships a single engine (`bin\larp.exe`) and launcher
(`larp-launcher.exe`) with live population, draw-distance and crowd controls,
a cull-area fix, its own FPS card, loading screen, rooster icon and branding,
its own fps readout in the game window caption, and the Vodka 0.9.1 streaming
improvements ported on top. It is built on GPL-3.0-or-later community work; the full lineage and
every author's notice are in `CREDITS.md`, `THE_BLACK_CHICKEN.md`,
`LICENSE` and `bin/legal/`.

### Features

- **Population hooks** and live **Draw Distance Scale / Crowd Density /
  Traffic Density** settings (`draw_scale`, `crowd_density`, `traffic_density`;
  env `LARP_DRAW_SCALE`, `LARP_CROWD_DENSITY`, `LARP_TRAFFIC_DENSITY`), shown
  in the F10 menu under Graphics and in `lmb.toml` under `[graphics]`.
- **Cull-area far corners in double precision**:
  nearby objects at the detail-area edge (flowers beside the player) no longer
  drop out for single frames while the camera is still. `LARP_CULL_AREA_FIX=0`
  turns it off.
- **Faster streaming, carried over from Vodka 0.9.1** (re-implemented on
  LarpMoreBetter's dstorage scheduler): the realtime FIFO ring drains the
  oldest waiting request first, a synchronous read that is actually polled
  overrides the FIFO winner (with a fair-turn cap), and storage workers run at
  below-normal priority and only lift for urgent reads. On by default;
  `LARP_DSTORAGE_BARRIER_PRIO=0` and `LARP_DSTORAGE_SHIELD=0` turn each off.
- **Own FPS card and loading screen** in game: the default "Modern" HUD style
  is a dark glass card with a sunset stripe, a big health-coloured FPS number
  and a `THE BLACK CHICKEN` / frame-time column; the loading screen shows the
  brand over a sunset rule with a gradient progress bar.
- **Rooster icon** (`app-icon.ico`, made from the Black Chicken artwork)
  embedded in `larp.exe` and `larp-launcher.exe`, and used as the game window's
  taskbar / Alt-Tab icon.
- **The Black Chicken branding** in the launcher (window title, header, setup
  banner, shortcuts, icon, version info) and in the F10 header. File names,
  `lmb.toml`, saves and cache keep their original layout so existing installs
  keep working.
- **FPS readout in the game window title**: `Americas | The Black Chicken - <fps> FPS (<ms> ms/frame, <draws> draws/frame)`.
- **Upstream auto-update disabled** (`UPSTREAM_UPDATES = false` in the
  launcher) so nothing can replace this engine behind your back.
- **Windows build fix** for clang-cl include resolution in
  `crates/larp-hle/build.rs` (strips the `\\?\` prefix from the opus root).

### Deliberately not included

- Bundled shader-replace DXIL files (none).
- The external MFG Unlocker DLL. Put your own `MFGUnlocker.dll` /
  `winmm.dll` in `bin\mfg\` and set `mfg_unlocker` in `lmb.toml` if you want
  multi-frame generation on RTX 20/30 cards.

## Download and run

Grab the release zip, extract it to a new folder and start
`larp-launcher.exe`. Point it at your own title directory, pick a preset and
press Play. In game, `F10` opens the settings overlay; `lmb.toml` is shared
between the launcher and F10.

Released builds contain the engine at `bin\larp.exe` (x86-64-v3 profile).

### Tips

- Trails behind fast cars are a frame-generation artefact when the real frame
  rate is low. If you see them, try 3x frame generation (F10 -> Graphics) and
  turn the title's Motion blur off.
- Draw Distance Scale, Crowd Density and Traffic Density default to 100%.
  Lowering them is the cheapest performance lever: draw scale 50% with crowd
  and traffic at 40% is a good starting point on 6 GB cards.

## Build from source

Requirements: Windows 10/11 x64, Visual Studio 2022 build tools (C++), Windows
SDK, Rust 1.98.1 (`rust-toolchain.toml`), and DXC 6.10 for the engine.

```powershell
# engine
$env:DXC = "C:\path\to\dxc.exe"
$env:LARP_DXIL = "C:\path\to\dxil.dll"
$env:DXC_6_10 = $env:DXC
cargo build --release -p larp

# launcher
cd launcher
cargo build --release -p larp-launcher
```

See `THE_BLACK_CHICKEN.md` for what each change touches and `CREDITS.md` for
the upstream history.

## License

GPL-3.0-or-later. Copyright and attribution for all upstream work remain with
their authors; see `LICENSE`, `CREDITS.md` and `bin/legal/`. The Black Chicken
is not affiliated with or endorsed by any upstream project.
