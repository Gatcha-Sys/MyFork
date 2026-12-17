# `vodka.env`

A launcher that starts `vodka.exe` without your environment variables (AmericasLauncher is one) cannot
pass the `LARP_*` switches. Put them in a file named `vodka.env` in the same folder as `vodka.exe`
instead:

```
# a comment
LARP_D3D12_DEBUG=1
LARP_ASYNC_COMPUTE=0
```

- One `NAME=value` per line. Blank lines and lines starting with `#` or `;` are skipped. A leading `set `
  is accepted. A value may be in matching `"` or `'`.
- Only names that start with `LARP_` are read; anything else is listed in the log as not taken.
- Notepad saves a new file as `vodka.env.txt` and Explorer hides the `.txt`: that name is read too when there is no
  `vodka.env`. Without either, the log says `vodka.env: none beside the program` with the folder it looked in.
- A variable that the process already has wins over the file.
- The log (`%LOCALAPPDATA%\larp\vodka-last-run.log`) has a line `vodka.env: settings read` with what was
  applied. Change the file and start the game again; nothing else is needed.

## Switches that help find a GPU hang (device removed, `0x887A0006`)

Try one change at a time and keep the log of each run.

| Line | What it tells |
|---|---|
| `LARP_D3D12_DEBUG=1` | Turns on the D3D12 debug layer (needs `D3D12\d3d12SDKLayers.dll` of the same Agility SDK, which the `vodka-win64-vega-completo` package has). The first error it finds is added to the crash line (`debug layer: ...`). Slower. |
| `LARP_ASYNC_COMPUTE=1` | Turns the true compute queue back on (off by default on Vega). If it crashes again only with this on, the compute queue's barriers are the problem. |
| `LARP_ONE_QUEUE=1` | Runs the title's compute submissions on the graphics queue. |
| `LARP_FRAME_GENERATION=off` | Turns every frame generation off (XeSS and FSR). `LARP_XESS_FG=0` alone hands frame generation to FSR's when `settings.ini` asks for it. |
| `LARP_WINE_NO_SPARSE=1` | Makes the buffers of streamed geometry (and ray tracing's) whole, with no tile mappings (`UpdateTileMappings`) on the graphics queue. Takes more card memory. Tells whether a hang outside every list is in the mappings. |
| `LARP_ASYNC_RESIDENT=0` | New read-only textures are resident when made, instead of being made resident by the paging queue with the host queues waiting for it. Tells whether a hang outside every list is in that paging. |
| `LARP_LEGACY_INDIRECT_SYNC=0` | Where the driver has no enhanced barriers (Vega, Polaris): a barrier before a read of indirect arguments is only a UAV barrier again, without the transition of a buffer of ours to `INDIRECT_ARGUMENT` that holds the command processor's fetch of the arguments until their writers are done. For comparison only: without that transition indirect dispatches read stale records and hang the GPU. |
| `LARP_GUARD_RT_DISPATCH=all` | Bounds every indirect dispatch of the title before it runs (65,535 groups a dimension, 2^20 a dispatch, the list's budget), not only the RT lighting programs that `=1` bounds. A record left as garbage then runs less or empty instead of hanging the GPU. Costs one small compute pass a dispatch. Tells whether a hang in an `ExecuteIndirect` is a dispatch too large. |
| `LARP_XESS_FG=0` | Turns XeSS frame generation off, whatever `settings.ini` asks. On cards not Intel's it presents through a high-priority queue of its own, and it asks for 40 frames a second or more before generating. Tells whether a hang that comes when the title leaves the menu is in frame generation. |
| `LARP_SPLIT_WAVES=0` | Turns split waves off: console programs of 32 lanes are refused by the driver instead of run. Tells whether the hang is in a split-wave program. |
| `LARP_BARYCENTRICS=0` or `1` | Forces the barycentric fallback off or on. |
| `LARP_SKIP_PIPELINES=<16-digit hash>,...` | Leaves out the pipelines with these shader hashes (the hashes are in the crash line). |
| `LARP_LEGACY_BARRIERS=1` | Legacy barriers on any GPU (they are already used where the driver has no enhanced barriers). |
| `LARP_LEGACY_TRACK=0` | A legacy barrier from `UNDEFINED` leaves the common state, as in earlier builds, instead of the state the texture was last moved to. |
| `LARP_MESH_EMULATION=0` | Turns the mesh shader emulation off: mesh pipelines are refused (world geometry missing) instead of run as compute plus a draw. Tells whether a hang is in the emulation. |

## Switches for the mesh shader emulation (Vega and other GPUs without mesh shaders)

| Line | What it does |
|---|---|
| `LARP_MESH_EMULATION=0` | Off: mesh pipelines are refused, as before this build. |
| `LARP_MESH_SCRATCH_MB=128` | The scratch buffer the mesh programs write to, in MiB (default 64, 8 to 512). Each half holds one part; larger means fewer parts and barriers per big mesh dispatch, at the cost of card memory. |
| `LARP_MESH_INDIRECT_ROUNDS=12` | How many rounds (each half of the scratch buffer) one indirect mesh dispatch may take (default 8, 1 to 16). Groups past the last round are not drawn; each round costs a barrier even when empty. Raise it if parts of the world are missing only where the title draws indirectly; lower it if the mesh draws cost too much GPU time. |
| `LARP_MESH_EMU_EXPLODED=0` | Emulated mesh draws draw triangles with an exploded corner again (a position that is not finite or past 2^27 in a component). By default they are left out: one of them covers the whole screen, and a draw of them can hang a Vega past the driver's timeout. For comparison only. |

The log says `mesh emulation: mesh programs run as compute programs` once when it starts, and `indirect mesh executions run in rounds` with the capacity in groups the first time the title draws indirectly.
