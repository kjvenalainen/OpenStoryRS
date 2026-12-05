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
    let packets = scene.advance_mobs(1);
    assert_eq!(packets.len(), 1);
    assert_eq!(packets[0][9] & !1, 48);
    assert_eq!(scene.mobs[&1].motion, MobMotion::Attack(1));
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
    }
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
        if name == "mob-magic-buff" {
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
        for &(index, rect) in &mob.animations[&mob.motion][mob.frame_index].sprites {
            emit(
                index,
                rect,
                !mob.no_flip && mob.server_flip != mob.faces_right,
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
                    projectile.facing_left,
                    (projectile.x as f32, projectile.y as f32),
                );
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
    let skills = NxArchive::open(Path::new(&data_dir).join("Skill.nx")).unwrap();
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
            power,
            &characters,
            &skills,
            &HashMap::new(),
            &buffs,
            &forced,
        )
    };
    assert_eq!(damage(true, 100), 100);
    assert_eq!(damage(false, 100), 51);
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
