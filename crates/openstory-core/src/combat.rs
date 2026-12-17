//! Platform-independent character combat rules.
//!
//! Asset-backed inputs such as a weapon's attack class are resolved by the
//! client and passed here as values. This module owns the v83 arithmetic and
//! stance selection that does not depend on NX or transport state.

use crate::buffs::{BuffGroup, BuffKey, CharacterBuffs};
use std::time::Instant;

/// Returns the legacy base-damage multiplier for a MapleStory weapon category.
/// `weapon_type` is the item ID prefix (`item_id / 10_000`).
pub fn weapon_damage_multiplier(weapon_type: i32) -> f64 {
    match weapon_type {
        130 => 4.0,
        131 | 132 | 137 | 138 => 4.4,
        133 | 146 | 147 | 149 => 3.6,
        140 => 4.6,
        141 | 142 | 148 => 4.8,
        143 | 144 => 5.0,
        145 => 3.4,
        _ => 0.0,
    }
}

/// Fallback v83 attack class for weapon nodes whose NX `info/attack` is absent.
pub fn fallback_weapon_attack_class(weapon_type: i32) -> u8 {
    match weapon_type {
        130..=133 => 1,
        143..=144 => 2,
        145 => 3,
        146 => 4,
        140..=142 => 5,
        137..=138 => 6,
        147 => 7,
        148 => 8,
        149 => 9,
        _ => 0,
    }
}

/// Selects the stance sequence used by a regular attack.
///
/// `is_ranged_attack` preserves the client distinction used for the special
/// degenerate bow, crossbow, claw, and gun attack animations.
pub fn regular_attack_stance(
    attack_class: u8,
    weapon_type: i32,
    is_ranged_attack: bool,
    attack_count: u32,
) -> Option<u8> {
    let degenerate = !is_ranged_attack && matches!(weapon_type, 145 | 146 | 147 | 149);
    let stances: &[u8] = if degenerate {
        match attack_class {
            3 => &[30, 32],
            4 | 7 => &[30, 18],
            9 => &[27, 19],
            _ => &[],
        }
    } else {
        match attack_class {
            1 => &[15, 16, 23, 24, 25],
            2 => &[18, 27],
            3 => &[11],
            4 => &[12],
            5 => &[15, 16, 30, 31, 32],
            6 | 7 | 8 => &[23, 24],
            9 => &[10],
            _ => &[],
        }
    };
    (!stances.is_empty()).then(|| stances[attack_count as usize % stances.len()])
}

/// Checks whether a character's job progression includes the job encoded by
/// a v83 skill ID. Beginner, Cygnus, and Aran job lines keep their legacy
/// special parent-job mappings.
pub fn skill_job_can_use(job_id: u16, skill_id: i32) -> bool {
    let required_job = skill_id / 10_000;
    if required_job == 0 {
        return true;
    }
    let is_beginner = matches!(job_id, 0 | 900 | 1000 | 2000);
    let job_level = if is_beginner {
        0
    } else if job_id == 910 || job_id % 100 == 0 {
        1
    } else if job_id % 10 == 0 {
        2
    } else if job_id % 10 == 1 {
        3
    } else {
        4
    };
    let beginner_id = if (2000..=2112).contains(&job_id) {
        2000
    } else if (1000..=1512).contains(&job_id) {
        1000
    } else if matches!(job_id, 900 | 910) {
        900
    } else {
        0
    };
    let subjobs = [
        beginner_id,
        if job_id == 910 {
            910
        } else {
            job_id / 100 * 100
        },
        job_id / 10 * 10,
        if job_level == 4 { job_id - 1 } else { job_id },
        job_id,
    ];
    subjobs
        .into_iter()
        .take(job_level + 1)
        .any(|subjob| i32::from(subjob) == required_job)
}

