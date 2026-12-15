# victory-rx580: technical notes (simo-rx580 runtime)

This branch is **Simo's (@Nharzallah) fork of VIctory** (SimLauncher source, as received 2026-11-28) with RX 580 changes on top. The main work is Simo's. VIctory itself is by Marvisak and contributors. License: GPL-3.0-or-later.

**Not stable yet.** Tested on one PC only (RX 580 8 GB, i5-9600K, 32 GB RAM, Windows 10):

- The GPU can hang (Windows driver reset), seen 5 to 39 minutes in. In the last sessions it came some 25 seconds after the effect shown when someone dies was drawn; with that effect left out (`killfx` below, the default) two sessions with kills had no hang. Two sessions are no proof. One run froze the whole PC and needed a reboot: save your work.
- Textures can be missing or blurry, and there are stutters when new areas load.
- About 20 to 23 GB of RAM in use, 8 GB card: 6 to 6.6 GB of it.
- 10 to 13 fps at 1080p output in daylight with the tested set (2/3 render scale), clouds on.

No game files are included and none will be. You need your own copy.

## Stretched meshes near NPCs

Fixed here by settings, no code change (2026-11-29):

| Settings | Meshes near NPCs | Card busy | Frame time |
|---|---|---|---|
| `VICTORY_RELAY=2 VICTORY_CARD_STEPS=2` | stretched | 96% | 156 ms (720p) |
| `VICTORY_RELAY=1` | clean | 62 to 65% | 206 ms (720p) |
| `VICTORY_RELAY=2 VICTORY_CARD_STEPS=0` | clean | 64% | 226 ms (720p) |
| `VICTORY_RELAY=2 VICTORY_CARD_STEPS=0 VICTORY_FILL_TITLE=1` | clean | 86% | 202 ms (1080p) |
| **`VICTORY_RELAY=2 VICTORY_CARD_STEPS=2 VICTORY_FILL_TITLE=1`** | clean so far | 95% | 175 ms (1080p) |

Medians at 3,800 to 4,400 draws, one RX 580, one session each, scenes not identical, some sessions were being recorded: take the numbers as rough. The cause is the constant fills done on the card (`VICTORY_CARD_STEPS`): about 3,300 of them a frame, with `VICTORY_FILL_TITLE=1` only 0 to 220 are left. "Clean so far" is one session of 9 minutes.

## What changed on 29 November 2026

| Problem | Change | Measured (one RX 580) |
|---|---|---|
| Models and objects appear and vanish | `VICTORY_MESH_SLOT_MB=32`: an emulated mesh draw's groups past its output slot (8 MB) were dropped without a word. The slot holds 202 to 780 groups of the sizes the title uses, it asked for up to 1,248 | gone for the user in one session after it; Wyrchik pointed at the output capacity on an RX 580 |
| Stalls of 2 to 17 seconds, the whole PC starved | `VICTORY_TITLE_HIGHEST=-1`: the title's six or seven "highest" job threads polled all six cores, the threads that submit the frame waited (priority inversion) | frozen log lines (over 600 ms) 22 of 32 before, 0 of 300 and 0 of 319 after |
| Ray tracing work that shows nothing on a card without it | skip lists, live through `VICTORY_SKIP_FILE` | about 15 to 20 ms for the screen probes, 10 ms for the rest, a scene at a time |

The skip groups (`rx580/skip`) hold shader hashes only. Where they came from: the lists of `Dathinel/victory-4gb` (`bvh_skinning`, light probes) and trustno1-coder's, by way of `vix0e0e/VIctory-LITE`, and groups by shader name of ours. A pass can also run every 2nd or 4th frame (`%2` and `%4` lines).

`TemporalResolve` of the screen probes must run: our ambient light hangs on it, without it everything is black in daylight.

## Mod menu

`rx580/modmenu` (.NET 8 SDK: `dotnet build rx580/modmenu -c Release`). `run_rx580.ps1` starts it. Numpad 0 (or top-row 0, F8, Insert) shows and hides it, 8/2 move, 4/6 change, 5 select, 7/9 change the page; without a number pad the arrows, Enter and Tab / Page Up / Page Down do the same (only while the menu is open). English and Turkish (Tools page). It changes passes (off, every 2nd or 4th frame), object and vehicle detail, ambient light, the largest texture size, sound and frame generation while the game runs, and saves your set. Groups on the Risky page leave ghosts or black areas when off: a pass that makes something is off while another that shows it still runs.

## Running it

`rx580/run_rx580.ps1` has all the settings used in the last test (PowerShell, not as administrator). Build first, put `D3D12Core.dll` in a `D3D12` folder next to `victory.exe`, then:

```powershell
.\rx580\run_rx580.ps1 -GameDir D:\path\to\game
```

That is the configuration behind the last row above (5 to 9 fps at 1080p output, 2/3 render scale). It turns sun shadows, sound decoding and many quality settings off; see the switches at the top of the file. The quality patches follow ToLIManl/VIctory-Hydra's engine.rs.

## What is on top of Simo's source

| Change | Switch |
|---|---|
| Emulated mesh draws go through the batched indirect clamp | `VICTORY_MESH_CLAMP_BATCH=0` to turn off |
| Skip intro movies, audio decoding off | `VICTORY_SKIP_MOVIES=1`, `VICTORY_AUDIO=off` |
| Barrier and flag fixes meant against GPU hangs (hangs still happen) | `VICTORY_COPY_DEST_FIX`, `VICTORY_CARD_STEPS_SRV`, `VICTORY_MESH_BATCH_SYNC` |
| One-frame draw breakdown | `VICTORY_DRAW_MAP=<file>` |
| Leaving out draws and dispatches by shader, live | `VICTORY_SKIP_FILE=<file>`, `VICTORY_SKIP_PIPELINES=<hash,..>` |
| Ambient light level, texture size limit, sound and frame generation from that file | `@ambient=`, `@texmax=`, `@audio=`, `@fg=` lines |
| Cut a submission in front of a reader of a copy at its place (experiment) | `VICTORY_PLACED_CUT=1` |
| Frame generation on a second GPU (Intel iGPU), experiment, tears at low fps; `@fg=1` in the skip file turns the made frames off | `VICTORY_IGPU_FG`, `VICTORY_IGPU_FG_FLOW` |
| Agility SDK exports and in-memory byte patches (from LilBigJP/ztrx-ps5-save-import) | `VICTORY_PATCH` |

Some parts are ported from other VIctory forks; see the commit messages and code comments.

`SimLauncher.ps1.ref` is Simo's launcher script, kept as a reference. It is not a runnable package in this branch.

---

# SimLauncher Core (Source Code)

Rust workspace for `SimLauncherCore.exe`, licensed under **GNU GPL-3.0-or-later** (see [LICENSE](LICENSE)).

## Build Requirements

- Windows 10/11 (x86_64)
- Rust toolchain specified in [rust-toolchain.toml](rust-toolchain.toml) (`stable`, edition 2024)
- MSVC C++ build tools (`link.exe`)

## Build Release Binary

```powershell
cargo build --release
Copy-Item .\target\release\victory.exe ..\bin\SimLauncherCore.exe -Force
```

## Run Tests

```powershell
cargo test -p victory-loader --lib resolution
cargo test -p victory-gpu --lib igpu_fg::tests
cargo test -p victory-gpu --lib panel::tests
cargo test -p victory-hle --lib lifecycle
```
