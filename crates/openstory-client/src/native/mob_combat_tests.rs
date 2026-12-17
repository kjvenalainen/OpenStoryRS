use super::combat_preview_tests::scene_with_mob;
use super::*;

fn attacking_scene() -> MapSceneRuntime {
    let mut scene = scene_with_mob();
    let mob = scene.mobs.get_mut(&1).unwrap();
    mob.control_mode = 1;
    mob.traits.accuracy = 1000;
    mob.traits.magic_attack = 100;
    mob.ai_counter = 200;
    mob.combat.attacks.insert(
        1,
        MobAttackRuntime {
            magic: true,
            deadly: false,
            do_first: false,
            tremble: false,
            forced_knockback: false,
            mp_burn: 0,
            mp_cost: 0,
            damage: None,
            delay: Duration::from_millis(400),
            cooldown: Duration::from_secs(2),
            range: MobAttackRange::Rect(-300.0, -100.0, 20.0, 0.0),
            hit_frames: Vec::new(),
            effect_frames: Vec::new(),
            warning_frames: Vec::new(),
            ball_frames: Vec::new(),
            effect_delay: Duration::ZERO,
            projectile_speed: 7,
            origin: (0.0, -30.0),
            extra_effects: Vec::new(),
        },
    );
    mob.animations.insert(
        MobMotion::Attack(1),
        vec![MobFrameRuntime {
            delay: Duration::from_millis(800),
            head_offset: None,
            sprites: Vec::new(),
        }],
    );
    scene
}

#[test]
fn mob_magic_attack_uses_cast_timing_reports_attack_index_and_hits_once() {
    let mut scene = attacking_scene();
    let mob = scene.mobs.get_mut(&1).unwrap();
    mob.control_mode = 2;
    mob.body.horizontal_speed = 2.0;
    let packets = scene.advance_mobs(1);
    assert_eq!(packets.len(), 1);
    assert_eq!(packets[0][9] & !1, 48);
    assert_eq!(scene.mobs[&1].motion, MobMotion::Attack(1));
    assert_eq!(scene.mobs[&1].body.horizontal_speed, 0.0);
    assert!(
        scene
            .check_mob_touch(Duration::from_millis(399), false, false, 1, 0)
            .is_none()
    );
    let hit = scene
        .check_mob_touch(Duration::from_millis(1), false, false, 1, 0)
        .unwrap();
    assert!(hit.magic);
    assert_eq!(hit.attack_index, Some(0));
    assert!((80..=100).contains(&hit.damage));
    scene.show_local_player_damage(hit.damage);
    scene.apply_local_player_touch_knockback(hit.damage, 0.0, 1);
    assert!(scene.damage_numbers.last().unwrap().player_damage);
    assert!(scene.player.horizontal_speed > 0.0);
    assert!(
        scene
            .check_mob_touch(Duration::from_secs(3), false, false, 1, 0)
            .is_none()
    );
}

#[test]
fn mob_attack_ranges_mirror_and_allow_dodging_during_the_windup() {
    let range = MobAttackRange::Rect(-300.0, -100.0, -20.0, 0.0);
    assert!(range.overlaps((0.0, 0.0), false, (-100.0, 0.0)));
    assert!(!range.overlaps((0.0, 0.0), false, (100.0, 0.0)));
    assert!(range.overlaps((0.0, 0.0), true, (100.0, 0.0)));
    assert!(!range.overlaps((0.0, 0.0), true, (-100.0, 0.0)));
    let mut scene = attacking_scene();
    scene.advance_mobs(1);
    scene.player.x = -500.0;
    assert!(
        scene
            .check_mob_touch(Duration::from_secs(1), false, false, 1, 0)
            .is_none()
    );
    scene.player.x = 0.0;
    assert!(
        scene
            .check_mob_touch(Duration::from_secs(1), false, false, 1, 0)
            .is_none()
    );
}

#[test]
fn contact_attack_cooldowns_are_per_mob_and_independent_of_incoming_damage() {
    let mut scene = scene_with_mob();
    scene.player.x = 100.0;
    scene.local_invincibility_remaining = Duration::from_secs(2);
    scene.touch_damage_cooldown = Duration::from_secs(2);
    assert!(
        scene
            .contact_attack_targets(Duration::ZERO, false)
            .is_empty()
    );
    assert_eq!(
        scene
            .contact_attack_targets(Duration::ZERO, true)
            .iter()
            .map(|(id, _)| *id)
            .collect::<Vec<_>>(),
        vec![1]
    );
    assert!(
        scene
            .contact_attack_targets(Duration::ZERO, true)
            .is_empty()
    );
    let mut second = scene_with_mob().mobs.remove(&1).unwrap();
    second.x = 100.0;
    second.body.x = 100.0;
    scene.mobs.insert(2, second);
    let fresh = scene.contact_attack_targets(Duration::from_millis(499), true);
    assert_eq!(fresh.iter().map(|(id, _)| *id).collect::<Vec<_>>(), vec![2]);
    assert_eq!(
        scene
            .contact_attack_targets(Duration::from_millis(1), true)
            .iter()
            .map(|(id, _)| *id)
            .collect::<Vec<_>>(),
        vec![1]
    );
    scene.mobs.get_mut(&1).unwrap().dying = true;
    let living = scene.contact_attack_targets(Duration::from_secs(1), true);
    assert_eq!(
        living.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
        vec![2]
    );
}

#[test]
fn contact_attack_targets_each_overlapping_mob_once() {
    let mut scene = scene_with_mob();
    scene.player.x = 100.0;
    let mut second = scene_with_mob().mobs.remove(&1).unwrap();
    second.x = 100.0;
    second.body.x = 100.0;
    scene.mobs.insert(2, second);

    let contacts = scene.contact_attack_targets(Duration::ZERO, true);
    assert_eq!(
        contacts.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
        vec![1, 2]
    );
    assert!(
        scene
            .contact_attack_targets(Duration::ZERO, true)
            .is_empty()
    );
}

#[test]
fn mob_magic_respects_invincibility_death_and_remote_controller_ownership() {
    for mode in 0..3 {
        let mut scene = attacking_scene();
        scene.advance_mobs(1);
        match mode {
            0 => scene.local_invincibility_remaining = Duration::from_secs(2),
            1 => scene.mobs.get_mut(&1).unwrap().dying = true,
            _ => {}
        }
        assert!(
            scene
                .check_mob_touch(Duration::from_millis(400), mode == 2, false, 1, 0)
                .is_none()
        );
        assert!(scene.mobs[&1].combat.pending_attack.is_none());
    }
    let mut scene = attacking_scene();
    scene.mobs.get_mut(&1).unwrap().control_mode = 0;
    assert!(scene.advance_mobs(1).is_empty());
    scene.apply_mob_movement(openstory_protocol::MapMobMovement {
        object_id: 1,
        skill_possible: false,
        action: 24,
        skill_id: 0,
        skill_level: 0,
        option: 0,
        start_x: 100,
        start_y: 0,
        fragments: Vec::new(),
    });
    assert_eq!(scene.mobs[&1].motion, MobMotion::Attack(1));
    assert!(
        scene
            .check_mob_touch(Duration::from_millis(400), false, false, 1, 0)
            .is_some()
    );
}

#[test]
fn darksight_does_not_block_magic_but_blocks_physical_attacks() {
    for magic in [true, false] {
        let mut scene = attacking_scene();
        scene
            .mobs
            .get_mut(&1)
            .unwrap()
            .combat
            .attacks
            .get_mut(&1)
            .unwrap()
            .magic = magic;
        scene.advance_mobs(1);
        let hit = scene.check_mob_touch(Duration::from_millis(400), false, true, 1, 0);
        assert_eq!(hit.is_some(), magic);
    }
}

#[test]
fn poison_status_displays_periodic_damage_until_cancelled() {
    let mut scene = scene_with_mob();
    let group = openstory_protocol::MobStatusMaskGroup::Second;
    scene.apply_mob_status(openstory_protocol::MobStatusUpdate {
        object_id: 1,
        first_mask: 0,
        second_mask: 0x200,
        entries: vec![openstory_protocol::MobStatusEntry {
            group,
            flag: 0x200,
            value: 123,
            skill_id: 2_111_003,
            duration: -1,
        }],
    });
    scene.advance_mobs(124);
    assert!(scene.damage_numbers.is_empty());
    scene.advance_mobs(1);
    assert_eq!(scene.damage_numbers.last().unwrap().digits, vec![1, 2, 3]);
    scene.cancel_mob_status(openstory_protocol::MobStatusCancel {
        object_id: 1,
        first_mask: 0,
        second_mask: 0x200,
    });
    scene.damage_numbers.clear();
    scene.advance_mobs(125);
    assert!(scene.damage_numbers.is_empty());
}

#[test]
fn monster_buffs_change_damage_and_defense_then_restore_on_cancel() {
    let mut scene = scene_with_mob();
    scene.mobs.get_mut(&1).unwrap().traits.physical_attack = 100;
    scene.mobs.get_mut(&1).unwrap().traits.physical_defense = 100.0;
    let group = openstory_protocol::MobStatusMaskGroup::Second;
    scene.apply_mob_status(openstory_protocol::MobStatusUpdate {
        object_id: 1,
        first_mask: 0,
        second_mask: 0x3000 | 0x80000,
        entries: [(0x1000, 150), (0x2000, 200), (0x80000, 1)]
            .into_iter()
            .map(|(flag, value)| openstory_protocol::MobStatusEntry {
                group,
                flag,
                value,
                skill_id: 100 | (1 << 16),
                duration: -1,
            })
            .collect(),
    });
    let traits = scene.mobs[&1].combat_traits();
    assert_eq!(traits.physical_attack, 150);
    assert_eq!(traits.physical_defense, 200.0);
    assert!(traits.magic_immune);
    scene.cancel_mob_status(openstory_protocol::MobStatusCancel {
        object_id: 1,
        first_mask: 0,
        second_mask: 0x3000 | 0x80000,
    });
    let traits = scene.mobs[&1].combat_traits();
    assert_eq!(traits.physical_attack, 100);
    assert_eq!(traits.physical_defense, 100.0);
    assert!(!traits.magic_immune);
}

#[test]
fn monster_attack_buff_uses_servers_five_hundred_percent_limit() {
    let mut scene = scene_with_mob();
    scene.mobs.get_mut(&1).unwrap().traits.physical_attack = 100;
    let group = openstory_protocol::MobStatusMaskGroup::Second;
    scene.apply_mob_status(openstory_protocol::MobStatusUpdate {
        object_id: 1,
        first_mask: 0,
        second_mask: 0x1000,
        entries: vec![openstory_protocol::MobStatusEntry {
            group,
            flag: 0x1000,
            value: 1000,
            skill_id: 100 | (1 << 16),
            duration: 5000,
        }],
    });
    assert_eq!(scene.mobs[&1].combat_traits().physical_attack, 500);
    scene.cancel_mob_status(openstory_protocol::MobStatusCancel {
        object_id: 1,
        first_mask: 0,
        second_mask: 0x1000,
    });
    assert_eq!(scene.mobs[&1].combat_traits().physical_attack, 100);
}