/// Returns whether the local player's position permits a skill cast.
///
/// Unlisted skills (including passives) remain unrestricted. Pirate and fourth
/// job skills follow the same conventions as comparable earlier-job skills.
pub fn skill_position_allows_cast(skill_id: i32, on_ground: bool, climbing: bool) -> bool {
    match skill_id {
        // Ground-only: projectiles, most spells, summons, and ground attacks.
        1_000
        | 1_311_006
        | 2_001_004 | 2_001_005
        | 2_101_003..=2_101_005 | 2_201_003..=2_201_005 | 2_301_005
        | 2_111_003 | 2_111_006 | 2_211_002 | 2_211_003 | 2_211_006
        | 2_311_002 | 2_311_004 | 2_311_006
        | 3_001_004 | 3_001_005 | 3_101_005 | 3_201_005
        | 3_111_002..=3_111_006 | 3_211_002..=3_211_006
        | 4_211_006
        // Fourth job: Rush, spell casts, summons, and bow/crossbow shots.
        | 1_121_006 | 1_221_007 | 1_321_003
        | 2_121_001 | 2_121_003 | 2_121_005..=2_121_007
        | 2_221_001 | 2_221_003 | 2_221_005..=2_221_007
        | 2_321_001 | 2_321_003 | 2_321_006..=2_321_008
        | 3_121_004 | 3_121_006 | 3_121_007
        | 3_221_001 | 3_221_005..=3_221_007
        | 4_121_004 | 4_221_004 | 4_221_006
        // Pirate ranged shots, summons, and attacks aimed at the ground.
        | 5_001_003 | 5_111_006 | 5_201_001 | 5_201_002
        | 5_211_001 | 5_211_002 | 5_211_004..=5_211_006
        | 5_221_003 | 5_221_004 | 5_221_007 | 5_221_008
        | 15_111_003 => on_ground && !climbing,

        // Ground or air: physical attacks, debuffs, and teleport.
        1_001_004 | 1_001_005 | 1_201_006
        | 1_111_003..=1_111_008 | 1_211_002 | 1_211_009
        | 1_311_001..=1_311_005 | 1_311_007
        | 2_101_002 | 2_201_002 | 2_301_001 | 2_301_002
        | 2_111_002 | 2_111_004 | 2_211_004 | 2_311_005
        | 3_101_003 | 3_201_003
        | 4_001_002 | 4_001_334 | 4_001_344 | 4_101_005
        | 4_201_004 | 4_201_005 | 4_111_003..=4_111_005
        | 4_211_002 | 4_211_004
        // Fourth-job melee attacks and comparable debuffs.
        | 1_121_001 | 1_121_008 | 1_221_001 | 1_221_009 | 1_221_011
        | 1_321_001 | 3_121_003 | 3_221_003
        | 4_121_003 | 4_121_007 | 4_121_008
        | 4_221_001 | 4_221_003 | 4_221_007
        // Pirate melee attacks and mobility.
        | 5_001_001 | 5_001_002 | 5_001_005
        | 5_101_002..=5_101_004 | 5_111_002 | 5_111_004
        | 5_121_001 | 5_121_002 | 5_121_004 | 5_121_005 | 5_121_007
        | 5_201_004..=5_201_006 | 5_221_009 => !climbing,

        // Flash Jump is an aerial movement skill.
        4_111_006 => !on_ground && !climbing,
        // Buffs, passives, and skills without a specified restriction.
        _ => true,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkillUseBlockReason {
    NotMastered,
    WrongJob,
    InsufficientHp,
    InsufficientMp,
    WrongWeapon,
    InsufficientAmmo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SkillUseRules {
    pub skill_id: i32,
    pub skill_level: i32,
    pub master_level: i32,
    pub job_id: u16,
    pub current_hp: u16,
    pub hp_cost: u16,
    pub current_mp: u16,
    pub mp_cost: u16,
    pub required_weapon: Option<i32>,
    pub weapon_type: Option<i32>,
    pub uses_projectile: bool,
    pub available_projectiles: u16,
    pub projectile_cost: u16,
}

/// Evaluates deterministic v83 skill-use restrictions after the client has
/// resolved weapon and inventory data from NX and the authoritative snapshot.
pub fn evaluate_skill_use(rules: SkillUseRules) -> Option<SkillUseBlockReason> {
    // v83 reports a master level only for skills that use mastery books.
    // A zero value means the skill has no separate mastery cap, not that
    // every learned level is unmastered.
    if rules.master_level > 0 && rules.skill_level > rules.master_level {
        return Some(SkillUseBlockReason::NotMastered);
    }
    if !skill_job_can_use(rules.job_id, rules.skill_id) {
        return Some(SkillUseBlockReason::WrongJob);
    }
    if rules.current_hp <= rules.hp_cost {
        return Some(SkillUseBlockReason::InsufficientHp);
    }
    if rules.current_mp < rules.mp_cost {
        return Some(SkillUseBlockReason::InsufficientMp);
    }
    if rules
        .required_weapon
        .is_some_and(|required| rules.weapon_type != Some(required))
    {
        return Some(SkillUseBlockReason::WrongWeapon);
    }
    if rules.uses_projectile && rules.available_projectiles < rules.projectile_cost {
        return Some(SkillUseBlockReason::InsufficientAmmo);
    }
    None
}

pub fn is_power_knockback(skill_id: i32) -> bool {
    matches!(skill_id, 3_101_003 | 3_201_003)
}

pub fn is_ninja_storm(skill_id: i32) -> bool {
    skill_id == 4_121_008
}

pub fn is_exploding_archer_arrow(skill_id: i32) -> bool {
    matches!(skill_id, 3_101_005 | 3_111_003 | 3_211_003)
}

pub fn is_combo_finisher(skill_id: i32) -> bool {
    matches!(skill_id, 1_111_003..=1_111_006)
}

pub fn combo_finisher_multiplier(
    skill_id: i32,
    buffs: &CharacterBuffs,
    now: Instant,
) -> Option<f64> {
    if !is_combo_finisher(skill_id) {
        return None;
    }
    let combo = buffs
        .get_active(
            &BuffKey {
                group: BuffGroup::Second,
                flag: 0x0020_0000_0000_0000,
            },
            now,
        )
        .filter(|buff| buff.skill_id == 1_111_002)?;
    match combo.value.saturating_sub(1) {
        ..=0 => None,
        1 => Some(1.0),
        2 => Some(1.2),
        3 => Some(1.54),
        4 => Some(2.0),
        _ => Some(2.5),
    }
}

pub fn attack_shows_projectile(skill_id: i32) -> bool {
    !is_power_knockback(skill_id)
        && !is_ninja_storm(skill_id)
        && !matches!(skill_id, 3_111_004 | 3_211_004 | 5_201_004 | 13_111_000)
}

pub fn soul_arrow_projectile_skill(
    buffs: &CharacterBuffs,
    weapon_type: i32,
    now: Instant,
) -> Option<i32> {
    let buff = buffs.get_active(
        &BuffKey {
            group: BuffGroup::Second,
            flag: 0x0001_0000_0000_0000,
        },
        now,
    )?;
    match (weapon_type, buff.skill_id) {
        (145, 3_101_004 | 13_101_003) | (146, 3_201_004) => Some(buff.skill_id),
        _ => None,
    }
}

pub fn is_spell_booster(skill_id: i32) -> bool {
    matches!(skill_id, 2_111_005 | 2_211_005 | 12_101_004)
}

pub const BUFFSTAT_WK_CHARGE: u64 = 0x0040_0000_0000_0000;

pub fn is_white_knight_charge_buff(skill_id: i32) -> bool {
    matches!(
        skill_id,
        1_211_003..=1_211_008 | 1_221_003 | 1_221_004 | 11_111_007 | 15_101_006
    )
}

pub fn replace_white_knight_charge_buffs(buffs: &mut CharacterBuffs, skill_id: i32) {
    if is_white_knight_charge_buff(skill_id) {
        for previous in
            (1_211_003..=1_211_008).chain([1_221_003, 1_221_004, 11_111_007, 15_101_006])
        {
            buffs.cancel_skill(previous);
        }
    }
}

pub fn attack_speed_with_booster(
    weapon_speed: i8,
    buffs: &CharacterBuffs,
    spell: bool,
    now: Instant,
) -> i8 {
    if !spell {
        let value = buffs
            .get_active(
                &BuffKey {
                    group: BuffGroup::Second,
                    flag: 0x0000_0800_0000_0000,
                },
                now,
            )
            .map_or(0, |buff| {
                buff.value.clamp(i16::from(i8::MIN), i16::from(i8::MAX)) as i8
            });
        return weapon_speed.saturating_add(value);
    }
    let booster = buffs
        .get_active(
            &BuffKey {
                group: BuffGroup::Second,
                flag: 0x0000_0800_0000_0000,
            },
            now,
        )
        .filter(|buff| is_spell_booster(buff.skill_id))
        .map_or(0, |buff| {
            buff.value.clamp(i16::from(i8::MIN), i16::from(i8::MAX)) as i8
        });
    6_i8.saturating_add(booster)
}

pub fn requires_full_energy(skill_id: i32) -> bool {
    matches!(
        skill_id,
        5_111_002 | 5_111_004 | 5_121_002 | 15_101_005 | 15_111_001
    )
}

pub fn is_release_charged_skill(skill_id: i32) -> bool {
    matches!(
        skill_id,
        2_121_001 | 2_221_001 | 2_321_001 | 3_221_001 | 5_101_004 | 5_201_002
    )
}

pub fn targeting_skill_range(skill_id: i32, range: Option<[i16; 4]>) -> Option<[i16; 4]> {
    if is_exploding_archer_arrow(skill_id) {
        None
    } else {
        range
    }
}

pub fn area_attack_range_parameters(
    target_count: usize,
    has_area_range: bool,
    multiplier: f64,
    bonus: i16,
) -> (f64, i16) {
    if target_count > 1 && has_area_range {
        (1.0, 0)
    } else {
        (multiplier, bonus)
    }
}

pub fn attack_horizontal_bounds(
    player_x: f64,
    facing_right: bool,
    range: [i16; 4],
    horizontal_range_multiplier: f64,
    horizontal_range_bonus: i16,
) -> (f64, f64) {
    let horizontal_edge =
        (f64::from(range[0]) - f64::from(horizontal_range_bonus)) * horizontal_range_multiplier;
    if facing_right {
        (player_x - f64::from(range[1]), player_x - horizontal_edge)
    } else {
        (player_x + horizontal_edge, player_x + f64::from(range[1]))
    }
}

pub fn v83_skill_mastery(level_value: i64) -> f64 {
    0.1 + level_value.clamp(0, 18) as f64 * 0.05
}

pub fn weapon_mastery_skills(weapon_type: i32) -> &'static [i32] {
    match weapon_type {
        130 | 140 => &[1_100_000, 1_200_000],
        131 | 141 => &[1_100_001],
        132 | 142 => &[1_200_001],
        133 => &[4_200_000],
        143 => &[1_300_000],
        144 => &[1_300_001],
        145 => &[3_100_000],
        146 => &[3_200_000],
        147 => &[4_100_000],
        148 => &[5_100_001, 15_100_001],
        149 => &[5_200_000],
        _ => &[],
    }
}

pub fn physical_attack_attributes(
    job: u16,
    weapon_type: i32,
    strength: i64,
    dexterity: i64,
    luck: i64,
) -> (i64, i64) {
    match weapon_type {
        145 | 146 | 149 => (dexterity, strength),
        133 | 147 if matches!(job / 100, 4 | 14) => (luck, strength.saturating_add(dexterity)),
        _ => (strength, dexterity),
    }
}

/// Heal has six shared slots; the caster and other reached characters take
/// priority over undead. The total is also bounded for malformed input.
pub fn heal_undead_slots(character_targets: usize) -> usize {
    6_usize.saturating_sub(character_targets.clamp(1, 6))
}

/// Undead damage before magic defense, hit chance, and the final damage cap.
/// Interpolating this range uniformly is equivalent to rolling r in [0.1, 1.2].
pub fn heal_undead_damage_range(
    intelligence: i64,
    luck: i64,
    magic_total: i64,
    recovery_rate: i64,
    character_targets: usize,
    undead_targets: usize,
) -> (f64, f64) {
    let characters = character_targets.clamp(1, 6);
    let undead = undead_targets.min(heal_undead_slots(characters));
    let t = (characters + undead).clamp(2, 6) as f64;
    let target_multiplier = (1.0 + 0.5 * (t - 1.0)) / t / 1.5;
    let scale = magic_total.max(0) as f64 * recovery_rate.max(0) as f64 / 100.0 * target_multiplier;
    let intelligence = intelligence.max(0) as f64;
    let luck = luck.max(0) as f64;
    (
        ((intelligence * 0.1 + luck) / 1000.0 + 2.5) * scale,
        ((intelligence * 1.2 + luck) / 1000.0 + 2.5) * scale,
    )
}

pub fn v83_spell_damage_range(
    magic: i64,
    intelligence: i64,
    power: i64,
    mastery: i64,
) -> (f64, f64) {
    let magic = magic.max(0) as f64;
    let intelligence = intelligence.max(0) as f64;
    let power = power.max(0) as f64;
    let mastery = v83_skill_mastery(mastery);
    let quadratic = magic * magic / 1000.0;
    let minimum = ((quadratic + magic * mastery * 0.9) / 30.0 + intelligence / 200.0) * power;
    let maximum = ((quadratic + magic) / 30.0 + intelligence / 200.0) * power;
    (minimum, maximum)
}

pub fn is_final_attack_skill(skill_id: i32) -> bool {
    matches!(
        skill_id,
        1_100_002
            | 1_100_003
            | 1_200_002
            | 1_200_003
            | 1_300_002
            | 1_300_003
            | 3_100_001
            | 3_200_001
            | 11_101_002
            | 13_101_002
    )
}

pub fn final_attack_can_follow(
    final_id: i32,
    skill_id: i32,
    target_count: usize,
    has_area_range: bool,
) -> bool {
    if matches!(
        final_id,
        1_100_002 | 1_100_003 | 1_200_002 | 1_200_003 | 1_300_002 | 1_300_003 | 11_101_002
    ) {
        return matches!(skill_id, 1_001_004 | 1_001_005);
    }
    if final_id == 3_100_001 {
        return matches!(skill_id, 3_001_004 | 3_001_005 | 3_101_005);
    }
    if final_id == 3_200_001 {
        return matches!(skill_id, 3_001_004 | 3_001_005);
    }
    skill_id != 1_111_008
        && !is_final_attack_skill(skill_id)
        && !(target_count > 1 && has_area_range)
}

pub fn final_attack_skill_candidates(weapon_type: i32) -> &'static [i32] {
    match weapon_type {
        130 | 140 => &[1_100_002, 1_200_002, 11_101_002],
        131 | 141 => &[1_100_003],
        132 | 142 => &[1_200_003],
        143 => &[1_300_002],
        144 => &[1_300_003],
        145 => &[3_100_001, 13_101_002],
        146 => &[3_200_001],
        _ => &[],
    }
}

pub fn is_two_handed_weapon(item_id: i32) -> bool {
    matches!(item_id / 10_000, 138 | 140..=144 | 146)
}

pub fn is_taunt_skill(skill_id: i32) -> bool {
    matches!(skill_id, 4_121_003 | 4_221_003)
}

pub fn is_status_projectile_skill(skill_id: i32) -> bool {
    is_taunt_skill(skill_id) || skill_id == 5_221_009
}

/// Attacker values needed by the deterministic portion of v83 damage
/// resolution. The client resolves these from character, inventory, buffs,
/// and NX data before calling into core.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlayerAttackDamageInput {
    pub is_skill: bool,
    pub attack_type_is_magic: bool,
    pub magic_damage: bool,
    pub fixed_damage: Option<i32>,
    pub skill_damage_multiplier: f64,
    pub critical_chance: f64,
    pub critical_minimum_multiplier: f64,
    pub critical_multiplier: f64,
    pub element: Option<u8>,
    pub minimum_damage: f64,
    pub maximum_damage: f64,
    pub level: i32,
    pub total_intelligence: i64,
    pub total_luck: i64,
    pub accuracy: i32,
}

