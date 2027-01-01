//! Content-driven stage tracks. A stage is not a character or class level.
use crate::{Element, Rule};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// A track attached to an active feature, class, feat, item or other element.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Progression {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub advancement: Advancement,
    /// Class name for a class-level track. Character-level tracks do not need one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class: Option<String>,
    /// Keep the rewards of earlier stages. False makes each stage replace the previous one.
    #[serde(default = "yes")]
    pub cumulative: bool,
    pub stages: Vec<Stage>,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Advancement {
    #[default]
    Manual,
    CharacterLevel,
    ClassLevel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stage {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// Required for automatic advancement; ignored for manual/milestone tracks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub threshold: Option<u32>,
    /// Existing content element IDs that this stage grants.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub grants: Vec<String>,
    /// Optional weapon attack changes for the owning inventory instance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weapon: Option<WeaponStage>,
    /// Additional AC while this item's stage is active.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub armor_bonus: Option<i32>,
    /// Existing ordinary rules (including resource and spell rules).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rules: Vec<Rule>,
}

/// Attack-facing overrides; omitted fields inherit the preceding stage (or the base item).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeaponStage {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub damage: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub damage_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub versatile: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finesse: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub light: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub two_handed: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enhancement: Option<i32>,
}

impl WeaponStage {
    /// Clone an item's definition for display, without mutating the shared catalogue.
    pub fn applied_to(&self, base: &Element) -> Element {
        let mut el = base.clone();
        let mut set = |name: &str, value: &str| {
            if let Some(old) = el.setters.iter_mut().find(|s| s.name.eq_ignore_ascii_case(name)) {
                old.value = value.into();
            } else { el.setters.push(crate::setter::Setter::new(name, value)); }
        };
        for (name, value) in [("damage", &self.damage), ("versatile", &self.versatile), ("range", &self.range)] {
            if let Some(value) = value { set(name, value); }
        }
        if let Some(two) = self.two_handed { set("slot", if two { "twohand" } else { "onehand" }); }
        if let Some(n) = self.enhancement { set("enhancement", &n.to_string()); }
        if let Some(ty) = &self.damage_type {
            if let Some(damage) = el.setters.iter_mut().find(|s| s.name.eq_ignore_ascii_case("damage")) {
                damage.attributes.insert("type".into(), ty.clone());
            }
        }
        for (tag, value) in [("FINESSE", self.finesse), ("LIGHT", self.light), ("TWOHANDED", self.two_handed)] {
            if let Some(value) = value {
                let tag = format!("ID_INTERNAL_WEAPON_PROPERTY_{tag}");
                el.supports.retain(|s| *s != tag);
                if value { el.supports.push(tag); }
            }
        }
        el
    }
    pub fn overlay(&mut self, other: &Self) {
        macro_rules! inherit { ($($field:ident),*) => { $(if other.$field.is_some() { self.$field.clone_from(&other.$field); })* }; }
        inherit!(damage, damage_type, versatile, range, finesse, light, two_handed, enhancement);
    }
}

/// Parse and validate the data field before it can affect a character.
pub fn read(el: &Element) -> Result<Vec<Progression>, String> {
    let Some(value) = el.data.get("progressions") else {
        return Ok(Vec::new());
    };
    let tracks: Vec<Progression> =
        serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
    let mut ids = BTreeSet::new();
    for track in &tracks {
        if track.id.trim().is_empty() || track.name.trim().is_empty() || !ids.insert(&track.id) {
            return Err(
                "Progression IDs and names must be nonempty and IDs unique per element.".into(),
            );
        }
        if track.stages.is_empty() || track.stages.len() > 100 {
            return Err(format!("{} requires 1 to 100 stages.", track.name));
        }
        if track.advancement == Advancement::ClassLevel
            && !track
                .class
                .as_ref()
                .is_some_and(|c| !c.trim().is_empty() && !c.contains(['[', ']', ':']))
        {
            return Err(format!(
                "{} must name a class for class-level advancement.",
                track.name
            ));
        }
        let mut stages = BTreeSet::new();
        let mut last = 0;
        for stage in &track.stages {
            if stage.id.trim().is_empty()
                || stage.name.trim().is_empty()
                || !stages.insert(&stage.id)
            {
                return Err(format!(
                    "{}: stage IDs and names must be nonempty and IDs unique.",
                    track.name
                ));
            }
            if track.advancement != Advancement::Manual {
                let threshold = stage.threshold.unwrap_or(0);
                if threshold <= last || threshold > 50 {
                    return Err(format!(
                        "{}: automatic stage thresholds must increase in the range 1–50.",
                        track.name
                    ));
                }
                last = threshold;
            }
            if stage.armor_bonus.is_some_and(|n| !(-30..=30).contains(&n)) {
                return Err(format!("{}: armor bonus must be between -30 and 30.", track.name));
            }
            if let Some(weapon) = &stage.weapon {
                if weapon.enhancement.is_some_and(|n| !(-30..=30).contains(&n)) {
                    return Err(format!("{}: weapon enhancement must be between -30 and 30.", track.name));
                }
                for dice in [&weapon.damage, &weapon.versatile].into_iter().flatten() {
                    if !dice.split_once('d').is_some_and(|(n,d)| n.parse::<u32>().is_ok_and(|v| v > 0 && v <= 100) && d.parse::<u32>().is_ok_and(|v| v > 0 && v <= 100)) {
                        return Err(format!("{}: weapon damage must be dice such as 2d6.", track.name));
                    }
                }
            }
            if stage.grants.iter().any(|g| g.trim().is_empty()) {
                return Err(format!(
                    "{}: stage grants must name a content ID.",
                    track.name
                ));
            }
        }
    }
    Ok(tracks)
}
