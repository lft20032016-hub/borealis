//! 2024 play-state services (resources, rests, toggles, exhaustion, inspiration, masteries,
//! Wild Shape forms, equipment packages) and "Convert to 2024".

use crate::builder::apply;
use crate::dto::CharacterSnapshot;
use crate::error::{ApiError, ApiResult};
use crate::play_dto::{conversion_preview, ConversionApplied, ConversionPreviewDto};
use crate::session::new_id;
use crate::state::AppState;
use borealis_character::{apply_conversion, convert_to_2024_with, Character, ConvertError};
use borealis_engine::commands;
use borealis_engine::{Choice, SlotKey};
use serde_json::{json, Value};

/// Weapon Mastery slots are `Weapon` selects named after the feature.
pub(crate) fn is_mastery_slot(ty: &str, name: &str) -> bool {
    ty == "Weapon" && name.to_lowercase().contains("mastery")
}

/// Resolve the maximum cost of one activation for a class-owned Psionics resource.
fn psionic_spend_limit(
    hub: &crate::state::ContentHub,
    build: &borealis_engine::state::CharacterState,
    class_id: &str,
) -> ApiResult<u32> {
    let snapshot = hub.derive(build);
    let class_level = snapshot
        .classes
        .iter()
        .find(|class| {
            class
                .class
                .as_ref()
                .is_some_and(|element| element.id == class_id)
        })
        .map(|class| class.level)
        .ok_or_else(|| ApiError::not_found("That class is not active on this character."))?;
    let element = hub
        .element(class_id)
        .ok_or_else(|| ApiError::not_found("That class is not installed."))?;
    let tracking = element
        .data
        .get("psionics")
        .and_then(|psionics| psionics.get("resource_tracking"))
        .ok_or_else(|| {
            ApiError::invalid("This class has no Psionics resource tracking configured.")
        })?;
    match tracking.get("mode").and_then(Value::as_str) {
        Some("points_with_limit") => {
            let points = tracking
                .get("points")
                .ok_or_else(|| ApiError::invalid("The Psionics points configuration is missing."))?;
            progression_number(points.get("spend_limit"), class_level)
                .ok_or_else(|| {
                    ApiError::invalid(
                        "No Psionics activation limit is configured for this class level.",
                    )
                })
        }
        Some("scaling_dice") => {
            let dice = tracking
                .get("scaling_dice")
                .ok_or_else(|| ApiError::invalid("The Scaling Dice configuration is missing."))?;
            if dice.get("pool_enabled").and_then(Value::as_bool) == Some(true) {
                Ok(1)
            } else {
                Err(ApiError::invalid(
                    "This class does not have an expendable Scaling Dice pool.",
                ))
            }
        }
        _ => Err(ApiError::invalid(
            "This class does not use a spendable Psionics resource.",
        )),
    }
}

/// Validate a spend against the maximum cost of one activation.
fn validate_activation_limit(limit: u32, uses: u32) -> ApiResult<()> {
    if uses == 0 {
        return Err(ApiError::invalid("Spend at least one use."));
    }
    if uses > limit {
        return Err(ApiError::invalid(format!(
            "This activation can spend at most {limit}."
        )));
    }
    Ok(())
}

/// Highest progression row at or below the current class level.
fn progression_number(rows: Option<&Value>, class_level: u32) -> Option<u32> {
    rows?
        .as_array()?
        .iter()
        .filter_map(|row| {
            let level = u32::try_from(row.get("level")?.as_u64()?).ok()?;
            let value = u32::try_from(row.get("value")?.as_u64()?).ok()?;
            (level <= class_level).then_some((level, value))
        })
        .max_by_key(|(level, _)| *level)
        .map(|(_, value)| value)
}

impl AppState {
    /// Expend `uses` of a limited-use resource.
    ///
    /// # Errors
    /// `not_found` for an unknown resource, `requirement_failed` when too few uses are left.
    pub fn spend_resource(
        &self,
        id: &str,
        resource: &str,
        uses: u32,
    ) -> ApiResult<CharacterSnapshot> {
        self.mutate(id, |ctx, draft| {
            if let Some(class_id) =
                resource.strip_prefix(borealis_engine::play_rules::PSIONIC_RESOURCE_ID_PREFIX)
            {
                let limit = psionic_spend_limit(ctx.hub, &draft.character.build, class_id)?;
                validate_activation_limit(limit, uses)?;
            }
            let out = commands::spend_resource(
                &ctx.hub.engine,
                &draft.character.build,
                resource,
                uses,
            )?;
            apply(draft, out);
            Ok(())
        })
    }

