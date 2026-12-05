use super::*;

fn poison_mist_fixture() -> openstory_protocol::MapMistSpawn {
    openstory_protocol::MapMistSpawn {
        object_id: 42,
        mist_type: 1,
        owner_id: 1,
        skill_id: 2_111_003,
        skill_level: 1,
        delay: 0,
        left: 272,
        top: 350,
        right: 752,
        bottom: 510,
    }
}

#[test]
fn mist_tiles_animate_and_follow_server_lifetime() {
    let spawn = poison_mist_fixture();
    let mut scene = scene_with_mob();
    let frames = vec![
        ProjectileFrameRuntime {
            delay: Duration::from_millis(100),
            sprites: Vec::new()
        };
        3
    ];
    scene.spawn_mist(spawn, frames);
    assert_eq!(mist_tiles(&spawn).len(), 24);
    assert_eq!(
        mist_frame_index(&scene.mists[&42].frames, Duration::ZERO, 0),
        0
    );
    assert_ne!(
        mist_frame_index(&scene.mists[&42].frames, Duration::ZERO, 0),
        mist_frame_index(&scene.mists[&42].frames, Duration::ZERO, 1)
    );
    scene.advance_mists(13);
    assert_eq!(
        mist_frame_index(&scene.mists[&42].frames, scene.mists[&42].elapsed, 0),
        1
    );
    scene.remove_mist(42);
    assert!(!scene.mists.contains_key(&42));
    let extreme = openstory_protocol::MapMistSpawn {
        left: i32::MIN,
        right: i32::MAX,
        top: i32::MIN,
        bottom: i32::MAX,
        ..spawn
    };
    assert_eq!(mist_tiles(&extreme).len(), 128);
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes Poison Mist preview"]
fn render_poison_mist_preview() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = |name: &str| NxArchive::open(Path::new(&dir).join(name)).unwrap();
    let skills = archive("Skill.nx");
    let maps = archive("Map.nx");
    let characters = archive("Character.nx");
    let background = gameplay_backdrop(&maps, &characters, &load_system_font().unwrap()).unwrap();
    let mut pixels = compose_scene(&background, CANVAS_WIDTH, CANVAS_HEIGHT);
    let source = skills
        .root()
        .resolve("211.img/skill/2111003/tile")
        .unwrap()
        .unwrap();
    let mut art = Vec::new();
    let assets = append_animation_frames_from_node_at(
        &mut art,
        &source,
        "mist-preview",
        0.0,
        0.0,
        &mut MapArtCache::default(),
    )
    .unwrap();
    let draws = art
        .iter()
        .enumerate()
        .map(|(i, sprite)| (i, sprite.rect))
        .collect::<Vec<_>>();
    let frames = projectile_frames_runtime(assets, &draws);
    assert!(frames.len() > 1);
    for (x, y, tile) in mist_tiles(&poison_mist_fixture()) {
        let frame = &frames[mist_frame_index(&frames, Duration::from_millis(350), tile)];
        for (index, rect) in &frame.sprites {
            let source = &art[*index];
            let mut rect = *rect;
            rect.x += x as f32;
            rect.y += y as f32;
            composite_sprite(
                &mut pixels,
                CANVAS_WIDTH,
                CANVAS_HEIGHT,
                &DecodedSprite {
                    texture_key: source.texture_key.clone(),
                    rect,
                    depth_order: source.depth_order,
                    texture_width: source.texture_width,
                    texture_height: source.texture_height,
                    pixels: source.pixels.clone(),
                },
            );
        }
    }
    let output =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews/poison-mist.png");
    fs::create_dir_all(output.parent().unwrap()).unwrap();
    write_png(&output, CANVAS_WIDTH, CANVAS_HEIGHT, &pixels).unwrap();
}

#[test]
fn player_projectile_art_faces_its_direction_of_travel() {
    let mut scene = scene_with_mob();
    let frames = vec![ProjectileFrameRuntime {
        delay: Duration::from_millis(100),
        sprites: Vec::new(),
    }];
    for (target, flipped) in [(-300.0, false), (300.0, true)] {
        scene.launch_projectile(frames.clone(), target, -26.0, 6, Duration::ZERO);
        let projectile = scene.projectiles.last().unwrap();
        assert_eq!(projectile.flip_x(), flipped);
        assert_eq!(projectile.target_x, target);
    }
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes Fire Arrow preview"]
fn render_fire_arrow_directions_preview() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let skills = NxArchive::open(Path::new(&data_dir).join("Skill.nx")).unwrap();
    let mut art = Vec::new();
    let frames = append_skill_projectile_animation(
        &mut art,
        &skills,
        2_101_004,
        1,
        &mut MapArtCache::default(),
    )
    .unwrap()
    .unwrap();
    let frame = &frames[0];
    let mut pixels = vec![32; 640 * 240 * 4];
    for alpha in pixels.iter_mut().skip(3).step_by(4) {
        *alpha = 255;
    }
    for (anchor, flip) in [(160.0, false), (480.0, true)] {
        for sprite in &art[frame.sprites.clone()] {
            let mut rect = sprite.rect;
            rect.x = anchor + if flip { -rect.x - rect.width } else { rect.x };
            rect.y += 120.0;
            let mut bytes = sprite.pixels.to_vec();
            if flip {
                let stride = sprite.texture_width as usize * 4;
                for row in bytes.chunks_exact_mut(stride) {
                    for x in 0..sprite.texture_width as usize / 2 {
                        for c in 0..4 {
                            row.swap(x * 4 + c, stride - 4 - x * 4 + c);
                        }
                    }
                }
            }
            composite_sprite(
                &mut pixels,
                640,
                240,
                &DecodedSprite {
                    texture_key: sprite.texture_key.clone(),
                    rect,
                    depth_order: sprite.depth_order,
                    texture_width: sprite.texture_width,
                    texture_height: sprite.texture_height,
                    pixels: Arc::from(bytes),
                },
            );
        }
    }
    let output = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/ui-previews/fire-arrow-directions.png");
    fs::create_dir_all(output.parent().unwrap()).unwrap();
    write_png(&output, 640, 240, &pixels).unwrap();
}

#[test]
fn magic_cast_speed_uses_spell_booster_and_v83_cast_durations() {
    let now = Instant::now();
    let mut buffs = CharacterBuffs::default();
    let key = character_buff_key(
        openstory_protocol::BuffMaskGroup::Second,
        0x0000_0800_0000_0000,
    );
    for weapon_speed in [3, 5, 8] {
        assert_eq!(
            attack_speed_with_booster(weapon_speed, &buffs, true, now),
            6
        );
    }
    buffs.apply(key, -2, 1_101_004, 1_000, now);
    assert_eq!(attack_speed_with_booster(8, &buffs, true, now), 6);
    assert_eq!(attack_speed_with_booster(8, &buffs, false, now), 6);
    buffs.cancel_skill(1_101_004);
    buffs.apply(key, -1, 2_211_005, 1_000, now);
    assert_eq!(attack_speed_with_booster(8, &buffs, true, now), 5);
    buffs.apply(key, -2, 2_211_005, 1_000, now);
    assert_eq!(attack_speed_with_booster(8, &buffs, true, now), 4);
    assert_eq!(
        attack_speed_with_booster(8, &buffs, true, now + Duration::from_secs(2)),
        6
    );
    for id in [
        2_001_004, 2_001_005, 2_101_004, 2_201_004, 2_201_005, 2_301_005,
    ] {
        for (speed, millis) in [(6, 810), (5, 750), (4, 720)] {
            assert_eq!(
                standard_spell_duration(id, speed),
                Some(Duration::from_millis(millis))
            );
        }
    }
}

#[test]
fn magic_cast_action_blocks_until_its_timed_animation_finishes() {
    for (skill, speed, expected_ms) in [
        (2_201_005, 6, 810),
        (2_201_005, 5, 750),
        (2_201_005, 4, 720),
    ] {
        let mut scene = scene_with_mob();
        let stance = 23;
        scene.avatar_frames = [300, 150, 350]
            .into_iter()
            .map(|millis| AvatarFrameRuntime {
                motion: AvatarMotion::Attack(stance),
                delay: Duration::from_millis(millis),
                face_offset: (0.0, 0.0),
                sprites: Vec::new(),
            })
            .collect();
        let duration = standard_spell_duration(skill, speed).unwrap();
        let rate = action_animation_rate(&scene.avatar_frames, stance, duration, 1.0);
        scene.start_attack(stance, &mut []);
        let mut elapsed_ms = 0;
        while scene.attack_stance.is_some() && elapsed_ms < 1_000 {
            scene.advance_avatar_animation(
                Duration::from_secs_f64(0.008 * rate),
                AvatarMotion::Attack(stance),
                AvatarMotion::Stand,
                &mut [],
            );
            elapsed_ms += 8;
        }
        assert!((expected_ms..expected_ms + 8).contains(&elapsed_ms));
    }
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; verifies v83 mage action animations"]
fn mage_actions_and_cast_timing_follow_v83_assets() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let characters = NxArchive::open(Path::new(&data_dir).join("Character.nx")).unwrap();
    let skills = NxArchive::open(Path::new(&data_dir).join("Skill.nx")).unwrap();
    let mut look = fixture_look();
    look.equips.retain(|(slot, _)| *slot != -11);
    look.weapon_id = 1_382_000;
    look.equips.push((-11, look.weapon_id));
    let assets = append_character_animations(
        &mut Vec::new(),
        &characters,
        &look,
        128.0,
        160.0,
        &mut MapArtCache::default(),
    )
    .unwrap();
    for (skill, action) in [
        (2_101_004, "shoot1"),
        (2_301_002, "alert2"),
        (2_211_002, "magic2"),
        (2_221_006, "chainlightning"),
    ] {
        let stance = character_skill_visual_stance(&skills, &look, skill, 1).unwrap();
        assert_eq!(Some(stance), magic_action_visual_stance(action));
        assert!(
            assets
                .iter()
                .any(|frame| frame.motion == AvatarMotion::Attack(stance)),
            "missing {action}"
        );
    }
    let frames: Vec<_> = assets
        .iter()
        .map(|frame| AvatarFrameRuntime {
            motion: frame.motion,
            delay: Duration::from_millis(u64::from(frame.delay_ms)),
            face_offset: frame.face_offset,
            sprites: Vec::new(),
        })
        .collect();
    let stance = magic_action_visual_stance("shoot1").unwrap();
    for (speed, target) in [(6, 810), (5, 750), (4, 720)] {
        let duration = standard_spell_duration(2_101_004, speed).unwrap();
        let rate = action_animation_rate(&frames, stance, duration, 1.0);
        let raw: Duration = frames
            .iter()
            .filter(|frame| frame.motion == AvatarMotion::Attack(stance))
            .map(|frame| frame.delay)
            .sum();
        assert!((raw.as_secs_f64() / rate * 1000.0 - f64::from(target)).abs() < 0.01);
    }
}

