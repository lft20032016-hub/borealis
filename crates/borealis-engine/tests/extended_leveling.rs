//! Optional character advancement beyond the normal twenty-level bound.
mod common;
use borealis_engine::state::ClassSlot;
use borealis_engine::{commands, ids, spell_tracker};
use common::*;

#[test]
fn extended_leveling_keeps_proficiency_and_adds_a_new_class() {
    let e = engine(Variant::Bundled).expect("bundled content");
    let mut h = Hero::new(e, true);
    h.base([16, 12, 14, 16, 16, 10])
        .race_class(RACE_HUMAN, &class("Wizard"));
    h.level_to(20);
    let before = h.snap();
    assert!(commands::level_up_new_multiclass(e, &h.s, None).is_err());
    h.s = commands::set_option(e, &h.s, ids::OPT_EXTENDED_LEVELING, true)
        .unwrap()
        .state;
    assert_eq!(h.s.level_limit(), 50);
    assert!(commands::level_up_main(e, &h.s, None).is_err());
    h.s = commands::level_up_new_multiclass(e, &h.s, None)
        .unwrap()
        .state;
    let snap = h.snap();
    let pick = commands::slot_key(&snap, "ID_LEVEL_21", "Multiclass (Level 21)", 1).unwrap();
    let slot = snap.slots.iter().find(|s| s.key == pick).unwrap();
    assert!(!slot.options.iter().any(|o| o.name == "Wizard"));
    h.pick_key(&pick, "ID_WOTC_PHB_MULTICLASS_CLERIC");
    let after = h.snap();
    assert_eq!(after.level, 21);
    assert_eq!(after.proficiency_bonus, before.proficiency_bonus);
    assert_eq!(after.proficiency_bonus, 6);
    assert_eq!(
        after.abilities.iter().map(|a| a.score).collect::<Vec<_>>(),
        before.abilities.iter().map(|a| a.score).collect::<Vec<_>>()
    );
    assert!(after.hit_points > before.hit_points);
    assert_eq!(after.classes[1].level, 1);
    assert_eq!(
        spell_tracker::slot_pools(&after).levels[0],
        spell_tracker::slot_pools(&before).levels[0] + 2
    );
    assert!(commands::set_option(e, &h.s, ids::OPT_EXTENDED_LEVELING, false).is_err());
    assert!(commands::set_multiclass_levels(e, &h.s, 21, 0).is_err());
    h.s = commands::level_down(e, &h.s).unwrap().state;
    assert!(commands::set_option(e, &h.s, ids::OPT_EXTENDED_LEVELING, false).is_ok());
}

#[test]
fn optional_ability_cap_is_thirty_without_awarding_scores() {
    let e = engine(Variant::Bundled).expect("bundled content");
    let mut h = Hero::new(e, true);
    h.base([35, 10, 10, 10, 10, 10]);
    assert_eq!(h.snap().abilities[0].score, 20);
    assert!(commands::set_option(e, &h.s, ids::OPT_EXTENDED_LEVELING, true).is_err());
    h.race_class(RACE_HUMAN, &class("Fighter"));
    h.level_to(20);
    h.s = commands::set_option(e, &h.s, ids::OPT_EXTENDED_LEVELING, true)
        .unwrap()
        .state;
    let a = h.snap();
    assert_eq!(a.abilities[0].score, 30);
    assert_eq!(a.abilities[0].maximum, 30);
    assert_eq!(a.abilities[1].score, 10);
    assert_eq!(h.s.abilities.base[0], 35);
    h.s = commands::level_down(e, &h.s).unwrap().state;
    assert!(!h.s.has_option(ids::OPT_EXTENDED_LEVELING));
    assert_eq!(h.snap().abilities[0].maximum, 20);
}

#[test]
fn fifty_is_the_shared_character_ceiling() {
    let e = engine(Variant::Bundled).expect("bundled content");
    let mut h = Hero::new(e, true);
    h.s.options.push(ids::OPT_EXTENDED_LEVELING.into());
    h.s.levels = [
        vec![ClassSlot::Main; 20],
        vec![ClassSlot::Multi { starting_level: 21 }; 20],
        vec![ClassSlot::Multi { starting_level: 41 }; 10],
    ]
    .concat();
    assert_eq!(h.s.level(), 50);
    assert!(commands::level_up_multiclass(e, &h.s, 41, None).is_err());
}

