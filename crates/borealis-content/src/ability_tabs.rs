//! Content-defined ability catalogs. Legacy Psionics fields are read as one compatibility catalog.
use crate::Element;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A tab unlocked by an active element. IDs are stable content keys, not UI labels.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AbilityTab {
    pub id: String,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resource_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resource_tracking: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_progression: Option<Value>,
}

/// Read tabs declared by this element, without modifying the original content.
#[must_use]
pub fn tabs(element: &Element) -> Vec<AbilityTab> {
    let mut tabs: Vec<AbilityTab> = element
        .data
        .get("ability_tabs")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|entry| serde_json::from_value::<AbilityTab>(entry.clone()).ok())
        .filter(|tab| !tab.id.trim().is_empty() && !tab.label.trim().is_empty())
        .collect();
    if element.gives_psionics && !tabs.iter().any(|t| t.id == "psionics") {
        let legacy = element.data.get("psionics");
        tabs.push(AbilityTab {
            id: "psionics".into(),
            label: "Psionics".into(),
            resource_id: Some(format!("psionics:{}", element.id)),
            resource_tracking: legacy.and_then(|p| p.get("resource_tracking")).cloned(),
            order_progression: legacy.and_then(|p| p.get("order_progression")).cloned(),
        });
    }
    tabs
}

/// The tab that owns an ability, including compatibility with legacy packs.
#[must_use]
pub fn ability_tab(element: &Element) -> Option<&str> {
    match element.ty.as_str() {
        "Custom Ability" => element
            .data
            .get("ability")?
            .get("tab")?
            .as_str()
            .filter(|id| !id.trim().is_empty()),
        "Psionic Ability" | "psionic-ability" => Some("psionics"),
        _ => None,
    }
}

/// Generic ability metadata; old content is read without rewriting it.
#[must_use]
pub fn metadata(element: &Element) -> Option<&Value> {
    match element.ty.as_str() {
        "Custom Ability" => element.data.get("ability"),
        "Psionic Ability" | "psionic-ability" => element.data.get("psionics"),
        _ => None,
    }
}

/// A declared resource key or an opaque generated key, stable across changes of label.
#[must_use]
pub fn resource_id(element: &Element, tab: &AbilityTab) -> String {
    tab.resource_id
        .as_deref()
        .filter(|id| !id.trim().is_empty())
        .map_or_else(
            || format!("ability:{}:{}", element.id, tab.id),
            str::to_string,
        )
}
