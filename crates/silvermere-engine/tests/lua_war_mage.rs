//! The War Mage script (scripts/classes/war_mage.lua) on the casting fixture: Spellstrike
//! rounds, the out-of-mana switch to melee, and no shield.

use crate::casting::{KOBOLD, VINE, druid, energy_round, lines, mon_hp, plr, run, spawn, world};

use std::sync::Arc;

use silvermere_engine::World;
use silvermere_engine::combat::autocombat::do_autocombat_for_user;
use silvermere_engine::commands::input::execute_input;
use silvermere_engine::lua::{self, ScriptSetup};
use silvermere_script::IdLock;
use silvermere_script::mlua::{IntoLuaMulti, Value};
use silvermere_types::enums::{ItemType, WornLocation};
use silvermere_types::ids::{ClassNo, ItemNo};

const WAR_MAGE: &str = include_str!("../../../scripts/classes/war_mage.lua");
const DAGGER: i32 = 1;

/// The casting fixture with the War Mage script running and class 16 in the world (as the
/// definitions put it there at start), item 1 a weapon and item 2 a shield.
fn setup() -> World {
    let mut w = world();
    let mut cls = w
        .classes
        .values()
        .find(|c| c.name == "Druid")
        .unwrap()
        .clone();
    cls.number = ClassNo(16);
    cls.name = "War Mage".into();
    w.classes.insert(cls.number, cls);
    let dagger = w.items.get_mut(&ItemNo(DAGGER)).unwrap();
    dagger.item_type = ItemType::Weapon;
    dagger.mindmg = 1;
    dagger.maxdmg = 5;
    dagger.speed = 1200;
    let shield = w.items.get_mut(&ItemNo(2)).unwrap();
    shield.item_type = ItemType::Armour;
    shield.worn = WornLocation::OffHand;
    w.script_setup = Some(Arc::new(ScriptSetup {
        sources: vec![("classes/war_mage.lua".into(), WAR_MAGE.into())],
        memory: 16 * 1024 * 1024,
        lock: IdLock::parse("class war_mage = 16\n").unwrap(),
    }));
    lua::start(&mut w).expect("the War Mage script starts");
    w
}

fn war_mage(w: &mut World, name: &str) -> silvermere_engine::SessionId {
    let id = druid(w, name, 10);
    let c = plr(w, id);
    c.class = ClassNo(16);
    c.weapon = ItemNo(DAGGER);
    c.spellcast = 200;
    id
}

/// The first blow's energy as the script sees it (a test hook, `test_preview`).
fn blow_cost(w: &mut World, id: silvermere_engine::SessionId) -> i64 {
    let out = lua::fire(
        w,
        "test_preview",
        silvermere_script::Tier::Action,
        |h, lua| h.player(id)?.into_lua_multi(lua),
    );
    match out.first() {
        Some(Value::Integer(n)) => *n,
        other => panic!("no preview: {other:?}"),
    }
}

