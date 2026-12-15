# Old Wolf: GTA VI on PC with an old GPU (RX 580)

**Old Wolf** is a free Windows launcher that runs your own copy of the Xbox Series version of GTA VI on a PC, tuned for older graphics cards like the **AMD Radeon RX 580 8 GB**. You click **Play**, it starts the game with the right settings.

It is built on **Simo's fork of [VIctory](https://github.com/Marvisak/VIctory)**, the Xbox Series runtime by Marvisak and contributors.

> [!WARNING]
> **Experimental.** Expect low fps (about 10-18), slow first minutes, missing textures and possible GPU freezes. **Save your work before you play.**

> [!IMPORTANT]
> **No game files are included and none ever will be.** You need your own legally owned copy of the game files.

---

## 1. What you need

| | |
|---|---|
| **Game files** | Your own copy of the Xbox Series game folder. It must contain `game_scarlett_master.exe`. |
| **Windows** | Windows 10 or 11, 64-bit |
| **RAM** | **32 GB.** The game uses 20-23 GB. 16 GB is not enough. |
| **Page file** | **On, on an SSD.** The game commits about 32 GB, so RAM + page file should be at least 40 GB: leave it on *System managed*, or with 16-24 GB RAM set a fixed page file of 24 GB or more. Too small a page file closes the game with an out-of-memory error. The launcher checks it. |
| **Graphics card** | Tested on AMD Radeon RX 580 8 GB only. Other DirectX 12 cards may work, nothing promised. Keep your GPU driver up to date. |
| **Disk space** | About 2 GB free on the C: drive (shader cache + saves) |
| **.NET 8 Desktop Runtime** | Free from Microsoft, see step 2 |

---

## 2. Install, step by step

**Step 1: Download Old Wolf**

