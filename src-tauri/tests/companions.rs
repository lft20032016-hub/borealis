//! Several companions (GitHub #13, decision U16(c)) through the real command layer: the granted
//! companion keeps working as before, companions are added by hand with a bundled creature,
//! renamed, given traits and bonuses, removed, saved and loaded back, and the sheet prints every
//! one (#109). Every response is checked against the TS contract.

mod contract_support;
use borealis_lib::dto::{
    AbilityMethodDto, CharacterSnapshot, NewCharacterRequest, OptionsPatch, Ruleset,
};
use borealis_lib::dto_ext::SheetOptionsDto;
use borealis_lib::error::{ApiError, ErrorCode};
use borealis_lib::state::{AppPaths, AppState};
use contract_support::Contract;
use serde_json::{json, Value};
use std::path::PathBuf;

const WOLF: &str = "ID_SRD51_MONSTER_WOLF";
const OWL: &str = "ID_SRD51_MONSTER_OWL";
const PNG: &str = "data:image/png;base64,iVBORw0KGgo=";

struct App {
    state: AppState,
    contract: Contract,
    _dir: tempfile::TempDir,
}

impl App {
    fn new() -> Self {
        borealis_engine::invariants::enable_for_thread();
        let dir = tempfile::tempdir().expect("temp dir");
        let paths = AppPaths {
            content_root: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../content"),
            data: dir.path().to_path_buf(),
        };
        Self {
            state: AppState::new(paths).expect("state"),
            contract: Contract::load(),
            _dir: dir,
        }
    }

    /// The response as the UI receives it, after checking it against the TS response type.
    fn checked(&self, command: &str, snap: CharacterSnapshot) -> CharacterSnapshot {
        let v = serde_json::to_value(&snap).expect("json");
        let errors = self.contract.response(command, &v);
        assert!(errors.is_empty(), "{command}: {errors:?}");
        snap
    }

    fn hero(&self) -> CharacterSnapshot {
        let request = NewCharacterRequest {
            name: "Wren".into(),
            ruleset: Ruleset::Dnd2014,
            starting_level: 1,
            gender: String::new(),
            ability_method: AbilityMethodDto::Manual,
            options: OptionsPatch::default(),
            portrait: None,
            group: None,
        };
        self.state
            .create_character(Ruleset::Dnd2014, &request)
            .expect("create")
    }

    fn add(&self, id: &str, creature: Option<&str>, name: Option<&str>) -> CharacterSnapshot {
        let s = self
            .state
            .add_companion(id, creature, name)
            .expect("add companion");
        self.checked("add_companion", s)
    }

    fn update(&self, id: &str, companion: Option<&str>, patch: Value) -> CharacterSnapshot {
        let s = self
            .state
            .update_companion(id, companion, &patch)
            .expect("update companion");
        self.checked("update_companion", s)
    }

    fn saved(&self, id: &str) -> Value {
        self.state.save_character(id).expect("save");
        let path = self.state.character_path(id).expect("path");
        serde_json::from_str(&std::fs::read_to_string(path).expect("read")).expect("json")
    }
}

fn code<T: std::fmt::Debug>(r: Result<T, ApiError>) -> ErrorCode {
    r.expect_err("refused").code
}

fn ids(s: &CharacterSnapshot) -> Vec<&str> {
    s.companions.iter().map(|c| c.id.as_str()).collect()
}

#[test]
fn a_character_without_companions_has_none_and_saves_no_key() {
    let app = App::new();
    let s = app.hero();
    assert!(s.companions.is_empty());
    assert!(s.companion.is_none());
    assert!(app.saved(&s.id).get("companions").is_none());
}

