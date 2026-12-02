//! Vanilla condition functions no shipped script or condition calls, so no opcode of
//! theirs was registered before (parity tracker, `PARITY_TRACKER.md` §2): a mod's CTDA
//! or compiled script that used one read 0 as an unhandled function. Each has its
//! condition index and xEdit parameter types in the catalogue (`condition_index`,
//! `xedit_param_types`) and its opcode recorded as observed, so the parameter encoding
//! is the CTDA's and the xEdit rule's, not a guess. Behaviour from the catalogue's
//! `summary`/`notes` [documented] unless tagged otherwise.

use super::{actor, yes, Args, Ctx};
use crate::game::Game;
use fnv_script::vm::Value;
use fnv_sim::FormId;

/// RACE DATA flags bit 0, Playable [documented: xEdit wbDefinitionsFNV.pas RACE DATA;
/// `GetRaceFlag` reads bit 0 as playable, `nvse_plugins.rs`].
const RACE_PLAYABLE: u64 = 1;
/// FACT DATA flags bit 1, Evil (`GameData::faction_flags`).
const FACTION_EVIL: u16 = 2;

/// `GetPCInFaction faction`: 1 when the player is a member of the faction (condition
/// index 132). Membership as GetInFaction reads it (a rank of 0 or more).
pub fn get_pc_in_faction(g: &mut Game, _ctx: &Ctx, a: &Args) -> Result<Value, String> {
    yes(actor::faction_rank(g, FormId::PLAYER_REF, a.form(0)?) >= 0)
}

/// `GetPCIsClass class`: 1 when the player's class is `class` (condition index 129), as
/// GetIsClass on the player.
pub fn get_pc_is_class(g: &mut Game, _ctx: &Ctx, a: &Args) -> Result<Value, String> {
    yes(g.traits_class(FormId::PLAYER_REF) == Some(a.form(0)?))
}

/// `actor.SameFactionAsPC`: 1 when the caller is in any faction the player is also in
/// (condition index 133). Every faction counts, hidden ones too [hypothesis: the page
/// names no exception].
pub fn same_faction_as_pc(g: &mut Game, ctx: &Ctx, _a: &Args) -> Result<Value, String> {
    let r = ctx.subject()?;
    let mine = actor::factions_of(g, r);
    let pcs = actor::factions_of(g, FormId::PLAYER_REF);
    yes(mine.iter().any(|f| pcs.contains(f)))
}

/// `actor.SameRaceAsPC`: 1 when the caller's race is the player's (condition index 134);
/// the race now, the character creator's and AgeRace's included ([`Game::actor_race`]).
pub fn same_race_as_pc(g: &mut Game, ctx: &Ctx, _a: &Args) -> Result<Value, String> {
    let r = ctx.subject()?;
    yes(same_race(g, r, FormId::PLAYER_REF))
}

/// `actor.SameRace target`: 1 when the caller and `target` share a race (condition
/// index 43).
pub fn same_race_fn(g: &mut Game, ctx: &Ctx, a: &Args) -> Result<Value, String> {
    let r = ctx.subject()?;
    yes(same_race(g, r, a.form(0)?))
}

/// Two actors of one race; an actor without a race shares none [hypothesis].
fn same_race(g: &Game, a: FormId, b: FormId) -> bool {
    matches!((g.actor_race(a), g.actor_race(b)), (Some(x), Some(y)) if x == y)
}

/// `actor.IsActorEvil`: 1 when the caller is in one evil faction or more and in no
/// faction that is not evil; creatures are never evil, whatever their factions
/// (condition index 313) [documented: catalogue summary and notes]. An actor in no
/// faction is not evil [hypothesis: "one or more" evil factions].
pub fn is_actor_evil(g: &mut Game, ctx: &Ctx, _a: &Args) -> Result<Value, String> {
    let r = ctx.subject()?;
    yes(actor_evil(g, r))
}

/// [`is_actor_evil`]'s rule.
pub fn actor_evil(g: &Game, r: FormId) -> bool {
    if crate::nvse_nx::is_creature(g, r) != Some(false) {
        return false;
    }
    let factions = actor::factions_of(g, r);
    let evil = |f: &FormId| g.data.faction_flags.get(f).is_some_and(|x| x & FACTION_EVIL != 0);
    !factions.is_empty() && factions.iter().all(evil)
}

/// `actor.GetIsPlayableRace`: 1 when the caller's race is flagged Playable (condition
/// index 254); the race now ([`Game::actor_race`]) and its flags with any session
/// `SetRaceFlag` change (`crate::nvse::record_value`).
pub fn get_is_playable_race(g: &mut Game, ctx: &Ctx, _a: &Args) -> Result<Value, String> {
    let r = ctx.subject()?;
    let Some(race) = g.actor_race(r) else { return yes(false) };
    let flags = crate::nvse::record_value(g, race, "DATA", "flags").and_then(|v| v.num().ok()).unwrap_or(0.0) as u64;
    yes(flags & RACE_PLAYABLE != 0)
}

/// `ChallengeLocked challenge`: 1 when the challenge is flagged Start Disabled (condition
/// index 607) [documented: catalogue summary]; an UnlockChallenge clears it, as it lets
/// the challenge progress [hypothesis: "locked" is the state UnlockChallenge ends].
pub fn challenge_locked(g: &mut Game, _ctx: &Ctx, a: &Args) -> Result<Value, String> {
    let c = a.form(0)?;
    let Some(d) = g.data.challenge_defs.get(&c) else { return Err(format!("{} is not a challenge", g.data.name(c))) };
    let start_disabled = d.flags & crate::challenges::START_DISABLED != 0;
    yes(start_disabled && !g.player.challenges.get(&c).is_some_and(|s| s.unlocked))
}

/// `GetWindSpeed`: the current weather's wind speed, 0.0 to 1.0, from the weather record
/// (condition index 147) [documented: catalogue summary]; the record's byte over 255, as
/// the weather trait getters read it [observed: `nvse_traits.rs`, wind byte/255]. The
/// weather the sky shows, else the one a script just set (as GetIsCurrentWeather); none
/// reads 0 [hypothesis].
pub fn get_wind_speed(g: &mut Game, _ctx: &Ctx, _a: &Args) -> Result<Value, String> {
    let current = g.weather.shown.or(g.weather.request.map(|r| r.weather));
    let wind = current.and_then(|w| crate::nvse::record_value(g, w, "DATA", "wind_speed")).and_then(|v| v.num().ok()).unwrap_or(0.0);
    Ok(Value::Num((wind / 255.0).clamp(0.0, 1.0)))
}

/// `GetTalkedToPCParam actor`: GetTalkedToPC with the actor as the parameter, not the
/// calling reference: 1 once `actor` has spoken to the player (condition index 172)
/// [documented: catalogue summary]; the same flag GetTalkedToPC reads (`misc.rs`).
pub fn get_talked_to_pc_param(g: &mut Game, _ctx: &Ctx, a: &Args) -> Result<Value, String> {
    let who = a.form(0)?;
    yes(g.extra.get(&who).is_some_and(|e| e.talked_to_pc))
}

#[cfg(test)]
#[path = "conditions_rest_tests.rs"]
mod conditions_rest_tests;
