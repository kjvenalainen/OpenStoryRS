fn is_power_knockback(skill_id: i32) -> bool {
    matches!(skill_id, 3_101_003 | 3_201_003)
}

fn is_ninja_storm(skill_id: i32) -> bool {
    skill_id == 4_121_008
}

fn is_exploding_archer_arrow(skill_id: i32) -> bool {
    matches!(skill_id, 3_101_005 | 3_111_003 | 3_211_003)
}

fn combo_finisher_multiplier(skill_id: i32, buffs: &CharacterBuffs, now: Instant) -> Option<f64> {
    if !matches!(skill_id, 1_111_003..=1_111_006) {
        return None;
    }
    let combo = buffs.get_active(
        &character_buff_key(openstory_protocol::BuffMaskGroup::Second, 0x0020_0000_0000_0000),
        now,
    ).filter(|buff| buff.skill_id == 1_111_002)?;
    match combo.value.saturating_sub(1) {
        ..=0 => None,
        1 => Some(1.0),
        2 => Some(1.2),
        3 => Some(1.54),
        4 => Some(2.0),
        _ => Some(2.5),
    }
}

fn is_combo_finisher(skill_id: i32) -> bool {
    matches!(skill_id, 1_111_003..=1_111_006)
}

fn attack_shows_projectile(skill_id: i32) -> bool {
    !is_power_knockback(skill_id)
        && !is_ninja_storm(skill_id)
        && !matches!(skill_id, 3_111_004 | 3_211_004)
}

fn soul_arrow_projectile_skill(
    buffs: &CharacterBuffs,
    weapon_type: i32,
    now: Instant,
) -> Option<i32> {
    let buff = buffs.get_active(
        &character_buff_key(
            openstory_protocol::BuffMaskGroup::Second,
            0x0001_0000_0000_0000,
        ),
        now,
    )?;
    match (weapon_type, buff.skill_id) {
        (145, 3_101_004 | 13_101_003) | (146, 3_201_004) => Some(buff.skill_id),
        _ => None,
    }
}

fn teleport_cast_blocked(skill_id: i32, scene: Option<&MapSceneRuntime>) -> bool {
    is_teleport_skill(skill_id) && scene.is_some_and(|scene| scene.teleport_cooldown > 0)
}

fn is_spell_booster(skill_id: i32) -> bool {
    matches!(skill_id, 2_111_005 | 2_211_005 | 12_101_004)
}

const BUFFSTAT_WK_CHARGE: u64 = 0x0040_0000_0000_0000;

fn is_white_knight_charge_buff(skill_id: i32) -> bool {
    matches!(skill_id, 1_211_003..=1_211_008)
}

fn replace_white_knight_charge_buffs(buffs: &mut CharacterBuffs, skill_id: i32) {
    if is_white_knight_charge_buff(skill_id) {
        for previous in 1_211_003..=1_211_008 {
            buffs.cancel_skill(previous);
        }
    }
}

fn attack_speed_with_booster(
    weapon_speed: i8,
    buffs: &CharacterBuffs,
    spell: bool,
    now: Instant,
) -> i8 {
    if !spell {
        let value = buffs
            .get_active(
                &character_buff_key(
                    openstory_protocol::BuffMaskGroup::Second,
                    0x0000_0800_0000_0000,
                ),
                now,
            )
            .map_or(0, |buff| {
                buff.value.clamp(i16::from(i8::MIN), i16::from(i8::MAX)) as i8
            });
        return weapon_speed.saturating_add(value);
    }
    let booster = buffs
        .get_active(
            &character_buff_key(
                openstory_protocol::BuffMaskGroup::Second,
                0x0000_0800_0000_0000,
            ),
            now,
        )
        .filter(|buff| is_spell_booster(buff.skill_id))
        .map_or(0, |buff| {
            buff.value.clamp(i16::from(i8::MIN), i16::from(i8::MAX)) as i8
        });
    6_i8.saturating_add(booster)
}

// Measured v83 cast durations by spell and Spell Booster tier.
fn standard_spell_duration(skill_id: i32, speed: i8) -> Option<Duration> {
    let times = match skill_id {
        2_001_004 | 2_001_005 | 2_101_004 | 2_101_005 | 2_201_004 | 2_201_005 | 2_301_005
        | 2_121_003 | 2_121_006 | 2_221_003 | 2_321_007 => [810, 750, 720],
        2_221_006 => [780, 750, 690],
        2_211_002 | 2_311_004 => [1050, 990, 930],
        2_111_006 | 2_211_006 => [900, 870, 810],
        2_121_007 | 2_221_007 => [3480, 3270, 3060],
        2_211_003 => [1320, 1230, 1140],
        2_111_003 => [1500, 1410, 1320],
        2_321_008 => [2700, 2700, 2700],
        12_111_005 => [1440, 1350, 1260],
        12_111_006 => [870, 810, 750],
        _ => return None,
    };
    Some(Duration::from_millis(
        times[match speed {
            ..=4 => 2,
            5 => 1,
            _ => 0,
        }],
    ))
}

fn action_animation_rate(
    frames: &[AvatarFrameRuntime],
    stance: u8,
    duration: Duration,
    fallback: f64,
) -> f64 {
    let authored = frames
        .iter()
        .filter(|frame| frame.motion == AvatarMotion::Attack(stance))
        .fold(Duration::ZERO, |total, frame| {
            total.saturating_add(frame.delay)
        });
    if authored.is_zero() || duration.is_zero() {
        fallback
    } else {
        authored.as_secs_f64() / duration.as_secs_f64()
    }
}

fn player_skill_attack_type(
    basic_type: openstory_protocol::AttackType,
    weapon_type: i32,
    skill_is_magic: Option<bool>,
) -> openstory_protocol::AttackType {
    if skill_is_magic.is_some_and(|magic| magic || matches!(weapon_type, 137 | 138)) {
        openstory_protocol::AttackType::Magic
    } else {
        basic_type
    }
}

fn skill_use_block_reason(
    skill: &SkillUiEntry,
    character: &openstory_protocol::CharacterInfo,
    inventory: Option<&openstory_protocol::InventorySnapshot>,
) -> Option<&'static str> {
    let weapon_type = equipped_weapon_id(&character.look).map(|item_id| item_id / 10_000);
    let uses_projectile = weapon_type.is_some_and(|kind| weapon_projectile_prefix(kind).is_some());
    let available_projectiles =
        weapon_type.map_or(0, |kind| weapon_projectile_count(inventory, kind));
    if skill_missing_required_item(skill, inventory) {
        return Some("You need the required item to use that skill.");
    }
    match evaluate_skill_use(SkillUseRules {
        skill_id: skill.id,
        skill_level: skill.level,
        master_level: skill.master_level,
        job_id: character.stats.job,
        current_hp: character.stats.hp,
        hp_cost: skill.hp_cost,
        current_mp: character.stats.mp,
        mp_cost: skill.mp_cost,
        required_weapon: skill.required_weapon,
        weapon_type,
        uses_projectile,
        available_projectiles,
        projectile_cost: if skill.attack { skill.bullet_cost } else { 0 },
    }) {
        Some(SkillUseBlockReason::NotMastered) => Some("You have not mastered that skill yet."),
        Some(SkillUseBlockReason::WrongJob) => Some("Your job cannot use that skill."),
        Some(SkillUseBlockReason::InsufficientHp) => {
            Some("You do not have enough HP to use that skill.")
        }
        Some(SkillUseBlockReason::InsufficientMp) => {
            Some("You do not have enough MP to use that skill.")
        }
        Some(SkillUseBlockReason::WrongWeapon) => {
            Some("You cannot use that skill with your current weapon.")
        }
        Some(SkillUseBlockReason::InsufficientAmmo) => {
            Some("You do not have enough ammunition to use that skill.")
        }
        None => None,
    }
}

