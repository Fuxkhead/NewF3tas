//! nvv-gamesnap: builds NVForever's game data on the PC (forms, references, game data from
//! the logic plugins, `tools/esm_logic.py`) and writes it as one snapshot file
//! (`fnv_snap`, every field) for the Vita, which has not the memory to build it (a 568 MiB
//! peak on the PC). Then reads the file back into fresh structures, starts a new game on
//! each and checks they agree (every placed actor's hostility and equipped weapon, the
//! player's actor values), reporting the file's size, the load's time and its heap.
//!
//! Usage: nvv-gamesnap <logic Data dir> <ESM schema dir> <out file> <plugin>...

use fnv_esm::{LoadOrder, Plugin, Schema};
use fnv_sim::FormId;
use serde_json::Value;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

struct Counting;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(l) };
        if !p.is_null() {
            let now = LIVE.fetch_add(l.size(), Ordering::Relaxed) + l.size();
            PEAK.fetch_max(now, Ordering::Relaxed);
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) };
        LIVE.fetch_sub(l.size(), Ordering::Relaxed);
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, new: usize) -> *mut u8 {
        let q = unsafe { System.realloc(p, l, new) };
        if !q.is_null() {
            if new > l.size() {
                let now = LIVE.fetch_add(new - l.size(), Ordering::Relaxed) + new - l.size();
                PEAK.fetch_max(now, Ordering::Relaxed);
            } else {
                LIVE.fetch_sub(l.size() - new, Ordering::Relaxed);
            }
        }
        q
    }
}

#[global_allocator]
static A: Counting = Counting;

fn mib(b: usize) -> f64 {
    b as f64 / 1048576.0
}

/// What the snapshot holds.
type State = (fnv_sim::FormStore, fnv_sim::RefTable, fnv_game::GameData);

/// A new game's answers to compare: each placed actor's hostility to the player and
/// equipped weapon, and the player's actor values 0..77.
fn probe(forms: &fnv_sim::FormStore, refs: &fnv_sim::RefTable, gd: &fnv_game::GameData) -> Vec<String> {
    let world = fnv_sim::World::new(forms, refs, fnv_sim::SimConfig { seed: 1, player_level: 1, ..Default::default() });
    let mut g = fnv_game::Game::new(gd, world, fnv_game::GameConfig { frame_seconds: 1.0 / 30.0, ..Default::default() });
    g.new_game();
    let mut out = Vec::new();
    let ids: Vec<FormId> = refs.refs.iter().filter(|(_, r)| &r.sig == b"ACHR" || &r.sig == b"ACRE").map(|(id, _)| *id).collect();
    for id in ids {
        let h = g.hostility_reason(id, FormId::PLAYER_REF).map(|w| format!("{w:?}"));
        let w = g.weapon_equipped(id);
        out.push(format!("{:08X} {h:?} {w:?}", id.0));
    }
    for code in 0u16..77 {
        out.push(format!("av {code} {:?}", g.base_actor_value(FormId::PLAYER_REF, code)));
    }
    for _ in 0..90 {
        g.tick();
    }
    out
}