#[test]
fn the_granted_companion_works_as_before_and_comes_first() {
    let app = App::new();
    let id = app.hero().id;
    // the old call shape: no companion id, name and picture only
    let s = app.update(&id, None, json!({"name": "Biscuit", "portrait": PNG}));
    assert_eq!(ids(&s), ["granted"]);
    let g = s.companion.as_ref().expect("granted");
    assert!(g.granted);
    assert_eq!(
        (g.name.as_str(), g.portrait.as_deref()),
        ("Biscuit", Some(PNG))
    );
    let file = app.saved(&id);
    assert_eq!(file["details"]["companion_name"], "Biscuit");
    assert_eq!(file["ui"]["companionPortrait"], PNG);
    assert!(file.get("companions").is_none(), "one companion, no edits");

    let s = app.add(&id, Some(WOLF), Some("Ash"));
    assert_eq!(ids(&s), ["granted", "companion-1"]);
    assert_eq!(s.companion.as_ref().map(|c| c.id.as_str()), Some("granted"));
    assert_eq!(
        code(app.state.remove_companion(&id, "granted")),
        ErrorCode::RequirementFailed
    );
    // notes, traits and bonuses on the granted companion are saved under `companions.granted`
    let s = app.update(
        &id,
        Some("granted"),
        json!({"notes": "Sleeps by the fire.", "traits": [{"name": "Loyal", "text": "Never flees."}]}),
    );
    let g = &s.companions[0];
    assert_eq!(g.notes, "Sleeps by the fire.");
    assert_eq!(g.custom_traits.len(), 1);
    assert_eq!(
        app.saved(&id)["companions"]["granted"]["traits"][0]["name"],
        "Loyal"
    );
}

#[test]
fn companions_are_added_edited_removed_and_saved() {
    let app = App::new();
    let id = app.hero().id;
    let s = app.add(&id, Some(WOLF), None);
    let wolf = &s.companions[0];
    assert!(!wolf.granted);
    assert_eq!(wolf.name, "Wolf", "no name shows the creature's");
    assert_eq!((wolf.armor_class, wolf.hp, wolf.speed), (13, 11, 40));
    assert_eq!(
        s.companion.as_ref().map(|c| c.id.as_str()),
        Some("companion-1")
    );
    let creature_traits = wolf.traits.len();
    assert!(creature_traits > 0, "the stat block's traits");

    let s = app.add(&id, Some(OWL), Some("Hoot"));
    let s = app.add(&s.id, None, Some("Stray"));
    assert_eq!(ids(&s), ["companion-1", "companion-2", "companion-3"]);
    assert!(s.companions[2].creature.is_none());

    let s = app.update(
        &id,
        Some("companion-1"),
        json!({"name": "Ash", "armorClassBonus": 1, "hitPointsBonus": 4, "speedBonus": 10,
               "traits": [{"name": "Pack Leader", "text": "Allies near it fight well."}],
               "notes": "Found in the north woods.", "portrait": PNG}),
    );
    let ash = &s.companions[0];
    assert_eq!(ash.name, "Ash");
    assert_eq!((ash.armor_class, ash.hp, ash.speed), (14, 15, 50));
    assert_eq!(ash.traits.len(), creature_traits + 1);
    assert_eq!(
        ash.traits.last().map(|t| t.name.as_str()),
        Some("Pack Leader")
    );
    assert_eq!(ash.portrait.as_deref(), Some(PNG));
    // the creature can be swapped
    let s = app.update(&id, Some("companion-3"), json!({"creatureId": OWL}));
    assert_eq!(
        s.companions[2].creature.as_ref().map(|c| c.name.as_str()),
        Some("Owl")
    );

    let s = app
        .state
        .remove_companion(&id, "companion-2")
        .expect("remove");
    let s = app.checked("remove_companion", s);
    assert_eq!(ids(&s), ["companion-1", "companion-3"]);

    let file = app.saved(&id);
    assert_eq!(file["companions"]["added"][0]["creature"], WOLF);
    assert_eq!(file["companions"]["added"][0]["speed_bonus"], 10);
    app.state.close_character(&id, false).expect("close");
    let back = app.state.load_character(&id).expect("reload");
    assert_eq!(back.companions, s.companions);
}