#[test]
fn simultaneous_mob_status_visuals_survive_hits_and_cancel_independently() {
    let mut scene = scene_with_mob();
    let group = openstory_protocol::MobStatusMaskGroup::Second;
    let frames = vec![ProjectileFrameRuntime {
        delay: Duration::from_millis(100),
        sprites: Vec::new(),
    }];
    for flag in [0x80, 0x100, 0x200, 0x10] {
        scene.apply_mob_status(openstory_protocol::MobStatusUpdate {
            object_id: 1,
            first_mask: 0,
            second_mask: flag,
            entries: vec![openstory_protocol::MobStatusEntry {
                group,
                flag,
                value: 1,
                skill_id: 2_101_005,
                duration: 5000,
            }],
        });
        scene.show_mob_skill_visual(1, frames.clone(), 2, Some((group, flag)));
    }
    assert_eq!(scene.mobs[&1].status_tint(), [0.25, 0.7, 0.25]);
    for _ in 0..40 {
        scene.show_mob_skill_visual(1, frames.clone(), 2, None);
    }
    assert_eq!(
        scene.mobs[&1]
            .hit_effects
            .iter()
            .filter(|effect| effect.status.is_some())
            .count(),
        4
    );
    scene.cancel_mob_status(openstory_protocol::MobStatusCancel {
        object_id: 1,
        first_mask: 0,
        second_mask: 0x80,
    });
    scene.advance_mobs(1);
    let mob = &scene.mobs[&1];
    assert_eq!(mob.status_tint(), [0.25, 0.7, 0.5]);
    assert_eq!(
        mob.hit_effects
            .iter()
            .filter(|effect| effect.status.is_some())
            .count(),
        3
    );
    assert!(
        mob.hit_effects
            .iter()
            .all(|effect| effect.status != Some((group, 0x80)))
    );
}

#[test]
fn demon_casts_temporarily_change_opposite_element_without_extending_expiry() {
    let mut scene = scene_with_mob();
    scene.mobs.get_mut(&1).unwrap().traits.elemental_resistances = [2, 1, 0, 0, 0, 0];
    scene.apply_demon_weakness(2_121_003, &[1], Duration::from_secs(10));
    assert_eq!(
        scene.mobs[&1].combat_traits().elemental_resistances[..2],
        [2, 3]
    );
    let expiry = scene.mobs[&1].combat.demon_weakness_until[1];
    scene.apply_demon_weakness(2_121_003, &[1], Duration::from_secs(20));
    assert_eq!(scene.mobs[&1].combat.demon_weakness_until[1], expiry);
    scene.apply_demon_weakness(2_221_003, &[1], Duration::from_secs(10));
    assert_eq!(
        scene.mobs[&1].combat_traits().elemental_resistances[..2],
        [3, 3]
    );
    scene.mobs.get_mut(&1).unwrap().combat.demon_weakness_until = [Some(Instant::now()); 2];
    assert_eq!(
        scene.mobs[&1].combat_traits().elemental_resistances[..2],
        [2, 1]
    );
}

#[test]
fn mage_and_bowman_freeze_sources_remain_frozen_until_server_cancels() {
    let group = openstory_protocol::MobStatusMaskGroup::Second;
    for skill_id in [
        2_201_004, 2_211_002, 2_211_006, 2_221_007, 2_221_003, 2_121_003, 2_121_006, 2_121_005,
        3_211_003, 3_221_005,
    ] {
        let mut scene = scene_with_mob();
        let demon = matches!(skill_id, 2_121_003 | 2_221_003);
        let flags = if demon {
            vec![0x100, 0x200]
        } else {
            vec![0x100]
        };
        scene.apply_mob_status(openstory_protocol::MobStatusUpdate {
            object_id: 1,
            first_mask: 0,
            second_mask: if demon { 0x300 } else { 0x100 },
            entries: flags
                .into_iter()
                .map(|flag| openstory_protocol::MobStatusEntry {
                    group,
                    flag,
                    value: 1,
                    skill_id,
                    duration: -1,
                })
                .collect(),
        });
        scene.advance_mobs(10);
        assert!(scene.mobs[&1].is_frozen(), "skill {skill_id}");
        assert!(scene.mobs[&1].is_immobilized(), "skill {skill_id}");
        scene.cancel_mob_status(openstory_protocol::MobStatusCancel {
            object_id: 1,
            first_mask: 0,
            second_mask: 0x100,
        });
        assert!(!scene.mobs[&1].is_frozen(), "skill {skill_id}");
        if demon {
            assert!(scene.mobs[&1].statuses.contains(&(group, 0x200)));
        }
    }
}

#[test]
fn mob_buff_visuals_repeat_until_cancel_and_healing_is_shown_without_hit_reaction() {
    let mut scene = scene_with_mob();
    let status = (openstory_protocol::MobStatusMaskGroup::Second, 0x1000);
    scene.mobs.get_mut(&1).unwrap().statuses.insert(status);
    scene.show_mob_skill_visual(
        1,
        vec![ProjectileFrameRuntime {
            delay: Duration::from_millis(100),
            sprites: Vec::new(),
        }],
        2,
        Some(status),
    );
    scene.advance_mobs(100);
    assert_eq!(scene.mobs[&1].hit_effects.len(), 1);
    scene.cancel_mob_status(openstory_protocol::MobStatusCancel {
        object_id: 1,
        first_mask: 0,
        second_mask: 0x1000,
    });
    scene.advance_mobs(1);
    assert!(scene.mobs[&1].hit_effects.is_empty());
    scene.show_mob_damage(openstory_protocol::MobDamage {
        object_id: 1,
        damage: -1234,
    });
    let number = scene.damage_numbers.last().unwrap();
    assert!(number.heal);
    assert!(!number.miss);
    assert_eq!(number.digits, vec![1, 2, 3, 4]);
    assert_eq!(scene.mobs[&1].motion, MobMotion::Stand);
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR"]
fn mob_magic_nx_attack_definitions_have_authored_ranges_timings_and_hit_art() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&data_dir).join("Mob.nx")).unwrap();
    for (id, delay) in [(9_300_012, 1155), (8_140_200, 480)] {
        let mut sprites = Vec::new();
        let attacks =
            append_mob_attack_assets(&mut sprites, &archive, id, &mut MapArtCache::default())
                .unwrap();
        let (_, attack, hit) = attacks.iter().find(|(index, _, _)| *index == 1).unwrap();
        assert!(attack.magic);
        assert_eq!(attack.delay, Duration::from_millis(delay));
        assert!(!hit.hit.is_empty());
        assert!(!sprites.is_empty());
        match (id, attack.range) {
            (9_300_012, MobAttackRange::Rect(-320.0, -210.0, 110.0, 0.0)) => {}
            (8_140_200, MobAttackRange::Circle(-6.0, -33.0, 250.0)) => {}
            _ => panic!("unexpected authored range for mob {id}"),
        }
    }
}

#[test]
fn mob_projectile_cannot_hit_outside_its_authored_range() {
    let mut scene = attacking_scene();
    scene.player.y = -476.0;
    let mob = scene.mobs.get_mut(&1).unwrap();
    mob.combat.attacks.get_mut(&1).unwrap().ball_frames = vec![ProjectileFrameRuntime {
        delay: Duration::from_millis(100),
        sprites: Vec::new(),
    }];
    mob.schedule_attack(1);
    scene.prepare_mob_attack_visuals();
    assert_eq!(scene.projectiles.len(), 1);
    assert!(
        scene
            .check_mob_touch(Duration::from_secs(10), false, false, 1, 0)
            .is_none()
    );
}

#[test]
fn projectiles_extend_impact_time_and_mob_attack_up_applies_to_override_damage() {
    let mut scene = attacking_scene();
    let mob = scene.mobs.get_mut(&1).unwrap();
    mob.combat.attacks.get_mut(&1).unwrap().ball_frames = vec![ProjectileFrameRuntime {
        delay: Duration::from_millis(100),
        sprites: Vec::new(),
    }];
    mob.combat.attacks.get_mut(&1).unwrap().damage = Some(200);
    mob.statuses
        .insert((openstory_protocol::MobStatusMaskGroup::Second, 0x4000));
    mob.combat.status_values.insert(
        (openstory_protocol::MobStatusMaskGroup::Second, 0x4000),
        150,
    );
    scene.advance_mobs(1);
    assert_eq!(scene.projectiles.len(), 1);
    assert!(
        scene
            .check_mob_touch(Duration::from_millis(400), false, false, 1, 0)
            .is_none()
    );
    let hit = scene
        .check_mob_touch(Duration::from_secs(1), false, false, 1, 0)
        .unwrap();
    assert!((240..=300).contains(&hit.damage));
}

