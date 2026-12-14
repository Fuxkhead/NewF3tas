# New Vitas

vibecoded

New F3ta is an open-source, clean-room port of **Fallout: TTW** for **PlayStation Vita** built using new vitas as a base. It uses NVForever's game simulation and format readers with a Vita engine and renderer written in Rust. The Windows cooker prepares game data from your own PC installation.

[Downloads](#downloads) · [Install and play](#install-and-play) · [Update from v0.3.0](#update-from-v030) · [Mods](#mods) · [Import a PC save](#import-a-pc-save) · [Troubleshooting](#troubleshooting)

## What's new in v0.4.0

- **Smoother exterior streaming.** A ring of low-detail cells keeps simplified buildings, rocks, and walls visible across a wider area. These meshes bridge distant scenery and fully loaded cells, so large objects appear less abruptly as you travel through the Mojave.
- **V.A.T.S.** Use the D-pad to select body parts by their position on screen and L/R to switch targets. The revised highlight shows more of the target's model, and the AP bar previews the cost of the next attack. Melee and thrown explosives target the whole body, and qualifying finishing kills can use camera paths from the PC game.
- **Combat and animation.** NPCs use weapon-specific aim and holster animations, can aim down sights, and react to crippling hits. Holstering can end hostilities when the encounter allows it. Ammo effects apply in combat, and several first-person gloves and armor layers now fit correctly.
- **World and performance.** NPC decisions can run on a worker while the main thread streams and draws the world. Interior textures upload over multiple frames, and the port can free exterior scenery when graphics memory runs low. This release also restores more animated scenery and improves distant terrain, interior lighting, and fog.
- **Pip-Boy and controls.** The Data tab includes Challenges, the HUD displays an animated XP meter, and the Pip-Boy shows the sleeve of the equipped outfit. Hold **SELECT** and move the right stick to orbit the player in third person.
- **Windows cooker.** Use `--plan` to preview which steps need to run and why. More cook steps reuse eligible output, and texture replacements can be installed as individual layers.

The port includes the story DLCs, companions, lockpicking, hacking, Caravan, radio, and trophies. It targets **30 FPS at 960×544**. Heavy fights and complex areas can still cause frame drops.

## Downloads

For **v0.4.0**, get both files from the same release.

| File | Use |
| --- | --- |
| [newvitas-v0.4.0.vpk](https://github.com/elpepi21/NVForever/releases/download/v0.4.0/newvitas-v0.4.0.vpk) | Install on the Vita with VitaShell. |
| [nvvcooker.v0.4.0.zip](https://github.com/elpepi21/NVForever/releases/download/v0.4.0/nvvcooker.v0.4.0.zip) | Extract on Windows to prepare the data and import PC saves. |

[v0.4.0 release notes](https://github.com/elpepi21/NVForever/releases/tag/v0.4.0) · [All releases](https://github.com/elpepi21/NVForever/releases)

## What you need

- A **Windows PC** with your own copy of *Fallout: New Vegas* from Steam, GOG, or the Epic Games Store. The cooker detects installed official DLC.
- **About 14 GiB free on the PC** for cooking and temporary files. A finished base cook with DLC is roughly **7.5–9 GB**. Leave room on the Vita for saves and updates.
- A **homebrew-enabled PS Vita** with VitaShell and **Enable Unsafe Homebrew** enabled in HENkaku Settings. Install `libshacccg.suprx` for vitaGL, for example with ShaRKBR33D. New Vitas checks `ur0:data/` and `ur0:data/external/` for the module. DMR and CapUnlocker are recommended for extra RAM and access to the fourth CPU core.

## Install and play

### 1. Cook the base game on Windows

1. Extract the **entire cooker ZIP** to a writable folder outside your Fallout installation. Keep the executables and the `schemas` folder together.
2. Double-click `nvv-cooker.exe`. If it finds mods and offers a choice, select the **base game** for your first cook.
3. Wait for verification. The cooker creates a `cooked` folder next to the executable. If the cook stops, run the same command again to resume.

If detection fails, open PowerShell in the extracted cooker folder and pass your game path. Use `--out` to place the cook on another drive.

```powershell
.\nvv-cooker.exe --game "C:\Games\Fallout New Vegas"
```

### 2. Generate the low-detail exterior cells

After the base cook finishes, run this command from the extracted cooker folder. If you set a custom output folder, replace `.\cooked` with its path.

```powershell
.\nvv-texpak.exe --mid ".\cooked"
```

This creates `cooked/mid/`. Include it in the transfer to enable the smoother exterior transitions. If the cooker already copied the base game, repeat the USB transfer to send the new files.

### 3. Copy the data with VitaShell

In VitaShell, set **SELECT button** to **USB** and choose the USB device that contains your `ux0:` storage. Connect the Vita to the PC and press **SELECT**. After generating the exterior cells, run the cooker again and accept the transfer prompt. It reuses the verified cook and transfers updated files.

To select the USB drive explicitly, replace `E:` with the drive letter shown in File Explorer. If you cooked to a custom folder, include the same `--out` argument when transferring.

```powershell
.\nvv-cooker.exe --card E:
```

For a manual USB or FTP transfer, copy the contents of the generated `cooked` folder, including `mid`, to `ux0:data/newvitas/cooked/`. Leave out the PC-only `_work` folder. The snapshot should end up at the following path.

```text
ux0:data/newvitas/cooked/game.snap
```

### 4. Install the VPK

Install `newvitas-v0.4.0.vpk` in VitaShell and launch **New Vitas** from the home screen. Start a new game and confirm you can speak to Doc Mitchell and find NPCs outside in Goodsprings before trying mods or imported saves.

## Update from v0.3.0

1. Extract the v0.4.0 cooker and point it at the **existing `cooked` folder on your PC**. If you extract the new cooker elsewhere, use `--out` with that folder's path. Keep its `_work` folder on the PC so the cooker can reuse eligible steps.
2. Run the cook and wait for verification. Then [generate the low-detail exterior cells](#2-generate-the-low-detail-exterior-cells) from your updated cook.
3. Transfer the updated data through the cooker or VitaShell. Refresh any mod profiles you plan to use with this release.
4. Install `newvitas-v0.4.0.vpk` with VitaShell.

Use `--plan` to preview the rebuild without writing files. Then run the same command without `--plan` to apply it.

```powershell
.\nvv-cooker.exe --out "D:\NewVitas\cooked" --plan
```

The cooker preserves timestamps on unchanged files so the USB transfer can skip them. A fresh output folder requires a full cook. Your base-game saves are in `ux0:data/newvitas/saves/`, and mod profiles keep their own save slots.

## Mods

Cook and transfer the base game before adding mods. Use **texture layers** for texture replacements and **mod profiles** for plugins that change game records or add content.

### Texture layers

Point the cooker at the mod folder that contains `textures` or `Data\textures`, or pass the mod's `.bsa` file. Extract ZIP and 7z downloads first. If your base cook is in a custom location, add `--out` with the path to its `cooked` folder.

```powershell
.\nvv-cooker.exe --layer "C:\Mods\My Texture Mod" --name "My Texture Mod"
```

Add `--plan` to see which textures the layer can replace. The finished layer goes next to `cooked`, in `layers\My Texture Mod`. Use the cooker to transfer it over VitaShell USB, or copy the folder to `ux0:data/newvitas/layers/`.

On the Vita, open **MODS**. Press **Cross** to toggle a layer and **L/R** to change its priority. The higher layer wins when layers replace the same texture. Leave the menu to restart with your changes.

Layers can also sit on top of a mod profile. When launched from Mod Organizer 2 with no extra plugins enabled, the cooker can combine the profile's eligible texture replacements into a single layer. Layer support currently covers replacements for textures already used by the cook.

### Mod profiles

| Mod setup | How to cook the profile |
| --- | --- |
| Mod Organizer 2 | Add `nvv-cooker.exe` under **Executables** and run it from MO2. For profiles with enabled plugins, the cooker uses the active profile's name and plugin list. Pass `--profile MyMods` to choose another name. |
| Vortex or manual installation | Double-click the cooker and select the detected plugins you want to use. |
| PowerShell | Pass the profile name and plugins directly. |

```powershell
.\nvv-cooker.exe --profile MyMods --mods "FirstMod.esm,SecondMod.esp"
```

The output is `profiles\MyMods\cooked` next to the cooker. Use the cooker to transfer it, or copy it to `ux0:data/newvitas/profiles/MyMods/cooked/` and omit `_work`. Select the profile under **MODS** on the Vita. Each profile keeps its saves in `profiles/<name>/saves/`. Use `--profile MyMods --plan` with your usual cooker arguments to preview future updates to that profile.

Start with plugins that add or change locations, NPCs, items, weapons, or quests. Script-extender compatibility depends on the functions NVForever implements. PC menu and HUD replacements, MCM, DLL plugins, and ENB are unsupported. Large asset packs can exceed the Vita's memory budget.

## Import a PC save

For your first import, use a PC save made with the base game and the same official DLC you cooked. Copy the `.fos` file and its matching `.nvse` co-save, if present, to `ux0:data/newvitas/import/`. Choose **IMPORT** from the Vita's main menu.

You can also convert the save on your PC. Run this command from the cooker folder and substitute your save path.

```powershell
.\nvv-fosimport.exe "C:\Path\To\Your Save.fos" ".\cooked"
```

Copy the generated slot folder from `saves` on the PC to `ux0:data/newvitas/saves/`. Keep your original PC save. If you import a modded save, check the conversion report for omitted records. If NPCs only offer "Goodbye" in an older imported slot, re-import the original `.fos` with the updated cooked data.

## Controls

| Control | Action |
| --- | --- |
| Circle | Open the Pip-Boy. Hold to toggle its light. |
| D-pad Up | Open the eight-slot quick-select wheel. Assign items with **START** in the Pip-Boy. |
| D-pad Left / Down | Swap ammo types / toggle sneak. |
| L | Aim with guns or block in melee. |
| Triangle | Jump or drop the selected item in the Pip-Boy. |
| Rear touchpad | Tap to enter V.A.T.S. |
| D-pad / L and R in V.A.T.S. | Select a body part / switch targets. |

Menus support the front touchscreen. In the world, hold your finger on a loose object or ragdoll to grab it. Gyro aiming is adjustable in Settings. Supported DualShock setups have a separate layout and optional vibration.

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| The cooker cannot find the game | Use `--game` and check that the executables and `schemas` came from the same cooker ZIP. |
| Cooking stops or verification fails | Run the same command again to resume. Use `--list` to check step names and `--from <step>` to rebuild from a failing step onward. |
| Exterior scenery still pops in abruptly | Check for `ux0:data/newvitas/cooked/mid/`. If it is missing, generate it with `nvv-texpak.exe --mid` and transfer the result. |
| The PC cannot see the Vita | Check VitaShell's USB mode and selected storage. Use the correct drive letter with `--card`, or transfer manually over FTP. |
| Goodsprings is empty or a new game fails | Check that the VPK and cooked data are from the same release and that `game.snap` is directly inside `ux0:data/newvitas/cooked/`. If a mod profile was active, test a new game with the base installation. |
| Translated text is garbled | If automatic detection fails, try `--code-page 1251` for Russian or `--code-page 936` for Simplified Chinese. |

For a Vita bug, attach `ux0:data/newvitas/log.txt` and include the version, the area where it happened, and any active profile or layers. For cooker or transfer issues, attach `cook-log.txt` from the PC output folder. Keep game files, cooked data, and personal saves out of public reports.

## Source and credits

- **NVForever** by LootJunkieAzza and contributors supplies format readers, the game simulation, AI, and scripting. [NVForever](https://github.com/LootJunkieAzza/NVForever)
- **VitaSDK** and **vitaGL** provide the Vita toolchain and graphics backend. [VitaSDK](https://vitasdk.org/) · [vitaGL](https://github.com/Rinnegatamante/vitaGL)

<details>
<summary>Build from source</summary>

Clone the source branch with its NVForever submodule.

```powershell
git clone --recurse-submodules --branch newvitas-source https://github.com/elpepi21/NVForever.git NewVitas
```

For the Windows cooker, install Rust and set `NVV_FFMPEG_DIST` to the extracted FFmpeg distribution used by the packaging script. Run `powershell -File package-cooker.ps1` from the `newvitas` folder.

For the Vita VPK, run `bash ./newvitas/build-vpk.sh` from the repository root in WSL. The build uses Python 3.11+, nightly Rust with `rust-src`, `cargo-vita`, and a hard-float VitaSDK. See `vita-env.sh` for the SDK path. The VPK is written to `newvitas/out/newvitas.vpk`.

</details>

New Vitas is licensed under GPL-3.0-or-later. It is an independent project that requires game data from your own PC copy of *Fallout: New Vegas*. [Source](https://github.com/elpepi21/NVForever/tree/newvitas-source) · [License](https://github.com/elpepi21/NVForever/blob/newvitas-source/LICENSE)