/// Target values needed to resolve player damage, independent of map assets.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MobDefenseInput {
    pub invincible: bool,
    pub only_normal_attack: bool,
    pub weapon_immune: bool,
    pub magic_immune: bool,
    pub fixed_damage: Option<i32>,
    pub elemental_resistances: [u8; 6],
    pub level: i32,
    pub physical_defense: f64,
    pub magic_defense: f64,
    pub avoidability: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AttackDamageOutcome {
    pub damage: i32,
    pub critical: bool,
}

/// Resolves one player hit. `next_random` supplies the client's deterministic
/// per-scene random stream so moving this arithmetic into core does not change
/// hit, damage, or critical roll ordering.
pub fn calculate_player_attack_damage(
    attack: PlayerAttackDamageInput,
    target: MobDefenseInput,
    next_random: impl FnMut() -> f64,
) -> AttackDamageOutcome {
    calculate_player_attack_damage_with_options(attack, target, 1.0, false, next_random)
}

pub fn calculate_player_attack_damage_with_options(
    attack: PlayerAttackDamageInput,
    target: MobDefenseInput,
    after_multiplier: f64,
    critical_replaces_bonus: bool,
    mut next_random: impl FnMut() -> f64,
) -> AttackDamageOutcome {
    if target.invincible || (target.only_normal_attack && attack.is_skill) {
        return AttackDamageOutcome::default();
    }
    if attack.fixed_damage == Some(0) {
        return AttackDamageOutcome::default();
    }
    if (attack.magic_damage && target.magic_immune)
        || (!attack.magic_damage && target.weapon_immune)
    {
        return AttackDamageOutcome {
            damage: 1,
            critical: false,
        };
    }
    if let Some(damage) = target.fixed_damage {
        return AttackDamageOutcome {
            damage,
            critical: false,
        };
    }
    if let Some(damage) = attack.fixed_damage {
        if attack.is_skill && attack.skill_damage_multiplier > 1.0 {
            let critical = !attack.attack_type_is_magic && next_random() < attack.critical_chance;
            let damage = if critical {
                f64::from(damage) * attack.skill_damage_multiplier
            } else {
                f64::from(damage)
            };
            return AttackDamageOutcome {
                damage: damage.clamp(1.0, 99_999.0) as i32,
                critical,
            };
        }
        return AttackDamageOutcome {
            damage: damage.clamp(1, 99_999),
            critical: false,
        };
    }

    let element_multiplier = elemental_effectiveness(attack.element, target.elemental_resistances);
    if element_multiplier == 0.0 {
        return AttackDamageOutcome {
            damage: 1,
            critical: false,
        };
    }
    let hit_chance = if attack.magic_damage {
        magic_hit_chance(
            attack.total_intelligence,
            attack.total_luck,
            attack.level,
            target.level,
            target.avoidability,
        )
    } else {
        player_physical_hit_chance(
            attack.accuracy,
            attack.level,
            target.level,
            target.avoidability,
        )
    };
    if next_random() >= hit_chance {
        return AttackDamageOutcome::default();
    }
    let damage_roll = next_random();
    let critical_roll = next_random();
    let critical = !attack.attack_type_is_magic
        && !attack.magic_damage
        && critical_roll < attack.critical_chance;
    let defense = if attack.magic_damage {
        target.magic_defense
    } else {
        target.physical_defense
    };
    let (minimum, maximum) = damage_after_defense(
        attack.minimum_damage * element_multiplier,
        attack.maximum_damage * element_multiplier,
        defense,
        attack.level,
        target.level,
        attack.magic_damage,
    );
    let base = minimum + (maximum - minimum) * damage_roll;
    let critical_bonus = if critical {
        let low = (attack.critical_minimum_multiplier - 1.0).max(0.0);
        let high = (attack.critical_multiplier - 1.0).max(0.0);
        low + (high - low) * damage_roll
    } else {
        0.0
    };
    let multiplier = if critical_replaces_bonus {
        attack.skill_damage_multiplier * (1.0 + critical_bonus)
    } else {
        attack.skill_damage_multiplier + critical_bonus
    };
    let damage = (base * multiplier).clamp(1.0, 99_999.0) * after_multiplier.max(0.0);

    AttackDamageOutcome {
        damage: damage as i32,
        critical,
    }
}

