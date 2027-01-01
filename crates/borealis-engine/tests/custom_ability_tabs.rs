//! Independent content-defined ability catalogs share the ordinary resource lifecycle.
mod common;

use borealis_content::{ContentFile, ContentStoreBuilder, PackOrigin};
use borealis_engine::{added_picks::AddedKind, commands, Engine};
use common::{class, Hero, RACE_HUMAN};
use serde_json::json;

#[test]
fn two_catalogs_are_independent_and_use_configured_resources() {
    let class_id = class("Fighter");
    let core = common::core_pack_dir();
    let srd = common::srd51_pack_dir();
    let base = ContentStoreBuilder::new()
        .add_pack_dir(&core)
        .unwrap()
        .add_pack_dir(&srd)
        .unwrap()
        .build();
    let mut fighter = base.element(&class_id).unwrap().clone();
    fighter.data.insert(
        "ability_tabs".into(),
        json!([
            {"id":"techniques","label":"Techniques","resource_id":"focus",
             "resource_tracking":{"mode":"points_with_limit","points":{
               "name":"Focus","maximum":[{"level":1,"value":4},{"level":3,"value":8}],
               "spend_limit":[{"level":1,"value":2},{"level":3,"value":4}],
               "recovery":"short_rest"
             }}},
            {"id":"rituals","label":"Rituals","resource_id":"ritual-dice",
             "resource_tracking":{"mode":"scaling_dice","scaling_dice":{
               "progression":[{"level":1,"value":"d20"}],
               "pool_enabled":true,"pool_count":[{"level":1,"value":3}],
               "recovery":"long_rest"
             }}}
        ]),
    );
    fighter.rules.push(
        serde_json::from_value(json!({
            "kind":"select","type":"Custom Ability","name":"Technique","ability_tab":"techniques"
        }))
        .unwrap(),
    );
    let mut file: ContentFile = serde_json::from_value(json!({
        "format":"borealis-content/1","ruleset":"dnd2014","elements":[
          {"id":"ID_TEST_TECHNIQUE","name":"Technique","type":"Custom Ability","source":"Test",
            "data":{"ability":{"tab":"techniques"}}},
          {"id":"ID_TEST_RITUAL","name":"Ritual","type":"Custom Ability","source":"Test",
            "data":{"ability":{"tab":"rituals"}}},
          {"id":"ID_TEST_LOCKED","name":"Locked","type":"Custom Ability","source":"Test",
            "data":{"ability":{"tab":"locked"}}}
        ]
    }))
    .unwrap();
    file.overrides.push(fighter);
    let store = ContentStoreBuilder::new()
        .add_pack_dir(&core)
        .unwrap()
        .add_pack_dir(&srd)
        .unwrap()
        .add_file("ability-tabs.json", PackOrigin::Custom, file)
        .build();
    let engine = Engine::new(&store);
    let mut hero = Hero::new(&engine, true);
    hero.race_class(RACE_HUMAN, &class_id);
    let snap = hero.snap();
    let slot = snap
        .slots
        .iter()
        .find(|slot| slot.ability_tab.as_deref() == Some("techniques"))
        .expect("custom catalog slot");
    assert!(slot.options.iter().any(|o| o.id == "ID_TEST_TECHNIQUE"));
    assert!(!slot.options.iter().any(|o| o.id == "ID_TEST_RITUAL"));
    let options = engine.added_pick_options(&hero.s, AddedKind::CustomAbility, None);
    assert!(options.iter().any(|o| o.id == "ID_TEST_TECHNIQUE"));
    assert!(options.iter().any(|o| o.id == "ID_TEST_RITUAL"));
    assert!(!options.iter().any(|o| o.id == "ID_TEST_LOCKED"));
    hero.s = commands::add_pick(
        &engine,
        &hero.s,
        AddedKind::CustomAbility,
        "ID_TEST_RITUAL",
        None,
    )
    .unwrap()
    .state;
    assert!(hero
        .snap()
        .added_picks
        .iter()
        .any(|p| p.element.id == "ID_TEST_RITUAL"
            && p.applied
            && p.ability_tab.as_deref() == Some("rituals")));
    let focus = snap.resources.iter().find(|r| r.id == "focus").unwrap();
    assert_eq!((focus.max, focus.max_per_activation), (4, Some(2)));
    assert!(commands::spend_resource(&engine, &hero.s, "focus", 3).is_err());
    hero.s = commands::spend_resource(&engine, &hero.s, "focus", 2)
        .unwrap()
        .state;
    hero.s = commands::spend_resource(&engine, &hero.s, "ritual-dice", 1)
        .unwrap()
        .state;
    hero.level_to(3);
    let snap = hero.snap();
    let focus = snap.resources.iter().find(|r| r.id == "focus").unwrap();
    assert_eq!(
        (focus.max, focus.current, focus.max_per_activation),
        (8, 6, Some(4))
    );
    hero.s = commands::short_rest(&engine, &hero.s).unwrap().state;
    let snap = hero.snap();
    assert_eq!(
        snap.resources
            .iter()
            .find(|r| r.id == "focus")
            .unwrap()
            .current,
        8
    );
    assert_eq!(
        snap.resources
            .iter()
            .find(|r| r.id == "ritual-dice")
            .unwrap()
            .current,
        2
    );
}
