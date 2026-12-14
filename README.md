# NewF3tas

**Fallout 3 and Fallout: New Vegas through Tale of Two Wastelands, on the PlayStation Vita.**

NewF3tas is a fork of [New Vitas](https://github.com/elpepi21/NVForever/tree/newvitas-source) by **elpepi21**, the open-source, clean-room *Fallout: New Vegas* port for the PS Vita built on [NVForever](https://github.com/LootJunkieAzza/NVForever). It is tuned for **Tale of Two Wastelands (TTW)**: it boots straight into the TTW profile, and it carries fixes so the Capital Wasteland's quests, maps, radio and world work as they do in the original Fallout 3.

It ships **no game content**. You cook the data on your own PC from your own copies of the games.

> **Only want Fallout 3?** [Fallout3vitas](https://github.com/Fuxkhead/Fallout3vitas) is a separate build of this project that plays the Capital Wasteland alone, without the Mojave. It is cooked through TTW the same way, but leaves New Vegas's worlds, people and gear out, so it is smaller on the card.

## What you need

| | |
|---|---|
| **Games (PC)** | *Fallout 3 GOTY* and *Fallout: New Vegas Ultimate*, with every add-on of both (Steam or GOG) |
| **Mod** | [Tale of Two Wastelands](https://taleoftwowastelands.com), installed with its own installer |
| **PC** | Windows 10/11, about 30 GB free for TTW's files, plus about 14 GB while cooking |
| **Vita** | HENkaku/Enso with *Enable Unsafe Homebrew* on, and `ur0:data/libshacccg.suprx`. The `DMR.skprx` and `CapUnlocker.skprx` kernel plugins are strongly recommended |

## Quick start (prebuilt release)

1. Download `NewF3tas.vpk` and `NewF3tas-cooker.zip` from the [Releases](https://github.com/Fuxkhead/NewF3tas/releases) page.
2. Install TTW on the PC, then put its files together with New Vegas for the cooker (see [BUILDING.md, part 3](BUILDING.md#3-get-ttws-files-ready-for-the-cooker-pc)).
3. Unzip the cooker, run `cook-ttw.bat` and give it that folder.
4. Copy `profiles\TTW\cooked` (without `_work`) to the Vita as `ux0:data/newf3tas/profiles/TTW/cooked`.
5. Install `NewF3tas.vpk` with VitaShell and launch **NewF3tas**.

To build the VPK and the cooker yourself from this source, follow **[BUILDING.md](BUILDING.md)**.

Saves, settings and `log.txt` live in `ux0:data/newf3tas/`. Never share cooked folders: they are made from your own copy of the games.

## Reporting bugs

Open an issue with `ux0:data/newf3tas/log.txt` and any `.psp2dmp` crash dump from `ux0:data/`. Screenshots help. Never attach game files or cooked data.

## Credits and licence

- **elpepi21**: New Vitas, the Vita engine, renderer and cooker this fork is built on.
- **Fuxkhead**: NewF3tas, Fallout3vitas and their Tale of Two Wastelands fixes.
- **[NVForever](https://github.com/LootJunkieAzza/NVForever)** (`LootJunkieAzza` and contributors): the clean-room format parsers and game simulation.
- **[VitaSDK](https://vitasdk.org/)** and **[vitaGL](https://github.com/Rinnegatamante/vitaGL)** (`Rinnegatamante`).
- **The Tale of Two Wastelands team**: TTW itself. Get it only from their site.

Licensed under **GPL-3.0-or-later**; see [LICENSE](LICENSE) and [nvforever/LEGAL.md](nvforever/LEGAL.md). The original New Vitas readme is kept in [newvitas/docs/new-vitas-readme.md](newvitas/docs/new-vitas-readme.md).

NewF3tas is not affiliated with or endorsed by Bethesda Softworks, ZeniMax Media, Microsoft, Obsidian Entertainment, Sony Interactive Entertainment or the TTW team.