/// Ordinals start at zero. Penetrating attacks vary by target, Barrage by hit.
pub fn skill_after_multiplier(
    skill_id: i32,
    source_skill_id: i32,
    target_index: usize,
    hit_index: usize,
) -> f64 {
    let target = target_index.min(255) as i32;
    match skill_id {
        3_201_005 => 0.9_f64.powi(target),
        3_221_001 => 1.2_f64.powi(target),
        2_221_006 => 0.7_f64.powi(target),
        5_121_002 => (2.0_f64 / 3.0).powi(target),
        5_121_007 | 15_111_004 if hit_index >= 4 => 2.0_f64.powi((hit_index - 3).min(20) as i32),
        id if is_final_attack_skill(id) && source_skill_id == 1_001_005 => {
            2.0 * (1.0_f64 / 3.0).powi(target)
        }
        _ => 1.0,
    }
}

/// Percentage reductions in their incoming-hit order; guard's reflected damage
/// is capped by the monster's maximum HP. Values are clamped defensively.
#[derive(Clone, Copy, Debug)]
pub struct IncomingDamageModifiers {
    pub invincible_percent: i32,
    pub power_guard_percent: i32,
    pub power_guard_boss: bool,
    pub power_guard_reflect_cap: i32,
    pub combo_barrier_per_mille: i32,
    pub achilles_per_mille: i32,
    pub high_defense_per_mille: i32,
    pub meso_guard: bool,
}

