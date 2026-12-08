# RAC-RS 2

<a href="https://recomplauncher.com/game/rac-rs2"><picture><source media="(prefers-color-scheme: dark)" srcset="https://recomplauncher.com/assets/press/launcher/badge-light.svg"><img alt="Get it on RecompLauncher" src="https://recomplauncher.com/assets/press/launcher/badge-dark.svg" height="48"></picture></a>

An unofficial PC port of **Ratchet & Clank 2 / Going Commando** (PlayStation 2, 2003), written in Rust. It runs the game's own code, built from **your own disc**. It is the sister project of RAC-RS (Ratchet & Clank 1) and shares its engine.

> **No game data is included.** This package contains no game code, graphics, sound, text or other game files.
> The setup reads your own copy of the disc and creates everything it needs on your PC. You need to own the game.

Project site: https://asobicodes.dev
Support the project (no pressure tho!): https://ko-fi.com/asobicodes

## Status

**v0.3.0 is an early release.** Its goal is a game you can play from start to end without crashes and without visual glitches. Expect rough edges; see [Known issues](#known-issues). What is new since v0.2.0: [CHANGELOG.md](CHANGELOG.md).

- Gameplay follows the original PS2 game: the game logic is the original code.
- Widescreen (the picture also fills ultrawide windows) with a square-pixel HUD (Options > Display > HUD > HUD shape), keyboard and mouse with a Controls page (rebind keys, mouse buttons and controller buttons, stick dead zone), gamepads (XInput, DualShock 4, DualSense), and an optional modern camera (mouse look, Static and Smooth camera, Raised or Steady strafe aim, reticle aiming for the Lancer, Heavy Lancer and Pulse Rifle).
- 47 achievements, with a list in the pause menu, see [Achievements](#achievements).
- PCSX2 texture packs (HD packs), see [Texture packs](#texture-packs), and script mods (two are bundled: [Arsenal Mastery](#arsenal-mastery) and [Arsenal Mastery 2016](#arsenal-mastery-2016)), see [Mods](#mods).
- Optional modern graphics (set Lighting to Enhanced): ambient occlusion, global illumination, sun shadows and sun rays, enhanced water with reflections and waves, volumetric fog and clouds, fire and smoke, explosion fire for several weapons, light from flying rockets, heat shimmer above lava, fur on Ratchet, shiny metal, vegetation, draw distance, frame smoothing, brightness and contrast, a sharp HUD. The Classic settings keep the original look.
- Modern menu pages (Options, Load, Save, vendor, Weapons, Gadgets, Items, Quick Select, Help, Sound, Galactic Map, in-level Map and Missions, Ship Shack) with mouse support, in the new **Modern 2.0** look since v0.3.0. Modern 1.0 (the v0.2.0 look), Original and Classic stay available (Options > Game > Menu style), and the mouse works on most of the Classic screens too.
- Over-the-shoulder aim camera (Options > Camera > Strafe aiming), snow and sand you can dig and melt (Options > Graphics > Snow & sand), explosion craters Ratchet can step into, bump mapping on walls and floors (Options > Graphics > Surface detail), clouds fitted to each planet.
- Upscalers on Windows: AMD FSR and NVIDIA DLSS, with Frame Generation. Vulkan or DirectX 12.
- Updates: the game checks by itself whether a newer version is out, see [Updating](#updating). The optional [RAC-RS Launcher](#launcher) app installs, starts and updates the game for you.
- PAL / Europe and USA discs. Windows 10 / 11 and Linux (x86-64).

## How it works

When you run setup, it translates the PS2 code from your disc into native Rust ("static recompilation"), and that code runs on a PS2 CPU core written in Rust. Because the game logic is the original code, gameplay behaves like the PS2 version. Everything around it is native PC code written for this port: graphics, sound, movies, input, saving and the PC features.

## What you need

- **The game disc:** Ratchet & Clank 2 / Going Commando, **PAL / Europe v1.00** (serial SCES-51607, an image of about 3.3 GB) or **USA v2.00** (serial SCUS-97268, about 3.6 GB). Make an `.iso` image of **your own** disc. Setup picks the disc by the image's size and checks it by its SHA-1 checksum. Other versions (other USA versions, Japan, Platinum / Greatest Hits re-releases) are not supported.
- **Windows 10 or 11, 64-bit**, with about **6 GB of free disk space** and an internet connection for the first setup. A graphics card with Vulkan or DirectX 12 support.

## Setup (Windows)

1. Unzip **rac-rs2-0.3.0.zip** anywhere (a folder without special characters in its path is safest).
2. Double-click **Setup.cmd** and pick your `.iso` file (PAL or USA). A tick-box offers to install the **RAC-RS Launcher** as well (an optional app, see [Launcher](#launcher)).
3. Wait. Setup gets its own private copy of its tools into the `toolchain` folder (nothing is installed on your PC, no admin rights), checks the disc, generates the game code from it and builds the game. The first build takes about 15 minutes on a fast PC and up to about half an hour on a 4-core CPU.
4. Play: double-click **"Ratchet & Clank 2 (rac-rs)"** on your desktop, or **Play.cmd** in the game folder (Play.cmd also switches on the diagnostic record, see [Reporting a problem](#reporting-a-problem)). `Setup.cmd -Console` runs setup in a console window if something goes wrong.

**Already have RAC-RS (Ratchet & Clank 1) or another RAC-RS install on this PC?** Setup finds it and copies its tools instead of downloading them again (or point it there: `Setup.cmd -ToolchainFrom "<folder>"`). It only takes tools that run and have the exact version Setup needs; anything else is downloaded as usual. Your other install is left as it is.

**Linux:** Already have RAC-RS (Ratchet & Clank 1) or another RAC-RS install? setup.sh copies its tools instead of downloading them (or point it there: `sh setup.sh --toolchain-from <folder>`).

**Switching discs:** to change an install from one disc to the other, run Setup again and pick the other disc's image. Setup removes the game code it generated from the old disc and generates it again from the new one (some minutes, like a first install), so the code of the two discs never mixes. Switching leaves your memory card as it is.

Your saves are kept in the `player` folder. Setup does not touch an installed RAC-RS (Ratchet & Clank 1): the two games live in separate folders and have separate shortcuts.

**Do not share or upload the generated files or the built game.** They contain code generated from the game disc. Everything setup creates stays inside this folder.

## Linux

In the unzipped folder:

```
sh setup.sh --iso "/path/to/disc.iso"   # downloads the tools, checks the disc, generates the game code, builds
./play.sh                               # starts the game
```

`setup.sh` downloads its own tools into the game folder, needs no `sudo` and no development packages, only a Vulkan driver and the usual desktop libraries (ALSA, udev, the Vulkan loader, the X11 window libraries); it tells you if one is missing. Linux support was tested under WSL (Ubuntu) with software Vulkan; real drivers and desktops are not tested yet, so please report what you find. The Linux build has no Windows-only options (Renderer, upscalers). Some systems (Arch, Fedora, SteamOS) allow a program only 1024 open files, which is too few for the final link of the game; `setup.sh` raises the limit for the build by itself and prints how many files are allowed. If the build still fails with that message, raise the hard limit (`/etc/security/limits.conf` or `DefaultLimitNOFILE` in systemd) and run `setup.sh` again.

## Updating

When you start the game, it checks online whether a newer version of RAC-RS 2 is out. On Windows, if there is one, a window asks you before the game starts: click **Update now** to update (your saves and settings are kept), or **Not now** to just play. If you are offline, or there is no newer version, nothing shows and the game just starts. On Linux the game shows a notice only; to update, use the Launcher. The check only downloads a small version file from this project's GitHub page; nothing about you or your game is sent.

## Launcher

The **RAC-RS Launcher** ([AsobiCodes/rac-rs-launcher](https://github.com/AsobiCodes/rac-rs-launcher)) is an optional app, the easy way to use this game. Version 0.1.10 or newer knows all of this game's v0.3 features (Menu style, Snow & sand, Strafe aiming, Clouds look, both mods); version 0.1.9 knows the v0.2 ones. It also knows the USA disc (for game version 0.2.0 and newer). It can install the game for you (Library > New install > Game: Ratchet & Clank 2; it downloads this release and runs Setup), start it, change the PC options in a Settings page, and update it. The Settings page lists only the options this game really has; Resolution, the Graphics Preset and the key bindings are set in the game's own Options menu. The Mods tab (texture packs) and the Achievements tab are open for game version 0.2.0 and newer. The game works the same without the launcher. In Setup (Windows), the tick-box installs the launcher too, and the desktop shortcut then opens it.

## Controls and options

Keyboard and mouse work out of the box, and the game's button prompts name your keys. Change any key, mouse button or controller button in Pause > Options > Controls (the Show row switches between Keyboard and mouse and Controller). Controllers work too, also when plugged in after the game has started. **F5** quick-saves and **F9** quick-loads the whole game state (the game restarts into your newest quick save).

All PC options are in the game's Options menu (pause menu, or the title screen): the pages are Display (window or fullscreen, aspect ratio, render scale, Resolution, Renderer, Upscaler and quality, Frame Generation, FPS limit, Brightness and Contrast, HUD with position, scale and shape), Graphics (Preset Low / Medium / High, which sets every row on this page, High meaning every effect on its highest level; Lighting Classic / Enhanced and the effects above, each with its own levels), Camera (including Reticle aiming), Controls, Game (Fast travel) and Mods (script mods and texture packs). The Renderer and Frame Generation take effect after a restart. A row that has no effect in your current setup is greyed out and keeps its value.

**HUD shape:** the game draws its HUD for a stretched 4:3 picture, which looks too wide on a widescreen window. HUD shape = Square (default) draws the boxes with square pixels; PS2 brings back the original width. It needs the sharp HUD and is greyed out with HUD Original or a 4:3 picture.

**Reticle aiming:** hold the aim button (right mouse button or R2) with Camera = Smooth or Static and Strafe aiming = Raised, and a circle at the middle of the screen shows where the shots go. The Lancer, Heavy Lancer and Pulse Rifle shoot at that circle; the other weapons shoot as in the original and show their ring on their own line of fire.

**Fast travel** (Game tab, Off by default) cuts the wait of 3 to 4 seconds at the end of a flight to another planet.

## Achievements

47 achievements (skill points, platinum bolts, bolts, planets, weapons, armor, ship parts, the museum and more). A pop-up shows when one unlocks; the list is in the pause menu on the ACHIEVEMENTS tab (click it, use the arrow keys, F6, or Select / M). They count only in your own game (Continue, Load, New Game, F9 quick load) and are switched off in Debug mode, in a game started from a test savestate and with a quick save made by an older version (press F5 once in v0.2.0); the list says which. The progress is stored in a file in your `player` folder. The launcher shows the list too (Achievements tab). "Mutation Complete" (beat the Yeedil boss) is not in yet.

## Texture packs

Texture packs for PCSX2 made for Ratchet & Clank: Going Commando (PAL or USA disc) work. Unpack the pack (the launcher opens folders and .zip files; extract a .7z or .rar first), then either add its folder on the launcher's Mods page (Add folder, Add .zip, drag and drop, or Import from PCSX2; the launcher writes the pack's `mod.json`) or put it into the `mods` folder of the game with a `mod.json`. Switch packs on and off in Options > Mods (a "Texture packs" row for all packs and one row per pack) or on the launcher's Mods page; a change shows from the next planet. The game loads the replacements per planet in the background; a big HD pack needs about 100 to 350 MB of video memory per planet. A pack made for the PS2 picture is often a gentle upscale: it looks sharper up close and at high resolutions and close to the original from a normal distance. The packs are not part of this project and are not included.

## Mods

Script mods in the format of RAC-RS (Ratchet & Clank 1) load from the `mods` folder when the mod loader file (`omniloader.dll`) is next to the game; Setup puts it there. **Script mods are Windows only: no mod loader ships for Linux yet.** Options > Mods lists the mods with an On / Off switch; the row says "Not available" if the loader is missing, and names the reason when a mod is refused. Two mods are preinstalled and OFF: [Arsenal Mastery](#arsenal-mastery) and [Arsenal Mastery 2016](#arsenal-mastery-2016).

Since v0.3.0 the loader speaks the current OpenRAC mod interface (1.42), so mods made for OpenRAC load: Xbox Icons and Item Randomizer run on both discs, Difficulty and New Game++ on the PAL disc (they are refused on the USA disc for now). A mod can read Ratchet's position, state and health, list the objects of the level, test whether a line hits the level, convert a world point to the screen, read and write bolts, read the keyboard and mouse, show PNG pictures and draw text in a sharp font. It can hook the game's own functions (a weapon's upgrade, the upgrade scene and the message box after it, damage, the pause pages, menu sounds; PAL and USA), read each weapon's XP, current form and owned flag, the item records and the level badges on the pause Weapons page, and keep its own saved data in your player folder. A game started from a save state, and a mod reloaded from the Mods page in the middle of a level, get the mod's hooks at once. On the USA disc mods are told "ntsc" (as in Ratchet & Clank 1), so a mod must list "ntsc" in its `games` to load there; a mod that reads memory addresses by itself (not through the mod API) reads the PAL places on the USA disc.

## Arsenal Mastery

Arsenal Mastery is a script mod that comes with the game (our own mod, MIT licence; its folder is `mods/arsenal-mastery`). It is **off** until you switch it on: in the launcher's Mods tab, or in the game's Options > Mods. It works on the PAL and the USA disc and needs the mod loader (Windows only).

- Every weapon has 8 levels, V1 to V8, which grow from the game's own weapon experience. A level raises the weapon's **damage** only.
- At V3 the weapon becomes the game's own evolved weapon. At each level-up the game's own upgrade animation plays, and a damage panel counts the new damage up. (the scene plays while you hold the weapon; a level reached with another weapon in hand gets its scene the next time you hold it).
- The pause menu's Weapons page shows each weapon's level (V1 to V8) and its progress to the next one.
- By default the first game goes up to V5 and Challenge Mode up to V8 (the level cap setting "All 8" opens V6 to V8 in the first game). By default the vendors still sell the Mega weapons; the setting "Mega and Ultra by level" makes V6 Mega and V8 Ultra in Challenge Mode.
- Settings (launcher: Mods tab, Mod settings; defaults in brackets): XP rate (x1), Level cap (V5 in the first game, V8 in Challenge Mode; or all 8), Mega weapons (keep the vendors; or Mega and Ultra by level in Challenge Mode), Level-up scene (every level; only when the weapon changes; off), Level-up panel (on), Enemy rebalance (Off / Standard / Hard; Standard), Weapon power from levels (on) and Level badges (on); under Advanced: Start every weapon at, Weapon damage. Presets: Default, Just the XP, Hard.

The mod's own README is in its folder.

## Arsenal Mastery 2016

Arsenal Mastery 2016 is a second script mod that comes with the game (our own mod, MIT licence; folder `mods/arsenal-mastery-2016`). It is **off** until you switch it on, the same way as Arsenal Mastery, and works on the PAL and the USA disc (Windows only).

- Upgrade paths on a hexagon grid like the 2016 game, with a unique grid shape for every weapon and special "?" cells with a power each (72 powers in all).
- Enemies drop **Raritanium Shards**: every enemy at least one (setting "Shards per enemy (at least)"; 0 = by chance). You spend them on the grid: open Pause > Weapons and press the **Upgrade** button next to Equip (or the key U).
- It uses the game's own menu sounds, a sharp font and its own art.

The mod's own README is in its folder.

## Known issues

- **USA disc:** only the USA v2.00 disc (SCUS-97268) was tried; Setup refuses other USA versions. The USA disc has English only, so the PC menu words stay English there.
- **Achievements:** "Mutation Complete" (beat the Yeedil boss) is not in the list of 47 yet. A quick save (F5) made with v0.1.x counts for achievements only after you press F5 once.
- **Script mods** are Windows only: no mod loader ships for Linux. On the USA disc the OpenRAC mods Difficulty and New Game++ are refused for now (the log names the reason); Item Randomizer and Xbox Icons run on both discs. Arsenal Mastery 2016's 72 powers have been played through in short tests only.
- **Reticle aiming** steers the shots of the Lancer, Heavy Lancer and Pulse Rifle only (the other weapons show a ring on their own line of fire). **Fast travel** (Off by default) cuts only the wait at the end of a flight (3 to 4 seconds).
- **Game and Mods tabs** (Fast travel, script mods, texture packs) are only in the modern Options pages: with Menu style = Classic, switch to Modern to change them, or use the launcher.
- **Square HUD:** in some space flights the boxes keep the PS2 width while your ship flies close to them. With HUD scale above 100% the whole HUD can get a little smaller for single pictures when both sides have wide boxes. The sharp HUD it uses costs a little speed on slow PCs (the Steam Deck): set HUD shape to PS2 or HUD to Original. If a HUD box ever jumps sideways, HUD shape = PS2 avoids it.
- **Texture packs** use much video memory with big HD packs, and a pack's own gaps stay as they are (70 to 90% of the world textures match on the main planets).
- **Ultrawide:** the title menu and Galactic Map painting keep black bars left and right.
- **Linux is new and only tested under WSL** (Ubuntu with software Vulkan): real graphics drivers and desktops, controllers on Linux, the Linux update notice and the launcher's Linux version with this game are not tried on a real desktop (not on a Steam Deck either).
- **Speed profile (PGO):** on Windows, Setup builds the game guided by a recording of the game's hot code (`pgo\`), recorded on the code of this version, one per disc (`pgo\<disc serial>.profdata.gz`). The USA disc has its own profile, recorded the same way. `Setup.cmd -NoPgo` builds without it.
- **Updating from v0.1.x** generates the game code from your disc again once (some minutes, like a first install). If an update ever fails, download the new ZIP, unzip it over your game folder and run Setup again (saves and settings are kept).
- **Tools reuse** (Setup using the tools of another RAC-RS install) was tested with copies of an R&C2 install; with a real Ratchet & Clank 1 install it falls back to downloading if anything does not match.
- **Hitches.** The frame rate can dip for a moment right after arriving on a level and during big explosions. Some PCs also show a small stutter every half second that comes from other programs (hardware monitor or lighting tools), not from the game.
- **Explosions with Frame smoothing:** a black box can still show for a few pictures after an enemy ship explodes in the Gorn space flight and as a big explosion starts on Snivelak (the PS2 shows a bright flash there); the Gorn space flight can show faint flickering rectangles.
- **Textures:** in rare places an object (a crate, a robot) can show a garbled texture. If you see it, press Insert (see below) and tell us where.
- **Weapon ghost:** after switching weapons a faint copy of the earlier weapon can stay drawn near the hands or hip.
- **Mouse aiming in first person** (the L1 view) may not turn the view on some PCs.
- Snow and sand: only the listed ground is covered (other ground stays flat), and a game started from a save state shows the layer only after the next level load. Some fires and ice that stand in levels have no effect. The Bolt weapons (Heavy Lancer, Blitz Gun) and the Visibomb have no light.
- The 60 Hz mode is hidden (it does not work reliably yet).
- Map names in other languages still behave like the original.
- Some menu pictures may differ slightly from the original.
- Volumetric clouds (off by default) cost a lot of speed on some planets, and their look is not final.

## Reporting a problem

Open an issue on the project's GitHub page and attach what is in the game folder's `player` folder (everything stays on your PC; the game sends nothing anywhere):

- `player\log.txt` (the previous run is `player\log.prev.txt`), and `player\crash.log` if the game stopped.
- The **diagnostic record**: when you start the game with **Play.cmd** in the game folder (the desktop shortcut starts the game without it, so it writes no record), every session writes a small folder `player\diag\<date_time>\` with `system.txt` (your PC, graphics card, display and options), `perf.csv` (one line per second: frame rate, slowest frame, which part of the frame took the time), `spikes.txt` (every picture that took too long) and `marks.txt`. Zip the newest folder and attach it. The newest 10 sessions are kept, at most 500 MB. To switch the record off, delete the line `set "RAC_DIAG=1"` in `Play.cmd`.
- **Press Insert** at the moment something looks wrong or stutters: it writes a mark into the record and saves a picture (`mark_1.png`, ...). Then say roughly where you were.

## Legal

This is a fan project for preservation and education. It is **not affiliated with, endorsed by or sponsored by Sony Interactive Entertainment or Insomniac Games**. "Ratchet & Clank" is a trademark of Sony Interactive Entertainment LLC. All game content belongs to its owners.

NVIDIA, RTX and DLSS are trademarks and/or registered trademarks of NVIDIA Corporation in the U.S. and other countries. AMD, Radeon and FidelityFX are trademarks of Advanced Micro Devices, Inc. Windows and DirectX are trademarks of the Microsoft group of companies. This project is not affiliated with, endorsed by or sponsored by NVIDIA, AMD or Microsoft.

This package contains only original source code and tools. It contains no copyrighted game data.

## License

GPL-3.0-or-later, see [LICENSE](LICENSE). Credits for third-party work are in [NOTICE.md](NOTICE.md). The AMD and NVIDIA upscaler files are not in this package: Setup downloads them from the RAC-RS (Ratchet & Clank 1) v0.5.1 release (or copies them from another RAC-RS install on your PC), and their licence texts are in `third_party/licenses/`. The NVIDIA DLSS files are not under the GPL: they come under NVIDIA's own licence, and an additional permission under section 7 of the GPL allows RAC-RS to be shipped and run with them (see [NOTICE.md](NOTICE.md)).
