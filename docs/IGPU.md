# Old Wolf on integrated graphics (AMD Vega / Radeon 600M-class, shared memory)

Fixes and settings for laptops whose GPU has no memory of its own and shares
the system RAM (tested: Ryzen 5 5560U, Radeon Vega 6, 16 GB RAM, Windows 11).

## The problem

On a shared-memory GPU everything the runtime gives the card (textures,
render targets, copies of title memory) comes out of the same ~7 GB that
Windows lets the iGPU use. Old Wolf as shipped crosses that line and the
host device fails with `E_OUTOFMEMORY` (0x8007000E): "no shared buffer",
"host command list did not close", a crash when starting a new game (the
prologue never loaded), a crash in the foyer, and so on.

## What this branch changes

All of it is off unless its variable is set, so dedicated cards are not
affected.

- **`VICTORY_XMEM_COMMIT=1`** (`victory-hle/src/modules/xmem.rs`): the title's
  physical pages are made as a committed section (as under Wine), so the
  GPU side can open them as a host heap instead of copying them.
- **`VICTORY_INPLACE_VIEWS=1`** (`victory-gpu/src/inplace.rs`): view memory that
  is one run of such a section is placed over the section itself (no copy).
  Together with `VICTORY_INPLACE=1` this cut the process from ~12.9 GB to
  ~10.8 GB on our laptop.
- **`VICTORY_INPLACE_SECTIONS_MB`** (default 1024; **512 recommended on an
  iGPU**): on a shared-memory card every opened section counts whole against
  the card's budget. Section heaps nothing uses any more are now closed, and
  past this cap the runtime copies instead of opening another one. With 512
  the prologue (new game) loads on a 16 GB laptop for the first time.
- **`VICTORY_CLEAR2D=<hash>,...`** (`skip_clear.rs`, `draw.rs`): skipped dispatches
  of the listed programs also clear the 2D float images they write
  (`VICTORY_CLEAR2D_VALUE`, `VICTORY_CLEAR2D_ALPHA`), so a skipped pass leaves
  a clean image instead of garbage. Indirect dispatches are handled too.
- **`VICTORY_ALLOC_WATCH=1`** (`allocwatch.rs`, diagnostics): counts the host
  device's committed resources and heaps by the code that asked, for the
  RAM census. Off by default.

## Settings that matter (in order of effect)

1. **Do not combine `VICTORY_INPLACE=2` with `VICTORY_LATE_WAIT=0`.**
   `INPLACE=2` forbids late wait, and with every submission waited for the
   frame becomes serial: on our laptop ~700 ms = 310 ms CPU preparing +
   200 ms GPU + 146 ms waiting for copies back. Use `INPLACE=1` and leave
   `LATE_WAIT` **unset** (the relay then runs late wait stage 3): the
   prologue went from 2-3 fps to 4-6 fps.
2. `VICTORY_INPLACE_SECTIONS_MB=512` (see above).
3. **The BOOST page rows are off in the runtime by default.** The closed
   launcher sets them; if you start `victory.exe` yourself (script, task,
   Linux) they never turn on. Put them in the skip file as live lines:

   ```
   @tables_fast=1
   @frame_view_cache=1
   @placed_buf_fast=1
   @view_cache_fine=1
   @ambient_fast=1
   @clamp_fits=1
   @lut_sampler_fix=1
   @floor_gloss_fix=1
   @ambient_safe=1
   @ui_plane_fallback=1
   ```

   (`@tex_pace`, `@residency_priority`, `@trim_backoff` made textures blurry
   for us under memory pressure; leave them off on an iGPU.)
4. Skip groups that cost a lot on a weak GPU and are not needed with the
   ambient stand-in (`VICTORY_AMBIENT=1`): `sptrace`, `sprays`, `spfilter`,
   `spinject` (screen probes, ~30 ms a frame on Vega 6), `ao`, `water`
   (~24 ms), plus the usual `fog`, `fogvol`, `cloudbake`, `farshadow`, `rt`,
   `killfx`, `cableshadow`. **Do not skip `shadow`**: rooms go black and it
   saves nothing.