impl Default for IncomingDamageModifiers {
    fn default() -> Self {
        Self {
            invincible_percent: 0,
            power_guard_percent: 0,
            power_guard_boss: false,
            power_guard_reflect_cap: 0,
            combo_barrier_per_mille: 1000,
            achilles_per_mille: 1000,
            high_defense_per_mille: 1000,
            meso_guard: false,
        }
    }
}

/// Magic Guard takes priority over Meso Guard unless the monster burns MP.
pub fn meso_guard_applies(meso_guard: bool, magic_guard: bool, mp_burn: i32) -> bool {
    meso_guard && (!magic_guard || mp_burn > 0)
}

pub fn apply_incoming_damage_modifiers(damage: i32, modifiers: IncomingDamageModifiers) -> i32 {
    if damage <= 0 {
        return damage;
    }
    let mut result =
        i64::from(damage) * i64::from(100 - modifiers.invincible_percent.clamp(0, 100)) / 100;
    let divisor = if modifiers.power_guard_boss { 200 } else { 100 };
    let reflected = (result * i64::from(modifiers.power_guard_percent.clamp(0, 100)) / divisor)
        .min(i64::from(modifiers.power_guard_reflect_cap.max(0)));
    result -= reflected;
    for retained in [
        modifiers.combo_barrier_per_mille,
        modifiers.achilles_per_mille,
        modifiers.high_defense_per_mille,
    ] {
        result = result * i64::from(retained.clamp(0, 1000)) / 1000;
    }
    if modifiers.meso_guard {
        result = (result + 1) / 2;
    }
    result.min(i64::from(i32::MAX)) as i32
}

/// Monster attacks use PAD/MAD directly, not character weapon formulas.
pub fn monster_attack_damage(attack: f64, defense: i64) -> i32 {
    let attack = attack.clamp(1.0, 29_999.0);
    let minimum = attack * 0.85;
    let base = (minimum - attack) * minimum / 9_999_999.0 + attack;
    let reduced_defense = defense.max(0).saturating_mul(3) / 4;
    (base - reduced_defense as f64).max(1.0) as i32
}

/// Applies v83 defense to the two ends of a damage range before the damage roll.
pub fn damage_after_defense(
    minimum: f64,
    maximum: f64,
    defense: f64,
    attacker_level: i32,
    target_level: i32,
    magic: bool,
) -> (f64, f64) {
    let difference = target_level.saturating_sub(attacker_level).max(0) as f64;
    let defense = defense.max(0.0);
    if magic {
        let adjusted = defense * (1.0 + 0.01 * difference);
        (minimum - adjusted * 0.6, maximum - adjusted * 0.5)
    } else {
        let factor = (1.0 - 0.01 * difference).max(0.0);
        (
            minimum * factor - defense * 0.6,
            maximum * factor - defense * 0.5,
        )
    }
}

pub fn elemental_resistance_index(element: u8) -> Option<usize> {
    match element.to_ascii_uppercase() {
        b'F' => Some(0),
        b'I' => Some(1),
        b'L' => Some(2),
        b'S' => Some(3),
        b'H' => Some(4),
        b'D' => Some(5),
        _ => None,
    }
}

