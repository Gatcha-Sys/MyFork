# Run Simo-RX580 on Linux

A guide to installing and running **Simo-RX580** using **victory-proton** on Linux.

> [!NOTE]
> Community guide by LuigiTheJokesterAlvarez (PR #10), not tested by us on Linux. It uses the separate [victory-proton](https://github.com/datingesp-hash/victory-proton) script. The settings in step 4 are the ones that worked for its author; they may lag behind the Windows launcher (for example they keep sun shadows off).

---

## Prerequisites

Before starting, ensure your system meets the following requirements:

- **Mesa Drivers:** Latest version installed.
- **Command Line Utilities:** `git` and `curl`.

### Installing Prerequisites (Arch Linux / CachyOS)

```bash
sudo pacman -S mesa git curl
```

---

## Installation & Setup Steps

### 1. Clone and Set Up Victory-Proton

Clone the repository and follow any setup steps in its `README.md`:

```bash
git clone https://github.com/datingesp-hash/victory-proton.git
cd victory-proton
./victory-proton setup
```

---

### 2. Add the Simo Profile

Add `simo` as a profile:

```bash
./victory-proton profile add https://github.com/bymsec/victory-rx580/tree/main simo
```

---

### 3. Verify and Set Default Profile

List profiles to confirm `simo` is present, then select it:

```bash
./victory-proton profile list
./victory-proton profile simo
```

---

### 4. Warm Shaders and Run

Pre-compile/warm shaders first (this can take around 10 minutes depending on your CPU and GPU):

```bash
./victory-proton victory warm
```

Then launch with the required environment variables attached to the `victory-proton` command (run from a shell or put it in a `.sh` script):

```sh
#!/bin/sh
VICTORY_OUTPUT=1920x1080 VICTORY_AUDIO=off \
VICTORY_UPSCALER=6 VICTORY_PANEL=1 VICTORY_AMBIENT=0.6 VICTORY_SKIP_MOVIES=1 VICTORY_PROCESS_PRIORITY=normal \
VICTORY_RESIDENCY=1 VICTORY_RESIDENCY_LIMITED=1 VICTORY_LEVELS_ON_DEMAND=0 VICTORY_TEXTURE_POOL=1 VICTORY_POOL_BLOCK_MB=16 \
VICTORY_POOL_SPARE_BLOCKS=4 VICTORY_POOL_STAGING_BLOCKS=2 VICTORY_RIPE_BLOCKS=2 VICTORY_TEXTURE_KEEP=2 VICTORY_TEXTURE_OVERFLOW_L0=1 \
VICTORY_L0_MAX_MB=4096 VICTORY_CARD_ROOM_FOR_TARGETS_MB=384 VICTORY_CARD_ROOM_FOR_BUFFERS=0 VICTORY_CARD_BUFFERS_MIN_MB=1 \
VICTORY_BAKE_TEXTURES_MS=8000 VICTORY_TEXTURE_NO_WAIT=1 \
VICTORY_RELAY=2 VICTORY_CARD_STEPS=2 VICTORY_FILL_TITLE=1 VICTORY_WIDE_BACK=1 VICTORY_CARD_REHASH_RUNS=1 VICTORY_JOIN_COPIES=1 \
VICTORY_INDIRECT_WINDOW=1 VICTORY_RELAY_COPY=1 VICTORY_PLACED_ORDER=1 VICTORY_INDIRECT_BATCH=2 VICTORY_MESH_BATCH=16 VICTORY_JOIN_PARTS=16 \
VICTORY_CARD_AWAKE=0 \
VICTORY_MAP_THREADS=1 VICTORY_TITLE_PRIORITIES=0 VICTORY_THIN=1 VICTORY_THIN_THREADS=4 VICTORY_LAND_THREADS=2 VICTORY_PIPELINE_BOOK=1 \
VICTORY_PATCH='0x28d0d60=31c0c3:ffc9f7c1f7ffffff0f94c0c3,'\
'0x1c9bea0=31c085c9b980000000c605c48b8b0601909090c4e279f7c9890582578b0683c007890d61578b0689055f578b06c3:31c085c9b980000000c605c48b8b06010f9fc0c4e279f7c9890582578b0683c007890d61578b0689055f578b06c3,'\
'0x224360a=b8cdcc4c3d8905ebabf107c5f96ec090:c5fa1086d4000000c5fa1105e6abf107,'\
'0x2243651=c705f161600400006040909090909090:c5fa10860c010000c5fa1105eb616004,'\
'0x2243720=c70526d1d9060000c03f909090:c5fa108684010000e813bcca03,'\
'0x1df504d=c5f81105af913608:c5f81105ab913608,'\
'0x22436ff=31c990909090:8b8e78010000,'\
'0x2243715=31c990909090:8b8e78010000,'\
'0x22436e9=31c990909090:8a8e7c010000,'\
'0x224370a=31c990909090:8b8e80010000,'\
'0x2243738=31c931d29090909090909090:8b8e800000008b96b8000000,'\
'0x224375c=31c990909090:8b8e6c010000,'\
'0x2243751=31c990909090:8b8ea8000000,'\
'0x22436c7=31c990909090:8b8e94010000,'\
'0x22436d5=31c990909090:8b8e90010000,'\
'0x2243602=31c990:8b4e74,'\
'0x5702764=39c09090:83797400,'\
'0x5b830cf=b80001000090894604b89000000090894608:8b87a00100008946048b87a4010000894608,'\
'0x5b83101=31c990909090:8b8fbc010000,'\
'0x2243767=31c931d29090909090:8b4e608b96d0000000,'\
'0x224361f=31c931d29090909090:8b4e708b9628010000,'\
'0x2243639=31c090909090:8b86b0000000,'\
'0x1a66060=41b90100000090:448b8f8c010000,'\
'0x45f48b=9090909090909090:c5fa5f05457ab605,'\
'0x5705b63=c705cb72dd0200000000:c705cb72dd0204000000,'\
'0x97dc50=b90000000083f800:b90400000083f804,'\
'0xcc146b=c70000004842:c7003d8d3043,'\
'0x1ce8bb7=be0002000083fa03eb0d:be0004000083fa03770d,'\
'0x5ad0b19=31c090909090:8b805c010000,'\
'0x22436f4=31c990909090:8b8e54010000,'\
'0x5ad0a73=31c990909090:8a8e50010000,'\
'0x5ad0a87=31c090909090:8a8659010000,'\
'0x5ad0a66=c5f857c090909090:c5fa1086bc000000,'\
'0x5ad09fd=c5f857c090909090:c5fa1086c4010000,'\
'0xcc1a8c=31c990:8b4868,'\
'0x2243775=31c99090909090:837e68030f9dc1' \
victory-proton run -n --console series-s
```