#[test]
fn disease_visuals_loop_and_remote_cancellation_is_specific_to_the_disease() {
    let mut scene = scene_with_mob();
    scene.show_character_skill_effect(
        None,
        vec![CharacterSkillEffectAnimation {
            z: 1,
            flip_with_facing: false,
            frames: vec![ProjectileFrameRuntime {
                delay: Duration::from_millis(100),
                sprites: Vec::new(),
            }],
        }],
        1.0,
    );
    scene.character_effects[0].disease = Some((120, 1));
    scene.advance_character_effects(100);
    assert_eq!(scene.character_effects.len(), 1);
    assert!(mob_disease_cancelled(120, 0, 0x0008_0000_0000_0000));
    assert!(!mob_disease_cancelled(123, 0, 0x0008_0000_0000_0000));
    assert!(mob_disease_cancelled(126, 0x0000_0800_0000_0000, 0));
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews monster magic screenshots"]
fn render_mob_magic_previews() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = |name| NxArchive::open(Path::new(&data_dir).join(name)).unwrap();
    let mobs = archive("Mob.nx");
    let skills = archive("Skill.nx");
    let effects = archive("Effect.nx");
    let maps = archive("Map.nx");
    let characters = archive("Character.nx");
    let font = load_system_font().unwrap();
    let mut background = load_map_scene(&maps, None, 100_000_000, 0, None, &font, 1024.0)
        .unwrap()
        .sprites;
    background.retain(|sprite| sprite.texture_key != "label:15:Map 100000000");
    append_character_preview(
        &mut background,
        &characters,
        &preview_character().look,
        512.0,
        GAMEPLAY_CAMERA_CENTER_Y,
        1.0,
        true,
        &mut MapArtCache::default(),
    )
    .unwrap();
    let output = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews");
    fs::create_dir_all(&output).unwrap();
    for (name, id, motion) in [
        ("mob-magic-buff", 5_130_101, MobMotion::Skill(1)),
        ("mob-magic-impact", 9_300_012, MobMotion::Attack(1)),
        ("mob-magic-projectile", 3_220_000, MobMotion::Attack(2)),
        ("mob-magic-heal", 5_130_101, MobMotion::Stand),
        ("mob-magic-area", 7_220_005, MobMotion::Attack(1)),
        ("armor-crash-impact", 5_130_101, MobMotion::Stand),
        ("magic-crash-impact", 5_130_101, MobMotion::Stand),
        ("shout-stun", 5_130_101, MobMotion::Stand),
        ("freeze-and-darkness", 5_130_101, MobMotion::Stand),
        ("blind-darkness", 5_130_101, MobMotion::Stand),
        ("monster-seal", 5_130_101, MobMotion::Stand),
        ("monster-shadow-web", 5_130_101, MobMotion::Stand),
        ("monster-threaten", 5_130_101, MobMotion::Stand),
        ("monster-doom", 5_130_101, MobMotion::Stand),
    ] {
        let mut art = Vec::new();
        let mut cache = MapArtCache::default();
        let (frames, no_flip, faces_right, traits, actions) =
            append_mob_animations(&mut art, &mobs, id, &mut cache).unwrap();
        let attacks = append_mob_attack_assets(&mut art, &mobs, id, &mut cache).unwrap();
        let mut scene = scene_with_mob();
        let draws: Vec<_> = art.iter().enumerate().map(|(i, s)| (i, s.rect)).collect();
        let mob = scene.mobs.get_mut(&1).unwrap();
        mob.mob_id = id;
        mob.x = 180.0;
        mob.body.x = 180.0;
        mob.no_flip = no_flip;
        mob.faces_right = faces_right;
        mob.traits = traits;
        mob.traits.accuracy = 1000;
        mob.animations = mob_frames_runtime(frames, &draws);
        mob.skill_actions = actions;
        mob.motion = motion;
        mob.frame_index = if name == "mob-magic-impact" {
            11
        } else {
            3.min(mob.animations[&motion].len() - 1)
        };
        for (index, mut attack, assets) in attacks {
            attack.hit_frames = projectile_frames_runtime(assets.hit, &draws);
            attack.effect_frames = projectile_frames_runtime(assets.effect, &draws);
            attack.warning_frames = projectile_frames_runtime(assets.warning, &draws);
            attack.ball_frames = projectile_frames_runtime(assets.ball, &draws);
            attack.extra_effects = assets
                .extra
                .into_iter()
                .map(|extra| MobAttackExtraEffect {
                    frames: projectile_frames_runtime(extra.frames, &draws),
                    delay: extra.delay,
                    offset: extra.offset,
                })
                .collect();
            mob.combat.attacks.insert(index, attack);
        }
        if name == "shout-stun" {
            scene.apply_mob_status(openstory_protocol::MobStatusUpdate {
                object_id: 1,
                first_mask: 0,
                second_mask: 0x80,
                entries: vec![openstory_protocol::MobStatusEntry {
                    group: openstory_protocol::MobStatusMaskGroup::Second,
                    flag: 0x80,
                    value: 1,
                    skill_id: 1_111_008,
                    duration: 2000,
                }],
            });
            assert_eq!(scene.mobs[&1].motion, MobMotion::Hit);
        } else if name == "freeze-and-darkness" {
            let group = openstory_protocol::MobStatusMaskGroup::Second;
            for (flag, skill_id) in [(0x100, 2_201_004), (0x10, 3_221_006)] {
                scene.apply_mob_status(openstory_protocol::MobStatusUpdate {
                    object_id: 1,
                    first_mask: 0,
                    second_mask: flag,
                    entries: vec![openstory_protocol::MobStatusEntry {
                        group,
                        flag,
                        value: 1,
                        skill_id,
                        duration: -1,
                    }],
                });
            }
            let (frames, pos, repeat) =
                append_player_mob_status_impact(&mut art, &skills, 3_221_006, &mut cache)
                    .unwrap()
                    .unwrap();
            let draws: Vec<_> = art.iter().enumerate().map(|(i, s)| (i, s.rect)).collect();
            scene.show_mob_skill_visual(
                1,
                projectile_frames_runtime(frames, &draws),
                pos,
                repeat.then_some((group, 0x10)),
            );
            scene.mobs.get_mut(&1).unwrap().hit_effects[0].frame_index = 3;
        } else if name == "monster-doom" {
            let (frames, no_flip, faces_right, _, _) =
                append_mob_animations(&mut art, &mobs, 100_101, &mut cache).unwrap();
            let draws: Vec<_> = art.iter().enumerate().map(|(i, s)| (i, s.rect)).collect();
            let mob = scene.mobs.get_mut(&1).unwrap();
            mob.doom_animations = Some((
                Arc::new(mob_frames_runtime(frames, &draws)),
                no_flip,
                faces_right,
            ));
            mob.statuses
                .insert((openstory_protocol::MobStatusMaskGroup::Second, 0x10000));
        } else if matches!(
            name,
            "blind-darkness" | "monster-seal" | "monster-shadow-web" | "monster-threaten"
        ) {
            let (skill, flag) = match name {
                "blind-darkness" => (3_221_006, 0x10),
                "monster-seal" => (2_111_004, 0x400),
                "monster-shadow-web" => (4_111_003, 0x20000),
                _ => (1_201_006, 0x1),
            };
            let status = (openstory_protocol::MobStatusMaskGroup::Second, flag);
            scene.mobs.get_mut(&1).unwrap().statuses.insert(status);
            let (frames, pos, repeat) =
                append_player_mob_status_impact(&mut art, &skills, skill, &mut cache)
                    .unwrap()
                    .unwrap();
            assert!((1..=3).contains(&pos));
            assert!(frames.len() > 1);
            let draws: Vec<_> = art.iter().enumerate().map(|(i, s)| (i, s.rect)).collect();
            scene.show_mob_skill_visual(
                1,
                projectile_frames_runtime(frames, &draws),
                pos,
                repeat.then_some(status),
            );
            scene.mobs.get_mut(&1).unwrap().hit_effects[0].frame_index = 3;
        } else if name == "armor-crash-impact" || name == "magic-crash-impact" {
            let skill_id = if name == "armor-crash-impact" {
                1_111_007
            } else {
                1_211_009
            };
            let (frames, pos, repeat) =
                append_player_mob_status_impact(&mut art, &skills, skill_id, &mut cache)
                    .unwrap()
                    .unwrap();
            assert_eq!(pos, 2);
            assert!(!repeat);
            assert!(frames.len() > 1);
            let draws: Vec<_> = art.iter().enumerate().map(|(i, s)| (i, s.rect)).collect();
            scene.show_mob_skill_visual(1, projectile_frames_runtime(frames, &draws), pos, None);
            scene.mobs.get_mut(&1).unwrap().hit_effects[0].frame_index = 8;
        } else if name == "mob-magic-buff" {
            for (kind, status) in [
                ("effect", None),
                (
                    "mob",
                    Some((openstory_protocol::MobStatusMaskGroup::Second, 0x1000)),
                ),
            ] {
                let node = skills
                    .root()
                    .resolve(&format!("MobSkill.img/100/level/1/{kind}"))
                    .unwrap()
                    .unwrap();
                let frames = append_summon_frames_from_node(
                    &mut art,
                    &node,
                    &format!("preview-mob-{kind}"),
                    &mut cache,
                )
                .unwrap();
                let draws: Vec<_> = art.iter().enumerate().map(|(i, s)| (i, s.rect)).collect();
                if let Some(status) = status {
                    scene.mobs.get_mut(&1).unwrap().statuses.insert(status);
                }
                scene.show_mob_skill_visual(
                    1,
                    projectile_frames_runtime(frames, &draws),
                    integer_property(&node, "pos").unwrap_or(0) as i8,
                    status,
                );
            }
        } else if name == "mob-magic-heal" {
            scene.show_mob_damage(openstory_protocol::MobDamage {
                object_id: 1,
                damage: -1234,
            });
        } else {
            let index = if name == "mob-magic-projectile" { 2 } else { 1 };
            scene.mobs.get_mut(&1).unwrap().schedule_attack(index);
            if name == "mob-magic-area" {
                scene.mobs.get_mut(&1).unwrap().combat.attack_option = 0b00111000;
            }
            scene.prepare_mob_attack_visuals();
            if name == "mob-magic-area" {
                for effect in &mut scene.character_effects {
                    effect.frame_index = 15.min(effect.frames.len() - 1);
                }
            }
            if name == "mob-magic-projectile" {
                scene.advance_projectiles(180);
                assert!(!scene.projectiles.is_empty());
            } else if name != "mob-magic-area" {
                let hit = scene
                    .check_mob_touch(Duration::from_secs(3), false, false, 1, 0)
                    .unwrap();
                scene.show_local_player_damage(hit.damage);
                assert!(hit.damage > 0);
            }
        }
        let mut sprites = Vec::new();
        let mut emit = |index: usize, mut rect: SpriteRect, flip: bool, offset: (f32, f32)| {
            if flip {
                rect.x = 1024.0 - rect.x - rect.width;
            }
            rect.x += offset.0;
            rect.y += offset.1;
            let source = &art[index];
            let mut pixels = source.pixels.to_vec();
            if flip {
                let stride = source.texture_width as usize * 4;
                for row in pixels.chunks_exact_mut(stride) {
                    for x in 0..source.texture_width as usize / 2 {
                        for c in 0..4 {
                            row.swap(x * 4 + c, stride - 4 - x * 4 + c);
                        }
                    }
                }
            }
            sprites.push(DecodedSprite {
                texture_key: source.texture_key.clone(),
                rect,
                depth_order: source.depth_order,
                texture_width: source.texture_width,
                texture_height: source.texture_height,
                pixels: Arc::from(pixels),
            });
        };
        let mob = &scene.mobs[&1];
        let (frame, no_flip, faces_right) = mob.display_frame().unwrap();
        for &(index, rect) in &frame.sprites {
            emit(
                index,
                rect,
                !no_flip && mob.server_flip != faces_right,
                (mob.x as f32, mob.y as f32),
            );
        }
        for effect in &mob.hit_effects {
            if !effect.remaining.is_zero() {
                continue;
            }
            for &(index, rect) in &effect.frames[effect.frame_index].sprites {
                emit(
                    index,
                    rect,
                    effect.flip_x,
                    (
                        mob.x as f32 + effect.anchor_x,
                        mob.y as f32 + effect.anchor_y,
                    ),
                );
            }
        }
        for effect in &scene.character_effects {
            if !effect.remaining.is_zero() {
                continue;
            }
            for &(index, rect) in &effect.frames[effect.frame_index].sprites {
                emit(
                    index,
                    rect,
                    false,
                    effect
                        .point_position
                        .map(|(x, y)| (x as f32, y as f32))
                        .unwrap_or((0.0, 0.0)),
                );
            }
        }
        for projectile in &scene.projectiles {
            for &(index, mut rect) in &projectile.frames[projectile.frame_index].sprites {
                rect.x += 512.0;
                rect.y += GAMEPLAY_CAMERA_CENTER_Y;
                emit(
                    index,
                    rect,
                    projectile.flip_x(),
                    (projectile.x as f32, projectile.y as f32),
                );
            }
        }
        drop(emit);
        if matches!(name, "shout-stun" | "freeze-and-darkness") {
            let mob = &scene.mobs[&1];
            let tint = mob.status_tint();
            let count = mob.animations[&mob.motion][mob.frame_index].sprites.len();
            for sprite in sprites.iter_mut().take(count) {
                for pixel in Arc::make_mut(&mut sprite.pixels).chunks_exact_mut(4) {
                    for channel in 0..3 {
                        pixel[channel] = (f32::from(pixel[channel]) * tint[2 - channel]) as u8;
                    }
                }
            }
        }
        let mut pixels = compose_scene(&background, CANVAS_WIDTH, CANVAS_HEIGHT);
        for sprite in &sprites {
            composite_sprite(&mut pixels, CANVAS_WIDTH, CANVAS_HEIGHT, sprite);
        }
        let mut glyph_art = Vec::new();
        for state in [
            "NoRed1",
            "NoRed0",
            "NoCri1",
            "NoCri0",
            "NoBlue1",
            "NoBlue0",
            "NoViolet1",
            "NoViolet0",
        ] {
            for digit in 0..10 {
                append_sprite(
                    &mut glyph_art,
                    &effects,
                    &format!("BasicEff.img/{state}/{digit}"),
                    0.0,
                    0.0,
                    1.0,
                )
                .unwrap();
            }
        }
        let glyphs: Vec<_> = glyph_art
            .iter()
            .enumerate()
            .map(|(i, s)| DamageGlyph {
                uv: [i as f32, 0.0, 0.0, 0.0],
                width: s.rect.width,
                height: s.rect.height,
                origin_x: -s.rect.x,
                origin_y: -s.rect.y,
            })
            .collect();
        for number in &scene.damage_numbers {
            for_each_damage_glyph(number, scene.camera_offset, &glyphs, |glyph, x, y, _| {
                let source = &glyph_art[glyph.uv[0] as usize];
                let sprite = DecodedSprite {
                    texture_key: source.texture_key.clone(),
                    rect: SpriteRect {
                        x,
                        y,
                        ..source.rect
                    },
                    depth_order: source.depth_order,
                    texture_width: source.texture_width,
                    texture_height: source.texture_height,
                    pixels: Arc::clone(&source.pixels),
                };
                composite_sprite(&mut pixels, CANVAS_WIDTH, CANVAS_HEIGHT, &sprite);
            });
        }
        for (width, height) in PREVIEW_SIZES {
            write_png(
                &output.join(format!("{name}-{width}x{height}.png")),
                width,
                height,
                &scale_to_viewport(&pixels, width, height),
            )
            .unwrap();
        }
    }
}

