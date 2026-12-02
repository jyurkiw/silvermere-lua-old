//! The Armsman script (scripts/classes/armsman.lua) on the combat_flow fixture: TACTIC and
//! its rules, what the tactics do to blows, and the five maneuvers with their cooldowns.

use crate::combat_flow::{ARENA, RAT, alive, kang, lines, monster_round, round, spawn, world};

use std::sync::Arc;

use silvermere_engine::commands::input::execute_input;
use silvermere_engine::lua::{self, ScriptSetup};
use silvermere_engine::{SessionId, World};
use silvermere_script::IdLock;
use silvermere_script::mlua::Table;
use silvermere_types::enums::{ItemType, MessageLevel, WornLocation};
use silvermere_types::ids::{ActiveMonsterId, ClassNo, ItemNo};

const ARMSMAN: &str = include_str!("../../../scripts/classes/armsman.lua");
const SHIELD: i32 = 67;
const KNIFE: i32 = 9000;
const MJOLNIR: i32 = 9001;
const GAVEL: i32 = 9002;

/// A hook after the Armsman's, recording the numbers of every blow it sees.
const PROBE: &str = r#"
seen = {}
sm.on('fighter', function(att, def, a, d, mv)
  seen[#seen + 1] = { who = tostring(att.name), energy = a.energy, crit = a.crit,
                      hit = a.hit_pct, min = a.mindmg, max = a.maxdmg, dv = d.dv, dr = d.dr }
end)
sm.define.item{ id = 'throwing_knife', like = 100, tags = { 'thrown' } }
sm.define.item{ id = 'mjolnir', like = 100, tags = { 'thrown', 'mjolnir' } }
sm.define.item{ id = 'incineration_gavel', like = 100, tags = { 'thrown', 'gavel' } }
"#;

fn setup() -> World {
    let mut w = world();
    let mut cls = w.classes.values().next().unwrap().clone();
    cls.number = ClassNo(21);
    cls.name = "Armsman".into();
    w.classes.insert(cls.number, cls);
    // a shield (item 67, the fixture's shortsword, made a shield) and a throwing knife
    let shield = w.items.get_mut(&ItemNo(SHIELD)).unwrap();
    shield.item_type = ItemType::Armour;
    shield.worn = WornLocation::OffHand;
    shield.ac = 60;
    shield.dr = 10;
    let mut knife = w.items.get(&ItemNo(100)).unwrap().clone();
    knife.number = ItemNo(KNIFE);
    knife.name = "throwing knife".into();
    w.items.insert(knife.number, knife.clone());
    for (n, name, min, max) in [
        (MJOLNIR, "Mjolnir", 12, 28),
        (GAVEL, "Incineration Gavel", 10, 24),
    ] {
        let mut it = knife.clone();
        it.number = ItemNo(n);
        it.name = name.into();
        it.mindmg = min;
        it.maxdmg = max;
        w.items.insert(it.number, it);
    }
    w.script_setup = Some(Arc::new(ScriptSetup {
        sources: vec![
            ("classes/armsman.lua".into(), ARMSMAN.into()),
            ("zz_probe.lua".into(), PROBE.into()),
        ],
        memory: 16 * 1024 * 1024,
        lock: IdLock::parse(
            "class armsman = 21\nitem throwing_knife = 9000\nitem mjolnir = 9001\n\
             item incineration_gavel = 9002\n",
        )
        .unwrap(),
    }));
    lua::start(&mut w).expect("the Armsman script starts");
    w
}

fn armsman(w: &mut World, name: &str, level: u16) -> SessionId {
    let id = kang(w, name, MessageLevel::High);
    let c = w.session_mut(id).unwrap().character.as_mut().unwrap();
    c.class = ClassNo(21);
    c.level = level;
    c.readied = -1;
    id
}

fn wear_shield(w: &mut World, id: SessionId) {
    let c = w.session_mut(id).unwrap().character.as_mut().unwrap();
    c.worn[0] = ItemNo(SHIELD);
}

fn said(w: &mut World, id: SessionId, line: &str) -> Vec<String> {
    lines(w, id);
    execute_input(w, id, line, false);
    lines(w, id)
}