#[test]
fn a_spellstrike_casts_first_then_swings_with_the_rest() {
    let mut w = setup();
    // a hook of the test's own, to read the blow cost the script reads
    w.script_setup = Some(Arc::new(ScriptSetup {
        sources: vec![
            ("classes/war_mage.lua".into(), WAR_MAGE.into()),
            (
                "test.lua".into(),
                "sm.on('test_preview', function(p) return p:blow_preview().energy end)".into(),
            ),
        ],
        memory: 16 * 1024 * 1024,
        lock: IdLock::parse("class war_mage = 16\n").unwrap(),
    }));
    lua::start(&mut w).unwrap();
    let id = war_mage(&mut w, "Gorin");
    let watcher = druid(&mut w, "Bob", 1);
    let kob = spawn(&mut w, KOBOLD, 1);
    assert_eq!(run(&mut w, id, "vine kobold"), vec!["*Combat Engaged*"]);
    lines(&mut w, watcher);
    energy_round(&mut w, id);
    let blow = blow_cost(&mut w, id);
    let (mana, hp) = (plr(&mut w, id).mana, mon_hp(&w, kob));
    assert!(do_autocombat_for_user(&mut w, id));
    let mine = lines(&mut w, id);
    assert_eq!(
        mine[0], "You channel vine strike through your long dagger!",
        "{mine:?}"
    );
    assert!(
        lines(&mut w, watcher)
            .contains(&"Gorin channels vine strike through his long dagger!".to_owned())
    );
    // the cast's cost: one blow less 10% on a success (all the mana), 70% on a failure
    let success = plr(&mut w, id).mana < mana;
    let cast = if success {
        blow * 90 / 100
    } else {
        blow * 30 / 100
    };
    let left = 1000 - cast;
    let swings = (left / blow).min(6);
    if mon_hp(&w, kob) > 0 {
        assert_eq!(i64::from(plr(&mut w, id).energy), left - swings * blow);
    }
    assert!(mon_hp(&w, kob) < hp || !success);
    // the fight goes on as spellstrikes
    let e = w.autocombat.entry(id);
    assert!(e.casting);
    assert_eq!(e.spell, VINE);
    lua::stop();
}

#[test]
fn unarmed_the_cast_is_stock() {
    let mut w = setup();
    let id = war_mage(&mut w, "Gorin");
    plr(&mut w, id).weapon = ItemNo(0);
    let _kob = spawn(&mut w, KOBOLD, 1);
    run(&mut w, id, "vine kobold");
    energy_round(&mut w, id);
    do_autocombat_for_user(&mut w, id);
    let mine = lines(&mut w, id);
    assert!(!mine.iter().any(|l| l.contains("channel")), "{mine:?}");
    assert_eq!(plr(&mut w, id).energy, 0, "a stock casting round");
    lua::stop();
}

#[test]
fn other_classes_cast_as_stock() {
    let mut w = setup();
    let id = druid(&mut w, "Thornwyn", 10);
    plr(&mut w, id).weapon = ItemNo(DAGGER);
    let _kob = spawn(&mut w, KOBOLD, 1);
    run(&mut w, id, "vine kobold");
    energy_round(&mut w, id);
    do_autocombat_for_user(&mut w, id);
    assert!(!lines(&mut w, id).iter().any(|l| l.contains("channel")));
    lua::stop();
}

#[test]
fn out_of_mana_the_fight_turns_to_melee_until_cast_is_typed() {
    let mut w = setup();
    let id = war_mage(&mut w, "Gorin");
    let _kob = spawn(&mut w, KOBOLD, 1);
    run(&mut w, id, "vine kobold");
    plr(&mut w, id).mana = 0;
    energy_round(&mut w, id);
    do_autocombat_for_user(&mut w, id);
    let mine = lines(&mut w, id);
    assert!(
        mine.iter()
            .any(|l| l == "You do not have enough mana to cast that spell."),
        "{mine:?}"
    );
    // mana back, still melee
    plr(&mut w, id).mana = 20;
    energy_round(&mut w, id);
    do_autocombat_for_user(&mut w, id);
    assert!(!lines(&mut w, id).iter().any(|l| l.contains("channel")));
    // typing CAST again brings Spellstrike back
    execute_input(&mut w, id, "cast vine kobold", false);
    lines(&mut w, id);
    energy_round(&mut w, id);
    do_autocombat_for_user(&mut w, id);
    assert!(
        lines(&mut w, id)
            .iter()
            .any(|l| l.contains("channel vine strike"))
    );
    lua::stop();
}

#[test]
fn a_war_mage_may_not_wear_a_shield() {
    let mut w = setup();
    let id = war_mage(&mut w, "Gorin");
    assert_eq!(lua::refuse_use(&mut w, id, ItemNo(2), "wear"), Some(None));
    let other = druid(&mut w, "Thornwyn", 10);
    assert_eq!(lua::refuse_use(&mut w, other, ItemNo(2), "wear"), None);
    lua::stop();
}