#[test]
fn monster_immunity_limits_only_the_matching_attack_type() {
    let mut scene = scene_with_mob();
    let mut traits = scene.mobs[&1].traits;
    traits.weapon_immune = true;
    let mut attack = BasicAttackStats {
        physical_basis: None,
        is_skill: false,
        weapon_type: 130,
        attack_type: openstory_protocol::AttackType::Close,
        projectile_id: None,
        attack_class: 0,
        speed: 6,
        level: 1,
        minimum_damage: 100.0,
        maximum_damage: 100.0,
        magic_total: 100,
        total_intelligence: 100,
        total_luck: 0,
        total_weapon_attack: 0,
        magic_damage: false,
        element: None,
        skill_damage_multiplier: 1.0,
        fixed_damage: Some(100),
        accuracy: 100,
        critical: 0.0,
        critical_minimum_multiplier: 1.5,
        critical_multiplier: 1.5,
    };
    assert_eq!(basic_attack_damage(&mut scene, attack, traits), (1, false));
    attack.magic_damage = true;
    assert_eq!(
        basic_attack_damage(&mut scene, attack, traits),
        (100, false)
    );
    traits.magic_immune = true;
    assert_eq!(basic_attack_damage(&mut scene, attack, traits), (1, false));
    traits.magic_immune = false;
    traits.weapon_immune = false;
    assert_eq!(
        basic_attack_damage(&mut scene, attack, traits),
        (100, false)
    );
}

#[test]
fn monster_attacks_require_the_server_reported_mp_cost() {
    let mut scene = attacking_scene();
    scene
        .mobs
        .get_mut(&1)
        .unwrap()
        .combat
        .attacks
        .get_mut(&1)
        .unwrap()
        .mp_cost = 5;
    assert!(
        scene
            .apply_mob_movement_response(openstory_protocol::MobMovementResponse {
                object_id: 1,
                move_id: 1,
                use_skills: false,
                current_mp: 4,
                skill_id: 0,
                skill_level: 0,
            })
            .is_none()
    );
    scene.advance_mobs(1);
    assert_eq!(scene.mobs[&1].motion, MobMotion::Stand);
    scene.mobs.get_mut(&1).unwrap().combat.current_mp = Some(5);
    scene.advance_mobs(1);
    assert_eq!(scene.mobs[&1].motion, MobMotion::Attack(1));
    assert_eq!(scene.mobs[&1].combat.current_mp, Some(0));
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR"]
fn mob_magic_damage_uses_mdef_instead_of_wdef_and_preserves_misses() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let characters = NxArchive::open(Path::new(&data_dir).join("Character.nx")).unwrap();
    let mut character = preview_character();
    character.look.equips.clear();
    let buffs = CharacterBuffs::default();
    let forced = ForcedEquipmentStats {
        weapon_defense: Some(100),
        magic_defense: Some(0),
        ..Default::default()
    };
    let damage = |magic, power| {
        calculate_player_mob_damage(
            magic,
            &character,
            None,
            f64::from(power),
            &characters,
            &buffs,
            &forced,
        )
    };
    assert_eq!(damage(true, 100), 99);
    assert_eq!(damage(false, 100), 24);
    assert_eq!(damage(true, 0), 0);
}

#[test]
fn delayed_mob_cast_effects_do_not_advance_animation_during_the_delay() {
    let mut scene = scene_with_mob();
    scene.show_mob_skill_visual(
        1,
        vec![ProjectileFrameRuntime {
            delay: Duration::from_millis(20),
            sprites: Vec::new(),
        }],
        0,
        None,
    );
    scene.mobs.get_mut(&1).unwrap().hit_effects[0].remaining = Duration::from_millis(12);
    scene.advance_mobs(2);
    assert_eq!(
        scene.mobs[&1].hit_effects[0].elapsed,
        Duration::from_millis(4)
    );
    scene.advance_mobs(2);
    assert!(scene.mobs[&1].hit_effects.is_empty());
}

#[test]
fn threaten_marks_mob_as_debuffed_until_status_cancellation() {
    let mut scene = scene_with_mob();
    let group = openstory_protocol::MobStatusMaskGroup::Second;
    scene.apply_mob_status(openstory_protocol::MobStatusUpdate {
        object_id: 1,
        first_mask: 0,
        second_mask: 0x3,
        entries: vec![
            openstory_protocol::MobStatusEntry {
                group,
                flag: 0x1,
                value: -10,
                skill_id: 1_201_006,
                duration: 10_000,
            },
            openstory_protocol::MobStatusEntry {
                group,
                flag: 0x2,
                value: -10,
                skill_id: 1_201_006,
                duration: 10_000,
            },
        ],
    });
    assert_eq!(scene.mobs[&1].status_tint(), [1.0, 0.55, 0.55]);
    assert_eq!(scene.mobs[&1].buffed_attack_power(200, false), 180);
    assert_eq!(scene.mobs[&1].buffed_attack_power(200, true), 200);

    scene.cancel_mob_status(openstory_protocol::MobStatusCancel {
        object_id: 1,
        first_mask: 0,
        second_mask: 0x3,
    });
    assert_eq!(scene.mobs[&1].status_tint(), [1.0, 1.0, 1.0]);
}

#[test]
fn doom_neutralizes_elemental_resistances_until_cancelled() {
    let mut scene = scene_with_mob();
    scene.mobs.get_mut(&1).unwrap().traits.elemental_resistances = [1, 2, 3, 0, 1, 2];
    let snail_frame = MobFrameRuntime {
        delay: Duration::from_millis(100),
        head_offset: None,
        sprites: vec![(
            55,
            scene.mobs[&1].animations[&MobMotion::Stand][0].sprites[0].1,
        )],
    };
    scene.mobs.get_mut(&1).unwrap().doom_animations = Some((
        Arc::new(HashMap::from([(MobMotion::Stand, vec![snail_frame])])),
        false,
        false,
    ));
    let group = openstory_protocol::MobStatusMaskGroup::Second;
    scene.apply_mob_status(openstory_protocol::MobStatusUpdate {
        object_id: 1,
        first_mask: 0,
        second_mask: 0x10000,
        entries: vec![openstory_protocol::MobStatusEntry {
            group,
            flag: 0x10000,
            value: 1,
            skill_id: 2_311_005,
            duration: 5000,
        }],
    });
    assert_eq!(scene.mobs[&1].combat_traits().elemental_resistances, [0; 6]);
    assert_eq!(scene.mobs[&1].display_frame().unwrap().0.sprites[0].0, 55);
    scene.cancel_mob_status(openstory_protocol::MobStatusCancel {
        object_id: 1,
        first_mask: 0,
        second_mask: 0x10000,
    });
    assert_eq!(
        scene.mobs[&1].combat_traits().elemental_resistances,
        [1, 2, 3, 0, 1, 2]
    );
    assert_eq!(scene.mobs[&1].display_frame().unwrap().0.sprites[0].0, 0);
}

#[test]
fn doom_uses_snail_attack_and_speed_until_the_server_cancels_it() {
    let mut scene = attacking_scene();
    let mob = scene.mobs.get_mut(&1).unwrap();
    mob.traits.physical_attack = 250;
    mob.traits.speed = 0.2;
    mob.traits.body_attack = false;
    mob.x = 0.0;
    mob.body.x = 0.0;
    let mut snail = mob.traits;
    snail.physical_attack = 17;
    snail.magic_attack = 0;
    snail.speed = 0.05;
    snail.fly_speed = 0.025;
    snail.body_attack = true;
    mob.combat.doom_traits = Some(snail);
    mob.schedule_attack(1);
    let group = openstory_protocol::MobStatusMaskGroup::Second;
    scene.apply_mob_status(openstory_protocol::MobStatusUpdate {
        object_id: 1,
        first_mask: 0,
        second_mask: 0x10000,
        entries: vec![openstory_protocol::MobStatusEntry {
            group,
            flag: 0x10000,
            value: 1,
            skill_id: 2_311_005,
            duration: 5000,
        }],
    });
    let mob = &scene.mobs[&1];
    assert!(mob.combat.pending_attack.is_none());
    let traits = mob.combat_traits();
    assert_eq!(traits.physical_attack, 17);
    assert_eq!(traits.speed, 0.05);
    assert!(traits.body_attack);
    assert!(mob.prevents_mob_skills());
    scene.advance_mobs(1);
    assert!(scene.mobs[&1].combat.pending_attack.is_none());
    let contact = scene
        .check_mob_touch(Duration::ZERO, false, false, 1, 0)
        .unwrap();
    assert_eq!(contact.attack_index, None);
    assert_eq!(contact.raw_damage, 17.0);
    scene.cancel_mob_status(openstory_protocol::MobStatusCancel {
        object_id: 1,
        first_mask: 0,
        second_mask: 0x10000,
    });
    let traits = scene.mobs[&1].combat_traits();
    assert_eq!(traits.physical_attack, 250);
    assert_eq!(traits.speed, 0.2);
    assert!(!traits.body_attack);
}