pub(super) fn scene_with_mob() -> MapSceneRuntime {
    let mut scene = MapSceneRuntime::new(
        MapSceneData {
            map_id: 100_000_000,
            view_width: 1024.0,
            underwater: false,
            field_traction: 1.0,
            footholds: None,
            spawn: (0.0, 0.0),
            camera_offset: (512.0, GAMEPLAY_CAMERA_CENTER_Y),
            camera_bounds: None,
            seats: Vec::new(),
            ladders: Vec::new(),
            hazards: Vec::new(),
            world_draw_indices: Vec::new(),
            map_backgrounds: Vec::new(),
            layer_insert_indices: [0; 8],
            foreground_start_index: 0,
            map_art_animations: Vec::new(),
            avatar_frames: Vec::new(),
            minimap: None,
            portals: Vec::new(),
            regular_portal_frames: Vec::new(),
            hidden_portal_frames: Vec::new(),
            door_frames: Vec::new(),
        },
        &mut [],
    );
    scene.mobs.insert(
        1,
        MapMobRuntime {
            mob_id: 100_100,
            x: 100.0,
            y: 0.0,
            body: PhysicsBody::new(100.0, 0.0),
            foothold: 0,
            control_mode: 0,
            server_flip: false,
            no_flip: false,
            faces_right: false,
            traits: MobTraits {
                can_move: false,
                can_jump: false,
                can_fly: false,
                body_attack: false,
                boss: false,
                invincible: false,
                fixed_damage: None,
                only_normal_attack: false,
                hide_hp: false,
                no_regen: false,
                self_destruct_action: None,
                knockback: 0,
                speed: 0.0,
                fly_speed: 0.0,
                physical_attack: 1,
                magic_attack: 1,
                weapon_immune: false,
                magic_immune: false,
                elemental_resistances: [0; 6],
                level: 1,
                accuracy: 0,
                physical_defense: 0.0,
                magic_defense: 0.0,
                avoid: 0.0,
            },
            motion: MobMotion::Stand,
            server_stance: 0,
            frame_index: 0,
            elapsed: Duration::ZERO,
            animations: HashMap::from([(
                MobMotion::Stand,
                vec![MobFrameRuntime {
                    delay: Duration::from_millis(100),
                    head_offset: None,
                    sprites: vec![(
                        0,
                        SpriteRect {
                            x: 492.0,
                            y: GAMEPLAY_CAMERA_CENTER_Y - 40.0,
                            width: 40.0,
                            height: 40.0,
                            blend_mode: BlendMode::Alpha,
                        },
                    )],
                }],
            )]),
            skill_actions: HashMap::new(),
            combat: MobCombatRuntime::default(),
            nameplate: None,
            hit_effects: Vec::new(),
            dying: false,
            fade_remaining: None,
            fade_in_remaining: None,
            hp_percent: None,
            hp_bar_remaining: Duration::ZERO,
            statuses: HashSet::new(),
            control_acked: false,
            movement_dirty: false,
            ai_counter: 0,
            random_state: 1,
            fly_direction: 0,
            jump_origin_foothold: None,
            return_foothold: None,
            nameplate_remaining: Duration::ZERO,
        },
    );
    scene
}

#[test]
fn airborne_teleport_reaches_side_platform_without_snapping_to_ground() {
    let mut scene = scene_with_mob();
    let segment = |id, x1, y1, x2, y2| Foothold {
        id,
        previous: 0,
        next: 0,
        layer: 1,
        x1,
        y1,
        x2,
        y2,
    };
    scene.footholds = Some(
        FootholdTree::new(vec![
            segment(1, -250, 100, 250, 100),
            segment(2, 40, -60, 80, -60),
        ])
        .unwrap(),
    );
    scene.player.x = 0.0;
    scene.player.y = -100.0;
    scene.player.on_ground = false;
    scene.player.vertical_speed = 2.5;
    assert!(scene.apply_use_movement(2_101_002, 80, false, true, false, false));
    assert_eq!((scene.player.x, scene.player.y), (80.0, -100.0));
    assert_eq!(scene.player.vertical_speed, 2.5);
    assert!(!scene.player.on_ground);
    assert_eq!(scene.player.ground_below, -60.0);
    for _ in 0..30 {
        PhysicsEngine.move_body(scene.footholds.as_ref().unwrap(), &mut scene.player);
        if scene.player.on_ground {
            break;
        }
    }
    assert!(scene.player.on_ground);
    assert_eq!(scene.player.foothold_id, 2);
}

#[test]
fn airborne_teleport_covers_full_range_regardless_of_camera_offset() {
    for camera_offset in [(0.0, 0.0), (350.0, -200.0)] {
        let mut scene = scene_with_mob();
        let floor = |id, x1, x2, y| Foothold {
            id,
            previous: 0,
            next: 0,
            layer: 1,
            x1,
            y1: y,
            x2,
            y2: y,
        };
        scene.footholds =
            Some(FootholdTree::new(vec![floor(1, -250, 250, 100), floor(2, 40, 80, -60)]).unwrap());
        scene.player.x = 0.0;
        scene.player.y = -100.0;
        scene.player.on_ground = false;
        scene.camera_offset = camera_offset;

        assert!(scene.apply_use_movement(2_101_002, 130, false, true, false, false));
        assert_eq!((scene.player.x, scene.player.y), (130.0, -100.0));
        assert_eq!(scene.player.ground_below, 100.0);
    }
}

#[test]
fn teleport_from_rope_checks_walls_at_player_height() {
    let mut scene = scene_with_mob();
    scene.footholds = Some(
        FootholdTree::new(vec![
            Foothold {
                id: 1,
                previous: 0,
                next: 0,
                layer: 1,
                x1: -250,
                y1: 100,
                x2: 250,
                y2: 100,
            },
            Foothold {
                id: 2,
                previous: 0,
                next: 0,
                layer: 1,
                x1: 60,
                y1: -150,
                x2: 60,
                y2: -80,
            },
        ])
        .unwrap(),
    );
    let rope = MapLadder {
        x: 0,
        y1: -200,
        y2: 0,
        is_ladder: false,
    };
    scene.local_ladder = Some(rope);
    scene.player.x = 0.0;
    scene.player.y = -100.0;
    scene.player.on_ground = true;
    scene.player.mode = PhysicsMode::Fixated;

    assert!(scene.apply_use_movement(2_101_002, 130, false, true, false, false));
    assert_eq!((scene.player.x, scene.player.y), (59.0, -100.0));
    assert!(!scene.player.on_ground);
    assert_eq!(scene.player.mode, PhysicsMode::Normal);
    assert!(scene.local_ladder.is_none());
    assert_eq!(scene.cooldown_ladder, Some(rope));
}

#[test]
fn grounded_teleport_covers_full_range_with_fixed_or_following_camera() {
    for (start_x, right) in [(100.0, true), (100.0, false), (700.0, true), (700.0, false)] {
        let mut scene = scene_with_mob();
        scene.footholds = Some(
            FootholdTree::new(vec![Foothold {
                id: 1,
                previous: 0,
                next: 0,
                layer: 1,
                x1: -1000,
                y1: 0,
                x2: 2000,
                y2: 0,
            }])
            .unwrap(),
        );
        scene.camera_bounds = Some(MapCameraBounds {
            left: 0.0,
            right: 2000.0,
            top: -500.0,
            bottom: 500.0,
        });
        scene.player.x = start_x;
        scene.player.y = 0.0;
        scene.player.foothold_id = 1;
        scene.player.on_ground = true;
        scene.update_camera();

        assert!(scene.apply_use_movement(2_101_002, 130, !right, right, false, false));
        assert_eq!(scene.player.x, start_x + if right { 130.0 } else { -130.0 });
        assert_eq!(scene.player.foothold_id, 1);
        assert!(scene.player.on_ground);
    }
}

#[test]
fn grounded_teleport_stays_on_the_level_floor_under_stairs() {
    let mut scene = scene_with_mob();
    let segment = |id, x1, y1, x2, y2| Foothold {
        id,
        previous: 0,
        next: 0,
        layer: 1,
        x1,
        y1,
        x2,
        y2,
    };
    scene.footholds = Some(
        FootholdTree::new(vec![
            segment(1, -250, 0, 250, 0),
            segment(2, 0, -3, 170, -30),
        ])
        .unwrap(),
    );
    scene.player.x = 0.0;
    scene.player.y = -1.0;
    scene.player.on_ground = true;
    scene.player.foothold_id = 1;
    assert!(scene.apply_use_movement(2_101_002, 130, false, true, false, false));
    assert_eq!((scene.player.x, scene.player.y), (130.0, -1.0));
    assert_eq!(scene.player.foothold_id, 1);
}

