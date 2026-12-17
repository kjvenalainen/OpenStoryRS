fn teleport_cast_blocked(skill_id: i32, scene: Option<&MapSceneRuntime>) -> bool {
    is_teleport_skill(skill_id) && scene.is_some_and(|scene| scene.teleport_cooldown > 0)
}

fn chakra_hp_allows_cast(current_hp: u16, maximum_hp: u16) -> bool {
    maximum_hp > 0 && u32::from(current_hp) * 2 < u32::from(maximum_hp)
}

fn chakra_interrupted_damage(damage: i32, level: u8) -> i32 {
    // v83 String.nx describes these percentages separately from the level's
    // x/y recovery parameters. Preserve misses and avoid integer overflow.
    const PERCENT: [i64; 30] = [
        200, 196, 192, 188, 184, 180, 176, 172, 168, 164, 160, 157, 154, 151, 148, 145,
        142, 139, 136, 133, 130, 128, 126, 124, 122, 120, 118, 116, 114, 112,
    ];
    if damage <= 0 {
        return damage;
    }
    let percent = PERCENT[usize::from(level.clamp(1, 30) - 1)];
    (i64::from(damage) * percent / 100).min(i64::from(i32::MAX)) as i32
}

fn interrupt_chakra_for_damage(
    input: &mut GameplayInput,
    scene: &mut MapSceneRuntime,
    damage: i32,
    apply_penalty: bool,
) -> i32 {
    if damage <= 0 {
        return damage;
    }
    let Some(chakra) = input.chakra.take() else {
        return damage;
    };
    scene.cancel_charged_skill_effect(None, SKILL_CHAKRA);
    scene.attack_stance = None;
    if apply_penalty {
        chakra_interrupted_damage(damage, chakra.level)
    } else {
        damage
    }
}

fn demon_weakness_duration(archive: &NxArchive, skill_id: i32, level: u8) -> Option<Duration> {
    if !matches!(skill_id, 2_121_003 | 2_221_003) || level == 0 {
        return None;
    }
    let path = format!(
        "{:03}.img/skill/{skill_id:07}/level/{level}",
        skill_id / 10_000
    );
    let stats = archive.root().resolve(&path).ok().flatten()?;
    let seconds = u64::try_from(integer_property(&stats, "time")?).ok()?;
    // Cosmic converts the NX seconds to milliseconds in StatEffect and then
    // passes that value through SECONDS.toMillis for this particular effect.
    Some(Duration::from_secs(seconds.saturating_mul(1000)))
}

// Combo and weapon charges modify ordinary attacks as well as skill attacks.
// Resolve their values from the learned NX level, rather than the buff value:
// the latter is an orb count for Combo and an unrelated charge parameter.
fn warrior_attack_bonuses(
    archive: &NxArchive,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
    buffs: &CharacterBuffs,
    now: Instant,
) -> (f64, Option<u8>) {
    let combo = buffs.get_active(
        &character_buff_key(openstory_protocol::BuffMaskGroup::Second, BUFFSTAT_COMBO),
        now,
    );
    let combo_multiplier = combo
        .filter(|buff| matches!(buff.skill_id, SKILL_CRUSADER_COMBO | 11_111_001) && buff.value > 1)
        .and_then(|buff| {
            let orbs = i32::from(buff.value).saturating_sub(1).clamp(1, 10);
            let advanced_id = if buff.skill_id == 11_111_001 {
                11_110_005
            } else {
                1_120_003
            };
            let selected = combo_skill_for_orbs(buff.skill_id, advanced_id, orbs, skills);
            let level = learned_skill_level(archive, skills, selected)?;
            let base = integer_property(&level, "damage")?.max(100) as f64 / 100.0;
            let skill_level = skills
                .get(&selected)
                .map_or(0, |entry| i32::from(entry.level).max(0));
            let extra = if orbs <= 5 {
                ((orbs - 1) * skill_level / 6) as f64 / 100.0
            } else {
                0.20 + f64::from(orbs - 5) * 0.04
            };
            Some(base + extra)
        })
        .unwrap_or(1.0);
    let charge = buffs.get_active(
        &character_buff_key(openstory_protocol::BuffMaskGroup::Second, STATUS_WK_CHARGE),
        now,
    );
    let (charge_multiplier, element) = charge
        .and_then(|buff| {
            let element = weapon_charge_element(buff.skill_id)?;
            let multiplier = learned_skill_level(archive, skills, buff.skill_id)
                .and_then(|level| integer_property(&level, "damage"))
                .map_or(1.0, |damage| damage.max(0) as f64 / 100.0);
            Some((multiplier, Some(element)))
        })
        .unwrap_or((1.0, None));
    (combo_multiplier * charge_multiplier, element)
}

fn combo_skill_for_orbs(
    combo_skill_id: i32,
    advanced_skill_id: i32,
    orbs: i32,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
) -> i32 {
    if orbs > 5
        && skills
            .get(&advanced_skill_id)
            .is_some_and(|entry| entry.level > 0)
    {
        advanced_skill_id
    } else {
        combo_skill_id
    }
}

fn weapon_charge_element(skill_id: i32) -> Option<u8> {
    match skill_id {
        1_211_003 | 1_211_004 => Some(b'F'),
        1_211_005 | 1_211_006 => Some(b'I'),
        1_211_007 | 1_211_008 | 15_101_006 => Some(b'L'),
        1_221_003 | 1_221_004 | 11_111_007 => Some(b'H'),
        _ => None,
    }
}