#[test]
fn doom_slows_controlled_monster_movement() {
    let distance = |doomed: bool| {
        let mut scene = scene_with_mob();
        scene.footholds = Some(
            FootholdTree::new(vec![Foothold {
                id: 1,
                previous: 0,
                next: 0,
                layer: 1,
                x1: -1000,
                y1: 0,
                x2: 1000,
                y2: 0,
            }])
            .unwrap()
            .into(),
        );
        let mob = scene.mobs.get_mut(&1).unwrap();
        mob.control_mode = 1;
        mob.traits.can_move = true;
        mob.traits.speed = 0.2;
        mob.server_flip = true;
        mob.body.foothold_id = 1;
        mob.body.on_ground = true;
        mob.motion = MobMotion::Move;
        mob.animations.insert(
            MobMotion::Move,
            vec![MobFrameRuntime {
                delay: Duration::from_secs(10),
                head_offset: None,
                sprites: Vec::new(),
            }],
        );
        let mut snail = mob.traits;
        snail.speed = 0.05;
        mob.combat.doom_traits = Some(snail);
        if doomed {
            mob.statuses
                .insert((openstory_protocol::MobStatusMaskGroup::Second, 0x10000));
        }
        scene.advance_mobs(40);
        scene.mobs[&1].x - 100.0
    };
    let normal = distance(false);
    let doomed = distance(true);
    assert!(
        doomed > 0.0 && doomed < normal,
        "normal={normal}, doomed={doomed}"
    );
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks Doom's blue snail values"]
fn doom_uses_blue_snail_nx_stats() {
    let directory = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&directory).join("Mob.nx")).unwrap();
    let (_, _, _, traits, _) = append_mob_animations(
        &mut Vec::new(),
        &archive,
        100_101,
        &mut MapArtCache::default(),
    )
    .unwrap();
    assert_eq!(traits.physical_attack, 17);
    assert_eq!(traits.speed, 0.05);
    assert!(traits.body_attack);
}

#[test]
fn seal_blocks_monster_skills_until_cancelled() {
    for flag in [0x400, 0x0400_0000] {
        let mut scene = scene_with_mob();
        let mob = scene.mobs.get_mut(&1).unwrap();
        mob.control_mode = 1;
        mob.skill_actions.insert((100, 1), (1, 84));
        let group = openstory_protocol::MobStatusMaskGroup::Second;
        scene.apply_mob_status(openstory_protocol::MobStatusUpdate {
            object_id: 1,
            first_mask: 0,
            second_mask: flag,
            entries: vec![openstory_protocol::MobStatusEntry {
                group,
                flag,
                value: 1,
                skill_id: 2_111_004,
                duration: 5000,
            }],
        });
        let response = || openstory_protocol::MobMovementResponse {
            object_id: 1,
            move_id: 1,
            use_skills: true,
            current_mp: 100,
            skill_id: 100,
            skill_level: 1,
        };
        assert!(scene.apply_mob_movement_response(response()).is_none());
        scene.cancel_mob_status(openstory_protocol::MobStatusCancel {
            object_id: 1,
            first_mask: 0,
            second_mask: flag,
        });
        assert!(scene.apply_mob_movement_response(response()).is_some());
    }
}

#[test]
fn neutralised_and_hypnotised_monsters_cannot_damage_player() {
    for (group, flag) in [
        (openstory_protocol::MobStatusMaskGroup::First, 0x2),
        (openstory_protocol::MobStatusMaskGroup::Second, 0x1000_0000),
    ] {
        for cast in [false, true] {
            let mut scene = if cast {
                attacking_scene()
            } else {
                scene_with_mob()
            };
            let mob = scene.mobs.get_mut(&1).unwrap();
            mob.traits.body_attack = true;
            mob.traits.accuracy = 100;
            mob.x = 0.0;
            mob.body.x = 0.0;
            if cast {
                scene.advance_mobs(1);
            }
            scene.apply_mob_status(openstory_protocol::MobStatusUpdate {
                object_id: 1,
                first_mask: if group == openstory_protocol::MobStatusMaskGroup::First {
                    flag
                } else {
                    0
                },
                second_mask: if group == openstory_protocol::MobStatusMaskGroup::Second {
                    flag
                } else {
                    0
                },
                entries: vec![openstory_protocol::MobStatusEntry {
                    group,
                    flag,
                    value: 1,
                    skill_id: 1,
                    duration: 5000,
                }],
            });
            assert!(
                scene
                    .check_mob_touch(Duration::from_millis(400), false, false, 1, 1)
                    .is_none()
            );
            scene.cancel_mob_status(openstory_protocol::MobStatusCancel {
                object_id: 1,
                first_mask: if group == openstory_protocol::MobStatusMaskGroup::First {
                    flag
                } else {
                    0
                },
                second_mask: if group == openstory_protocol::MobStatusMaskGroup::Second {
                    flag
                } else {
                    0
                },
            });
            if cast {
                scene.mobs.get_mut(&1).unwrap().schedule_attack(1);
            }
            assert!(
                scene
                    .check_mob_touch(Duration::from_millis(400), false, false, 1, 1)
                    .is_some()
            );
        }
    }
}

#[test]
fn blind_reduces_accuracy_by_percentage_until_cancelled() {
    let mut scene = scene_with_mob();
    scene.mobs.get_mut(&1).unwrap().traits.accuracy = 137;
    let group = openstory_protocol::MobStatusMaskGroup::Second;
    let mut entry = openstory_protocol::MobStatusEntry {
        group,
        flag: 0x10,
        value: 30,
        skill_id: 3_221_006,
        duration: 5000,
    };
    let update = |entry: openstory_protocol::MobStatusEntry| openstory_protocol::MobStatusUpdate {
        object_id: 1,
        first_mask: 0,
        second_mask: entry.flag,
        entries: vec![entry],
    };
    scene.apply_mob_status(update(entry.clone()));
    assert_eq!(scene.mobs[&1].combat_traits().accuracy, 95);
    scene.cancel_mob_status(openstory_protocol::MobStatusCancel {
        object_id: 1,
        first_mask: 0,
        second_mask: 0x10,
    });
    assert_eq!(scene.mobs[&1].combat_traits().accuracy, 137);

    // Other accuracy statuses retain their ordinary additive interpretation.
    entry.skill_id = 100 | (1 << 16);
    entry.value = 20;
    scene.apply_mob_status(update(entry.clone()));
    assert_eq!(scene.mobs[&1].combat_traits().accuracy, 157);
    // Some servers send a dedicated Blind flag alongside a separate accuracy buff.
    entry.flag = 0x0200_0000;
    entry.skill_id = 3_221_006;
    entry.value = 30;
    scene.apply_mob_status(update(entry.clone()));
    assert_eq!(scene.mobs[&1].combat_traits().accuracy, 109);
    entry.value = 120;
    scene.apply_mob_status(update(entry.clone()));
    assert_eq!(scene.mobs[&1].combat_traits().accuracy, 0);
    entry.value = -5;
    scene.apply_mob_status(update(entry));
    assert_eq!(scene.mobs[&1].combat_traits().accuracy, 157);
}

#[test]
fn blind_accuracy_affects_contact_and_cast_attacks() {
    for cast_attack in [false, true] {
        for blinded in [false, true] {
            let mut scene = if cast_attack {
                attacking_scene()
            } else {
                scene_with_mob()
            };
            let mob = scene.mobs.get_mut(&1).unwrap();
            mob.traits.accuracy = 100;
            mob.traits.physical_attack = 100;
            if !cast_attack {
                mob.traits.body_attack = true;
                mob.x = 0.0;
                mob.body.x = 0.0;
            }
            if blinded {
                scene.apply_mob_status(openstory_protocol::MobStatusUpdate {
                    object_id: 1,
                    first_mask: 0,
                    second_mask: 0x10,
                    entries: vec![openstory_protocol::MobStatusEntry {
                        group: openstory_protocol::MobStatusMaskGroup::Second,
                        flag: 0x10,
                        value: 100,
                        skill_id: 3_221_006,
                        duration: 5000,
                    }],
                });
            }
            if cast_attack {
                scene.advance_mobs(1);
            }
            let attack = scene
                .check_mob_touch(Duration::from_millis(400), false, false, 1, 1)
                .unwrap();
            assert_eq!(attack.attack_index.is_some(), cast_attack);
            assert_eq!(attack.damage == 0, blinded);
        }
    }
}

#[test]
fn fire_charge_burn_uses_fire_visual_until_replaced_or_cancelled() {
    let group = openstory_protocol::MobStatusMaskGroup::Second;
    let mut entry = openstory_protocol::MobStatusEntry {
        group,
        flag: 0x200,
        value: 20,
        skill_id: 1_211_003,
        duration: 4000,
    };
    let mut scene = scene_with_mob();
    for source in [1_211_003, 1_211_004] {
        entry.skill_id = source;
        assert_eq!(
            player_mob_status_visual(&entry),
            Some((12_111_005, Some((group, 0x200))))
        );
        scene.apply_mob_status(openstory_protocol::MobStatusUpdate {
            object_id: 1,
            first_mask: 0,
            second_mask: 0x200,
            entries: vec![entry.clone()],
        });
        assert_eq!(scene.mobs[&1].status_tint(), [1.0, 0.7, 0.45]);
    }
    scene.show_mob_skill_visual(
        1,
        vec![ProjectileFrameRuntime {
            delay: Duration::from_millis(100),
            sprites: Vec::new(),
        }],
        2,
        Some((group, 0x200)),
    );
    entry.skill_id = 2_101_005;
    scene.apply_mob_status(openstory_protocol::MobStatusUpdate {
        object_id: 1,
        first_mask: 0,
        second_mask: 0x200,
        entries: vec![entry.clone()],
    });
    assert!(scene.mobs[&1].hit_effects.is_empty());
    assert_eq!(scene.mobs[&1].status_tint(), [0.5, 1.0, 0.5]);
    assert_eq!(player_mob_status_visual(&entry).unwrap().0, 2_101_005);
    entry.skill_id = 1_211_003;
    entry.flag = 0x80;
    assert_eq!(player_mob_status_visual(&entry).unwrap().0, 1_211_003);
    scene.cancel_mob_status(openstory_protocol::MobStatusCancel {
        object_id: 1,
        first_mask: 0,
        second_mask: 0x200,
    });
    assert_eq!(scene.mobs[&1].status_tint(), [1.0, 1.0, 1.0]);
}