fn skill_missing_required_item(
    skill: &SkillUiEntry,
    inventory: Option<&openstory_protocol::InventorySnapshot>,
) -> bool {
    let Some((item_id, required_count)) = skill.item_requirement else {
        return false;
    };
    let available_count = inventory.map_or(0, |inventory| {
        inventory
            .items
            .iter()
            .filter(|item| {
                item.item_id == item_id
                    && matches!(
                        item.inventory_type,
                        openstory_protocol::InventoryType::Use
                            | openstory_protocol::InventoryType::Etc
                    )
            })
            .map(|item| item.count)
            .fold(0_u16, u16::saturating_add)
    });
    available_count < required_count
}

// Keep Arrow Bomb moving forward when a target's center is behind its launch point.
fn exploding_arrow_projectile_target(player_x: f64, facing_right: bool, target_x: f64) -> f64 {
    if facing_right {
        target_x.max(player_x + 40.0)
    } else {
        target_x.min(player_x - 40.0)
    }
}

fn targeting_skill_range(skill_id: i32, range: Option<[i16; 4]>) -> Option<[i16; 4]> {
    // These rectangles describe the impact area, not the projectile search area.
    if is_exploding_archer_arrow(skill_id) {
        None
    } else {
        range
    }
}

fn area_attack_range_parameters(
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

// Targeted projectile and magic attacks search successive forward bands.
fn stepped_target_reach(
    attack_type: openstory_protocol::AttackType,
    weapon_type: i32,
    skill_id: i32,
    target_count: usize,
    has_area_range: bool,
    multiplier: f64,
    bonus: i16,
) -> Option<f64> {
    if target_count > 1 && has_area_range {
        return None;
    }
    let job = skill_id / 10_000;
    let base = match attack_type {
        openstory_protocol::AttackType::Magic
            if skill_id > 0
                && matches!(job, 200 | 210..=212 | 220..=222 | 230..=232 | 1200..=1211 | 2200..=2218) =>
        {
            300.0
        }
        openstory_protocol::AttackType::Ranged if matches!(weapon_type, 145 | 146) => {
            if skill_id == 3_001_004 { 350.0 } else { 300.0 }
        }
        openstory_protocol::AttackType::Ranged if weapon_type == 147 => 200.0,
        _ => return None,
    };
    Some((base * multiplier + f64::from(bonus)).max(0.0))
}

fn stepped_target_overlap(
    player: (f64, f64),
    facing_right: bool,
    reach: f64,
    bounds: (f64, f64, f64, f64),
) -> Option<f64> {
    let (left, top, right, bottom) = bounds;
    let (near, far) = if facing_right {
        (left - player.0, right - player.0)
    } else {
        (player.0 - right, player.0 - left)
    };
    let center_y = player.1 - 28.0;
    let mut start = 50.0;
    while start < reach {
        let end = (start + 20.0_f64).min(reach);
        let half_height = start / 4.0;
        if near <= end
            && far >= start
            && top <= center_y + half_height
            && bottom >= center_y - half_height
        {
            return Some(start);
        }
        start += 20.0;
    }
    None
}

fn attack_horizontal_bounds(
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

fn character_buff_value(
    active_buffs: &CharacterBuffs,
    group: openstory_protocol::BuffMaskGroup,
    flag: u64,
) -> i16 {
    let now = Instant::now();
    active_buffs.value(&character_buff_key(group, flag), now)
}

fn character_has_buff(
    active_buffs: &CharacterBuffs,
    group: openstory_protocol::BuffMaskGroup,
    flag: u64,
) -> bool {
    character_buff_value(active_buffs, group, flag) != 0
}

fn character_can_use_skill(job_id: u16, skill_id: i32) -> bool {
    let Ok(required_job) = u16::try_from(skill_id / 10_000) else {
        return false;
    };
    required_job == 0 || (0..=4).any(|tab| skill_subjob_for_tab(job_id, tab) == Some(required_job))
}

fn character_has_mob_skill_buff(
    active_buffs: &CharacterBuffs,
    group: openstory_protocol::BuffMaskGroup,
    flag: u64,
    mob_skill_type: u16,
) -> bool {
    let now = Instant::now();
    active_buffs
        .get_active(&character_buff_key(group, flag), now)
        .is_some_and(|buff| {
            // MobSkillId is serialized as a little-endian pair of u16s:
            // type first, then level. Character skill IDs do not overlap.
            let encoded_skill_id = buff.skill_id as u32;
            encoded_skill_id as u16 == mob_skill_type && (encoded_skill_id >> 16) as u16 != 0
        })
}

fn player_movement_forces(
    character: &openstory_protocol::CharacterInfo,
    archive: &NxArchive,
    skill_archive: &NxArchive,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
    active_buffs: &CharacterBuffs,
    forced_stats: &ForcedEquipmentStats,
    is_slowed: bool,
) -> (f64, f64, f64) {
    let mut speed = 100_i64;
    let mut jump = 100_i64;
    let equipped_items = character
        .look
        .equips
        .iter()
        .map(|(_, item_id)| *item_id)
        .collect::<HashSet<_>>();
    for item_id in equipped_items {
        let Some(category) = character_equip_category(item_id) else {
            continue;
        };
        let info_path = format!("{category}/0{item_id}.img/info");
        let Some(info) = archive.root().resolve(&info_path).ok().flatten() else {
            continue;
        };
        speed = speed.saturating_add(integer_property(&info, "incSpeed").unwrap_or(0));
        jump = jump.saturating_add(integer_property(&info, "incJump").unwrap_or(0));
    }
    for skill_id in [3_110_000, 3_210_000] {
        if character_can_use_skill(character.stats.job, skill_id)
            && let Some(level) = learned_skill_level(skill_archive, skills, skill_id)
        {
            speed = speed.saturating_add(integer_property(&level, "speed").unwrap_or(0));
        }
    }
    speed = speed.saturating_add(active_buffs.total_value(
        &character_buff_key(openstory_protocol::BuffMaskGroup::Second, BUFFSTAT_SPEED),
        Instant::now(),
    ));
    jump = jump.saturating_add(i64::from(character_buff_value(
        active_buffs,
        openstory_protocol::BuffMaskGroup::Second,
        0x0000_0100_0000_0000,
    )));
    if let Some(value) = forced_stats.speed {
        speed = i64::from(value);
    }
    if let Some(value) = forced_stats.jump {
        jump = i64::from(value);
    }

    // The legacy stat table caps total speed at 140 and jump at 123.
    let speed = speed.clamp(0, 140) as f64;
    let jump = jump.clamp(0, 123) as f64;
    let mut walk_force = 0.05 + 0.11 * speed / 100.0;
    if is_slowed {
        walk_force *= 0.5;
    }
    (walk_force, 1.0 + 3.5 * jump / 100.0, speed / 100.0)
}

fn calculate_player_mob_damage(
    magic: bool,
    character: &openstory_protocol::CharacterInfo,
    inventory: Option<&openstory_protocol::InventorySnapshot>,
    attack: i32,
    archive: &NxArchive,
    active_buffs: &CharacterBuffs,
    forced_stats: &ForcedEquipmentStats,
) -> i32 {
    let mut defense = 0_i64;
    let mut found_inventory_defense = false;
    if let Some(inventory) = inventory {
        for item in inventory.equipped() {
            if let Some(equip) = item.equip.as_ref() {
                // The wire equipment stat table already includes scroll and
                // upgrade bonuses, using the matching physical or magic defense column.
                defense = defense.saturating_add(i64::from(equip.stats[if magic { 9 } else { 8 }]));
                found_inventory_defense = true;
            }
        }
    }
    if !found_inventory_defense {
        for (_, item_id) in &character.look.equips {
            let Some(category) = character_equip_category(*item_id) else {
                continue;
            };
            let info_path = format!("{category}/0{item_id}.img/info");
            if let Some(info) = archive.root().resolve(&info_path).ok().flatten() {
                // Use the same NX defense fields as the equipment UI.
                defense = defense.saturating_add(
                    integer_property(&info, if magic { "incMDD" } else { "incPDD" }).unwrap_or(0),
                );
            }
        }
    }

    defense = defense
        .saturating_add(i64::from(character_buff_value(
            active_buffs,
            openstory_protocol::BuffMaskGroup::Second,
            if magic {
                0x0000_0008_0000_0000
            } else {
                0x0000_0002_0000_0000
            },
        )))
        .clamp(0, 999);
    if let Some(value) = if magic {
        forced_stats.magic_defense
    } else {
        forced_stats.weapon_defense
    } {
        defense = i64::from(value).clamp(0, 999);
    }

    // The server applies Achilles after receiving this damage, so report the
    // pre-Achilles amount and predict the reduction separately for display.
    if defense == 0 {
        attack
    } else {
        attack / 2 + i32::try_from(i64::from(attack) / defense).unwrap_or(0)
    }
}

// Returns the chance and whether the server should render Shadow Shifter.
fn defensive_passive_chance(
    character: &openstory_protocol::CharacterInfo,
    archive: &NxArchive,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
) -> Option<(f64, bool)> {
    for id in [4_120_002, 4_220_002] {
        if character_can_use_skill(character.stats.job, id)
            && let Some(level) = learned_skill_level(archive, skills, id)
        {
            return Some((
                integer_property(&level, "prop").unwrap_or(0).clamp(0, 100) as f64 / 100.0,
                true,
            ));
        }
    }
    let shield_equipped = character
        .look
        .equips
        .iter()
        .any(|(slot, id)| *slot == -10 && *id / 10_000 == 109);
    if shield_equipped {
        for id in [1_120_005, 1_220_006] {
            if character_can_use_skill(character.stats.job, id)
                && let Some(level) = learned_skill_level(archive, skills, id)
            {
                // Guardian's NX values are tenths of a percent.
                return Some((
                    integer_property(&level, "prop").unwrap_or(0).clamp(0, 1000) as f64 / 1000.0,
                    false,
                ));
            }
        }
    }
    None
}

fn server_achilles_damage(
    damage: i32,
    character: &openstory_protocol::CharacterInfo,
    skill_archive: &NxArchive,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
) -> i32 {
    let retained = [1_120_004, 1_220_005, 1_320_005]
        .into_iter()
        .find_map(|id| {
            character_can_use_skill(character.stats.job, id)
                .then(|| learned_skill_level(skill_archive, skills, id))
                .flatten()
                .and_then(|level| integer_property(&level, "x"))
        })
        .unwrap_or(1000)
        .clamp(0, 1000);
    (i64::from(damage.max(0)) * retained / 1000).min(i64::from(i32::MAX)) as i32
}

const BUFFSTAT_ENERGY_CHARGE: u64 = 0x0004_0000_0000_0000;
const SKILL_ENERGY_CHARGE: i32 = 5_110_001;

fn update_energy_charge(buffs: &mut CharacterBuffs, value: i16, now: Instant) {
    let key = character_buff_key(
        openstory_protocol::BuffMaskGroup::First,
        BUFFSTAT_ENERGY_CHARGE,
    );
    // Cosmic puts the changing gauge value in the source field, not a skill ID.
    buffs.cancel_masks(BUFFSTAT_ENERGY_CHARGE, 0);
    if value > 0 {
        buffs.apply(key, value, SKILL_ENERGY_CHARGE, 0, now);
    }
}

fn energy_charge_active(buffs: &CharacterBuffs, now: Instant) -> bool {
    buffs
        .get_active(
            &character_buff_key(
                openstory_protocol::BuffMaskGroup::First,
                BUFFSTAT_ENERGY_CHARGE,
            ),
            now,
        )
        .is_some_and(|buff| buff.value >= 10_000)
}

fn energy_charge_bonuses(
    archive: &NxArchive,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
    job: u16,
    buffs: &CharacterBuffs,
    now: Instant,
) -> (i64, i64, i64) {
    if !character_can_use_skill(job, SKILL_ENERGY_CHARGE) || !energy_charge_active(buffs, now) {
        return (0, 0, 0);
    }
    let Some(level) = learned_skill_level(archive, skills, SKILL_ENERGY_CHARGE) else {
        return (0, 0, 0);
    };
    (
        integer_property(&level, "pad").unwrap_or(0),
        integer_property(&level, "acc").unwrap_or(0),
        integer_property(&level, "eva").unwrap_or(0),
    )
}

fn requires_full_energy(skill_id: i32) -> bool {
    matches!(skill_id, 5_111_002 | 5_111_004 | 5_121_002)
}

fn is_release_charged_skill(skill_id: i32) -> bool {
    matches!(skill_id, 2_121_001 | 2_221_001 | 2_321_001 | 3_221_001 | 5_101_004 | 5_201_002)
}

fn unarmed_heal_attack_stats(
    character: &openstory_protocol::CharacterInfo,
    inventory: Option<&openstory_protocol::InventorySnapshot>,
    character_archive: &NxArchive,
    skill_archive: &NxArchive,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
    buffs: &CharacterBuffs,
    forced_stats: &ForcedEquipmentStats,
) -> BasicAttackStats {
    // Heal is usable without a weapon. Preserve the character's equipped
    // INT, LUK, and magic attack when the normal weapon path is unavailable.
    let mut intelligence = i64::from(character.stats.intelligence);
    let mut luck = i64::from(character.stats.luck);
    let mut magic_attack = 0_i64;
    let equipped = inventory
        .map(|inventory| {
            inventory
                .equipped()
                .filter_map(|item| item.equip.as_ref())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    if !equipped.is_empty() {
        for item in equipped {
            intelligence += i64::from(item.stats[2]);
            luck += i64::from(item.stats[3]);
            magic_attack += i64::from(item.stats[7]);
        }
    } else {
        for (_, item_id) in &character.look.equips {
            let Some(category) = character_equip_category(*item_id) else {
                continue;
            };
            let path = format!("{category}/0{item_id}.img/info");
            if let Some(info) = character_archive.root().resolve(&path).ok().flatten() {
                intelligence += integer_property(&info, "incINT").unwrap_or(0);
                luck += integer_property(&info, "incLUK").unwrap_or(0);
                magic_attack += integer_property(&info, "incMAD").unwrap_or(0);
            }
        }
    }
    intelligence = intelligence.clamp(0, 999);
    luck = luck.clamp(0, 999);
    let blessing_magic = learned_skill_level(skill_archive, skills, 12)
        .and_then(|level| integer_property(&level, "y"))
        .unwrap_or(0);
    let magic_total = if let Some(forced_magic) = forced_stats.magic_attack {
        intelligence
            .saturating_add(i64::from(forced_magic))
            .min(2000)
    } else {
        intelligence.saturating_add(magic_attack).min(2000)
            + buffs.total_value(
                &character_buff_key(
                    openstory_protocol::BuffMaskGroup::Second,
                    0x0000_0004_0000_0000,
                ),
                Instant::now(),
            )
            + blessing_magic
    };
    let maple_warrior = buffs.total_value(
        &character_buff_key(openstory_protocol::BuffMaskGroup::Second, 0x8),
        Instant::now(),
    );
    intelligence = intelligence
        .saturating_add(intelligence.saturating_mul(maple_warrior) / 100)
        .min(999);
    luck = luck
        .saturating_add(luck.saturating_mul(maple_warrior) / 100)
        .min(999);
    BasicAttackStats {
        is_skill: true,
        weapon_type: 0,
        attack_type: openstory_protocol::AttackType::Magic,
        projectile_id: None,
        attack_class: 0,
        speed: 7,
        level: i32::from(character.stats.level),
        minimum_damage: 0.0,
        maximum_damage: 0.0,
        magic_total,
        total_intelligence: intelligence,
        total_luck: luck,
        total_weapon_attack: 0,
        magic_damage: true,
        element: None,
        skill_damage_multiplier: 1.0,
        fixed_damage: None,
        accuracy: 0,
        critical: 0.0,
        critical_minimum_multiplier: 1.0,
        critical_multiplier: 1.0,
    }
}

// Cosmic's anti-cheat cap for Heal's undead attack, before mob defense.
fn heal_undead_max_damage(intelligence: i64, luck: i64, magic: i64, heal_percent: i64) -> i32 {
    let base = ((intelligence.max(0) as f64 * 4.8 + luck.max(0) as f64 * 4.0)
        * magic.max(0) as f64
        / 1000.0)
        .round();
    (base * heal_percent.max(0) as f64 / 100.0).clamp(0.0, i32::MAX as f64) as i32
}

fn elemental_amplification(
    archive: &NxArchive,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
    job: u16,
) -> (i64, i64) {
    for id in [2_110_001, 2_210_001] {
        if character_can_use_skill(job, id)
            && let Some(level) = learned_skill_level(archive, skills, id)
        {
            return (
                integer_property(&level, "x").unwrap_or(100).max(0),
                integer_property(&level, "y").unwrap_or(100).max(0),
            );
        }
    }
    (100, 100)
}

fn effective_skill_mp_cost(skill: &SkillUiEntry, mp_percent: i64, buffs: &CharacterBuffs) -> u16 {
    if character_has_buff(buffs, openstory_protocol::BuffMaskGroup::Second, 0x200) {
        return 0;
    }
    let cost = (i64::from(skill.mp_cost).saturating_mul(mp_percent.max(0)) / 100)
        .clamp(0, i64::from(u16::MAX)) as u16;
    let concentrate = character_buff_value(buffs, openstory_protocol::BuffMaskGroup::Second, 0x2000)
        .clamp(0, 100) as u32;
    cost.saturating_sub((u32::from(cost) * concentrate / 100) as u16)
}

fn explorer_passive_accuracy_and_avoidability(
    archive: &NxArchive,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
    job: u16,
) -> (i64, i64) {
    let mut accuracy = 0_i64;
    let mut avoidability = 0_i64;
    for skill_id in [3_000_000, 4_000_000, 5_000_000] {
        if !character_can_use_skill(job, skill_id) {
            continue;
        }
        if let Some(level) = learned_skill_level(archive, skills, skill_id) {
            accuracy = accuracy.saturating_add(integer_property(&level, "x").unwrap_or(0));
            avoidability = avoidability.saturating_add(integer_property(&level, "y").unwrap_or(0));
        }
    }
    (accuracy, avoidability)
}

fn player_avoidability(
    character: &openstory_protocol::CharacterInfo,
    inventory: Option<&openstory_protocol::InventorySnapshot>,
    skill_archive: &NxArchive,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
    active_buffs: &CharacterBuffs,
    forced_stats: &ForcedEquipmentStats,
) -> i32 {
    let equipment_avoidability = inventory.map_or(0_i32, |inventory| {
        inventory
            .equipped()
            .filter_map(|item| item.equip.as_ref())
            .map(|equip| i32::from(equip.stats[11]))
            .sum()
    });
    let angel_blessing_avoidability = if character_can_use_skill(character.stats.job, 12) {
        learned_skill_level(skill_archive, skills, 12)
            .and_then(|level| integer_property(&level, "z"))
            .unwrap_or(0)
    } else {
        0
    };
    let passive_avoidability =
        explorer_passive_accuracy_and_avoidability(skill_archive, skills, character.stats.job)
            .1
            .clamp(0, i64::from(i32::MAX)) as i32;
    let (_, _, energy_avoidability) = energy_charge_bonuses(
        skill_archive,
        skills,
        character.stats.job,
        active_buffs,
        Instant::now(),
    );
    let buff_avoidability = i32::from(character_buff_value(
        active_buffs,
        openstory_protocol::BuffMaskGroup::Second,
        0x0000_0020_0000_0000,
    ));
    forced_stats.avoidability.map_or_else(
        || {
            equipment_avoidability
                .saturating_add(i32::from(character.stats.luck) / 2)
                .saturating_add(i32::from(character.stats.dexterity) / 4)
                .saturating_add(angel_blessing_avoidability.clamp(0, i32::MAX as i64) as i32)
                .saturating_add(passive_avoidability)
                .saturating_add(energy_avoidability.clamp(0, i64::from(i32::MAX)) as i32)
                .saturating_add(buff_avoidability)
        },
        i32::from,
    )
}

fn combat_hit_chance(
    accuracy: i32,
    attacker_level: i32,
    target_level: i32,
    avoidability: f64,
) -> f64 {
    let level_delta = target_level.saturating_sub(attacker_level).max(0) as f32;
    f64::from(
        (accuracy as f32
            / ((1.84_f32 + 0.07_f32 * level_delta) * avoidability.max(0.0) as f32 + 1.0))
            .clamp(0.01, 1.0),
    )
}

fn element_index(element: u8) -> Option<usize> {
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

fn parse_mob_elemental_resistances(value: &str) -> [u8; 6] {
    let mut result = [0; 6];
    for pair in value.as_bytes().chunks_exact(2) {
        if let (Some(index), b'1'..=b'4') = (element_index(pair[0]), pair[1]) {
            result[index] = pair[1] - b'0';
        }
    }
    result
}

fn elemental_effectiveness(element: Option<u8>, resistances: [u8; 6]) -> f64 {
    let Some(index) = element.and_then(element_index) else {
        return 1.0;
    };
    match resistances[index] {
        1 => 0.0,
        2 => 0.5,
        3 => 1.5,
        _ => 1.0,
    }
}

fn base_character_accuracy(job: u16, dexterity: i64, luck: i64) -> i32 {
    let ranged_class = matches!(job, 300..=322 | 400..=422 | 1300..=1311 | 1400..=1411);
    let (dex_factor, luck_factor) = if ranged_class { (0.6, 0.3) } else { (0.8, 0.5) };
    (dexterity as f64 * dex_factor + luck as f64 * luck_factor) as i32
}

fn player_physical_hit_chance(
    accuracy: i32,
    attacker_level: i32,
    target_level: i32,
    avoid: f64,
) -> f64 {
    if avoid <= 0.0 {
        return if accuracy > 0 { 1.0 } else { 0.0 };
    }
    let difference = target_level.saturating_sub(attacker_level).max(0) as f64;
    (f64::from(accuracy.max(0)) / ((1.84 + 0.07 * difference) * avoid) - 1.0).clamp(0.0, 1.0)
}

// The v83 magic-hit approximation uses INT and LUK rather than weapon accuracy.
fn magic_hit_chance(
    intelligence: i64,
    luck: i64,
    attacker_level: i32,
    target_level: i32,
    avoid: f64,
) -> f64 {
    let accuracy = intelligence.max(0) / 10 + luck.max(0) / 10;
    let level_difference = target_level.saturating_sub(attacker_level).max(0) as f64;
    let required = (avoid.max(0.0) + 1.0) * (1.0 + 0.0415 * level_difference);
    let ratio = accuracy as f64 / required;
    if ratio >= 1.0 {
        return 1.0;
    }
    (-2.5795 * ratio * ratio + 5.2343 * ratio - 1.6749).clamp(0.0, 1.0)
}

// v83's skill descriptions map mastery 1 to 15% and 10 to 60%.
fn v83_skill_mastery(level_value: i64) -> f64 {
    0.1 + level_value.clamp(0, 18) as f64 * 0.05
}

fn weapon_mastery_skills(weapon_type: i32) -> &'static [i32] {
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

fn shadow_partner_damage_percent(
    archive: &NxArchive,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
    skill_id: i32,
    is_skill_attack: bool,
) -> Option<i64> {
    let level = learned_skill_level(archive, skills, skill_id)?;
    integer_property(&level, if is_skill_attack { "y" } else { "x" })
        .map(|percent| percent.clamp(0, 100))
}

fn weapon_expert_bonus(
    skill_archive: &NxArchive,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
    job: u16,
    weapon_type: i32,
) -> Option<(f64, i64)> {
    let skill_id = match weapon_type {
        145 => 3_120_005,
        146 => 3_220_004,
        _ => return None,
    };
    if !character_can_use_skill(job, skill_id) {
        return None;
    }
    let level = learned_skill_level(skill_archive, skills, skill_id)?;
    Some((
        v83_skill_mastery(integer_property(&level, "mastery")?),
        integer_property(&level, "x").unwrap_or(0).max(0),
    ))
}

fn beholder_mastery_bonus(
    skill_archive: &NxArchive,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
    job: u16,
    active_buffs: &CharacterBuffs,
    now: Instant,
) -> f64 {
    const BEHOLDER: i32 = 1_321_007;
    if !character_can_use_skill(job, BEHOLDER)
        || !active_buffs
            .values()
            .any(|buff| buff.skill_id == BEHOLDER && buff.is_active_at(now))
    {
        return 0.0;
    }
    learned_skill_level(skill_archive, skills, BEHOLDER)
        .and_then(|level| integer_property(&level, "mastery"))
        .map_or(0.0, |mastery| mastery.max(0) as f64 * 0.05)
}

fn add_mastery_bonus(mastery: f64, bonus: f64) -> f64 {
    (mastery + bonus).clamp(0.0, 1.0)
}

fn bow_expert_minimum_critical_bonus(
    skill_archive: &NxArchive,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
    job: u16,
) -> f64 {
    const BOW_EXPERT: i32 = 3_120_005;
    if !character_can_use_skill(job, BOW_EXPERT) {
        return 0.0;
    }
    let Some(level) = learned_skill_level(skill_archive, skills, BOW_EXPERT) else {
        return 0.0;
    };
    // The v83 NX skill levels do not include this field, but Bow Expert's
    // documented +15% minimum critical damage scales with its 30 levels.
    integer_property(&level, "criticaldamageMin")
        .map(|value| value.max(0) as f64 / 100.0)
        .unwrap_or_else(|| {
            skills
                .get(&BOW_EXPERT)
                .map_or(0.0, |skill| (f64::from(skill.level) / 30.0).clamp(0.0, 1.0) * 0.15)
        })
}

fn basic_attack_stats(
    character: &openstory_protocol::CharacterInfo,
    inventory: Option<&openstory_protocol::InventorySnapshot>,
    archive: &NxArchive,
    item_archive: &NxArchive,
    skill_archive: &NxArchive,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
    active_buffs: &CharacterBuffs,
    forced_stats: &ForcedEquipmentStats,
) -> Result<Option<BasicAttackStats>, String> {
    basic_attack_stats_inner(character, inventory, archive, item_archive, skill_archive, skills, active_buffs, forced_stats, false)
}

fn basic_attack_stats_inner(
    character: &openstory_protocol::CharacterInfo,
    inventory: Option<&openstory_protocol::InventorySnapshot>,
    archive: &NxArchive,
    item_archive: &NxArchive,
    skill_archive: &NxArchive,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
    active_buffs: &CharacterBuffs,
    forced_stats: &ForcedEquipmentStats,
    summon_without_weapon: bool,
) -> Result<Option<BasicAttackStats>, String> {
    let weapon_id = equipped_weapon_id(&character.look);
    if weapon_id.is_none() && !summon_without_weapon {
        return Ok(None);
    }
    // Cosmic calculates an unarmed summon's damage as if using a one-handed sword.
    let weapon_type = weapon_id.map_or(130, |id| id / 10_000);
    let weapon_info = if let Some(weapon_id) = weapon_id {
        let weapon_path = format!("Weapon/0{weapon_id}.img");
        let weapon_image = archive.root().resolve(&weapon_path)
            .map_err(|error| error.to_string())?
            .ok_or_else(|| format!("weapon node {weapon_path:?} was not found"))?;
        Some(weapon_image.child("info")
            .map_err(|error| error.to_string())?
            .ok_or_else(|| format!("weapon {weapon_id} has no info node"))?)
    } else { None };
    let attack_class = weapon_info.as_ref().and_then(|info| integer_property(info, "attack"))
        .and_then(|value| u8::try_from(value).ok())
        .filter(|value| *value != 0)
        .unwrap_or_else(|| fallback_weapon_attack_class(weapon_type));
    let weapon_attack_speed = weapon_info.as_ref().and_then(|info| integer_property(info, "attackSpeed"))
        .and_then(|value| i8::try_from(value).ok())
        .filter(|value| *value != 0)
        .unwrap_or(6);
    let attack_speed =
        attack_speed_with_booster(weapon_attack_speed, active_buffs, false, Instant::now());
    let projectile_prefix = weapon_projectile_prefix(weapon_type);
    let projectile = inventory.and_then(|inventory| {
        let prefix = projectile_prefix?;
        inventory
            .items
            .iter()
            .filter(|item| {
                item.inventory_type == openstory_protocol::InventoryType::Use
                    && item.count > 0
                    && item.item_id / 1_000 == prefix
            })
            .min_by_key(|item| item.slot)
    });
    let attack_type = if projectile.is_some() {
        openstory_protocol::AttackType::Ranged
    } else {
        openstory_protocol::AttackType::Close
    };

    let mut strength = i64::from(character.stats.strength);
    let mut dexterity = i64::from(character.stats.dexterity);
    let mut intelligence = i64::from(character.stats.intelligence);
    let mut luck = i64::from(character.stats.luck);
    let mut weapon_attack = 0_i64;
    let mut magic_attack = 0_i64;
    let mut accuracy_bonus = 0_i64;
    let mut maximum_hp = i64::from(character.stats.max_hp);
    let equipped_stats = inventory.and_then(|inventory| {
        let mut totals = [0_i64; 15];
        let mut found = false;
        for item in inventory.equipped() {
            let Some(equip) = item.equip.as_ref() else {
                continue;
            };
            found = true;
            for (total, value) in totals.iter_mut().zip(equip.stats) {
                *total = total.saturating_add(i64::from(value));
            }
        }
        found.then_some(totals)
    });
    if let Some(equipped_stats) = equipped_stats {
        // Upstream totals equipped-item stats from the inventory records. Those
        // values include scrolls and upgrades, while NX `info` only describes
        // the base item.
        strength = strength.saturating_add(equipped_stats[0]).min(999);
        dexterity = dexterity.saturating_add(equipped_stats[1]).min(999);
        intelligence = intelligence.saturating_add(equipped_stats[2]).min(999);
        luck = luck.saturating_add(equipped_stats[3]).min(999);
        maximum_hp = maximum_hp.saturating_add(equipped_stats[4]).min(500_000);
        weapon_attack = equipped_stats[6].min(999);
        magic_attack = equipped_stats[7].min(2_000);
        accuracy_bonus = equipped_stats[10];
    } else {
        let mut item_ids = character
            .look
            .equips
            .iter()
            .map(|(_, item_id)| *item_id)
            .collect::<HashSet<_>>();
        if let Some(weapon_id) = weapon_id {
            item_ids.insert(weapon_id);
        }
        for item_id in item_ids {
            let Some(category) = character_equip_category(item_id) else {
                continue;
            };
            let info_path = format!("{category}/0{item_id}.img/info");
            let Some(info) = archive
                .root()
                .resolve(&info_path)
                .map_err(|error| error.to_string())?
            else {
                continue;
            };
            strength = strength.saturating_add(integer_property(&info, "incSTR").unwrap_or(0));
            dexterity = dexterity.saturating_add(integer_property(&info, "incDEX").unwrap_or(0));
            intelligence =
                intelligence.saturating_add(integer_property(&info, "incINT").unwrap_or(0));
            luck = luck.saturating_add(integer_property(&info, "incLUK").unwrap_or(0));
            weapon_attack =
                weapon_attack.saturating_add(integer_property(&info, "incPAD").unwrap_or(0));
            magic_attack =
                magic_attack.saturating_add(integer_property(&info, "incMAD").unwrap_or(0));
            accuracy_bonus =
                accuracy_bonus.saturating_add(integer_property(&info, "incACC").unwrap_or(0));
            maximum_hp = maximum_hp.saturating_add(integer_property(&info, "incMHP").unwrap_or(0));
        }
        strength = strength.min(999);
        dexterity = dexterity.min(999);
        intelligence = intelligence.min(999);
        luck = luck.min(999);
        maximum_hp = maximum_hp.min(500_000);
        weapon_attack = weapon_attack.min(999);
        magic_attack = magic_attack.min(2_000);
    }
    // Cosmic caps the pre-buff total (base INT + equipment INT/MATK) at
    // 2,000. Maple Warrior changes total INT but intentionally does not
    // change this magic subtotal.
    let magic_base_intelligence = intelligence;
    let mut magic_total = magic_base_intelligence
        .saturating_add(magic_attack)
        .min(2000);
    if let Some(projectile) = projectile {
        let projectile_prefix = projectile.item_id / 10_000;
        let projectile_node = format!("0{}", projectile.item_id);
        let projectile_info_path =
            format!("Consume/0{projectile_prefix}.img/{projectile_node}/info");
        if let Some(info) = item_archive
            .root()
            .resolve(&projectile_info_path)
            .map_err(|error| error.to_string())?
        {
            weapon_attack =
                weapon_attack.saturating_add(integer_property(&info, "incPAD").unwrap_or(0));
        }
    }
    weapon_attack = weapon_attack.min(999);

    let now = Instant::now();
    let buff_value = |group, flag| active_buffs.total_value(&character_buff_key(group, flag), now);
    // CharStats adds accuracy derived from the unmodified DEX/LUK totals before
    // applying percentage buffs such as Maple Warrior.
    let accuracy_dexterity = dexterity;
    let accuracy_luck = luck;
    let maple_warrior = buff_value(openstory_protocol::BuffMaskGroup::Second, 0x8);
    if maple_warrior != 0 {
        let apply_percent = |value: i64| {
            value
                .saturating_add(value.saturating_mul(maple_warrior) / 100)
                .min(999)
        };
        strength = apply_percent(strength);
        dexterity = apply_percent(dexterity);
        intelligence = apply_percent(intelligence);
        luck = apply_percent(luck);
    }
    weapon_attack = weapon_attack
        .saturating_add(buff_value(
            openstory_protocol::BuffMaskGroup::Second,
            0x0000_0001_0000_0000,
        ))
        .min(999);
    let magic_attack_buff = buff_value(
        openstory_protocol::BuffMaskGroup::Second,
        0x0000_0004_0000_0000,
    );
    magic_total = magic_total.saturating_add(magic_attack_buff);

    let (primary, secondary) = physical_attack_attributes(
        if weapon_id.is_none() { 0 } else { character.stats.job },
        weapon_type, strength, dexterity, luck,
    );
    let multiplier = weapon_damage_multiplier(weapon_type);
    let mut mastery = v83_skill_mastery(0);
    for &skill_id in weapon_mastery_skills(weapon_type) {
        if character_can_use_skill(character.stats.job, skill_id)
            && let Some(level) = learned_skill_level(skill_archive, skills, skill_id)
        {
            mastery = v83_skill_mastery(integer_property(&level, "mastery").unwrap_or(0));
            accuracy_bonus =
                accuracy_bonus.saturating_add(integer_property(&level, "x").unwrap_or(0));
            break;
        }
    }

    if let Some((expert_mastery, expert_attack)) =
        weapon_expert_bonus(skill_archive, skills, character.stats.job, weapon_type)
    {
        mastery = expert_mastery;
        weapon_attack = weapon_attack.saturating_add(expert_attack).min(999);
    }
    mastery = add_mastery_bonus(
        mastery,
        beholder_mastery_bonus(
            skill_archive,
            skills,
            character.stats.job,
            active_buffs,
            now,
        ),
    );

    let (energy_attack, energy_accuracy, _) = energy_charge_bonuses(
        skill_archive,
        skills,
        character.stats.job,
        active_buffs,
        now,
    );
    weapon_attack = weapon_attack.saturating_add(energy_attack).min(999);
    accuracy_bonus = accuracy_bonus.saturating_add(energy_accuracy);

    // Angel's Blessing contributes weapon/magic attack and accuracy.
    if let Some(level) = learned_skill_level(skill_archive, skills, 12) {
        weapon_attack = weapon_attack
            .saturating_add(integer_property(&level, "x").unwrap_or(0))
            .min(999);
        let blessing_magic = integer_property(&level, "y").unwrap_or(0);
        magic_total = magic_total.saturating_add(blessing_magic);
        accuracy_bonus = accuracy_bonus.saturating_add(integer_property(&level, "z").unwrap_or(0));
    }
    accuracy_bonus = accuracy_bonus.saturating_add(
        explorer_passive_accuracy_and_avoidability(skill_archive, skills, character.stats.job).0,
    );
    accuracy_bonus = accuracy_bonus.saturating_add(buff_value(
        openstory_protocol::BuffMaskGroup::Second,
        0x0000_0010_0000_0000,
    ));
    accuracy_bonus = accuracy_bonus.min(999);
    if let Some(value) = forced_stats.weapon_attack {
        weapon_attack = i64::from(value);
    }
    if weapon_id.is_none() {
        weapon_attack = weapon_attack.max(14);
    }
    if let Some(value) = forced_stats.magic_attack {
        magic_total = magic_base_intelligence
            .saturating_add(i64::from(value))
            .min(2000);
    }

    // Berserk's damage bonus is active only below its per-level HP threshold.
    let damage_percent = character_can_use_skill(character.stats.job, 1_320_006)
        .then(|| learned_skill_level(skill_archive, skills, 1_320_006))
        .flatten()
        .filter(|level| {
            let threshold = integer_property(level, "x").unwrap_or(0).max(0);
            i64::from(character.stats.hp) * 100 <= maximum_hp.saturating_mul(threshold)
        })
        .map_or(0.0, |level| {
            integer_property(&level, "damage").unwrap_or(0) as f64 / 100.0
        });
    let primary = (primary as f32 * multiplier as f32) as i64;
    let damage_factor = weapon_attack as f32 / 100.0 * (1.0 + damage_percent as f32);
    let minimum_damage = (((primary as f32 * 0.9 * mastery as f32) + secondary as f32)
        * damage_factor) as i32 as f64;
    let maximum_damage = ((primary as f32 + secondary as f32) * damage_factor) as i32 as f64;
    let accuracy = forced_stats.accuracy.map_or_else(
        || {
            let accuracy =
                base_character_accuracy(character.stats.job, accuracy_dexterity, accuracy_luck)
                    .saturating_add(i32::try_from(accuracy_bonus).unwrap_or(0));
            accuracy
        },
        i32::from,
    );
    let (mut critical, mut critical_multiplier) =
        physical_critical_stats(skill_archive, skills, weapon_type);
    let sharp_eyes = active_buffs
        .get_active(
            &character_buff_key(openstory_protocol::BuffMaskGroup::Second, 0x20),
            now,
        )
        .map(|buff| buff.value);
    apply_sharp_eyes(&mut critical, &mut critical_multiplier, sharp_eyes);
    let critical_minimum_multiplier = critical_multiplier
        + bow_expert_minimum_critical_bonus(skill_archive, skills, character.stats.job);

    Ok(Some(BasicAttackStats {
        is_skill: false,
        weapon_type,
        attack_type,
        projectile_id: projectile.map(|projectile| projectile.item_id),
        attack_class,
        speed: attack_speed,
        level: i32::from(character.stats.level),
        minimum_damage,
        maximum_damage,
        magic_total,
        total_intelligence: intelligence,
        total_luck: luck,
        total_weapon_attack: weapon_attack,
        magic_damage: false,
        element: None,
        skill_damage_multiplier: 1.0,
        fixed_damage: None,
        accuracy,
        critical,
        critical_minimum_multiplier,
        critical_multiplier,
    }))
}

fn physical_attack_attributes(
    job: u16,
    weapon_type: i32,
    strength: i64,
    dexterity: i64,
    luck: i64,
) -> (i64, i64) {
    match job / 100 {
        3 => (dexterity, strength),
        4 => (luck, dexterity),
        5 if weapon_type == 149 => (dexterity, strength),
        _ => (strength, dexterity),
    }
}

fn physical_critical_stats(
    skill_archive: &NxArchive,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
    weapon_type: i32,
) -> (f64, f64) {
    let passive_ids: &[i32] = match weapon_type {
        147 => &[4_100_001, 14_100_001],
        145 | 146 => &[3_000_001],
        _ => &[],
    };
    passive_ids
        .iter()
        .filter_map(|skill_id| learned_skill_level(skill_archive, skills, *skill_id))
        .map(|level| {
            (
                integer_property(&level, "prop").unwrap_or(0).clamp(0, 100) as f64 / 100.0,
                integer_property(&level, "damage").unwrap_or(100).max(100) as f64 / 100.0,
            )
        })
        .max_by(|left, right| left.0.total_cmp(&right.0))
        .unwrap_or((0.0, 1.0))
}

fn apply_sharp_eyes(chance: &mut f64, multiplier: &mut f64, value: Option<i16>) {
    if let Some(value) = value {
        let encoded = value as u16;
        let added_chance = f64::from(encoded >> 8) / 100.0;
        let damage_percent = i32::from(encoded & 0xff);
        *chance = (*chance + added_chance).clamp(0.0, 1.0);
        *multiplier += f64::from((damage_percent - 100).max(0)) / 100.0;
    }
}

fn stun_mastery_stats(
    skill_archive: &NxArchive,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
    job: u16,
) -> Option<(f64, f64)> {
    const STUN_MASTERY: i32 = 5_110_000;
    if !character_can_use_skill(job, STUN_MASTERY) {
        return None;
    }
    let level = learned_skill_level(skill_archive, skills, STUN_MASTERY)?;
    Some((
        integer_property(&level, "prop").unwrap_or(0).clamp(0, 100) as f64 / 100.0,
        integer_property(&level, "damage").unwrap_or(100).max(100) as f64 / 100.0,
    ))
}

fn apply_stun_mastery(attack: &mut BasicAttackStats, stunned: bool, mastery: Option<(f64, f64)>) {
    if stunned && let Some((chance, multiplier)) = mastery {
        attack.critical = (attack.critical + chance).clamp(0.0, 1.0);
        let bonus = (multiplier - 1.0).max(0.0);
        attack.critical_minimum_multiplier += bonus;
        attack.critical_multiplier += bonus;
    }
}

struct StatusDetailCombatValues {
    attack_range: Option<(i32, i32)>,
    magic: i32,
    accuracy: i32,
    speed: i32,
    jump: i32,
}

fn status_detail_combat_values(
    character: &openstory_protocol::CharacterInfo,
    inventory: Option<&openstory_protocol::InventorySnapshot>,
    character_archive: &NxArchive,
    item_archive: &NxArchive,
    skill_archive: &NxArchive,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
    active_buffs: &CharacterBuffs,
    forced_stats: &ForcedEquipmentStats,
) -> StatusDetailCombatValues {
    let attack = basic_attack_stats(
        character,
        inventory,
        character_archive,
        item_archive,
        skill_archive,
        skills,
        active_buffs,
        forced_stats,
    )
    .ok()
    .flatten();
    let clamp = |value: f64| value.round().clamp(i32::MIN as f64, i32::MAX as f64) as i32;
    let gear_accuracy = inventory.map_or(0_i32, |inventory| {
        inventory
            .equipped()
            .filter_map(|item| item.equip.as_ref())
            .map(|equip| i32::from(equip.stats[10]))
            .sum()
    });
    let gear_magic = inventory.map_or(0_i32, |inventory| {
        inventory
            .equipped()
            .filter_map(|item| item.equip.as_ref())
            .map(|equip| i32::from(equip.stats[7]))
            .sum()
    });
    let accuracy = attack.map_or_else(
        || {
            forced_stats.accuracy.map_or_else(
                || {
                    ((f64::from(character.stats.dexterity) * 0.8
                        + f64::from(character.stats.luck) * 0.5) as i32)
                        .saturating_add(gear_accuracy)
                },
                i32::from,
            )
        },
        |attack| attack.accuracy,
    );
    let (_, jump_force, speed_multiplier) = player_movement_forces(
        character,
        character_archive,
        skill_archive,
        skills,
        active_buffs,
        forced_stats,
        false,
    );
    StatusDetailCombatValues {
        attack_range: attack
            .map(|attack| (clamp(attack.minimum_damage), clamp(attack.maximum_damage))),
        magic: attack.map_or_else(
            || {
                i32::from(character.stats.intelligence)
                    .saturating_add(forced_stats.magic_attack.map_or(gear_magic, i32::from))
            },
            |attack| {
                attack
                    .magic_total
                    .clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
            },
        ),
        accuracy,
        speed: clamp(speed_multiplier * 100.0),
        jump: clamp((jump_force - 1.0) * 100.0 / 3.5),
    }
}

// v83 spell power and spell mastery come from the cast skill's level data.
fn v83_spell_damage_range(magic: i64, intelligence: i64, power: i64, mastery: i64) -> (f64, f64) {
    let magic = magic.max(0) as f64;
    let intelligence = intelligence.max(0) as f64;
    let power = power.max(0) as f64;
    let mastery = v83_skill_mastery(mastery);
    let quadratic = magic * magic / 1000.0;
    let minimum = ((quadratic + magic * mastery * 0.9) / 30.0 + intelligence / 200.0) * power;
    let maximum = ((quadratic + magic) / 30.0 + intelligence / 200.0) * power;
    (minimum, maximum)
}

fn apply_special_skill_damage_range(attack: &mut BasicAttackStats, skill_id: i32) {
    if attack.attack_type == openstory_protocol::AttackType::Ranged
        && matches!(skill_id, 4_001_344 | 4_121_007 | 14_001_004)
    {
        // Lucky Seven and Triple Throw use LUK only, independent of claw mastery.
        let base =
            attack.total_luck.max(0) as f64 * attack.total_weapon_attack.max(0) as f64 / 100.0;
        attack.minimum_damage = base * 2.5;
        attack.maximum_damage = base * 5.0;
    }
}

fn is_taunt_skill(skill_id: i32) -> bool {
    matches!(skill_id, 4_121_003 | 4_221_003)
}

fn is_status_projectile_skill(skill_id: i32) -> bool {
    is_taunt_skill(skill_id) || skill_id == 5_221_009
}

fn shadow_web_packet_damage(skill_id: i32, status_only: bool, mob: MobTraits, damage: i32) -> i32 {
    if status_only
        && (matches!(skill_id, 4_111_003 | 14_111_001) || is_status_projectile_skill(skill_id))
        && !mob.invincible
        && !mob.only_normal_attack
    {
        1
    } else {
        damage
    }
}

fn basic_attack_damage(
    scene: &mut MapSceneRuntime,
    attack: BasicAttackStats,
    mob: MobTraits,
) -> (i32, bool) {
    if mob.invincible || (mob.only_normal_attack && attack.is_skill) {
        return (0, false);
    }
    if attack.fixed_damage == Some(0) {
        return (0, false);
    }
    if (attack.magic_damage && mob.magic_immune) || (!attack.magic_damage && mob.weapon_immune) {
        return (1, false);
    }
    if let Some(damage) = mob.fixed_damage {
        return (damage, false);
    }
    if let Some(damage) = attack.fixed_damage {
        if attack.is_skill && attack.skill_damage_multiplier > 1.0 {
            let critical = attack.attack_type != openstory_protocol::AttackType::Magic
                && scene.next_attack_random() < attack.critical;
            let damage = if critical {
                f64::from(damage) * attack.skill_damage_multiplier
            } else {
                f64::from(damage)
            };
            return (damage.clamp(1.0, 99_999.0) as i32, critical);
        }
        return (damage.clamp(1, 99_999), false);
    }
    let element_multiplier = elemental_effectiveness(attack.element, mob.elemental_resistances);
    if element_multiplier == 0.0 {
        return (1, false);
    }
    let minimum_damage = attack.minimum_damage * element_multiplier;
    let maximum_damage = attack.maximum_damage * element_multiplier;
    let level_delta = (mob.level - attack.level).max(0) as f64;
    let (min_damage, max_damage) = if attack.magic_damage {
        (
            (minimum_damage - (1.0 + 0.01 * level_delta) * mob.magic_defense * 0.6).max(1.0),
            (maximum_damage - (1.0 + 0.01 * level_delta) * mob.magic_defense * 0.5).max(1.0),
        )
    } else {
        (
            (minimum_damage * (1.0 - 0.01 * level_delta) - mob.physical_defense * 0.6).max(1.0),
            (maximum_damage * (1.0 - 0.01 * level_delta) - mob.physical_defense * 0.5).max(1.0),
        )
    };
    let hit_chance = if attack.magic_damage {
        magic_hit_chance(
            attack.total_intelligence,
            attack.total_luck,
            attack.level,
            mob.level,
            mob.avoid,
        )
    } else {
        player_physical_hit_chance(attack.accuracy, attack.level, mob.level, mob.avoid)
    };
    if scene.next_attack_random() >= hit_chance {
        return (0, false);
    }
    let damage_roll = scene.next_attack_random();
    let mut damage = (min_damage + (max_damage - min_damage) * damage_roll)
        * attack.skill_damage_multiplier;
    // Magic attacks cannot critically hit. Keep consuming the roll so the
    // damage sequence for following hits stays deterministic.
    let critical_roll = scene.next_attack_random();
    let critical = attack.attack_type != openstory_protocol::AttackType::Magic
        && !attack.magic_damage
        && critical_roll < attack.critical;
    if critical {
        let minimum_critical_damage =
            min_damage * attack.skill_damage_multiplier * attack.critical_minimum_multiplier;
        let maximum_critical_damage =
            max_damage * attack.skill_damage_multiplier * attack.critical_multiplier;
        damage = minimum_critical_damage
            + (maximum_critical_damage - minimum_critical_damage) * damage_roll;
    }
    (damage.clamp(1.0, 99_999.0) as i32, critical)
}

fn character_weapon_attack_stances(
    archive: &NxArchive,
    look: &openstory_protocol::CharacterLook,
) -> Result<&'static [(u8, &'static str)], String> {
    const ONE_HANDED: &[(u8, &str)] = &[
        (15, "stabO1"),
        (16, "stabO2"),
        (17, "stabOF"),
        (23, "swingO1"),
        (24, "swingO2"),
        (25, "swingO3"),
        (26, "swingOF"),
    ];
    const SPEAR_POLEARM: &[(u8, &str)] = &[
        (18, "stabT1"),
        (20, "stabTF"),
        (27, "swingP1"),
        (28, "swingP2"),
        (29, "swingPF"),
    ];
    const BOW: &[(u8, &str)] = &[
        (11, "shoot1"),
        (13, "shootF"),
        (30, "swingT1"),
        (32, "swingT3"),
    ];
    const CROSSBOW: &[(u8, &str)] = &[
        (12, "shoot2"),
        (13, "shootF"),
        (18, "stabT1"),
        (30, "swingT1"),
    ];
    const TWO_HANDED: &[(u8, &str)] = &[
        (15, "stabO1"),
        (16, "stabO2"),
        (17, "stabOF"),
        (30, "swingT1"),
        (31, "swingT2"),
        (32, "swingT3"),
        (33, "swingTF"),
    ];
    const MAGIC: &[(u8, &str)] = &[(23, "swingO1"), (24, "swingO2"), (26, "swingOF")];
    const CLAW: &[(u8, &str)] = &[(23, "swingO1"), (24, "swingO2"), (26, "swingOF")];
    const GUN: &[(u8, &str)] = &[(10, "shot"), (19, "stabT2"), (27, "swingP1")];

    let Some(weapon_id) = character_weapon_id(look) else {
        return Ok(&[]);
    };
    let info_path = format!("Weapon/0{weapon_id}.img/info");
    let attack_type = archive
        .root()
        .resolve(&info_path)
        .map_err(|error| error.to_string())?
        .and_then(|info| integer_property(&info, "attack"))
        .and_then(|value| u8::try_from(value).ok())
        .filter(|value| *value != 0)
        .unwrap_or_else(|| match weapon_id / 10_000 {
            130..=133 => 1,
            143..=144 => 2,
            145 => 3,
            146 => 4,
            140..=142 => 5,
            137..=138 => 6,
            147..=148 => 7,
            149 => 9,
            _ => 0,
        });
    Ok(match attack_type {
        1 => ONE_HANDED,
        2 => SPEAR_POLEARM,
        3 => BOW,
        4 => CROSSBOW,
        5 => TWO_HANDED,
        6 => MAGIC,
        7 => CLAW,
        9 => GUN,
        _ => &[],
    })
}

fn is_two_handed_weapon(item_id: i32) -> bool {
    matches!(item_id / 10_000, 138 | 140..=144 | 146)
}

fn final_attack_can_follow(final_id: i32, skill_id: i32, target_count: usize, has_area_range: bool) -> bool {
    if matches!(final_id, 1_100_002 | 1_100_003 | 1_200_002 | 1_200_003 | 1_300_002 | 1_300_003 | 11_101_002) {
        return matches!(skill_id, 1_001_004 | 1_001_005);
    }
    if final_id == 3_100_001 {
        return matches!(skill_id, 3_001_004 | 3_001_005 | 3_101_005);
    }
    if final_id == 3_200_001 {
        return matches!(skill_id, 3_001_004 | 3_001_005);
    }
    skill_id != 1_111_008 && !is_final_attack_skill(skill_id) && !(target_count > 1 && has_area_range)
}

// Final Attack follows a qualifying damaging skill with the matching weapon.
fn final_attack_skill_candidates(weapon_type: i32) -> &'static [i32] {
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

fn is_final_attack_skill(skill_id: i32) -> bool {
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
