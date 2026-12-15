# Vega (GCN 5) on top of victory-rx580

This branch is bymsec/victory-rx580 (v0.3.5, 533901a) with one change for AMD Radeon RX Vega:

- A GCN card (an AMD card whose narrowest wave is 64 lanes: Vega, Polaris) takes the RX 580's
  tested paths: no hardware barycentrics and no conservative rasterization, even where the
  driver offers them (Vega does, the RX 580 does not). Vega was otherwise running code paths
  nobody had tested.
- `VICTORY_GCN_AS_POLARIS=0` keeps the card's own features; `VICTORY_BARYCENTRICS=0|1` and
  `VICTORY_CONSERVATIVE_RASTER=0|1` set each one.
- The log says `host is AMD GCN (64-lane waves only)` when this applies.

Use: replace the core executable of your Old Wolf folder with `victory.exe` from this build
(keep a copy of the old one), and its `shader-replace` folder with this one.