pub fn elemental_effectiveness(element: Option<u8>, resistances: [u8; 6]) -> f64 {
    let Some(index) = element.and_then(elemental_resistance_index) else {
        return 1.0;
    };
    match resistances[index] {
        1 => 0.0,
        2 => 0.5,
        3 => 1.5,
        _ => 1.0,
    }
}

pub fn player_physical_hit_chance(
    accuracy: i32,
    attacker_level: i32,
    target_level: i32,
    avoidability: f64,
) -> f64 {
    let difference = target_level.saturating_sub(attacker_level).max(0) as f64;
    if avoidability <= 0.0 {
        return 1.0;
    }
    (f64::from(accuracy.max(0)) / ((1.84 + 0.07 * difference) * avoidability) - 1.0).clamp(0.0, 1.0)
}

pub fn magic_hit_chance(
    intelligence: i64,
    luck: i64,
    attacker_level: i32,
    target_level: i32,
    avoidability: f64,
) -> f64 {
    let accuracy = intelligence.max(0) / 10 + luck.max(0) / 10;
    let level_difference = target_level.saturating_sub(attacker_level).max(0) as f64;
    let required = (avoidability.max(0.0) + 1.0) * (1.0 + 0.0415 * level_difference);
    let ratio = accuracy as f64 / required;
    if ratio >= 1.0 {
        return 1.0;
    }
    (-2.5795 * ratio * ratio + 5.2343 * ratio - 1.6749).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::{
        SkillUseBlockReason, SkillUseRules, evaluate_skill_use, fallback_weapon_attack_class,
        regular_attack_stance, skill_job_can_use, weapon_damage_multiplier,
    };

    #[test]
    fn skill_positions_follow_class_restrictions() {
        use super::skill_position_allows_cast as allows;

        let ground = [
            1_000, 1_311_006, 2_001_004, 2_001_005, 2_101_003, 2_101_004, 2_101_005, 2_201_003,
            2_201_004, 2_201_005, 2_301_005, 2_111_003, 2_111_006, 2_211_002, 2_211_003, 2_211_006,
            2_311_002, 2_311_004, 2_311_006, 3_001_004, 3_001_005, 3_101_005, 3_201_005, 3_111_002,
            3_111_003, 3_111_004, 3_111_005, 3_111_006, 3_211_002, 3_211_003, 3_211_004, 3_211_005,
            3_211_006, 4_211_006, 1_121_006, 2_121_007, 3_121_004, 5_111_006, 5_211_001, 5_221_007,
        ];
        let ground_air = [
            1_001_004, 1_001_005, 1_201_006, 1_111_003, 1_111_004, 1_111_005, 1_111_006, 1_111_007,
            1_111_008, 1_211_002, 1_211_009, 1_311_001, 1_311_002, 1_311_003, 1_311_004, 1_311_005,
            1_311_007, 2_101_002, 2_201_002, 2_301_001, 2_301_002, 2_111_002, 2_111_004, 2_211_004,
            2_311_005, 3_101_003, 3_201_003, 4_001_002, 4_001_334, 4_001_344, 4_101_005, 4_201_004,
            4_201_005, 4_111_003, 4_111_004, 4_111_005, 4_211_002, 4_211_004, 1_121_008, 4_221_007,
            5_001_002,
        ];
        for (skills, expected) in [
            (&ground[..], [true, false, false, false]),
            (&ground_air[..], [true, true, false, false]),
            (&[4_111_006][..], [false, true, false, false]),
            (
                &[
                    1_001, 1_002, 1_001_003, 2_301_004, 4_211_001, 5_101_006, 1_121_000, 999_999,
                ][..],
                [true, true, true, true],
            ),
        ] {
            for &skill in skills {
                for ((on_ground, climbing), allowed) in
                    [(true, false), (false, false), (true, true), (false, true)]
                        .into_iter()
                        .zip(expected)
                {
                    assert_eq!(
                        allows(skill, on_ground, climbing),
                        allowed,
                        "skill {skill}, on_ground={on_ground}, climbing={climbing}"
                    );
                }
            }
        }
    }

    #[test]
    fn weapon_damage_multipliers_match_v83_categories() {
        for (weapon_type, expected) in [
            (130, 4.0),
            (132, 4.4),
            (143, 5.0),
            (145, 3.4),
            (146, 3.6),
            (140, 4.6),
            (148, 4.8),
            (999, 0.0),
        ] {
            assert_eq!(weapon_damage_multiplier(weapon_type), expected);
        }
    }

    #[test]
    fn missing_nx_attack_class_uses_legacy_weapon_fallbacks() {
        for (weapon_type, expected) in [
            (130, 1),
            (143, 2),
            (145, 3),
            (146, 4),
            (142, 5),
            (138, 6),
            (148, 8),
            (149, 9),
            (999, 0),
        ] {
            assert_eq!(fallback_weapon_attack_class(weapon_type), expected);
        }
    }

    #[test]
    fn regular_attack_stances_cycle_and_handle_degenerate_weapons() {
        assert_eq!(regular_attack_stance(1, 130, false, 0), Some(15));
        assert_eq!(regular_attack_stance(1, 130, false, 4), Some(25));
        assert_eq!(regular_attack_stance(1, 130, false, 5), Some(15));
        assert_eq!(regular_attack_stance(3, 145, false, 0), Some(30));
        assert_eq!(regular_attack_stance(3, 145, false, 1), Some(32));
        assert_eq!(regular_attack_stance(3, 145, true, 0), Some(11));
        assert_eq!(regular_attack_stance(8, 148, false, 0), Some(23));
        assert_eq!(regular_attack_stance(8, 148, false, 1), Some(24));
        assert_eq!(regular_attack_stance(0, 130, false, 0), None);
    }

    #[test]
    fn skill_job_restrictions_follow_legacy_job_progression() {
        assert!(skill_job_can_use(110, 1_004)); // beginner skill
        assert!(skill_job_can_use(110, 1_000_000)); // warrior parent job
        assert!(skill_job_can_use(110, 1_100_000)); // fighter job
        assert!(!skill_job_can_use(110, 1_200_000)); // magician job
        assert!(skill_job_can_use(112, 1_110_000)); // fourth job keeps third job skills
        assert!(skill_job_can_use(2000, 20_000_000)); // Aran beginner line
        assert!(!skill_job_can_use(2000, 1_000_000));
    }

    #[test]
    fn skill_use_restrictions_preserve_legacy_check_order_and_costs() {
        let base = SkillUseRules {
            skill_id: 1_100_000,
            skill_level: 3,
            master_level: 20,
            job_id: 110,
            current_hp: 100,
            hp_cost: 10,
            current_mp: 100,
            mp_cost: 10,
            required_weapon: Some(130),
            weapon_type: Some(130),
            uses_projectile: true,
            available_projectiles: 5,
            projectile_cost: 2,
        };
        assert_eq!(evaluate_skill_use(base), None);
        assert_eq!(
            evaluate_skill_use(SkillUseRules {
                skill_level: 21,
                ..base
            }),
            Some(SkillUseBlockReason::NotMastered)
        );
        assert_eq!(
            evaluate_skill_use(SkillUseRules {
                job_id: 120,
                ..base
            }),
            Some(SkillUseBlockReason::WrongJob)
        );
        assert_eq!(
            evaluate_skill_use(SkillUseRules {
                current_hp: 10,
                ..base
            }),
            Some(SkillUseBlockReason::InsufficientHp)
        );
        assert_eq!(
            evaluate_skill_use(SkillUseRules {
                current_mp: 9,
                ..base
            }),
            Some(SkillUseBlockReason::InsufficientMp)
        );
        assert_eq!(
            evaluate_skill_use(SkillUseRules {
                weapon_type: Some(140),
                ..base
            }),
            Some(SkillUseBlockReason::WrongWeapon)
        );
        assert_eq!(
            evaluate_skill_use(SkillUseRules {
                available_projectiles: 1,
                ..base
            }),
            Some(SkillUseBlockReason::InsufficientAmmo)
        );
    }
}