#[test]
fn blind_visual_tracks_the_server_status_and_source() {
    let group = openstory_protocol::MobStatusMaskGroup::Second;
    let mut entry = openstory_protocol::MobStatusEntry {
        group,
        flag: 0x10,
        value: 10,
        skill_id: 3_221_006,
        duration: 5000,
    };
    assert_eq!(
        player_mob_status_visual(&entry),
        Some((3_221_006, Some((group, 0x10))))
    );
    entry.flag = 0x0200_0000;
    assert_eq!(
        player_mob_status_visual(&entry),
        Some((3_221_006, Some((group, entry.flag))))
    );
    entry.group = openstory_protocol::MobStatusMaskGroup::First;
    assert_eq!(
        player_mob_status_visual(&entry),
        Some((3_221_006, Some((entry.group, entry.flag))))
    );
    entry.group = group;
    entry.flag = 0x10;
    entry.skill_id = 42;
    assert_eq!(player_mob_status_visual(&entry), None);

    let mut scene = scene_with_mob();
    entry.skill_id = 3_221_006;
    scene.apply_mob_status(openstory_protocol::MobStatusUpdate {
        object_id: 1,
        first_mask: 0,
        second_mask: entry.flag,
        entries: vec![entry.clone()],
    });
    let frame = ProjectileFrameRuntime {
        delay: Duration::from_millis(100),
        sprites: Vec::new(),
    };
    scene.show_mob_skill_visual(1, vec![frame.clone()], 2, Some((group, 0x10)));
    for _ in 0..5 {
        scene.advance_mobs(100);
    }
    assert_eq!(scene.mobs[&1].hit_effects.len(), 1);
    entry.skill_id = 42;
    scene.apply_mob_status(openstory_protocol::MobStatusUpdate {
        object_id: 1,
        first_mask: 0,
        second_mask: entry.flag,
        entries: vec![entry.clone()],
    });
    assert!(scene.mobs[&1].hit_effects.is_empty());
    entry.skill_id = 3_221_006;
    scene.apply_mob_status(openstory_protocol::MobStatusUpdate {
        object_id: 1,
        first_mask: 0,
        second_mask: entry.flag,
        entries: vec![entry],
    });
    scene.show_mob_skill_visual(1, vec![frame], 2, Some((group, 0x10)));
    scene.cancel_mob_status(openstory_protocol::MobStatusCancel {
        object_id: 1,
        first_mask: 0,
        second_mask: 0x10,
    });
    scene.advance_mobs(1);
    assert!(scene.mobs[&1].hit_effects.is_empty());
}

#[test]
fn player_status_visuals_distinguish_monster_skill_sources() {
    let mut entry = openstory_protocol::MobStatusEntry {
        group: openstory_protocol::MobStatusMaskGroup::Second,
        flag: 0x0400_0000,
        value: 1,
        skill_id: 1_111_007,
        duration: 0,
    };
    for skill in [1_111_007, 1_211_009, 1_311_007, 2_111_004, 4_111_003] {
        entry.skill_id = skill;
        assert_eq!(
            player_mob_status_visual(&entry),
            Some((skill, Some((entry.group, entry.flag))))
        );
    }
    entry.skill_id = 100 | (1 << 16);
    assert_eq!(player_mob_status_visual(&entry), None);

    let mut scene = scene_with_mob();
    scene.show_mob_skill_visual(
        1,
        vec![ProjectileFrameRuntime {
            delay: Duration::from_millis(100),
            sprites: Vec::new(),
        }],
        2,
        None,
    );
    assert_eq!(scene.mobs[&1].hit_effects.len(), 1);
    scene.advance_mobs(100);
    assert!(scene.mobs[&1].hit_effects.is_empty());
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR"]
fn mob_projectile_frames_use_the_live_projectile_renderers_local_coordinates() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let mobs = NxArchive::open(Path::new(&data_dir).join("Mob.nx")).unwrap();
    let mut art = Vec::new();
    let attacks =
        append_mob_attack_assets(&mut art, &mobs, 3_220_000, &mut MapArtCache::default()).unwrap();
    let (_, _, frames) = attacks.iter().find(|(index, _, _)| *index == 2).unwrap();
    assert!(!frames.ball.is_empty());
    for frame in &frames.ball {
        for sprite in &art[frame.sprites.clone()] {
            assert!(sprite.rect.x.abs() < 200.0);
            assert!(sprite.rect.y.abs() < 200.0);
        }
    }
}

#[test]
fn multi_area_attacks_use_the_same_option_mask_for_warning_and_damage_zones() {
    let range = MobAttackRange::Areas {
        bounds: [-40.0, -200.0, 40.0, 0.0],
        start: -2,
        count: 5,
        attack_count: 2,
    };
    assert!(range.overlaps_selected((0.0, 0.0), false, (-80.0, 0.0), 0b00010));
    assert!(!range.overlaps_selected((0.0, 0.0), false, (80.0, 0.0), 0b00010));
    assert!(range.overlaps_selected((0.0, 0.0), true, (80.0, 0.0), 0b00010));
    let mut scene = attacking_scene();
    scene
        .mobs
        .get_mut(&1)
        .unwrap()
        .combat
        .attacks
        .get_mut(&1)
        .unwrap()
        .range = range;
    let packets = scene.advance_mobs(1);
    let mask = scene.mobs[&1].combat.attack_option;
    assert_eq!(mask.count_ones(), 2);
    assert_eq!(
        i16::from_le_bytes([packets[0][12], packets[0][13]]) as u16,
        mask
    );
    let selected = mask.trailing_zeros() as u8;
    scene.player.x = 100.0 + f64::from(i16::from(selected) - 2) * 80.0;
    let hit = scene.check_mob_touch(Duration::from_millis(400), false, false, 1, 0);
    assert!(hit.is_some());
}

#[test]
fn owned_puppet_draws_controlled_attack_and_reports_damage_once() {
    let mut scene = attacking_scene();
    scene.player.x = -1000.0;
    scene.summons.insert(
        99,
        MapSummonRuntime {
            owner_id: 42,
            skill_id: 3_111_002,
            skill_level: 1,
            x: 100.0,
            y: 0.0,
            body: PhysicsBody::new(100.0, 0.0),
            stance: 0,
            movement_type: 0,
            attacks: false,
            puppet_hit_cooldown: Duration::ZERO,
            attack_frames: Vec::new(),
            attack_hit_effects: Arc::new(Vec::new()),
            attack_projectile: Vec::new(),
            attack_spec: None,
            attack_cooldown: Duration::ZERO,
            movement_ticks: 0,
            last_sent_movement: None,
            attack_playing: false,
            frames: Vec::new(),
            frame_index: 0,
            elapsed: Duration::ZERO,
        },
    );
    scene.advance_mobs_with_owner(1, Some(42));
    assert!(matches!(scene.mobs[&1].motion, MobMotion::Attack(1)));
    assert!(
        scene
            .puppet_damage_packets(Duration::from_millis(399), Some(42))
            .is_empty()
    );
    assert!(
        scene
            .puppet_damage_packets(Duration::from_millis(400), Some(7))
            .is_empty()
    );
    let packets = scene.puppet_damage_packets(Duration::from_millis(400), Some(42));
    assert_eq!(packets.len(), 1);
    assert_eq!(
        packets[0],
        openstory_protocol::damage_summon_packet(99, 100, scene.mobs[&1].mob_id)
    );
    assert!(
        scene
            .puppet_damage_packets(Duration::from_millis(1), Some(42))
            .is_empty()
    );
    scene.check_mob_touch(Duration::from_millis(400), false, false, 1, 0);
    scene.summons.remove(&99);
    assert!(
        scene
            .puppet_damage_packets(Duration::from_secs(1), Some(42))
            .is_empty()
    );
}

#[test]
fn owned_summon_attacks_targets_once_per_cooldown_and_remote_attacks_animate() {
    let mut scene = scene_with_mob();
    let frame = ProjectileFrameRuntime {
        delay: Duration::from_millis(100),
        sprites: Vec::new(),
    };
    scene.summons.insert(
        99,
        MapSummonRuntime {
            owner_id: 42,
            skill_id: 3_111_005,
            skill_level: 1,
            x: 0.0,
            y: 0.0,
            body: PhysicsBody::new(0.0, 0.0),
            stance: 0,
            movement_type: 0,
            attacks: true,
            puppet_hit_cooldown: Duration::ZERO,
            attack_frames: vec![frame.clone(), frame.clone()],
            attack_hit_effects: Arc::new(vec![SkillHitEffectAnimation {
                pos: 0,
                z: 0,
                frames: vec![frame.clone()],
            }]),
            attack_projectile: vec![frame.clone()],
            attack_spec: Some(SummonAttackSpec {
                skill_id: 0,
                bounds: Some([-200.0, 200.0, -150.0, 150.0]),
                radius: Some(270.0),
                target_count: 1,
                hit_delay: Duration::from_millis(100),
                power: 100,
                magic: false,
                mastery: 0,
                element: None,
            }),
            attack_cooldown: Duration::ZERO,
            movement_ticks: 0,
            last_sent_movement: None,
            attack_playing: false,
            frames: vec![frame],
            frame_index: 0,
            elapsed: Duration::ZERO,
        },
    );
    let stats = BasicAttackStats {
        physical_basis: None,
        is_skill: false,
        weapon_type: 145,
        attack_type: openstory_protocol::AttackType::Ranged,
        projectile_id: None,
        attack_class: 0,
        speed: 6,
        level: 100,
        minimum_damage: 100.0,
        maximum_damage: 200.0,
        magic_total: 0,
        total_intelligence: 0,
        total_luck: 0,
        total_weapon_attack: 50,
        magic_damage: false,
        element: None,
        skill_damage_multiplier: 1.0,
        fixed_damage: None,
        accuracy: 1000,
        critical: 0.0,
        critical_minimum_multiplier: 1.5,
        critical_multiplier: 1.5,
    };
    assert!(
        scene
            .advance_owned_summon_attacks(Duration::from_millis(8), 7, 100, 123, stats)
            .is_empty()
    );
    let packets = scene.advance_owned_summon_attacks(Duration::from_millis(8), 42, 100, 123, stats);
    assert_eq!(packets.len(), 1);
    assert_eq!(&packets[0][..2], &[0xb0, 0]);
    assert!(scene.summons[&99].attack_playing);
    assert_eq!(scene.pending_mob_attack_impacts.len(), 1);
    assert_eq!(scene.pending_mob_attack_impacts[0].hit_effects.len(), 1);
    assert_eq!(scene.projectiles.len(), 1);
    assert!(
        scene
            .advance_owned_summon_attacks(Duration::from_millis(8), 42, 100, 123, stats)
            .is_empty()
    );
    scene.advance_summons(25);
    assert!(!scene.summons[&99].attack_playing);
    assert!(
        scene
            .advance_owned_summon_attacks(Duration::from_millis(1300), 42, 100, 123, stats)
            .is_empty()
    );
    assert_eq!(
        scene
            .advance_owned_summon_attacks(Duration::from_millis(200), 42, 100, 123, stats)
            .len(),
        1
    );
    scene.summons.get_mut(&99).unwrap().attack_playing = false;
    scene.apply_summon_attack(&openstory_protocol::SummonAttack {
        owner_id: 7,
        summon_object_id: 99,
        character_level: 100,
        direction: 0,
        targets: vec![],
    });
    assert!(!scene.summons[&99].attack_playing);
    scene.apply_summon_attack(&openstory_protocol::SummonAttack {
        owner_id: 42,
        summon_object_id: 99,
        character_level: 100,
        direction: 0,
        targets: vec![],
    });
    assert!(scene.summons[&99].attack_playing);
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks unarmed summon damage stats"]
fn summoned_monsters_keep_attack_stats_when_owner_has_no_weapon() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = |name: &str| NxArchive::open(Path::new(&dir).join(name)).unwrap();
    let characters = archive("Character.nx");
    let items = archive("Item.nx");
    let skills_archive = archive("Skill.nx");
    let mut character = ui_preview::preview_character();
    character.look.weapon_id = 0;
    character.look.equips.clear();
    character.stats.job = 311;
    character.stats.strength = 40;
    character.stats.dexterity = 100;
    let skills = HashMap::new();
    let buffs = CharacterBuffs::default();
    let forced = ForcedEquipmentStats::default();
    assert!(
        basic_attack_stats(
            &character,
            None,
            &characters,
            &items,
            &skills_archive,
            &skills,
            &buffs,
            &forced
        )
        .unwrap()
        .is_none()
    );
    let summon = basic_attack_stats_inner(
        &character,
        None,
        &characters,
        &items,
        &skills_archive,
        &skills,
        &buffs,
        &forced,
        true,
    )
    .unwrap()
    .unwrap();
    assert_eq!(summon.weapon_type, 130);
    assert_eq!(summon.total_weapon_attack, 14);
    assert!(summon.maximum_damage > 0.0);
    assert!(summon.magic_total > 0);
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks summon attack metadata"]
fn attacking_summon_metadata_excludes_puppets_and_reads_authored_ranges() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    let attackers = [
        2_121_005, // Elquines
        2_221_005, // Ifrit
        2_311_006, // Summon Dragon
        2_321_003, // Bahamut
        3_111_005, // Silver Hawk
        3_121_006, // Phoenix
        3_211_005, // Golden Eagle
        3_221_005, // Frostprey
        5_211_001, // Octopus
        5_211_002, // Gaviota
        5_220_002, // Wrath of the Octopi
    ];
    for id in attackers {
        let spec = summon_attack_spec(&archive, id, 1).expect("attacking summon");
        assert!(spec.radius.is_some() || spec.bounds.is_some(), "{id}");
        assert!(spec.power > 0, "{id}");
        let mut sprites = Vec::new();
        let frames =
            append_summon_attack_animation(&mut sprites, &archive, id, &mut MapArtCache::default())
                .unwrap();
        assert!(!frames.is_empty(), "missing attack animation for {id}");
        let mut idle_sprites = Vec::new();
        let idle =
            append_summon_animation(&mut idle_sprites, &archive, id, &mut MapArtCache::default())
                .unwrap();
        assert!(!idle.is_empty(), "missing idle animation for {id}");
        let ball_path = format!(
            "{:03}.img/skill/{id:07}/summon/attack1/info/ball",
            id / 10_000
        );
        if archive.root().resolve(&ball_path).unwrap().is_some() {
            let frames = append_summon_projectile_animation(
                &mut sprites,
                &archive,
                id,
                &mut MapArtCache::default(),
            )
            .unwrap();
            assert!(!frames.is_empty(), "missing projectile animation for {id}");
        }
    }
    for id in [1_321_007, 3_111_002, 3_211_002] {
        let mut sprites = Vec::new();
        let frames =
            append_summon_animation(&mut sprites, &archive, id, &mut MapArtCache::default())
                .unwrap();
        assert!(!frames.is_empty(), "missing idle animation for {id}");
        assert!(summon_attack_spec(&archive, id, 1).is_none(), "{id}");
    }
}

