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

| Name                    | Damage | Spd  | Str | Acc | Enc | Level | Shop Location (room #)            | Special           |
| Throwing Dagger         | 1-5    | 800  | 30  | 5   | 40  |       | Helfgrim's Blades (1/355)         | BS Min Damage -15 |
| Throwing Hammer         | 3-11   | 1300 | 55  | -5  | 120 |       | Colin's Maces (1/354)             | BS Min Damage -15 |
| Throwing Axe            | 1-9    | 1150 | 45  | 0   | 75  |       | Thuluk's Marvelous Axes (1/307)   | BS Min Damage -15 |
| Mithril Throwing Spike  | 5-12   | 1200 | 40  | 10  | 55  | 12    | Jorah's 1H Sharp (1/3304)         | BS Min Damage -5  |
| Dwarven Throwing Axe    | 4-14   | 1350 | 55  | 10  | 120 | 15    | Axe of Fury Weapon Store (1/1336) | BS Min Damage -20, BS Max Damage -25 |
| Mithril Throwing Hammer | 5-17   | 1500 | 65  | 5   | 120 | 20    | Drotha's Deadly Weaponry (1/1344) | BS Min Damage -20, BS Max Damage -30 |
|  |  |  |  |  |  |  |  () |  |