#[test]
fn teleport_cast_is_blocked_until_the_movement_cooldown_expires() {
    let mut scene = scene_with_mob();
    let floor = Foothold {
        id: 1,
        previous: 0,
        next: 0,
        layer: 1,
        x1: -250,
        y1: 0,
        x2: 250,
        y2: 0,
    };
    scene.footholds = Some(FootholdTree::new(vec![floor]).unwrap());
    scene.player.x = 0.0;
    scene.player.y = -1.0;
    scene.player.on_ground = true;
    assert!(!teleport_cast_blocked(2_101_002, Some(&scene)));
    assert!(scene.apply_use_movement(2_101_002, 100, false, true, false, false));
    for skill_id in [2_101_002, 2_201_002, 2_301_001, 9_001_002, 9_101_002] {
        assert!(teleport_cast_blocked(skill_id, Some(&scene)));
    }
    assert!(!teleport_cast_blocked(2_201_005, Some(&scene)));
    scene.advance_portals(false, false, 43);
    assert!(teleport_cast_blocked(2_101_002, Some(&scene)));
    scene.advance_portals(false, false, 1);
    assert!(!teleport_cast_blocked(2_101_002, Some(&scene)));
    assert!(scene.apply_use_movement(2_101_002, 100, false, true, false, false));
}

#[test]
fn controller_refresh_preserves_pending_first_hit() {
    let mut scene = scene_with_mob();
    scene.schedule_mob_attack_impact(
        1,
        Arc::new(Vec::new()),
        false,
        None,
        Some((
            openstory_protocol::MobDamage {
                object_id: 1,
                damage: 123,
            },
            false,
            0.0,
        )),
        false,
        Duration::from_millis(80),
    );
    let spawn = openstory_protocol::MapMobSpawn {
        object_id: 1,
        mob_id: 100_100,
        control_mode: 1,
        x: 100,
        y: 0,
        stance: 0,
        foothold: 0,
        team: 0,
        is_new_spawn: false,
        spawn_effect: -1,
        parent_object_id: None,
        targetable: true,
        statuses: Vec::new(),
    };
    assert!(scene.refresh_existing_mob(&spawn));
    scene.advance_mobs(10);
    assert_eq!(scene.damage_numbers.len(), 1);
    assert_eq!(scene.damage_numbers[0].digits, [1, 2, 3]);
}

#[test]
fn ranged_skill_bonuses_extend_the_far_edge_of_the_attack_box() {
    let range = [-400, -5, -50, 50];
    assert_eq!(
        attack_horizontal_bounds(100.0, true, range, 1.0, 0),
        (105.0, 500.0)
    );
    assert_eq!(
        attack_horizontal_bounds(100.0, true, range, 1.0, 200),
        (105.0, 700.0)
    );
    assert_eq!(
        attack_horizontal_bounds(100.0, false, range, 1.0, 200),
        (-500.0, 95.0)
    );
    assert_eq!(
        attack_horizontal_bounds(100.0, true, range, 1.5, 200),
        (105.0, 1000.0)
    );
}

#[test]
fn stepped_ranged_search_uses_body_overlap_and_facing() {
    for facing_right in [true, false] {
        let bounds = |near: f64, far: f64, top: f64, bottom: f64| {
            if facing_right {
                (near, top, far, bottom)
            } else {
                (-far, top, -near, bottom)
            }
        };
        assert_eq!(
            stepped_target_overlap(
                (0.0, 0.0),
                facing_right,
                300.0,
                bounds(40.0, 49.0, -30.0, -26.0)
            ),
            None
        );
        assert_eq!(
            stepped_target_overlap(
                (0.0, 0.0),
                facing_right,
                300.0,
                bounds(50.0, 51.0, -40.0, -39.0)
            ),
            Some(50.0)
        );
        assert_eq!(
            stepped_target_overlap(
                (0.0, 0.0),
                facing_right,
                300.0,
                bounds(290.0, 300.0, -100.0, -99.0)
            ),
            Some(290.0)
        );
        assert_eq!(
            stepped_target_overlap(
                (0.0, 0.0),
                facing_right,
                300.0,
                bounds(290.0, 300.0, 45.0, 46.0)
            ),
            None
        );
        assert_eq!(
            stepped_target_overlap(
                (0.0, 0.0),
                facing_right,
                300.0,
                bounds(301.0, 310.0, -30.0, -26.0)
            ),
            None
        );
    }
}

#[test]
fn stepped_ranged_reach_matches_class_and_passive_ranges() {
    use openstory_protocol::AttackType::{Magic, Ranged};
    let reach = |kind, weapon, skill, count, bonus| {
        stepped_target_reach(kind, weapon, skill, count, count > 1, 1.0, bonus)
    };
    assert_eq!(reach(Magic, 137, 2_001_005, 1, 0), Some(300.0));
    assert_eq!(reach(Magic, 138, 2_321_001, 1, 0), Some(300.0));
    assert_eq!(reach(Ranged, 145, 0, 1, 120), Some(420.0));
    assert_eq!(reach(Ranged, 145, 3_001_004, 1, 120), Some(470.0));
    assert_eq!(reach(Ranged, 147, 4_101_005, 1, 200), Some(400.0));
    assert_eq!(reach(Magic, 137, 2_201_005, 6, 0), None);
    assert_eq!(reach(Ranged, 149, 0, 1, 0), None);
}

#[test]
fn lucky_seven_and_advancement_skills_use_stepped_search() {
    use openstory_protocol::AttackType::{Magic, Ranged};
    let mut scene = scene_with_mob();
    for (kind, weapon, skill_id, bonus, reach) in [
        (Ranged, 147, 4_001_344, 0, 200.0), // Lucky Seven
        (Ranged, 147, 4_001_344, 200, 400.0),
        (Ranged, 147, 4_121_007, 200, 400.0), // Triple Throw
        (Ranged, 145, 3_011_004, 120, 420.0),
        (Magic, 137, 2_101_004, 0, 300.0),
    ] {
        let selected_reach = stepped_target_reach(kind, weapon, skill_id, 1, false, 1.0, bonus);
        assert_eq!(selected_reach, Some(reach));
        scene.facing_right = true;
        scene.mobs.get_mut(&1).unwrap().x = reach - 10.0;
        scene.mobs.get_mut(&1).unwrap().y = 0.0;
        assert_eq!(
            scene
                .nearest_attack_targets(1, [-400, -5, -50, 50], 1.0, 0, selected_reach)
                .len(),
            1
        );
        scene.mobs.get_mut(&1).unwrap().x = -100.0;
        assert!(
            scene
                .nearest_attack_targets(1, [-400, -5, -50, 50], 1.0, 0, selected_reach)
                .is_empty()
        );
    }
    // Multiple target capacity alone does not make a targeted skill an area attack.
    assert_eq!(
        stepped_target_reach(Ranged, 147, 4_001_344, 3, false, 1.0, 0),
        Some(200.0)
    );
    assert_eq!(
        stepped_target_reach(Ranged, 147, 4_111_005, 6, true, 1.0, 0),
        None
    );
}

#[test]
fn skill_ground_checks_distinguish_casts_jumps_and_climbing() {
    use openstory_core::combat::skill_position_allows_cast;
    for skill in [
        2_001_004, 2_001_005, 2_101_003, 2_101_004, 2_101_005, 2_201_003, 2_201_004, 2_201_005,
        2_111_006, 2_211_002, 2_211_006,
    ] {
        assert!(skill_position_allows_cast(skill, true, false));
        assert!(!skill_position_allows_cast(skill, false, false));
        assert!(!skill_position_allows_cast(skill, true, true));
        assert!(!skill_position_allows_cast(skill, false, true));
    }
    for skill in [5_111_006, 15_111_003] {
        assert!(skill_position_allows_cast(skill, true, false));
        assert!(!skill_position_allows_cast(skill, false, false));
        assert!(!skill_position_allows_cast(skill, true, true));
    }
    // Ordinary Somersault Kick has no inferred ground requirement.
    assert!(skill_position_allows_cast(5_001_002, false, false));
    assert!(!skill_position_allows_cast(4_111_006, true, false));
    assert!(skill_position_allows_cast(4_111_006, false, false));
    assert!(!skill_position_allows_cast(4_111_006, false, true));
    // Teleport and Lucky Seven retain their existing airborne behavior.
    assert!(skill_position_allows_cast(2_201_002, false, false));
    assert!(skill_position_allows_cast(4_001_344, false, false));
}