#[test]
fn owned_following_summons_move_and_report_while_puppets_stay_put() {
    let mut scene = scene_with_mob();
    let create = |movement_type, owner_id| MapSummonRuntime {
        owner_id,
        skill_id: 3_111_005,
        skill_level: 1,
        x: -300.0,
        y: 0.0,
        body: PhysicsBody::new(-300.0, 0.0),
        stance: 0,
        movement_type,
        attacks: true,
        puppet_hit_cooldown: Duration::ZERO,
        attack_frames: Vec::new(),
        attack_hit_effects: Arc::new(Vec::new()),
        attack_projectile: Vec::new(),
        attack_spec: None,
        attack_cooldown: Duration::ZERO,
        movement_ticks: 0,
        last_sent_movement: None,
        attack_playing: false,
        frames: Vec::new(),
        frame_index: 0,
        elapsed: Duration::ZERO,
    };
    scene.summons.insert(1, create(3, 42));
    scene.summons.insert(2, create(0, 42));
    scene.summons.insert(3, create(3, 7));
    let packets = scene.advance_owned_summon_follow(10, 42);
    assert_eq!(packets.len(), 1);
    assert_eq!(&packets[0][..2], &[0xaf, 0]);
    assert!(scene.summons[&1].x > -300.0);
    assert_eq!(scene.summons[&1].stance, 0, "right-facing owner");
    assert_eq!(scene.summons[&2].x, -300.0);
    assert_eq!(scene.summons[&3].x, -300.0);

    // A turn while the summon is already near its follow point still updates
    // its facing stance and gets sent with the next movement update.
    scene.facing_right = false;
    scene.summons.get_mut(&1).unwrap().x = scene.player.x + 40.0;
    scene.summons.get_mut(&1).unwrap().movement_ticks = 0;
    scene.summons.get_mut(&1).unwrap().last_sent_movement = None;
    let _ = scene.advance_owned_summon_follow(10, 42);
    assert_eq!(scene.summons[&1].stance, 1, "left-facing owner");

    scene.summons.get_mut(&1).unwrap().start_attack(1);
    assert_eq!(scene.summons[&1].stance, 0, "right-facing attack");
    scene.summons.get_mut(&1).unwrap().start_attack(0);
    assert_eq!(scene.summons[&1].stance, 1, "left-facing attack");
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks Achilles reduction"]
fn achilles_damage_is_applied_once_to_the_client_hit() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let characters = NxArchive::open(Path::new(&dir).join("Character.nx")).unwrap();
    let archive = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    let mut character = preview_character();
    character.look.equips.clear();
    let buffs = CharacterBuffs::default();
    let forced = ForcedEquipmentStats::default();
    for (job, id) in [(112, 1_120_004), (122, 1_220_005), (132, 1_320_005)] {
        character.stats.job = job;
        for (level, expected) in [(1, 995), (10, 950), (30, 850)] {
            let skills = HashMap::from([(
                id,
                openstory_protocol::SkillEntry {
                    id,
                    level,
                    ..Default::default()
                },
            )]);
            let sent = calculate_player_mob_damage(
                false,
                &character,
                None,
                1000.0,
                &characters,
                &buffs,
                &forced,
            );
            assert_eq!(sent, 999);
            assert_eq!(
                apply_achilles_damage(sent, &character, &archive, &skills),
                expected - 1
            );
        }
    }
}

#[test]
fn monster_magnet_waits_for_control_and_pulls_only_successful_targets() {
    let mut scene = scene_with_mob();
    scene.mobs.get_mut(&1).unwrap().traits.can_move = true;
    scene.queue_magnet_pulls(&[(1, false)]);
    assert!(scene.magnet_pulls.is_empty());
    scene.queue_magnet_pulls(&[(1, true)]);
    assert!(scene.magnet_pulls.contains_key(&1));
    assert!(scene.advance_mobs(5).is_empty());
    assert_eq!(scene.mobs[&1].x, 100.0);
    scene.mobs.get_mut(&1).unwrap().control_mode = 1;
    let packets = scene.advance_mobs(5);
    assert!(!packets.is_empty());
    assert!(scene.mobs[&1].x < 100.0);
    scene.advance_mobs(30);
    assert!(!scene.magnet_pulls.contains_key(&1));
    assert!((scene.mobs[&1].x - 30.0).abs() <= 20.0);
}

#[test]
fn monster_magnet_moves_controlled_mobs_on_a_foothold() {
    let mut scene = scene_with_mob();
    scene.footholds = Some(
        FootholdTree::new(vec![Foothold {
            id: 1,
            previous: 0,
            next: 0,
            layer: 1,
            x1: -300,
            y1: 0,
            x2: 300,
            y2: 0,
        }])
        .unwrap()
        .into(),
    );
    let mob = scene.mobs.get_mut(&1).unwrap();
    mob.traits.can_move = true;
    mob.control_mode = 1;
    mob.body.on_ground = true;
    mob.body.foothold_id = 1;
    scene.queue_magnet_pulls(&[(1, true)]);
    let packets = scene.advance_mobs(20);
    assert!(!packets.is_empty());
    assert!(
        scene.mobs[&1].x < 100.0,
        "magnet did not move the controlled mob"
    );
    assert!(scene.mobs[&1].y.abs() < 2.0);
}

#[test]
fn guardian_report_requires_a_real_close_range_block() {
    use openstory_protocol::GuardianSkill;
    assert_eq!(
        guardian_contact_block(Some(false), None, false, false, 112),
        Some(GuardianSkill::Hero)
    );
    assert_eq!(
        guardian_contact_block(Some(false), None, false, false, 122),
        Some(GuardianSkill::Paladin)
    );
    assert_eq!(guardian_contact_block(None, None, false, false, 112), None);
    assert_eq!(
        guardian_contact_block(Some(true), None, false, false, 112),
        None
    );
    assert_eq!(
        guardian_contact_block(Some(false), Some(0), false, false, 112),
        None
    );
    assert_eq!(
        guardian_contact_block(Some(false), None, true, false, 112),
        None
    );
    assert_eq!(
        guardian_contact_block(Some(false), None, false, true, 112),
        None
    );
    assert_eq!(
        guardian_contact_block(Some(false), None, false, false, 132),
        None
    );
}

#[test]
fn guardian_trailer_is_exact_and_only_marks_successful_body_contact_blocks() {
    let body_contact = MobTouchAttack {
        raw_damage: 80.0,
        mp_burn: 0,
        object_id: 42,
        mob_id: 9_300_012,
        damage: 80,
        origin_x: 0.0,
        attack_index: None,
        magic: false,
        deadly: false,
        forced_knockback: false,
    };
    let packet = player_damage_report_packet(123, 0, body_contact, 1, Some(false), 112);
    assert_eq!(packet.len(), 29);
    assert_eq!(&packet[21..25], b"GRD\x01");
    assert_eq!(&packet[25..29], &1_120_005_i32.to_le_bytes());
    assert!(guardian_passive_eligible(body_contact));
    assert!(!guardian_passive_eligible(MobTouchAttack {
        attack_index: Some(0),
        ..body_contact
    }));
    assert!(!guardian_passive_eligible(MobTouchAttack {
        magic: true,
        ..body_contact
    }));
    assert!(!guardian_passive_eligible(MobTouchAttack {
        deadly: true,
        ..body_contact
    }));

    let excluded = [
        (body_contact, 0, None),        // Miss.
        (body_contact, -1, Some(true)), // Shadow Shifter.
        (
            MobTouchAttack {
                attack_index: Some(0),
                ..body_contact
            },
            80,
            Some(false),
        ), // Ranged.
        (
            MobTouchAttack {
                attack_index: Some(SCRIPTED_DAMAGE_ATTACK_INDEX),
                ..body_contact
            },
            80,
            Some(false),
        ), // Scripted -2.
        (
            MobTouchAttack {
                magic: true,
                ..body_contact
            },
            80,
            Some(false),
        ), // Magic.
        (
            MobTouchAttack {
                deadly: true,
                ..body_contact
            },
            80,
            Some(false),
        ), // Deadly.
        (body_contact, 80, None),       // Ordinary hit.
    ];
    for (touch, damage, avoided) in excluded {
        let packet = player_damage_report_packet(123, damage, touch, 1, avoided, 112);
        assert_eq!(packet.len(), 21);
        assert_eq!(
            packet[6] as i8,
            touch.attack_index.map_or(-1, |index| index as i8)
        );
    }
}