/// Drops from the snapshot what only building the game data reads: each script's source
/// text and its compiled bytes. The game runs the decoded program (`Compiled::program`);
/// the source and the bytes are read only while `GameData::build` decodes them and
/// compiles mods' source (`source_compile`), and by the PC's report tools. On the Vita
/// they were 8 MiB of a heap the game filled (out of memory walking into Goodsprings,
/// 2026-12-02).
fn slim(state: &mut State, out: &std::path::Path) {
    // Asked once of every program (`Game::new`): answered here while the programs are in,
    // so the Vita does not decode all of them to ask it (the answer is in the snapshot).
    let nif = state.2.scripts_use_nif_blocks();
    // The compiled bytes stay (3.4 MiB with Tale of Two Wastelands); the decoded programs
    // (24 MiB on the Vita) go, each decoded from its bytes when its script first runs
    // (`Compiled::program`, with the table `arm_lazy_programs` gives).
    fnv_game::data::arm_lazy_programs(&state.2.table);
    let (mut texts, mut programs) = (0usize, 0usize);
    for c in &mut state.2.units {
        texts += c.unit.source.take().map_or(0, |s| s.len());
        if !c.unit.bytes.is_empty() {
            programs += 1;
        }
        c.forget_program();
    }
    println!("slimmed for the Vita: {:.1} MiB of script source left out; {programs} programs left to decode on first run (NIF block scripts: {nif})", mib(texts));
    // The records the extender's getters read stay on the memory card, beside game.snap
    // (`records.bin`), read one at a time when a getter first asks (30-odd MiB of the
    // Vita's heap with Tale of Two Wastelands, 2026-12-04).
    // FormID -> signature kept as sorted lists (`fnv_sim::SigMap`), not hash maps.
    state.0.sigs.compact();
    state.2.sigs.compact();
    // Editor IDs: the lower-case index as hashes (`fnv_sim::EdidIndex`), the names as a
    // sorted list; each script's key is built again when a script first runs.
    state.2.edids.compact();
    state.2.edid_of.compact();
    for c in &mut state.2.units {
        c.forget_key();
    }
    // Each response's acting notes (NAM2) are read by nothing in the game: 57 017 lines'
    // worth of text left out.
    let mut notes = 0usize;
    for info in state.2.infos.values_mut() {
        for r in &mut info.responses {
            notes += std::mem::take(&mut r.notes).len();
        }
    }
    println!("acting notes left out: {:.1} MiB", mib(notes));
    let records = out.with_file_name("records.bin");
    let (n, written) = state.2.record_fields.page_out(&records).expect("write records.bin");
    println!("records paged out: {n} records, {:.1} MiB in {}", mib(written as usize), records.display());
}