#[cfg(test)]
mod attack_damage_tests {
    use super::{MobDefenseInput, PlayerAttackDamageInput, calculate_player_attack_damage};

    #[test]
    fn physical_attack_uses_supplied_roll_order_for_critical_damage() {
        let attack = PlayerAttackDamageInput {
            accuracy: 50,
            skill_damage_multiplier: 1.0,
            critical_chance: 1.0,
            critical_minimum_multiplier: 1.5,
            critical_multiplier: 2.0,
            minimum_damage: 100.0,
            maximum_damage: 200.0,
            ..Default::default()
        };
        let mut rolls = [0.0, 0.5, 0.0].into_iter();
        let result = calculate_player_attack_damage(attack, MobDefenseInput::default(), || {
            rolls.next().unwrap()
        });

        assert_eq!(result.damage, 262);
        assert!(result.critical);
        assert_eq!(rolls.next(), None);
    }

    #[test]
    fn magic_damage_consumes_critical_roll_without_critical_hit() {
        let attack = PlayerAttackDamageInput {
            attack_type_is_magic: true,
            magic_damage: true,
            total_intelligence: 10_000,
            skill_damage_multiplier: 1.0,
            critical_chance: 1.0,
            minimum_damage: 100.0,
            maximum_damage: 200.0,
            ..Default::default()
        };
        let mut rolls = [0.0, 0.75, 0.0].into_iter();
        let result = calculate_player_attack_damage(attack, MobDefenseInput::default(), || {
            rolls.next().unwrap()
        });

        assert_eq!(result.damage, 175);
        assert!(!result.critical);
        assert_eq!(rolls.next(), None);
    }

    #[test]
    fn defense_is_applied_to_range_before_skill_and_critical() {
        let attack = PlayerAttackDamageInput {
            accuracy: 1000,
            level: 10,
            minimum_damage: 100.0,
            maximum_damage: 200.0,
            skill_damage_multiplier: 2.0,
            critical_chance: 1.0,
            critical_minimum_multiplier: 1.5,
            critical_multiplier: 1.5,
            ..Default::default()
        };
        let target = MobDefenseInput {
            level: 20,
            physical_defense: 20.0,
            ..Default::default()
        };
        let mut rolls = [0.0, 0.5, 0.0].into_iter();
        let result = calculate_player_attack_damage(attack, target, || rolls.next().unwrap());
        // [78, 170], midpoint 124; 200% skill + 50% critical.
        assert_eq!(result.damage, 310);
    }

    #[test]
    fn magic_defense_scales_with_target_level() {
        let (min, max) = super::damage_after_defense(100.0, 200.0, 100.0, 10, 20, true);
        assert!((min - 34.0).abs() < 1e-9);
        assert!((max - 145.0).abs() < 1e-9);
    }

    #[test]
    fn incoming_buffs_are_ordered_and_keep_miss_sentinels() {
        let mods = super::IncomingDamageModifiers {
            invincible_percent: 20,
            power_guard_percent: 40,
            power_guard_reflect_cap: 1000,
            combo_barrier_per_mille: 800,
            achilles_per_mille: 900,
            high_defense_per_mille: 950,
            meso_guard: true,
            ..Default::default()
        };
        // 1000 -> 800 -> 480 -> 384 -> 345 -> 327 -> 164.
        assert_eq!(super::apply_incoming_damage_modifiers(1000, mods), 164);
        assert_eq!(super::apply_incoming_damage_modifiers(-1, mods), -1);
        assert_eq!(super::apply_incoming_damage_modifiers(0, mods), 0);
        let boss = super::IncomingDamageModifiers {
            power_guard_boss: true,
            ..mods
        };
        assert_eq!(super::apply_incoming_damage_modifiers(1000, boss), 219);
    }