#[test]
fn gestalt_parallel_levels_use_the_highest_hit_die_without_increasing_character_level() {
    let e = engine(Variant::Bundled).expect("bundled content");
    let mut h = Hero::new(e, true);
    h.base([16, 12, 14, 16, 16, 10]).race_class(RACE_HUMAN, &class("Fighter"));
    h.s = commands::set_option(e, &h.s, ids::OPT_GESTALT_LEVELING, true).unwrap().state;
    let before = h.snap();
    h.s = commands::level_up_gestalt(e, &h.s, None).unwrap().state;
    let s = h.snap();
    let key = commands::slot_key(&s, "ID_BOREALIS_GESTALT_LEVEL_1", "Gestalt (Level 1)", 1).unwrap();
    assert!(!s.slots.iter().find(|s| s.key == key).unwrap().options.iter().any(|o| o.name == "Fighter"));
    h.pick_key(&key, "ID_WOTC_PHB_MULTICLASS_WIZARD");
    let after = h.snap();
    assert_eq!(after.level, 1);
    assert_eq!(after.proficiency_bonus, before.proficiency_bonus);
    assert_eq!(after.hit_points, before.hit_points);
    let dice = borealis_engine::hit_points::hit_dice(&h.s.play, &after);
    assert_eq!(dice.iter().map(|d| d.total).sum::<u32>(), 1);
    assert_eq!(dice[0].die, 10);
    assert_eq!(spell_tracker::slot_pools(&after).levels[0], 2);
    assert!(commands::level_up_gestalt(e, &h.s, Some(1)).is_err());
    h.level_to(2);
    h.s = commands::level_up_gestalt(e, &h.s, Some(1)).unwrap().state;
    assert_eq!(h.snap().classes[1].level, 2);
    h.s = commands::level_down(e, &h.s).unwrap().state;
    assert_eq!(h.snap().classes[1].level, 1);
}

#[test]
fn cross_edition_multiclass_is_an_independent_opt_in() {
    use borealis_content::{ContentStoreBuilder, Ruleset};
    use borealis_engine::{Engine, state::Choice};
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    let store = ContentStoreBuilder::new().add_pack_dir(&root.join("core")).unwrap()
        .add_pack_dir(&root.join("srd-5.1")).unwrap().add_pack_dir(&root.join("srd-5.2.1")).unwrap().build();
    let e = Engine::new(&store);
    let mut state = commands::new_character(&e, Ruleset::Dnd2024);
    state.abilities.base = [16; 6];
    let snap = e.derive(&state);
    let key = commands::slot_key(&snap, "ID_LEVEL_1", "Class", 1).unwrap();
    state = commands::select(&e, &state, &key, Choice::Element("ID_2024_CLASS_FIGHTER".into())).unwrap().state;
    state = commands::level_up_new_multiclass(&e, &state, None).unwrap().state;
    let snap = e.derive(&state);
    let key = commands::slot_key(&snap, "ID_LEVEL_2", "Multiclass (Level 2)", 1).unwrap();
    assert!(commands::select(&e, &state, &key, Choice::Element("ID_WOTC_PHB_MULTICLASS_WIZARD".into())).is_err());
    state = commands::set_option(&e, &state, ids::OPT_CROSS_EDITION_MULTICLASS, true).unwrap().state;
    state = commands::select(&e, &state, &key, Choice::Element("ID_WOTC_PHB_MULTICLASS_WIZARD".into())).unwrap().state;
    assert_eq!(e.derive(&state).classes[1].level, 1);
}

