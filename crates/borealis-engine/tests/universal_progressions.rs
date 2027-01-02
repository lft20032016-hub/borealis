use borealis_content::{ContentFile, ContentStoreBuilder, PackOrigin, Ruleset};
use borealis_engine::state::{Choice, EquipSlot};
use borealis_engine::{commands, Engine};
use serde_json::json;
use std::path::Path;

const MANUAL: &str = "ID_TEST_MANUAL_PROGRESS";
const DUAL: &str = "ID_TEST_DUAL_PROGRESS";
const AUTO: &str = "ID_TEST_AUTO_PROGRESS";
const RING: &str = "ID_TEST_EVOLVING_RING";
const SWORD: &str = "ID_TEST_EVOLVING_SWORD";
const CLASS_AUTO: &str = "ID_TEST_CLASS_PROGRESS";

fn engine() -> Engine {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    let track = |advancement: &str, cumulative: bool| {
        json!({
            "id":"growth", "name":"Growth", "advancement":advancement, "cumulative":cumulative,
            "stages":[
                {"id":"one","name":"First","threshold":1,"grants":["ID_TEST_STAGE_ONE"]},
                {"id":"two","name":"Second","threshold":3,"rules":[{"kind":"stat","name":"strength","value":"3"}]}
            ]
        })
    };
    let mut transformation = track("manual", true);
    transformation["id"] = json!("transformation");
    transformation["name"] = json!("Transformation");
    let mut job = track("manual", false);
    job["id"] = json!("job");
    job["name"] = json!("Job");
    let mut class_track = track("class_level", false);
    class_track["class"] = json!("Wizard");
    let file: ContentFile = serde_json::from_value(json!({
        "format":"borealis-content/1","elements":[
            {"id":"ID_TEST_STAGE_ONE","name":"First reward","type":"Class Feature","source":"Internal",
                "rules":[{"kind":"stat","name":"strength","value":"1"}]},
            {"id":MANUAL,"name":"Manual growth","type":"Option","source":"Internal",
                "data":{"progressions":[track("manual", true)]}},
            {"id":DUAL,"name":"Independent tracks","type":"Option","source":"Internal",
                "data":{"progressions":[transformation, job]}},
            {"id":AUTO,"name":"Automatic growth","type":"Option","source":"Internal",
                "data":{"progressions":[track("character_level", false)]}},
            {"id":CLASS_AUTO,"name":"Class growth","type":"Option","source":"Internal",
                "data":{"progressions":[class_track]}},
            {"id":SWORD,"name":"Evolving sword","type":"Weapon","source":"Internal",
                "supports":["ID_INTERNAL_WEAPON_CATEGORY_MARTIAL_MELEE"],
                "setters":[{"name":"category","value":"Weapons"},{"name":"slot","value":"onehand"},{"name":"damage","value":"1d6","attributes":{"type":"slashing"}}],
                "data":{"progressions":[{"id":"weapon","name":"Weapon growth","stages":[{"id":"base","name":"Base"},{"id":"evolved","name":"Evolved","weapon":{"damage":"2d8","damage_type":"fire","finesse":true,"enhancement":2,"two_handed":true},"armor_bonus":2}]}]}},
            {"id":RING,"name":"Evolving ring","type":"Magic Item","source":"Internal",
                "setters":[{"name":"category","value":"Rings"},{"name":"slot","value":"ring"},{"name":"type","value":"Ring"}],
                "data":{"progressions":[track("manual", false)]}}
        ]
    })).unwrap();
    let store = ContentStoreBuilder::new()
        .add_pack_dir(&root.join("core"))
        .unwrap()
        .add_pack_dir(&root.join("srd-5.1"))
        .unwrap()
        .add_pack_dir(&root.join("srd-5.2.1"))
        .unwrap()
        .add_file("universal-progressions.json", PackOrigin::Custom, file)
        .build();
    Engine::new(&store)
}