#[test]
fn thunder_bolt_uses_per_level_area_centered_at_the_feet() {
    let mut scene = scene_with_mob();
    for (range, half_width, half_height) in [
        ([-150, 150, -50, 50], 150.0, 50.0),
        ([-170, 170, -70, 70], 170.0, 70.0),
    ] {
        for facing_right in [false, true] {
            scene.facing_right = facing_right;
            assert_eq!(
                attack_horizontal_bounds(0.0, facing_right, range, 1.0, 0),
                (-half_width, half_width)
            );
            for x in [-half_width - 19.0, half_width + 19.0] {
                scene.mobs.get_mut(&1).unwrap().x = x;
                scene.mobs.get_mut(&1).unwrap().y = 0.0;
                assert_eq!(
                    scene.nearest_attack_targets(6, range, 1.0, 0, None).len(),
                    1
                );
            }
            for x in [-half_width - 21.0, half_width + 21.0] {
                scene.mobs.get_mut(&1).unwrap().x = x;
                assert!(
                    scene
                        .nearest_attack_targets(6, range, 1.0, 0, None)
                        .is_empty()
                );
            }
            scene.mobs.get_mut(&1).unwrap().x = 0.0;
            for y in [-half_height, half_height + 40.0] {
                scene.mobs.get_mut(&1).unwrap().y = y;
                assert_eq!(
                    scene.nearest_attack_targets(6, range, 1.0, 0, None).len(),
                    1
                );
            }
            for y in [-half_height - 1.0, half_height + 41.0] {
                scene.mobs.get_mut(&1).unwrap().y = y;
                assert!(
                    scene
                        .nearest_attack_targets(6, range, 1.0, 0, None)
                        .is_empty()
                );
            }
        }
    }
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; verifies original skill data"]
fn v83_skill_data_preserves_thunder_bolt_and_lucky_seven_levels() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let skills = NxArchive::open(Path::new(&data_dir).join("Skill.nx")).unwrap();
    let strings = NxArchive::open(Path::new(&data_dir).join("String.nx")).unwrap();
    let energy = strings
        .root()
        .resolve("Skill.img/2001004")
        .unwrap()
        .unwrap();
    assert!(string_property(&energy, "h1").unwrap().contains("15%"));
    assert!(string_property(&energy, "h20").unwrap().contains("60%"));
    let level = |skill: i32, level: u8| {
        skills
            .root()
            .resolve(&format!(
                "{:03}.img/skill/{skill:07}/level/{level}",
                skill / 10_000
            ))
            .unwrap()
            .unwrap()
    };
    let point = |node: &openstory_assets::NxNode, name| match node
        .child(name)
        .unwrap()
        .unwrap()
        .value()
        .unwrap()
    {
        NodeValue::Vector { x, y } => (x, y),
        other => panic!("expected vector for {name}, got {other:?}"),
    };
    let low = level(2_201_005, 1);
    let high = level(2_201_005, 30);
    assert_eq!(
        (point(&low, "lt"), point(&low, "rb")),
        ((-150, -50), (150, 50))
    );
    assert_eq!(
        (point(&high, "lt"), point(&high, "rb")),
        ((-170, -70), (170, 70))
    );
    assert_eq!(
        (
            integer_property(&low, "mad"),
            integer_property(&high, "mad")
        ),
        (Some(2), Some(60))
    );
    let lucky = level(4_001_344, 20);
    assert_eq!(integer_property(&lucky, "damage"), Some(150));
    assert_eq!(integer_property(&lucky, "bulletCount"), Some(2));
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes v83 skill data to target/ui-previews/skill-audit.csv"]
fn audit_v83_skill_assets() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let skills = NxArchive::open(Path::new(&data_dir).join("Skill.nx")).unwrap();
    let strings = NxArchive::open(Path::new(&data_dir).join("String.nx")).unwrap();
    let jobs = [
        0, 100, 110, 111, 112, 120, 121, 122, 130, 131, 132, 200, 210, 211, 212, 220, 221, 222,
        230, 231, 232, 300, 310, 311, 312, 320, 321, 322, 400, 410, 411, 412, 420, 421, 422, 500,
        510, 511, 512, 520, 521, 522, 1500, 1510, 1511,
    ];
    let mut csv = String::from(
        "skill_id,name,level,damage,mad,fixed,targets,hits,bullets,range,lt_x,lt_y,rb_x,rb_y,action,effect,hit,ball,position_rule_ground,position_rule_air,position_rule_climbing\n",
    );
    let mut count = 0;
    for job in jobs {
        let Some(tree) = skills
            .root()
            .resolve(&format!("{job:03}.img/skill"))
            .unwrap()
        else {
            continue;
        };
        for skill in tree.children().unwrap() {
            let Ok(id) = skill.name().unwrap().parse::<i32>() else {
                continue;
            };
            if id / 10_000 != job {
                continue;
            }
            let Some(levels) = skill.child("level").unwrap() else {
                continue;
            };
            let name = strings
                .root()
                .resolve(&format!("Skill.img/{id:07}"))
                .unwrap()
                .and_then(|node| string_property(&node, "name"))
                .unwrap_or_default()
                .replace('"', "\"\"");
            let present = |key| skill.child(key).unwrap().is_some();
            for level in levels.children().unwrap() {
                let Ok(number) = level.name().unwrap().parse::<u16>() else {
                    continue;
                };
                let property = |key| {
                    integer_property(&level, key)
                        .map(|v| v.to_string())
                        .unwrap_or_default()
                };
                let point = |key| match level.child(key).unwrap().and_then(|n| n.value().ok()) {
                    Some(NodeValue::Vector { x, y }) => (x.to_string(), y.to_string()),
                    _ => (String::new(), String::new()),
                };
                let (lx, ly) = point("lt");
                let (rx, ry) = point("rb");
                use openstory_core::combat::skill_position_allows_cast as allows;
                csv.push_str(&format!("{id},\"{name}\",{number},{},{},{},{},{},{},{},{lx},{ly},{rx},{ry},{},{},{},{},{},{},{}\n",
                    property("damage"), property("mad"), property("fixdamage"), property("mobCount"),
                    property("attackCount"), property("bulletCount"), property("range"),
                    present("action"), present("effect"), present("hit"), present("ball"),
                    allows(id, true, false), allows(id, false, false), allows(id, false, true)));
                count += 1;
            }
        }
    }
    assert!(count > 1000, "unexpectedly few v83 skill levels: {count}");
    let output = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews");
    std::fs::create_dir_all(&output).unwrap();
    std::fs::write(output.join("skill-audit.csv"), csv).unwrap();
    println!("Wrote {count} skill-level rows to target/ui-previews/skill-audit.csv");
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks v83 skill actions"]
fn single_skill_action_is_available_for_two_handed_weapons() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let skills = NxArchive::open(Path::new(&data_dir).join("Skill.nx")).unwrap();
    let mut look = openstory_protocol::CharacterLook::default();
    look.weapon_id = 1_440_000;
    assert_eq!(
        character_skill_action_name(&skills, &look, 1_311_006, 1)
            .unwrap()
            .as_deref(),
        Some("alert3")
    );
}

#[test]
fn special_action_rotation_transforms_pixels_and_bounds() {
    let mut sprites = vec![DecodedSprite {
        texture_key: "action-test".to_owned(),
        rect: SpriteRect {
            x: 2.0,
            y: 3.0,
            width: 2.0,
            height: 1.0,
            blend_mode: BlendMode::Alpha,
        },
        depth_order: 0,
        texture_width: 2,
        texture_height: 1,
        pixels: vec![1, 2, 3, 4, 5, 6, 7, 8].into(),
    }];
    transform_action_sprites(&mut sprites, (0.0, 0.0), false, 90);
    assert_eq!(
        (
            sprites[0].rect.x,
            sprites[0].rect.y,
            sprites[0].rect.width,
            sprites[0].rect.height
        ),
        (-4.0, 2.0, 1.0, 2.0)
    );
    assert_eq!(
        (sprites[0].texture_width, sprites[0].texture_height),
        (1, 2)
    );
    assert_eq!(&*sprites[0].pixels, &[1, 2, 3, 4, 5, 6, 7, 8]);
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews/pirate-actions.png"]
fn pirate_skill_actions_use_authored_body_sequences() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let characters = NxArchive::open(Path::new(&data_dir).join("Character.nx")).unwrap();
    let skills = NxArchive::open(Path::new(&data_dir).join("Skill.nx")).unwrap();
    let mut look = fixture_look();
    look.equips.retain(|(slot, _)| *slot != -11);
    look.weapon_id = 1_482_000;
    look.equips.push((-11, look.weapon_id));
    let mut sprites = Vec::new();
    let frames = append_character_animations(
        &mut sprites,
        &characters,
        &look,
        128.0,
        160.0,
        &mut MapArtCache::default(),
    )
    .unwrap();
    for action in [
        "straight",
        "somersault",
        "backspin",
        "doubleupper",
        "screw",
        "shockwave",
        "doublefire",
        "fireburner",
        "cannon",
        "torpedo",
        "wave",
    ] {
        let motion = AvatarMotion::Attack(pirate_action_visual_stance(action).unwrap());
        assert!(
            frames.iter().any(|frame| frame.motion == motion),
            "missing authored action {action}"
        );
    }
    let mut canvas = vec![0_u8; 768 * 320 * 4];
    for pixel in canvas.chunks_exact_mut(4) {
        pixel.copy_from_slice(&[32, 32, 32, 255]);
    }
    for (row, (skill, action)) in [(5_001_001, "straight"), (5_001_002, "somersault")]
        .into_iter()
        .enumerate()
    {
        let visual = character_skill_visual_stance(&skills, &look, skill, 1).unwrap();
        assert_eq!(Some(visual), pirate_action_visual_stance(action));
        let selected: Vec<_> = frames
            .iter()
            .filter(|frame| frame.motion == AvatarMotion::Attack(visual))
            .collect();
        assert!(selected.len() >= 2, "missing {action} frames");
        if action == "straight" {
            assert_eq!(
                selected
                    .iter()
                    .map(|frame| frame.delay_ms)
                    .collect::<Vec<_>>(),
                [240, 360]
            );
        }
        if action == "somersault" {
            assert!(selected.iter().any(|frame| {
                sprites[frame.sprites.clone()]
                    .iter()
                    .any(|sprite| sprite.texture_key.contains(":action-rotate90"))
            }));
        }
        for (column, frame) in selected.iter().take(5).enumerate() {
            assert!(frame.delay_ms > 0);
            for sprite in &sprites[frame.sprites.clone()] {
                let mut rect = sprite.rect;
                rect.x += column as f32 * 120.0;
                rect.y += row as f32 * 150.0;
                let copy = DecodedSprite {
                    texture_key: sprite.texture_key.clone(),
                    rect,
                    depth_order: sprite.depth_order,
                    texture_width: sprite.texture_width,
                    texture_height: sprite.texture_height,
                    pixels: sprite.pixels.clone(),
                };
                composite_sprite(&mut canvas, 768, 320, &copy);
            }
        }
    }
    let output =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews/pirate-actions.png");
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    write_png(&output, 768, 320, &canvas).unwrap();
}