#[test]
fn removing_a_parallel_class_keeps_other_gestalt_choices_and_primary_level() {
    let e = engine(Variant::Bundled).unwrap();
    let mut h = Hero::new(e, true);
    h.base([16; 6]).race_class(RACE_HUMAN, &class("Fighter"));
    h.level_to(3);
    h.s = commands::set_option(e, &h.s, ids::OPT_GESTALT_LEVELING, true).unwrap().state;
    h.s = commands::level_up_gestalt(e, &h.s, None).unwrap().state;
    let key = commands::slot_key(&h.snap(), "ID_BOREALIS_GESTALT_LEVEL_1", "Gestalt (Level 1)", 1).unwrap();
    h.pick_key(&key, "ID_WOTC_PHB_MULTICLASS_WIZARD");
    h.s = commands::level_up_gestalt(e, &h.s, Some(1)).unwrap().state;
    h.s = commands::level_up_gestalt(e, &h.s, None).unwrap().state;
    let key = commands::slot_key(&h.snap(), "ID_BOREALIS_GESTALT_LEVEL_2", "Gestalt (Level 2)", 1).unwrap();
    h.pick_key(&key, "ID_WOTC_PHB_MULTICLASS_CLERIC");
    let before = h.snap();
    let xp = h.s.experience;
    h.s = commands::set_gestalt_levels(e, &h.s, 1, 0).unwrap().state;
    let after = h.snap();
    assert_eq!(after.level, before.level);
    assert_eq!(h.s.experience, xp);
    assert_eq!(after.hit_points, before.hit_points);
    assert_eq!(after.classes.len(), 2);
    assert_eq!(after.classes[1].slot, ClassSlot::Gestalt { starting_level: 2 });
    assert!(after.classes[1].class.is_some());
    h.s = commands::set_gestalt_levels(e, &h.s, 2, 0).unwrap().state;
    assert!(commands::set_option(e, &h.s, ids::OPT_GESTALT_LEVELING, false).is_ok());
}

#[test]
fn gestalt_has_no_multiclass_prerequisites_but_ordinary_multiclass_keeps_them() {
    let e = engine(Variant::Bundled).expect("bundled content");
    let mut h = Hero::new(e, true);
    h.base([16, 10, 14, 8, 8, 8]).race_class(RACE_HUMAN, &class("Fighter"));

    let ordinary = commands::level_up_new_multiclass(e, &h.s, None).unwrap().state;
    let ordinary_snap = e.derive(&ordinary);
    let ordinary_slot = commands::slot_key(&ordinary_snap, "ID_LEVEL_2", "Multiclass (Level 2)", 1).unwrap();
    assert!(!ordinary_snap.slots.iter().find(|s| s.key == ordinary_slot).unwrap()
        .options.iter().any(|o| o.name == "Wizard"));

    h.s = commands::set_option(e, &h.s, ids::OPT_GESTALT_LEVELING, true).unwrap().state;
    h.s = commands::level_up_gestalt(e, &h.s, None).unwrap().state;
    let snap = h.snap();
    let key = commands::slot_key(&snap, "ID_BOREALIS_GESTALT_LEVEL_1", "Gestalt (Level 1)", 1).unwrap();
    let slot = snap.slots.iter().find(|s| s.key == key).unwrap();
    assert!(slot.options.iter().any(|o| o.name == "Wizard"));
    assert!(!slot.options.iter().any(|o| o.name == "Fighter"));
    h.pick_key(&key, "ID_WOTC_PHB_MULTICLASS_WIZARD");
    let after = h.snap();
    assert_eq!(after.level, 1);
    assert_eq!(after.classes[1].class.as_ref().unwrap().name, "Wizard");
    assert!(!after.slots.iter().find(|s| s.key == key).unwrap().prerequisites_unmet);
}

#[test]
fn gestalt_uses_two_tracks_and_pools_spell_slots_within_each() {
    let e = engine(Variant::Bundled).unwrap();
    let mut h = Hero::new(e, true);
    h.base([16; 6]).race_class(RACE_HUMAN, &class("Wizard"));
    h.level_to(5);
    let before = h.snap();
    h.s = commands::set_option(e, &h.s, ids::OPT_GESTALT_LEVELING, true).unwrap().state;
    assert!(commands::level_up_main(e, &h.s, None).is_err());
    h.s = commands::level_up_gestalt(e, &h.s, None).unwrap().state;
    let key = commands::slot_key(&h.snap(), "ID_BOREALIS_GESTALT_LEVEL_1", "Gestalt (Level 1)", 1).unwrap();
    h.pick_key(&key, "ID_WOTC_PHB_MULTICLASS_RANGER");
    for _ in 1..4 {
        h.s = commands::level_up_gestalt(e, &h.s, Some(1)).unwrap().state;
    }
    h.s = commands::level_up_gestalt(e, &h.s, None).unwrap().state;
    let key = commands::slot_key(&h.snap(), "ID_BOREALIS_GESTALT_LEVEL_2", "Gestalt (Level 2)", 1).unwrap();
    h.pick_key(&key, "ID_WOTC_PHB_MULTICLASS_CLERIC");
    let after = h.snap();
    // Wizard 5 = 4/3/2; Ranger 4 + Cleric 1 = caster level 3 = 4/2.
    assert_eq!(&spell_tracker::slot_pools(&after).levels[..3], &[8, 5, 2]);
    assert_eq!(after.level, 5);
    assert!(after.hit_points > before.hit_points);
    let dice = borealis_engine::hit_points::hit_dice(&h.s.play, &after);
    assert_eq!(dice.iter().map(|d| d.total).sum::<u32>(), 5);
    assert_eq!(dice.iter().find(|d| d.die == 10).unwrap().total, 4);
    h.s = commands::level_up_main(e, &h.s, None).unwrap().state;
    assert!(commands::level_up_main(e, &h.s, None).is_err());
    h.s = commands::level_up_gestalt(e, &h.s, Some(2)).unwrap().state;
    assert_eq!(h.snap().level, 6);
}