#[test]
fn manual_stages_accumulate_rewards_without_changing_character_level() {
    let e = engine();
    let original = commands::new_character(&e, Ruleset::Dnd2014);
    let mut state = commands::set_option(&e, &original, MANUAL, true)
        .unwrap()
        .state;
    let before = e.derive(&state);
    let key = commands::slot_key(&before, MANUAL, "Growth", 1).expect("stage picker");
    let slot = before.slots.iter().find(|s| s.key == key).unwrap();
    assert_eq!(slot.options.len(), 2);
    let pick = |name: &str| {
        Choice::Element(
            slot.options
                .iter()
                .find(|o| o.name == name)
                .unwrap()
                .id
                .clone(),
        )
    };
    state = commands::select(&e, &state, &key, pick("First"))
        .unwrap()
        .state;
    assert_eq!(e.derive(&state).abilities[0].additional, 1);
    state = commands::select(&e, &state, &key, pick("Second"))
        .unwrap()
        .state;
    let current = e.derive(&state);
    assert_eq!(current.abilities[0].additional, 4);
    assert_eq!(current.level, before.level);
    assert_eq!(current.proficiency_bonus, before.proficiency_bonus);
    // These choices live in the same serialized character state as ordinary picks.
    let saved = serde_json::to_string(&state).unwrap();
    let restored = serde_json::from_str(&saved).unwrap();
    assert_eq!(e.derive(&restored).abilities[0].additional, 4);
}

#[test]
fn automatic_stages_replace_and_revert_in_both_editions() {
    let e = engine();
    for ruleset in [Ruleset::Dnd2014, Ruleset::Dnd2024] {
        let s = commands::new_character(&e, ruleset);
        let mut s = commands::set_option(&e, &s, AUTO, true).unwrap().state;
        assert_eq!(e.derive(&s).abilities[0].additional, 1);
        for _ in 0..2 {
            s = commands::level_up_main(&e, &s, None).unwrap().state;
        }
        assert_eq!(e.derive(&s).abilities[0].additional, 3);
        s = commands::level_down(&e, &s).unwrap().state;
        assert_eq!(e.derive(&s).abilities[0].additional, 1);
    }
}

#[test]
fn named_class_level_is_not_character_level() {
    let e = engine();
    let s = commands::new_character(&e, Ruleset::Dnd2014);
    let mut s = commands::set_option(&e, &s, CLASS_AUTO, true)
        .unwrap()
        .state;
    let snap = e.derive(&s);
    let class = commands::slot_key(&snap, "ID_LEVEL_1", "Class", 1).unwrap();
    s = commands::select(
        &e,
        &s,
        &class,
        Choice::Element("ID_WOTC_PHB_CLASS_WIZARD".into()),
    )
    .unwrap()
    .state;
    assert_eq!(e.derive(&s).abilities[0].additional, 1);
    for _ in 0..2 {
        s = commands::level_up_main(&e, &s, None).unwrap().state;
    }
    assert_eq!(e.derive(&s).abilities[0].additional, 3);
}

#[test]
fn equipped_item_stage_persists_through_unequip_and_reequip() {
    let e = engine();
    let mut s = commands::new_character(&e, Ruleset::Dnd2014);
    s = commands::add_item(&e, &s, RING, 1).unwrap().state;
    let uid = s.inventory.items.last().unwrap().uid.clone();
    s = commands::equip(&e, &s, &uid, Some(EquipSlot::Worn))
        .unwrap()
        .state;
    let snap = e.derive(&s);
    let picker = snap
        .slots
        .iter()
        .find(|slot| slot.owner.id == RING && slot.name == "Growth")
        .unwrap();
    assert_eq!(picker.key.instance.as_deref(), Some(uid.as_str()));
    let choice = Choice::Element(
        picker
            .options
            .iter()
            .find(|o| o.name == "Second")
            .unwrap()
            .id
            .clone(),
    );
    s = commands::select(&e, &s, &picker.key, choice).unwrap().state;
    assert_eq!(e.derive(&s).abilities[0].additional, 3);
    s = commands::unequip(&e, &s, &uid).unwrap().state;
    assert_eq!(e.derive(&s).abilities[0].additional, 0);
    s = commands::equip(&e, &s, &uid, Some(EquipSlot::Worn))
        .unwrap()
        .state;
    assert_eq!(e.derive(&s).abilities[0].additional, 3);
}

