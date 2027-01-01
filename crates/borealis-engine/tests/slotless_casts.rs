//! Granted spells cast without a slot (`grant_spell`): limited free casts at a raised slot level
//! (`cast_level`), casts paid with resource points (`resource_cost`), and the at-will and
//! ritual-only modes, on synthetic content.

use borealis_content::{ContentFile, ContentStoreBuilder, PackOrigin, Ruleset};
use borealis_engine::commands::{self, slot_key};
use borealis_engine::state::{CharacterState, Choice};
use borealis_engine::Engine;
use serde_json::{json, Value};
use std::path::Path;

fn engine_with(elements: Vec<Value>) -> Engine {
    let core = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/core");
    let file: ContentFile = serde_json::from_value(
        json!({"format": "borealis-content/1", "ruleset": "dnd2024", "elements": elements}),
    )
    .expect("synthetic content");
    let store = ContentStoreBuilder::new()
        .add_pack_dir(&core)
        .expect("core pack")
        .add_file("synthetic.json", PackOrigin::Core, file)
        .build();
    Engine::new(&store)
}

fn spell(id: &str, name: &str, level: u32) -> Value {
    json!({"id": id, "name": name, "type": "Spell", "source": "Test", "supports": ["Other", level.to_string()],
           "setters": [{"name": "level", "value": level.to_string()}]})
}

/// A class whose level 1 feature grants four spells, each cast a different slotless way.
fn content() -> Vec<Value> {
    vec![
        json!({"id": "ID_T_ADEPT", "name": "Adept", "type": "Class", "source": "Test",
        "setters": [{"name": "hd", "value": "d8"}],
        "rules": [{"kind": "grant", "id": "ID_T_ADEPT_GIFTS", "type": "Class Feature"}]}),
        json!({"id": "ID_T_ADEPT_GIFTS", "name": "Adept Gifts", "type": "Class Feature", "source": "Test",
        "rules": [
            {"kind": "resource", "id": "glimmer", "name": "Glimmer", "max": {"type": "fixed", "value": 4},
             "recharge": ["long_rest"]},
            {"kind": "grant_spell", "spell": "ID_T_SPELL_ZETA", "mode": "always_prepared",
             "free_cast": {"uses": 1, "recharge": "long_rest"}, "cast_level": 3},
            {"kind": "grant_spell", "spell": "ID_T_SPELL_ETA", "mode": "always_prepared",
             "resource_cost": {"resource": "glimmer", "cost": 2}},
            {"kind": "grant_spell", "spell": "ID_T_SPELL_THETA", "mode": "at_will_no_slot"},
            {"kind": "grant_spell", "spell": "ID_T_SPELL_IOTA", "mode": "ritual_only"},
            {"kind": "grant_spell", "spell": "ID_T_SPELL_KAPPA", "mode": "always_prepared",
             "resource_cost": {"resource": "glimmer", "cost": 1}, "level": 5}
        ]}),
        spell("ID_T_SPELL_ZETA", "Zeta", 1),
        spell("ID_T_SPELL_ETA", "Eta", 2),
        spell("ID_T_SPELL_THETA", "Theta", 1),
        spell("ID_T_SPELL_IOTA", "Iota", 1),
        spell("ID_T_SPELL_KAPPA", "Kappa", 3),
    ]
}

fn adept(e: &Engine) -> CharacterState {
    let s = commands::new_character(e, Ruleset::Dnd2024);
    let snap = e.derive(&s);
    let key = slot_key(&snap, "ID_LEVEL_1", "Class", 1).expect("class slot");
    commands::select(e, &s, &key, Choice::Element("ID_T_ADEPT".into()))
        .expect("class")
        .state
}

#[test]
fn slotless_grant_fields_are_read_without_diagnostics() {
    let e = engine_with(content());
    let snap = e.derive(&adept(&e));
    let loud: Vec<_> = snap
        .diagnostics
        .iter()
        .filter(|d| d.code.starts_with("content.unknown_rule"))
        .map(|d| d.message.clone())
        .collect();
    assert!(loud.is_empty(), "{loud:?}");
}