    #[test]
    fn shield_defense_and_power_guard_reflection_reduce_incoming_hits() {
        assert_eq!(super::monster_attack_damage(100.0, 0), 99);
        assert_eq!(super::monster_attack_damage(100.0, 60), 54);
        let guard = super::IncomingDamageModifiers {
            power_guard_percent: 40,
            power_guard_reflect_cap: 1_000,
            ..Default::default()
        };
        assert_eq!(super::apply_incoming_damage_modifiers(1_000, guard), 600);
        assert_eq!(
            super::apply_incoming_damage_modifiers(
                1_000,
                super::IncomingDamageModifiers {
                    power_guard_boss: true,
                    ..guard
                }
            ),
            800
        );
        assert_eq!(
            super::apply_incoming_damage_modifiers(
                1_000,
                super::IncomingDamageModifiers {
                    power_guard_reflect_cap: 100,
                    ..guard
                }
            ),
            900
        );
    }

    #[test]
    fn magic_guard_takes_priority_unless_monster_burns_mp() {
        assert!(!super::meso_guard_applies(true, true, 0));
        assert!(super::meso_guard_applies(true, true, 10));
        assert!(super::meso_guard_applies(true, false, 0));
        assert!(!super::meso_guard_applies(false, false, 10));
    }

    #[test]
    fn heal_shares_six_slots_and_uses_combined_targets() {
        assert_eq!(super::heal_undead_slots(1), 5);
        assert_eq!(super::heal_undead_slots(2), 4);
        assert_eq!(super::heal_undead_slots(3), 3);
        assert_eq!(super::heal_undead_slots(6), 0);
        assert_eq!(super::heal_undead_slots(99), 0);
        for (total, expected) in [
            (2, 0.5),
            (3, 4.0 / 9.0),
            (4, 5.0 / 12.0),
            (5, 0.4),
            (6, 7.0 / 18.0),
        ] {
            let (min, max) = super::heal_undead_damage_range(100, 20, 300, 150, 1, total - 1);
            assert!((min - (2.53 * 450.0 * expected)).abs() < 1e-9);
            assert!((max - (2.64 * 450.0 * expected)).abs() < 1e-9);
        }
        assert_eq!(
            super::heal_undead_damage_range(100, 20, 300, 150, 1, 0),
            super::heal_undead_damage_range(100, 20, 300, 150, 1, 1)
        );
    }

    #[test]
    fn heal_damage_roll_is_applied_once_to_the_undead_pool() {
        let (minimum, maximum) = super::heal_undead_damage_range(100, 20, 300, 150, 1, 1);
        let attack = PlayerAttackDamageInput {
            attack_type_is_magic: true,
            magic_damage: true,
            total_intelligence: 100,
            minimum_damage: minimum,
            maximum_damage: maximum,
            skill_damage_multiplier: 1.0,
            ..Default::default()
        };
        let mut rolls = [0.0, 0.5, 0.0].into_iter();
        let outcome = calculate_player_attack_damage(attack, MobDefenseInput::default(), || {
            rolls.next().unwrap()
        });
        assert_eq!(outcome.damage, 581);
    }

    #[test]
    fn monster_attack_uses_attack_cap_and_reduced_defense() {
        assert_eq!(super::monster_attack_damage(100.0, 100), 24);
        assert_eq!(super::monster_attack_damage(100.0, 1), 99);
        assert_eq!(super::monster_attack_damage(100.0, 999), 1);
        assert_eq!(
            super::monster_attack_damage(100_000.0, 0),
            super::monster_attack_damage(29_999.0, 0)
        );
    }

    #[test]
    fn sequential_modifiers_apply_after_the_damage_cap() {
        let attack = PlayerAttackDamageInput {
            accuracy: 1000,
            minimum_damage: 100_000.0,
            maximum_damage: 100_000.0,
            skill_damage_multiplier: 1.0,
            ..Default::default()
        };
        let mut rolls = [0.0, 0.0, 0.0].into_iter();
        let outcome = super::calculate_player_attack_damage_with_options(
            attack,
            MobDefenseInput::default(),
            1.2,
            false,
            || rolls.next().unwrap(),
        );
        assert_eq!(outcome.damage, 119_998);
        assert!((super::skill_after_multiplier(3_201_005, 0, 2, 0) - 0.81).abs() < 1e-9);
        assert!((super::skill_after_multiplier(3_221_001, 0, 2, 0) - 1.44).abs() < 1e-9);
        assert!((super::skill_after_multiplier(2_221_006, 0, 2, 0) - 0.49).abs() < 1e-9);
        assert!((super::skill_after_multiplier(5_121_002, 0, 2, 0) - 4.0 / 9.0).abs() < 1e-9);
        assert_eq!(super::skill_after_multiplier(5_121_007, 0, 0, 4), 2.0);
        assert_eq!(super::skill_after_multiplier(5_121_007, 0, 0, 5), 4.0);
        assert!(
            (super::skill_after_multiplier(1_100_002, 1_001_005, 1, 0) - 2.0 / 3.0).abs() < 1e-9
        );
    }

    #[test]
    fn elemental_immunity_returns_one_without_advancing_random_state() {
        let attack = PlayerAttackDamageInput {
            element: Some(b'I'),
            minimum_damage: 100.0,
            maximum_damage: 200.0,
            ..Default::default()
        };
        let target = MobDefenseInput {
            elemental_resistances: [0, 1, 0, 0, 0, 0],
            ..Default::default()
        };
        let mut calls = 0;
        let result = calculate_player_attack_damage(attack, target, || {
            calls += 1;
            0.0
        });

        assert_eq!(result.damage, 1);
        assert!(!result.critical);
        assert_eq!(calls, 0);
    }
}