/// The last blow the probe saw by `who`.
fn last_blow(_w: &World, who: &str) -> Table {
    let seen: Table = lua::host().unwrap().global("seen").unwrap();
    let mut found = None;
    for t in seen.sequence_values::<Table>().flatten() {
        if t.get::<String>("who").unwrap() == who {
            found = Some(t);
        }
    }
    found.unwrap_or_else(|| panic!("no blow by {who}"))
}

/// Rounds pass: the combat-round tick, without the fight.
fn rounds(w: &mut World, n: usize) {
    for _ in 0..n {
        lua::on_round(w);
    }
}

#[test]
fn tactic_shows_changes_and_keeps_its_rules() {
    let mut w = setup();
    let id = armsman(&mut w, "Kasimir", 6);
    let out = said(&mut w, id, "tactic");
    assert!(
        out.contains(&"Your tactic: Balanced.".to_owned()),
        "{out:?}"
    );
    assert!(
        out.iter()
            .any(|l| l.contains("Aggressive") && l.contains("Precise")),
        "{out:?}"
    );
    // above your level
    assert_eq!(
        said(&mut w, id, "tactic threat"),
        vec!["You have not learned that tactic."]
    );
    // a shield rule
    assert_eq!(
        said(&mut w, id, "tactic defensive"),
        vec!["You must have a shield equipped to use Defensive Tactics."]
    );
    let out = said(&mut w, id, "tactic aggr");
    assert!(
        out.contains(&"You take up Aggressive Tactics.".to_owned()),
        "{out:?}"
    );
    // once every 5 rounds
    assert_eq!(
        said(&mut w, id, "tactic precise"),
        vec!["You can't change tactics for 5 more rounds."]
    );
    rounds(&mut w, 5);
    assert!(
        said(&mut w, id, "tactic precise").contains(&"You take up Precise Tactics.".to_owned())
    );
    lua::stop();
}

#[test]
fn a_shield_put_on_under_precise_drops_to_balanced() {
    let mut w = setup();
    let id = armsman(&mut w, "Kasimir", 6);
    said(&mut w, id, "tactic precise");
    wear_shield(&mut w, id);
    lua::on_equip_changed(&mut w, id);
    let out = lines(&mut w, id);
    assert!(
        out.iter().any(|l| l.contains("fall back to Balanced")),
        "{out:?}"
    );
    lua::stop();
}

#[test]
fn other_classes_get_the_stock_words() {
    let mut w = setup();
    let other = kang(&mut w, "Bob", MessageLevel::High);
    let out = said(&mut w, other, "tactic");
    assert!(!out.iter().any(|l| l.contains("Your tactic")), "{out:?}");
    let out = said(&mut w, other, "strike");
    assert!(
        !out.iter().any(|l| l.contains("crushing strike")),
        "{out:?}"
    );
    lua::stop();
}

fn blow_after(w: &mut World, id: SessionId, rat: ActiveMonsterId) -> (i64, i64, i64, i64, i64) {
    round(w, id, rat);
    let b = last_blow(w, "Kasimir");
    (
        b.get("energy").unwrap(),
        b.get("crit").unwrap(),
        b.get("hit").unwrap(),
        b.get("min").unwrap(),
        b.get("max").unwrap(),
    )
}

#[test]
fn tactics_change_the_armsmans_blows() {
    let mut w = setup();
    let id = armsman(&mut w, "Kasimir", 30);
    let rat = spawn(&mut w, RAT, ARENA, 1);
    if let Some(m) = w.active_monsters.values_mut().find(|m| m.number == rat) {
        m.hp = 30000;
        m.maxhp = 30000;
    }
    let (e0, c0, h0, min0, max0) = blow_after(&mut w, id, rat);
    said(&mut w, id, "tactic aggressive");
    let (e1, c1, h1, _, _) = blow_after(&mut w, id, rat);
    assert_eq!(e1, (e0 * 100 / 120).max(200));
    assert_eq!(c1, c0 + 5);
    assert_eq!(h1, h0);
    rounds(&mut w, 5);
    said(&mut w, id, "tactic precise");
    let (_, _, h2, min2, max2) = blow_after(&mut w, id, rat);
    assert_eq!(h2, h0 + 50);
    assert_eq!(min2, min0 * 120 / 100);
    assert_eq!(max2, (max0 * 90 / 100).max(min2));
    rounds(&mut w, 5);
    said(&mut w, id, "tactic destroyer");
    let (_, _, h3, _, _) = blow_after(&mut w, id, rat);
    assert_eq!(h3, h0 + 20);
    lua::stop();
}

