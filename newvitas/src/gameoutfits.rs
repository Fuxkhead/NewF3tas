//! Clothes the game changes in play (`actors/outfits.txt`, `nvv-actors`: the people scripts
//! dress or undress and the player's teammates, cooked in layers): a person whose worn
//! armour (NVForever's inventory, what it has equipped) is not the cooked one is drawn from
//! its head, its bare body and hands where nothing covers them, and a layer for each armour
//! it wears (`ActorSet::layers`); the armour's skin shapes take its own skin.

use nvv_render::actors::Layers;
use std::collections::{BTreeSet, HashMap};

struct Person {
    head: String,
    hat: Option<String>,
    bald: Option<String>,
    body: Option<String>,
    hands: Option<String>,
    worn: BTreeSet<u32>,
    /// By armour: its layer, and what it covers (b body, h hands, t a hat, n no hair, x
    /// no head).
    wear: HashMap<u32, (Option<String>, String)>,
    /// As another race (`race` lines: a script's MatchRace): head, hat, bald, body, hands.
    races: HashMap<u32, (String, Option<String>, Option<String>, Option<String>, Option<String>)>,
}

pub struct Outfits {
    people: HashMap<u32, Person>,
    /// What each person was last drawn wearing, and as which other race.
    shown: HashMap<u32, (BTreeSet<u32>, Option<u32>)>,
}

impl Outfits {
    pub fn load(cooked: &std::path::Path) -> Outfits {
        let mut people: HashMap<u32, Person> = HashMap::new();
        let text = std::fs::read_to_string(cooked.join("actors").join("outfits.txt")).unwrap_or_default();
        let opt = |s: &str| (s != "-").then(|| s.to_string());
        for l in text.lines() {
            let f: Vec<&str> = l.split(' ').collect();
            let hex = |k: usize| f.get(k).and_then(|v| u32::from_str_radix(v, 16).ok());
            match f.first().copied() {
                Some("npc") if f.len() >= 8 => {
                    let Some(r) = hex(1) else { continue };
                    let worn = if f[7] == "-" { BTreeSet::new() } else { f[7].split(',').filter_map(|w| u32::from_str_radix(w, 16).ok()).collect() };
                    people.insert(r, Person { head: f[2].to_string(), hat: opt(f[3]), bald: opt(f[4]), body: opt(f[5]), hands: opt(f[6]), worn, wear: HashMap::new(), races: HashMap::new() });
                }
                Some("wear") if f.len() >= 5 => {
                    let (Some(r), Some(a)) = (hex(1), hex(2)) else { continue };
                    if let Some(p) = people.get_mut(&r) {
                        p.wear.insert(a, (opt(f[3]), f[4].to_string()));
                    }
                }
                Some("race") if f.len() >= 8 => {
                    let (Some(r), Some(race)) = (hex(1), hex(2)) else { continue };
                    if let Some(p) = people.get_mut(&r) {
                        p.races.insert(race, (f[3].to_string(), opt(f[4]), opt(f[5]), opt(f[6]), opt(f[7])));
                    }
                }
                _ => {}
            }
        }
        Outfits { people, shown: HashMap::new() }
    }

    pub fn len(&self) -> usize {
        self.people.len()
    }

    pub fn has(&self, r: u32) -> bool {
        self.people.contains_key(&r)
    }

    /// The races person `r` was cooked as besides its own (for the log).
    pub fn races_of(&self, r: u32) -> Vec<u32> {
        self.people.get(&r).map(|p| p.races.keys().copied().collect()).unwrap_or_default()
    }

    /// Person `r` wears `armour` now (the game's equipped armour) and is of `race` (the
    /// game's: a script's MatchRace may have changed it): its layers, or None to be drawn
    /// as cooked; and whether that changed since the last look (for the log).
    pub fn dress(&mut self, r: u32, armour: &[u32], race: Option<u32>) -> Option<(Option<Layers>, bool)> {
        let p = self.people.get(&r)?;
        // Armour the game has on it that was never cooked as a layer of this person (the
        // cook took another piece for its own outfit: Protector Casdin's Outcast power
        // armour): drawing the layers would leave it bare, so it is drawn as cooked, which
        // is the nearest look New Vitas has.
        if armour.iter().any(|a| !p.wear.contains_key(a) && !p.worn.contains(a)) {
            let changed = self.shown.get(&r) != Some(&(p.worn.clone(), None));
            self.shown.insert(r, (p.worn.clone(), None));
            return Some((None, changed));
        }
        let now: BTreeSet<u32> = armour.iter().copied().filter(|a| p.wear.contains_key(a) || p.worn.contains(a)).collect();
        let other = race.filter(|x| p.races.contains_key(x));
        let changed = self.shown.get(&r) != Some(&(now.clone(), other));
        self.shown.insert(r, (now.clone(), other));
        if now == p.worn && other.is_none() {
            return Some((None, changed));
        }
        let (head, hat, bald, body, hands) = match other.and_then(|x| p.races.get(&x)) {
            Some(v) => v.clone(),
            None => (p.head.clone(), p.hat.clone(), p.bald.clone(), p.body.clone(), p.hands.clone()),
        };
        let flags: String = now.iter().filter_map(|a| p.wear.get(a)).map(|(_, f)| f.as_str()).collect();
        let has = |c: char| flags.contains(c);
        let mut models = Vec::new();
        if !has('x') {
            let h = if has('n') { bald } else if has('t') { hat } else { None };
            models.push(h.unwrap_or_else(|| head.clone()));
        }
        if !has('b') {
            models.extend(body.clone());
        }
        if !has('h') {
            models.extend(hands.clone());
        }
        models.extend(now.iter().filter_map(|a| p.wear.get(a).and_then(|(m, _)| m.clone())));
        Some((Some(Layers { models, body, hands, tints: Vec::new() }), changed))
    }
}
