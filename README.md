# Cooked Chicken

A Windows x64 compatibility port for GTA VI (Xbox Series build) that tries to
sit between two community runtimes: the picture quality of LarpMoreBetter and
the population/traffic tricks that let Vodka run on weaker GPUs. It is a small
personal fork, not a rewrite: one engine exe, one launcher, one `lmb.toml`.

> No game files, keys or copyrighted title assets are hosted here. You need
> your own legally owned copy of the title directory.

## What it is

Cooked Chicken is built on **LarpMoreBetter 0.8.1** (engine `ec5b73a`,
launcher `dae869d`, GPL-3.0-or-later) and pulls a few pieces from
**Vodka 0.8.1** (GPL-3.0-or-later). Everything else about how the engine works
is LarpMoreBetter's work; see `CREDITS.md` for the full build lineage.

### Added from Vodka 0.8.1

- **Population hooks** (`crates/larp-hle/src/population.rs`, wired in
  `crates/larp-game/src/hooks.rs` and `apps/larp/src/run.rs`).
- **Draw Distance Scale, Crowd Density, Traffic Density** as live settings
  (`draw_scale`, `crowd_density`, `traffic_density`; env `LARP_DRAW_SCALE`,
  `LARP_CROWD_DENSITY`, `LARP_TRAFFIC_DENSITY`), shown in the F10 menu under
  Graphics and in `lmb.toml` under `[graphics]`.

### Local changes

- **Cooked Chicken branding** in the launcher (window title, header, setup
  banner, shortcuts, icon, version info) and in the F10 header. File names,
  `lmb.toml`, saves and cache stay in the LMB layout so existing installs keep
  working.
- **Upstream auto-update disabled** so stock LarpMoreBetter releases cannot
  replace this engine (`UPSTREAM_UPDATES = false` in the launcher).
- **Windows build fix** for clang-cl include resolution in
  `crates/larp-hle/build.rs` (strips the `\\?\` prefix from the opus root).
- **Cooked Chicken caption** on the game window: `Americas | Cooked Chicken <fps> fps ...`.

### Added from PengVIn 0.3.1 (GPL-3.0-or-later)

- **Cull-area far corners in double precision** (`apps/larp/src/run/cull_area.rs`):
  nearby objects at the detail-area edge (flowers beside the player) no longer
  drop out for single frames while the camera is still. `LARP_CULL_AREA_FIX=0`
  turns it off.

### Deliberately not included

- Vodka's DLSS INT8 runtime package.
- Bundled shader-replace DXIL files (none; same as LarpMoreBetter 0.8.1).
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

See `COOKED_CHICKEN.md` for what each change touches and `CREDITS.md` for the
upstream history.

## License

GPL-3.0-or-later. Copyright and attribution for the LarpMoreBetter, Vodka,
PengVIn and larp-frontier lineage remain with their authors; see `LICENSE`,
`CREDITS.md` and `bin/legal/`. Cooked Chicken is not affiliated with or
endorsed by any of those projects.