    /// Give back `uses` of a resource (capped at its maximum).
    ///
    /// # Errors
    /// `not_found` for an unknown resource.
    pub fn restore_resource(
        &self,
        id: &str,
        resource: &str,
        uses: u32,
    ) -> ApiResult<CharacterSnapshot> {
        self.mutate(id, |ctx, d| {
            let out =
                commands::restore_resource(&ctx.hub.engine, &d.character.build, resource, uses)?;
            apply(d, out);
            Ok(())
        })
    }

    /// Take a Short Rest.
    ///
    /// # Errors
    /// Never in practice; the signature matches the other services.
    pub fn short_rest(&self, id: &str) -> ApiResult<CharacterSnapshot> {
        self.mutate(id, |ctx, d| {
            let out = commands::short_rest(&ctx.hub.engine, &d.character.build)?;
            apply(d, out);
            Ok(())
        })
    }

    /// Take a Long Rest (resources refill, toggles end, exhaustion drops by 1 in 2024).
    ///
    /// # Errors
    /// Never in practice.
    pub fn long_rest(&self, id: &str) -> ApiResult<CharacterSnapshot> {
        self.mutate(id, |ctx, d| {
            let out = commands::long_rest(&ctx.hub.engine, &d.character.build)?;
            apply(d, out);
            Ok(())
        })
    }

    /// Switch a toggle (Rage, ...) on or off.
    ///
    /// # Errors
    /// `not_found` for an unknown toggle.
    pub fn set_toggle(&self, id: &str, toggle: &str, on: bool) -> ApiResult<CharacterSnapshot> {
        self.mutate(id, |ctx, d| {
            let out = commands::set_toggle(&ctx.hub.engine, &d.character.build, toggle, on)?;
            apply(d, out);
            Ok(())
        })
    }

    /// Switch a condition on or off (HC1): its rules apply while it is on, and it is kept with the character.
    ///
    /// # Errors
    /// `not_found` when switching on an id that is no condition the character can switch on.
    pub fn set_condition(
        &self,
        id: &str,
        condition: &str,
        on: bool,
    ) -> ApiResult<CharacterSnapshot> {
        self.mutate(id, |ctx, d| {
            let out = commands::set_condition(&ctx.hub.engine, &d.character.build, condition, on)?;
            apply(d, out);
            Ok(())
        })
    }

    /// Set the exhaustion level.
    ///
    /// # Errors
    /// `requirement_failed` above the maximum level.
    pub fn set_exhaustion(&self, id: &str, level: u32) -> ApiResult<CharacterSnapshot> {
        self.mutate(id, |ctx, d| {
            let out = commands::set_exhaustion(&ctx.hub.engine, &d.character.build, level)?;
            apply(d, out);
            Ok(())
        })
    }

    /// Give or take Heroic Inspiration.
    ///
    /// # Errors
    /// Never in practice.
    pub fn set_heroic_inspiration(&self, id: &str, has: bool) -> ApiResult<CharacterSnapshot> {
        self.mutate(id, |_, d| {
            apply(d, commands::set_inspiration(&d.character.build, has));
            Ok(())
        })
    }

