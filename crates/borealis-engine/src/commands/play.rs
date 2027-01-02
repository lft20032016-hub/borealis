//! Play-time commands: resource uses, toggles, rests, exhaustion and Heroic Inspiration. They
//! only touch the runtime entry of the state (see [`crate::runtime`]).

use super::{CmdResult, CommandError, CommandOutcome};
use crate::engine::Engine;
use crate::hit_points::after_long_rest;
use crate::profile::profile_for;
use crate::runtime::Runtime;
use crate::snapshot::{CharacterSnapshot, ResourceSnapshot};
use crate::spell_tracker::{after_rest, Rest};
use crate::state::CharacterState;

fn resource<'a>(
    snap: &'a CharacterSnapshot,
    id: &str,
) -> Result<&'a ResourceSnapshot, CommandError> {
    snap.resources
        .iter()
        .find(|r| r.id == id)
        .ok_or_else(|| CommandError::UnknownElement(id.to_string()))
}

fn done(rt: &Runtime, state: &CharacterState) -> CmdResult {
    Ok(CommandOutcome::new(rt.apply(state)))
}

/// `rt` applied to `state`, then the spell tracker's part of the rest (slots, concentration,
/// custom trackers).
fn rested(rt: &Runtime, state: &CharacterState, rest: Rest) -> CmdResult {
    let mut next = rt.apply(state);
    next.play = after_rest(&next.play, rest);
    Ok(CommandOutcome::new(next))
}

/// Convert old shared charge counters to the first active item instance before mutating
/// resources. The snapshot already shows the same migration, so spending and rests agree.
pub(super) fn resource_runtime(state: &CharacterState, snap: &CharacterSnapshot) -> Runtime {
    let mut rt = Runtime::from_state(state);
    for pool in &snap.resources {
        let Some((_, rid)) = crate::play_rules::item_resource_parts(&pool.id) else { continue };
        if snap.resources.iter().any(|r| r.id == rid) { continue; }
        if let Some(legacy) = rt.used.remove(rid) {
            rt.used.insert(pool.id.clone(), rt.used_of(&pool.id).saturating_add(legacy));
        }
    }
    rt
}

/// Validate a spend against the active pool, regardless of its content source.
fn validate_spend(r: &ResourceSnapshot, n: u32) -> Result<(), CommandError> {
    if n == 0 {
        return Err(CommandError::Level("Spend at least one use.".into()));
    }
    if let Some(limit) = r.max_per_activation {
        if n > limit {
            return Err(CommandError::Level(format!(
                "This activation can spend at most {limit}."
            )));
        }
    }
    if u32::try_from(r.current).unwrap_or(0) < n {
        return Err(CommandError::Level(format!(
            "{} has {} of {} uses left",
            r.name, r.current, r.max
        )));
    }
    Ok(())
}

/// Expend `n` uses of a resource.
///
/// # Errors
/// Unknown resource or fewer than `n` uses left.
pub fn spend_resource(engine: &Engine, state: &CharacterState, id: &str, n: u32) -> CmdResult {
    let snap = engine.derive_with(state, false);
    let r = resource(&snap, id)?;
    validate_spend(r, n)?;
    let mut rt = resource_runtime(state, &snap);
    let used = rt.used_of(id) + n;
    rt.used.insert(id.to_string(), used);
    done(&rt, state)
}

/// Pay the declared cost of a ready spell at its selected casting level.
pub fn spend_spell_resource(
    engine: &Engine,
    state: &CharacterState,
    id: &str,
    spell: &str,
    level: u32,
    cost: u32,
) -> CmdResult {
    let snap = engine.derive_with(state, false);
    let permitted = snap.spell_resource_casts.iter().any(|payment| {
        payment.resource == id
            && payment.spell == spell
            && payment.level == level
            && payment.cost == cost
            && snap.spellcasting.iter().any(|caster| {
                caster.name == payment.caster
                    && caster.spells.iter().any(|s| {
                        s.id == spell
                            && (s.prepared || s.always_prepared || (!caster.prepare && s.known))
                    })
            })
    });
    if !permitted {
        return Err(CommandError::Spell(
            "This spell has no matching resource casting cost.".into(),
        ));
    }
    let r = resource(&snap, id)?;
    validate_spend(r, cost)?;
    let mut rt = resource_runtime(state, &snap);
    rt.used.insert(id.to_string(), rt.used_of(id) + cost);
    done(&rt, state)
}

/// Give back `n` expended uses of a resource (never above the maximum).
///
/// # Errors
/// Unknown resource.
pub fn restore_resource(engine: &Engine, state: &CharacterState, id: &str, n: u32) -> CmdResult {
    let snap = engine.derive_with(state, false);
    resource(&snap, id)?;
    let mut rt = resource_runtime(state, &snap);
    let left = rt.used_of(id).saturating_sub(n);
    rt.used.insert(id.to_string(), left);
    done(&rt, state)
}

