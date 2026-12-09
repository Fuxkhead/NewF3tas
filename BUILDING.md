# Building NewF3tas

This builds the two things a player needs, then cooks Tale of Two Wastelands and puts it on the Vita:

| Part | Built on | Gives |
|---|---|---|
| 1. The cooker | Windows (PowerShell) | `newvitas\dist\NewF3tas-cooker.zip` |
| 2. The Vita app | WSL Ubuntu on the same PC | `newvitas/out/NewF3tas.vpk` |
| 3. TTW's files for the cooker | Windows | one folder with New Vegas + TTW |
| 4. The cook | Windows | `profiles\TTW\cooked` |
| 5. The Vita | VitaShell | the game, ready to play |

If you only want to play, take the prebuilt files from Releases and start at part 3.

---

## 0. Get the source

Install [Git for Windows](https://git-scm.com/download/win), then in a Command Prompt:

```
cd /d C:\dev
```
```
git clone --recurse-submodules --branch ttw https://github.com/Fuxkhead/NVforeverTTW.git NewF3tas
```

The `nvforever` folder is a submodule (the engine side, branch `ttw-engine`). If it came down empty:

```
cd /d C:\dev\NewF3tas
```
```
git submodule update --init --recursive
```

---

## 1. Build the cooker (Windows)

Needs [Rust](https://rustup.rs) (the MSVC toolchain, with *Desktop development with C++* from the Visual Studio Build Tools installer) and [Python 3.11+](https://www.python.org/downloads/).

```
cd /d C:\dev\NewF3tas\newvitas
```
```
powershell -ExecutionPolicy Bypass -File package-cooker.ps1
```

You get:

- `newvitas\dist\newf3tas-cooker\` — the cooker folder (`nvv-cooker.exe`, the tools, `cook-ttw.bat`, `README.txt`)
- `newvitas\dist\NewF3tas-cooker.zip` — the same, zipped for a release

The tools are linked statically, so they run on PCs without the Visual C++ runtime.

---

## 2. Build the VPK (WSL Ubuntu)

### One-time setup

In PowerShell (as admin), if you don't have WSL yet:

```
wsl --install -d Ubuntu
```

Then inside Ubuntu:

```bash
sudo apt update && sudo apt install -y build-essential git cmake python3 curl
```
```bash
curl https://sh.rustup.rs -sSf | sh -s -- -y
```
```bash
source ~/.cargo/env
```
```bash
rustup toolchain install nightly --component rust-src
```
```bash
cargo +nightly install cargo-vita
```

Install the **hard-float VitaSDK** (with vitaGL) following [vitasdk.org](https://vitasdk.org/), into `~/vitasdk-hf`. If you put it somewhere else, set `VITASDK` to that folder before building; `vita-env.sh` uses `~/vitasdk-hf` only when `VITASDK` is not set.

### Build

```bash
cd /mnt/c/dev/NewF3tas
```
```bash
CARGO_BUILD_JOBS=2 bash ./newvitas/build-vpk.sh
```

`CARGO_BUILD_JOBS=2` keeps WSL from running out of memory during the full-LTO link; raise it if your PC has plenty of RAM. The output:

- `newvitas/out/NewF3tas.vpk` — install this on the Vita
- `newvitas/out/newvitas.unstripped.elf` — keep it to read crash dumps (`arm-vita-eabi-addr2line`)

Trophies are optional: set `NVV_ACHIEVEMENT_CATALOG` to the `achievements.json` a cook writes, and the build packs them.

---

## 3. Get TTW's files ready for the cooker (PC)

The cooker reads **one** folder holding both New Vegas and the TTW files. TTW normally lives in a Mod Organizer 2 mod folder, so its files have to be brought next to New Vegas's for the cooker.

1. **Install both games** with all their add-ons: *Fallout 3 GOTY* and *Fallout: New Vegas Ultimate*. Start each game's launcher once so it sets up its settings, then close it.
2. **Install TTW** with the installer from [taleoftwowastelands.com](https://taleoftwowastelands.com), following their install guide. It builds TTW into an output folder (for MO2, a mod folder such as `...\MO2\mods\Tale of Two Wastelands`).
3. **Make a cook folder.** Copy your whole New Vegas folder to a new place, for example:

   ```
   robocopy "C:\Program Files (x86)\Steam\steamapps\common\Fallout New Vegas" C:\Games\FNV-TTW /E
   ```

   (GOG: `C:\GOG Games\Fallout New Vegas`.) Working on a copy keeps your real game and MO2 setup untouched.
4. **Copy the TTW output into the copy's Data folder:**

   ```
   robocopy "C:\path\to\TTW output folder" C:\Games\FNV-TTW\Data /E
   ```

   Afterwards `C:\Games\FNV-TTW\Data` must hold, next to `FalloutNV.esm` and the New Vegas add-ons:

   - `Fallout3.esm`, `Anchorage.esm`, `ThePitt.esm`, `BrokenSteel.esm`, `PointLookout.esm`, `Zeta.esm`
   - `TaleOfTwoWastelands.esm` (and `YUPTTW.esm`, if your TTW version has it)
   - every `.bsa` the TTW installer made (`Fallout3 - Meshes.bsa`, `TaleOfTwoWastelands - Main.bsa`, …)

The copy takes about 30 GB. Delete it once the cook is done; the cooker only reads it.

---

## 4. Cook TTW (PC)

Unzip `NewF3tas-cooker.zip` to a folder **outside** the game folders (for example `C:\NewF3tas-cooker`), on a drive with ~14 GB free, then:

```
cd /d C:\NewF3tas-cooker
```
```
cook-ttw.bat C:\Games\FNV-TTW
```

(Or double-click `cook-ttw.bat` and paste the folder when it asks.) The batch file checks the folder, adds `YUPTTW.esm` only when it is there, and cooks the **TTW** profile into `C:\NewF3tas-cooker\profiles\TTW\cooked`.

It takes hours. If it stops, run it again: it resumes from the step it was on. To redo one step after an update:

```
cook-ttw.bat C:\Games\FNV-TTW --only radio
```

(`nvv-cooker.exe --list` shows the step names.)

---

## 5. Put it on the Vita

1. In VitaShell press **SELECT** and connect USB; `ux0:` shows up as a drive (say `D:`).
2. Copy the cook to the card, skipping the work files:

   ```
   robocopy C:\NewF3tas-cooker\profiles\TTW\cooked D:\data\newf3tas\profiles\TTW\cooked /E /XD _work
   ```

   Run the same line again after a re-cook; robocopy only copies what changed.
3. Copy `NewF3tas.vpk` to the card, install it from VitaShell, and launch **NewF3tas**. With the TTW cook on the card, it boots straight into Tale of Two Wastelands. (The plain New Vegas cook is not needed.)
4. Always eject safely in VitaShell before unplugging.

If the LiveArea still shows old pictures after an update, delete the bubble and install the VPK again; saves and the cook stay on the card.

---

## For the maintainer

### Publishing a release

After parts 1 and 2, with the [GitHub CLI](https://cli.github.com/) signed in:

```
cd /d C:\dev\NewF3tas
```
```
gh release create v0.1.0 newvitas\out\NewF3tas.vpk newvitas\dist\NewF3tas-cooker.zip --title "NewF3tas v0.1.0" --notes "TTW build. See BUILDING.md."
```

(Or on GitHub: **Releases → Draft a new release**, then drag both files in.)

### Taking in elpepi21's New Vitas updates

Always merge on a test branch first, build, and play a bit before it touches `ttw`:

```
git fetch upstream
```
```
git checkout -b try-upstream ttw
```
```
git merge upstream/newvitas-source
```

Do the same in `nvforever` with `ttw-engine` and `upstream/newvitas-engine`. When it builds and plays right, merge `try-upstream` into `ttw` and push. If it breaks something, delete the branch: `ttw` is untouched.
