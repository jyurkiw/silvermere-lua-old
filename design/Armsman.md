# Armsman
## Alternate Warrior

Armsmen are the basic front-line fighters in any party. They are able to 
use any weapons and wear any armour, and have good Combat and Hit Points. 
They have no magical powers but can use any magical weapon or armour
piece they can find, as well as all the standard potions. Armsmen bring
a variety of strategies and tactics to the battlefield they can use to
crush their enemies. Armsmen make up the most elite members of the King's
Bodyguard and the upper echelons of the Royal Army.

* HP/level: 6-10
* Magic: None
* Combat: Good
* Weapons: Any
* Armor: Any
* Abilities: Tactics, Maneuvers.

# Maneuvers
You get all 5 maneuvers by level 10. At 2 (Strike/Bash), 4 (Kick), 6 (Stomp), 8 (Throw), 10 (Sweep)

* Strike/Bash - Strike hard with your next attack ([-25% + 1%/2 levels] accuracy on first attack round, but deal double damage if it hits). 2 rounds cooldown.
* Kick - Kick your opponent to knock them off-balance (Reduce target enemiy's accuracy by 20% for 1 round). 2 rounds cooldown. (instant maneuver)
* Stomp - Stomp your foot to intimidate and distract (+20% chance to be attacked). 3 rounds cooldown (instant maneuver).
* Sweep - Sweep your weapon through mutiple enemies (hits all enemies) next round instead of attacking. 5 rounds cooldown.
* Throw - Throw a hand weapon at a target (off-turn instant attack). 2 rounds cooldown. Requires hand weapon in inventory (non-consumable. See new weapon list)

# Tactics

## Balanced
Description: Neutral tactic. Works for all weapons and shields.
Notes: Default tactic.
Mechanics: None

## Aggressive
Description: Aggressive tactic. Gain swing speed and crit chance but sacrifice any equipped shield.
Mechanics: Gain 20% additional swing speed and 5% crit. Lose all shield defensive stats (armor and damage reduction). Gain a chance to knock an enemy down based on shield stats (% chance per round to "knock down" rooting enemies for 1 tick. % chance equal to 10*[shield damage reduction] + 1*[shield armor value]). Example: A Tower Shield is 6/1 so you would have a 10*1 + 1*6 = 16% chance per round to cause knockdown against a single enemy.

## Defensive
Description: Standard defense tactic. Requires a shield. Sacrifice offense for defense.
Mechanics: Requires a shield. Gives error message if not equipped with a shield. Doubles defensive stats gained from shield. Reduces attack speed by 10% and you cannot critically hit.
Error Message: You must have a shield equipped to use Defensive Tactics.

## Threatening
Description: Threaten enemies so they attack you.
Mechanics: All enemies have an additional (10 + 0.5/level)% chance to attack you. Reduces stomp maneuver cooldown by 1 round.

## Precise
Description: Focus on accuracy over damage. Shield forbidden.
Mechanics: Cannot be used with a shield. Gives error message if equipped with a shied.  +50% accuracy. +20% minimum damage. -10% maximum damage.
Error Message: You may not have a shield equipped when using Precise Tactics.

## Counter Attack
Description: Respond in kind when hit.
Mechanics: -5/1 AC. 25% chance to attack back when struck (even if AC defeats the damage so you can attack if they hit but deal no damage). Can attack back once per round. Counter attacks have -10% hit chance and +1%/level additional crit chance.

## Duck and Cover
Description: Take cover behind your shield to defeat magical attacks.
Mechanics: +10 + 1%/level resistance to all elemental damage.

## Tranquil
Description: Become one with the battlefield and bring peace with steel.
Mechanics: +5% accuracy, attack speed, damage, crit %, and +5/1 AC.

## Destroyer
Description: Bring ruin to your enemies.
Mechanics: +20% accuracy, and gives second independent cooldown for Strike/Bash, Sweep, and Throw maneuvers (cannot change tactics until independent cooldown is up).

## Aegis
Description: Stand fast and give no quarter.
Mechanics: -10% enemy accuracy, and gives second independent cooldown for Kick and Stomp maneuvers (cannot change tactics until independent cooldown is up).

# New Weapons

## Throwing Weapons
Can be equipped as a primary weapon like shuriken or any ranged weapon. We're not tracking ammo.

| Name                    | Type | Damage | Spd  | Str | Acc | Enc | Level | Shop Location (room #)            | Special           |
|-------------------------|------|--------|------|-----|-----|-----|-------|-----------------------------------|-------------------|
| Throwing Dagger         | 1HS  | 1-5    | 800  | 10  | 5   | 40  | -     | Helfgrim's Blades (1/355)         | BS Min Damage -15 |
| Throwing Hammer         | 1HB  | 3-11   | 1300 | 50  | 0   | 120 | -     | Colin's Maces (1/354)             | BS Min Damage -15 |
| Throwing Axe            | 1HS  | 2-10   | 1050 | 40  | 0   | 75  | -     | Thuluk's Marvelous Axes (1/307)   | BS Min Damage -15 |
| Glowing Throwing Dagger | 1HS  | 3-9    | 900  | 10  | 5   | 40  | 10    | Jorah's 1H Sharp (1/3304)         | Magical 1, BS Min Damage -10 |
| Glowing Throwing Axe    | 1HS  | 3-12   | 1150 | 40  | 3   | 75  | 10    | Jorah's 1H Sharp (1/3304)         | Magical 1, BS Min Damage -15 |
| Glowing Throwing Hammer | 1HB  | 5-13   | 1350 | 50  | 3   | 120 | 10    | Jorah's Tower, 1h Blunt Weapons (1/2329) | Magical 1, BS Min Damage -15 |
| Mithril Throwing Spike  | 1HS  | 4-11   | 1200 | 40  | 10  | 55  | 12    | Jorah's 1H Sharp (1/3304)         | BS Min Damage -5  |
| Dwarven Throwing Axe    | 1HS  | 5-16   | 1350 | 55  | 10  | 120 | 15    | Axe of Fury Weapon Store (6/1336) | BS Min Damage -20, BS Max Damage -25 |
| Mithril Throwing Hammer | 1HB  | 7-19   | 1450 | 65  | 5   | 120 | 20    | Drotha's Deadly Weaponry (6/1344) | BS Min Damage -20, BS Max Damage -30 |

Balance notes (2026-12-01), against stock weapons at the same level and in the same
shops, by average damage per 1000 energy (a rough guide that ignores level, agility and
crits):

- **Throwing Dagger** (3.8): a little better than the stock dagger (3.3) and knife (3.5).
  Str lowered from 30 to 10, since stock daggers need none.
- **Throwing Hammer** (5.4): Acc raised from -5 to 0 and Str lowered from 55 to 50, to sit
  just under the stock mace (5.6, Str 45).
- **Throwing Axe** (5.7): was 1-9 at speed 1150 and Str 45 (4.3), worse than the stock
  hatchet (5.5) in every way; now at hatchet parity.
- **Glowing throwing weapons** (dagger 6.7, axe 6.5, hammer 6.7): a level-10 step
  between the plain and mithril ones, made like the stock glowing broadsword (6.7) and
  glowing warhammer (6.5): level 10, Magical 1, Acc +3 (the dagger keeps the throwing
  dagger's +5). Sold in the Blue Tower, beside the glowing broadsword in Jorah's 1H
  Sharp.
- **Mithril Throwing Spike** (6.3): was 5-12 (7.1), which beat the stock fine throwing
  knife (5.9, Acc 10, level 15) by a lot at a lower level. Now just above it, paid for with
  Str 40 against the knife's 0, and still under the emerald-hilted rapier (7.9, level 12).
- **Dwarven Throwing Axe** (7.8): was 4-14 (6.7), well under the stock throwing hammers
  sold next door at the same level (8.2, Acc 10, Str 0). Now between them and the dwarven
  hammer (7.4, level 15), as the axe shop's thrown weapon.

The dwarves of Khazarad (map 6) sell these weapons, and the new ones were checked against
all of them:

| Shop | Weapons |
|---|---|
| Axe of Fury Weapon Store (6/1336) | battle axe, hatchet, greataxe, serrated battle axe, ebony greataxe, dwarven axe (L15, 6.4) |
| Drotha's Deadly Weaponry (6/1344) | fine broadsword, fine mace, fine greatsword, oaken staff, glowing broadsword, glowing warhammer, dwarven hammer (L15, 7.4), runic warhammer (L20, 8.4), **throwing hammers** (L15, 8.2), serrated dwarven axe (L15, 5.4, poison proc) |
| Dwarven General Store (6/1335) | quarterstaff, pickaxe |

The **fine throwing knife** is sold nearby by the Gypsy Man (6/124), not by the dwarves.
No stock axe is a throwing axe: the hatchet's description says it is "not designed for
throwing", so it stays as it is.
- **Mithril Throwing Hammer** (9.0): was 5-17 at speed 1500 (7.3), beaten on every stat
  by the cheaper level-15 stock throwing hammers sold in the same shop (8.2); now above
  them and the runic warhammer (8.4, level 20).

## Stock throwing weapons

These stock items are already throwing weapons, by name or by description. Content gives
them `Thrown` too, so THROW uses them, rather than adding near-copies:

| Stock item | Damage | Spd | Str | Acc | Enc | Level | Sold at | Special |
|---|---|---|---|---|---|---|---|---|
| fine throwing knife (926) | 3-10 | 1100 | 0 | 10 | 50 | 15 | Gypsy Man (6/124) | BS AV -10, BS Min Damage -15 |
| throwing hammers (1467) | 6-12 | 1100 | 0 | 10 | 50 | 15 | Drotha's Deadly Weaponry (6/1344) | BS Min Damage -5 |
| bloodstained chakram (1202) | 7-25 | 2300 | 75 | 5 | 150 | 35 | Lost City Weapons (16/330) | Magical 3 |
| bronze chakram (1203) | 6-30 | 2500 | 75 | 0 | 180 | 35 | Lost City Weapons (16/330) | |
| ethereal chakram (1204) | 6-30 | 2100 | 75 | 0 | 180 | 35 | not sold | Magical 3 |
| nexus chakram (798) | 10-35 | 2500 | 75 | 0 | 150 | 40 | Recycler (1/169, 1/291) | Magical 4 |
| sapphire chakram (1586) | 14-40 | 2100 | 60 | 0 | 160 | 50 | not sold | Magical 5; only classes 1, 3, 7 and 14 may use it |
| javelin (1190) | 7-22 | 2000 | 45 | 3 | 100 | 25 | Lost City Weapons, Back Room (16/331) | HitMagical 3 |
| stone javelin (1191) | 9-27 | 1800 | 55 | 6 | 150 | 35 | Lost City Weapons (16/330) | Magical 4 |
| midnight glare (1082) | 9-28 | 2000 | 0 | 5 | 50 | 40 | not sold | Magical 4; Gypsy only; "designed specifically to be thrown" |
| manriki-gusari (1252) | 4-21 | 1800 | 65 | 0 | 150 | 30 | Lost City Weapons, Back Room (16/331) | HitMagical 2, proc; Ninja only; "easily thrown" |

The javelins and chakrams give THROW a high-level end: one thrown blow from a level-25 to
50 weapon. Only classes that may use an item can throw it, so the midnight glare and the
manriki-gusari are marked for their own classes' sake; an Armsman can't use them.

The Ninja's shuriken and flaming star stay as they are.

An Armsman can fight with a chakram in melee and also throw it. That puts the limited
chakrams in demand by both uses, which is fine.

## Black Steel Chakram

A new chakram for around level 25, below the stock ones (35-50), with a poison proc.

| Name | Type | Damage | Spd | Str | Acc | Enc | Level | Shop Location (room #) | Special |
|---|---|---|---|---|---|---|---|---|---|
| Black Steel Chakram | 1HS | 7-23 | 2100 | 70 | 3 | 150 | 25 | Slum Store (Grungy Shop, 1/2324); Rhudaur Missile Weapons (2/2563) | Magical 2, BS AV -20, Thrown; poison proc: Auto Use 12% casting spider poison (spell 761) |

- **Damage:** 7.1 per 1000 energy, a little under the level-25 javelin (7.2) and the
  etched adamant broadsword (7.9). The poison makes up the gap. Speed, strength and
  weight are the chakram family's (speed 2100-2500, Str 60-75, Enc 150-180), so it reads
  as an early chakram, not a light weapon.
- **Poison:** done the stock way, with Auto Use (the chance) and One Time Cast (the spell),
  like the poisoned shuriken and the serrated dwarven axe. The strength sits between the
  stock poison weapons on either side of level 25:

  | Weapon | Level | Proc | Poison spell |
  |---|---|---|---|
  | poisoned shuriken, serrated dwarven axe | 15 | 20%, 10% | bites (spell 80): 8-12, 100 rounds |
  | **Black Steel Chakram** | **25** | **12%** | **spider poison (spell 761): 12-20, 100 rounds** |
  | fangblade | 35 | 7% | fangblade poison (spell 845): 15-35, 100 rounds |

  Spider poison is a stock poison spell that no item uses yet, so nothing else changes
  with it.
- **Thrown:** Throw can deliver the poison too, because THROW makes an ordinary blow with
  the weapon's values and the proc rides on the blow. Check this in play-testing; if the
  proc should be melee only, THROW skips Auto Use.
- **Shops:** the Slum Store sells unusual dark weapons up to level 15 (the bloodstained
  broadsword), and the Rhudaur Missile Weapon Shop sells bows, crossbows and slings, so a
  thrown chakram fits both.

## Limited throwing weapons

Two limited weapons built for THROW. Either can be wielded like any throwing weapon, but
its melee damage is kept low on purpose and its real power comes out only when thrown.

Limited stock weapons at levels 40-50 score about 13-14 damage per 1000 energy (Dusk
14.4, Feyr 13.8, nexus spear 12.8), and shop weapons at level 40 about 9. Both of these
melee below the shop weapons of their level.

| Name | Type | Damage | Spd | Str | Acc | Enc | Level | Limit | Where | Melee score |
|---|---|---|---|---|---|---|---|---|---|---|
| Mjolnir (Thor's hammer) | 1HB | 12-28 | 2400 | 80 | 5 | 150 | 50 | 1 | nowhere yet: a quest, to be designed | 8.3 |
| Incineration Gavel | 1HB | 10-24 | 2300 | 70 | 5 | 130 | 40 | 2 | high-level chest drops | 7.4 |

Both are Magical 5 (Mjolnir) and Magical 4 (the Gavel), and both carry `Thrown`.

### Mjolnir

**When thrown:**

- **Lightning area attack:** one blow at every hostile monster in the room (the same
  targets as Sweep), each with **+150% damage** (30-70) as **lightning** damage. Each
  monster's lightning resistance cuts its share.
- **Stun:** the throw's main target loses its next turn. This uses the stock knock-down
  (`DOWN` for one round), so a stunned monster makes no attacks that round.
- **Cooldown:** Throw's cooldown goes up by **3 rounds**, from 2 to 5.
- It comes back to the pack like any throwing weapon.

**In the game, but not obtainable:** the item record is installed with limit 1, but no
shop, monster or room has it until its quest is designed.

### Incineration Gavel

**When thrown:**

- **Thrown damage:** one blow at the main target with **+100% damage** (20-48), as fire.
- **Immolate:** the target burns for **15-25 fire damage a round for 5 rounds**, cut by
  its fire resistance. A second throw before the burn ends restarts it; burns don't
  stack.
- **Cooldown:** Throw's cooldown goes up by **4 rounds**, from 2 to 6.

The burn runs for 5 of the 6 rounds between throws, so most of the Gavel's damage comes
from the burn.

**Where it drops:** the high-level chests' two top weapon tables, at 1% each:

| Table | What's in it | The Gavel's slot |
|---|---|---|
| 9467 | level 40-55 weapons (cruel bone greatsword, jewel-encrusted warhammer, demon-carved halberd, the limited rod of might), then potions | 40-41, taken from the yellow potion's band (40-50 becomes 41-50) |
| 9468 | level 30-50 weapons (the arlysian set, the blackwood weapons, the templar greatsword), with 20% nothing | 19-20, taken from the "nothing" band (0-20 becomes 0-19) |

Weapon odds in both tables stay as they are. The roll follows the rod of might's
pattern for limited items: `giveitem <Gavel>:failitem <Gavel>:giveitem 1658` in 9467,
so the yellow potion is given instead once both Gavels exist. In 9468 a plain
`giveitem <Gavel>` falls back to nothing, the band it came from.

Those tables are reached from the bloodwood, burnt iron, ancient bone and great blackwood
chests. The colossal midnight dragon, Darken Beast Lord, Ozrinom the Vampire Lord, the
Dread Captain, the hanging tree and the rotting beholder drop those chests. Each
chest rolls the tables several times, so the chance of a Gavel per chest, before the
limit, works out at about:

| Chest | Gavel chance |
|---|---|
| ancient bone | 4.1% |
| bloodwood | 3.7% |
| burnt iron | 3.6% |
| great blackwood | 1.4% |

### How they fit the class

- **Melee loss against throw gain, at a glance:** wielding Mjolnir gives up about a
  third of a level-50 limited weapon's melee damage. In return, every 5 rounds it makes
  an area throw of about 50 damage a target and stuns one monster. Against a single
  monster that's a loss; against a group it's a big gain, and the stun is the real prize.
  The Gavel gives up about the same share of melee, and adds roughly 34 thrown damage
  plus 100 burn damage every 6 rounds. Both sets of numbers go through the balance sim.
- **Destroyer:** Destroyer's second Throw charge works with both. Each charge carries the
  weapon's extra cooldown, so two throws of Mjolnir in a row lock the tactic for 5 rounds.
- **Other classes:** anyone allowed a 1H blunt weapon can wield them in melee, at the low
  melee damage. Only an Armsman's THROW unlocks the thrown effects.

### Open questions

1. ~~Where the Gavel comes from.~~ **Decided:** the high-level chest drop tables.
2. ~~The Gavel's limit.~~ **Decided:** 2.
3. Mjolnir's quest: to be designed.