#[test]
fn bad_companion_input_is_refused_and_changes_nothing() {
    let app = App::new();
    let id = app.hero().id;
    let s = app.add(&id, Some(WOLF), None);
    let refused = [
        app.state
            .add_companion(&id, Some("ID_PHB_SPELL_BLESS"), None),
        app.state
            .add_companion(&id, Some("ID_NO_SUCH_CREATURE"), None),
        app.state.add_companion(&id, None, Some(&"x".repeat(61))),
        app.state
            .update_companion(&id, Some("companion-1"), &json!({"speedBonus": 100})),
        app.state
            .update_companion(&id, Some("companion-1"), &json!({"traits": [{"name": ""}]})),
        app.state
            .update_companion(&id, Some("companion-1"), &json!({"traits": "x"})),
        app.state
            .update_companion(&id, Some("companion-1"), &json!({"wings": 2})),
        app.state.update_companion(
            &id,
            Some("companion-1"),
            &json!({"portrait": "data:text/plain,hi"}),
        ),
        app.state
            .update_companion(&id, None, &json!({"creatureId": WOLF})),
        app.state
            .update_companion(&id, Some("companion-9"), &json!({"name": "x"})),
        app.state.remove_companion(&id, "companion-9"),
    ];
    let codes: Vec<_> = refused.into_iter().map(code).collect();
    use ErrorCode::{InvalidArgument as I, NotFound as N};
    assert_eq!(codes, [I, N, I, I, I, I, I, I, I, N, N]);
    assert_eq!(
        app.state.get_snapshot(&id).expect("snapshot").companions,
        s.companions
    );
    for _ in 1..borealis_character::companions::MAX_ADDED_COMPANIONS {
        app.add(&id, None, None);
    }
    assert_eq!(
        code(app.state.add_companion(&id, None, None)),
        ErrorCode::RequirementFailed
    );
}

#[test]
fn the_sheet_prints_every_companion_in_order() {
    // #109: every companion, in the list's order (the granted one first, then the ones added)
    let app = App::new();
    let id = app.hero().id;
    app.add(&id, Some(OWL), Some("Hoot"));
    app.add(&id, Some(WOLF), Some("Ash"));
    let sheet = app
        .state
        .render_sheet(&id, &SheetOptionsDto::default())
        .expect("sheet");
    let (hoot, ash) = (sheet.html.find("Hoot"), sheet.html.find("Ash"));
    assert!(hoot.is_some() && ash.is_some(), "both companions print");
    assert!(hoot < ash, "in the companion list's order");
    // the second companion's fields have their own names
    assert!(sheet.html.contains("companion2.stats"));
}

#[test]
fn play_state_is_saved_per_companion_and_invalid_balances_are_refused() {
    let app = App::new();
    let id = app.hero().id;
    app.add(&id, Some(WOLF), Some("Ash"));
    app.add(&id, Some(WOLF), Some("Cinder"));
    let s = app.update(
        &id,
        Some("companion-1"),
        json!({"play":{
            "damageTaken":3,"temporaryHp":2,"conditions":["Prone"],
            "resources":[{"id":"focus","name":"Focus","maximum":4,"used":1,"recovery":"short_rest"}]
        }}),
    );
    assert_eq!(s.companions[0].play.damage_taken, 3);
    assert!(s.companions[1].play.is_empty());
    assert_eq!(
        app.saved(&id)["companions"]["added"][0]["play"]["resources"][0]["used"],
        1
    );
    assert_eq!(
        code(app.state.update_companion(
            &id,
            Some("companion-1"),
            &json!({"play":{"resources":[{"id":"x","name":"X","maximum":1,"used":2}]}})
        )),
        ErrorCode::InvalidArgument
    );
    let s = app.update(&id, Some("companion-1"), json!({"creatureId":OWL}));
    assert_eq!(s.companions[0].play.damage_taken, 0);
    assert_eq!(s.companions[0].play.resources[0].used, 0);
}

