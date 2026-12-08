# Arsenal Mastery

Ratchet & Clank 3 style weapon levels for Ratchet & Clank 2 (Going Commando). Every weapon, and the OmniWrench, grows through eight levels, V1 to V8. A level raises the weapon's DAMAGE and nothing else: no extra projectiles, no perks, no new effects. V3 is the game's own upgrade (Lancer -> Heavy Lancer, Gravity Bomb -> Mini-Nuke, ...), so every weapon stays worth using and no weapon is swapped for a worse one. It works on the PAL disc (SCES-51607) and the USA disc (SCUS-97268). It needs a game with the rac-rs OmniLoader extension: on another loader the mod logs one line and does nothing.

## XP and levels
- The levels come from the weapon XP the game already gives and saves itself, so there is no extra save file: a new game starts at zero, a save you load keeps its levels, and switching the mod off and on again loses nothing.
- XP needed per level (before the XP rate). V3 is always the game's own upgrade point:

| Weapon | V2 | V3 | V4 | V5 | V6 | V7 | V8 |
|---|---|---|---|---|---|---|---|
| Lancer | 3,600 | 8,960 | 24,000 | 54,000 | 143,600 | 220,400 | 310,000 |
| Gravity Bomb | 2,600 | 6,400 | 21,400 | 51,400 | 185,800 | 301,000 | 435,400 |
| Pulse Rifle | 1,900 | 4,800 | 19,800 | 49,800 | 99,100 | 141,300 | 190,600 |
| Chopper | 5,100 | 12,800 | 27,800 | 57,800 | 113,800 | 161,800 | 217,800 |
| Shield Charger | 5,800 | 14,400 | 29,400 | 59,400 | 126,600 | 184,200 | 251,400 |
| Blitz Gun | 9,600 | 24,000 | 48,000 | 72,000 | 150,400 | 217,600 | 296,000 |
| Miniturret Glove | 9,600 | 24,000 | 48,000 | 72,000 | 139,200 | 196,800 | 264,000 |
| Sheepinator | 11,500 | 28,800 | 57,600 | 86,400 | 142,400 | 190,400 | 246,400 |
| Spiderbot Glove | 12,800 | 32,000 | 64,000 | 96,000 | 185,600 | 262,400 | 352,000 |
| Seeker Gun | 13,400 | 33,600 | 67,200 | 100,800 | 219,500 | 321,300 | 440,000 |
| Synthenoid | 15,400 | 38,400 | 76,800 | 115,200 | 160,000 | 198,400 | 243,200 |
| Lava Gun | 17,900 | 44,800 | 84,800 | 124,800 | 164,800 | 199,100 | 239,100 |
| Bouncer | 21,800 | 54,400 | 94,400 | 134,400 | 175,600 | 210,900 | 252,000 |
| Plasma Coil | 25,000 | 67,200 | 107,200 | 147,200 | 200,500 | 246,200 | 299,600 |
| Hoverbomb Gun | 25,000 | 112,000 | 168,000 | 224,000 | 280,000 | 328,000 | 384,000 |
| Minirocket Tube | 25,000 | 128,000 | 192,000 | 256,000 | 300,800 | 339,200 | 384,000 |
| Clank Zapper | 25,000 | 80,000 | 120,000 | 160,000 | 188,000 | 212,000 | 240,000 |
| Bomb Glove, Visibomb Gun, Decoy Glove, Tesla Claw, Walloper | 2,400 | 6,000 | 21,000 | 51,000 | 107,000 | 155,000 | 211,000 |
| Zodiac, RYNO II | 8,000 | 20,000 | 40,000 | 65,000 | 121,000 | 169,000 | 225,000 |
| OmniWrench | 1,200 | 3,000 | 6,000 | 12,000 | 20,000 | 30,000 | 45,000 |

- How the table was made: the levels up to Todano were set from a whole recorded playthrough, so a favourite weapon reaches about V5 there in the first game. The planets after Todano are estimated from the game's own XP rates, not measured. Tell us if a weapon levels much too fast or too slow late in the game.

## Level-ups
- Every level-up plays the game's own weapon upgrade scene (the blue lightning around Ratchet), at the next calm moment while the weapon is in your hand. V3 ends with the game's own upgrade to the evolved weapon, as in the original game.
- After the scene a panel shows the weapon, its new level and its damage bonus counting up (for example "Lancer V2, Damage x1.00 -> x1.25").
- The pause menu's Weapons page shows each weapon's level (V1 to V8) and a bar of the XP inside that level.