Go to **[Releases](https://github.com/bymsec/victory-rx580/releases)**, take the newest version at the top and download `OldWolf-rx580-simo.zip` (under *Assets*).

**Step 2: Install .NET 8 Desktop Runtime** (once)

Open [dotnet.microsoft.com/download/dotnet/8.0](https://dotnet.microsoft.com/download/dotnet/8.0). In the **.NET Desktop Runtime** row, click **x64** under *Windows*, then run the installer. Skip this if you already have it: Old Wolf tells you if it is missing.

**Step 3: Unzip**

Right-click the zip, choose **Extract All...**, pick a normal folder like `C:\Games\OldWolf`.
Do **not** run it from inside the zip, and do not put it in `Program Files`.

**Step 4: Start `OldWolf.exe`**

Double-click `OldWolf.exe` in the folder you extracted.
- If Windows shows **"Windows protected your PC"**, click **More info**, then **Run anyway**. The launcher is not signed, that is why.
- Do **not** use *Run as administrator*.

**Step 5: Pick your game folder**

Click **Select** (in the Advanced view: **Browse**) and choose the folder that has `game_scarlett_master.exe` in it. You should see **"Game files verified"**. The button then says **Change**, in case you want to pick another folder later.

**Step 6: Click Prepare** (only the first time)

This translates the game's shaders for your PC. It takes a while (step 1 alone was about 6.5 minutes on our PC) and runs at low priority. Wait until both steps are done.

**Step 7: Click Play**

The game window opens. The first start takes longer than later ones.

> [!NOTE]
> **The first 10-20 minutes are slow** (around 3 fps, hair or objects can be missing). The game is still building graphics pipelines. It gets better and stays better on the next starts.

---

## 3. In the game: the mod menu

The mod menu opens with the game. With it you turn effects on/off **while playing** to trade looks for fps.

Works with or without a number pad:

| No number pad | Number pad | Does |
|---|---|---|
| **0** (top row) or **F8** | **Numpad 0** (or **Insert**) | Show / hide the menu |
| **Arrow up / down** | **Numpad 8 / 2** | Move up / down |
| **Arrow left / right** | **Numpad 4 / 6** | Change the value |
| **Enter** | **Numpad 5** | Select |
| **Tab** (next) or **Page Up / Page Down** | **Numpad 7 / 9** | Previous / next page |

**Mouse** (when the game is not holding the mouse; F1 or middle click frees it): click a tab to change the page, click ON/OFF to switch it, left click a value to raise it and right click to lower it, or scroll over a row. Clicks on the menu do not reach the game.

While the menu is open these keys go to the menu, not the game (close it to use the arrows and Enter in the game again).

Do not see it? Click once into the game window and make sure no other mod menu is open. The menu can be switched to Turkish on the Tools page.

---

## 4. Launcher settings

**Basic** view (default): set **Quality** to **Balanced** (default) or **Performance** (smaller window, more fps) and press Play. Fine for most people.

**Advanced** view (button at the top) has more options. These apply when the game starts, not while it runs:

| Setting | What it does |
|---|---|
| **Sun shadows** | On by default. Off can give a bit more fps outdoors, but the game looks flat. |
| **Output resolution** | Window size: 1280x720 (default), 1664x936, 1920x1080 |
| **Upscaler: Title 2/3 (Default)** | The game's own upscaler at 2/3 size. Fastest, use this. |
| **Upscaler: Title Native (1.0x)** | Full size, sharper, slower |
| **Upscaler: FSR Quality (0.67x)** | AMD FSR. Always runs at 1920x1080 (the only size the game's FSR accepts). Much slower on an RX 580. |
| **Memory watchdog** | On by default: closes the game before your RAM runs out, so Windows does not freeze. You can turn it off (a warning asks first), but then the whole PC can freeze and need a hard reset. Only for 32 GB+ RAM with nothing important open. Prepare always keeps it on. |

---

## 5. Problems and fixes

| Problem | Fix |
|---|---|
| "Windows protected your PC" | **More info** -> **Run anyway** |
| Asks for .NET / does not open | Install the **.NET 8 Desktop Runtime x64** (step 2) |
| Game files not verified | In step 5 pick the folder that **directly** contains that file, not its parent |
| Very low fps at the start, missing hair | Normal for the first 10-20 minutes, see the note in step 7 |
| Game closes by itself after a while | Old Wolf's memory guard closed it to stop Windows from freezing (above 27 GB used or under 1.5 GB free RAM). Close the browser and other big programs. If you have lots of RAM you can turn the watchdog off in the Advanced view, at your own risk. |
| Black screen / picture freezes / screen flickers and the game dies | GPU hang (the driver resets). Restart the game. If it happens again and again, reboot the PC. |
| Freezes in the prison scene of **New Game** | Known problem on RX 580. Save often; loading an existing save skips that scene. |
| Crash while loading with FSR | Switch the upscaler back to **Title 2/3 (Default)** |
| Mod menu does not appear | Num Lock on, click into the game window, close any other mod menu |

**Still stuck?** Click **Logs** in the launcher, take the newest `run.log`, and open an [issue](https://github.com/bymsec/victory-rx580/issues) with your GPU, RAM and what happened. This is a hobby project: no promises on fixes.

---

## 6. Where your files are / uninstall

Nothing is written into your game folder.

| What | Where |
|---|---|
| Saves | `%LOCALAPPDATA%\OldWolf\data-simo` |
| Shader cache | `%LOCALAPPDATA%\OldWolf\cache-simo` |
| Launcher settings and logs | `%LOCALAPPDATA%\OldWolf` |
| Mod menu settings | `%LOCALAPPDATA%\victory-rx580` |

To open these, press **Win + R**, type `%LOCALAPPDATA%` and press Enter.
**Uninstall:** delete the Old Wolf folder, then `%LOCALAPPDATA%\OldWolf` (this deletes your saves too) and `%LOCALAPPDATA%\victory-rx580`.

---

## Credits

- **Simo**: the runtime is Simo's fork of VIctory; the main work is Simo's
- **[VIctory](https://github.com/Marvisak/VIctory)**: Xbox Series runtime by Marvisak and contributors
- **[Biskwit/VIctory-reloaded](https://github.com/Biskwit/VIctory-reloaded)**: submit-thread speedups
- **[ToLIManl/VIctory-Hydra](https://github.com/ToLIManl/VIctory-Hydra)**: quality patch ideas and addresses
- Skip lists partly from Dathinel/victory-4gb and vix0e0e/VIctory-LITE
- RX 580 settings, mod menu and the Old Wolf launcher: bymsec

## Linux

Old Wolf is Windows only. For Linux (Proton) there is a community guide: **[LINUX_GUIDE.md](LINUX_GUIDE.md)** (not tested by us).

## For developers

Technical notes, measurements and all `VICTORY_*` switches: **[rx580/NOTES.md](rx580/NOTES.md)**. Build with `cargo build --release -p victory`, run with `rx580/run_rx580.ps1`.

## License

**GPL-3.0-or-later**, see [LICENSE](LICENSE). The source of every released `victory.exe` is in this repository (each release names its commit).
