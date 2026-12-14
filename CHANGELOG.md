# Changelog

## v0.4.1

- A fix release for v0.4.0. Updating keeps your saves and settings.
- Fixed: very low FPS or slow motion after v0.4.0 on some CPUs. The new AVX2 character-animation code is now off by default, so `SKINFF_AVX2=0` is no longer needed. RAC-RS Launcher 0.1.13 has a Settings checkbox "AVX2 skinning (experimental)" to turn it back on; leave it off unless you have tested it, it can cause extreme slowdown on some CPUs.
- Fixed: the effects RAC-RS 2 shares with RAC-RS (water, lava, steam and craters) get the same fixes as RAC-RS v0.7.1, for example craters next to a lava sea stay above the lava.
- Changed: quick save and quick load (F5 / F9) now share their code with RAC-RS; nothing changes in how they work.

## v0.4.0

- Adds support for Japanese discs, new upgrade animations and updated explosion and electrical effects.
- Upgrade animations now queue simultaneous gains. Look for new effects on Siberius and in the Joba arena. Performance varies by planet.
- Optional Arsenal Mastery now lets you switch between damage per level and node unlocks with shared XP. Enable only the unified version.

## v0.3.0 (2026-12-06)

Modern 2.0 menus, two Arsenal Mastery mods, an over-the-shoulder camera, snow and sand you can dig, a better mod loader and a round of fixes. Compared with v0.2.0, the last public version.

**Updating from v0.2.0:** the game code is generated from your disc again once (the generator changed: it translates the character skinning loop from your disc), so the first Setup / update takes some minutes, up to the length of a first install. Saves and options carry over. The two mods arrive switched off.

### New

