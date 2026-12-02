//! The Armsman's weapons (scripts/items/armsman_weapons.lua) as definitions: the new
//! throwing weapons, the shops that sell them, the stock weapons tagged for throwing, and
//! the Gavel's two chest bands.

use silvermere_rules::rng::SeededRng;
use silvermere_script::define::{Definitions, Target, install};
use silvermere_script::{IdLock, Kind, StockNames, load_sources};
use silvermere_types::enums::{Ability, WeaponType};

use crate::support::vm;

const WEAPONS: &str = include_str!("../../../scripts/items/armsman_weapons.lua");

const SHOPS: [i64; 9] = [5, 18, 10, 167, 72, 100, 101, 67, 81];
const THROWN: [i64; 11] = [
    926, 1467, 1202, 1203, 1204, 798, 1586, 1190, 1191, 1082, 1252,
];

/// The stock records the file builds on.
fn stock() -> StockNames {
    let mut s = StockNames::default();
    for n in [68, 87, 75].into_iter().chain(THROWN) {
        s.add(Kind::Item, n, "");
    }
    for n in SHOPS {
        s.add(Kind::Shop, n, "");
    }
    for n in [9467, 9468] {
        s.add(Kind::Text, n, "");
    }
    s
}

fn defined() -> (Definitions, IdLock) {
    let vm = vm();
    let col = install(vm.lua(), IdLock::default(), stock()).unwrap();
    load_sources(
        &vm,
        &[("items/armsman_weapons.lua".into(), WEAPONS.into())],
        &mut SeededRng::new(0),
    )
    .expect("the weapons file loads for definitions");
    col.finish().unwrap()
}

#[test]
fn every_new_weapon_is_numbered_and_tagged_for_throwing() {
    let (defs, lock) = defined();
    let names = [
        "throwing_dagger",
        "throwing_hammer",
        "throwing_axe",
        "glowing_throwing_dagger",
        "glowing_throwing_axe",
        "glowing_throwing_hammer",
        "mithril_throwing_spike",
        "dwarven_throwing_axe",
        "mithril_throwing_hammer",
        "black_steel_chakram",
        "mjolnir",
        "incineration_gavel",
    ];
    for name in names {
        let n = lock
            .get(Kind::Item, name)
            .unwrap_or_else(|| panic!("{name} numbered"));
        assert!(n >= 9000, "{name} = {n}");
        let item = defs
            .items
            .iter()
            .find(|i| i.target == Target::New(n))
            .unwrap_or_else(|| panic!("{name} defined"));
        assert!(item.like.is_some(), "{name} built on a template");
        let tags = &defs.tags[&(Kind::Item, n)];
        assert!(tags.contains(&"thrown".to_owned()), "{name}: {tags:?}");
    }
}

#[test]
fn the_limited_weapons_match_the_design() {
    let (defs, lock) = defined();
    let item = |name: &str| {
        let n = lock.get(Kind::Item, name).unwrap();
        (
            n,
            defs.items
                .iter()
                .find(|i| i.target == Target::New(n))
                .unwrap()
                .clone(),
        )
    };

    let (n, m) = item("mjolnir");
    assert_eq!(m.name.as_deref(), Some("Mjolnir"));
    assert_eq!(m.like, Some(87));
    assert_eq!(m.weapon_type, Some(WeaponType::OneHandBlunt));
    assert_eq!(
        (m.mindmg, m.maxdmg, m.speed),
        (Some(12), Some(28), Some(2400))
    );
    assert_eq!(
        (m.strreq, m.accuracy, m.weight),
        (Some(80), Some(5), Some(150))
    );
    assert_eq!(m.limit, Some(1));
    assert!(m.abilities.contains(&(Ability::MinLevel, 50)));
    assert!(m.abilities.contains(&(Ability::Magical, 5)));
    assert!(defs.tags[&(Kind::Item, n)].contains(&"mjolnir".to_owned()));

    let (n, g) = item("incineration_gavel");
    assert_eq!(
        (g.mindmg, g.maxdmg, g.speed),
        (Some(10), Some(24), Some(2300))
    );
    assert_eq!(g.limit, Some(2));
    assert!(g.abilities.contains(&(Ability::MinLevel, 40)));
    assert!(defs.tags[&(Kind::Item, n)].contains(&"gavel".to_owned()));

    let (_, c) = item("black_steel_chakram");
    assert_eq!(c.like, Some(1203));
    assert_eq!((c.mindmg, c.maxdmg), (Some(7), Some(23)));
    for a in [
        (Ability::BackstabAv, -20),
        (Ability::AutoUse, 12),
        (Ability::OneTimeCast, 761),
        (Ability::MinLevel, 25),
        (Ability::Magical, 2),
    ] {
        assert!(c.abilities.contains(&a), "{a:?} in {:?}", c.abilities);
    }

    let (_, d) = item("throwing_dagger");
    assert_eq!(d.abilities, vec![(Ability::BackstabMin, -15)]);
}

#[test]
fn the_shops_sell_them_and_stock_throwing_weapons_are_tagged() {
    let (defs, lock) = defined();
    for shop in SHOPS {
        let s = defs
            .shops
            .iter()
            .find(|s| s.target == Target::Change(shop))
            .unwrap_or_else(|| panic!("shop {shop} changed"));
        assert!(!s.items.is_empty());
    }
    let chakram = lock.get(Kind::Item, "black_steel_chakram").unwrap();
    for shop in [67, 81] {
        let s = defs
            .shops
            .iter()
            .find(|s| s.target == Target::Change(shop))
            .unwrap();
        assert_eq!(s.items, vec![chakram]);
    }
    for n in THROWN {
        assert_eq!(
            defs.tags[&(Kind::Item, n)],
            vec!["thrown".to_owned()],
            "{n}"
        );
    }
}

#[test]
fn the_gavel_takes_one_band_of_each_chest_table() {
    let (defs, _) = defined();
    let text = |n: i64| {
        defs.texts
            .iter()
            .find(|t| t.target == Target::Change(n))
            .unwrap_or_else(|| panic!("text {n} replaced"))
            .text
            .clone()
    };
    let a = text(9467);
    assert!(a.contains("40:message 1434:giveitem 1503\n41:message 1434:lua gavel_or_potion\n"));
    assert!(a.ends_with("100:message 1429:giveitem 1664\n"));
    let b = text(9468);
    assert!(b.starts_with("19:price 0\n20:message 1434:lua gavel_or_nothing\n"));
    assert!(b.ends_with("100:message 1434:giveitem 1653\n"));
}