## Damage
- Weapons that evolve: V2 x1.25 on the base weapon; V3 is the evolved weapon with its own damage again; then V4 x1.25, V5 x1.55, V6 x1.9, V7 x2.35, V8 x3 on the evolved weapon.
- The wrench and weapons without an evolved form: V2 x1.25, V3 x1.5, V4 x1.8, V5 x2.15, V6 x2.6, V7 x3.1, V8 x3.75.
- Lava Gun and Hoverbomb Gun: their evolved forms (Meteor Gun, Tetrabomb Gun) have the same damage as the base weapon in the game, so their V3 and later levels get x1.25 more, and no level-up makes a weapon weaker.
- The bonus is in the weapon's own damage value (the game copies it into every hit before the enemy's health goes down), so a levelled weapon really hits harder: the extra damage can make the killing blow, and the game's own death, bolts and XP follow as usual.

## What changed in 0.2.1
- Known limit, now written down: if the mod stops in the middle of a level (a script error, or the mod switched off in Options > Mods while you play), the weapons keep their levelled damage in that level until you travel to another planet or load a save. The game itself is not harmed; the next level load puts the game's own values back.

## What changed in 0.2.0
- Damage goes into the weapon's own damage value before the hit lands (0.1.0 took the extra off the enemy's health after the hit, so it could never make the killing blow and only acted on enemies near Ratchet).
- The level-up scene starts only when the game itself would start one (the game's own "weapon in hand" test), not by a guess from Ratchet's movement state.
- Loading a save is told to the mod by the game (needs a RAC-RS 2 newer than v0.2.1; on v0.2.1 and older the mod still guesses a quick load from the bolts and Ratchet's position).
- Faster: the game tells the mod where the level's item table is, so the mod no longer searches memory for it after every level load (older versions still search).
- Arsenal Mastery and Arsenal Mastery 2016 cannot be switched on together.

## Challenge Mode
- By default the first playthrough stops at V5 and Challenge Mode goes on to V6, V7 and V8.
- Mega weapons are bought from the vendors as in the game. The weapon keeps its XP and its level when you buy the Mega version (the game would set the XP back to zero), and a Mega weapon turns Ultra at V8.

## Enemy rebalance
Enemies take a bit less damage the further you are in the game, to match your levelled weapons: Off, Standard (up to 20 % less damage on Yeedil) or Hard (up to 38 % less). In Challenge Mode enemies take another 20 % less.

## Settings (launcher: Mods tab, Mod settings)
| Setting | Default | What it does |
|---|---|---|
| XP rate | x1.0 | How fast weapons level (x0.5 to x3; x2 = every XP gain counts twice). The extra XP goes into the game's own weapon XP, so it is saved with your game. |
| Level cap | V5, V8 in Challenge Mode | "All 8 in the first game": V4 to V8 need less XP, so a much-used weapon reaches V8 before the end of the first game. |
| Mega weapons | Keep vendors | "Mega and Ultra by level": in Challenge Mode V6 turns the weapon Mega and V8 Ultra (the vendors still sell Mega). |
| Level-up scene | Every level | "Only when the weapon changes" (V3, Mega, Ultra) or "Off" (the weapon then changes at once). |
| Level-up panel | On | The panel after each level-up. |
| Enemy rebalance | Standard | Off / Standard / Hard (see above). |
| Weapon power from levels | On | Off = levels and upgrades only: the weapons deal their own damage (Enemy rebalance and Weapon damage still apply). |
| Level badges | On | The levels and bars on the pause Weapons page. |

Advanced (under "Advanced" in the launcher's Mod settings):
- **Start every weapon at** (default Off): a sandbox option. Every weapon you own is at least this level; the XP itself is not changed.
- **Weapon damage** (default x1.0, x0.25 to x4): multiplies the damage of your weapons and the wrench, on top of the levels and the rebalance.

Presets: **Default**, **Just the XP** (levels, scenes and upgrades, but no extra damage and no rebalance) and **Hard** (Hard rebalance).

## Install
The mod ships with RAC-RS 2 (Windows and Linux) and is off until you switch it on in the launcher's Mods tab (or in the game: Options > Mods). To stop using it, switch it off: your weapons keep the XP and the forms they have, and the game goes on with its own upgrade rules. The mod stores nothing outside the game's own save data. A quick save (F9) made with the mod on keeps the mod's upgrade marks and the levelled weapon damage in that level: load it with the mod on, or travel to another planet once, before you play on with the mod off. Arsenal Mastery 2016 changes the same things, so only one of the two can be on.

## Licence
MIT, see LICENSE. A fan-made mod; it contains no files from the game and needs your own copy of the game.
