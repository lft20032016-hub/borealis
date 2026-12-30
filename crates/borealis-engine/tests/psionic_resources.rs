//! Class-owned Psionics pools are derived as ordinary resources and use the shared play state.

mod common;

use borealis_content::{ContentFile, ContentStoreBuilder, PackOrigin};
use borealis_engine::{commands, Engine};
use common::{class, Hero, RACE_HUMAN};
use serde_json::json;

fn engine_with_tracking(tracking: serde_json::Value) -> (ContentStoreBuilder, String) {
    let class_id = class("Fighter");
    let core = common::core_pack_dir();
    let srd = common::srd51_pack_dir();
    let base = ContentStoreBuilder::new()
        .add_pack_dir(&core)
        .expect("core pack")
        .add_pack_dir(&srd)
        .expect("SRD pack")
        .build();
    let mut fighter = base.element(&class_id).expect("Fighter class").clone();
    fighter.gives_psionics = true;
    fighter.data.insert(
        "psionics".to_string(),
        json!({
            "order_progression": [{"class_level": 1, "maximum_order": 1}],
            "resource_tracking": tracking
        }),
    );
    let mut override_file = ContentFile::new(Vec::new());
    override_file.overrides.push(fighter);
    let builder = ContentStoreBuilder::new()
        .add_pack_dir(&core)
        .expect("core pack")
        .add_pack_dir(&srd)
        .expect("SRD pack")
        .add_file("psionic-resource-test.json", PackOrigin::Custom, override_file);
    (builder, class_id)
}

#[test]
fn points_pool_uses_class_progression_and_shared_rest_lifecycle() {
    let (builder, class_id) = engine_with_tracking(json!({
        "mode": "points_with_limit",
        "points": {
            "name": "Focus",
            "maximum": [
                {"level": 1, "value": 2},
                {"level": 3, "value": 6}
            ],
            "spend_limit": [
                {"level": 1, "value": 1},
                {"level": 3, "value": 3}
            ],
            "recovery": "short_rest"
        }
    }));
    let store = builder.build();
    let engine = Engine::new(&store);
    let mut hero = Hero::new(&engine, true);
    hero.race_class(RACE_HUMAN, &class_id);
    let resource_id = format!("psionics:{class_id}");

    let level_one = hero.snap();
    let pool = level_one.resources.iter().find(|r| r.id == resource_id).expect("level 1 pool");
    assert_eq!((pool.name.as_str(), pool.max, pool.current), ("Focus", 2, 2));
    assert_eq!(pool.short_rest_regain, Some(2));
    assert!(pool.long_rest_regain_all);

    hero.level_to(3);
    let level_three = hero.snap();
    let pool = level_three.resources.iter().find(|r| r.id == resource_id).expect("level 3 pool");
    assert_eq!((pool.max, pool.current), (6, 6));

    hero.s = commands::spend_resource(&engine, &hero.s, &resource_id, 2)
        .expect("spend from the shared resource")
        .state;
    assert_eq!(hero.s.play.resources_used.get(&resource_id), Some(&2));
    let saved = serde_json::to_value(&hero.s.play).expect("serialize play state");
    assert_eq!(saved["resources_used"][&resource_id], json!(2));
    let restored = borealis_engine::play_load::play_from_value(saved);
    assert_eq!(restored.resources_used.get(&resource_id), Some(&2));
    hero.s.play = restored;

    // A level decrease does not erase expenditure; increasing the class level restores
    // capacity without resetting the saved number of uses already spent.
    hero.level_to(1);
    let lower_level = hero.snap();
    let pool = lower_level.resources.iter().find(|r| r.id == resource_id).expect("pool after level decrease");
    assert_eq!((pool.max, pool.current), (2, 0));
    hero.level_to(3);
    let higher_level = hero.snap();
    let pool = higher_level.resources.iter().find(|r| r.id == resource_id).expect("pool after level increase");
    assert_eq!((pool.max, pool.current), (6, 4));

    hero.s = commands::short_rest(&engine, &hero.s).expect("short rest").state;
    let after_rest = engine.derive(&hero.s);
    let pool = after_rest.resources.iter().find(|r| r.id == resource_id).expect("pool after rest");
    assert_eq!(pool.current, 6);
}