#[test]
fn a_shields_armour_counts_twice_defending_and_not_at_all_aggressive() {
    let mut w = setup();
    let id = armsman(&mut w, "Kasimir", 30);
    wear_shield(&mut w, id);
    let rat = spawn(&mut w, RAT, ARENA, 1);
    monster_round(&mut w, rat, id);
    let base = last_blow(&w, "giant rat");
    let (dv0, dr0): (i64, i64) = (base.get("dv").unwrap(), base.get("dr").unwrap());
    said(&mut w, id, "tactic defensive");
    monster_round(&mut w, rat, id);
    let b = last_blow(&w, "giant rat");
    assert_eq!(b.get::<i64>("dv").unwrap(), dv0 + 6);
    assert_eq!(b.get::<i64>("dr").unwrap(), dr0 + 10);
    rounds(&mut w, 5);
    said(&mut w, id, "tactic aggressive");
    monster_round(&mut w, rat, id);
    let b = last_blow(&w, "giant rat");
    assert_eq!(b.get::<i64>("dv").unwrap(), dv0 - 6);
    assert_eq!(b.get::<i64>("dr").unwrap(), dr0 - 10);
    let _ = alive(&w, rat);
    lua::stop();
}

#[test]
fn maneuvers_open_by_level_and_recover_by_rounds() {
    let mut w = setup();
    let id = armsman(&mut w, "Kasimir", 3);
    assert_eq!(
        said(&mut w, id, "kick"),
        vec!["You have not learned to kick yet."]
    );
    assert_eq!(
        said(&mut w, id, "strike"),
        vec!["You set your feet for a crushing strike."]
    );
    assert_eq!(
        said(&mut w, id, "strike"),
        vec!["You can't strike for 2 more rounds."]
    );
    rounds(&mut w, 2);
    assert_eq!(
        said(&mut w, id, "strike"),
        vec!["You set your feet for a crushing strike."]
    );
    lua::stop();
}

#[test]
fn destroyer_gives_a_second_strike_and_holds_the_tactic() {
    let mut w = setup();
    let id = armsman(&mut w, "Kasimir", 30);
    said(&mut w, id, "tactic destroyer");
    rounds(&mut w, 5);
    assert_eq!(
        said(&mut w, id, "strike"),
        vec!["You set your feet for a crushing strike."]
    );
    assert_eq!(
        said(&mut w, id, "strike"),
        vec!["You set your feet for a crushing strike."]
    );
    assert_eq!(
        said(&mut w, id, "strike"),
        vec!["You can't strike for 2 more rounds."]
    );
    assert_eq!(
        said(&mut w, id, "tactic balanced"),
        vec!["You can't change tactics until your maneuvers recover."]
    );
    rounds(&mut w, 2);
    assert!(
        said(&mut w, id, "tactic balanced").contains(&"You take up Balanced Tactics.".to_owned())
    );
    lua::stop();
}

#[test]
fn a_strike_is_harder_to_land_and_doubles_a_hit() {
    let mut w = setup();
    let id = armsman(&mut w, "Kasimir", 10);
    let rat = spawn(&mut w, RAT, ARENA, 1);
    if let Some(m) = w.active_monsters.values_mut().find(|m| m.number == rat) {
        m.hp = 30000;
        m.maxhp = 30000;
    }
    let (_, _, h0, _, _) = blow_after(&mut w, id, rat);
    said(&mut w, id, "strike");
    w.session_mut(id)
        .unwrap()
        .character
        .as_mut()
        .unwrap()
        .energy = 1000;
    let seen_before: Table = lua::host().unwrap().global("seen").unwrap();
    let n = seen_before.raw_len();
    round(&mut w, id, rat);
    let seen: Table = lua::host().unwrap().global("seen").unwrap();
    let first: Table = seen.get(n + 1).unwrap();
    // -25 + level/2 on the first blow only
    assert_eq!(first.get::<i64>("hit").unwrap(), h0 - 25 + 5);
    if seen.raw_len() > n + 1 {
        let second: Table = seen.get(n + 2).unwrap();
        assert_eq!(second.get::<i64>("hit").unwrap(), h0);
    }
    lua::stop();
}