#[test]
fn client_damage_reductions_match_cosmic_order_and_rounding() {
    let touch = MobTouchAttack {
        raw_damage: 1_000.0,
        mp_burn: 0,
        object_id: 42,
        mob_id: 9_300_012,
        damage: 1_000,
        origin_x: 0.0,
        attack_index: None,
        magic: false,
        deadly: false,
        forced_knockback: false,
    };
    let modifiers = openstory_core::combat::IncomingDamageModifiers {
        invincible_percent: 20,
        power_guard_percent: 40,
        power_guard_reflect_cap: 1_000,
        combo_barrier_per_mille: 800,
        achilles_per_mille: 900,
        high_defense_per_mille: 950,
        meso_guard: true,
        ..Default::default()
    };
    assert_eq!(
        apply_client_damage_reductions(1_000, touch, false, modifiers),
        164
    );
    assert_eq!(
        apply_client_damage_reductions(
            1_000,
            touch,
            false,
            openstory_core::combat::IncomingDamageModifiers {
                power_guard_boss: true,
                ..modifiers
            }
        ),
        219
    );
    assert_eq!(
        apply_client_damage_reductions(
            1,
            touch,
            false,
            openstory_core::combat::IncomingDamageModifiers {
                meso_guard: true,
                ..Default::default()
            }
        ),
        1
    );
    assert_eq!(
        apply_client_damage_reductions(500, touch, true, modifiers),
        0
    );
    assert_eq!(
        apply_client_damage_reductions(
            500,
            MobTouchAttack {
                attack_index: Some(SCRIPTED_DAMAGE_ATTACK_INDEX),
                ..touch
            },
            false,
            modifiers,
        ),
        500
    );
    assert_eq!(
        apply_client_damage_reductions(
            500,
            MobTouchAttack {
                deadly: true,
                ..touch
            },
            false,
            modifiers,
        ),
        500
    );
}

#[test]
fn stun_holds_surprised_pose_until_cancelled() {
    let mut scene = scene_with_mob();
    let mob = scene.mobs.get_mut(&1).unwrap();
    mob.animations.insert(
        MobMotion::Hit,
        (0..2)
            .map(|_| MobFrameRuntime {
                delay: Duration::from_millis(8),
                head_offset: None,
                sprites: Vec::new(),
            })
            .collect(),
    );
    let group = openstory_protocol::MobStatusMaskGroup::Second;
    scene.apply_mob_status(openstory_protocol::MobStatusUpdate {
        object_id: 1,
        first_mask: 0,
        second_mask: 0x80,
        entries: vec![openstory_protocol::MobStatusEntry {
            group,
            flag: 0x80,
            value: 1,
            skill_id: 1_111_008,
            duration: 2000,
        }],
    });
    assert_eq!(scene.mobs[&1].motion, MobMotion::Hit);
    scene.advance_mobs(20);
    assert_eq!(scene.mobs[&1].motion, MobMotion::Hit);
    assert_eq!(scene.mobs[&1].frame_index, 0);
    assert_eq!(scene.mobs[&1].elapsed, Duration::ZERO);

    scene.cancel_mob_status(openstory_protocol::MobStatusCancel {
        object_id: 1,
        first_mask: 0,
        second_mask: 0x80,
    });
    assert_eq!(scene.mobs[&1].motion, MobMotion::Stand);
    scene.predict_guardian_stun(1, Duration::from_millis(100));
    assert_eq!(scene.mobs[&1].motion, MobMotion::Hit);
    scene.advance_mobs(5);
    assert_eq!(scene.mobs[&1].frame_index, 0);
    scene.advance_mobs(10);
    assert_eq!(scene.mobs[&1].motion, MobMotion::Stand);
}

#[test]
fn guardian_stun_prediction_expires_and_reconciles_server_status() {
    let mut scene = scene_with_mob();
    scene.mobs.get_mut(&1).unwrap().control_mode = 1;
    scene.predict_guardian_stun(1, Duration::from_secs(2));
    assert!(scene.mobs[&1].is_immobilized());
    assert_eq!(scene.mobs[&1].status_tint(), [1.0, 1.0, 0.5]);
    scene.advance_mobs(125);
    assert!(scene.mobs[&1].is_immobilized());
    scene.advance_mobs(125);
    assert!(!scene.mobs[&1].is_immobilized());
    scene.predict_guardian_stun(1, Duration::from_secs(2));
    let group = openstory_protocol::MobStatusMaskGroup::Second;
    scene.apply_mob_status(openstory_protocol::MobStatusUpdate {
        object_id: 1,
        first_mask: 0,
        second_mask: 0x80,
        entries: vec![openstory_protocol::MobStatusEntry {
            group,
            flag: 0x80,
            value: 1,
            skill_id: 1_120_005,
            duration: 2000,
        }],
    });
    assert_eq!(
        scene.mobs[&1].combat.guardian_stun_remaining,
        Duration::ZERO
    );
    assert!(scene.mobs[&1].is_immobilized());
    scene.cancel_mob_status(openstory_protocol::MobStatusCancel {
        object_id: 1,
        first_mask: 0,
        second_mask: 0x80,
    });
    assert!(!scene.mobs[&1].is_immobilized());
    scene.mobs.get_mut(&1).unwrap().traits.boss = true;
    scene.predict_guardian_stun(1, Duration::from_secs(2));
    assert!(!scene.mobs[&1].is_immobilized());
}

#[test]
fn shield_detection_prefers_real_equipment_and_handles_cash_cover() {
    let mut character = preview_character();
    character.look.equips.clear();
    character.look.masked_equips.clear();
    assert!(!character_has_equipped_shield(&character, None));
    for slot in [10, -10] {
        character.look.equips = vec![(slot, 1_090_000)];
        assert!(character_has_equipped_shield(&character, None));
    }
    character.look.equips = vec![(10, 1_000_000)];
    character.look.masked_equips = vec![(10, 1_090_000)];
    assert!(character_has_equipped_shield(&character, None));
    let shield = openstory_protocol::InventoryItem {
        inventory_type: openstory_protocol::InventoryType::Equipped,
        slot: 10,
        item_id: 1_090_000,
        count: 1,
        ..Default::default()
    };
    let mut inventory = openstory_protocol::InventorySnapshot {
        items: vec![shield],
        ..Default::default()
    };
    assert!(character_has_equipped_shield(&character, Some(&inventory)));
    inventory.items[0].slot = 110;
    assert!(!character_has_equipped_shield(&character, Some(&inventory)));
    inventory.items[0].slot = 10;
    inventory.items[0].item_id = 1_000_000;
    assert!(!character_has_equipped_shield(&character, Some(&inventory)));
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks Guardian and Shadow Shifter"]
fn explorer_defensive_passives_use_their_own_chance_and_shield_requirement() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    let mut character = preview_character();
    character.look.equips.clear();
    for (job, id, expected) in [(112, 1_120_005, 0.15), (122, 1_220_006, 0.15)] {
        character.stats.job = job;
        let skills = HashMap::from([(
            id,
            openstory_protocol::SkillEntry {
                id,
                level: 30,
                ..Default::default()
            },
        )]);
        assert_eq!(
            defensive_passive_chance(&character, None, &archive, &skills, true),
            None
        );
        character.look.equips.push((-10, 1_090_000));
        assert_eq!(
            defensive_passive_chance(&character, None, &archive, &skills, true),
            Some((expected, false))
        );
        character.look.equips.clear();
    }
    for (job, id, expected) in [(412, 4_120_002, 0.30), (422, 4_220_002, 0.40)] {
        character.stats.job = job;
        let skills = HashMap::from([(
            id,
            openstory_protocol::SkillEntry {
                id,
                level: 30,
                ..Default::default()
            },
        )]);
        assert_eq!(
            defensive_passive_chance(&character, None, &archive, &skills, false),
            Some((expected, true))
        );
    }
}

#[test]
fn gaviota_seeks_a_nearby_monster_instead_of_the_owner() {
    let mut scene = scene_with_mob();
    scene.summons.insert(
        99,
        MapSummonRuntime {
            owner_id: 42,
            skill_id: 5_211_002,
            skill_level: 1,
            x: 0.0,
            y: 0.0,
            body: PhysicsBody::new(0.0, 0.0),
            stance: 0,
            movement_type: 3,
            attacks: true,
            puppet_hit_cooldown: Duration::ZERO,
            attack_frames: Vec::new(),
            attack_hit_effects: Arc::new(Vec::new()),
            attack_projectile: Vec::new(),
            attack_spec: None,
            attack_cooldown: Duration::ZERO,
            movement_ticks: 0,
            last_sent_movement: None,
            attack_playing: false,
            frames: Vec::new(),
            frame_index: 0,
            elapsed: Duration::ZERO,
        },
    );
    scene.player.x = -100.0;
    let packets = scene.advance_owned_summon_follow(10, 42);
    assert_eq!(packets.len(), 1);
    assert!(
        scene.summons[&99].x > 0.0,
        "Gaviota should fly toward the monster to its right"
    );
    assert_eq!(scene.summons[&99].stance, 0);
}

#[test]
fn poison_visual_loops_and_is_removed_when_status_ends() {
    let group = openstory_protocol::MobStatusMaskGroup::Second;
    let entry = openstory_protocol::MobStatusEntry {
        group,
        flag: 0x200,
        value: 1,
        skill_id: 2_121_003,
        duration: 1000,
    };
    let mut scene = scene_with_mob();
    scene.apply_mob_status(openstory_protocol::MobStatusUpdate {
        object_id: 1,
        first_mask: 0,
        second_mask: 0x200,
        entries: vec![entry],
    });
    let frame = ProjectileFrameRuntime {
        delay: Duration::from_millis(80),
        sprites: Vec::new(),
    };
    scene.show_mob_skill_visual(1, vec![frame.clone(), frame], 2, Some((group, 0x200)));
    scene.advance_mobs(10);
    assert_eq!(scene.mobs[&1].hit_effects[0].frame_index, 1);
    scene.advance_mobs(10);
    assert_eq!(scene.mobs[&1].hit_effects[0].frame_index, 0);
    scene.cancel_mob_status(openstory_protocol::MobStatusCancel {
        object_id: 1,
        first_mask: 0,
        second_mask: 0x200,
    });
    scene.advance_mobs(1);
    assert!(scene.mobs[&1].hit_effects.is_empty());
}