/// Switch a toggle (Rage) on or off.
///
/// A toggle with a same-id resource counts its uses (decision TV1; SRD 5.2.1 Rage: "You can
/// enter your Rage the number of times shown"): switching it on spends one use and is refused
/// when none is left. Switching it off gives nothing back, and switching on a toggle that is
/// already on spends nothing.
///
/// # Errors
/// Unknown toggle, or no use left of its same-id resource.
pub fn set_toggle(engine: &Engine, state: &CharacterState, id: &str, on: bool) -> CmdResult {
    let snap = engine.derive_with(state, false);
    if !snap.toggles.iter().any(|t| t.id == id) {
        return Err(CommandError::UnknownElement(id.to_string()));
    }
    let mut rt = resource_runtime(state, &snap);
    if !on {
        rt.toggles.remove(id);
        return done(&rt, state);
    }
    if rt.toggles.contains(id) {
        return done(&rt, state);
    }
    if let Some(pool) = snap.resources.iter().find(|r| r.id == id) {
        validate_spend(pool, 1)?;
        let used = rt.used_of(id) + 1;
        rt.used.insert(id.to_string(), used);
    }
    rt.toggles.insert(id.to_string());
    done(&rt, state)
}

/// Switch a condition on or off (HC1). Only a condition the snapshot lists can be switched on; any id can be
/// switched off (a condition whose pack is gone). Rests leave conditions as they are.
///
/// # Errors
/// Switching on an id that is no listed condition.
pub fn set_condition(engine: &Engine, state: &CharacterState, id: &str, on: bool) -> CmdResult {
    let mut next = state.clone();
    if !on {
        next.play.conditions.remove(id);
        return Ok(CommandOutcome::new(next));
    }
    let snap = engine.derive_with(state, false);
    if !snap.conditions.iter().any(|c| c.id == id) {
        return Err(CommandError::UnknownElement(id.to_string()));
    }
    next.play.conditions.insert(id.to_string());
    Ok(CommandOutcome::new(next))
}

/// Finish a Short Rest: resources regain what their rule says; toggles end; Pact Magic slots
/// and short-rest custom trackers come back. Hit points are unchanged: hit dice are spent one
/// at a time with [`super::spend_hit_die`], which the Play tab offers after the rest.
///
/// # Errors
/// None today; the result type matches the other commands.
pub fn short_rest(engine: &Engine, state: &CharacterState) -> CmdResult {
    let snap = engine.derive_with(state, false);
    let mut rt = resource_runtime(state, &snap);
    for r in &snap.resources {
        if let Some(back) = r.short_rest_regain {
            let left = rt
                .used_of(&r.id)
                .saturating_sub(u32::try_from(back).unwrap_or(0));
            rt.used.insert(r.id.clone(), left);
        }
    }
    rt.toggles.clear();
    rested(&rt, state, Rest::Short)
}

/// Finish a Long Rest: resources refill, toggles end, exhaustion drops by one level (linear
/// model), Resourceful-style features grant Inspiration, every spell slot and every short- or
/// long-rest custom tracker comes back and concentration ends. Every hit point comes back,
/// temporary hit points end and spent hit dice return by the edition's rule (B-194: all in 2024,
/// up to half the total in 2014; [`crate::hit_points::after_long_rest`]).
///
/// # Errors
/// None today; the result type matches the other commands.
pub fn long_rest(engine: &Engine, state: &CharacterState) -> CmdResult {
    let snap = engine.derive_with(state, false);
    let mut rt = resource_runtime(state, &snap);
    for r in snap.resources.iter().filter(|r| r.long_rest_regain_all) {
        rt.used.remove(&r.id);
    }
    rt.toggles.clear();
    if snap.exhaustion.linear {
        rt.exhaustion = rt.exhaustion.saturating_sub(1);
    }
    if snap
        .inspiration_sources
        .iter()
        .any(|s| s.trigger == "long_rest")
    {
        rt.inspiration = true;
    }
    let mut out = rested(&rt, state, Rest::Long)?;
    out.state.play = after_long_rest(
        &out.state.play,
        &snap,
        profile_for(state.ruleset).hit_dice(),
    );
    Ok(out)
}

/// Set the exhaustion level.
///
/// # Errors
/// The level is above the highest level of the profile.
pub fn set_exhaustion(engine: &Engine, state: &CharacterState, level: u32) -> CmdResult {
    let snap = engine.derive_with(state, false);
    if level > snap.exhaustion.max_levels {
        return Err(CommandError::Level(format!(
            "exhaustion goes up to level {}",
            snap.exhaustion.max_levels
        )));
    }
    let mut rt = resource_runtime(state, &snap);
    rt.exhaustion = level;
    done(&rt, state)
}

/// Gain or spend (Heroic) Inspiration.
#[must_use]
pub fn set_inspiration(state: &CharacterState, has: bool) -> CommandOutcome {
    let mut rt = Runtime::from_state(state);
    rt.inspiration = has;
    CommandOutcome::new(rt.apply(state))
}
