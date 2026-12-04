use super::*;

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
        (Ranged, 147, 4_001_003, 0, 200.0), // Lucky Seven
        (Ranged, 147, 4_001_003, 200, 400.0),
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
        stepped_target_reach(Ranged, 147, 4_001_003, 3, false, 1.0, 0),
        Some(200.0)
    );
    assert_eq!(
        stepped_target_reach(Ranged, 147, 4_111_005, 6, true, 1.0, 0),
        None
    );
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
        magic_damage: false,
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
        (999_999, false)
    );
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
        magic_damage: false,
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