#[test]
fn defined_area_ranges_ignore_projectile_range_adjustments() {
    assert_eq!(area_attack_range_parameters(6, true, 1.5, 200), (1.0, 0));
    assert_eq!(area_attack_range_parameters(1, true, 1.5, 200), (1.5, 200));
    assert_eq!(area_attack_range_parameters(6, false, 1.5, 200), (1.5, 200));
}

#[test]
fn server_kill_waits_for_pending_hit_before_death_or_removal() {
    let flight = projectile_flight_duration(0.0, 400.0, 6);
    assert!(flight > Duration::from_millis(400));
    assert!(flight < Duration::from_secs(2));

    let mut scene = scene_with_mob();
    scene.schedule_mob_attack_impact(
        1,
        Arc::new(Vec::new()),
        false,
        None,
        Some((
            openstory_protocol::MobDamage {
                object_id: 1,
                damage: 123,
            },
            false,
            0.0,
        )),
        false,
        Duration::from_millis(80),
    );
    scene.kill_mob(1, 1);
    assert!(!scene.mobs[&1].dying);
    scene.advance_mobs(9);
    assert!(!scene.mobs[&1].dying);
    assert!(scene.damage_numbers.is_empty());
    scene.advance_mobs(1);
    assert!(scene.mobs[&1].dying);
    assert_eq!(scene.damage_numbers.len(), 1);

    let mut scene = scene_with_mob();
    scene.schedule_mob_attack_impact(
        1,
        Arc::new(Vec::new()),
        false,
        None,
        Some((
            openstory_protocol::MobDamage {
                object_id: 1,
                damage: 123,
            },
            false,
            0.0,
        )),
        false,
        Duration::from_millis(80),
    );
    scene.kill_mob(1, 0);
    assert!(scene.mobs.contains_key(&1));
    scene.advance_mobs(9);
    assert!(scene.mobs.contains_key(&1));
    assert!(scene.damage_numbers.is_empty());
    scene.advance_mobs(1);
    assert!(!scene.mobs.contains_key(&1));
    assert_eq!(scene.damage_numbers.len(), 1);

    let mut scene = scene_with_mob();
    scene.kill_mob(1, 0);
    assert!(!scene.mobs.contains_key(&1));
}

#[test]
fn killing_hit_effect_finishes_after_monster_death_or_removal() {
    let hit = SkillHitEffectAnimation {
        pos: 1,
        z: 1,
        frames: vec![
            ProjectileFrameRuntime {
                delay: Duration::from_millis(80),
                sprites: Vec::new(),
            };
            2
        ],
    };
    for animation in [0, 1, 2] {
        let mut scene = scene_with_mob();
        scene.schedule_mob_attack_impact(
            1,
            Arc::new(vec![hit.clone()]),
            true,
            None,
            None,
            false,
            Duration::from_millis(80),
        );
        scene.kill_mob(1, animation);
        scene.advance_mobs(10);
        assert_eq!(scene.detached_mob_hit_effects.len(), 1);
        let effect = &scene.detached_mob_hit_effects[0];
        assert_eq!((effect.x, effect.y), (100.0, 0.0));
        assert!(effect.effect.flip_x);
        assert_eq!(effect.effect.frame_index, 0);
        let frame = MapEntityDrawFrame::new(&scene, 100);
        assert!(
            frame
                .actors(MapEntityDrawPass::Layer(0))
                .iter()
                .any(|actor| matches!(actor.3, MapActor::DetachedMobHitEffect(_)))
        );
        if animation == 0 {
            assert!(!scene.mobs.contains_key(&1));
        } else {
            assert!(scene.mobs[&1].dying);
        }
        scene.advance_mobs(10);
        assert_eq!(scene.detached_mob_hit_effects[0].effect.frame_index, 1);
        scene.advance_mobs(10);
        assert!(scene.detached_mob_hit_effects.is_empty());
    }

    let mut scene = scene_with_mob();
    scene.show_mob_hit_effects(1, &[hit], false);
    scene.show_mob_skill_visual(
        1,
        vec![ProjectileFrameRuntime {
            delay: Duration::from_millis(80),
            sprites: Vec::new(),
        }],
        1,
        Some((openstory_protocol::MobStatusMaskGroup::Second, 0x1000)),
    );
    scene.kill_mob(1, 0);
    assert_eq!(scene.detached_mob_hit_effects.len(), 1);
    assert!(scene.detached_mob_hit_effects[0].effect.status.is_none());
}

#[test]
fn mob_hit_reaction_uses_push_threshold_and_attack_direction() {
    let mut scene = scene_with_mob();
    let mob = scene.mobs.get_mut(&1).unwrap();
    mob.control_mode = 1;
    mob.traits.can_move = true;
    mob.traits.knockback = 50;
    mob.animations.insert(
        MobMotion::Hit,
        vec![MobFrameRuntime {
            delay: Duration::from_millis(100),
            head_offset: None,
            sprites: Vec::new(),
        }],
    );

    scene.apply_mob_damage_reaction(1, 49, true);
    assert_eq!(scene.mobs[&1].motion, MobMotion::Stand);
    assert!(!scene.mobs[&1].movement_dirty);

    scene.apply_mob_damage_reaction(1, 50, true);
    let mob = &scene.mobs[&1];
    assert_eq!(mob.motion, MobMotion::Hit);
    assert!(mob.server_flip);
    assert_eq!(mob.server_stance, 8);
    assert_eq!(mob.ai_counter, 170);
    assert!(mob.movement_dirty);

    scene.apply_mob_damage_reaction(1, 50, false);
    assert!(!scene.mobs[&1].server_flip);
    assert_eq!(scene.mobs[&1].server_stance, 9);
}

#[test]
fn mob_knockback_uses_attacker_position_for_immediate_and_delayed_hits() {
    for (attacker_x, effect_flip, delay, expected_left) in [
        (0.0, true, Duration::ZERO, false),
        (200.0, false, Duration::from_millis(8), true),
    ] {
        let mut scene = scene_with_mob();
        let mob = scene.mobs.get_mut(&1).unwrap();
        mob.control_mode = 1;
        mob.traits.can_move = true;
        mob.server_flip = !expected_left;
        mob.animations.insert(
            MobMotion::Hit,
            vec![MobFrameRuntime {
                delay: Duration::from_millis(100),
                head_offset: None,
                sprites: Vec::new(),
            }],
        );
        scene.schedule_mob_attack_impact(
            1,
            Arc::new(Vec::new()),
            effect_flip,
            Some(attacker_x),
            Some((
                openstory_protocol::MobDamage {
                    object_id: 1,
                    damage: 50,
                },
                false,
                0.0,
            )),
            false,
            delay,
        );
        // A delayed hit retains the attacker's position at the time of attack.
        scene.player.x = 1000.0;
        if !delay.is_zero() {
            scene.advance_mobs(1);
        }
        assert_eq!(scene.mobs[&1].server_flip, expected_left);
        assert_eq!(scene.mobs[&1].motion, MobMotion::Hit);
    }
}

#[test]
fn delayed_damage_survives_mob_removal_and_expires() {
    let mut scene = scene_with_mob();
    for (damage, critical, stack_offset) in [(123, false, 0.0), (456, true, 30.0), (0, false, 66.0)]
    {
        scene.schedule_mob_attack_impact(
            1,
            Arc::new(Vec::new()),
            false,
            None,
            Some((
                openstory_protocol::MobDamage {
                    object_id: 1,
                    damage,
                },
                critical,
                stack_offset,
            )),
            false,
            Duration::from_millis(80),
        );
    }
    assert!(scene.damage_numbers.is_empty());
    scene.mobs.remove(&1);
    scene.advance_mobs(9);
    assert!(scene.damage_numbers.is_empty());
    scene.advance_mobs(1);
    assert_eq!(scene.damage_numbers.len(), 3);
    assert_eq!(scene.damage_numbers[0].digits, [1, 2, 3]);
    assert_eq!(scene.damage_numbers[1].digits, [4, 5, 6]);
    assert!(scene.damage_numbers[1].critical);
    assert!(scene.damage_numbers[2].miss);
    assert_eq!(
        scene.damage_numbers[0].world_y - scene.damage_numbers[1].world_y,
        30.0
    );
    assert!(scene.pending_mob_attack_impacts.is_empty());
    scene.advance_mobs(188);
    assert!(scene.damage_numbers.is_empty());
}

#[test]
fn remote_magic_damage_ignores_critical_display_flags() {
    let mut scene = scene_with_mob();
    scene.apply_remote_attack(
        openstory_protocol::RemoteCharacterAttack {
            attacker_id: 7,
            attack_type: openstory_protocol::RemoteAttackType::Magic,
            skill_level: 1,
            skill_id: 2_100_000,
            display: 0,
            to_left: false,
            stance: 0,
            speed: 6,
            bullet_id: 0,
            hit_count: 1,
            targets: vec![openstory_protocol::RemoteAttackTarget {
                object_id: 1,
                damage_lines: vec![openstory_protocol::RemoteAttackDamage {
                    damage: 123,
                    critical: true,
                }],
            }],
        },
        None,
        Vec::new(),
        vec![Duration::ZERO],
        None,
    );
    scene.advance_mobs(1);

    assert_eq!(scene.damage_numbers.len(), 1);
    assert_eq!(scene.damage_numbers[0].digits, [1, 2, 3]);
    assert!(!scene.damage_numbers[0].critical);
}