/// How big each part of the snapshot is, written out: the parts to slim first are the
/// biggest. (Sizes in the file; in the Vita's memory they are larger, hash maps most.)
fn report(state: &State) {
    let mut rows: Vec<(&str, usize)> = Vec::new();
    macro_rules! row {
        ($name:expr, $e:expr) => {
            rows.push(($name, fnv_snap::to_vec(&$e).len()))
        };
    }
    row!("forms.bases", state.0.bases);
    row!("forms.sigs", state.0.sigs);
    row!("forms.edids", state.0.edids);
    row!("forms.globals", state.0.globals);
    row!("forms.settings", state.0.settings);
    row!("forms.setting_names", state.0.setting_names);
    row!("forms.zones", state.0.zones);
    row!("forms.issues", state.0.issues);
    row!("refs.refs", state.1.refs);
    row!("refs.edids", state.1.edids);
    row!("refs.by_cell", state.1.by_cell);
    row!("refs.cell_edids", state.1.cell_edids);
    row!("refs.cell_world", state.1.cell_world);
    row!("refs.world_grid", state.1.world_grid);
    row!("refs.world_persistent", state.1.world_persistent);
    row!("refs.world_parents", state.1.world_parents);
    row!("refs.merchant_containers", state.1.merchant_containers);
    row!("refs.activate_children", state.1.activate_children);
    row!("refs.cell_zones", state.1.cell_zones);
    row!("refs.world_zones", state.1.world_zones);
    row!("refs.issues", state.1.issues);
    row!("game.table", state.2.table);
    row!("game.param_types", state.2.param_types);
    row!("game.load_order", state.2.load_order);
    row!("game.form_overrides", state.2.form_overrides);
    row!("game.plugin_versions", state.2.plugin_versions);
    row!("game.plugin_texts", state.2.plugin_texts);
    row!("game.units", state.2.units);
    row!("game.unit_by_key", state.2.unit_by_key);
    row!("game.scripts", state.2.scripts);
    row!("game.quests", state.2.quests);
    row!("game.infos", state.2.infos);
    row!("game.topics", state.2.topics);
    row!("game.shared_lines", state.2.shared_lines);
    row!("game.linked_from", state.2.linked_from);
    row!("game.follow_up_targets", state.2.follow_up_targets);
    row!("game.topic_defs", state.2.topic_defs);
    row!("game.top_level", state.2.top_level);
    row!("game.packages", state.2.packages);
    row!("game.patrol_scripts", state.2.patrol_scripts);
    row!("game.package_defs", state.2.package_defs);
    row!("game.messages", state.2.messages);
    row!("game.terminals", state.2.terminals);
    row!("game.notes", state.2.notes);
    row!("game.form_lists", state.2.form_lists);
    row!("game.repair_lists", state.2.repair_lists);
    row!("game.menu_icons", state.2.menu_icons);
    row!("game.actors", state.2.actors);
    row!("game.combat_styles", state.2.combat_styles);
    row!("game.leveled_actors", state.2.leveled_actors);
    row!("game.form_script", state.2.form_script);
    row!("game.edids", state.2.edids);
    row!("game.edid_of", state.2.edid_of);
    row!("game.form_flags", state.2.form_flags);
    row!("game.item_order", state.2.item_order);
    row!("game.actor_order", state.2.actor_order);
    row!("game.object_bounds", state.2.object_bounds);
    row!("game.full_names", state.2.full_names);
    row!("game.sigs", state.2.sigs);
    row!("game.record_fields", state.2.record_fields);
    row!("game.ini_texts", state.2.ini_texts);
    row!("game.scripted_by_cell", state.2.scripted_by_cell);
    row!("game.template_scripted_by_cell", state.2.template_scripted_by_cell);
    row!("game.reputations", state.2.reputations);
    row!("game.reputation_names", state.2.reputation_names);
    row!("game.challenges", state.2.challenges);
    row!("game.challenge_thresholds", state.2.challenge_thresholds);
    row!("game.challenge_defs", state.2.challenge_defs);
    row!("game.regions", state.2.regions);
    row!("game.magic_effects", state.2.magic_effects);
    row!("game.effect_items", state.2.effect_items);
    row!("game.ingestibles", state.2.ingestibles);
    row!("game.spell_types", state.2.spell_types);
    row!("game.spell_flags", state.2.spell_flags);
    row!("game.race_spells", state.2.race_spells);
    row!("game.voices_without_default", state.2.voices_without_default);
    row!("game.armor_enchantments", state.2.armor_enchantments);
    row!("game.enchantment_types", state.2.enchantment_types);
    row!("game.child_races", state.2.child_races);
    row!("game.race_older", state.2.race_older);
    row!("game.race_younger", state.2.race_younger);
    row!("game.faction_reactions", state.2.faction_reactions);
    row!("game.faction_modifiers", state.2.faction_modifiers);
    row!("game.faction_flags", state.2.faction_flags);
    row!("game.faction_reputations", state.2.faction_reputations);
    row!("game.cells", state.2.cells);
    row!("game.merged_cell_regions", state.2.merged_cell_regions);
    row!("game.owner_ranks", state.2.owner_ranks);
    row!("game.destructibles", state.2.destructibles);
    row!("game.weapon_skills", state.2.weapon_skills);
    row!("game.weapon_anim_types", state.2.weapon_anim_types);
    row!("game.furniture", state.2.furniture);
    row!("game.idle_markers", state.2.idle_markers);
    row!("game.idles", state.2.idles);
    row!("game.idle_children", state.2.idle_children);
    row!("game.image_modifiers", state.2.image_modifiers);
    row!("game.station_flags", state.2.station_flags);
    row!("game.talking_voices", state.2.talking_voices);
    row!("game.perks", state.2.perks);
    row!("game.perk_ability_spells", state.2.perk_ability_spells);
    row!("game.actor_value_infos", state.2.actor_value_infos);
    row!("game.recipes", state.2.recipes);
    row!("game.camera_paths", state.2.camera_paths);
    row!("game.camera_shots", state.2.camera_shots);
    row!("game.recipe_categories", state.2.recipe_categories);
    row!("game.casinos", state.2.casinos);
    row!("game.caravan_cards", state.2.caravan_cards);
    row!("game.caravan_decks", state.2.caravan_decks);
    row!("game.need_stages", state.2.need_stages);
    row!("game.water_effects", state.2.water_effects);
    row!("game.drink_waters", state.2.drink_waters);
    row!("game.radio_receivers", state.2.radio_receivers);
    row!("game.default_objects", state.2.default_objects);
    row!("game.water_damage", state.2.water_damage);
    row!("game.radiation_markers", state.2.radiation_markers);
    row!("game.class_services", state.2.class_services);
    row!("game.issues", state.2.issues);
    row!("game.read_issues", state.2.read_issues);
    row!("game.source_units", state.2.source_units);
    let total: usize = rows.iter().map(|r| r.1).sum();
    rows.sort_by(|a, b| b.1.cmp(&a.1));
    println!("snapshot parts, biggest first ({:.1} MiB in all):", mib(total));
    for (name, n) in rows.iter().take(40) {
        println!("  {:>8.2} MiB {:>5.1}%  {name}", mib(*n), 100.0 * *n as f64 / total.max(1) as f64);
    }
    println!("  counts: forms {} bases, {} sigs, {} edids | refs {} placed, {} edids | game {} sigs, {} edids, {} edid_of, {} infos, {} units",
        state.0.bases.len(), state.0.sigs.len(), state.0.edids.len(),
        state.1.refs.len(), state.1.edids.len(),
        state.2.sigs.len(), state.2.edids.len(), state.2.edid_of.len(), state.2.infos.len(), state.2.units.len());
}