#[test]
fn a_kick_puts_the_monster_off_balance_for_a_round() {
    let mut w = setup();
    let id = armsman(&mut w, "Kasimir", 10);
    let rat = spawn(&mut w, RAT, ARENA, 1);
    execute_input(&mut w, id, "a rat", false);
    monster_round(&mut w, rat, id);
    let h0: i64 = last_blow(&w, "giant rat").get("hit").unwrap();
    let out = said(&mut w, id, "kick");
    assert!(out.iter().any(|l| l.contains("off balance")), "{out:?}");
    monster_round(&mut w, rat, id);
    assert_eq!(
        last_blow(&w, "giant rat").get::<i64>("hit").unwrap(),
        h0 - 20
    );
    rounds(&mut w, 1);
    monster_round(&mut w, rat, id);
    assert_eq!(last_blow(&w, "giant rat").get::<i64>("hit").unwrap(), h0);
    lua::stop();
}

#[test]
fn threatening_and_stomp_draw_attacks() {
    let mut w = setup();
    let id = armsman(&mut w, "Kasimir", 10);
    let rat = spawn(&mut w, RAT, ARENA, 1);
    let draw = |w: &mut World| silvermere_engine::lua::combat::monster_draw(w, rat, id);
    assert_eq!(draw(&mut w), 0);
    said(&mut w, id, "tactic threatening");
    assert_eq!(draw(&mut w), 10 + 5);
    said(&mut w, id, "stomp");
    assert_eq!(draw(&mut w), 10 + 5 + 20);
    rounds(&mut w, 1);
    assert_eq!(draw(&mut w), 15, "the stomp lasts a round");
    lua::stop();
}

#[test]
fn duck_and_cover_sets_the_resistance() {
    let mut w = setup();
    let id = armsman(&mut w, "Kasimir", 15);
    wear_shield(&mut w, id);
    said(&mut w, id, "tactic duck");
    let userid = w.session(id).unwrap().player().unwrap().userid.clone();
    assert_eq!(w.script_mods[&userid].resist, 25);
    rounds(&mut w, 5);
    said(&mut w, id, "tactic balanced");
    assert!(!w.script_mods.contains_key(&userid));
    lua::stop();
}

#[test]
fn throw_uses_the_best_thrown_item_in_the_pack() {
    let mut w = setup();
    let id = armsman(&mut w, "Kasimir", 10);
    let _rat = spawn(&mut w, RAT, ARENA, 1);
    execute_input(&mut w, id, "a rat", false);
    assert_eq!(
        said(&mut w, id, "throw"),
        vec!["You have nothing to throw."]
    );
    // the failed throw gave its charge back
    {
        let c = w.session_mut(id).unwrap().character.as_mut().unwrap();
        c.items[1] = ItemNo(KNIFE);
        c.itemuses[1] = -1;
    }
    let out = said(&mut w, id, "throw");
    assert!(
        out.iter()
            .any(|l| l.starts_with("You throw your throwing knife at giant rat")),
        "{out:?}"
    );
    assert!(
        w.session(id)
            .unwrap()
            .player()
            .unwrap()
            .items
            .contains(&ItemNo(KNIFE)),
        "it comes back"
    );
    lua::stop();
}

#[test]
fn a_tactic_is_kept_with_the_character() {
    let mut w = setup();
    let id = armsman(&mut w, "Kasimir", 10);
    said(&mut w, id, "tactic aggressive");
    let account = w.session(id).unwrap().account.as_ref().unwrap().id;
    assert_eq!(w.script_state[&account]["tactic"], "sAggressive");
    lua::stop();
}