#[test]
fn delayed_projectile_hit_is_canceled_after_target_removal() {
    let mut scene = scene_with_mob();
    scene.schedule_mob_attack_impact(
        1,
        Arc::new(Vec::new()),
        false,
        None,
        Some((
            openstory_protocol::MobDamage {
                object_id: 1,
                damage: 123,
            },
            false,
            0.0,
        )),
        true,
        Duration::from_millis(80),
    );
    scene.mobs.remove(&1);
    scene.advance_mobs(10);
    assert!(scene.damage_numbers.is_empty());
    assert!(scene.pending_mob_attack_impacts.is_empty());
}

#[test]
fn combat_passives_follow_upstream_job_eligibility() {
    assert!(character_can_use_skill(112, 1_100_000));
    assert!(character_can_use_skill(132, 1_320_006));
    assert!(character_can_use_skill(112, 1_004));
    assert!(!character_can_use_skill(112, 1_200_000));
    assert!(!character_can_use_skill(112, 1_320_006));
}

#[test]
fn base_accuracy_uses_v83_class_coefficients() {
    assert_eq!(base_character_accuracy(100, 100, 50), 105);
    assert_eq!(base_character_accuracy(200, 100, 50), 105);
    assert_eq!(base_character_accuracy(300, 100, 50), 75);
    assert_eq!(base_character_accuracy(411, 100, 50), 75);
    assert_eq!(base_character_accuracy(1311, 100, 50), 75);
}

#[test]
fn player_physical_hit_chance_obeys_v83_accuracy_thresholds() {
    assert_eq!(player_physical_hit_chance(0, 30, 30, 10.0), 0.0);
    assert_eq!(player_physical_hit_chance(37, 30, 30, 10.0), 1.0);
    assert_eq!(player_physical_hit_chance(18, 30, 30, 10.0), 0.0);
    assert!(player_physical_hit_chance(28, 30, 30, 10.0) > 0.5);
    assert!(
        player_physical_hit_chance(28, 30, 40, 10.0) < player_physical_hit_chance(28, 30, 30, 10.0)
    );
    assert_eq!(player_physical_hit_chance(1, 30, 30, 0.0), 1.0);
}

#[test]
fn magic_hit_chance_uses_int_luck_level_and_monster_avoid() {
    assert_eq!(magic_hit_chance(0, 0, 30, 30, 9.0), 0.0);
    assert_eq!(magic_hit_chance(100, 0, 30, 30, 9.0), 1.0);
    assert!(magic_hit_chance(50, 0, 30, 30, 9.0) > 0.0);
    assert!(magic_hit_chance(50, 0, 30, 40, 9.0) < magic_hit_chance(50, 0, 30, 30, 9.0));
    assert_eq!(magic_hit_chance(50, 50, 30, 30, 9.0), 1.0);
}

#[test]
fn magic_damage_uses_spell_power_and_each_spells_mastery() {
    assert!((v83_skill_mastery(0) - 0.10).abs() < 1e-9);
    assert!((v83_skill_mastery(1) - 0.15).abs() < 1e-9);
    assert!((v83_skill_mastery(10) - 0.60).abs() < 1e-9);
    let (min_low, max_low) = v83_spell_damage_range(300, 200, 40, 1);
    let (min_high, max_high) = v83_spell_damage_range(300, 200, 40, 10);
    assert!(min_high > min_low);
    assert_eq!(max_high, max_low);
    assert!((max_high - 560.0).abs() < 0.001);
    let (min_strong, max_strong) = v83_spell_damage_range(300, 200, 80, 10);
    assert_eq!(min_strong, min_high * 2.0);
    assert_eq!(max_strong, max_high * 2.0);
    assert_eq!(v83_spell_damage_range(300, 200, 0, 10), (0.0, 0.0));
}

#[test]
fn ranged_buffs_do_not_require_ammunition_but_attacks_do() {
    let mut character = openstory_protocol::CharacterInfo::default();
    character.stats.job = 310;
    character.stats.hp = 100;
    character.stats.mp = 100;
    character.look.weapon_id = 1_452_000;
    character.look.equips.push((-11, 1_452_000));
    let mut skill = preview_skill_entry();
    skill.id = 3_101_004;
    skill.attack = false;
    skill.stat_buff = true;
    skill.bullet_cost = 1;
    assert_eq!(skill_use_block_reason(&skill, &character, None), None);
    skill.id = 3_001_004;
    skill.attack = true;
    skill.stat_buff = false;
    assert_eq!(
        skill_use_block_reason(&skill, &character, None),
        Some("You do not have enough ammunition to use that skill.")
    );
}

#[test]
fn weapon_masteries_follow_each_class_and_advancement() {
    for (job, weapon, expected) in [
        (111, 130, 1_100_000),
        (121, 130, 1_200_000),
        (121, 132, 1_200_001),
        (131, 143, 1_300_000),
        (311, 145, 3_100_000),
        (321, 146, 3_200_000),
        (411, 147, 4_100_000),
        (421, 133, 4_200_000),
        (511, 148, 5_100_001),
        (521, 149, 5_200_000),
        (1511, 148, 15_100_001),
    ] {
        assert_eq!(
            weapon_mastery_skills(weapon)
                .iter()
                .copied()
                .find(|id| character_can_use_skill(job, *id)),
            Some(expected)
        );
    }
    assert!(
        weapon_mastery_skills(145)
            .iter()
            .all(|id| !character_can_use_skill(321, *id))
    );
}

#[test]
fn lucky_seven_and_triple_throw_use_luck_and_total_attack() {
    let mut attack = BasicAttackStats {
        is_skill: true,
        weapon_type: 147,
        attack_type: openstory_protocol::AttackType::Ranged,
        projectile_id: Some(2_070_000),
        attack_class: 0,
        speed: 6,
        level: 30,
        minimum_damage: 10.0,
        maximum_damage: 20.0,
        magic_total: 0,
        total_intelligence: 0,
        total_luck: 200,
        total_weapon_attack: 40,
        magic_damage: false,
        element: None,
        skill_damage_multiplier: 1.0,
        fixed_damage: None,
        accuracy: 100,
        critical: 0.0,
    };
    for id in [4_001_344, 4_121_007, 14_001_004] {
        apply_special_skill_damage_range(&mut attack, id);
        assert_eq!(
            (attack.minimum_damage, attack.maximum_damage),
            (200.0, 400.0)
        );
    }
    attack.minimum_damage = 10.0;
    attack.maximum_damage = 20.0;
    apply_special_skill_damage_range(&mut attack, 4_111_005);
    assert_eq!((attack.minimum_damage, attack.maximum_damage), (10.0, 20.0));
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks v83 element metadata"]
fn v83_archives_expose_spell_and_monster_elements() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let skills = NxArchive::open(Path::new(&data_dir).join("Skill.nx")).unwrap();
    let mobs = NxArchive::open(Path::new(&data_dir).join("Mob.nx")).unwrap();
    let fire_arrow = skills
        .root()
        .resolve("210.img/skill/2101004")
        .unwrap()
        .unwrap();
    let mob = mobs.root().resolve("4230100.img/info").unwrap().unwrap();
    let spell = string_property(&fire_arrow, "elemAttr").unwrap();
    let resistances = parse_mob_elemental_resistances(&string_property(&mob, "elemAttr").unwrap());
    assert_eq!(
        elemental_effectiveness(spell.bytes().next(), resistances),
        1.5
    );
    assert_eq!(elemental_effectiveness(Some(b'I'), resistances), 0.5);
}

#[test]
fn elemental_damage_uses_v83_mob_resistance_data() {
    let values = parse_mob_elemental_resistances("I2F3L1S4");
    assert_eq!(elemental_effectiveness(Some(b'f'), values), 1.5);
    assert_eq!(elemental_effectiveness(Some(b'I'), values), 0.5);
    assert_eq!(elemental_effectiveness(Some(b'L'), values), 0.0);
    assert_eq!(elemental_effectiveness(Some(b'S'), values), 1.0);
    assert_eq!(elemental_effectiveness(Some(b'H'), values), 1.0);
    assert_eq!(
        parse_mob_elemental_resistances("F3I?X2H"),
        [3, 0, 0, 0, 0, 0]
    );

    let mut scene = scene_with_mob();
    let mut mob = scene.mobs[&1].traits;
    mob.elemental_resistances = values;
    let mut attack = BasicAttackStats {
        is_skill: true,
        weapon_type: 137,
        attack_type: openstory_protocol::AttackType::Magic,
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
        magic_damage: true,
        element: Some(b'F'),
        skill_damage_multiplier: 1.0,
        fixed_damage: None,
        accuracy: 100,
        critical: 0.0,
    };
    assert_eq!(basic_attack_damage(&mut scene, attack, mob), (150, false));
    attack.element = Some(b'I');
    assert_eq!(basic_attack_damage(&mut scene, attack, mob), (50, false));
    attack.element = Some(b'L');
    assert_eq!(basic_attack_damage(&mut scene, attack, mob), (1, false));
}

#[test]
fn damage_roll_preserves_critical_for_local_presentation() {
    let mut scene = scene_with_mob();
    let mob = scene.mobs[&1].traits;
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
        magic_total: 0,
        total_intelligence: 100,
        total_luck: 0,
        total_weapon_attack: 0,
        magic_damage: false,
        element: None,
        skill_damage_multiplier: 1.0,
        fixed_damage: None,
        accuracy: 100,
        critical: 0.0,
    };
    assert_eq!(basic_attack_damage(&mut scene, attack, mob), (100, false));
    attack.critical = 1.0;
    assert_eq!(basic_attack_damage(&mut scene, attack, mob), (150, true));
    attack.magic_damage = true;
    assert_eq!(basic_attack_damage(&mut scene, attack, mob), (100, false));
    attack.magic_damage = false;
    attack.attack_type = openstory_protocol::AttackType::Magic;
    assert_eq!(basic_attack_damage(&mut scene, attack, mob), (100, false));
    attack.attack_type = openstory_protocol::AttackType::Close;
    attack.fixed_damage = Some(10);
    assert_eq!(basic_attack_damage(&mut scene, attack, mob), (10, false));
    attack.fixed_damage = Some(1_000_001);
    assert_eq!(
        basic_attack_damage(&mut scene, attack, mob),
        (99_999, false)
    );
}