- **Modern 2.0 menus** (the new default): every modern screen has a new look, with a steel frame, a header bar, a gold selection with a glow and navy panels with cut corners. It covers the title menu, Save and Load, the pause menu (Weapons, Gadgets, Items, Quick Select, Help, Achievements), the vendors, the in-level Map, Missions and Ship Shack (Slim Cognito) pages, the Ship Shack, the Galactic Map and the planet panel after it, Options and the Quit question, on the PAL and the USA disc, at 16:9, 16:10 and 21:9. Weapons and gadgets sit on hexagon plates with their ammo and experience bars, also on the Quick Select page. Button prompts show your rebound key or the pad you use.
- **Menu style:** Options > Game > Menu style has four values: **Modern 2.0**, **Modern 1.0** (the v0.2.0 look), **Original** (the game's own title, pause, shop, map and memory card screens as on the PlayStation 2, with the new Options panel for the PC settings) and **Classic** (the same, except that the title keeps the PS2's own screen-adjust page). `menugrid=cards` in `pc_options.txt` shows the weapons page as cards instead of a honeycomb.
- **Over-the-shoulder aim camera** (as in RAC-RS 1): Options > Camera > **Strafe aiming** is Raised, Shoulder or Off. Shoulder puts the camera beside Ratchet's shoulder while you aim, feels for walls on both sides, and slides back behind him when you let go. Reticle aiming works in it.
- **Snow and sand** (also in RAC-RS 1): on the snow of Grelbin and Siberius and on the sand planets (Barlow, Tabora and others) the ground has a real layer. Snow is knee-deep on Ratchet (about 30 cm) and uses the ground's own texture. Walking ploughs a soft trench the width of his body, footprints stay in its floor, enemies leave tracks, and fire melts the snow (also the Lava Gun's stream and the small fires your explosives leave on the ground); the Shield Charger's bubble ploughs a wide path; Ratchet's feet stay visible in his trench; trenches and melted spots fill back in slowly. On sand the tracks are shallower. Options > Graphics > **Snow & sand**: Off, Low, Medium, High (default High; Off is the PS2 look; the Graphics presets set it).
- **Craters:** an explosion on that snow or sand, and on dirt (Oozla's mud, Barlow, Todano, Tabora's brown ground and more), digs a bowl with a rim (three sizes; in snow an uneven pit down through the layer) that wears the ground's own texture, stays about a minute and settles back slowly (up to 16 at a time; several stay at once, and a bomb in a crater makes it deeper). Blasts throw up clumps, a powder or dust cloud and fine grains, coloured like the ground. Footprints show on a crater's wall.
- **Craters are real ground:** Ratchet and the enemies step down into a crater (Options > Game > **Craters**, On by default). With it Off the crater is only a picture and the game runs exactly as before.
- **Surface detail (bump mapping, rac-rs2#10, also in RAC-RS 1):** walls, floors and rocks get a fine grain and a relief made from their own textures, so flat surfaces look less painted-on. Options > Graphics > **Surface detail**: Off, Detail, Detail + Bump (default Detail + Bump; Off is the PS2 look). The Graphics presets set it (Low Off, Medium Detail, High and up Detail + Bump). The row is greyed out while Lighting is Classic.
- **Arsenal Mastery** (a script mod made for this game, off by default; switch it on in the launcher's Mods tab or in Options > Mods; PAL and USA): every weapon and the OmniWrench has 8 levels, V1 to V8, grown from the game's own weapon experience. A level raises damage only. At V3 the weapon becomes the game's own evolved weapon; each level-up plays the game's own upgrade scene and a damage panel in the game's font counts the damage up; Pause > Weapons shows each weapon's level and its progress to the next. Defaults, all changeable: V5 is the cap in the first game and V8 in Challenge Mode, the vendors keep selling Mega weapons, enemy rebalance Standard, a scene at every level, XP rate x1.
- **Arsenal Mastery 2016** (a second mod, off by default; same switches; PAL and USA): upgrade paths on a hexagon grid like the 2016 game. Every weapon has its own grid shape and special "?" cells with a power each (72 powers). Spend the **Raritanium Shards** that enemies drop (every enemy drops at least one; the setting "Shards per enemy (at least)" at 0 = by chance), from Pause > Weapons with the new **Upgrade** button next to Equip (or the key U). It uses the game's own menu sounds, a sharp font and its own art. Its setting **Enemies x1 / x2 / x4** adds copies of the enemies, made by the game's own enemy code: they fight, can be killed, drop Shards and give weapon experience; bosses, scripted fights, waves, spawners, the Maktar arena fighters and enemies tied to other objects stay single (x1, the default, is the game as it is).
- **A better mod loader:** the loader that runs script mods (the same one as RAC-RS 1 now) speaks the current OpenRAC mod interface (1.42), so mods made for OpenRAC load. Xbox Icons and Item Randomizer run on both discs; Difficulty and New Game++ run on the PAL disc. A mod that needs a hook we do not offer is refused, and Options > Mods says why. For mod makers: script mods can hook the game's own functions (weapon upgrade and its scene, damage, item and weapon words, the pause pages, menu sounds), read the keyboard and mouse, show PNG pictures, draw sharp text and keep their own saved data in your player folder; the loader (OmniLoader 0.2.2, host ABI 1.8) can copy a live enemy, warns once per refused function and hooks functions the game moves between levels.
- **Clouds fitted to each planet:** with Clouds on, the volumetric clouds use a look made for each planet's own sky. The launcher key `cloudlook` turns it back to one look.
- **World shadows (as in RAC-RS 1):** with Options > Graphics > Lighting on Enhanced and Dynamic shadows on, crates, objects and big buildings cast sun shadows on every planet with a sky. Walls that face away from the sun are not darkened twice, and a roof above you casts none, so rooms and corridors keep their light. The launcher has the finer keys (`worldshadows` objects / painted / all / off, `worldshadowsize`, `worldshadowrise`, `worldshadowface`, `worldshadowroof`).
- **Fire bursts from explosions of enemies, crates and ships** (Fire Medium / High), not only for your own weapons, and your explosives leave small fires on the ground (as in RAC-RS 1). `fireblasts=weapons` puts the old rule back.
- **Todano facility music:** the "Megacorp Armory Interior" track is on the disc but the game never asked for it. It plays inside the weapons facility now; `todano_music=retail` turns it off.
- **Launcher 0.1.10** has the rows for all of this and the Mods tab for both bundled mods.

### Improved

- **Speed:** the character skinning fast path of RAC-RS 1 now also runs in this game, PAL and USA (on a Dobbo test the game thread needed 21 % less processor time per step), and the speed profile (PGO) recorded on an earlier build of this version was carried over to the final code (not recorded again): measured with that earlier build on the developer's PC (Ryzen 9 7900, RTX 5070 Ti) at 1600x900 with default options and no frame cap, v0.3.0 draws as many pictures per second as v0.2.0 within 1 % (Todano 451 -> 447, Dobbo 513 -> 516, Maktar Resort 690 -> 687), and its slowest 1 % of pictures stay within 3 %.
- **Movies:** PAL movies are as wide as on the PlayStation 2 (they were drawn a little too narrow); USA movies are exactly 4:3. Movie sound follows the Sound Effects bar.
- **Title fade and View game:** the dark shade left of the title and the menu pages is smooth (160 steps, were 32 bands). "View game" in the pause menu is sharp.
- **Controller in the menus:** L1 / R1 walk the pause tabs, Circle backs out of the item pages, Options shows controller buttons when you use a pad, and the Achievements list moves with the stick and shows your newest unlocks first.
- **Reticle ring on every aiming weapon:** with Reticle aiming on, the weapons that keep the game's own aim (Blitz Gun, Seeker Gun and the others) show a ring on their own line of fire, a few metres ahead; the Lancer family keeps the centre ring.
- **Moving scenery** (such as the trucks on Siberius) follows Frame smoothing and its lighting turns with it, on every planet, and the sky's reflection follows it.
- **Snow:** Siberius' ice plates and low snow banks stay uncovered by the snow layer.
- **Less work per frame:** an unchanged pause or Options page is not rebuilt, and the sharp HUD is handed over without a copy.
- **Shop and pages:** moving the mouse fast down the vendor list jumps to the row with one sound; the Classic vendor's jump to a row is one frame faster; the key hints under the side panel of the vendor, Galactic Map and Ship Shack pages no longer sit on its border; button pictures in the 2.0 pages show your own rebound key or controller button.
- **Grelbin snow:** 11 snow ground textures were missing from the snow layer's list; all are in, so the snow no longer stops along their edges.
- **Mods page:** texture pack rows, both mods and the loader's messages are in Options > Mods.

### Fixed

Problems of v0.2.0 that are fixed.

- **The last Aranos flight (second visit) ran at a tenth of the speed** after a cold start (rac-rs2#19): the sound driver's random table is filled from your disc now.
- **USA disc: crash on the first trip to Maktar** (rac-rs2#23).
- **Movies squeezed sideways** (rac-rs2#24); **the title fade drawn as lines, the blurred View game and the controller in the menus** (rac-rs2#22).
- **Black squares for a split second with explosions** (Gorn, Snivelak): the explosion flash brightens the picture under it as on the PS2 now.
- **Todano facility music** never played: see New.
- **OpenRAC mods got wrong game addresses** during a trip and after Quit Game; with Difficulty on, a USA New Game went black on level 7.
- **Ammo and experience bars** of the weapons sit inside their hexagons; the vendor header and footer are right; the Modern 2.0 Help page fits at 21:9; on the title's save-slot page the planet picture no longer runs under the Select / Back hints.
- **Craters and the game's own ground:** a crater is dropped, not left wrong, when the game reloads the ground (after a death or a load).
- **A save that Windows refuses for a moment** (antivirus, a full disk, the file open elsewhere) is tried again after 2, 4, 8 and 16 s, then every 30 s and once more when you quit; a quick load (F9) while a save waits loads that newest save.

### Known issues

- **USA disc:** the OpenRAC mods Difficulty and New Game++ are refused there for now (the log names the reason: their level-load hook could crash a level load); the PAL disc runs them.
- **Linux:** no mod loader ships for Linux, so script mods are Windows only (as in v0.2.0). Real desktops, the Linux update notice and the Linux controller reader are tried only partly.
- Arsenal Mastery 2016's 72 powers have only been played through in short tests.
- Reticle aiming steers the shots of the Lancer, Heavy Lancer and Pulse Rifle only; every other aiming weapon shows its ring where its own shot goes.
- World shadows (Enhanced lighting): on Damosel the big pipes overhead throw long stripes across the plaza (`worldshadowsize=8` hides them).
- Explosions: the pale disc of the flash on Gorn and the white flash on Snivelak are not drawn as on the PS2 (the black squares are gone); the enemy-death burst is a fire burst of small sparks, not one big fireball.
- Ratchet can shake on round pipes (rac-rs2#22); we could not reproduce it. The Joba arena's HUD missing at 3440x1440 in New Game+ (rac-rs2#26) could not be reproduced in 3 tries; please tell us if it comes back after restarting the game.
- Snow, sand and dirt: only the listed ground is covered; other ground stays flat. A crater more than about 64 m away can float slightly above the far, simpler ground. A game started from a save state shows no snow or sand layer until the next level load.
- Fast travel only cuts the wait at the end of a flight; it is Off by default.
- On an ultrawide window (21:9) the title menu and Galactic Map painting keep black bars left and right.
- A hitch about every half second on some PCs comes from other programs (hardware monitor or lighting tools), not from the game.
- Texture packs: a big HD pack uses much video memory; a pack's own gaps stay as they are.
- Other known issues of v0.2.0 that this list does not change still apply.

## v0.2.0 (2026-11-29)

The big update after v0.1: the USA disc, achievements, texture packs, a square HUD, reticle aiming, script mods, smoother frame times and fixes for the problems players reported on GitHub and YouTube. Compared with v0.1.1, the last public version.

**Updating from v0.1.x:** the game code is generated from your disc again once (the generator files changed), so the first Setup / update takes some minutes, like a first install. Saves and options carry over. Quick saves (F5) made with v0.1.x have no "own game" mark: press F5 once in v0.2.0 to make them count for achievements (see Known issues).

### New

- **USA disc:** Ratchet & Clank: Going Commando, USA v2.00 (SCUS-97268), is now supported next to the PAL / Europe disc (SCES-51607). Setup tells the two discs apart by the size of the image and proves it by its SHA-1 checksum. The USA game has the modern PC menus as on PAL (title menu, memory card boxes, Save and Load pages, the pause menu pages, Options, vendors, Ship Shack and the Quit question), Quit Game back to the title menu, reticle aiming and the PC options. Movies play at the USA's 29.97 pictures per second, with their subtitles timed to them. In our tests all 26 levels started and played on the USA disc, at the same speed as on PAL. The USA disc has English only, so the PC menu words stay English there.
- **Switching discs:** one install can change discs: run Setup again and pick the other disc's image. Setup then removes the game code it generated from the old disc and generates it again from the new one (some minutes, like a first install), so the code of the two discs never mixes. Switching leaves your memory card as it is.
- **Script mods on the USA disc:** mods are told "ntsc" there, the same word Ratchet & Clank 1 mods use, so a mod must list "ntsc" in its `games` to load on the USA disc; a mod that lists only "pal" is not loaded there.
- **Speed profile per disc:** Setup builds with the speed profile (PGO) made for the disc you pick. PAL and USA each have their own profile, recorded on this version's code.
- **Achievements:** 47 of them (skill points, platinum bolts, bolts, planets, weapons, armor, ship parts, the museum and more) with their own icons, pop-ups, and a list. Open the list in the pause menu on the ACHIEVEMENTS tab (mouse click, the arrow keys, F6, or Select / M). They are stored in your player folder and only count in your own game (Continue, Load, New Game, an F9 quick load of your own quick save); they are off in Debug mode and in a game started from a savestate, and the list says why. "Mutation Complete" (beat the Yeedil boss) is not in yet.
- **Texture packs** (asked for in rac-rs2#9): PCSX2 replacement texture packs for Ratchet & Clank: Going Commando are officially supported. Put a pack's folder in the `mods` folder (or add it on the launcher's Mods page) and switch it on in Options > Mods: one row for "Texture packs" and one row per pack. A change shows from the next planet. Packs made for the USA disc work on the PAL disc too. Tested with the "SCUS-97268 RC2 v.8" HD pack on every level; a big HD pack needs about 100 to 350 MB of video memory per planet.
- **Square HUD** (asked on YouTube: "the HUD looks stretched"): the boxes at the top of the screen (health bar, bolts, weapon box) and at the bottom (arena counters, the space flights' radar and counters) no longer look stretched sideways on a widescreen window. They are drawn with square pixels, also on 16:10 windows and the Steam Deck, with HUD position Corners and with HUD scale. New row Options > Display > HUD > "HUD shape": Square (default) or PS2 (the old stretched look). It uses the sharp HUD (on small windows it switches the sharp HUD on by itself); the row is greyed out where it does nothing (HUD Original, a 4:3 picture).
- **Reticle aiming** (asked for in rac-rs2#2): hold the aim button (right mouse button or R2) with Camera = Smooth or Static and Strafe aiming = Raised: a circle shows at the middle of the screen and the shots fly through it, also at things above you. Works for the Lancer, Heavy Lancer and Pulse Rifle, also after a trip to another planet. New row Options > Camera > "Reticle aiming" (On by default; greyed out where it cannot work).
- **Script mods:** the mod loader of RAC-RS (Ratchet & Clank 1) now works in this game: script mods in the same format load from the `mods` folder, with an API to read Ratchet's position, facing, state and health, list the objects of the level, ask whether a line hits the level, convert a world point to the screen, read and write bolts, and draw text. Mods cannot hook the game's own functions yet. Nothing is preinstalled.
- **Options:** two new tabs in PC Options, Game and Mods. The Graphics presets (Low / Medium / High) now set every Graphics row, also Clouds: High puts every effect on its highest level, Medium switches Lighting to Enhanced. Rows that have no effect in the current setup are greyed out and keep their value.
- **Fast travel** (Options > PC Options > Game, Off by default): skips the wait of 3 to 4 seconds at the end of a flight to another planet.
- **Title menu:** the galaxy painting of the Galactic Map is behind the modern title menu, its Options and the Quit question (v0.1 had a plain dark background there, rac-rs#111).
- **Launcher:** the RAC-RS Launcher 0.1.9 or newer knows the USA disc (for this game from version 0.2.0 on), opens the Mods tab (texture packs) and the Achievements tab for this game, and has rows for HUD shape and Reticle aiming.

### Improved

- **Smoother frame times (1% lows):** the game now draws with a small pool of helper threads, as Ratchet & Clank 1 does (v0.1 started 24 of them and let the drawing thread sleep while they worked), and some per-picture work of the sharp HUD and of freeing memory moved off the drawing thread. Measured on a replay of one Aranos session at 2560x1440 on the developer's PC: pictures that took longer than 20 ms went from 241 (v0.1.0) to 58, and the slowest 1% of pictures from about 96 to about 118 per second with the helper threads; moving the HUD and memory work off the drawing thread then raised it from about 101 to about 111 (run-to-run noise about 15%).
- **Faster overall:** measured on the developer's PC (Ryzen 9 7900, RTX 5070 Ti) at 1600x900 with default options and no frame cap, v0.2.0 draws +28 to +32 % pictures per second compared with v0.1.1 (Todano 297 -> 381, Dobbo 344 -> 448, Maktar Resort 438 -> 580), and its slowest 1 % of pictures change by +6 to +40 %.
- **Options list:** the rows of the modern Options list that opened an old PS2 page only to switch one setting now show their value and switch in place, on both discs. Title menu: Vibration, 16:9, Language (PAL: English, French, German, Spanish, Italian; the menus change language at once); Adjust screen (PAL) and Progressive Scan (USA) open the PC Display tab instead (they only did PS2 TV things). Pause menu: Help Desk is now two rows, "HelpDesk: Text" and "HelpDesk: Voice", and Controls two rows, "Vibration" and "Quick Select Pause". On the USA disc the Subtitles row switches in place too. Menu style = Classic keeps the PS2 pages.
- **Moving scenery** works on every planet: some level scenery is moved by the game while it runs (the Siberius trucks, see Fixed; the crane in the first Aranos fight room; fans in the background). It now moves as on the PlayStation 2 and follows Frame smoothing.
- When generating the game code fails, Setup prints the last lines of the failing step's error log, so a report shows why (rac-rs-launcher#4; the cause on that PC is still unknown).

### Fixed

- **The mouse camera stopped working on Maktar and other planets** (rac-rs2#4), and **movies and cutscenes froze or stayed black** (the Dobbo core terminal video, the Maktar Nebula arena, Galactic Map movies: rac-rs2#8, rac-rs2#12, rac-rs#128, rac-rs#129, also found in pull request rac-rs2#14). Cause: the list of the game's functions in the v0.1 package was too short, so on most planets about 8,000 functions ran in a slow fallback and the camera and movie hooks never attached. The list covers the whole game now (this is why updating generates the code again).
- **Mouse camera input delay** (rac-rs2#17; a fix attempt, waiting for the reporter): with Camera = Static or Smooth, the picture showed a mouse turn late: measured on the v0.1.1 code, the first movement about 50 ms and the full turn about 90 ms after the game had turned the camera. Cause: the picture is drawn one game step behind, and frame smoothing eases into it. As in RAC-RS (Ratchet & Clank 1), the camera you see is now turned at once by the mouse movement the picture does not hold yet, and it stops at the floors and walls the game's own camera test finds. Measured: the full turn shows about 20 ms after the game step. Only the drawn camera changes; the game itself is untouched. The first mouse flick of a session still shows its first picture without the early turn.
- **Linux: "ALSA is missing" at "Build Game"** (rac-rs2#11, rac-rs#124, rac-rs-launcher#6): the real cause was a limit of 1024 open files on some systems (Arch, Fedora, SteamOS). Setup raises the limit before the build.
- **Setup could stop with "rec/ already has sh_ crates"** when it had to generate the game code again, as at this update (found in pull request rac-rs2#14): the cleanup before generating now also removes this game's shared crates.
- **Controller not working on Linux** (rac-rs2#6, rac-rs2#13; the same fix was proposed in pull request rac-rs2#15): this game never switched on the Linux controller reader of Ratchet & Clank 1; it does now. Not yet tried with a controller on a real Linux PC.
- **"Can't mix DLSS upscaling with FSR frame generation"** (rac-rs2#5): before the graphics card had been tested, a fresh install offered DLSS frame generation (which an RTX 3060 cannot do) and hid FSR frame generation. The choices now follow the card's name until the test has run; NVIDIA's workstation cards (RTX A2000 to A6000, RTX 2000 to 5000 Ada) are judged correctly too.
- **Trucks invisible on Siberius** (rac-rs2#7): the trucks are level scenery that the game moves while it runs; they are drawn and they move now.
- **Ultrawide windows** (rac-rs2#3): with Menu style = Classic the pause menu dimmed only the middle block and left the strips beside it bright; it dims the whole window. Not every part of that report could be reproduced; please send a screenshot and your Display options if something else looks wrong.
- **Explosions drawn as solid round balls:** the see-through, glowing explosion shells (Mini-Nuke, Bomb Glove, the domes in the Todano rocket platform fight) were drawn solid, with hard edges and a blotchy texture. The game gives each object its own see-through amount and a glow flag; the port now uses both, so the shells look as on the PS2.
- **Flash boxes around explosions with Frame smoothing:** the white flash of Tesla Claw blasts on Tabora and Notak showed as a box with the darker world around it (on Notak also dark bolt-shaped holes); the whole picture flashes now, as on the PS2. The same for the white flash after an enemy ship explodes in the Gorn space flight. Some black boxes stay (see Known issues).
- **Fur over Ratchet's visor:** with Fur on (it needs Lighting = Enhanced, for example the High preset), the fur of his face covered the green see-through helmet visor in close-ups. The visor shows as on the PS2 now; the rest of the fur is unchanged.
- **Giant Clank fight:** a tall building stood in front of the boss. The game hides some pieces of level scenery while it runs, and the port drew them anyway; it now hides them as the game does, on every planet.
- **F10 split view** (Debug mode): it drew only the divider line. Now, as in RAC-RS (Ratchet & Clank 1), the left part is the Classic picture and the right part your settings, with CLASSIC and ENHANCED labels.
- **Ship Shack:** at 1920x1080 and larger the ship's window in the middle was empty; the ship shows now. The "buy this upgrade?" box no longer covers and darkens the ship: it sits under the ship's window.
- **Quit Game** in the pause menu's Options (back to the title menu) no longer ends in a black screen after the logos (a known issue of v0.1.1), also after an F9 quick load.
- **Grass on metal and sand** (Vegetation option): Tabora's dunes and Damosel's green metal floor no longer grow grass; real grass, also Barlow's dirt-grass, stays.

### Known issues

- USA disc: only the USA v2.00 disc (SCUS-97268) was tried; Setup's check refuses other USA versions. A script mod that reads memory addresses by itself (not through the mod API) reads the PAL places on the USA disc.
- Fast travel only cuts the wait at the end of a flight (3 to 4 seconds); it does not skip the flight. Off by default.
- The Game and Mods tabs (Fast travel, script mods, texture packs) are only in the modern Options pages: with Menu style = Classic, switch to Modern to change them, or use the launcher.
- Reticle aiming covers the Lancer, Heavy Lancer and Pulse Rifle only; the other weapons shoot as in the original and show no circle.
- Script mods cannot hook the game's own functions, and the list of enemies is not available to them yet. On Linux they do not load yet (the loader file is not installed there).
- Achievements: "Mutation Complete" is missing. A quick save made with v0.1.x counts for achievements only after you press F5 once in v0.2.0 (the list says so until then).
- Square HUD: in some space flights the boxes keep the PS2 width while your ship flies close to them. With HUD scale above 100% the whole HUD can get a little smaller for single pictures when both sides have wide boxes. The sharp HUD it uses costs a little speed on slow PCs (for example the Steam Deck): set HUD shape to PS2 or HUD to Original to go back to the old HUD. If a HUD box ever jumps sideways, HUD shape = PS2 avoids it.
- Texture packs: a big HD pack uses much video memory; the pack's own gaps stay as they are (70 to 90% of the world textures match on the main planets). A pack is a gentle upscale, so it looks close to the original from a normal distance.
- On an ultrawide window the title menu and Galactic Map painting keep black bars left and right.
- Linux was only tested under WSL; real desktops and the Linux update notice are not tried.
- Also from v0.1: with Frame smoothing on, a black box can still show for a few pictures after an enemy ship explodes in the Gorn space flight and as a big explosion starts on Snivelak (the PS2 shows a bright flash there), and the Gorn space flight can show faint flickering rectangles.
- Still possible from v0.1: small hitches right after arriving on a level and in big explosions, a small stutter every half second on some PCs that comes from other programs (hardware monitor or lighting tools), a faint copy of the earlier weapon after switching weapons, first-person mouse aiming that may not work on some PCs, rare garbled textures. Press Insert at that moment and tell us where (see "Reporting a problem" in the README).
- Snow and sand footprints are not in; some level fires and ice have no effect; the Bolt weapons and the Visibomb have no light. The 60 Hz mode is hidden. Volumetric clouds (off by default) cost a lot of speed on some planets.

## v0.1.1 (2026-11-14)

A hotfix for one bug that stopped new players at the title menu.

- Fixed: **New Game and Load did nothing on the title menu** when there was no Ratchet & Clank 2 save file yet, which is every new install. The game was asking "Would you like to create a Ratchet and Clank 2 save file?", but the modern menu did not show the question and did not pass the answer on, so the menu looked frozen. It was not tied to AMD or to handhelds. The modern title menu now shows the game's memory-card messages as a box of its own, with the game's own text: the "create a save file?" question, "Creating Save Game File", "Continue anyway?", "Please insert a Memory Card ... that contains game data" and the failure messages. Answer with the gamepad button the box shows, the matching key (G = Circle, T = Triangle, Space = Cross), a click on a button, a right click or Esc for No / Back, Enter for the first button.
- If you switched "Menu style" to Classic to get past the title menu, you can switch back to Modern.
- Known (also in v0.1.0, seen in automated runs): "Quit Game" in the pause menu's Options (back to the title menu) may end in a black screen after the logos; "Quit to Desktop" works.

Everything else is the same as v0.1.0, including the speed profile. Saves and options carry over.

## v0.1.0 (2026-11-14)

First public release of RAC-RS 2: an unofficial PC port of **Ratchet & Clank 2 / Going Commando** (PlayStation 2, 2003), built on your PC from your own PAL / Europe disc (SCES-51607). No game data is included. v0.1 is an early release: the goal is a game you can play from start to end without visual glitches.

### Graphics (Options > Graphics; most need Lighting: Enhanced)

- New: ambient occlusion, global illumination, sun shadows and sun rays, each with levels.
- New: water with reflections and moving waves; volumetric fog that follows the place you are in; volumetric clouds on the sky planets (off by default).
- New: fire and smoke; explosion fire for the Gravity Bomb, Mini-Nuke, Bomb Glove, Minirocket Tube, Seeker Gun and the Hoverbomb and Tetrabomb mines; light from flying rockets; heat shimmer above lava.
- New: fur on Ratchet (not on his armor plates), shiny metal (Off / Low / Medium / High, with a reflections slider), draw distance, vegetation (Off / Moderate / Lush), the stars in the ship flights, Culling On / Off.
- New: smooth texture detail, Brightness and Contrast, Graphics Preset (Low / Medium / High).

### Screen and speed

- New: Resolution, window or fullscreen, aspect ratio (4:3 to 32:9, the picture fills ultrawide windows), render scale, frame limit, frame smoothing.
- New: AMD FSR and NVIDIA DLSS upscalers and Frame Generation (Graphics > Resolution; Windows).
- New: Vulkan or DirectX 12 renderer (after a restart); works with ReShade.
- New: sharp HUD, HUD corner layout and HUD size.
- Faster: smaller hitches in busy scenes and while objects change shape; explosions cost less time.

### Menus

- New: modern Options, Load, Save, vendor (with Buy all ammo), Weapons, Gadgets, Items, Quick Select, Help, Sound, Galactic Map (with a picture of each planet) and Ship Shack, all with the mouse. Menu style: Classic brings back the original screens; the mouse works on most of them too.
- New: the language is remembered; movie subtitles switch; Skip intro; Start skips cutscenes.

### Keyboard, mouse and controller

- New: full keyboard and mouse play: mouse look (also in first person and ship fights), strafe aiming Raised or Steady, Quick Select by mouse, mouse wheel directions as buttons.
- New: Controls page to rebind keys, mouse buttons and controller buttons, and a stick dead zone setting. Prompts in the game name your bound key, or show PlayStation / letter / Switch button pictures.
- New: mouse up/down and left/right invert on their own.
- New: controllers (XInput, DualShock 4, DualSense), also plugged in while the game runs.
- New: modern camera (Static and Smooth), camera speed and mouse speed.

### Other

- New: F5 quick save and F9 quick load; debug mode (level warp, free camera, ammo, god mode, bolts).
- New: a message and a line in `player\crash.log` if the game cannot start or stops.
- New: a diagnostic record for bug reports: `Play.cmd` writes one small folder per session to `player\diag\` (PC, options, one line per second, every long frame); press Insert to mark a moment and save a picture.
- New: Linux (x86-64) setup (`setup.sh`), tested under WSL only.
- New: Setup reuses the tools (Rust, Python, assembler, upscaler files) of another RAC-RS install on the same PC instead of downloading them again; `Setup.cmd -ToolchainFrom "<folder>"` points it at one.
- New: automatic update check. On Windows an update window can appear before the game starts (Update now / Not now); on Linux a notice points to the Launcher. It only downloads a small version file from this project's GitHub page.
- New: the RAC-RS Launcher (version 0.1.7 or newer) installs, starts, sets up and updates this game; Setup can install it with a tick-box.

### Known limitations

- PAL / Europe disc only. The USA disc, 60 Hz mode, achievements and the mod loader come later.
- The speed profile (PGO) that Setup builds with on Windows was recorded shortly before the last fixes of this version; the code changed since then gets no benefit from it yet.
- Linux was only tested under WSL; the Linux update notice and the launcher's Linux version with this game are not tried on a real desktop.
- The update check and the update itself were tested with a local test version only, not yet with a real later release.
- In the launcher, Resolution, the Graphics Preset and the key bindings are not on this game's Settings page (set them in the game's own menu), and the Mods and Achievements tabs are greyed out.
- Snow and sand footprints, some level fires and ice, and the light of the Bolt weapons and the Visibomb are not in yet.
- Small hitches right after arriving on a level and during big explosions; a faint copy of the earlier weapon after switching weapons; first-person mouse aiming may not work on some PCs; rare garbled textures. See the README.
- At Dobbo, water flicker is possible at the landing pad with an upscaler on.
- Volumetric clouds cost speed on some planets and their look is not final.
