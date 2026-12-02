# Armsman: implementation plan

Status: **plan settled, not started.** Builds what [Armsman.md](Armsman.md) describes. Fork-only,
following the War Mage, Warden and Dervish: class data goes in `content/`, and new rules
go behind fork abilities in `silvermere-types/src/fork.rs`, so stock classes don't change.

- [What the class needs](#what-the-class-needs)
- [Decisions](#decisions)
- [Where the code lives](#where-the-code-lives)
- [Order of work](#order-of-work)
- [Step 1: abilities and class content](#step-1-abilities-and-class-content)
- [Step 2: tactic and maneuver rules (pure)](#step-2-tactic-and-maneuver-rules-pure)
- [Step 3: the TACTIC command and tactic state](#step-3-the-tactic-command-and-tactic-state)
- [Step 4: tactics in combat](#step-4-tactics-in-combat)
- [Step 5: maneuver framework, Strike and Sweep](#step-5-maneuver-framework-strike-and-sweep)
- [Step 6: Kick and Stomp](#step-6-kick-and-stomp)
- [Step 7: throwing weapons and Throw](#step-7-throwing-weapons-and-throw)
- [Step 8: balance sim and play-testing](#step-8-balance-sim-and-play-testing)
- [Working rules](#working-rules)
- [Risks](#risks)

## What the class needs

| Part | Design | New code? |
|---|---|---|
| Class record | HP 6-10, Combat Good, any weapon, any armour, no magic | content only |
| Tactics | 10 stances, Balanced by default, unlocked by level; three need a shield and one forbids it | yes: a stance on the character, changes applied when fighters are built, a few hooks in the round |
| Maneuvers | 5 commands, unlocked at levels 2/4/6/8/10, each with its own cooldown in rounds | yes: cooldowns, new commands, short-lived effects on monsters |
| Throwing weapons | 6 new weapons in 6 stock shops; any class can wield them, and Throw uses them from the pack | content plus one fork item ability |

## Decisions

Settled 2026-11-29. These fill the gaps in [Armsman.md](Armsman.md); the steps below
build exactly this.

**Intent.** The Armsman is meant to **replace the stock Warrior** and become the new 100%
experience baseline; the other classes' experience will be lowered to match (Thieves get
a similar treatment) before balance testing. That rebalance is outside this plan. For now
the Armsman is set to 130%.

| # | Question | Decision |
|---|---|---|
| 1 | Accuracy units | **Percent of the final hit chance.** Precise +50% turns a 40% blow into 60%. The result is clamped back into stock's 10-99% after the multiply. Strike (-25% + 1% per 2 levels), Kick (-20% to the target's hit chance), Aegis (-10% enemy), Destroyer (+20%), Tranquil (+5%), Counter (-10%) all work the same way |
| 2 | Swing speed | **Energy cost × 100 / (100 + %)**, then the stock 200 floor. Aggressive +20% → 100/120 (exactly 20% more blows); Defensive -10% → 100/90; Tranquil +5% → 100/105 |
| 3 | Class numbers | Class **21**, fighting **4** (Warrior's "Good"), experience **130%**, titles block **3024** with the ranks drafted below |
| 4 | Tactic unlocks | **Spread over levels 1-30**, each level a content value: Balanced, Aggressive, Defensive 1; Precise 5; Threatening 8; Counter Attack 12; Duck and Cover 15; Tranquil 20; Destroyer 25; Aegis 30 (proposed, tunable) |
| 5 | Changing tactics | **Any time, in combat or out, at most once every 5 combat rounds**; the change applies from the next round. Destroyer's and Aegis's lock still applies on top. The tactic is kept across logout |
| 6 | Strike/Bash name | **`STRIKE` only.** No Armsman `BASH`; stock BASH (the Warrior's attack and door bashing) is untouched |
| 6b | KICK | **Shared word.** A class with the `ManeuverKick` ability and without the stock `Kick` ability gets the maneuver; Mystics keep the stock move |
| 7 | Duck and Cover | **Requires a shield**, refused like Defensive: "You must have a shield equipped to use Duck and Cover Tactics." |
| 8 | Aggressive knockdown | **Requires a shield.** The shield stays worn and gives no AC/DR, but its stats set the knockdown chance (10×DR + AC) against your target. No shield, no knockdown |
| 9 | Sweep | **Every hostile monster in the room**, one blow each, next round, in place of the round's blows. A monster swept that wasn't fighting you joins the fight |
| 10 | Throw | **The best throwing weapon in the pack** (not the wielded one), one blow at your target outside the round's energy; the item stays in the pack |
| 11 | Cooldowns | **Count down on every combat-round tick**, in a fight or not |
| 12 | PvP | **Maneuvers and their enemy effects work on monsters only** in the first version. Tactics apply in PvP, since they change only the Armsman's own fighter |
| 13 | Weapon table | No level requirement for Throwing Dagger, Hammer and Axe; Dagger, Spike and both Axes are **1H sharp**, both Hammers **1H blunt**; the empty row is dropped |

### Level titles (draft)

Sixteen ranks in the stock level bands, block 3024, the same for either sex. The last
rank runs to 110 and is the class's own name, as the Assassin's and Dervish's are.

| Levels | Title | Levels | Title |
|---|---|---|---|
| 1 | Recruit | 35-39 | Captain |
| 2-4 | Levy | 40-44 | Knight |
| 5-9 | Footman | 45-49 | Banneret |
| 10-14 | Man-at-Arms | 50-54 | Commander |
| 15-19 | Sergeant | 55-59 | Marshal |
| 20-24 | Veteran | 60-64 | Royal Guard |
| 25-29 | Shieldbearer | 65-69 | King's Bodyguard |
| 30-34 | Lieutenant | 70-110 | Armsman |

## Where the code lives

| Area | Files |
|---|---|
| Fork abilities | `crates/silvermere-types/src/fork.rs` (codes 1022+, `FORK_ABILITIES`) |
| Class, titles, HELP, weapons, shop stock | `content/classes.toml`, `content/help.toml`, `content/world.toml` |
| Pure rules | new `crates/silvermere-rules/src/combat/tactics.rs`, `.../combat/maneuvers.rs` |
| Fighter construction | `crates/silvermere-rules/src/combat/fighter.rs` (`player_fighter`, armour loop at ~l.344) |
| Hit resolution | `crates/silvermere-rules/src/combat/attack.rs` (`resolve`, `hit_chance`) |
| Monster target choice | `crates/silvermere-rules/src/monster_ai.rs` (`choose`, `roll`) and `crates/silvermere-engine/src/monsters/combat_ai.rs` |
| Player round / monster blows | `crates/silvermere-engine/src/combat/attack.rs`, `.../combat/autocombat.rs` |
| Elemental resistance | `crates/silvermere-rules/src/spells/resist.rs` |
| Commands | new `crates/silvermere-engine/src/commands/{tactic,maneuver}.rs`, hooked in `commands/input.rs` beside `try_offhand` |
| Messages | `crates/silvermere-text/messages/catalogue.toml`, `crates/silvermere-text/src/msg.rs` |
| Monster short-lived effects | session-side state keyed by `ActiveMonsterId` in the engine, *not* new fields on the stock `ActiveMonster` record |

## Order of work

Each step is one branch and one PR on the fork, and each leaves the server working.

| Step | What | Depends on | Size |
|---|---|---|---|
| 1 | Fork abilities, class 21 content, HELP | none | small, mostly data |
| 2 | Tactic and maneuver rules as pure functions | 1 (codes) | medium |
| 3 | `TACTIC` command, kept tactic, unlock levels, shield checks, change cooldown, lock | 2 | small |
| 4 | Tactic effects in combat (fighter, targeting, counter, knockdown, resist) | 2, 3 | largest |
| 5 | Maneuver cooldowns, `STRIKE`, `SWEEP`, Destroyer's second charge | 2, 4 | medium |
| 6 | `KICK`, `STOMP`, monster effects, Aegis's second charge | 5 | medium |
| 7 | Throwing weapons in shops, `THROW` | 5 | medium |
| 8 | Balance sim, telnet and MegaMud play-tests, tuning | 4-7 | open |

Steps 6 and 7 don't depend on each other and can run in parallel after 5.

## Step 1: abilities and class content

Fork abilities (codes 1022 and up):

| Name | On | Value | Hidden |
|---|---|---|---|
| `Tactics` | class | 1 = may use TACTIC | no |
| `Tactic` | character | the current tactic's id (0 = Balanced) | yes |
| `TacticAggressive` ... `TacticAegis` (9) | class | level the tactic unlocks at (Decision 4) | yes |
| `TacticChangeRounds` | class | rounds between tactic changes (5) | yes |
| `ManeuverStrike` / `Kick` / `Stomp` / `Throw` / `Sweep` | class | level it unlocks at (2/4/6/8/10) | yes |
| `Thrown` | item | marks a throwing weapon for THROW | no |

Keeping each unlock level and the change cooldown as ability values (like
`ChainmailAtLevel`) lets content tune them without code.

Content: `[[class]] number = 21, name = "Armsman"`, `hp = "6-10"`, `fighting = 4`,
`exp = 130`, `magic = "None"`, `weapons = "Any"`, `armour = "Any"` (plate), the abilities
above. Then `[class.titles] block = 3024` with the [drafted ranks](#level-titles-draft), and an `Armsmen` HELP topic built from the design's lore
paragraph. HELP also needs a `TACTICS` topic and a `MANEUVERS` topic listing each one's
effect and cooldown.

**Tests:** `content check` passes; a new Armsman has the right HP range and abilities, and
the right title at levels 1, 25 and 70; the
hidden abilities don't show on the player's stat screens; fork codes don't collide (the
existing `fork_codes_are_not_stock_codes` test covers this).

## Step 2: tactic and maneuver rules (pure)

`combat/tactics.rs`:

```rust
pub enum Tactic { Balanced, Aggressive, Defensive, Threatening, Precise,
                  CounterAttack, DuckAndCover, Tranquil, Destroyer, Aegis }

pub struct TacticMods {
    pub speed_pct: i32,          // swing speed: Aggressive +20, Defensive -10, Tranquil +5;
                                 //   cost = cost * 100 / (100 + speed_pct)  (Decision 2)
    pub crit_add: i32,           // Aggressive +5, Tranquil +5
    pub no_crit: bool,           // Defensive
    pub hit_pct: i32,            // % of final hit chance: Precise +50, Destroyer +20, Tranquil +5
    pub min_dmg_pct: i32,        // Precise +20
    pub max_dmg_pct: i32,        // Precise -10, Tranquil +5 (both ends)
    pub shield: ShieldUse,       // Normal | Ignored (Aggressive) | Doubled (Defensive)
    pub ac_add: i32, pub dr_add: i32,      // Counter -5/-1, Tranquil +5/+1
    pub draw_attacks: i32,       // Threatening 10 + level/2
    pub elem_resist: i32,        // Duck and Cover 10 + level
    pub enemy_hit_pct: i32,      // Aegis -10
    pub counter_chance: i32,     // Counter 25
}

pub fn mods(t: Tactic, level: u16) -> TacticMods;
pub fn shield_rule(t: Tactic) -> ShieldRule;          // Required (Defensive, Duck and Cover) | Forbidden (Precise) | Any
pub fn apply_hit_pct(chance: i32, pct: i32) -> i32;    // chance * (100 + pct) / 100, clamped 10..=99
pub fn knockdown_chance(shield: Option<(i32, i32)>) -> i32;   // 10*dr + ac; 0 without a shield
```

The damage rule clamps so the minimum never goes above the maximum (Precise can do that
on narrow weapons).

`combat/maneuvers.rs`:

```rust
pub enum Maneuver { Strike, Kick, Stomp, Throw, Sweep }
pub struct Spec { base_cooldown: u8, instant: bool }   // 2/2/3/2/5; Kick, Stomp, Throw instant
pub struct Cooldowns { ready_in: [[u8; 2]; 5] }        // two charges per maneuver
impl Cooldowns {
    fn charges(t: Tactic, m: Maneuver) -> usize;   // 2 for Destroyer on Strike/Sweep/Throw, Aegis on Kick/Stomp
    fn cooldown(t: Tactic, m: Maneuver) -> u8;     // Stomp -1 under Threatening
    fn try_use(&mut self, t, m) -> Result<(), u8>; // Err = rounds left
    fn tick(&mut self);
    fn locks_tactic(&self) -> bool;                // second charge still cooling down
}
pub fn strike_hit_pct(level: u16) -> i32;          // -25 + level/2, as a % of hit chance
```

**Tests:** a table test for every tactic's `mods` at levels 1, 10 and 50; proptests that
energy is never under 200 after the change, that min ≤ max, and that `apply_hit_pct`
stays in 10-99; the cooldown state machine (two charges, Threatening's Stomp, the lock clears
exactly when the second charge is ready); the knockdown example in the design (Tower
Shield 6/1 gives 16%, no shield gives 0).

## Step 3: the TACTIC command and tactic state

- `TACTIC` alone shows your tactic and the ones your level allows. `TACTIC <name>` matches
  by prefix and sets the hidden `Tactic` character ability, which saves like `PetKind`.
  The new tactic applies from the next combat round.
- Unlock levels: a tactic above your level is refused ("You have not learned that
  tactic.").
- Change cooldown: at most one change every `TacticChangeRounds` (5) combat rounds, in
  combat or out ("You can't change tactics for N more rounds."). The counter is session
  state and ticks with the maneuver cooldowns.
- Shield checks, with the design's exact error lines: Defensive and Duck and Cover refuse
  without a worn off-hand armour item. Precise refuses with one.
- Equipment changes: if you wear or remove a shield so your tactic is no longer allowed,
  go back to Balanced with a message. That's a hook in `items/equip.rs` `wear_armour` /
  `remove_armour`, so a shield can't be swapped in after you pick. A forced drop to
  Balanced doesn't wait for, or start, the change cooldown.
- Lock: refuse while `Cooldowns::locks_tactic()` is true, and say how many rounds are
  left.
- Without the `Tactics` class ability, TACTIC stays an unknown command, as OFFHAND does.

**Tests:** engine tests that each shield rule refuses with the right message; unlock
levels; a second change inside 5 rounds is refused and the sixth round allows it; removing a
shield under Defensive drops you to Balanced; the tactic is kept after save and load;
non-Armsmen get the stock unknown-command text.

## Step 4: tactics in combat

Each hook below runs only when the fighter's class has `Tactics`, so stock behaviour is
the same.

| Effect | Hook |
|---|---|
| Energy, crit, no-crit, damage range, AC/DR adds | at the end of `player_fighter`. Pass `TacticMods` in, `Default` = unchanged |
| Shield ignored or doubled | the armour loop in `player_fighter`: find the `OffHand` armour piece and add its AC/DR 0×, 1× or 2× |
| Hit-chance percent (Decision 1) | an extra `hit_pct` argument to `resolve`: `apply_hit_pct` on the result of `hit_chance()`, then the stock clamp |
| Aegis enemy accuracy | the same argument, on monster-against-Armsman blows (`monster_side` / `player_side` in `engine/combat/attack.rs`) |
| Threatening (draw attacks) | `monster_ai::Candidate` gets `draw: i32`, added to `base` in `roll`. 0 for everyone else, so the stock roll order is unchanged |
| Duck and Cover | add `elem_resist` to every element's resistance where `resist.rs` reads the player's ResistFire/Cold/... totals |
| Aggressive knockdown | only with a shield worn: after the player's round, roll `knockdown_chance` once against the current target. On success set `ActiveMonsterFlags::DOWN`, `downrounds = 1`, and say the stock "knocked down" line |
| Counter Attack | in the monster-blow path (`engine/combat/attack.rs`, near l.905), after a hit is rolled (*even for 0 damage*), roll 25%. Once a round, one blow with `hit_pct -10`, `crit_add +level`, outside the round's energy |

Lay out the order: tactic changes go in after stock ability and spell bonuses and before
the stock clamps (energy floor, crit compression), so they stack the same way every time.

**Tests:** seeded-RNG engine tests for each tactic against a test monster (blows a round,
crit rate, damage range, AC/DR shown by the stats screen, Threatening's draw shift over
many rounds, a counter on a 0-damage hit, at most one counter a round, a knockdown at
the Tower Shield's 16% and none without a shield); a check that a stock Warrior's numbers are unchanged with the
hooks in place.

## Step 5: maneuver framework, Strike and Sweep

- **Cooldown state:** `Cooldowns` lives in the player's session state (not saved; it
  resets at logout). It ticks in the combat-round cycle, in a fight or not (Decision 11).
- **Commands:** `commands/maneuver.rs` handles `STRIKE` and `SWEEP` (and in later steps
  `KICK`, `STOMP`, `THROW`). Each one checks the unlock level from the class ability, then
  the cooldown ("You can't do that for N more rounds."), then the target.
- **Queued maneuvers:** Strike and Sweep set a "next round" flag. In the next player
  round in `autocombat.rs`:
  - *Strike:* the first blow gets `hit_pct = strike_hit_pct(level)` and doubled damage
    on a hit (after damage reduction, like the stock bash multiplier). The other blows
    are normal.
  - *Sweep:* the round's blows are replaced by one blow at every hostile monster in the
    room (Decision 9: one that starts fights by alignment, or is already fighting
    you), all with the normal blow's values. Each one swept that wasn't fighting you is
    engaged, as if you'd attacked it.
- **Destroyer:** the second Strike/Sweep/Throw charge, and the tactic lock while that
  charge cools down.
- **Messages:** new `Msg` variants for the caster and the room ("You set your feet and
  strike hard!", "You sweep your <weapon> through your foes!"), plus the refusal lines.

**Tests:** level gating (a level-1 Armsman gets "you haven't learned"); cooldowns; Strike's
first-blow change and doubled damage under a seeded RNG; Sweep hitting three hostile monsters
once each (and pulling an unengaged one into the fight) while a non-hostile one is
left alone; two Strikes in a row under Destroyer, then the lock; an `insta` snapshot of a
Strike round and a Sweep round.

## Step 6: Kick and Stomp

- **Instant:** both resolve right away, and they don't take energy from the round or the
  queued-maneuver slot.
- **Kick:** the target's hit chance is cut by 20% (`hit_pct -20`) for one round. **Stomp:** `+20` draw for the
  Armsman for one round (the same `Candidate.draw` as Threatening; the two add).
- **Monster effects:** a small table in engine state, `HashMap<ActiveMonsterId,
  MonsterEffects { hit_pct, rounds }>`. It's read where monster blows are built, ticked in
  the combat round, and the entry is cleared when the monster dies or despawns (the
  cleanup in `kill_monster.rs`). This keeps the stock `ActiveMonster` record unchanged.
- **Aegis:** the second Kick/Stomp charge, and the lock.
- **Threatening:** Stomp's cooldown goes from 3 to 2.
- **Name clash:** KICK reaches the Armsman's code only for a class with `ManeuverKick`
  and without the stock `Kick` ability. Mystics keep the stock move.

**Tests:** Kick's -20% shows on the next monster blow and is gone the round after; Stomp
plus Threatening add up in `choose`; a Mystic's KICK is unchanged; effects are cleaned up
when a monster dies.

## Step 7: throwing weapons and Throw

- **Content (`world.toml`):** six `[[item]]` records in the fork's item range, each
  `like` a stock weapon of the right type (Decision 13), with the design's damage, speed, strength,
  accuracy, encumbrance and level. The stock `BackstabMin`/`BackstabMax` abilities carry
  the "BS" values, plus `Thrown`.
- **Shops:** add each one to its shop's stock (Helfgrim's Blades 1/355, Colin's Maces
  1/354, Thuluk's Marvelous Axes 1/307, Jorah's 1H Sharp 1/3304, Axe of Fury 1/1336,
  Drotha's Deadly Weaponry 1/1344). Look up the shop numbers behind those rooms. If the
  overlay can't yet add to an existing stock shop, use a `[[shop]] like = <stock>` copy
  plus a `room_change`, as the Newhaven Weapon Shop does.
- **Wielding:** they're ordinary weapons, so any class allowed the type can wield them.
  No ammo is tracked.
- **THROW:** instant, with the best throwing weapon in the pack (Decision 10). One blow with that weapon's values (built
  with `player_fighter` as if wielded) at the current target. The item never leaves the
  pack. If the pack has no `Thrown` item, refuse with "You have nothing to throw."

**Tests:** `content check` passes and the items show in the right shops at the right
prices; a THROW blow uses the thrown weapon's damage, not the wielded one's; the item is
still in the pack afterwards; refusal without a throwing weapon; a backstab with a
throwing dagger gets the -15 min damage.

## Step 8: balance sim and play-testing

- Balance sim ([testing.md](testing.md)): compare an Armsman's damage per round and
  damage taken per round under each tactic against a stock Warrior at levels 5, 15, 30
  and 50, with the Armsman as the new 100% baseline. Things to watch: Precise's +50%, Tranquil's all-round +5% (it may beat
  Balanced everywhere), and Destroyer's two Strikes.
- Telnet and MegaMud: check that the new combat lines (counter, sweep, knockdown) don't
  break MegaMud's combat tracking.
- Tuning goes into content values and the `mods` table, not the structure.

## Working rules

- **Nothing is committed or pushed without your go-ahead**, step by step.
- Branches off the fork's `main`, one per step. PRs go to `jyurkiw/silvermere`, never
  upstream.
- The repo's checks run on every step: `cargo fmt`, `cargo clippy -D warnings`, the full
  test suite, `cargo deny check`, and the docs checks.
- Stock behaviour must not change. Every hook falls through when the class lacks the
  fork ability.
- Comments describe behaviour, never the original's internals.

## Risks

- **Hit-chance hook in `resolve`.** It's the most-tested function in the rules crate.
  The new field must default to zero, and it must not add an RNG call, or the
  differential harness will drift.
- **Target-choice roll order.** `choose` documents that its rolls happen in the game's
  order. `draw` only changes a threshold and adds no rolls, so the order is kept.
- **Counter-attacks inside the monster's blow.** This is new re-entrancy, a player blow
  in the middle of monster combat. Death and knockout checks have to run after it, and it
  must not start a second auto-combat.
- **Hit-chance multipliers near the cap.** As a percent of hit chance, Precise's +50% is
  worth most against hard targets and little against easy ones, which already sit near
  99%. Check this in the sim.
- **Replacing the Warrior.** The Armsman is meant to replace the stock Warrior, with the
  other classes' experience lowered to match. Hiding the Warrior and re-basing
  experience is later work. Until then, both classes are offered at creation.
- **Throwing weapons for everyone.** Any class can wield them, which changes stock
  backstab balance a little. The BS penalties are there for this.