#[test]
fn physical_skill_percentage_applies_after_monster_defense() {
    let mut scene = scene_with_mob();
    let mut mob = scene.mobs[&1].traits;
    mob.physical_defense = 20.0;
    let attack = BasicAttackStats {
        is_skill: true,
        weapon_type: 130,
        attack_type: openstory_protocol::AttackType::Close,
        projectile_id: None,
        attack_class: 0,
        speed: 6,
        level: 1,
        minimum_damage: 100.0,
        maximum_damage: 100.0,
        magic_total: 0,
        total_intelligence: 0,
        total_luck: 0,
        total_weapon_attack: 0,
        magic_damage: false,
        element: None,
        skill_damage_multiplier: 2.0,
        fixed_damage: None,
        accuracy: 100,
        critical: 0.0,
    };
    let (damage, _) = basic_attack_damage(&mut scene, attack, mob);
    assert!((176..=180).contains(&damage));
}

#[test]
fn mob_damage_and_hit_rate_use_upstream_v83_formulas() {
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
        magic_total: 0,
        total_intelligence: 100,
        total_luck: 0,
        total_weapon_attack: 0,
        magic_damage: false,
        element: None,
        skill_damage_multiplier: 1.0,
        fixed_damage: None,
        accuracy: 100,
        critical: 0.0,
    };
    let mut scene = scene_with_mob();
    scene.attack_random_state = 1;
    let mut mob = scene.mobs[&1].traits;
    mob.level = 5;
    mob.physical_defense = 10.0;
    mob.magic_defense = 20.0;
    assert_eq!(basic_attack_damage(&mut scene, attack, mob), (90, false));

    scene.attack_random_state = 1;
    attack.magic_damage = true;
    let magic_damage = basic_attack_damage(&mut scene, attack, mob).0;
    assert!((87..=89).contains(&magic_damage));

    scene.attack_random_state = 0x1234_5678;
    attack.magic_damage = false;
    attack.accuracy = 1;
    mob.avoid = 100.0;
    assert_eq!(basic_attack_damage(&mut scene, attack, mob), (0, false));

    scene.attack_random_state = 0x1234_5678;
    attack.accuracy = 10_000;
    assert!(basic_attack_damage(&mut scene, attack, mob).0 > 0);
}

#[test]
#[ignore = "requires local NX assets; writes target/ui-previews combat screenshots"]
fn render_combat_damage_preview() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").expect("set OPENSTORY_DATA_DIR");
    let archive = |name: &str| NxArchive::open(Path::new(&data_dir).join(name)).unwrap();
    let effects = archive("Effect.nx");
    let mobs = archive("Mob.nx");
    let maps = archive("Map.nx");
    let characters = archive("Character.nx");
    let font = load_system_font().unwrap();
    let mut scene = scene_with_mob();
    let mut sprites = gameplay_backdrop(&maps, &characters, &font).unwrap();
    let mut mob_sprites = Vec::new();
    append_sprite(
        &mut mob_sprites,
        &mobs,
        "0100100.img/stand/0",
        512.0,
        GAMEPLAY_CAMERA_CENTER_Y,
        1.0,
    )
    .unwrap();
    scene
        .mobs
        .get_mut(&1)
        .unwrap()
        .animations
        .get_mut(&MobMotion::Stand)
        .unwrap()[0]
        .sprites[0]
        .1 = mob_sprites[0].rect;
    mob_sprites[0].rect.x += 100.0;
    sprites.extend(mob_sprites);
    for (damage, critical, stack_offset) in
        [(123, false, 0.0), (4567, true, 30.0), (0, false, 66.0)]
    {
        scene.schedule_mob_attack_impact(
            1,
            Arc::new(Vec::new()),
            false,
            None,
            Some((
                openstory_protocol::MobDamage {
                    object_id: 1,
                    damage,
                },
                critical,
                stack_offset,
            )),
            false,
            Duration::ZERO,
        );
    }
    let mut art = Vec::new();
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
                &mut art,
                &effects,
                &format!("BasicEff.img/{state}/{digit}"),
                0.0,
                0.0,
                1.0,
            )
            .unwrap();
        }
    }
    append_sprite(
        &mut art,
        &effects,
        "BasicEff.img/NoRed0/Miss",
        0.0,
        0.0,
        1.0,
    )
    .unwrap();
    let glyphs = art
        .iter()
        .enumerate()
        .map(|(index, sprite)| DamageGlyph {
            uv: [index as f32, 0.0, 0.0, 0.0],
            width: sprite.rect.width,
            height: sprite.rect.height,
            origin_x: -sprite.rect.x,
            origin_y: -sprite.rect.y,
        })
        .collect::<Vec<_>>();
    let output = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews");
    fs::create_dir_all(&output).unwrap();
    for (name, elapsed) in [
        ("combat-damage", Duration::ZERO),
        ("combat-damage-fading", Duration::from_millis(750)),
    ] {
        let mut pixels = compose_scene(&sprites, CANVAS_WIDTH, CANVAS_HEIGHT);
        for number in &mut scene.damage_numbers {
            number.elapsed = elapsed;
            for_each_damage_glyph(
                number,
                scene.camera_offset,
                &glyphs,
                |glyph, x, y, opacity| {
                    let source = &art[glyph.uv[0] as usize];
                    let mut sprite = DecodedSprite {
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
                    let mut faded = sprite.pixels.to_vec();
                    for pixel in faded.chunks_exact_mut(4) {
                        pixel[3] = (f32::from(pixel[3]) * opacity) as u8;
                    }
                    sprite.pixels = faded.into();
                    composite_sprite(&mut pixels, CANVAS_WIDTH, CANVAS_HEIGHT, &sprite);
                },
            );
        }
        for (width, height) in PREVIEW_SIZES {
            let resized = scale_to_viewport(&pixels, width, height);
            write_png(
                &output.join(format!("{name}-{width}x{height}.png")),
                width,
                height,
                &resized,
            )
            .unwrap();
        }
    }
}

fn scene_with_roaming_mob(mode: i8, flying: bool) -> MapSceneRuntime {
    let mut scene = scene_with_mob();
    scene.footholds = Some(
        FootholdTree::new(vec![Foothold {
            id: 1,
            previous: 0,
            next: 0,
            layer: 1,
            x1: -2000,
            y1: 0,
            x2: 2000,
            y2: 0,
        }])
        .unwrap(),
    );
    let mob = scene.mobs.get_mut(&1).unwrap();
    mob.control_mode = mode;
    mob.traits.can_move = true;
    mob.traits.can_fly = flying;
    mob.traits.speed = 0.1;
    mob.traits.fly_speed = 0.05;
    mob.body.foothold_id = 1;
    mob.body.on_ground = true;
    mob.body.flags.turn_at_edges = true;
    if flying {
        mob.body.mode = PhysicsMode::Flying;
    }
    mob.animations.insert(
        MobMotion::Move,
        vec![MobFrameRuntime {
            delay: Duration::from_millis(100),
            head_offset: None,
            sprites: Vec::new(),
        }],
    );
    mob.choose_next_move();
    scene
}

#[test]
fn controlled_mobs_roam_independently_of_player_position_and_control_mode() {
    for flying in [false, true] {
        let mut reference = scene_with_roaming_mob(1, flying);
        reference.player.x = -1000.0;
        let mut aggressive = scene_with_roaming_mob(2, flying);
        aggressive.player.x = 100.0;
        aggressive.mark_mob_attacked(1);
        let mut paused = false;
        let mut moved = false;
        for _ in 0..1000 {
            let expected_packets = reference.advance_mobs(1);
            let packets = aggressive.advance_mobs(1);
            let expected = &reference.mobs[&1];
            let actual = &aggressive.mobs[&1];
            assert_eq!(actual.body, expected.body);
            assert_eq!(actual.motion, expected.motion);
            assert_eq!(actual.server_stance, expected.server_stance);
            assert_eq!(packets, expected_packets);
            paused |= actual.motion == MobMotion::Stand;
            moved |= actual.motion == MobMotion::Move;
        }
        assert!(paused && moved, "mobs should alternate roaming and pauses");
    }
}

#[test]
fn controlled_mobs_walk_through_the_player_instead_of_parking_beside_them() {
    for mode in [1, 2] {
        let mut scene = scene_with_roaming_mob(mode, false);
        scene.player.x = 120.0;
        scene.mark_mob_attacked(1);
        let mob = scene.mobs.get_mut(&1).unwrap();
        mob.server_flip = true;
        mob.refresh_server_stance();
        scene.advance_mobs(100);
        let mob = &scene.mobs[&1];
        assert_eq!(mob.motion, MobMotion::Move);
        assert!(mob.x > scene.player.x + 32.0);
        assert!(!mob.nameplate_remaining.is_zero());
    }
}

#[test]
fn releasing_mob_control_stops_local_roaming() {
    let mut scene = scene_with_roaming_mob(2, false);
    scene.advance_mobs(50);
    scene.set_mob_control(1, 0);
    let before = scene.mobs[&1].body.clone();
    assert!(scene.advance_mobs(100).is_empty());
    assert_eq!(scene.mobs[&1].body, before);
}

