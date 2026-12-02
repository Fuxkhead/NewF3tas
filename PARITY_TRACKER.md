# Parity tracker: NVForever against the retail game

A short checklist of where NVForever stands against Fallout: New Vegas, by pillar, written
for the New Vitas port (PS Vita, local branch `vita-probe`). It is a digest: the state of
each system, with its evidence, is [docs/status.md](docs/status.md) (each pull request
edits its row), and the open gameplay calls are [docs/owner-review.md](docs/owner-review.md).
Every line names the file or note it rests on. It states the project's own state, not facts
about the original game (those are tagged in the linked notes).

`[x]` built and checked · `[~]` partly built, or built on guessed values that await the
owner or an observer check · `[ ]` not built.

Audit of 2026-12-02 (branch `vita-probe` at 9b3bea50b plus this change): docs/status.md,
the ESM audit, the extender census, the function registry and the code were read; no
`todo!()` or `unimplemented!()` is left in `crates/` or `engine/` outside `engine/vendor/`.

## 1. Formats and loaders

- [x] ESM/ESP records, load order, rewrite byte for byte: 92 of 107 record types laid out,
  98.1 % of the masters' subrecords decode — [status §1](docs/status.md), [esm](docs/spec-notes/esm.md), `crates/fnv-esm`
- [~] ESM data the engine reads but does nothing with (rank L): light falloff exponent,
  REGN RDOT region objects (not in the schema), REFR XPWR, WRLD LOD water, weapon
  condition GMSTs, ~330 unnamed GMSTs — [esm-audit-2026-10-25 §4](docs/handoff/esm-audit-2026-10-25.md)
- [ ] DOOR Minimal Use flag: read (`fnv-sim forms.rs`), meaning undocumented, no behaviour — [packages §7](docs/spec-notes/packages.md)
- [x] BSA (read, write, precedence) — [bsa](docs/spec-notes/bsa.md), `crates/fnv-bsa`
- [x] NIF (160/160 block types round-trip), KF — [nif](docs/spec-notes/nif.md), `crates/fnv-nif`
- [x] DDS (BC1-5, BC7, DX10 header) — [dds](docs/spec-notes/dds.md), `crates/fnv-dds`
- [x] FaceGen EGM/EGT/TRI — `crates/fnv-actor/src/facegen.rs`, `tri.rs`, [lipsync](docs/spec-notes/lipsync.md)
- [x] LIP lip-sync files — `crates/fnv-voice/src/lip.rs`, [lipsync](docs/spec-notes/lipsync.md)
- [~] SpeedTree (.spt): built, awaiting owner — `crates/fnv-spt`
- [x] Bink films — [bink-films](docs/spec-notes/bink-films.md)
- [~] Original `.fos` saves: imported as read-only copies — `crates/fnv-game/src/fos_convert.rs`

## 2. Script VM, quests, dialogue, reputation

- [x] Script decode, decompile, interpreter, quests, conditions, every begin block — [status §5](docs/status.md), `crates/fnv-script`
- [~] Script compiler: 14,489 of 14,511 vanilla units byte-identical; the rest cannot come from their source — `fnv_script::compile`
- [x] Every function the shipped scripts and conditions use (400): no stub left; 6 deliberate no-ops — [script-stubs](docs/design/script-stubs.md), `tools/smoke/expected/script-stubs.toml`
- [x] Vanilla condition functions only mods use, batch of 2026-12-02: GetPCInFaction,
  GetPCIsClass, SameFactionAsPC, SameRaceAsPC, SameRace, IsActorEvil, GetIsPlayableRace,
  ChallengeLocked, GetWindSpeed, GetTalkedToPCParam; IsTorchOut a no-op; second batch:
  GetActorsInHigh, GetArmorRatingUpperBody, IsContinuingPackagePCNear; GetDialogueEmotionValue
  a no-op — `crates/fnv-game/src/functions/conditions_rest.rs`, [script-stubs §6](docs/design/script-stubs.md)
