# Skill reference index

Reference: [NiaMeowDB skill database](https://meowdb.com/msclassic/skills), accessed 2026-12-04. This describes MapleStory Classic, not v83; its damage, skills, and cast restrictions must be checked against v83 before implementation. Third-job details are marked by the site as pre-launch.

The IDs below are provisional matches to the local v83 skill names, not proof of identical behavior. Multiple IDs denote weapon-specific variants; parenthesized jobs identify skills moved between job tiers. “Not matched” includes renamed skills, new skills, and shared variants that need manual review. Cast-position labels reproduce the site’s class listings; an omitted label means no cast position was listed there. Hitbox, damage, animation, range, and v83 cast rules have not been verified for every row. Some Classic entries, including Precise Strikes, Claw Guard and Meso Saver, do not have the same-name entries in the original v83 skill archives; their descriptions also indicate different mechanics, so they should not be mapped by name alone. Run `OPENSTORY_DATA_DIR=/path/to/wz cargo test -p openstory-client audit_v83_skill_assets -- --ignored --nocapture` to export the original level data and current position policy to `target/ui-previews/skill-audit.csv`. Position-policy columns describe the current helper, not proof of the original cast rules or all client restrictions.


## Beginner

| Reference skill | v83 ID (provisional) | v83 skill name | Site cast position |
| --- | --- | --- | --- |
| [Three Snails](https://meowdb.com/msclassic/skills/beginner/three-snails) | 1000 | Three Snails | Ground Only |
| [Nimble Feet](https://meowdb.com/msclassic/skills/beginner/nimble-feet) | 1002 | Nimble Feet | Ground, Air, Or Rope |
| [Recovery](https://meowdb.com/msclassic/skills/beginner/recovery) | 1001 | Recovery | Ground, Air, Or Rope |

## Warrior

| Reference skill | v83 ID (provisional) | v83 skill name | Site cast position |
| --- | --- | --- | --- |
| [Improved HP Recovery](https://meowdb.com/msclassic/skills/warrior/improved-hp-recovery) | 1000000 | Improved HP Recovery | Passive |
| [Max HP Increase](https://meowdb.com/msclassic/skills/warrior/max-hp-increase) | 1000001 | Improved MaxHP Increase | Passive |
| [Iron Body](https://meowdb.com/msclassic/skills/warrior/iron-body) | 1001003 | Iron Body | Ground, Air, Or Rope |
| [Power Strike](https://meowdb.com/msclassic/skills/warrior/power-strike) | 1001004 | Power Strike | Not listed |
| [Slash Blast](https://meowdb.com/msclassic/skills/warrior/slash-blast) | 1001005 | Slash Blast | Not listed |
| [Precise Strikes](https://meowdb.com/msclassic/skills/warrior/precise-strikes) | Not matched | Not established | Passive |

## Fighter

| Reference skill | v83 ID (provisional) | v83 skill name | Site cast position |
| --- | --- | --- | --- |
| [Sword Mastery](https://meowdb.com/msclassic/skills/fighter/sword-mastery) | 1100000 | Sword Mastery | Passive |
| [Final Attack: Sword](https://meowdb.com/msclassic/skills/fighter/final-attack-sword) | 1100002 | Final Attack : Sword | Not listed |
| [Sword Booster](https://meowdb.com/msclassic/skills/fighter/sword-booster) | 1101004 | Sword Booster | Ground, Air, Or Rope |
| [Axe Mastery](https://meowdb.com/msclassic/skills/fighter/axe-mastery) | 1100001 | Axe Mastery | Passive |
| [Final Attack: Axe](https://meowdb.com/msclassic/skills/fighter/final-attack-axe) | 1100003 | Final Attack : Axe | Not listed |
| [Axe Booster](https://meowdb.com/msclassic/skills/fighter/axe-booster) | 1101005 | Axe Booster | Ground, Air, Or Rope |
| [Rage](https://meowdb.com/msclassic/skills/fighter/rage) | 1101006 | Rage | Ground, Air, Or Rope |
| [Rush](https://meowdb.com/msclassic/skills/fighter/rush) | 1121006 (fourth job) | Rush | Ground Only |

## Crusader

| Reference skill | v83 ID (provisional) | v83 skill name | Site cast position |
| --- | --- | --- | --- |
| [Improved MP Recovery](https://meowdb.com/msclassic/skills/crusader/improved-mp-recovery) | 1110000 | Improving MP Recovery | Passive |
| [Armor Crash](https://meowdb.com/msclassic/skills/crusader/armor-crash) | 1111007 | Armor Crash | Not listed |
| [Power Guard](https://meowdb.com/msclassic/skills/crusader/power-guard) | 1101007 (Fighter) | Power Guard | Ground, Air, Or Rope |
| [Shout](https://meowdb.com/msclassic/skills/crusader/shout) | 1111008 | Shout | Not listed |
| [Combo Attack](https://meowdb.com/msclassic/skills/crusader/combo-attack) | 1111002 | Combo Attack | Ground, Air, Or Rope |
| [Panic](https://meowdb.com/msclassic/skills/crusader/panic) | 1111003, 1111004 | Panic : Sword; Panic : Axe | Not listed |
| [Coma](https://meowdb.com/msclassic/skills/crusader/coma) | 1111005, 1111006 | Coma: Sword; Coma: Axe | Not listed |

## Page

| Reference skill | v83 ID (provisional) | v83 skill name | Site cast position |
| --- | --- | --- | --- |
| [Sword Mastery](https://meowdb.com/msclassic/skills/page/sword-mastery) | 1200000 | Sword Mastery | Passive |
| [Final Attack: Sword](https://meowdb.com/msclassic/skills/page/final-attack-sword) | 1200002 | Final Attack : Sword | Not listed |
| [Sword Booster](https://meowdb.com/msclassic/skills/page/sword-booster) | 1201004 | Sword Booster | Ground, Air, Or Rope |
| [Blunt Weapon Mastery](https://meowdb.com/msclassic/skills/page/blunt-weapon-mastery) | 1200001 | BW Mastery | Passive |
| [Final Attack: Blunt Weapon](https://meowdb.com/msclassic/skills/page/final-attack-blunt-weapon) | 1200003 | Final Attack : BW | Not listed |
| [Blunt Weapon Booster](https://meowdb.com/msclassic/skills/page/blunt-weapon-booster) | 1201005 | BW Booster | Ground, Air, Or Rope |
| [Threaten](https://meowdb.com/msclassic/skills/page/threaten) | 1201006 | Threaten | Not listed |
| [Rush](https://meowdb.com/msclassic/skills/page/rush) | 1221007 (fourth job) | Rush | Ground Only |

## White Knight

| Reference skill | v83 ID (provisional) | v83 skill name | Site cast position |
| --- | --- | --- | --- |
| [Charged Blow](https://meowdb.com/msclassic/skills/white-knight/charged-blow) | 1211002 | Charged Blow | Not listed |
| [Elemental Crash](https://meowdb.com/msclassic/skills/white-knight/elemental-crash) | 1211009 (Magic Crash) | Magic Crash | Not listed |
| [Power Guard](https://meowdb.com/msclassic/skills/white-knight/power-guard) | 1201007 (Page) | Power Guard | Ground, Air, Or Rope |
| [Lightning Charge](https://meowdb.com/msclassic/skills/white-knight/lightning-charge) | 1211007, 1211008 | Thunder Charge: Sword; Lightning Charge: BW | Ground, Air, Or Rope |
| [Improved MP Recovery](https://meowdb.com/msclassic/skills/white-knight/improved-mp-recovery) | 1210000 | Improving MP Recovery | Passive |
| [Fire Charge](https://meowdb.com/msclassic/skills/white-knight/fire-charge) | 1211003, 1211004 | Fire Charge: Sword; Flame Charge: BW | Ground, Air, Or Rope |
| [Ice Charge](https://meowdb.com/msclassic/skills/white-knight/ice-charge) | 1211005, 1211006 | Ice Charge: Sword; Blizzard Charge: BW | Ground, Air, Or Rope |

## Spearman

| Reference skill | v83 ID (provisional) | v83 skill name | Site cast position |
| --- | --- | --- | --- |
| [Spear Mastery](https://meowdb.com/msclassic/skills/spearman/spear-mastery) | 1300000 | Spear Mastery | Passive |
| [Final Attack: Spear](https://meowdb.com/msclassic/skills/spearman/final-attack-spear) | 1300002 | Final Attack : Spear | Not listed |
| [Spear Booster](https://meowdb.com/msclassic/skills/spearman/spear-booster) | 1301004 | Spear Booster | Ground, Air, Or Rope |
| [Polearm Mastery](https://meowdb.com/msclassic/skills/spearman/polearm-mastery) | 1300001 | Pole Arm Mastery | Passive |
| [Final Attack: Polearm](https://meowdb.com/msclassic/skills/spearman/final-attack-polearm) | 1300003 | Final Attack : Pole Arm | Not listed |
| [Polearm Booster](https://meowdb.com/msclassic/skills/spearman/polearm-booster) | 1301005 | Pole Arm Booster | Ground, Air, Or Rope |
| [Iron Will](https://meowdb.com/msclassic/skills/spearman/iron-will) | 1301006 | Iron Will | Ground, Air, Or Rope |
| [Rush](https://meowdb.com/msclassic/skills/spearman/rush) | 1321003 (fourth job) | Rush | Ground Only |

## Dragon Knight

| Reference skill | v83 ID (provisional) | v83 skill name | Site cast position |
| --- | --- | --- | --- |
| [Partial Resistance](https://meowdb.com/msclassic/skills/dragon-knight/partial-resistance) | 1310000 (Elemental Resistance) | Elemental Resistance | Passive |
| [Power Crash](https://meowdb.com/msclassic/skills/dragon-knight/power-crash) | 1311007 | Power Crash | Not listed |
| [Hyper Body](https://meowdb.com/msclassic/skills/dragon-knight/hyper-body) | 1301007 (Spearman) | Hyper Body | Ground, Air, Or Rope |
| [Piercing Crusher](https://meowdb.com/msclassic/skills/dragon-knight/piercing-crusher) | 1311001, 1311002 | Spear Crusher; Pole Arm Crusher | Not listed |
| [Dragon Blood](https://meowdb.com/msclassic/skills/dragon-knight/dragon-blood) | 1311008 | Dragon Blood | Ground, Air, Or Rope |
| [Dragon Roar](https://meowdb.com/msclassic/skills/dragon-knight/dragon-roar) | 1311006 | Dragon Roar | Ground Only |
| [Dragon Fury](https://meowdb.com/msclassic/skills/dragon-knight/dragon-fury) | 1311003, 1311004 | Dragon Fury: Spear; Dragon Fury: Pole Arm | Not listed |

## Magician

| Reference skill | v83 ID (provisional) | v83 skill name | Site cast position |
| --- | --- | --- | --- |
| [Improved MP Recovery](https://meowdb.com/msclassic/skills/magician/improved-mp-recovery) | 2000000 | Improved MP Recovery | Passive |
| [Max MP Increase](https://meowdb.com/msclassic/skills/magician/max-mp-increase) | 2000001 | Improved MaxMP Increase | Passive |
| [Energy Bolt](https://meowdb.com/msclassic/skills/magician/energy-bolt) | 2001004 | Energy Bolt | Ground Only |
| [Magic Claw](https://meowdb.com/msclassic/skills/magician/magic-claw) | 2001005 | Magic Claw | Ground Only |
| [Magic Guard](https://meowdb.com/msclassic/skills/magician/magic-guard) | 2001002 | Magic Guard | Ground, Air, Or Rope |
| [Magic Armor](https://meowdb.com/msclassic/skills/magician/magic-armor) | 2001003 | Magic Armor | Ground, Air, Or Rope |

## F P Wizard

| Reference skill | v83 ID (provisional) | v83 skill name | Site cast position |
| --- | --- | --- | --- |
| [MP Eater](https://meowdb.com/msclassic/skills/f-p-wizard/mp-eater) | 2100000 | MP Eater | Passive |
| [Meditation](https://meowdb.com/msclassic/skills/f-p-wizard/meditation) | 2101001 | Meditation | Ground, Air, Or Rope |
| [Teleport](https://meowdb.com/msclassic/skills/f-p-wizard/teleport) | 2101002 | Teleport | Ground Only |
| [Slow](https://meowdb.com/msclassic/skills/f-p-wizard/slow) | 2101003 | Slow | Ground Only |
| [Fire Arrow](https://meowdb.com/msclassic/skills/f-p-wizard/fire-arrow) | 2101004 | Fire Arrow | Ground Only |
| [Poison Breath](https://meowdb.com/msclassic/skills/f-p-wizard/poison-breath) | 2101005 | Poison Breath | Ground Only |

## F P Mage

| Reference skill | v83 ID (provisional) | v83 skill name | Site cast position |
| --- | --- | --- | --- |
| [Elemental Resistance](https://meowdb.com/msclassic/skills/f-p-mage/elemental-resistance) | 2110000 (Partial Resistance) | Partial Resistance | Passive |
| [Element Amplification](https://meowdb.com/msclassic/skills/f-p-mage/element-amplification) | 2110001 | Element Amplification | Not listed |
| [Spell Booster](https://meowdb.com/msclassic/skills/f-p-mage/spell-booster) | 2111005 | Spell Booster | Ground, Air, Or Rope |
| [Seal](https://meowdb.com/msclassic/skills/f-p-mage/seal) | 2111004 | Seal | Not listed |
| [Explosion](https://meowdb.com/msclassic/skills/f-p-mage/explosion) | 2111002 | Explosion | Not listed |
| [Element Composition](https://meowdb.com/msclassic/skills/f-p-mage/element-composition) | 2111006 | Element Composition | Ground Only |
| [Poison Mist](https://meowdb.com/msclassic/skills/f-p-mage/poison-mist) | 2111003 | Poison Mist | Ground Only |

## I L Wizard

| Reference skill | v83 ID (provisional) | v83 skill name | Site cast position |
| --- | --- | --- | --- |
| [MP Eater](https://meowdb.com/msclassic/skills/i-l-wizard/mp-eater) | 2200000 | MP Eater | Passive |
| [Meditation](https://meowdb.com/msclassic/skills/i-l-wizard/meditation) | 2201001 | Meditation | Ground, Air, Or Rope |
| [Teleport](https://meowdb.com/msclassic/skills/i-l-wizard/teleport) | 2201002 | Teleport | Ground Only |
| [Slow](https://meowdb.com/msclassic/skills/i-l-wizard/slow) | 2201003 | Slow | Ground Only |
| [Cold Beam](https://meowdb.com/msclassic/skills/i-l-wizard/cold-beam) | 2201004 | Cold Beam | Ground Only |
| [Thunder Bolt](https://meowdb.com/msclassic/skills/i-l-wizard/thunder-bolt) | 2201005 | Thunder Bolt | Ground Only |

## I L Mage

| Reference skill | v83 ID (provisional) | v83 skill name | Site cast position |
| --- | --- | --- | --- |
| [Elemental Resistance](https://meowdb.com/msclassic/skills/i-l-mage/elemental-resistance) | 2210000 (Partial Resistance) | Partial Resistance | Passive |
| [Element Amplification](https://meowdb.com/msclassic/skills/i-l-mage/element-amplification) | 2210001 | Element Amplification | Not listed |
| [Spell Booster](https://meowdb.com/msclassic/skills/i-l-mage/spell-booster) | 2211005 | Spell Booster | Ground, Air, Or Rope |
| [Seal](https://meowdb.com/msclassic/skills/i-l-mage/seal) | 2211004 | Seal | Not listed |
| [Ice Strike](https://meowdb.com/msclassic/skills/i-l-mage/ice-strike) | 2211002 | Ice Strike | Ground Only |
| [Element Composition](https://meowdb.com/msclassic/skills/i-l-mage/element-composition) | 2211006 | Element Composition | Ground Only |
| [Thunder Spear](https://meowdb.com/msclassic/skills/i-l-mage/thunder-spear) | 2211003 | Thunder Spear | Ground Only |

## Cleric

| Reference skill | v83 ID (provisional) | v83 skill name | Site cast position |
| --- | --- | --- | --- |
| [MP Eater](https://meowdb.com/msclassic/skills/cleric/mp-eater) | 2300000 | MP Eater | Passive |
| [Teleport](https://meowdb.com/msclassic/skills/cleric/teleport) | 2301001 | Teleport | Ground Only |
| [Heal](https://meowdb.com/msclassic/skills/cleric/heal) | 2301002 | Heal | Not listed |
| [Invincible](https://meowdb.com/msclassic/skills/cleric/invincible) | 2301003 | Invincible | Ground, Air, Or Rope |
| [Bless](https://meowdb.com/msclassic/skills/cleric/bless) | 2301004 | Bless | Ground, Air, Or Rope |
| [Holy Arrow](https://meowdb.com/msclassic/skills/cleric/holy-arrow) | 2301005 | Holy Arrow | Ground Only |

## Priest

| Reference skill | v83 ID (provisional) | v83 skill name | Site cast position |
| --- | --- | --- | --- |
| [Dispel](https://meowdb.com/msclassic/skills/priest/dispel) | 2311001 | Dispel | Ground, Air, Or Rope |
| [Mystic Door](https://meowdb.com/msclassic/skills/priest/mystic-door) | 2311002 | Mystic Door | Ground Only |
| [Holy Symbol](https://meowdb.com/msclassic/skills/priest/holy-symbol) | 2311003 | Holy Symbol | Ground, Air, Or Rope |
| [Summon Dragon](https://meowdb.com/msclassic/skills/priest/summon-dragon) | 2311006 | Summon Dragon | Ground Only |
| [Elemental Resistance](https://meowdb.com/msclassic/skills/priest/elemental-resistance) | 2310000 | Elemental Resistance | Passive |
| [Doom](https://meowdb.com/msclassic/skills/priest/doom) | 2311005 | Doom | Not listed |
| [Shining Ray](https://meowdb.com/msclassic/skills/priest/shining-ray) | 2311004 | Shining Ray | Ground Only |

## Bowman

| Reference skill | v83 ID (provisional) | v83 skill name | Site cast position |
| --- | --- | --- | --- |
| [The Eye of Amazon](https://meowdb.com/msclassic/skills/bowman/the-eye-of-amazon) | 3000002 | The Eye of Amazon | Passive |
| [Focus](https://meowdb.com/msclassic/skills/bowman/focus) | 3001003 | Focus | Ground, Air, Or Rope |
| [Critical Shot](https://meowdb.com/msclassic/skills/bowman/critical-shot) | 3000001 | Critical Shot | Passive |
| [Arrow Blow](https://meowdb.com/msclassic/skills/bowman/arrow-blow) | 3001004 | Arrow Blow | Ground Only |
| [Double Shot](https://meowdb.com/msclassic/skills/bowman/double-shot) | 3001005 | Double Shot | Ground Only |
| [Power Knockback](https://meowdb.com/msclassic/skills/bowman/power-knockback) | 3101003, 3201003 (second job) | Power Knock-Back | Not listed |

## Hunter

| Reference skill | v83 ID (provisional) | v83 skill name | Site cast position |
| --- | --- | --- | --- |
| [Bow Mastery](https://meowdb.com/msclassic/skills/hunter/bow-mastery) | 3100000 | Bow Mastery | Passive |
| [Amazon's Judgement](https://meowdb.com/msclassic/skills/hunter/amazon-s-judgement) | Not matched | Not established | Passive |
| [Final Attack: Bow](https://meowdb.com/msclassic/skills/hunter/final-attack-bow) | 3100001 | Final Attack : Bow | Not listed |
| [Bow Booster](https://meowdb.com/msclassic/skills/hunter/bow-booster) | 3101002 | Bow Booster | Ground, Air, Or Rope |
| [Soul Arrow: Bow](https://meowdb.com/msclassic/skills/hunter/soul-arrow-bow) | 3101004 | Soul Arrow : Bow | Ground, Air, Or Rope |
| [Arrow Bomb](https://meowdb.com/msclassic/skills/hunter/arrow-bomb) | 3101005 | Arrow Bomb : Bow | Ground Only |

## Ranger

| Reference skill | v83 ID (provisional) | v83 skill name | Site cast position |
| --- | --- | --- | --- |
| [Mortal Blow](https://meowdb.com/msclassic/skills/ranger/mortal-blow) | 3110001 | Mortal Blow | Passive |
| [Arrow Rain](https://meowdb.com/msclassic/skills/ranger/arrow-rain) | 3111004 | Arrow Rain | Ground Only |
| [Inferno](https://meowdb.com/msclassic/skills/ranger/inferno) | 3111003 | Inferno | Ground Only |
| [Wind Step](https://meowdb.com/msclassic/skills/ranger/wind-step) | Not matched | Not established | Ground Only |
| [Puppet](https://meowdb.com/msclassic/skills/ranger/puppet) | 3111002 | Puppet | Ground Only |
| [Silver Hawk](https://meowdb.com/msclassic/skills/ranger/silver-hawk) | 3111005 | Silver Hawk | Ground Only |
| [Strafe](https://meowdb.com/msclassic/skills/ranger/strafe) | 3111006 | Strafe | Ground Only |

## Crossbowman

| Reference skill | v83 ID (provisional) | v83 skill name | Site cast position |
| --- | --- | --- | --- |
| [Crossbow Mastery](https://meowdb.com/msclassic/skills/crossbowman/crossbow-mastery) | 3200000 | Crossbow Mastery | Passive |
| [Amazon's Judgement](https://meowdb.com/msclassic/skills/crossbowman/amazon-s-judgement) | Not matched | Not established | Passive |
| [Final Attack: Crossbow](https://meowdb.com/msclassic/skills/crossbowman/final-attack-crossbow) | 3200001 | Final Attack : Crossbow | Not listed |
| [Crossbow Booster](https://meowdb.com/msclassic/skills/crossbowman/crossbow-booster) | 3201002 | Crossbow Booster | Ground, Air, Or Rope |
| [Soul Arrow: Crossbow](https://meowdb.com/msclassic/skills/crossbowman/soul-arrow-crossbow) | 3201004 | Soul Arrow : Crossbow | Ground, Air, Or Rope |
| [Iron Arrow](https://meowdb.com/msclassic/skills/crossbowman/iron-arrow) | 3201005 | Iron Arrow : Crossbow | Ground Only |

## Sniper

| Reference skill | v83 ID (provisional) | v83 skill name | Site cast position |
| --- | --- | --- | --- |
| [Mortal Blow](https://meowdb.com/msclassic/skills/sniper/mortal-blow) | 3210001 | Mortal Blow | Passive |
| [Arrow Eruption](https://meowdb.com/msclassic/skills/sniper/arrow-eruption) | 3211004 | Arrow Eruption | Ground Only |
| [Blizzard](https://meowdb.com/msclassic/skills/sniper/blizzard) | 3211003 | Blizzard | Ground Only |
| [Evasion Step](https://meowdb.com/msclassic/skills/sniper/evasion-step) | Not matched | Not established | Ground Only |
| [Puppet](https://meowdb.com/msclassic/skills/sniper/puppet) | 3211002 | Puppet | Ground Only |
| [Golden Eagle](https://meowdb.com/msclassic/skills/sniper/golden-eagle) | 3211005 | Golden Eagle | Ground Only |
| [Strafe](https://meowdb.com/msclassic/skills/sniper/strafe) | 3211006 | Strafe | Ground Only |

## Thief

| Reference skill | v83 ID (provisional) | v83 skill name | Site cast position |
| --- | --- | --- | --- |
| [Nimble Body](https://meowdb.com/msclassic/skills/thief/nimble-body) | 4000000 | Nimble Body | Passive |
| [Keen Eyes](https://meowdb.com/msclassic/skills/thief/keen-eyes) | 4000001 | Keen Eyes | Passive |
| [Double Stab](https://meowdb.com/msclassic/skills/thief/double-stab) | 4001334 | Double Stab | Not listed |
| [Disorder](https://meowdb.com/msclassic/skills/thief/disorder) | 4001002 | Disorder | Not listed |
| [Dark Sight](https://meowdb.com/msclassic/skills/thief/dark-sight) | 4001003 | Dark Sight | Ground, Air, Or Rope |
| [Lucky Seven](https://meowdb.com/msclassic/skills/thief/lucky-seven) | 4001344 | Lucky Seven | Not listed |

## Assassin

| Reference skill | v83 ID (provisional) | v83 skill name | Site cast position |
| --- | --- | --- | --- |
| [Claw Mastery](https://meowdb.com/msclassic/skills/assassin/claw-mastery) | 4100000 | Claw Mastery | Passive |
| [Critical Throw](https://meowdb.com/msclassic/skills/assassin/critical-throw) | 4100001 | Critical Throw | Passive |
| [Claw Booster](https://meowdb.com/msclassic/skills/assassin/claw-booster) | 4101003 | Claw Booster | Ground, Air, Or Rope |
| [Critical Recovery](https://meowdb.com/msclassic/skills/assassin/critical-recovery) | 4100002 (Endure; provisional) | Endure | Passive |
| [Drain](https://meowdb.com/msclassic/skills/assassin/drain) | 4101005 | Drain | Not listed |
| [Haste](https://meowdb.com/msclassic/classes/assassin) | 4101004 | Haste | Ground, Air, Or Rope |

## Hermit

| Reference skill | v83 ID (provisional) | v83 skill name | Site cast position |
| --- | --- | --- | --- |
| [Claw Guard](https://meowdb.com/msclassic/classes/hermit) | Not matched | Not established | Passive |
| [Meso Saver](https://meowdb.com/msclassic/skills/hermit/meso-saver) | Not matched | Not established | Ground, Air, Or Rope |
| [Shadow Meso](https://meowdb.com/msclassic/skills/hermit/shadow-meso) | 4111004 | Shadow Meso | Not listed |
| [Shadow Partner](https://meowdb.com/msclassic/skills/hermit/shadow-partner) | 4111002 | Shadow Partner | Ground, Air, Or Rope |
| [Avenger](https://meowdb.com/msclassic/classes/hermit) | 4111005 | Avenger | Not listed |
| [Flash Jump](https://meowdb.com/msclassic/classes/hermit) | 4111006 | Flash Jump | Air Only |
| [Shadow Web](https://meowdb.com/msclassic/classes/hermit) | 4111003 | Shadow Web | Not listed |

## Bandit

| Reference skill | v83 ID (provisional) | v83 skill name | Site cast position |
| --- | --- | --- | --- |
| [Dagger Mastery](https://meowdb.com/msclassic/classes/bandit) | 4200000 | Dagger Mastery | Passive |
| [Dagger Booster](https://meowdb.com/msclassic/classes/bandit) | 4201002 | Dagger Booster | Ground, Air, Or Rope |
| [Nimble Recovery](https://meowdb.com/msclassic/classes/bandit) | 4200001 (Endure; provisional) | Endure | Passive |
| [Haste](https://meowdb.com/msclassic/classes/bandit) | 4201003 | Haste | Ground, Air, Or Rope |
| [Steal](https://meowdb.com/msclassic/skills/bandit/steal) | 4201004 | Steal | Not listed |
| [Savage Blow](https://meowdb.com/msclassic/classes/bandit) | 4201005 | Savage Blow | Not listed |

## Chief Bandit

| Reference skill | v83 ID (provisional) | v83 skill name | Site cast position |
| --- | --- | --- | --- |
| [Chakra](https://meowdb.com/msclassic/classes/chief-bandit) | 4211001 | Chakra | Passive |
| [Meso Guard](https://meowdb.com/msclassic/classes/chief-bandit) | 4211005 | Meso Guard | Ground, Air, Or Rope |
| [Pickpocket](https://meowdb.com/msclassic/skills/chief-bandit/pickpocket) | 4211003 | Pickpocket | Ground, Air, Or Rope |
| [Meso Explosion](https://meowdb.com/msclassic/classes/chief-bandit) | 4211006 | Meso Explosion | Ground Only |
| [Assaulter](https://meowdb.com/msclassic/classes/chief-bandit) | 4211002 | Assaulter | Not listed |
| [Flash Jump](https://meowdb.com/msclassic/classes/chief-bandit) | Not matched | Not established | Air Only |
| [Band of Thieves](https://meowdb.com/msclassic/classes/chief-bandit) | 4211004 | Band of Thieves | Not listed |


## Pirate and Thunder Breaker v83 asset index

The site does not cover pirates. These rows use the original local `Skill.nx` and `String.nx`; damage is the authored level-1 to maximum-level `damage` value, not a verified final-damage calculation. Missing fields are shown as —. Position is an inference only where marked; all other cast positions require verification. See the CSV for every level, rectangles and animation asset flags.

| Job | Skill | ID | Levels | Authored damage | Position evidence |
| --- | --- | --- | --- | --- | --- |
| 500 | Bullet Time | 5000000 | 1–20 | — | Not established |
| 500 | Flash Fist | 5001001 | 1–20 | 156 → 270 | Not established |
| 500 | Sommersault Kick | 5001002 | 1–20 | 114 → 190 | Not established |
| 500 | Double Shot | 5001003 | 1–20 | 61 → 80 | Not established |
| 500 | Dash | 5001005 | 1–10 | — | Not established |
| 510 | Improve MaxHP | 5100000 | 1–10 | — | Not established |
| 510 | Knuckler Mastery | 5100001 | 1–20 | — | Not established |
| 510 | Backspin Blow | 5101002 | 1–20 | 88 → 240 | Not established |
| 510 | Double Uppercut | 5101003 | 1–20 | 100 → 290 | Not established |
| 510 | Corkscrew Blow | 5101004 | 1–20 | 135 → 420 | Not established |
| 510 | MP Recovery | 5101005 | 1–10 | — | Not established |
| 510 | Knuckler Booster | 5101006 | 1–20 | — | Not established |
| 510 | Oak Barrel | 5101007 | 1–10 | — | Not established |
| 511 | Stun Mastery | 5110000 | 1–20 | 103 → 160 | Not established |
| 511 | Energy Charge | 5110001 | 1–40 | 5 → 200 | Not established |
| 511 | Energy Blast | 5111002 | 1–30 | 246 → 420 | Not established |
| 511 | Energy Drain | 5111004 | 1–20 | 265 → 360 | Not established |
| 511 | Transformation | 5111005 | 1–20 | — | Not established |
| 511 | Shockwave | 5111006 | 1–30 | 265 → 700 | Ground inferred: description strikes ground |
| 512 | Maple Warrior | 5121000 | 1–30 | — | Not established |
| 512 | Dragon Strike | 5121001 | 1–30 | 275 → 810 | Not established |
| 512 | Energy Orb | 5121002 | 1–30 | 300 → 900 | Not established |
| 512 | Super Transformation | 5121003 | 1–20 | — | Not established |
| 512 | Demolition | 5121004 | 1–30 | 90 → 400 | Not established |
| 512 | Snatch | 5121005 | 1–30 | 210 → 600 | Not established |
| 512 | Barrage | 5121007 | 1–30 | 94 → 230 | Not established |
| 512 | Pirate's Rage | 5121008 | 1–5 | — | Not established |
| 512 | Speed Infusion | 5121009 | 1–20 | — | Not established |
| 512 | Time Leap | 5121010 | 1–30 | — | Not established |
| 520 | Gun Mastery | 5200000 | 1–20 | — | Not established |
| 520 | Invisible Shot | 5201001 | 1–20 | 75 → 170 | Not established |
| 520 | Grenade | 5201002 | 1–20 | 45 → 140 | Not established |
| 520 | Gun Booster | 5201003 | 1–20 | — | Not established |
| 520 | Blank Shot | 5201004 | 1–20 | 63 → 120 | Not established |
| 520 | Wings | 5201005 | 1–10 | — | Not established |
| 520 | Recoil Shot | 5201006 | 1–20 | 70 → 260 | Not established |
| 521 | Burst Fire | 5210000 | 1–20 | 115 → 210 | Not established |
| 521 | Octopus | 5211001 | 1–30 | — | Not established |
| 521 | Gaviota | 5211002 | 1–30 | — | Not established |
| 521 | Flamethrower | 5211004 | 1–30 | 73 → 160 | Not established |
| 521 | Ice Splitter | 5211005 | 1–30 | 72 → 130 | Not established |
| 521 | Homing Beacon | 5211006 | 1–30 | 148 → 380 | Not established |
| 522 | Elemental Boost | 5220001 | 1–30 | 6 → 200 | Not established |
| 522 | Wrath of the Octopi | 5220002 | 1–20 | — | Not established |
| 522 | Bullseye | 5220011 | 1–20 | 390 → 580 | Not established |
| 522 | Maple Warrior | 5221000 | 1–30 | — | Not established |
| 522 | Aerial Strike | 5221003 | 1–30 | 520 → 1200 | Not established |
| 522 | Rapid Fire | 5221004 | 1–30 | 102 → 170 | Not established |
| 522 | Battleship | 5221006 | 1–10 | — | Not established |
| 522 | Battleship Cannon | 5221007 | 1–30 | 205 → 380 | Not established |
| 522 | Battleship Torpedo | 5221008 | 1–30 | 390 → 780 | Not established |
| 522 | Hypnotize | 5221009 | 1–20 | — | Not established |
| 522 | Speed Infusion | 5221010 | 1–5 | — | Not established |
| 1500 | Quick Motion | 15000000 | 1–10 | — | Not established |
| 1500 | Straight | 15001001 | 1–20 | 156 → 270 | Not established |
| 1500 | Somersault Kick | 15001002 | 1–20 | 114 → 190 | Not established |
| 1500 | Dash | 15001003 | 1–10 | — | Not established |
| 1500 | Lightning | 15001004 | 1–20 | — | Not established |
| 1510 | Improve MaxHP | 15100000 | 1–10 | — | Not established |
| 1510 | Knuckle Mastery | 15100001 | 1–20 | — | Not established |
| 1510 | Energy Charge | 15100004 | 1–20 | 43 → 100 | Not established |
| 1510 | Knuckle Booster | 15101002 | 1–20 | — | Not established |
| 1510 | Corkscrew Blow | 15101003 | 1–20 | 135 → 420 | Not established |
| 1510 | Energy Blast | 15101005 | 1–20 | 246 → 360 | Not established |
| 1510 | Lightning Charge | 15101006 | 1–20 | 101 → 120 | Not established |
| 1511 | Critical Punch | 15110000 | 1–20 | 105 → 200 | Not established |
| 1511 | Energy Drain | 15111001 | 1–20 | 265 → 360 | Not established |
| 1511 | Transformation | 15111002 | 1–10 | — | Not established |
| 1511 | Shockwave | 15111003 | 1–20 | 270 → 650 | Ground inferred: description strikes ground |
| 1511 | Barrage | 15111004 | 1–20 | 94 → 170 | Not established |
| 1511 | Speed Infusion | 15111005 | 1–20 | — | Not established |
| 1511 | Spark | 15111006 | 1–20 | 82 → 120 | Not established |
| 1511 | Shark Wave | 15111007 | 1–30 | 125 → 270 | Not established |