#[test]
fn contact_hits_preserve_ladder_and_rope_until_the_player_exits() {
    for is_ladder in [true, false] {
        let mut scene = scene_with_mob();
        let ladder = MapLadder {
            x: 0,
            y1: 10,
            y2: 100,
            is_ladder,
        };
        scene.local_ladder = Some(ladder);
        scene.player.y = 10.0;
        scene.player.mode = PhysicsMode::Fixated;
        scene.apply_local_player_touch_knockback(100, 0.0, 0);
        assert_eq!(scene.local_ladder, Some(ladder));
        assert_eq!(scene.player.mode, PhysicsMode::Fixated);
        assert_eq!(scene.player.horizontal_speed, 0.0);
        assert_eq!(scene.player.vertical_force, 0.0);

        scene.local_ladder = None;
        scene.player.mode = PhysicsMode::Normal;
        scene.apply_local_player_touch_knockback(100, -1.0, 0);
        assert_eq!(scene.player.horizontal_speed, -1.5);
        assert_eq!(scene.player.vertical_force, -3.5);
    }
}

#[test]
fn contact_misses_and_stance_prevent_knockback() {
    let mut scene = scene_with_mob();
    scene.apply_local_player_touch_knockback(0, -1.0, 1);
    scene.apply_local_player_touch_knockback(100, 1.0, 1);
    assert_eq!(scene.player.horizontal_speed, 0.0);
    assert_eq!(scene.player.vertical_force, 0.0);
}

#[test]
fn magical_skills_send_magic_attacks_even_without_a_wand_or_staff() {
    use openstory_protocol::{AttackDamageTarget, AttackType, PlayerAttackPacket};
    for weapon_type in [130, 137, 138] {
        let attack_type = player_skill_attack_type(AttackType::Close, weapon_type, Some(true));
        let packet = openstory_protocol::build_player_attack_packet(&PlayerAttackPacket {
            attack_type,
            hit_count: 1,
            skill_id: 2_001_005,
            charge: 0,
            display: 0,
            to_left: false,
            stance: 0,
            speed: 4,
            targets: vec![AttackDamageTarget {
                object_id: 123,
                damage_lines: vec![10],
            }],
        })
        .unwrap();
        assert_eq!(
            u16::from_le_bytes([packet[0], packet[1]]),
            openstory_protocol::OPCODE_MAGIC_ATTACK
        );
    }
    assert_eq!(
        player_skill_attack_type(AttackType::Close, 137, None),
        AttackType::Close
    );
    assert_eq!(
        player_skill_attack_type(AttackType::Close, 130, Some(false)),
        AttackType::Close
    );
}

#[test]
fn map_hazards_hit_on_overlap_and_respect_invincibility() {
    let mut scene = scene_with_mob();
    scene.hazards.push(MapHazard {
        left: 5.0,
        top: -20.0,
        right: 15.0,
        bottom: 5.0,
        damage: 10,
    });
    assert_eq!(scene.check_map_hazard().unwrap().damage, 10);
    scene.show_local_player_damage(10);
    assert!(scene.check_map_hazard().is_none());
    scene.local_invincibility_remaining = Duration::ZERO;
    scene.player.x = 100.0;
    assert!(scene.check_map_hazard().is_none());
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR"]
fn ellinia_thorns_load_from_map_assets() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&data_dir).join("Map.nx")).unwrap();
    let map = archive
        .root()
        .resolve("Map/Map1/101000100.img")
        .unwrap()
        .unwrap();
    let hazards = load_static_map_hazards(&archive, &map).unwrap();
    assert!(
        hazards
            .iter()
            .any(|hazard| hazard.damage == 1 && hazard.left < -9.0 && hazard.right > -9.0)
    );
}

#[test]
fn flying_mobs_turn_back_at_map_bounds() {
    let mut scene = scene_with_mob();
    let tree = FootholdTree::new(vec![Foothold {
        id: 1,
        previous: 0,
        next: 0,
        layer: 1,
        x1: -200,
        y1: 0,
        x2: 200,
        y2: 0,
    }])
    .unwrap();
    let bounds = tree.bounds();
    let mob = scene.mobs.get_mut(&1).unwrap();
    mob.traits.can_fly = true;
    mob.body.x = f64::from(bounds.left_wall) - 30.0;
    mob.body.y = f64::from(bounds.top);
    mob.body.horizontal_speed = -2.0;
    mob.body.vertical_speed = -2.0;
    mob.server_flip = false;
    mob.fly_direction = -1;
    mob.keep_flying_in_bounds(&tree);
    assert_eq!(mob.x, f64::from(bounds.left_wall));
    assert_eq!(mob.y, f64::from(bounds.top));
    assert!(mob.server_flip);
    assert_eq!(mob.fly_direction, 1);
    assert!(mob.movement_dirty);
    mob.body.x = f64::from(bounds.right_wall) + 30.0;
    mob.body.y = f64::from(bounds.bottom) + 30.0;
    mob.body.horizontal_speed = 2.0;
    mob.fly_direction = 1;
    mob.keep_flying_in_bounds(&tree);
    assert_eq!(mob.x, f64::from(bounds.right_wall));
    assert_eq!(mob.y, f64::from(bounds.bottom));
    assert!(!mob.server_flip);
    assert_eq!(mob.fly_direction, -1);
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR"]
fn stone_golem_skills_use_authored_animation_and_server_action() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&data_dir).join("Mob.nx")).unwrap();
    let (_, _, _, _, skills) = append_mob_animations(
        &mut Vec::new(),
        &archive,
        5_130_101,
        &mut MapArtCache::default(),
    )
    .unwrap();
    assert_eq!(skills.get(&(100, 1)), Some(&(1, 84)));
    assert_eq!(skills.get(&(102, 1)), Some(&(1, 84)));

    let mut scene = scene_with_mob();
    let mob = scene.mobs.get_mut(&1).unwrap();
    mob.control_mode = 1;
    mob.skill_actions = skills;
    mob.animations.insert(
        MobMotion::Skill(1),
        vec![MobFrameRuntime {
            delay: Duration::from_millis(100),
            head_offset: None,
            sprites: Vec::new(),
        }],
    );
    let response = openstory_protocol::MobMovementResponse {
        object_id: 1,
        move_id: 1,
        use_skills: true,
        current_mp: 100,
        skill_id: 102,
        skill_level: 1,
    };
    let packet = scene.apply_mob_movement_response(response).unwrap();
    assert_eq!(scene.mobs[&1].motion, MobMotion::Skill(1));
    assert_eq!(packet[9] & !1, 84);
    assert_eq!((packet[10], packet[11]), (102, 1));
    assert_eq!(
        mob_motion_for_action((packet[9] >> 1) as i8),
        Some(MobMotion::Skill(1))
    );
}

#[test]
fn freeze_holds_hit_pose_and_position_until_status_clears() {
    for control_mode in [0, 1] {
        let mut scene = scene_with_mob();
        scene.footholds = Some(
            FootholdTree::new(vec![Foothold {
                id: 1,
                previous: 0,
                next: 0,
                layer: 1,
                x1: -200,
                y1: 0,
                x2: 200,
                y2: 0,
            }])
            .unwrap(),
        );
        let mob = scene.mobs.get_mut(&1).unwrap();
        mob.control_mode = control_mode;
        mob.body.x = 100.0;
        mob.body.y = -80.0;
        mob.x = 100.0;
        mob.y = -80.0;
        mob.body.horizontal_speed = 4.0;
        mob.body.vertical_speed = 3.0;
        mob.server_stance = 2;
        mob.animations.insert(
            MobMotion::Hit,
            vec![
                MobFrameRuntime {
                    delay: Duration::from_millis(8),
                    head_offset: None,
                    sprites: Vec::new(),
                },
                MobFrameRuntime {
                    delay: Duration::from_millis(8),
                    head_offset: None,
                    sprites: Vec::new(),
                },
            ],
        );
        mob.animations.insert(
            MobMotion::Move,
            vec![MobFrameRuntime {
                delay: Duration::from_millis(8),
                head_offset: None,
                sprites: Vec::new(),
            }],
        );
        scene.apply_mob_status(openstory_protocol::MobStatusUpdate {
            object_id: 1,
            first_mask: 0,
            second_mask: 0x100,
            entries: vec![openstory_protocol::MobStatusEntry {
                group: openstory_protocol::MobStatusMaskGroup::Second,
                flag: 0x100,
                value: 1,
                skill_id: 0,
                duration: 1,
            }],
        });
        scene.advance_mobs(50);
        let movement = openstory_protocol::MapMobMovement {
            object_id: 1,
            skill_possible: false,
            action: 0,
            skill_id: 0,
            skill_level: 0,
            option: 0,
            start_x: 100,
            start_y: -80,
            fragments: vec![openstory_protocol::MovementFragment {
                kind: openstory_protocol::MovementKind::Absolute,
                x: 150,
                y: -20,
                stance: 2,
                ..Default::default()
            }],
        };
        scene.apply_mob_movement(movement);
        let mob = &scene.mobs[&1];
        assert_eq!((mob.x, mob.y), (100.0, -80.0));
        assert_eq!(
            (mob.body.horizontal_speed, mob.body.vertical_speed),
            (0.0, 0.0)
        );
        assert_eq!((mob.motion, mob.frame_index), (MobMotion::Hit, 0));
        scene.cancel_mob_status(openstory_protocol::MobStatusCancel {
            object_id: 1,
            first_mask: 0,
            second_mask: 0x100,
        });
        assert_eq!(scene.mobs[&1].motion, MobMotion::Move);
    }
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR"]
fn toy_trojan_box_loads_linked_reactor_art_and_hit_states() {
    let directory = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&directory).join("Reactor.nx")).unwrap();
    let mut sprites = Vec::new();
    let assets = append_reactor_animations(
        &mut sprites,
        &archive,
        2_201_000,
        &mut MapArtCache::default(),
    )
    .unwrap();
    assert!(assets.hittable);
    assert!(!assets.idle.sprites.is_empty());
    assert!(assets.hits.contains_key(&0));
    assert_eq!(sprites[assets.idle.sprites.start].texture_width, 49);
    assert_eq!(sprites[assets.idle.sprites.start].texture_height, 36);
}