fn charged_blow_damage_multiplier(
    archive: &NxArchive,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
    skill_id: i32,
    original: f64,
) -> f64 {
    if skill_id != 1_211_002 {
        return original;
    }
    learned_skill_level(archive, skills, 1_220_010)
        .and_then(|level| integer_property(&level, "damage"))
        .map_or(original, |damage| damage.max(0) as f64 / 100.0)
}

// The NX data does not specify displacement. These distances approximate the
// authored actions, with Corkscrew scaling up to its level's attack range.
fn pirate_attack_displacement(skill_id: i32, range: Option<[i16; 4]>, held_ms: i32) -> f64 {
    match skill_id {
        5_101_002 => -60.0,
        5_101_004 => {
            let max_distance = range.map_or(100.0, |r| f64::from(r[0].unsigned_abs()))
                .clamp(60.0, 200.0);
            let charge = f64::from(held_ms.clamp(0, 1_000)) / 1_000.0;
            60.0 + (max_distance - 60.0) * charge
        }
        5_201_006 => -80.0,
        _ => 0.0,
    }
}

fn wings_fall_speed(nx_speed: i64) -> f64 {
    // NX expresses speed in pixels per second; physics uses 8 ms ticks.
    nx_speed.clamp(1, 1_000) as f64 * 0.008
}