fn main() {
    // The game's text in the cook's code page (nvv-cooker sets NVF_CODE_PAGE).
    nvv_cooked::text::from_env();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 4 {
        eprintln!("usage: nvv-gamesnap <logic Data dir> <ESM schema dir> <out file> <plugin>...");
        std::process::exit(2);
    }
    let (data, schema_dir, out) = (std::path::PathBuf::from(&args[0]), std::path::PathBuf::from(&args[1]), std::path::PathBuf::from(&args[2]));
    let names: Vec<&str> = args[3..].iter().map(|s| s.as_str()).collect();
    let t = Instant::now();
    let mut state: State = {
        let plugins: Vec<Plugin> = names.iter().map(|n| Plugin::open(data.join(n)).expect("plugin")).collect();
        let lo = LoadOrder::new(&plugins).expect("load order");
        let schema = Schema::load_dir(&schema_dir).expect("schema");
        let tp = schema_dir.join("..").join("script").join("functions.json");
        let fjson: Value = serde_json::from_str(&std::fs::read_to_string(&tp).expect("functions.json")).expect("functions.json");
        let table = fnv_script::FunctionTable::load(&tp).expect("function table");
        let forms = fnv_sim::FormStore::build(&lo, &schema);
        let refs = fnv_sim::RefTable::build(&lo, &schema);
        let gd = fnv_game::GameData::build(&lo, &schema, table, &fjson, &refs);
        (forms, refs, gd)
    };
    println!("built in {:.1} s, live {:.1} MiB, peak {:.1} MiB", t.elapsed().as_secs_f32(), mib(LIVE.load(Ordering::Relaxed)), mib(PEAK.load(Ordering::Relaxed)));
    slim(&mut state, &out);
    report(&state);
    let t = Instant::now();
    let bytes = fnv_snap::to_vec(&state);
    std::fs::write(&out, &bytes).expect("write snapshot");
    println!("snapshot: {:.1} MiB written in {:.1} s to {}", mib(bytes.len()), t.elapsed().as_secs_f32(), out.display());
    let before = probe(&state.0, &state.1, &state.2);
    drop(bytes);
    drop(state);

    // Read back as the Vita will: the file, then the structures (the file freed after).
    let base = LIVE.load(Ordering::Relaxed);
    PEAK.store(base, Ordering::Relaxed);
    let t = Instant::now();
    // Streamed from the file a piece at a time (the Vita's way: the file is never whole in
    // memory).
    let loaded: State = fnv_snap::from_reader(std::fs::File::open(&out).expect("open snapshot")).expect("snapshot reads back");
    fnv_game::data::arm_lazy_programs(&loaded.2.table);
    let peak = PEAK.load(Ordering::Relaxed) - base;
    println!(
        "read back (streamed) in {:.2} s: live {:.1} MiB, peak {:.1} MiB while reading",
        t.elapsed().as_secs_f32(),
        mib(LIVE.load(Ordering::Relaxed) - base),
        mib(peak)
    );
    let after = probe(&loaded.0, &loaded.1, &loaded.2);
    let differ = before.iter().zip(&after).filter(|(a, b)| a != b).count();
    println!("new game on the built and on the read-back data: {} answers, {differ} differ{}", before.len(), if before.len() != after.len() { " (lengths differ)" } else { "" });
    for (a, b) in before.iter().zip(&after).filter(|(a, b)| a != b).take(5) {
        println!("  built {a} / read back {b}");
    }
    if differ > 0 || before.len() != after.len() {
        std::process::exit(1);
    }
}