#[test]
fn owner_rests_recover_independent_companion_pools_without_opt_in() {
    let app = App::new();
    let id = app.hero().id;
    app.add(&id, Some(WOLF), Some("Ash"));
    app.add(&id, Some(OWL), Some("Hoot"));
    for companion in ["companion-1", "companion-2"] {
        app.update(&id, Some(companion), json!({"play":{
            "damageTaken":2,"temporaryHp":1,"sharedRest":false,
            "resources":[
                {"id":"focus","name":"Focus","maximum":4,"used":2,"recovery":"short_rest"},
                {"id":"ward","name":"Ward","maximum":3,"used":1,"recovery":"long_rest"},
                {"id":"manual","name":"Manual","maximum":2,"used":1,"recovery":"manual"}
            ]
        }}));
    }
    let short = app.state.short_rest(&id).expect("short rest");
    for c in &short.companions {
        assert_eq!(c.play.resources.iter().map(|r| r.used).collect::<Vec<_>>(), [0,1,1]);
        assert_eq!(c.play.damage_taken, 2);
    }
    let long = app.state.long_rest(&id).expect("long rest");
    for c in &long.companions {
        assert_eq!(c.play.resources.iter().map(|r| r.used).collect::<Vec<_>>(), [0,0,1]);
        assert_eq!(c.play.damage_taken, 0);
        assert_eq!(c.play.temporary_hp, 0);
    }
}

