//! Compile authored tracks into the existing grant and selection engine.
use super::{parse_rule, UElem, Universe};
use crate::diag::{Diagnostic, Severity};
use borealis_content::progressions::{self, Advancement, Progression};
use borealis_content::rules::{GrantRule, SelectRule};
use borealis_content::setter::Setter;
use borealis_content::{Element, Rule};
use std::sync::Arc;

pub const STAGE_TYPE: &str = "Progression Stage";

// Hex encoding keeps arbitrary authored IDs distinct and safe in requirements and supports.
fn token(id: &str) -> String {
    id.as_bytes().iter().map(|b| format!("{b:02X}")).collect()
}
fn track_token(owner: &str, track: &str) -> String {
    format!("{}_{}", token(owner), token(track))
}
fn gate(track: &Progression, n: u32) -> String {
    match track.advancement {
        Advancement::CharacterLevel => format!("[character:{n}]"),
        Advancement::ClassLevel => format!(
            "[{}:{n}]",
            track
                .class
                .as_deref()
                .unwrap_or_default()
                .trim()
                .to_lowercase()
        ),
        Advancement::Manual => String::new(),
    }
}

impl Universe {
    pub(super) fn add_progression_stages(&mut self) {
        let original_count = self.elems.len();
        for i in 0..original_count {
            let owner = &self.elems[i];
            let tracks = match progressions::read(&owner.el) {
                Ok(tracks) => tracks,
                Err(msg) => {
                    self.diagnostics.push(
                        Diagnostic::new("content.invalid_progression", Severity::Warning, msg)
                            .at(owner.el.id.clone()),
                    );
                    continue;
                }
            };
            if tracks.is_empty() {
                continue;
            }
            let mut new_rules = Vec::new();
            let mut generated = Vec::new();
            for track in tracks {
                let key = track_token(&owner.el.id, &track.id);
                let support = format!("BOREALIS_PROGRESSION_{key}");
                let mut ids = Vec::new();
                for (index, stage) in track.stages.iter().enumerate() {
                    let id = format!("ID_BOREALIS_PROGRESSION_STAGE_{key}_{}", token(&stage.id));
                    let mut el = Element::new(&id, &stage.name, STAGE_TYPE, &owner.el.source);
                    el.ruleset = owner.el.ruleset;
                    el.description.clone_from(&stage.description);
                    el.supports.push(support.clone());
                    // Separate inventory instances must be able to choose the same stage.
                    el.setters.push(Setter::new("allow duplicate", "true"));
                    el.data
                        .insert("repeatable".into(), serde_json::Value::Bool(true));
                    let start = if track.cumulative { 0 } else { index };
                    let mut weapon = progressions::WeaponStage::default();
                    let mut armor_bonus = None;
                    for earlier in &track.stages[start..=index] {
                        if earlier.armor_bonus.is_some() { armor_bonus = earlier.armor_bonus; }
                        if let Some(overrides) = &earlier.weapon {
                            weapon.overlay(overrides);
                        }
                        el.rules.extend(earlier.grants.iter().map(|id| {
                            Rule::Grant(GrantRule {
                                id: id.clone(),
                                ..GrantRule::default()
                            })
                        }));
                        el.rules.extend(earlier.rules.iter().cloned());
                    }
                    if let Some(bonus) = armor_bonus {
                        if matches!(owner.el.ty.as_str(), "Armor" | "Magic Item" | "Weapon" | "Item") {
                            el.rules.push(Rule::Stat(borealis_content::rules::StatRule {
                                name: "ac:misc".into(), value: bonus.to_string(), ..Default::default()
                            }));
                        }
                    }
                    if weapon != progressions::WeaponStage::default() {
                        el.data.insert("progression_weapon".into(), serde_json::to_value(&weapon).expect("serializable weapon stage"));
                    }
                    let mut u =
                        UElem::build(el, 0, true, owner.edition.clone(), vec![support.clone()]);
                    u.user_edition_book.clone_from(&owner.user_edition_book);
                    generated.push(u);
                    ids.push(id);
                }
                match track.advancement {
                    Advancement::Manual => {
                        new_rules.push(Rule::Select(SelectRule {
                            ty: STAGE_TYPE.into(),
                            name: track.name.clone(),
                            supports: Some(support),
                            default_id: ids.first().cloned(),
                            ..SelectRule::default()
                        }));
                    }
                    _ => {
                        for (index, id) in ids.into_iter().enumerate() {
                            let threshold = track.stages[index].threshold.unwrap_or(1);
                            let mut req = gate(&track, threshold);
                            if let Some(next) =
                                track.stages.get(index + 1).and_then(|s| s.threshold)
                            {
                                req.push_str(&format!("&&!{}", gate(&track, next)));
                            }
                            new_rules.push(Rule::Grant(GrantRule {
                                id,
                                requirements: Some(req),
                                ..GrantRule::default()
                            }));
                        }
                    }
                }
            }
            // Do not alter existing rule indexes. Mark the transformed owner so reuse does not
            // take an already-compiled owner and append the progression rules twice.
            let owner = &mut self.elems[i];
            let parsed = Arc::make_mut(&mut owner.rules);
            for rule in &new_rules {
                parsed.push(parse_rule(rule, &owner.el.id, &owner.el.name));
            }
            Arc::make_mut(&mut owner.el).rules.extend(new_rules);
            owner.touched = true;
            for stage in generated {
                if self.get(&stage.el.id).is_none() {
                    self.push(stage);
                }
            }
        }
    }
}