#[cfg(test)]
#[test]
#[ignore = "requires NVV_GAME_SNAPSHOT pointing to cooked game.snap"]
fn original_quest_and_challenge_award_achievements_in_a_saved_game() {
    let path = std::env::var_os("NVV_GAME_SNAPSHOT").expect("NVV_GAME_SNAPSHOT");
    let (forms, refs, data): State = fnv_snap::from_reader(std::fs::File::open(path).unwrap()).unwrap();
    fnv_game::data::arm_lazy_programs(&data.table);
    let cfg = fnv_game::GameConfig::default;
    let world = fnv_sim::World::new(&forms, &refs, fnv_sim::SimConfig::default());
    let mut game = fnv_game::Game::new(&data, world, cfg());
    game.new_game();
    assert!(!game.player.achievements.contains(&31));
    assert!(game.set_stage(FormId(0x0010_4c1c), 200));
    assert!(game.player.achievements.contains(&31), "VCG01 stage 200 awards A31");

    let crafted = fnv_game::misc_stats::ITEMS_CRAFTED;
    assert!(!game.player.achievements.contains(&6));
    game.count_stat(crafted, 19.0);
    game.tick();
    assert!(!game.player.achievements.contains(&6));
    game.count_stat(crafted, 1.0);
    game.tick();
    assert!(game.player.achievements.contains(&6), "Crafty's original reward awards A06");

    let mojave = FormId(0x000d_a726);
    let markers = refs.refs.values().filter(|placed| {
        placed.map_marker().is_some() && placed.cell.and_then(|cell| refs.world_of(cell)) == Some(mojave)
    });
    for marker in markers.take(50) {
        assert!(game.player.found_markers.insert(marker.id));
        game.challenge_marker_found(marker.id);
    }
    game.tick();
    assert!(game.player.achievements.contains(&8), "the original discovery challenge awards A08");
    assert!(!game.player.achievements.contains(&9));

    let save = serde_json::to_vec(&game.snapshot()).unwrap();
    let snap: fnv_game::game::GameSnapshot = serde_json::from_slice(&save).unwrap();
    let world = fnv_sim::World::restore(&forms, &refs, &snap.sim).unwrap();
    let restored = fnv_game::Game::restore(&data, world, cfg(), &snap).unwrap();
    assert_eq!(restored.player.achievements, game.player.achievements);
}