/// The pack: the knife in slot 1 and `extra` in slot 2.
fn pack(w: &mut World, id: SessionId, extra: i32) {
    let c = w.session_mut(id).unwrap().character.as_mut().unwrap();
    c.items[1] = ItemNo(KNIFE);
    c.itemuses[1] = -1;
    c.items[2] = ItemNo(extra);
    c.itemuses[2] = -1;
}

fn tough(w: &mut World) {
    for m in w.active_monsters.values_mut() {
        m.hp = 30000;
        m.maxhp = 30000;
    }
}

fn hp(w: &World, mon: ActiveMonsterId) -> i16 {
    w.active_monsters
        .values()
        .find(|m| m.number == mon)
        .unwrap()
        .hp
}

#[test]
fn a_plain_throw_never_picks_mjolnir_or_the_gavel() {
    let mut w = setup();
    let id = armsman(&mut w, "Kasimir", 10);
    let _rat = spawn(&mut w, RAT, ARENA, 1);
    execute_input(&mut w, id, "a rat", false);
    pack(&mut w, id, MJOLNIR);
    let out = said(&mut w, id, "throw");
    assert!(
        out.iter()
            .any(|l| l.starts_with("You throw your throwing knife")),
        "{out:?}"
    );
    rounds(&mut w, 2);
    assert_eq!(
        said(&mut w, id, "throw spear"),
        vec!["You have no spear to throw."]
    );
    lua::stop();
}

#[test]
fn mjolnir_strikes_every_foe_stuns_the_target_and_recovers_slowly() {
    let mut w = setup();
    let id = armsman(&mut w, "Kasimir", 10);
    let rat = spawn(&mut w, RAT, ARENA, 1);
    let other = spawn(&mut w, RAT, ARENA, 2);
    tough(&mut w);
    execute_input(&mut w, id, "a rat", false);
    pack(&mut w, id, MJOLNIR);
    let out = said(&mut w, id, "throw mjolnir");
    assert!(
        out.contains(&"You hurl Mjolnir, and lightning cracks through the room!".to_owned()),
        "{out:?}"
    );
    let struck = out
        .iter()
        .filter(|l| l.starts_with("Lightning strikes giant rat for "))
        .count() as i16;
    assert!(struck >= 1, "{out:?}");
    // 12-28 lightning, +150%: 30 to 70 for each foe struck
    let lost = (30000 - hp(&w, rat)) + (30000 - hp(&w, other));
    assert!(
        (30 * struck..=70 * struck).contains(&lost),
        "{lost} for {struck}"
    );
    assert!(
        out.iter().any(|l| l.ends_with("reels, stunned!")),
        "{out:?}"
    );
    assert_eq!(w.script_stuns.len(), 1);
    // the throw's 2 rounds and Mjolnir's 3 more
    assert_eq!(
        said(&mut w, id, "throw"),
        vec!["You can't throw for 5 more rounds."]
    );
    lua::stop();
}

#[test]
fn the_gavel_sets_its_target_burning_for_five_rounds() {
    let mut w = setup();
    let id = armsman(&mut w, "Kasimir", 10);
    let rat = spawn(&mut w, RAT, ARENA, 1);
    tough(&mut w);
    execute_input(&mut w, id, "a rat", false);
    pack(&mut w, id, GAVEL);
    let out = said(&mut w, id, "throw incin");
    assert!(
        out.contains(&"You hurl the Incineration Gavel at giant rat!".to_owned()),
        "{out:?}"
    );
    if out.iter().any(|l| l == "It misses.") {
        assert_eq!(hp(&w, rat), 30000);
    } else {
        // 10-24 fire, +100%
        let lost = 30000 - hp(&w, rat);
        assert!((20..=48).contains(&lost), "{lost}");
        let before = hp(&w, rat);
        rounds(&mut w, 5);
        let burned = before - hp(&w, rat);
        assert!((5 * 15..=5 * 25).contains(&burned), "{burned}");
        let after = hp(&w, rat);
        rounds(&mut w, 1);
        assert_eq!(hp(&w, rat), after, "the fire is out");
    }
    lua::stop();
}
