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
    let key = format!("item-resource:{uid}:wand-charges");
    let s = commands::spend_spell_resource(&e, &s, &key, "ID_T_SPELL_ETA", 3, 2)
        .unwrap()
        .state;
    assert_eq!(
        e.derive(&s)
            .resources
            .iter()
            .find(|r| r.id == key)
            .unwrap()
            .current,
        2
    );
}

#[test]
fn custom_ability_tab_and_spellcasting_share_pool_and_recovery() {
    let mut entries = content();
    entries[0]["data"] = json!({
        "ability_tabs": [
            {"id":"techniques","label":"Techniques","resource_id":"focus",
             "resource_tracking":{"mode":"points_with_limit","points":{
               "name":"Focus","maximum":[{"level":1,"value":6}],
               "spend_limit":[{"level":1,"value":3}],
               "recovery":"short_rest"
             }}},
            {"id":"dice","label":"Dice","resource_id":"dice",
             "resource_tracking":{"mode":"scaling_dice","scaling_dice":{
               "progression":[{"level":1,"value":"2d20"}],
               "cost_per_roll":2,"pool_enabled":true,
               "pool_count":[{"level":1,"value":5}],"recovery":"long_rest"
             }}}
        ],
        "spell_casting_resources": [{
            "resource_id":"focus","spellcasting":"Other Spells",
            "spell_ids":["ID_T_SPELL_ETA"],"costs":{"2":2,"3":3,"4":4}
        }]
    });
    let e = engine_with(entries);
    let mut s = adept(&e);
    let pool = |s: &CharacterState, id: &str| {
        e.derive(s).resources.into_iter().find(|r| r.id == id).unwrap().current
    };
    assert_eq!((pool(&s, "focus"), pool(&s, "dice")), (6,5));
    let snap = e.derive(&s);
    assert_eq!(snap.resources.iter().find(|r| r.id == "dice").unwrap().max_per_activation, Some(2));
    assert!(commands::spend_spell_resource(&e,&s,"focus","ID_T_SPELL_ETA",4,4).is_err(), "activation cap applies to casting too");
    assert!(commands::spend_spell_resource(&e,&s,"focus","ID_T_SPELL_KAPPA",3,3).is_err(), "unacquired spell cannot use pool");
    assert!(commands::spend_spell_resource(&e,&s,"focus","ID_T_SPELL_ETA",3,2).is_err(), "cannot forge cost");
    s = commands::spend_resource(&e,&s,"focus",2).unwrap().state;
    s = commands::spend_resource(&e,&s,"dice",2).unwrap().state;
    let slots = s.play.spell_slots_used.clone();
    let pact = s.play.pact_slots_used;
    s = commands::spend_spell_resource(&e,&s,"focus","ID_T_SPELL_ETA",3,3).unwrap().state;
    assert_eq!((pool(&s,"focus"),pool(&s,"dice")), (1,3));
    assert_eq!(s.play.spell_slots_used, slots);
    assert_eq!(s.play.pact_slots_used, pact);
    assert!(commands::spend_spell_resource(&e,&s,"focus","ID_T_SPELL_ETA",2,2).is_err(), "not enough shared points");
    let persisted = serde_json::to_string(&s).unwrap();
    s = serde_json::from_str(&persisted).unwrap();
    assert_eq!((pool(&s,"focus"),pool(&s,"dice")), (1,3));
    s = commands::short_rest(&e,&s).unwrap().state;
    assert_eq!((pool(&s,"focus"),pool(&s,"dice")), (6,3));
    s = commands::long_rest(&e,&s).unwrap().state;
    assert_eq!((pool(&s,"focus"),pool(&s,"dice")), (6,5));
}

#[test]
fn duplicate_item_charges_are_independent() {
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
    let s = commands::add_item(&e, &s, "ID_T_RESONANT_WAND", 1).unwrap().state;
    let uid2 = s.inventory.items.last().unwrap().uid.clone();
    let s = commands::equip(&e, &s, &uid2, None).unwrap().state;
    assert_ne!(uid, uid2);
    assert_eq!(s.inventory.items.iter().filter(|i| i.item == "ID_T_RESONANT_WAND" && i.equipped.is_some()).count(), 2);
    let key1 = format!("item-resource:{uid}:wand-charges");
    let key2 = format!("item-resource:{uid2}:wand-charges");
    let pool = |s: &CharacterState, key: &str| e.derive(s).resources.into_iter()
        .find(|r| r.id == key).unwrap().current;
    assert_eq!((pool(&s,&key1),pool(&s,&key2)), (4,4));
    // Legacy saved counter is assigned to the first copy, not duplicated.
    let mut s = s;
    s.play.resources_used.insert("wand-charges".into(),1);
    assert_eq!((pool(&s,&key1),pool(&s,&key2)), (3,4));
    let s = commands::spend_spell_resource(&e, &s, &key1, "ID_T_SPELL_ETA", 3, 2).unwrap().state;
    assert_eq!((pool(&s,&key1),pool(&s,&key2)), (1,4));
    assert!(!s.play.resources_used.contains_key("wand-charges"));
    assert!(commands::spend_spell_resource(&e, &s, &key1, "ID_T_SPELL_ETA", 3, 2).is_err());
    let s = commands::spend_spell_resource(&e, &s, &key2, "ID_T_SPELL_ETA", 3, 2).unwrap().state;
    assert_eq!((pool(&s,&key1),pool(&s,&key2)), (1,2));
    let s = serde_json::from_str::<CharacterState>(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!((pool(&s,&key1),pool(&s,&key2)), (1,2));
    let s = commands::long_rest(&e,&s).unwrap().state;
    assert_eq!((pool(&s,&key1),pool(&s,&key2)), (4,4));
    let s = commands::spend_spell_resource(&e, &s, &key2, "ID_T_SPELL_ETA", 3, 2).unwrap().state;
    let s = commands::remove_item(&e,&s,&uid2).unwrap().state;
    assert!(!s.play.resources_used.contains_key(&key2));
    assert!(commands::spend_spell_resource(&e,&s,&key2,"ID_T_SPELL_ETA",3,2).is_err());
}
