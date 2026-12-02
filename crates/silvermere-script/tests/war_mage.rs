//! The War Mage script's definitions, and its Spellstrike numbers against the worked
//! examples in the design (the old fork's design/war-mage.md).

use silvermere_rules::rng::SeededRng;
use silvermere_script::define::{Target, install};
use silvermere_script::{IdLock, Kind, StockNames, Tier, Vm, load_sources};
use silvermere_types::enums::{Ability, ArmourType, Magery, WeaponClass};

use crate::support::vm;

const WAR_MAGE: &str = include_str!("../../../scripts/classes/war_mage.lua");

/// The script loaded in a definitions VM, with a helper file that returns its module.
fn loaded() -> (Vm, silvermere_script::Collector) {
    let vm = vm();
    let col = install(vm.lua(), IdLock::default(), StockNames::default()).unwrap();
    load_sources(
        &vm,
        &[
            ("classes/war_mage.lua".into(), WAR_MAGE.into()),
            (
                "zz_test.lua".into(),
                "WM = sm.require('classes.war_mage')".into(),
            ),
        ],
        &mut SeededRng::new(0),
    )
    .expect("the War Mage script loads for definitions");
    (vm, col)
}

#[test]
fn the_class_is_defined_as_designed() {
    let (_vm, col) = loaded();
    let (defs, lock) = col.finish().unwrap();
    assert_eq!(lock.get(Kind::Class, "war_mage"), Some(16));
    let c = &defs.classes[0];
    assert_eq!(c.target, Target::New(16));
    assert_eq!(c.name.as_deref(), Some("War Mage"));
    assert_eq!(c.hp, Some((5, 9)));
    assert_eq!(c.exp, Some(220));
    assert_eq!(c.magic, Some((Magery::Mage, 1)));
    assert_eq!(c.fighting, Some(4));
    assert_eq!(c.weapons, Some(WeaponClass::All));
    assert_eq!(c.armour, Some(ArmourType::Chainmail));
    assert_eq!(c.abilities, vec![(Ability::Bash, 0)]);
    let (_, titles) = c.titles.as_ref().unwrap();
    let lines: Vec<&str> = titles.lines().collect();
    assert_eq!(lines[0], "Apprentice Recruit");
    assert_eq!(lines[24], "Chief Sergeant");
    assert_eq!(lines[69], "Arch-Colonel");
    assert_eq!(lines[109], "Arch-Colonel");
    assert_eq!(defs.help[0].words, "War Mages");
    assert!(defs.help[0].text.contains("Abilities: Spellstrike."));
}

fn call(vm: &Vm, source: &str) -> Vec<i64> {
    let f = vm.lua().load(source).into_function().unwrap();
    vm.call::<Vec<i64>>(&f, (), Tier::Event.budget(), &mut SeededRng::new(0))
        .unwrap()
        .value
}

// the design's worked example: level 10 quarterstaff (blow 256), half loaded (342), and
// the 200 floor
#[test]
fn the_cast_costs_match_the_worked_example() {
    let (vm, _) = loaded();
    let got = call(
        &vm,
        "return { WM.cast_cost(256, true), WM.cast_cost(256, false),
                  WM.cast_cost(342, true), WM.cast_cost(342, false),
                  WM.cast_cost(200, true), WM.cast_cost(200, false) }",
    );
    assert_eq!(got, vec![230, 76, 307, 102, 180, 60]);
}

// the design's speed bonus: at 90% a +20 bonus casts at 98% and leaves +12 crit; at 60%
// all 20 go to the cast
#[test]
fn the_speed_bonus_goes_to_the_cast_first() {
    let (vm, _) = loaded();
    let got = call(
        &vm,
        "local a, b = WM.split_bonus(90, 20)
         local c, d = WM.split_bonus(60, 20)
         local e, f = WM.split_bonus(98, 7)
         return { a, b, c, d, e, f }",
    );
    assert_eq!(got, vec![8, 12, 20, 0, 0, 7]);
}
