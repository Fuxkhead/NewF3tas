//! Scripted weapon use on the Vita: the `UseWeapon` function and Use Weapon packages
//! (NVForever `fnv_game::use_weapon`). NVForever keeps each actor's use (weapon, target,
//! shots, flags) and its AI (`fnv_ai`, which New Vitas runs) walks the actor to where it
//! is to stand and says when it is there (`WeaponUse::in_place`); the shots are the
//! engine's to fire, and New Vitas fired none: Fallout 3's firing squads, the Brotherhood
//! shooting at the targets, Liberty Prime's beams and the scripts that wait for the shots
//! to be spent stood still (the quest coverage audit of 2026-12-07: 36 scripts of
//! Fallout 3, its add-ons and TTW call UseWeapon).
//!
//! This reads the uses ready to fire and counts their shots back, as NVForever's engine
//! does (`nvforever` `use_weapon.rs`): the end of the use is the game's
//! (`Game::end_weapon_use`). The firing itself, its sound, aim and hits, is `World`'s
//! (`World::use_weapon_frame`).

use crate::gamelayer::GameLayer;
use fnv_game::use_weapon::TARGET_HERE_RADIUS;
use fnv_sim::FormId;

/// A weapon use ready to fire, as New Vitas needs it.
#[derive(Debug, Clone)]
pub struct UseView {
    pub actor: u32,
    /// The use's own number: a use given again is a new one.
    pub seq: u64,
    /// The weapon the use names (a base form), if any.
    pub weapon: Option<u32>,
    pub target: u32,
    /// Where the target is (its reference's place in the game).
    pub target_at: Option<[f32; 3]>,
    /// The target is a dead actor, disabled or deleted: nothing left to shoot.
    pub target_gone: bool,
    pub always_hit: bool,
    pub no_damage: bool,
    /// The actor may fire now: in place, not restrained, its target where the use wants
    /// it (the "target should be here" argument).
    pub may_fire: bool,
}

impl GameLayer {
    /// The weapon uses still to be carried out (`Game::active_weapon_use`).
    pub fn weapon_uses(&self) -> Vec<UseView> {
        let GameLayer::Running(g, ..) = self else { return Vec::new() };
        let mut out = Vec::new();
        for (&actor, _) in g.weapon_uses.iter() {
            let Some(w) = g.active_weapon_use(actor) else { continue };
            let target_state = g.world.peek(w.target);
            // A marker the game never moved is not among its live references: its placed
            // record has where it is. Liberty Prime's uses aim at MQ11PartyTarget01-04 (a
            // heading marker by each Enclave vertibird), which counted as gone, so he
            // never fired and the march stood still at the third (2026-12-12).
            let placed_at = g.world.placed.get(w.target).map(|p| p.pos);
            let target_at = target_state.map(|s| s.pos).or(placed_at);
            let target_gone = g.is_dead(w.target) || (w.target != FormId::PLAYER_REF && ((target_state.is_none() && placed_at.is_none()) || !g.present(w.target)));
            let restrained = g.extra.get(&actor).is_some_and(|e| e.restrained);
            let here_ok = match (w.target_here, target_at) {
                (Some(h), Some(t)) => g.world.peek(h).is_some_and(|s| {
                    let d = [s.pos[0] - t[0], s.pos[1] - t[1], s.pos[2] - t[2]];
                    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() <= TARGET_HERE_RADIUS
                }),
                _ => true,
            };
            out.push(UseView {
                actor: actor.0,
                seq: w.seq,
                weapon: w.weapon.map(|f| f.0),
                target: w.target.0,
                target_at,
                target_gone,
                always_hit: w.always_hit,
                no_damage: w.no_damage,
                may_fire: w.in_place && !restrained && here_ok,
            });
        }
        out
    }

    /// One shot (or blow) of `actor`'s use fired; `roll` in [0, 1) sizes a package's next
    /// volley. Returns the seconds to wait before the next (0 for straight on), or `None`
    /// when the use is spent: the game has ended it.
    pub fn weapon_use_shot(&mut self, actor: u32, roll: f32) -> Option<f32> {
        let GameLayer::Running(g, ..) = self else { return None };
        let id = FormId(actor);
        let after = g.weapon_uses.get_mut(&id)?.shot(roll);
        match after {
            fnv_game::use_weapon::After::More => Some(0.0),
            fnv_game::use_weapon::After::Pause(s) => Some(s.max(0.0)),
            fnv_game::use_weapon::After::Done => {
                g.end_weapon_use(id);
                None
            }
        }
    }

    /// Why a use's target counts as gone, for the log: whether the game has the reference,
    /// deleted, enabled (and its enable parent), dead, and its base.
    pub fn use_target_debug(&self, r: u32) -> String {
        let GameLayer::Running(g, ..) = self else { return "the game is not running".into() };
        let id = FormId(r);
        let s = g.world.peek(id);
        format!(
            "in the game's world {}, deleted {}, enabled {:?}, present {}, dead {}, base {}",
            s.is_some(),
            s.is_some_and(|s| s.deleted()),
            g.world.is_enabled(id),
            g.present(id),
            g.is_dead(id),
            s.map_or("?".to_string(), |s| format!("{:08X}", s.base.0))
        )
    }

    /// The objects with destruction data within `radius` of reference `r` (its cell's,
    /// enabled), nearest first: what a shot at a marker beside them strikes.
    pub fn destructibles_near(&self, r: u32, radius: f32) -> Vec<u32> {
        let GameLayer::Running(g, ..) = self else { return Vec::new() };
        let Some(t) = g.world.placed.get(FormId(r)) else { return Vec::new() };
        let Some(cell) = t.cell else { return Vec::new() };
        let at = g.world.peek(FormId(r)).map_or(t.pos, |s| s.pos);
        let mut out: Vec<(f32, u32)> = Vec::new();
        for &id in g.world.placed.by_cell.get(&cell).into_iter().flatten() {
            if id.0 == r || !g.present(id) {
                continue;
            }
            let (pos, base) = match g.world.peek(id) {
                Some(s) => (s.pos, s.base),
                None => match g.world.placed.get(id) {
                    Some(p) => (p.pos, p.base),
                    None => continue,
                },
            };
            let d = ((pos[0] - at[0]).powi(2) + (pos[1] - at[1]).powi(2) + (pos[2] - at[2]).powi(2)).sqrt();
            if d <= radius && g.destruction(base).is_some_and(|x| x.health > 0 && !x.stages.is_empty()) {
                out.push((d, id.0));
            }
        }
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        out.into_iter().map(|(_, id)| id).collect()
    }

    /// Base damage of `weapon` by the game's rules (a use's shot at an object).
    pub fn weapon_base_damage(&self, weapon: u32) -> f32 {
        self.weapon_stats(weapon).map_or(0.0, |s| s.base_damage as f32)
    }

    /// `actor`'s use cannot go on (its target is dead or gone): the game ends it.
    pub fn end_weapon_use(&mut self, actor: u32) {
        if let GameLayer::Running(g, ..) = self {
            g.end_weapon_use(FormId(actor));
        }
    }

    /// A scripted shot of `weapon` by `attacker` struck object `r`: its OnHit and
    /// OnHitWith blocks run, as for the player's ([`GameLayer::hit_object`]).
    pub fn hit_object_by(&mut self, r: u32, weapon: Option<u32>, attacker: u32) -> bool {
        let GameLayer::Running(g, ..) = self else { return false };
        let info = fnv_game::combat::HitInfo { attacker: Some(FormId(attacker)), weapon: weapon.filter(|&w| w != 0).map(FormId), ..Default::default() };
        g.hit_object(FormId(r), info)
    }
}