#[test]
fn a_free_cast_reports_its_raised_slot_level() {
    let e = engine_with(content());
    let snap = e.derive(&adept(&e));
    let zeta = snap
        .free_casts
        .iter()
        .find(|f| f.spell == "ID_T_SPELL_ZETA")
        .expect("free cast");
    assert_eq!(
        (zeta.uses, zeta.recharge.as_str(), zeta.cast_level),
        (Some(1), "long_rest", Some(3))
    );
    assert_eq!(
        snap.free_casts.len(),
        1,
        "only the limited grant has free casts"
    );
}

#[test]
fn a_spell_paid_with_resource_points_is_a_resource_cost_named_as_the_spell() {
    let e = engine_with(content());
    let snap = e.derive(&adept(&e));
    let costs: Vec<_> = snap
        .resource_costs
        .iter()
        .map(|c| (c.option.as_str(), c.resource.as_str(), c.cost))
        .collect();
    assert_eq!(
        costs,
        vec![("Eta", "glimmer", 2)],
        "a cost of a grant that is not live yet (level 5) is not listed"
    );
}

#[test]
fn configured_resource_prices_are_spell_specific_and_validate_casts() {
    let mut entries = content();
    entries[1]["data"] = json!({"spell_casting_resources": [{
        "resource_id": "glimmer", "spellcasting": "Other Spells",
        "spell_ids": ["ID_T_SPELL_ETA"], "costs": {"1": 1, "2": 2, "3": 3}
    }]});
    let e = engine_with(entries);
    let s = adept(&e);
    let snap = e.derive(&s);
    let choices: Vec<_> = snap
        .spell_resource_casts
        .iter()
        .map(|x| (x.spell.as_str(), x.level, x.cost))
        .collect();
    assert_eq!(
        choices,
        vec![("ID_T_SPELL_ETA", 2, 2), ("ID_T_SPELL_ETA", 3, 3)]
    );
    assert!(commands::spend_spell_resource(&e, &s, "glimmer", "ID_T_SPELL_ETA", 3, 1).is_err());
    assert!(commands::spend_spell_resource(&e, &s, "glimmer", "ID_T_SPELL_THETA", 2, 2).is_err());
    let s = commands::spend_spell_resource(&e, &s, "glimmer", "ID_T_SPELL_ETA", 3, 3)
        .unwrap()
        .state;
    assert_eq!(
        e.derive(&s)
            .resources
            .iter()
            .find(|r| r.id == "glimmer")
            .unwrap()
            .current,
        1
    );
    assert!(commands::spend_spell_resource(&e, &s, "glimmer", "ID_T_SPELL_ETA", 2, 2).is_err());
}

#[test]
fn an_equipped_item_can_pay_its_own_spell_casting_costs() {
    let mut entries = content();
    entries.push(json!({
        "id": "ID_T_RESONANT_WAND", "name": "Resonant Wand", "type": "Magic Item", "source": "Test",
        "setters": [{"name":"category", "value":"Wondrous Items"}, {"name":"slot", "value":"wondrous"}],
        "rules": [
            {"kind":"resource", "id":"wand-charges", "name":"Wand charges", "max":{"type":"fixed", "value":4}, "recharge":["long_rest"]},
            {"kind":"grant_spell", "spell":"ID_T_SPELL_ETA", "mode":"always_prepared"}
        ],
        "data": {"spell_casting_resources":[{"resource_id":"wand-charges", "costs":{"2":1, "3":2}}]}
    }));
    let e = engine_with(entries);
    let s = adept(&e);
    let s = commands::add_item(&e, &s, "ID_T_RESONANT_WAND", 1)
        .unwrap()
        .state;
    let uid = s.inventory.items.last().unwrap().uid.clone();
    assert!(e.derive(&s).spell_resource_casts.is_empty());
    let s = commands::equip(&e, &s, &uid, None).unwrap().state;
    let snap = e.derive(&s);
    assert!(snap
        .spell_resource_casts
        .iter()
        .any(|x| x.caster == "Resonant Wand"
            && x.spell == "ID_T_SPELL_ETA"
            && x.level == 3
            && x.cost == 2));
    let s = commands::spend_spell_resource(&e, &s, "wand-charges", "ID_T_SPELL_ETA", 3, 2)
        .unwrap()
        .state;
    assert_eq!(
        e.derive(&s)
            .resources
            .iter()
            .find(|r| r.id == "wand-charges")
            .unwrap()
            .current,
        2
    );
}