#[test]
fn configured_long_rest_and_manual_recovery_are_respected() {
    let (builder, class_id) = engine_with_tracking(json!({
        "mode": "points_with_limit",
        "points": {
            "name": "Focus",
            "maximum": [{ "level": 1, "value": 3 }],
            "spend_limit": [{ "level": 1, "value": 2 }],
            "recovery": "long_rest"
        }
    }));
    let store = builder.build();
    let engine = Engine::new(&store);
    let mut hero = Hero::new(&engine, true);
    hero.race_class(RACE_HUMAN, &class_id);
    let resource_id = format!("psionics:{class_id}");
    hero.s = commands::spend_resource(&engine, &hero.s, &resource_id, 1)
        .expect("spend one point")
        .state;
    hero.s = commands::short_rest(&engine, &hero.s).expect("short rest").state;
    assert_eq!(
        hero.snap().resources.iter().find(|r| r.id == resource_id).map(|r| r.current),
        Some(2),
        "Long Rest recovery must not trigger on a Short Rest"
    );
    hero.s = commands::long_rest(&engine, &hero.s).expect("long rest").state;
    assert_eq!(
        hero.snap().resources.iter().find(|r| r.id == resource_id).map(|r| r.current),
        Some(3)
    );

    let (builder, class_id) = engine_with_tracking(json!({
        "mode": "points_with_limit",
        "points": {
            "name": "Focus",
            "maximum": [{ "level": 1, "value": 3 }],
            "spend_limit": [{ "level": 1, "value": 2 }],
            "recovery": "never"
        }
    }));
    let store = builder.build();
    let engine = Engine::new(&store);
    let mut hero = Hero::new(&engine, true);
    hero.race_class(RACE_HUMAN, &class_id);
    let resource_id = format!("psionics:{class_id}");
    hero.s = commands::spend_resource(&engine, &hero.s, &resource_id, 1)
        .expect("spend one point")
        .state;
    hero.s = commands::short_rest(&engine, &hero.s).expect("short rest").state;
    hero.s = commands::long_rest(&engine, &hero.s).expect("long rest").state;
    assert_eq!(
        hero.snap().resources.iter().find(|r| r.id == resource_id).map(|r| r.current),
        Some(2),
        "Manual recovery must not trigger automatically"
    );
    hero.s = commands::restore_resource(&engine, &hero.s, &resource_id, 1)
        .expect("manual restoration")
        .state;
    assert_eq!(
        hero.snap().resources.iter().find(|r| r.id == resource_id).map(|r| r.current),
        Some(3)
    );
}

#[test]
fn scaling_dice_pool_is_optional_and_uses_the_same_resource_state() {
    let (builder, class_id) = engine_with_tracking(json!({
        "mode": "scaling_dice",
        "scaling_dice": {
            "progression": [
                {"level": 1, "value": "d4"},
                {"level": 5, "value": "d8"}
            ],
            "pool_enabled": true,
            "pool_count": [
                {"level": 1, "value": 2},
                {"level": 3, "value": 4}
            ],
            "recovery": "long_rest"
        }
    }));
    let store = builder.build();
    let engine = Engine::new(&store);
    let mut hero = Hero::new(&engine, true);
    hero.race_class(RACE_HUMAN, &class_id).level_to(3);
    let resource_id = format!("psionics:{class_id}");
    let pool = hero.snap().resources.into_iter().find(|r| r.id == resource_id).expect("Scaling Dice pool");
    assert_eq!((pool.name.as_str(), pool.max, pool.current), ("Scaling Dice", 4, 4));

    hero.s = commands::spend_resource(&engine, &hero.s, &resource_id, 1)
        .expect("spend one die")
        .state;
    hero.s = commands::long_rest(&engine, &hero.s).expect("long rest").state;
    assert_eq!(
        hero.snap().resources.iter().find(|r| r.id == resource_id).map(|r| r.current),
        Some(4)
    );
}

#[test]
fn scaling_die_without_a_pool_does_not_create_a_resource() {
    let (builder, class_id) = engine_with_tracking(json!({
        "mode": "scaling_dice",
        "scaling_dice": {
            "progression": [{"level": 1, "value": "d4"}],
            "pool_enabled": false,
            "pool_count": [{"level": 1, "value": 2}],
            "recovery": "long_rest"
        }
    }));
    let store = builder.build();
    let engine = Engine::new(&store);
    let mut hero = Hero::new(&engine, true);
    hero.race_class(RACE_HUMAN, &class_id);
    let resource_id = format!("psionics:{class_id}");
    assert!(!hero.snap().resources.iter().any(|r| r.id == resource_id));
}