5. Do **not** use `VICTORY_RENDER_SCALE` below 1 (dark interiors, no skin) or
   clamp 4K depth targets (only a corner of the picture is drawn).

Note: the mod menu rewrites the skip file from its saved state
(`%LOCALAPPDATA%\victory-rx580\modmenu.json`) when it starts. Set the same
groups there (or in the PASSES page), or your hand-written lines are lost.
If the menu shows "Could not find a part of the path ...victory-rx580",
create that folder.

## Full environment we run with

```powershell
$s = @{
  OUTPUT='1280x720'; UPSCALER='6'; AMBIENT='1'; AMBIENT_FLOOR='0.15'; SKIP_CLEAR='1'; SKIP_MOVIES='1'
  RESIDENCY='1'; RESIDENCY_LIMITED='1'; LEVELS_ON_DEMAND='0'; TEXTURE_POOL='1'; POOL_BLOCK_MB='8'
  POOL_SPARE_BLOCKS='2'; POOL_STAGING_BLOCKS='1'; RIPE_BLOCKS='2'; TEXTURE_KEEP='2'; TEXTURE_OVERFLOW_L0='1'
  L0_MAX_MB='2048'; CARD_ROOM_FOR_TARGETS_MB='384'; CARD_ROOM_FOR_BUFFERS='0'; CARD_BUFFERS_MIN_MB='1'; CARD_BUFFERS_MB='128'
  BAKE_TEXTURES_MS='8000'; TEXTURE_NO_WAIT='1'
  VRAM_BUDGET_MB='6144'; TEXTURE_MAX='512'; TEXTURE_DROP_MIPS='3'
  INPLACE='1'; XMEM_COMMIT='1'; INPLACE_VIEWS='1'; SECTION_MB='16'; INPLACE_SECTIONS_MB='512'
  LIST_IDLE_MOST='32'; POOL_FULLEST='1'
  RELAY='1'; CARD_STEPS='2'; FILL_TITLE='1'; WIDE_BACK='1'; CARD_REHASH_RUNS='1'; JOIN_COPIES='1'
  INDIRECT_WINDOW='1'; RELAY_COPY='1'; PLACED_ORDER='1'; INDIRECT_BATCH='2'; MESH_BATCH='8'; MESH_SLOT_MB='32'; JOIN_PARTS='16'
  CARD_AWAKE='0'
  DYNAMIC_SLOTS='262144'; TEXTURE_STAGE_MB='64'; WINDOW_IDLE_MS='1500'; SEND_SPARE_MB='16'; WINDOW_REUSE='1'
  MAP_THREADS='1'; TITLE_HIGHEST='-1'; THIN='1'; THIN_THREADS='4'; LAND_THREADS='2'; PIPELINE_BOOK='1'
}
foreach ($k in $s.Keys) { Set-Item "Env:VICTORY_$k" $s[$k] }
```

`VRAM_BUDGET_MB=6144` with no margin: lower budgets (5632 + margin) left half
the screen black (no room for textures). The low-RAM rows (`DYNAMIC_SLOTS`
... `WINDOW_REUSE`) are the launcher's "Low RAM mode".

## Results on Ryzen 5 5560U / Vega 6 / 16 GB

| | before | after |
|---|---|---|
| New game (prologue) | crash, E_OUTOFMEMORY at ~6.95 GB | loads, VRAM ~5.9-6.5 of 6 GB |
| Foyer / going outside | crash at ~7.8 GB | works, ~7.4 GB peak |
| Process RAM | ~12.9 GB | ~10.8-12.4 GB |
| Prison (prologue) fps | 1.5-3 | 4-5 |

The GPU is the limit after this: the title's own lighting and shadow passes
take ~150-250 ms a frame on Vega 6. A diagnostics build
(`--features diagnostics`) with `VICTORY_GPU_TIMING=1 VICTORY_D3D12_DRED=1`
prints "the card's time by command" per shader, which is how the skip list
above was chosen.

## Building

```
cargo build --release -p victory
```

(see the main README for the toolchain; `DXC` must point to `dxc.exe` for the
hand-written shaders).