#[test]
fn gestalt_ranger_wizard_keeps_each_class_spell_progression() {
    let e = engine(Variant::Bundled).unwrap();
    let mut h = Hero::new(e, true);
    h.base([16; 6]).race_class(RACE_HUMAN, &class("Ranger"));
    h.level_to(5);
    let before = h.snap();
    h.s = commands::set_option(e, &h.s, ids::OPT_GESTALT_LEVELING, true).unwrap().state;
    h.s = commands::level_up_gestalt(e, &h.s, None).unwrap().state;
    let key = commands::slot_key(&h.snap(), "ID_BOREALIS_GESTALT_LEVEL_1", "Gestalt (Level 1)", 1).unwrap();
    h.pick_key(&key, "ID_WOTC_PHB_MULTICLASS_WIZARD");
    for _ in 1..5 {
        h.s = commands::level_up_gestalt(e, &h.s, Some(1)).unwrap().state;
    }
    let snap = h.snap();
    assert_eq!(&spell_tracker::slot_pools(&snap).levels[..3], &[8, 5, 2]);
    assert_eq!(snap.hit_points, before.hit_points);
    assert_eq!(&snap.spellcasting.iter().find(|c| c.name == "Ranger").unwrap().slots[..3], &[4, 2, 0]);
    assert_eq!(&snap.spellcasting.iter().find(|c| c.name == "Wizard").unwrap().slots[..3], &[4, 3, 2]);
}

#[test]
fn expanded_levels_can_be_removed_with_or_without_a_class_pick() {
    let e = engine(Variant::Bundled).unwrap();
    let mut h = Hero::new(e, true);
    h.base([16; 6]).race_class(RACE_HUMAN, &class("Wizard"));
    h.level_to(20);
    h.s = commands::set_option(e, &h.s, ids::OPT_EXTENDED_LEVELING, true).unwrap().state;
    let before = h.snap();
    h.s = commands::level_up_new_multiclass(e, &h.s, None).unwrap().state;
    assert_eq!(h.snap().level, 21);
    h.s = commands::level_down(e, &h.s).unwrap().state;
    assert_eq!(h.snap().level, 20);
    assert_eq!(h.snap().classes.len(), 1);
    h.s = commands::level_up_new_multiclass(e, &h.s, None).unwrap().state;
    let key = commands::slot_key(&h.snap(), "ID_LEVEL_21", "Multiclass (Level 21)", 1).unwrap();
    h.pick_key(&key, "ID_WOTC_PHB_MULTICLASS_CLERIC");
    h.s = commands::level_up_multiclass(e, &h.s, 21, None).unwrap().state;
    assert_eq!(h.snap().level, 22);
    h.s = commands::level_down(e, &h.s).unwrap().state;
    assert_eq!(h.snap().classes[1].level, 1);
    h.s = commands::level_down(e, &h.s).unwrap().state;
    let after = h.snap();
    assert_eq!(after.level, 20);
    assert_eq!(after.classes.len(), 1);
    assert_eq!(after.hit_points, before.hit_points);
    assert_eq!(after.proficiency_bonus, before.proficiency_bonus);
    assert!(!after.slots.iter().any(|s| s.key == key));
}