#[test]
fn weapon_evolution_changes_only_the_selected_inventory_instance() {
    let e = engine();
    let mut s = commands::new_character(&e, Ruleset::Dnd2014);
    s = commands::add_item(&e, &s, SWORD, 1).unwrap().state;
    let uid = s.inventory.items.last().unwrap().uid.clone();
    s = commands::equip(&e, &s, &uid, Some(EquipSlot::PrimaryHand)).unwrap().state;
    s = commands::add_item(&e, &s, "ID_WOTC_PHB_WEAPON_DAGGER", 1).unwrap().state;
    let off = s.inventory.items.last().unwrap().uid.clone();
    s = commands::equip(&e, &s, &off, Some(EquipSlot::SecondaryHand)).unwrap().state;
    let snap = e.derive(&s);
    let old_attack = snap.attacks.iter().find(|a| a.uid == uid).unwrap().attack;
    let old_ac = snap.armor_class;
    assert!(snap.attacks.iter().find(|a| a.uid == uid).unwrap().damage.contains("1d6"));
    let slot = snap.slots.iter().find(|s| s.name == "Weapon growth").unwrap();
    let choice = Choice::Element(slot.options.iter().find(|o| o.name == "Evolved").unwrap().id.clone());
    s = commands::select(&e, &s, &slot.key, choice).unwrap().state;
    let snap = e.derive(&s);
    let damage = &snap.attacks.iter().find(|a| a.uid == uid).unwrap().damage;
    assert!(damage.contains("2d8") && damage.contains("fire"), "{damage}");
    assert_eq!(snap.attacks.iter().find(|a| a.uid == uid).unwrap().attack, old_attack + 2);
    assert_eq!(snap.armor_class, old_ac + 2);
    assert_eq!(s.inventory.items.iter().find(|i| i.uid == off).unwrap().equipped, None);
    let staged = snap.inventory.items.iter().find(|i| i.uid == uid).unwrap();
    assert_eq!(staged.weapon_stage.two_handed, Some(true));
}

#[test]
fn multiple_manual_progressions_run_independently_and_persist() {
    let e = engine();
    let original = commands::new_character(&e, Ruleset::Dnd2014);
    let mut s = commands::set_option(&e, &original, DUAL, true).unwrap().state;
    s = commands::set_option(&e, &s, MANUAL, true).unwrap().state;
    let before = e.derive(&s);
    let pick = |state: &borealis_engine::state::CharacterState, owner: &str, track: &str, stage: &str| {
        let snap = e.derive(state);
        let key = commands::slot_key(&snap, owner, track, 1).unwrap();
        let option = snap.slots.iter().find(|slot| slot.key == key).unwrap()
            .options.iter().find(|o| o.name == stage).unwrap();
        commands::select(&e, state, &key, Choice::Element(option.id.clone())).unwrap().state
    };
    s = pick(&s, DUAL, "Transformation", "Second");
    s = pick(&s, DUAL, "Job", "First");
    s = pick(&s, MANUAL, "Growth", "First");
    let snap = e.derive(&s);
    assert_eq!(snap.level, before.level);
    assert_eq!(snap.proficiency_bonus, before.proficiency_bonus);
    let chosen = |state: &borealis_engine::state::CharacterState, owner: &str, track: &str| {
        let snap = e.derive(state);
        let key = commands::slot_key(&snap, owner, track, 1).unwrap();
        state.selections.iter().find(|selection| selection.slot == key).unwrap().choice.clone()
    };
    let transform = chosen(&s, DUAL, "Transformation");
    let growth = chosen(&s, MANUAL, "Growth");
    s = pick(&s, DUAL, "Job", "Second");
    assert_eq!(chosen(&s, DUAL, "Transformation"), transform);
    assert_eq!(chosen(&s, MANUAL, "Growth"), growth);
    let restored = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(chosen(&restored, DUAL, "Transformation"), transform);
    assert_eq!(chosen(&restored, DUAL, "Job"), chosen(&s, DUAL, "Job"));
    assert_eq!(chosen(&restored, MANUAL, "Growth"), growth);
}