    /// Save a manually changed creator-defined Psionics control on this character.
    ///
    /// # Errors
    /// Rejects controls that are not declared by an active Psionic Ability or values of the wrong type.
    pub fn set_psionic_control_state(
        &self,
        id: &str,
        ability_id: &str,
        control_id: &str,
        value: Value,
    ) -> ApiResult<CharacterSnapshot> {
        self.mutate(id, |ctx, draft| {
            let derived = ctx.hub.derive(&draft.character.build);
            if !derived
                .elements
                .iter()
                .any(|element| element.element.id == ability_id)
            {
                return Err(ApiError::not_found(
                    "That Psionic Ability is not active on this character.",
                ));
            }
            let element = ctx
                .hub
                .element(ability_id)
                .ok_or_else(|| ApiError::not_found("That Psionic Ability is not installed."))?;
            if element.ty != "psionic-ability" {
                return Err(ApiError::invalid(
                    "Controls can only be changed on a Psionic Ability.",
                ));
            }
            let control = element
                .data
                .get("psionics")
                .and_then(|psionics| psionics.get("play_controls"))
                .and_then(Value::as_array)
                .and_then(|rows| {
                    rows.iter().find(|row| {
                        row.get("id").and_then(Value::as_str) == Some(control_id)
                    })
                })
                .ok_or_else(|| {
                    ApiError::not_found("That control is not defined by this ability.")
                })?;
            match control.get("kind").and_then(Value::as_str) {
                Some("tracker") => {
                    let number = value
                        .as_i64()
                        .and_then(|number| i32::try_from(number).ok())
                        .filter(|number| (-9999..=9999).contains(number))
                        .ok_or_else(|| {
                            ApiError::invalid(
                                "A tracker value must be a whole number from -9999 to 9999.",
                            )
                        })?;
                    if control
                        .get("maximum")
                        .and_then(Value::as_i64)
                        .is_some_and(|maximum| i64::from(number) > maximum)
                    {
                        return Err(ApiError::invalid(
                            "The tracker value cannot exceed its maximum.",
                        ));
                    }
                }
                Some("checkbox") if value.is_boolean() => {}
                Some("checkbox") => {
                    return Err(ApiError::invalid(
                        "A checkbox value must be true or false.",
                    ));
                }
                _ => {
                    return Err(ApiError::invalid(
                        "Only trackers and checkboxes have saved state.",
                    ));
                }
            }
            let state = draft
                .character
                .build
                .play
                .extra
                .entry("psionic_controls".to_string())
                .or_insert_with(|| json!({}));
            if !state.is_object() {
                *state = json!({});
            }
            let by_ability = state.as_object_mut().expect("object initialized");
            let controls = by_ability
                .entry(ability_id.to_string())
                .or_insert_with(|| json!({}));
            if !controls.is_object() {
                *controls = json!({});
            }
            controls
                .as_object_mut()
                .expect("object initialized")
                .insert(control_id.to_string(), value);
            Ok(())
        })
    }
    /// Replace all Weapon Mastery picks with `weapon_ids` (in slot order; fewer picks leave slots
    /// open).
    ///
    /// # Errors
    /// `requirement_failed` when the character has no mastery slots, more weapons are named than
    /// there are slots, or a weapon does not qualify; `invalid_argument` for duplicates.
    pub fn choose_weapon_masteries(
        &self,
        id: &str,
        weapon_ids: &[String],
    ) -> ApiResult<CharacterSnapshot> {
        self.mutate(id, |ctx, d| {
            let engine = &ctx.hub.engine;
            let snap = engine.derive(&d.character.build);
            let keys: Vec<SlotKey> = snap
                .slots
                .iter()
                .filter(|s| is_mastery_slot(&s.ty, &s.name))
                .map(|s| s.key.clone())
                .collect();
            if keys.is_empty() {
                return Err(ApiError::requirement(
                    "This character has no Weapon Mastery to choose.",
                ));
            }
            if weapon_ids.len() > keys.len() {
                return Err(ApiError::requirement(format!(
                    "Only {} weapons can be mastered at this level.",
                    keys.len()
                )));
            }
            let mut seen = std::collections::BTreeSet::new();
            if !weapon_ids.iter().all(|w| seen.insert(w)) {
                return Err(ApiError::invalid("Each weapon can be chosen once."));
            }
            let mut state = d.character.build.clone();
            for key in &keys {
                state = commands::clear(engine, &state, key)?.state;
            }
            // Each weapon goes to the first free slot that accepts it: the slots of different
            // classes allow different weapons (a Barbarian's melee only, a Fighter's any).
            let mut free: Vec<&SlotKey> = keys.iter().collect();
            for weapon in weapon_ids {
                let mut last = None;
                let mut placed = None;
                for (i, key) in free.iter().enumerate() {
                    match commands::select(engine, &state, key, Choice::Element(weapon.clone())) {
                        Ok(out) => {
                            placed = Some((i, out.state));
                            break;
                        }
                        Err(e) => last = Some(e),
                    }
                }
                let Some((i, next)) = placed else {
                    return Err(last.map_or_else(
                        || ApiError::requirement("No Weapon Mastery choice is left."),
                        ApiError::from,
                    ));
                };
                free.remove(i);
                state = next;
            }
            d.character.build = state;
            Ok(())
        })
    }