#[test]
fn authored_slot_targets_and_purchased_improvements_are_independent() {
    use base64::Engine as _;
    use borealis_engine::added_picks::AddedKind;
    use borealis_lib::content_dto::ImportPackRequest;
    use borealis_lib::content_packs::NullSink;
    let app = App::new();
    let pack = json!({"format":"borealis-content/1","ruleset":"any","elements":[
        {"id":"ID_EXAMPLE_BOND","name":"Twin Bond","type":"Feat","source":"Original test",
         "rules":[
            {"kind":"select","type":"Companion","name":"Bond companion","number":2,"supports":"Original Bond"},
            {"kind":"companion_trait","target":"slot:ID_EXAMPLE_BOND:0:1","name":"First Ward","effect":{"stat":"armor_class","value":2}},
            {"kind":"companion_resource","target":"group:ID_EXAMPLE_BOND","id":"focus","name":"Focus","maximum":"level","recovery":"short_rest"},
            {"kind":"companion_improvements","target":"group:ID_EXAMPLE_BOND","name":"Training","maximum":2,"options":["ID_EXAMPLE_TRAINING"]}
         ]},
        {"id":"ID_EXAMPLE_TRAINING","name":"Stone Ward","type":"Class Feature","source":"Original test",
         "rules":[
            {"kind":"companion_trait","target":"selected","name":"Stone Ward","effect":{"stat":"hit_points","value":4}},
            {"kind":"companion_trait","target":"selected","name":"Guard","action":{"kind":"action","damage":"1d4","attack_bonus":2}},
            {"kind":"companion_resource","target":"selected","id":"ward","name":"Ward","maximum":2,"recovery":"long_rest"},
            {"kind":"companion_spell","target":"selected","spell":"ID_EXAMPLE_WARD_SPELL","method":"at_will"}
         ]},
        {"id":"ID_EXAMPLE_WARD_SPELL","name":"Ward Light","type":"Spell","source":"Original test","setters":[{"name":"level","value":"1"}]},
        {"id":"ID_EXAMPLE_WISP","name":"Wisp","type":"Companion","source":"Original test","supports":["Original Bond"],
         "setters":[{"name":"ac","value":"12"},{"name":"hp","value":"10"},{"name":"speed","value":"30 ft."}]},
        {"id":"ID_EXAMPLE_SPRITE","name":"Sprite","type":"Companion","source":"Original test","supports":["Original Bond"],
         "setters":[{"name":"ac","value":"12"},{"name":"hp","value":"10"},{"name":"speed","value":"30 ft."}]},
        {"id":"ID_EXAMPLE_GOLEM","name":"Pebble Golem","type":"Companion","source":"Original test","supports":["Original Bond"],
         "setters":[{"name":"ac","value":"12"},{"name":"hp","value":"10"},{"name":"speed","value":"20 ft."}]}
    ]});
    app.state.import_pack(&ImportPackRequest {
        file_name:"original-bond.json".into(), content_base64:base64::engine::general_purpose::STANDARD.encode(pack.to_string()), format:None
    }, &NullSink).expect("import");
    let s = app.hero();
    let id = s.id.clone();
    let class = s.slots.iter().find(|s| s.title == "Class").unwrap().id.clone();
    app.state.apply_selection(&id, &class, "ID_WOTC_PHB_CLASS_FIGHTER").expect("class");
    let s = app.state.add_pick(&id, AddedKind::Feat, "ID_EXAMPLE_BOND", None).expect("bond");
    let slots: Vec<_> = s.slots.iter().filter(|s| s.element_type == "companion").map(|s| s.id.clone()).collect();
    assert_eq!(slots.len(), 2);
    app.state.apply_selection(&id, &slots[0], "ID_EXAMPLE_WISP").expect("first");
    let s = app.state.apply_selection(&id, &slots[1], "ID_EXAMPLE_SPRITE").expect("second");
    assert_eq!(s.companions.len(), 2);
    assert!(s.companions[0].granted_traits.iter().any(|t| t.name == "First Ward"));
    assert!(!s.companions[1].granted_traits.iter().any(|t| t.name == "First Ward"));
    let first = s.companions[0].id.clone();
    let second = s.companions[1].id.clone();
    let group = s.companions[1].play.improvement_groups[0].id.clone();
    let s = app.update(&id, Some(&second), json!({"selectImprovement":{"groupId":group,"optionId":"ID_EXAMPLE_TRAINING","selected":true}}));
    assert_eq!(s.companions[0].play.improvement_groups[0].spent, 0);
    assert_eq!(s.companions[1].play.improvement_groups[0].spent, 1);
    assert!(!s.companions[0].granted_traits.iter().any(|t| t.name == "Stone Ward"));
    assert!(s.companions[1].granted_traits.iter().any(|t| t.name == "Stone Ward"));
    assert!(s.companions[1].actions.iter().any(|t| t.name == "Guard"));
    assert!(!s.companions[0].actions.iter().any(|t| t.name == "Guard"));
    assert!(s.companions[1].play.resources.iter().any(|r| r.id == "ward"));
    assert!(!s.companions[0].play.resources.iter().any(|r| r.id == "ward"));
    assert!(s.companions[1].play.spells.iter().any(|spell| spell.id == "ID_EXAMPLE_WARD_SPELL"));
    assert!(!s.companions[0].play.spells.iter().any(|spell| spell.id == "ID_EXAMPLE_WARD_SPELL"));
    let s = app.update(&id, Some(&second), json!({"spendResource":{"resourceId":"focus","cost":1}}));
    assert_eq!(s.companions[0].play.resources.iter().find(|r| r.id=="focus").unwrap().used, 0);
    assert_eq!(s.companions[1].play.resources.iter().find(|r| r.id=="focus").unwrap().used, 1);
    let s = app.state.level_up(&id,"main").expect("level");
    assert_eq!(s.companions[1].play.resources.iter().find(|r| r.id=="focus").unwrap().maximum,2);
    let s = app.state.apply_selection(&id, &slots[1], "ID_EXAMPLE_GOLEM").expect("replace second creature");
    assert_eq!(ids(&s), [first.as_str(),second.as_str()]);
    assert_eq!(s.companions[1].play.improvement_groups[0].spent,1);
    app.saved(&id);
    app.state.close_character(&id,false).expect("close");
    let s = app.state.load_character(&id).expect("reload");
    assert_eq!(ids(&s), [first.as_str(), second.as_str()]);
    assert_eq!(s.companions[1].play.improvement_groups[0].spent,1);
    assert_eq!(s.companions[0].play.improvement_groups[0].spent,0);
}