- [ ] Vanilla condition functions still unregistered, no rule to go by (they read 0 and are
  traced as unhandled in a mod's CTDA): GetAmountSoldStolen, GetGold, GetClothingValue,
  GetThreatRatio, GetWalkSpeed, IsKillerObject — [script-stubs §6](docs/design/script-stubs.md)
- [~] Vanilla functions with no number in the table (138, nearly all console and
  debugging commands; 51 answer by name from source and the console): the GECK's byte
  encoding is not observed, so compiled mod bytes cannot reach them — [player-source-commands](docs/spec-notes/player-source-commands.md), `functions/player_source.rs`
- [x] xNVSE core (609) and the plugin libraries: the extender census leaves 1 unbuilt
  (ppNVSE `EvaluateString`) — [xnvse-remaining](docs/handoff/xnvse-remaining.md), `cargo test -p fnv-game --test synthetic -- --ignored extender_census`
- [~] Dialogue: DIAL/INFO in full, selection rules, voices for 97.3 % of lines; awaiting owner — [dialogue](docs/design/dialogue.md)
- [~] Reputation: fame/infamy, thresholds, disguises (`crime.rs`); not built: the
  NCR/Legion/Freeside resets, reputation's effect on factions' behaviour — [reputation §4](docs/spec-notes/reputation.md)
- [~] Player progression and reputation source calls: native bytecode encoding not built — [status §5](docs/status.md)

## 3. Combat, V.A.T.S., stealth, companions, Hardcore, chems, crafting, mods, repair

- [x] Combat, player side (weapons, ammo, projectiles, crits, limbs, condition, jams, perks' entry points) — [combat-rules](docs/spec-notes/combat-rules.md)
- [~] V.A.T.S.: Classic and Dead Eye styles; not built: power attacks and mines in VATS
  mode, the original's hit chance formula (undocumented) — [vats-classic](docs/design/vats-classic.md), [vats-mode](docs/design/vats-mode.md)
- [x] Stealth and detection (sight, sound, light, alert states); awaiting owner — [detection](docs/design/detection.md)
- [~] Companions: following, wheel, teammate perks, Hardcore deaths
  (`tweaks.hardcore_essential_companions`); awaiting owner — [followers](docs/design/followers.md), [companion-wheel](docs/spec-notes/companion-wheel.md)
- [x] Hardcore needs, chems, addiction, radiation; awaiting owner — [aid-items](docs/spec-notes/aid-items.md)
- [~] Crafting: recipe menu from RCPE/RCCT; not built: the "Made at" category, crafting XP (unknown in the original) — [crafting §3](docs/spec-notes/crafting.md)
- [x] Weapon mods (menu, flags, models, saves) — [weapon-mods](docs/spec-notes/weapon-mods.md)
- [~] Repair: Pip-Boy repair and vendors' services; cost and skill cap fitted — [repair](docs/spec-notes/repair.md)
- [~] Combat AI; not built: NPCs yielding, staggers from a hit's damage (no formula sourced) — [combat-ai](docs/design/combat-ai.md), [combat-dialogue](docs/spec-notes/combat-dialogue.md)
- [~] Dismemberment; not built: pinned limbs (PROJ Pins Limbs) — [dismemberment](docs/spec-notes/dismemberment.md)

## 4. AI packages, NavMesh, crime, weather

- [x] AI packages (every type), selection rules, navmesh paths across spaces; awaiting owner — [packages](docs/spec-notes/packages.md), `crates/fnv-ai`, `crates/fnv-nav`
- [ ] Observe Combat's running away; DOOR Minimal Use — [esm-audit §3](docs/handoff/esm-audit-2026-10-25.md)
- [x] Crime and karma (ownership, theft, trespass, murder, witnesses, pickpocket) — [crime-karma](docs/spec-notes/crime-karma.md)
- [~] Weather: climate rolls, regions, transitions, precipitation, lightning; clouds'
  placement against the original's frames is the gap — [status §2](docs/status.md), [world](docs/spec-notes/world.md)

## 5. Physics, collision, world streaming

- [x] Havok shapes as rapier3d bodies, character controller, grab, drowning — [physics](docs/spec-notes/collision.md), `crates/fnv-phys`
- [x] Doors solid again only once no character overlaps their moving parts at rest
  (built 2026-12-02 from the owner's request; the original's way unchecked) — [doors §4](docs/spec-notes/doors.md), `fnv_phys::Queries::keyframed_character_overlaps`, `engine/nvf-play/src/phys.rs` `pose_doors`
- [x] World streaming 5×5, terrain, four LOD levels, interiors by portals — [status §2](docs/status.md), `crates/fnv-world`
- [~] Ragdolls: corpses, knockdowns, get-up; armour ragdoll templates serve only mods — [ragdoll](docs/spec-notes/ragdoll.md)
- [~] Projectiles: launch session traits from temporary bases not built — [status §4](docs/status.md)

## 6. Rendering and animation

- [x] Skinning, skeletons, FaceGen heads, worn armour — [actors](docs/spec-notes/actors.md), `engine/nvf-assets`
- [~] Animation: idles, locomotion, KF blending (`anim_blend.rs`), lip sync, IK feet; open:
  an NPC's draw/holster/level aim indices, asynchronous KF loading — [animation](docs/spec-notes/animation.md)
- [x] Materials, lights, shadows, decals, glass; awaiting owner — [status §2](docs/status.md)
- [~] Sky, clouds, sun, moon, stars — [world §6](docs/spec-notes/world.md)
- [~] Water: reflections, underwater fog; distortion, opacity, sun power unread — [esm-audit §4](docs/handoff/esm-audit-2026-10-25.md)
- [~] Particles and effect shaders; not built: GooStart/DisintegrateStart ragdoll changes,
  particle controllers beyond rate and on/off — [particles](docs/spec-notes/particles.md)
- [~] Image space and modifiers; the grass/tree/skin dimmers unused — [image-modifiers](docs/spec-notes/image-modifiers.md)

## 7. UI, menus, minigames

- [x] HUD and messages; awaiting owner — [hud](docs/spec-notes/hud.md)
- [~] Menus from the game's XML (inventory, barter, Pip-Boy, chargen, level up, …); the
  tile tree lacks some HUD root values, code-made children and strings — [ui-tile-tree](docs/design/ui-tile-tree.md)
- [~] Item-menu search: typed text input not built — [status §1](docs/status.md)
- [x] Lockpicking, hacking — [lockpicking](docs/spec-notes/lockpicking.md), [hacking](docs/spec-notes/hacking.md)
- [~] Caravan, blackjack, roulette, slots: built; payouts and the Caravan opponent guessed — [caravan](docs/spec-notes/caravan.md), [roulette](docs/spec-notes/roulette.md), [slots](docs/spec-notes/slots.md)

## 8. Audio, radio, save/load

- [~] Audio: voices, music sets, sound records, reverb by acoustic space; not built: spatial sinks — [audio](docs/spec-notes/audio.md)
- [~] Radio: stations, receivers, Pip-Boy radio; not built: SetNPCRadio's line filter,
  SetRadioToDialogueOnlyMode (no number in the table), signal sounds — [radio §11](docs/spec-notes/radio.md)
- [x] Saves: NVForever's own format, autosaves, script saves, load order changes, AI progress kept — [save-load](docs/design/save-load.md), `crates/fnv-save`
- [ ] Renaming saves from the menu, in-place loading — [save-load](docs/design/save-load.md)

## Stale notes found by this audit

- [followers.md §5](docs/design/followers.md) says "Hardcore essential: not built"; the
  rule is built (`functions/actor.rs` `essential`, `tweaks.hardcore_essential_companions`).
- [reputation.md §4](docs/spec-notes/reputation.md) lists disguises as not built; seen
  crimes ending a disguise are in `crime.rs` (#5317).
- [combat-dialogue.md](docs/spec-notes/combat-dialogue.md) said the Pickpocket line was "not
  said: pickpocketing is not built"; it is said (`pickpocket.rs`). Corrected 2026-12-02.

## Port log (New Vitas session, 2026-12-02)

1. ESM / script VM: ten vanilla condition functions registered and IsTorchOut a no-op
   (`functions/conditions_rest.rs`, tests `conditions_rest_tests.rs`; the unhandled-function
   census 33/75 → 33/64). Checked: `cargo test --release -p fnv-game -p fnv-script -p fnvtool`
   (all pass but `extra_and_package_index_tests::newly_eligible_actors_choose_at_the_next_periodic_scan_in_form_id_order`,
   which fails the same on 9b3bea50b without this change), clippy `-D warnings` on fnv-game
   and fnvtool, and `fnvtool script stubs` over the ten masters (stubs 0, no_op 6,
   unhandled_used 0, unnamed_called 1, as `tools/smoke/expected/script-stubs.toml`). No
   Vita-side change needed: the port links `fnv-game` as is.
2. World / physics: doors.md §4 built. A door at the end of its sequence keeps its moving
   parts non-solid while any character's controller overlaps them where they rest, and is
   solid once none does (`fnv_phys::Queries::keyframed_character_overlaps`, `pose_doors`).
   Checked: `cargo test --release --locked -p fnv-phys` (all pass, two new tests in
   `tests/synthetic.rs`), clippy `-D warnings` on fnv-phys. Not checked: the engine build
   (`engine/`): its crates were never fetched on this machine, and `engine/Cargo.lock` at
   HEAD lacks `fnv-snap`, so `--locked` refuses; the change is one expression in
   `pose_doors` and a doc line. Vita side: New Vitas has its own door rule
   (`nvv-game/src/objanim.rs` `loose_bones`) and does not use this; it needs its own port.
3. Gameplay / combat: no gap left with written behaviour to port. The open items (NPCs
   yielding, staggers by damage, pinned limbs, Observe Combat's running away, the recipe
   menu's "Made at" category) have no rule in the notes or the catalogue; several "not
   built" lines in the notes are stale (Adjust Limb Damage, DisableAllMines and Light Step
   are built). They need an observer capture or an owner decision first, so nothing was
   guessed. combat-dialogue.md's Pickpocket row corrected.
4. UI, audio, saves: nothing ported; nothing left that can be without a guess. The open
   items are: the SetNPCRadio line filter (documented only as "a filter effect", its kind
   unknown; engine audio, `nvf-play/src/radio.rs`), the radio's signal found / lost sounds
   (the SOUN records exist, when they play is not documented), SetRadioToDialogueOnlyMode
   (no number in the table, no shipped caller), the Pip-Boy radio screen and the item-menu
   search bar (engine UI; the retail game has no search bar), renaming saves (an
   NVForever feature, the retail game has none) and in-place loading (left out by design,
   save-load.md §6.1). Each needs an observer capture, an owner decision or an engine
   build, which this machine cannot do without fetching the engine's crates.
5. Mods' functions, second batch: GetActorsInHigh, GetArmorRatingUpperBody and
   IsContinuingPackagePCNear built, GetDialogueEmotionValue a no-op (the catalogue says it
   always returns 0); the unhandled-function census 33/64 → 33/60, `no_op` 6 → 7. Tests:
   `conditions_rest_tests.rs`, `nvse_gaps_proc_level_tests.rs`, `tests/armo_overrides.rs`,
   `tests/package_choice.rs`. Checked: `cargo test --release -p fnv-game -p fnv-script
   -p fnvtool` (all pass but the same pre-existing failure as entry 1), clippy `-D warnings`
   on fnv-game, `fnvtool script stubs` over the ten masters (stubs 0, no_op 7,
   unhandled_used 0, unnamed_called 1). The six left have no rule in the catalogue (what
   GetGold and GetAmountSoldStolen return in New Vegas, what "clothing value" is, the
   one-to-one threat ratio's formula, GetWalkSpeed's unit, IsKillerObject's meaning): an
   observer capture would settle them. No Vita-side change: the port links `fnv-game`.
6. Player death (the user's request, 2026-12-02): the death camera, death music, held
   controls, hidden HUD and reload of the newest living save were already built
   (`death_cam.rs`, `music.rs`, `save/death_recovery.rs`). Changed: the "You are dead."
   message is gone (the user: the original shows none) from combat and drowning deaths,
   with its six translations; the Skip Death Camera tweak takes the Activate button on a
   controller and an attack from any device. Not done: an orbiting camera (against the
   owner's 2026-10-25 ruling), a game-over box (its words are not in the data), closing
   menus on death (the game logic stands still behind a menu). Checked with the engine's
   crates fetched (the user's OK): engine clippy `-D warnings`, the death camera tests,
   nvf-play's combat, drowning, tweaks and settings tests, fnv-util's language tests.
   No Vita-side change made: the Vita port's own death screen is the New Vitas session's.