fn prepare_wings_glide(body: &mut PhysicsBody, glide: &mut Option<(Instant, f64)>, now: Instant) {
    if let Some((expires, speed)) = *glide {
        if now >= expires || body.on_ground {
            *glide = None;
        } else if body.mode == PhysicsMode::Normal && body.vertical_speed > 0.0 {
            // The physics step adds gravity before moving the body.
            body.vertical_speed = body.vertical_speed.min((speed - 0.14).max(0.0));
        }
    }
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

fn weapon_attack_type(
    has_projectile: bool,
    weapon_type: i32,
    buffs: &CharacterBuffs,
    now: Instant,
) -> openstory_protocol::AttackType {
    if has_projectile || soul_arrow_projectile_skill(buffs, weapon_type, now).is_some() {
        openstory_protocol::AttackType::Ranged
    } else {
        openstory_protocol::AttackType::Close
    }
}

fn skill_use_block_reason(
    skill: &SkillUiEntry,
    character: &openstory_protocol::CharacterInfo,
    inventory: Option<&openstory_protocol::InventorySnapshot>,
    buffs: &CharacterBuffs,
    now: Instant,
) -> Option<&'static str> {
    if skill.id == 4_221_001
        && buffs
            .get_active(
                &character_buff_key(openstory_protocol::BuffMaskGroup::Second, STATUS_DARKSIGHT),
                now,
            )
            .is_none()
    {
        return Some("Assassinate requires Dark Sight.");
    }
    let weapon_type = equipped_weapon_id(&character.look).map(|item_id| item_id / 10_000);
    let uses_projectile = weapon_type.is_some_and(|kind| weapon_projectile_prefix(kind).is_some());
    let available_projectiles =
        weapon_type.map_or(0, |kind| weapon_projectile_count(inventory, kind));
    if skill_missing_required_item(skill, inventory) {
        return Some("You need the required item to use that skill.");
    }
    if matches!(skill.id, 5_211_004 | 5_211_005)
        && let Some((required, _)) = skill.item_requirement
    {
        // Cosmic chooses the first eligible bullet slot, rather than receiving
        // the projectile ID in the attack packet.
        let first = inventory.and_then(|inventory| inventory.items.iter()
            .filter(|item| item.inventory_type == openstory_protocol::InventoryType::Use
                && item.slot > 0 && item.count > 0 && item.item_id / 10_000 == 233
                && if matches!(item.item_id, 2_331_000 | 2_331_001) {
                    character.stats.level >= 70
                } else {
                    i32::from(character.stats.level) > (item.item_id % 10) * 20 + 9
                })
            .min_by_key(|item| item.slot));
        if first.is_none_or(|item| item.item_id != required) {
            return Some("Place the required capsule before your other bullets and meet its level requirement.");
        }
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
        projectile_cost: if skill.attack
            && !weapon_type
                .is_some_and(|kind| soul_arrow_projectile_skill(buffs, kind, now).is_some())
        {
            skill.bullet_cost
        } else {
            0
        },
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

const PROJECTILE_TARGET_MIN_DISTANCE: i16 = 50;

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
    let mut start = f64::from(PROJECTILE_TARGET_MIN_DISTANCE);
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

fn player_equipment_stats(
    character: &openstory_protocol::CharacterInfo,
    inventory: Option<&openstory_protocol::InventorySnapshot>,
    archive: &NxArchive,
) -> [i64; 15] {
    let mut totals = [0_i64; 15];
    let mut found_inventory_stats = false;
    if let Some(inventory) = inventory {
        for item in inventory.equipped() {
            let Some(equip) = item.equip.as_ref() else {
                continue;
            };
            found_inventory_stats = true;
            for (total, value) in totals.iter_mut().zip(equip.stats) {
                *total = total.saturating_add(i64::from(value));
            }
        }
    }
    if found_inventory_stats {
        return totals;
    }

    // Inventory snapshots carry upgraded totals. If they are unavailable,
    // resolve the base equipment values from the character's NX look.
    let item_ids = character
        .look
        .equips
        .iter()
        .map(|(_, item_id)| *item_id)
        .chain((character.look.weapon_id > 0).then_some(character.look.weapon_id))
        .collect::<HashSet<_>>();
    const PROPERTIES: [&str; 15] = [
        "incSTR", "incDEX", "incINT", "incLUK", "incMHP", "incMMP", "incPAD", "incMAD", "incPDD",
        "incMDD", "incACC", "incEVA", "incHands", "incSpeed", "incJump",
    ];
    for item_id in item_ids {
        let Some(category) = character_equip_category(item_id) else {
            continue;
        };
        let path = format!("{category}/0{item_id}.img/info");
        let Some(info) = archive.root().resolve(&path).ok().flatten() else {
            continue;
        };
        for (total, property) in totals.iter_mut().zip(PROPERTIES) {
            *total = total.saturating_add(integer_property(&info, property).unwrap_or(0));
        }
    }
    totals
}

fn player_movement_forces(
    character: &openstory_protocol::CharacterInfo,
    inventory: Option<&openstory_protocol::InventorySnapshot>,
    archive: &NxArchive,
    skill_archive: &NxArchive,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
    active_buffs: &CharacterBuffs,
    forced_stats: &ForcedEquipmentStats,
    is_slowed: bool,
) -> (f64, f64, f64) {
    let equipment_stats = player_equipment_stats(character, inventory, archive);
    let mut speed = 100_i64.saturating_add(equipment_stats[13]);
    let mut jump = 100_i64.saturating_add(equipment_stats[14]);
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
    speed = speed.saturating_add(active_buffs.total_value(
        &character_buff_key(
            openstory_protocol::BuffMaskGroup::First,
            0x0008_0000_0000_0000,
        ),
        Instant::now(),
    ));
    jump = jump.saturating_add(active_buffs.total_value(
        &character_buff_key(
            openstory_protocol::BuffMaskGroup::First,
            0x0010_0000_0000_0000,
        ),
        Instant::now(),
    ));
    if let Some(value) = forced_stats.speed {
        speed = i64::from(value);
    }
    if let Some(value) = forced_stats.jump {
        jump = i64::from(value);
    }

    let forces = resolve_player_movement_forces(speed, jump, is_slowed);
    (forces.walk, forces.jump, forces.speed)
}

fn calculate_player_mob_damage(
    magic: bool,
    character: &openstory_protocol::CharacterInfo,
    inventory: Option<&openstory_protocol::InventorySnapshot>,
    attack: f64,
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
        for (_, item_id) in character
            .look
            .equips
            .iter()
            .chain(&character.look.masked_equips)
        {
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

    if attack <= 0.0 {
        return 0;
    }
    openstory_core::combat::monster_attack_damage(attack, defense)
}

fn character_has_equipped_shield(
    character: &openstory_protocol::CharacterInfo,
    inventory: Option<&openstory_protocol::InventorySnapshot>,
) -> bool {
    if let Some(inventory) = inventory {
        return inventory
            .equipped()
            .any(|item| item.slot == 10 && item.item_id / 10_000 == 109);
    }
    character
        .look
        .equips
        .iter()
        .chain(&character.look.masked_equips)
        .any(|(slot, id)| slot.unsigned_abs() == 10 && *id / 10_000 == 109)
}

// Returns the chance and whether the server should render Shadow Shifter.
fn defensive_passive_chance(
    character: &openstory_protocol::CharacterInfo,
    inventory: Option<&openstory_protocol::InventorySnapshot>,
    archive: &NxArchive,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
    allow_guardian: bool,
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
    if allow_guardian && character_has_equipped_shield(character, inventory) {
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

fn guardian_contact_block(
    avoided: Option<bool>,
    attack_index: Option<u8>,
    magic: bool,
    deadly: bool,
    job: u16,
) -> Option<openstory_protocol::GuardianSkill> {
    if avoided != Some(false) || attack_index.is_some() || magic || deadly {
        return None;
    }
    if character_can_use_skill(job, 1_120_005) {
        Some(openstory_protocol::GuardianSkill::Hero)
    } else if character_can_use_skill(job, 1_220_006) {
        Some(openstory_protocol::GuardianSkill::Paladin)
    } else {
        None
    }
}

fn player_damage_report_packet(
    timestamp: u32,
    damage: i32,
    touch: MobTouchAttack,
    direction: u8,
    avoided: Option<bool>,
    job: u16,
) -> Vec<u8> {
    if let Some(skill) =
        guardian_contact_block(avoided, touch.attack_index, touch.magic, touch.deadly, job)
    {
        openstory_protocol::guardian_block_damage_packet(
            timestamp,
            touch.mob_id,
            touch.object_id,
            direction,
            skill,
        )
    } else {
        openstory_protocol::mob_attack_damage_packet(
            timestamp,
            damage,
            touch.mob_id,
            touch.object_id,
            direction,
            touch.attack_index.map_or(-1, |index| index as i8),
        )
    }
}

fn guardian_passive_eligible(touch: MobTouchAttack) -> bool {
    touch.attack_index.is_none() && !touch.magic && !touch.deadly
}

fn apply_achilles_damage(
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

// Resolve the reductions included in the damage reported to the server.
fn player_damage_after_buffs(
    damage: i32,
    touch: MobTouchAttack,
    character: &openstory_protocol::CharacterInfo,
    mob_archive: &NxArchive,
    skill_archive: &NxArchive,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
    buffs: &CharacterBuffs,
) -> i32 {
    if damage <= 0 || touch.deadly {
        return damage;
    }
    let now = Instant::now();
    let active = |group, mask| buffs.get_active(&character_buff_key(group, mask), now);
    let divine_body = active(openstory_protocol::BuffMaskGroup::First, 0x1000_0000).is_some();
    let invincible = if touch.magic {
        0
    } else {
        active(openstory_protocol::BuffMaskGroup::Second, 0x8000_0000_0000)
            .map_or(0, |buff| i32::from(buff.value))
    };
    let mut power_guard = 0;
    let mut boss = false;
    let mut reflect_cap = 0;
    if touch.attack_index.is_none()
        && let Some(guard) = active(openstory_protocol::BuffMaskGroup::Second, 0x1000_0000_0000)
        && let Some(info) = mob_archive
            .root()
            .resolve(&format!("{:07}.img/info", touch.mob_id))
            .ok()
            .flatten()
    {
        boss = integer_property(&info, "boss").unwrap_or(0) != 0;
        reflect_cap = (integer_property(&info, "maxHP").unwrap_or(0).max(0) / 10)
            .min(i64::from(i32::MAX)) as i32;
        power_guard = i32::from(guard.value);
    }
    let combo = active(openstory_protocol::BuffMaskGroup::First, 0x40_0000_0000)
        .map_or(1000, |buff| i32::from(buff.value));
    let achilles = apply_achilles_damage(1000, character, skill_archive, skills);
    let high_defense = if character_can_use_skill(character.stats.job, 21_120_004) {
        learned_skill_level(skill_archive, skills, 21_120_004)
            .and_then(|level| integer_property(&level, "x"))
            .unwrap_or(1000)
            .clamp(0, 1000) as i32
    } else {
        1000
    };
    let meso_guard = openstory_core::combat::meso_guard_applies(
        active(
            openstory_protocol::BuffMaskGroup::Second,
            0x1000_0000_0000_0000,
        )
        .is_some(),
        active(openstory_protocol::BuffMaskGroup::Second, 0x0200_0000_0000).is_some(),
        touch.mp_burn,
    );
    apply_client_damage_reductions(
        damage,
        touch,
        divine_body,
        openstory_core::combat::IncomingDamageModifiers {
            invincible_percent: invincible,
            power_guard_percent: power_guard,
            power_guard_boss: boss,
            power_guard_reflect_cap: reflect_cap,
            combo_barrier_per_mille: combo,
            achilles_per_mille: achilles,
            high_defense_per_mille: high_defense,
            meso_guard,
        },
    )
}

fn apply_client_damage_reductions(
    damage: i32,
    touch: MobTouchAttack,
    divine_body: bool,
    modifiers: openstory_core::combat::IncomingDamageModifiers,
) -> i32 {
    if damage <= 0 || touch.deadly || touch.attack_index == Some(SCRIPTED_DAMAGE_ATTACK_INDEX) {
        return damage;
    }
    if divine_body {
        return 0;
    }
    openstory_core::combat::apply_incoming_damage_modifiers(damage, modifiers)
}

// TAKE_DAMAGE encodes scripted damagefrom -2 through the signed i8 field.
const SCRIPTED_DAMAGE_ATTACK_INDEX: u8 = 254;

const BUFFSTAT_ENERGY_CHARGE: u64 = 0x0004_0000_0000_0000;
const SKILL_ENERGY_CHARGE: i32 = 5_110_001;
const SKILL_THUNDER_ENERGY_CHARGE: i32 = 15_100_004;

fn energy_charge_skill(job: u16) -> Option<i32> {
    [SKILL_ENERGY_CHARGE, SKILL_THUNDER_ENERGY_CHARGE]
        .into_iter()
        .find(|id| character_can_use_skill(job, *id))
}

fn update_energy_charge(buffs: &mut CharacterBuffs, value: i16, job: u16, now: Instant) {
    let key = character_buff_key(
        openstory_protocol::BuffMaskGroup::First,
        BUFFSTAT_ENERGY_CHARGE,
    );
    // Cosmic puts the changing gauge value in the source field, not a skill ID.
    buffs.cancel_masks(BUFFSTAT_ENERGY_CHARGE, 0);
    if value > 0 {
        buffs.apply(
            key,
            if value == 10_000 { 15_000 } else { value },
            energy_charge_skill(job).unwrap_or(SKILL_ENERGY_CHARGE),
            0,
            now,
        );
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
        .is_some_and(|buff| buff.value >= 15_000)
}

fn shockwave_transformation_active(buffs: &CharacterBuffs, now: Instant) -> bool {
    buffs.get_active(&character_buff_key(openstory_protocol::BuffMaskGroup::Second, 0x2), now)
        .is_some_and(|buff| matches!(buff.skill_id, 5_111_005 | 5_121_003))
}

fn burst_fire_replaces_double_shot(
    skill_id: i32,
    job: u16,
    weapon_id: Option<i32>,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
) -> bool {
    skill_id == 5_001_003
        && character_can_use_skill(job, 5_210_000)
        && weapon_id.is_some_and(|weapon| weapon / 10_000 == 149)
        && skills.get(&5_210_000).is_some_and(|skill| skill.level > 0)
}

fn prioritize_homing_target(
    targets: &mut Vec<(i32, MobTraits, (f64, f64))>,
    marked: i32,
    maximum: usize,
) {
    targets.sort_by_key(|(id, _, _)| *id != marked);
    targets.truncate(maximum);
}

fn energy_charge_bonuses(
    archive: &NxArchive,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
    job: u16,
    buffs: &CharacterBuffs,
    now: Instant,
) -> (i64, i64, i64) {
    let Some(skill_id) = energy_charge_skill(job).filter(|_| energy_charge_active(buffs, now))
    else {
        return (0, 0, 0);
    };
    let Some(level) = learned_skill_level(archive, skills, skill_id) else {
        return (0, 0, 0);
    };
    (
        integer_property(&level, "pad").unwrap_or(0),
        integer_property(&level, "acc").unwrap_or(0),
        integer_property(&level, "eva").unwrap_or(0),
    )
}

fn energy_charge_stance(
    archive: &NxArchive,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
    job: u16,
    buffs: &CharacterBuffs,
    now: Instant,
) -> f64 {
    if !energy_charge_active(buffs, now) { return 0.0; }
    energy_charge_skill(job)
        .and_then(|id| learned_skill_level(archive, skills, id))
        .and_then(|level| integer_property(&level, "prop"))
        .unwrap_or(0).clamp(0, 100) as f64 / 100.0
}

fn echo_attack_total(total: i64, buffs: &CharacterBuffs, now: Instant, cap: i64) -> i64 {
    let echo = buffs
        .total_value(
            &character_buff_key(openstory_protocol::BuffMaskGroup::Second, 0x8000),
            now,
        )
        .clamp(0, 100);
    total
        .saturating_add(total.saturating_mul(echo) / 100)
        .clamp(0, cap)
}

fn magic_element_after_reset(
    element: Option<u8>,
    magic: bool,
    buffs: &CharacterBuffs,
    now: Instant,
) -> Option<u8> {
    if magic
        && buffs
            .get_active(
                &character_buff_key(openstory_protocol::BuffMaskGroup::First, 0x2_0000_0000),
                now,
            )
            .is_some()
    {
        None
    } else {
        element
    }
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
    let mut magic_total = if let Some(forced_magic) = forced_stats.magic_attack {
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
    let original_intelligence = intelligence;
    intelligence = intelligence
        .saturating_add(intelligence.saturating_mul(maple_warrior) / 100)
        .min(999);
    luck = luck
        .saturating_add(luck.saturating_mul(maple_warrior) / 100)
        .min(999);
    magic_total = magic_total
        .saturating_add(intelligence.saturating_sub(original_intelligence))
        .min(2000);
    magic_total = echo_attack_total(magic_total, buffs, Instant::now(), 2000);
    BasicAttackStats {
        physical_basis: None,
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

// Retained for regression coverage of the legacy Cosmic cap.
#[cfg(test)]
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
    for id in [2_110_001, 2_210_001, 12_110_001] {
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
    equipment_stats: &[i64; 15],
    skill_archive: &NxArchive,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
    active_buffs: &CharacterBuffs,
    forced_stats: &ForcedEquipmentStats,
) -> i32 {
    let total_dexterity = i64::from(character.stats.dexterity)
        .saturating_add(equipment_stats[1])
        .min(999);
    let total_luck = i64::from(character.stats.luck)
        .saturating_add(equipment_stats[3])
        .min(999);
    let maple_warrior = i64::from(character_buff_value(
        active_buffs,
        openstory_protocol::BuffMaskGroup::Second,
        0x8,
    ));
    let apply_maple_warrior = |value: i64| {
        value
            .saturating_add(value.saturating_mul(maple_warrior) / 100)
            .min(999)
    };
    let total_dexterity = apply_maple_warrior(total_dexterity);
    let total_luck = apply_maple_warrior(total_luck);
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
            (equipment_stats[11].clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32)
                .saturating_add((total_luck / 2).clamp(0, i64::from(i32::MAX)) as i32)
                .saturating_add((total_dexterity / 4).clamp(0, i64::from(i32::MAX)) as i32)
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
    openstory_core::combat::player_physical_hit_chance(
        accuracy,
        attacker_level,
        target_level,
        avoidability,
    )
}

fn parse_mob_elemental_resistances(value: &str) -> [u8; 6] {
    let mut result = [0; 6];
    for pair in value.as_bytes().chunks_exact(2) {
        if let (Some(index), b'1'..=b'4') = (elemental_resistance_index(pair[0]), pair[1]) {
            result[index] = pair[1] - b'0';
        }
    }
    result
}

fn base_character_accuracy(job: u16, dexterity: i64, luck: i64) -> i32 {
    let ranged_class = matches!(job, 300..=322 | 400..=422 | 1300..=1311 | 1400..=1411);
    let (dex_factor, luck_factor) = if ranged_class { (0.6, 0.3) } else { (0.8, 0.5) };
    (dexterity as f64 * dex_factor + luck as f64 * luck_factor) as i32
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
            skills.get(&BOW_EXPERT).map_or(0.0, |skill| {
                (f64::from(skill.level) / 30.0).clamp(0.0, 1.0) * 0.15
            })
        })
}

fn combat_weapon_info(archive: &NxArchive, weapon_id: i32) -> Result<NxNode, String> {
    let weapon_path = format!("Weapon/0{weapon_id}.img");
    let weapon_image = archive
        .root()
        .resolve(&weapon_path)
        .map_err(|error| error.to_string())?
        .ok_or_else(|| format!("weapon node {weapon_path:?} was not found"))?;
    weapon_image
        .child("info")
        .map_err(|error| error.to_string())?
        .ok_or_else(|| format!("weapon {weapon_id} has no info node"))
}

fn combat_weapon_attack_class(info: Option<&NxNode>, weapon_type: i32) -> u8 {
    info.and_then(|info| integer_property(info, "attack"))
        .and_then(|value| u8::try_from(value).ok())
        .filter(|value| *value != 0)
        .unwrap_or_else(|| fallback_weapon_attack_class(weapon_type))
}

#[derive(Clone, Copy)]
struct BowSwing {
    stance: u8,
    range: [i16; 4],
}

fn point_blank_bow_swing(
    scene: &MapSceneRuntime,
    archive: &NxArchive,
    look: &openstory_protocol::CharacterLook,
    skill: Option<&SkillUiEntry>,
) -> Option<BowSwing> {
    let weapon_id = equipped_weapon_id(look)?;
    let weapon_type = weapon_id / 10_000;
    if !matches!(weapon_type, 145 | 146) {
        return None;
    }
    if let Some(skill) = skill {
        // The exploding arrows' rectangles describe the impact, not an area around the caster.
        let caster_area = targeting_skill_range(skill.id, skill.attack_range)
            .is_some_and(|[left, right, top, bottom]| left < 0 && right > 0 && top < bottom);
        if !skill.attack
            || skill.magic_damage
            || !matches!(skill.id / 1_000_000, 3 | 13)
            || skill.required_weapon.is_some_and(|required| required != weapon_type)
            || is_power_knockback(skill.id)
            || caster_area
        {
            return None;
        }
    }
    let weapon_info = combat_weapon_info(archive, weapon_id).ok()?;
    let attack_class = combat_weapon_attack_class(Some(&weapon_info), weapon_type);
    let stance = regular_attack_stance(attack_class, weapon_type, false, scene.attack_count)?;
    let [left, right, top, bottom] =
        normal_weapon_attack_range(archive, look, stance).unwrap_or([0; 4]);
    // Cover the space before the first projectile search band, even for a short afterimage.
    let range = [
        left.min(-PROJECTILE_TARGET_MIN_DISTANCE),
        right.max(0),
        top.min(-41),
        bottom.max(0),
    ];
    (!scene.nearest_attack_targets(1, range, 1.0, 0, None).is_empty())
        .then_some(BowSwing { stance, range })
}

fn bow_swing_knockback_chance(archive: &NxArchive, look: &openstory_protocol::CharacterLook) -> f64 {
    equipped_weapon_id(look)
        .filter(|weapon_id| matches!(weapon_id / 10_000, 145 | 146))
        .and_then(|weapon_id| combat_weapon_info(archive, weapon_id).ok())
        .and_then(|info| integer_property(&info, "knockback"))
        .unwrap_or(0)
        .clamp(0, 100) as f64
        / 100.0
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
    basic_attack_stats_inner(
        character,
        inventory,
        archive,
        item_archive,
        skill_archive,
        skills,
        active_buffs,
        forced_stats,
        false,
    )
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
    let unarmed_pirate = weapon_id.is_none()
        && matches!(character.stats.job / 100, 5 | 15)
        && !summon_without_weapon;
    if weapon_id.is_none() && !summon_without_weapon && !unarmed_pirate {
        return Ok(None);
    }
    // Cosmic calculates an unarmed summon's damage as if using a one-handed sword.
    let weapon_type = weapon_id.map_or(if unarmed_pirate { 0 } else { 130 }, |id| id / 10_000);
    let weapon_info = weapon_id
        .map(|weapon_id| combat_weapon_info(archive, weapon_id))
        .transpose()?;
    let attack_class = if unarmed_pirate {
        7
    } else {
        combat_weapon_attack_class(weapon_info.as_ref(), weapon_type)
    };
    let weapon_attack_speed = weapon_info
        .as_ref()
        .and_then(|info| integer_property(info, "attackSpeed"))
        .and_then(|value| i8::try_from(value).ok())
        .filter(|value| *value != 0)
        .unwrap_or(6);
    let attack_speed =
        attack_speed_with_booster(weapon_attack_speed, active_buffs, false, Instant::now());
    let projectile_prefix = weapon_projectile_prefix(weapon_type);
    let projectile = inventory.and_then(|inventory| {
        projectile_prefix?;
        inventory
            .items
            .iter()
            .filter(|item| {
                item.inventory_type == openstory_protocol::InventoryType::Use
                    && item.count > 0
                    && weapon_projectile_matches(weapon_type, item.item_id)
            })
            .min_by_key(|item| item.slot)
    });
    let attack_type = weapon_attack_type(
        projectile.is_some(),
        weapon_type,
        active_buffs,
        Instant::now(),
    );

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
    // Magic includes INT and magic attack; percentage INT buffs affect both
    // the spell's INT term and its magic total.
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
    magic_total = magic_total.saturating_add(intelligence.saturating_sub(magic_base_intelligence));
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
        if weapon_id.is_none() {
            0
        } else {
            character.stats.job
        },
        weapon_type,
        strength,
        dexterity,
        luck,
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
    if unarmed_pirate {
        weapon_attack =
            weapon_attack.saturating_add(((2 * i64::from(character.stats.level) + 31) / 3).min(31));
    } else if weapon_id.is_none() {
        weapon_attack = weapon_attack.max(14);
    }
    if let Some(value) = forced_stats.magic_attack {
        magic_total = intelligence.saturating_add(i64::from(value)).min(2000);
    }

    weapon_attack = echo_attack_total(weapon_attack, active_buffs, now, 999);
    magic_total = echo_attack_total(magic_total, active_buffs, now, 2000);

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
    let multiplier = if unarmed_pirate {
        if matches!(character.stats.job, 500 | 1500) {
            3.0
        } else {
            4.2
        }
    } else if weapon_type == 133 && !matches!(character.stats.job / 100, 4 | 14) {
        4.0
    } else {
        multiplier
    };
    let primary = primary as f64 * multiplier;
    let damage_factor = weapon_attack as f64 / 100.0 * (1.0 + damage_percent);
    let minimum_damage = (primary * 0.9 * mastery + secondary as f64) * damage_factor;
    let maximum_damage = (primary + secondary as f64) * damage_factor;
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
        physical_basis: Some(PhysicalDamageBasis {
            strength,
            dexterity,
            luck,
            mastery,
            factor: damage_factor,
        }),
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

fn physical_critical_stats(
    skill_archive: &NxArchive,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
    weapon_type: i32,
) -> (f64, f64) {
    let passive_ids: &[i32] = match weapon_type {
        147 => &[4_100_001, 14_100_001],
        145 | 146 => &[3_000_001],
        148 => &[15_110_000],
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
        *multiplier += f64::from(damage_percent.max(0)) / 100.0;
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

fn apply_stun_mastery(
    attack: &mut BasicAttackStats,
    stunned: bool,
    mastery: Option<(f64, f64)>,
    sharp_eyes: bool,
) {
    if stunned && let Some((chance, multiplier)) = mastery {
        attack.critical = (attack.critical + chance).clamp(0.0, 1.0);
        let bonus = (multiplier - 1.0).max(0.0) + if sharp_eyes { 1.0 } else { 0.0 };
        attack.critical_minimum_multiplier += bonus;
        attack.critical_multiplier += bonus;
    }
}

struct StatusDetailCombatValues {
    attack_range: Option<(i32, i32)>,
    weapon_defense: i32,
    magic: i32,
    magic_defense: i32,
    accuracy: i32,
    avoidability: i32,
    hands: i32,
    speed: i32,
    jump: i32,
}

fn status_detail_accuracy(
    character: &openstory_protocol::CharacterInfo,
    equipment_stats: &[i64; 15],
    skill_archive: &NxArchive,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
    active_buffs: &CharacterBuffs,
) -> i32 {
    let dexterity = i64::from(character.stats.dexterity)
        .saturating_add(equipment_stats[1])
        .min(999);
    let luck = i64::from(character.stats.luck)
        .saturating_add(equipment_stats[3])
        .min(999);
    let (_, energy_accuracy, _) = energy_charge_bonuses(
        skill_archive,
        skills,
        character.stats.job,
        active_buffs,
        Instant::now(),
    );
    let angel_blessing_accuracy = learned_skill_level(skill_archive, skills, 12)
        .and_then(|level| integer_property(&level, "z"))
        .unwrap_or(0);
    let passive_accuracy =
        explorer_passive_accuracy_and_avoidability(skill_archive, skills, character.stats.job).0;
    let buff_accuracy = i64::from(character_buff_value(
        active_buffs,
        openstory_protocol::BuffMaskGroup::Second,
        0x0000_0010_0000_0000,
    ));
    let accuracy_bonus = equipment_stats[10]
        .saturating_add(energy_accuracy)
        .saturating_add(angel_blessing_accuracy)
        .saturating_add(passive_accuracy)
        .saturating_add(buff_accuracy)
        .min(999);
    base_character_accuracy(character.stats.job, dexterity, luck)
        .saturating_add(accuracy_bonus.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32)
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
    let equipment_stats = player_equipment_stats(character, inventory, character_archive);
    let accuracy = attack.map_or_else(
        || {
            forced_stats.accuracy.map_or_else(
                || {
                    status_detail_accuracy(
                        character,
                        &equipment_stats,
                        skill_archive,
                        skills,
                        active_buffs,
                    )
                },
                i32::from,
            )
        },
        |attack| attack.accuracy,
    );
    let weapon_defense = forced_stats.weapon_defense.map_or_else(
        || {
            (equipment_stats[8]
                + i64::from(character_buff_value(
                    active_buffs,
                    openstory_protocol::BuffMaskGroup::Second,
                    0x0000_0002_0000_0000,
                )))
            .clamp(0, 999) as i32
        },
        i32::from,
    );
    let magic_defense = forced_stats.magic_defense.map_or_else(
        || {
            (equipment_stats[9]
                + i64::from(character_buff_value(
                    active_buffs,
                    openstory_protocol::BuffMaskGroup::Second,
                    0x0000_0008_0000_0000,
                )))
            .clamp(0, 999) as i32
        },
        i32::from,
    );
    let (_, jump_force, speed_multiplier) = player_movement_forces(
        character,
        inventory,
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
        weapon_defense,
        magic: attack.map_or_else(
            || {
                unarmed_heal_attack_stats(
                    character,
                    inventory,
                    character_archive,
                    skill_archive,
                    skills,
                    active_buffs,
                    forced_stats,
                )
                .magic_total
                .clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
            },
            |attack| {
                attack
                    .magic_total
                    .clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
            },
        ),
        magic_defense,
        accuracy,
        avoidability: player_avoidability(
            character,
            &equipment_stats,
            skill_archive,
            skills,
            active_buffs,
            forced_stats,
        ),
        hands: equipment_stats[12].clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32,
        speed: clamp(speed_multiplier * 100.0),
        jump: clamp((jump_force - 1.0) * 100.0 / 3.5),
    }
}

// v83 spell power and spell mastery come from the cast skill's level data.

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

/// Resolve weapon-specific swing/stab and special physical ranges once the
/// actual attack animation has been selected.
fn apply_physical_attack_stance(attack: &mut BasicAttackStats, skill_id: i32, stance: u8) {
    let Some(basis) = attack.physical_basis else {
        return;
    };
    if attack.magic_damage || matches!(skill_id, 4_001_344 | 4_121_007 | 14_001_004) {
        return;
    }
    let stab = matches!(stance, 15..=20);
    let strength = basis.strength.max(0) as f64;
    let dex = basis.dexterity.max(0) as f64;
    let luck = basis.luck.max(0) as f64;
    let (primary, secondary, mastery, factor) = if is_power_knockback(skill_id) {
        (dex * 3.4, strength, 0.1, basis.factor / 1.5)
    } else if skill_id == 1_311_006 {
        (strength * 4.0, dex, basis.mastery, basis.factor)
    } else if attack.weapon_type == 147
        && attack.attack_type == openstory_protocol::AttackType::Close
    {
        // Claw punching uses 10%, without the usual 0.9 mastery factor.
        attack.minimum_damage = (luck * 0.1 + strength + dex) * basis.factor / 1.5;
        attack.maximum_damage = (luck + strength + dex) * basis.factor / 1.5;
        return;
    } else {
        let multiplier = match attack.weapon_type {
            131 | 132 | 137 | 138 => {
                if stab {
                    3.2
                } else {
                    4.4
                }
            }
            141 | 142 => {
                if stab {
                    3.4
                } else {
                    4.8
                }
            }
            143 => {
                if stab {
                    5.0
                } else {
                    3.0
                }
            }
            144 => {
                if stab {
                    3.0
                } else {
                    5.0
                }
            }
            _ => return,
        };
        (strength * multiplier, dex, basis.mastery, basis.factor)
    };
    attack.minimum_damage = (primary * 0.9 * mastery + secondary) * factor;
    attack.maximum_damage = (primary + secondary) * factor;
}

fn apply_special_elemental_modifier(
    attack: &mut BasicAttackStats,
    mob: MobTraits,
    charge_level: Option<i32>,
    skill_id: i32,
    skill_level: u8,
) {
    let Some(element) = attack.element else {
        return;
    };
    let Some(index) = elemental_resistance_index(element) else {
        return;
    };
    let resistance = mob.elemental_resistances[index];
    let generic =
        openstory_core::combat::elemental_effectiveness(Some(element), mob.elemental_resistances);
    let special = if let Some(level) = charge_level.filter(|_| !attack.magic_damage) {
        match (element.to_ascii_uppercase(), resistance) {
            (b'H', 3) => Some(1.2 + f64::from(level) * 0.015),
            (b'H', 2) => Some(0.8 - f64::from(level) * 0.015),
            (_, 3) => Some(1.05 + f64::from(level) * 0.015),
            (_, 2) => Some(0.95 - f64::from(level) * 0.015),
            _ => None,
        }
    } else if matches!(skill_id, 3_111_003 | 3_211_003) {
        match resistance {
            3 => Some(1.1 + f64::from(skill_level) * 0.005),
            2 => Some(0.9 - f64::from(skill_level) * 0.005),
            _ => None,
        }
    } else {
        None
    };
    if let Some(special) = special
        && generic > 0.0
    {
        attack.minimum_damage *= special.max(0.0) / generic;
        attack.maximum_damage *= special.max(0.0) / generic;
    }
}

fn shadow_web_packet_damage(skill_id: i32, status_only: bool, mob: MobTraits, damage: i32) -> i32 {
    if status_only
        && (matches!(skill_id, 4_001_002 | 4_111_003 | 14_111_001)
            || is_status_projectile_skill(skill_id))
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
    basic_attack_damage_with_options(scene, attack, mob, 1.0, false)
}

fn basic_attack_damage_with_options(
    scene: &mut MapSceneRuntime,
    attack: BasicAttackStats,
    mob: MobTraits,
    after_multiplier: f64,
    critical_replaces_bonus: bool,
) -> (i32, bool) {
    let result: AttackDamageOutcome =
        openstory_core::combat::calculate_player_attack_damage_with_options(
            PlayerAttackDamageInput {
                is_skill: attack.is_skill,
                attack_type_is_magic: attack.attack_type == openstory_protocol::AttackType::Magic,
                magic_damage: attack.magic_damage,
                fixed_damage: attack.fixed_damage,
                skill_damage_multiplier: attack.skill_damage_multiplier,
                critical_chance: attack.critical,
                critical_minimum_multiplier: attack.critical_minimum_multiplier,
                critical_multiplier: attack.critical_multiplier,
                element: attack.element,
                minimum_damage: attack.minimum_damage,
                maximum_damage: attack.maximum_damage,
                level: attack.level,
                total_intelligence: attack.total_intelligence,
                total_luck: attack.total_luck,
                accuracy: attack.accuracy,
            },
            MobDefenseInput {
                invincible: mob.invincible,
                only_normal_attack: mob.only_normal_attack,
                weapon_immune: mob.weapon_immune,
                magic_immune: mob.magic_immune,
                fixed_damage: mob.fixed_damage,
                elemental_resistances: mob.elemental_resistances,
                level: mob.level,
                physical_defense: mob.physical_defense,
                magic_defense: mob.magic_defense,
                avoidability: mob.avoid,
            },
            after_multiplier,
            critical_replaces_bonus,
            || scene.next_attack_random(),
        );
    (result.damage, result.critical)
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
            147 => 7,
            148 => 8,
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
        7 | 8 => CLAW,
        9 => GUN,
        _ => &[],
    })
}

// Final Attack follows a qualifying damaging skill with the matching weapon.