    /// Replace the learned Wild Shape forms.
    ///
    /// # Errors
    /// `requirement_failed` without Wild Shape, with too many forms, or for a Beast that does not
    /// fit the limits.
    pub fn set_wild_shape_forms(&self, id: &str, forms: &[String]) -> ApiResult<CharacterSnapshot> {
        self.mutate(id, |ctx, d| {
            let out = commands::set_wild_shape_forms(&ctx.hub.engine, &d.character.build, forms)?;
            apply(d, out);
            Ok(())
        })
    }

    /// Take a starting-equipment option of a class or background package.
    ///
    /// # Errors
    /// `not_found` for an unknown package, `requirement_failed` when already taken.
    pub fn choose_equipment_package(
        &self,
        id: &str,
        package: &str,
        option: &str,
    ) -> ApiResult<CharacterSnapshot> {
        self.mutate(id, |ctx, d| {
            let out = commands::choose_equipment_package(
                &ctx.hub.engine,
                &d.character.build,
                package,
                option,
            )?;
            apply(d, out);
            Ok(())
        })
    }

    fn source_character(&self, id: &str) -> ApiResult<Character> {
        match self.read(id, |_, s| Ok(s.character.clone())) {
            Ok(c) => Ok(c),
            Err(_) => {
                let path = self.character_path(id)?;
                if !path.is_file() {
                    return Err(ApiError::not_found("That character no longer exists."));
                }
                Ok(Character::load(&path)?)
            }
        }
    }

    /// What converting a 2014 character to 2024 would keep, map, drop or ask for. Nothing is saved.
    ///
    /// # Errors
    /// `not_found`, or `requirement_failed` when the character is not 2014.
    pub fn preview_convert_to_2024(&self, id: &str) -> ApiResult<ConversionPreviewDto> {
        let source = self.source_character(id)?;
        let hub = self.hub()?;
        let preview =
            convert_to_2024_with(&hub.store, &hub.engine, &source).map_err(convert_err)?;
        Ok(conversion_preview(id, &preview))
    }

    /// Save the converted copy as a new library character and open it. The original is untouched.
    ///
    /// # Errors
    /// As [`Self::preview_convert_to_2024`], plus `io_error` when the copy cannot be saved.
    pub fn apply_convert_to_2024(&self, id: &str) -> ApiResult<ConversionApplied> {
        let source = self.source_character(id)?;
        let hub = self.hub()?;
        let preview =
            convert_to_2024_with(&hub.store, &hub.engine, &source).map_err(convert_err)?;
        let mut copy = apply_conversion(&preview);
        let new = new_id();
        copy.meta.id.clone_from(&new);
        copy.meta.converted_from = Some(id.to_string());
        let path = self.character_path(&new)?;
        copy.save(&path)?;
        let snapshot = self.insert_session(&new, copy, path, false)?;
        Ok(ConversionApplied {
            new_character_id: new,
            snapshot,
        })
    }
}

fn convert_err(e: ConvertError) -> ApiError {
    ApiError::requirement(format!("{e}."))
}

#[cfg(test)]
mod psionic_resource_lifecycle_tests {
    use super::*;

    #[test]
    fn progression_uses_highest_row_at_or_below_class_level() {
        let rows = serde_json::json!([
            {"level": 1, "value": 2},
            {"level": 5, "value": 5},
            {"level": 11, "value": 9}
        ]);
        assert_eq!(progression_number(Some(&rows), 1), Some(2));
        assert_eq!(progression_number(Some(&rows), 8), Some(5));
        assert_eq!(progression_number(Some(&rows), 20), Some(9));
        assert_eq!(progression_number(Some(&rows), 0), None);
    }

    #[test]
    fn activation_cap_is_enforced_independently_of_remaining_pool() {
        assert!(validate_activation_limit(3, 3).is_ok());
        assert!(validate_activation_limit(3, 4).is_err());
        assert!(validate_activation_limit(0, 1).is_err());
        assert!(validate_activation_limit(3, 0).is_err());
    }
}
