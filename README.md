# New Vitas

vibecoded

New Vitas is an open-source, clean-room port of **Fallout: New Vegas** for **PlayStation Vita**. It uses NVForever’s game simulation and format readers with a Vita engine and renderer written in Rust. The Windows cooker prepares the data from your own PC copy of the game.

## Downloads

For v0.3.0 you need `newvitasv0.3.0b.vpk` for the Vita and `nvvcooker.v0.3.0.zip` for Windows. Start with the base-game cook, then add mod profiles or import a PC save once the game runs. [New Vitas v0.3.0](https://github.com/elpepi21/NVForever/releases/tag/v0.3.0)

**Upgrading from an older version?** The v0.3.0 cooker requires a one-time full recook. See [Update an existing installation](#update-an-existing-installation).

## What you need

- **Windows PC** with *Fallout: New Vegas* installed through Steam, GOG, or the Epic Games Store. The cooker detects installed official DLC.
- **About 14 GiB of free space on the PC** for cooking and temporary files. A finished base cook with DLC is roughly 7.5–9 GB. Leave room on the Vita for saves and updates.
- **A homebrew-enabled PS Vita** with VitaShell, **Enable Unsafe Homebrew** enabled in HENkaku Settings, and `ur0:data/libshacccg.suprx` installed for vitaGL. DMR and CapUnlocker are recommended for the full port.

## Install and play

### 1. Cook the base game on Windows

1. Extract the **entire** cooker ZIP to a writable folder outside your Fallout installation. Keep `nvv-cooker.exe`, the other executables, and the `schemas` folder together.
2. Double-click `nvv-cooker.exe`. If it detects mods and offers a choice, select the **base game** for the first cook.
3. Wait for the final verification. The result is a folder named `cooked` next to the cooker. If cooking stops, run the same command again to resume.

If automatic detection fails, open PowerShell in the cooker folder and provide your game path.

```powershell
.\nvv-cooker.exe --game "C:\Games\Fallout New Vegas"
```

Use `--out` to cook on another PC drive. The bundled FFmpeg prepares the opening cinematic from your PC copy when the game’s video is available.

### 2. Copy the data with VitaShell

In VitaShell, set **SELECT button** to **USB** and choose the **USB device** that contains your `ux0:` storage. Connect the Vita to your PC and press **SELECT**. Run the cooker from File Explorer and accept the transfer prompt after verification. If you've already cooked the data, run the cooker again with the Vita connected.

You can also specify the drive from PowerShell. Replace `E:` with the Vita drive letter shown in File Explorer.

```powershell
.\nvv-cooker.exe --card E:
```

For a manual transfer over USB or FTP, copy the `cooked` folder into `ux0:data/newvitas/` and leave out `_work`. The game snapshot should be directly inside that folder.

```text
ux0:data/newvitas/cooked/game.snap
```

### 3. Install the VPK

Install the New Vitas VPK in VitaShell and launch it from the Vita home screen. Start a new game to confirm you can speak to Doc Mitchell and find NPCs outside in Goodsprings before trying mods or imported saves.

## Update an existing installation

1. Extract the v0.3.0 cooker and run it against your existing PC output folder. Use `--out` if that folder is elsewhere. Let the full cook finish and verify.
2. Transfer the updated `cooked` data to `ux0:data/newvitas/cooked/`. Rebuild and transfer any mod profiles you plan to use with this release.
3. Install `newvitasv0.3.0b.vpk` with VitaShell.

Your base-game saves are stored separately in `ux0:data/newvitas/saves/`. Mod profiles keep their own saves. After this full recook, the cooker can skip unaffected steps in future updates. Files with identical contents keep their timestamps so USB transfer can skip them.

## Mod profiles

Cook and transfer the base game first. Each profile has its own cooked data and save slots. The cooker can reuse eligible work on PC and share matching files with the base installation on the Vita.

| Mod setup | How to cook the profile |
| --- | --- |
| Mod Organizer 2 | Add `nvv-cooker.exe` under **Executables** and launch it from MO2. The cooker uses the active profile’s plugins and name. Add `--profile MyMods` to choose a different name. |
| Vortex or manual installation | Double-click the cooker. If it detects extra plugins in `Data`, choose all of them or select individual plugins by number. |
| PowerShell | Pass the profile name and plugin list directly. |

```powershell
.\nvv-cooker.exe --profile MyMods --mods "FirstMod.esm,SecondMod.esp"
```

The output is `profiles\MyMods\cooked` on PC. Use the cooker’s USB transfer to send it to `ux0:data/newvitas/profiles/MyMods/cooked`. Once the copy finishes, open **MODS** from the Vita’s main menu and select the profile.

Start with mods that add or change game data, such as locations, NPCs, items, quests, textures, or models. Mods that use script extenders depend on the functions NVForever implements. PC menu and HUD replacements, MCM, DLL plugins, and ENB are unsupported. Large texture packs can exceed the Vita’s memory budget.

## Import a PC save

Start with a PC save made with the base game and the same official DLC you cooked. Put the `.fos` file and its matching `.nvse` co-save, if present, in `ux0:data/newvitas/import/`. Open **IMPORT** from the Vita’s main menu.

To convert on PC, open PowerShell in the cooker folder and replace the example save path.

```powershell
.\nvv-fosimport.exe "C:\Path\To\Your Save.fos" ".\cooked"
```

Copy the generated slot from `saves` on the PC to `ux0:data/newvitas/saves/`. If you try a modded save, check the conversion report for omitted items, quests, and other records. If NPCs only offered “Goodbye” in a previously imported save, re-import the original `.fos` with the v0.3.0 cooker data.

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| The cooker can’t find the game | Use `--game` with the game folder and keep the executables and schemas from the same cooker ZIP together. |
| Cooking stopped or the final check failed | Run the same command again to resume. Use `--list` for step names and `--from <step>` to rebuild from a failing step onward. |
| Windows can’t see the Vita | Check that VitaShell is in USB mode and sharing the correct storage. If Windows shows the drive, use `--card E:` with its actual letter. |
| Goodsprings is empty or a new game fails | Confirm that the VPK and cooked data are compatible, that the transfer finished, and that `game.snap` is inside `ux0:data/newvitas/cooked/`. If a mod profile was active, try a new game with the base installation. |
| Some characters are garbled | If language detection fails, try `--code-page 1251` for Russian or `--code-page 936` for Simplified Chinese. |

For cooker or transfer issues, attach `cook-log.txt` from the PC output folder. For in-game issues, attach `ux0:data/newvitas/log.txt` and mention the build and active mod profile. Keep game files, cooked data, and personal saves out of public reports.

## The Vita port

New Vitas includes quest and dialogue simulation, V.A.T.S., first- and third-person combat, companions, lockpicking, hacking, Caravan, radio, trophy support, and the story DLCs. The port targets **30 FPS at 960×544**, with performance varying by area and combat load.

| Control | Action |
| --- | --- |
| Circle | Open the Pip-Boy. Hold to toggle its light. |
| D-Pad Up | Open the eight-slot quick-select wheel. Assign items with **START** in the Pip-Boy. |
| D-Pad Left / Down | Swap ammo types / toggle sneak. |
| L | Aim with guns or block in melee. Gyro aim is adjustable in Settings. |
| Triangle | Jump in the world or drop the selected item in the Pip-Boy. |
| Rear touchpad | Tap to enter V.A.T.S. |

Menus support the front touchscreen. In the world, hold your finger on loose objects or ragdolls to grab them. New Vitas also supports a separate control layout and optional vibration on supported DualShock setups.

## Source and credits

- **NVForever** by LootJunkieAzza and contributors supplies the format readers, world and combat rules, AI, and script simulation. [NVForever](https://github.com/LootJunkieAzza/NVForever)
- **VitaSDK and vitaGL** provide the Vita toolchain and graphics backend. [VitaSDK](https://vitasdk.org/) · [vitaGL](https://github.com/Rinnegatamante/vitaGL)

<details>
<summary>Build from source</summary>

Clone the New Vitas source branch with its NVForever submodule.

```powershell
git clone --recurse-submodules --branch newvitas-source https://github.com/elpepi21/NVForever.git NewVitas
```

To build the Windows cooker, run `powershell -File package-cooker.ps1` from the `newvitas` folder with Rust installed. For the VPK, run `bash ./newvitas/build-vpk.sh` from the repository root in WSL with Python 3.11+, nightly Rust with `rust-src`, `cargo-vita`, and a hard-float VitaSDK.

</details>

New Vitas is licensed under GPL-3.0-or-later. It is an independent project that uses game data from your own PC installation. [New Vitas source](https://github.com/elpepi21/NVForever/tree/newvitas-source) · [License](https://github.com/elpepi21/NVForever/blob/newvitas-source/LICENSE) · [NVForever legal notes](https://github.com/elpepi21/NVForever/blob/main/LEGAL.md)
