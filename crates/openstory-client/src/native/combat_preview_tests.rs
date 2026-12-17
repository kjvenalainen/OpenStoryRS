use super::*;

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks Advanced Charge and renders burn artwork"]
fn advanced_charge_damage_and_burn_preview() {
    let directory = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&directory).join("Skill.nx")).unwrap();
    let mut skills = HashMap::new();
    assert_eq!(
        charged_blow_damage_multiplier(&archive, &skills, 1_211_002, 2.0),
        2.0
    );
    for (level, server_percent) in [(1, 260), (5, 300), (10, 350)] {
        skills.insert(
            1_220_010,
            openstory_protocol::SkillEntry {
                id: 1_220_010,
                level,
                ..Default::default()
            },
        );
        let authored = integer_property(
            &learned_skill_level(&archive, &skills, 1_220_010).unwrap(),
            "damage",
        )
        .unwrap() as f64
            / 100.0;
        assert_eq!(authored, f64::from(server_percent) / 100.0);
        assert_eq!(
            charged_blow_damage_multiplier(&archive, &skills, 1_211_002, 2.0),
            authored
        );
        assert_eq!(
            charged_blow_damage_multiplier(&archive, &skills, 1_211_003, 2.0),
            2.0
        );
    }
    let mut sprites = Vec::new();
    let (frames, _, repeat) = append_player_mob_status_impact(
        &mut sprites,
        &archive,
        12_111_005,
        &mut MapArtCache::default(),
    )
    .unwrap()
    .unwrap();
    assert!(repeat && !frames.is_empty());
    let mut canvas = vec![32_u8; 1024 * 768 * 4];
    for pixel in canvas.chunks_exact_mut(4) {
        pixel[3] = 255;
    }
    for (column, frame) in frames.iter().take(4).enumerate() {
        for sprite in &sprites[frame.sprites.clone()] {
            let mut rect = sprite.rect;
            rect.x += column as f32 * 225.0 - 300.0;
            rect.y -= 200.0;
            composite_sprite(
                &mut canvas,
                1024,
                768,
                &DecodedSprite {
                    texture_key: sprite.texture_key.clone(),
                    rect,
                    depth_order: sprite.depth_order,
                    texture_width: sprite.texture_width,
                    texture_height: sprite.texture_height,
                    pixels: sprite.pixels.clone(),
                },
            );
        }
    }
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews/fire-charge-burn.png");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    write_png(&path, 1024, 768, &canvas).unwrap();
}

#[test]
fn white_knight_charge_elements_select_charged_blow_effects() {
    for (skill, element, variant) in [
        (1_211_003, b'F', 2),
        (1_211_004, b'F', 2),
        (1_211_005, b'I', 1),
        (1_211_006, b'I', 1),
        (1_211_007, b'L', 3),
        (1_211_008, b'L', 3),
        (1_221_003, b'H', 5),
        (1_221_004, b'H', 5),
    ] {
        assert_eq!(weapon_charge_element(skill), Some(element));
        assert_eq!(charged_blow_effect_variant(element), Some(variant));
    }
    assert_eq!(charged_blow_effect_variant(b'X'), None);
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks weapon charge damage and expiry"]
fn white_knight_charges_apply_elemental_damage_until_expiry() {
    let directory = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&directory).join("Skill.nx")).unwrap();
    let now = Instant::now();
    let key = character_buff_key(openstory_protocol::BuffMaskGroup::Second, STATUS_WK_CHARGE);
    for (id, element) in [(1_211_003, b'F'), (1_211_005, b'I'), (1_211_007, b'L')] {
        let skills = HashMap::from([(
            id,
            openstory_protocol::SkillEntry {
                id,
                level: 30,
                ..Default::default()
            },
        )]);
        let mut buffs = CharacterBuffs::default();
        buffs.apply(key, 1, id, 1000, now);
        let (damage, actual_element) = warrior_attack_bonuses(&archive, &skills, &buffs, now);
        let level = learned_skill_level(&archive, &skills, id).unwrap();
        assert_eq!(
            damage,
            integer_property(&level, "damage").unwrap() as f64 / 100.0
        );
        assert_eq!(actual_element, Some(element));
        assert_eq!(
            warrior_attack_bonuses(&archive, &skills, &buffs, now + Duration::from_secs(1)),
            (1.0, None)
        );
    }
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews/charged-blow.png"]
fn charged_blow_displays_each_authored_element() {
    let directory = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&directory).join("Skill.nx")).unwrap();
    let mut canvas = vec![32_u8; 1024 * 768 * 4];
    for pixel in canvas.chunks_exact_mut(4) {
        pixel[3] = 255;
    }
    for (row, element) in [b'F', b'I', b'L', b'H'].into_iter().enumerate() {
        let mut sprites = Vec::new();
        let effects = append_skill_use_effects_with_charge(
            &mut sprites,
            &archive,
            1_211_002,
            1,
            100,
            false,
            Some(element),
            &mut MapArtCache::default(),
        )
        .unwrap();
        assert_eq!(effects.len(), 1);
        assert!(!effects[0].frames.is_empty());
        for (column, frame) in effects[0].frames.iter().take(4).enumerate() {
            for sprite in &sprites[frame.sprites.clone()] {
                let mut rect = sprite.rect;
                rect.x += column as f32 * 225.0 - 350.0;
                rect.y += row as f32 * 155.0 - 390.0;
                composite_sprite(
                    &mut canvas,
                    1024,
                    768,
                    &DecodedSprite {
                        texture_key: sprite.texture_key.clone(),
                        rect,
                        depth_order: sprite.depth_order,
                        texture_width: sprite.texture_width,
                        texture_height: sprite.texture_height,
                        pixels: sprite.pixels.clone(),
                    },
                );
            }
        }
    }
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews/charged-blow.png");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    write_png(&path, 1024, 768, &canvas).unwrap();
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks warrior damage buffs against v83 assets"]
fn warrior_damage_buffs_follow_learned_levels_and_expire() {
    let directory = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&directory).join("Skill.nx")).unwrap();
    let skills = [
        (1_111_002, 30),
        (1_120_003, 30),
        (1_211_003, 30),
        (1_221_003, 20),
    ]
    .into_iter()
    .map(|(id, level)| {
        (
            id,
            openstory_protocol::SkillEntry {
                id,
                level,
                ..Default::default()
            },
        )
    })
    .collect();
    let now = Instant::now();
    let mut buffs = CharacterBuffs::default();
    let combo = character_buff_key(openstory_protocol::BuffMaskGroup::Second, BUFFSTAT_COMBO);
    let charge = character_buff_key(openstory_protocol::BuffMaskGroup::Second, STATUS_WK_CHARGE);
    assert_eq!(
        warrior_attack_bonuses(&archive, &skills, &buffs, now),
        (1.0, None)
    );
    buffs.apply(combo, 6, 1_111_002, 1000, now);
    assert_eq!(
        warrior_attack_bonuses(&archive, &skills, &buffs, now),
        (1.7, None)
    );
    buffs.apply(combo, 7, 1_111_002, 1000, now);
    assert_eq!(
        warrior_attack_bonuses(&archive, &skills, &buffs, now),
        (1.74, None)
    );
    buffs.cancel_masks(0, BUFFSTAT_COMBO);
    buffs.apply(charge, 1, 1_211_003, 1000, now);
    assert_eq!(
        warrior_attack_bonuses(&archive, &skills, &buffs, now),
        (1.2, Some(b'F'))
    );
    buffs.apply(charge, 1, 1_221_003, 1000, now);
    assert_eq!(
        warrior_attack_bonuses(&archive, &skills, &buffs, now),
        (1.4, Some(b'H'))
    );
    assert_eq!(
        warrior_attack_bonuses(&archive, &skills, &buffs, now + Duration::from_secs(1)),
        (1.0, None)
    );
}

#[test]
fn cosmic_charge_and_combo_sources_use_the_matching_job_and_full_gauge() {
    assert_eq!(energy_charge_skill(511), Some(SKILL_ENERGY_CHARGE));
    assert_eq!(energy_charge_skill(1511), Some(SKILL_THUNDER_ENERGY_CHARGE));
    assert_eq!(energy_charge_skill(1112), None);
    assert_eq!(weapon_charge_element(15_101_006), Some(b'L'));
    assert_eq!(weapon_charge_element(11_111_007), Some(b'H'));
    assert_eq!(weapon_charge_element(SKILL_THUNDER_ENERGY_CHARGE), None);

    let advanced_id = 11_110_005;
    let skills = HashMap::from([(
        advanced_id,
        openstory_protocol::SkillEntry {
            id: advanced_id,
            level: 1,
            ..Default::default()
        },
    )]);
    assert_eq!(
        combo_skill_for_orbs(11_111_001, advanced_id, 5, &skills),
        11_111_001,
        "Dawn Warrior uses base Combo through six combo charges"
    );
    assert_eq!(
        combo_skill_for_orbs(11_111_001, advanced_id, 6, &skills),
        advanced_id,
        "Cosmic selects Advanced Combo above six combo charges"
    );
    assert_eq!(
        combo_skill_for_orbs(11_111_001, advanced_id, 6, &HashMap::new()),
        11_111_001,
        "Advanced Combo must be learned"
    );

    let now = Instant::now();
    let key = character_buff_key(
        openstory_protocol::BuffMaskGroup::First,
        BUFFSTAT_ENERGY_CHARGE,
    );
    let mut buffs = CharacterBuffs::default();
    buffs.apply(key, 10_000, SKILL_THUNDER_ENERGY_CHARGE, 60_000, now);
    assert!(!energy_charge_active(&buffs, now));
    buffs.cancel_masks(BUFFSTAT_ENERGY_CHARGE, 0);
    buffs.apply(key, 15_000, SKILL_THUNDER_ENERGY_CHARGE, 60_000, now);
    assert!(energy_charge_active(&buffs, now));
    assert!(!energy_charge_active(&buffs, now + Duration::from_secs(60)));
}

#[test]
fn arrow_rain_and_eruption_do_not_show_weapon_projectiles() {
    assert!(!attack_shows_projectile(3_111_004));
    assert!(!attack_shows_projectile(3_211_004));
    assert!(!attack_shows_projectile(13_111_000));
    assert!(!attack_shows_projectile(4_121_008));
    assert!(!attack_shows_projectile(3_101_003));
    assert!(!attack_shows_projectile(3_201_003));
    assert!(attack_shows_projectile(0));
    assert!(attack_shows_projectile(3_101_005));
}

#[test]
fn soul_arrow_projectiles_follow_active_buff_and_weapon() {
    let now = Instant::now();
    let key = character_buff_key(
        openstory_protocol::BuffMaskGroup::Second,
        0x0001_0000_0000_0000,
    );
    for (skill, weapon) in [(3_101_004, 145), (3_201_004, 146), (13_101_003, 145)] {
        let mut buffs = CharacterBuffs::default();
        buffs.apply(key, 1, skill, 1_000, now);
        assert_eq!(
            soul_arrow_projectile_skill(&buffs, weapon, now),
            Some(skill)
        );
        assert_eq!(soul_arrow_projectile_skill(&buffs, 147, now), None);
        assert_eq!(
            soul_arrow_projectile_skill(&buffs, weapon, now + Duration::from_secs(1)),
            None
        );
        buffs.cancel_masks(0, key.flag);
        assert_eq!(soul_arrow_projectile_skill(&buffs, weapon, now), None);
    }
}

#[test]
fn white_knight_charges_replace_each_other_and_charge_blow_cancels_them() {
    let now = Instant::now();
    let key = character_buff_key(openstory_protocol::BuffMaskGroup::Second, STATUS_WK_CHARGE);
    let mut buffs = CharacterBuffs::default();
    for skill_id in [1_211_003, 1_221_003, 1_211_007, 1_221_004, 1_211_005] {
        replace_white_knight_charge_buffs(&mut buffs, skill_id);
        buffs.apply(key, 1, skill_id, 60_000, now);
        assert_eq!(buffs.len(), 1);
        assert_eq!(buffs.get_active(&key, now).unwrap().skill_id, skill_id);
    }

    // Cosmic consumes WK_CHARGE when Charge Blow hits; its cancel packet uses
    // this same mask, so every White Knight charge source disappears together.
    buffs.cancel_masks(0, STATUS_WK_CHARGE);
    assert!(buffs.is_empty());
}

#[test]
fn physical_attack_attributes_use_strength_for_mages() {
    for job in [200, 210, 220, 230, 600, 700, 800] {
        assert_eq!(physical_attack_attributes(job, 137, 4, 5, 80), (4, 5));
    }
    assert_eq!(physical_attack_attributes(300, 145, 4, 30, 80), (30, 4));
    assert_eq!(physical_attack_attributes(400, 147, 4, 30, 80), (80, 34));
    assert_eq!(physical_attack_attributes(500, 149, 4, 30, 80), (30, 4));
}

#[test]
fn band_of_thieves_assigns_one_distinct_thief_per_target() {
    let effects = Arc::new(
        (0..=5)
            .map(|z| SkillHitEffectAnimation {
                pos: 0,
                z,
                frames: Vec::new(),
            })
            .collect::<Vec<_>>(),
    );
    for index in 0..4 {
        let selected = MapSceneRuntime::target_hit_effects(4_211_004, &effects, index);
        assert_eq!(selected.len(), 2);
        assert_eq!(selected[0].z, 0);
        assert_eq!(selected[1].z, index as i8 + 1);
    }
    assert!(Arc::ptr_eq(
        &effects,
        &MapSceneRuntime::target_hit_effects(1, &effects, 0)
    ));
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks thief skill animation assets"]
fn thief_skill_effects_load_from_v83_assets() {
    let archive =
        NxArchive::open(Path::new(&std::env::var("OPENSTORY_DATA_DIR").unwrap()).join("Skill.nx"))
            .unwrap();
    let effects = [
        4_001_003, 4_001_344, 4_101_003, 4_101_004, 4_101_005, 4_111_001, 4_111_002, 4_111_003,
        4_111_004, 4_111_005, 4_121_000, 4_121_003, 4_121_004, 4_121_006, 4_121_007, 4_121_008,
        4_121_009, 4_201_002, 4_201_003, 4_201_004, 4_201_005, 4_211_001, 4_211_003, 4_211_004,
        4_211_005, 4_211_006, 4_221_000, 4_221_001, 4_221_003, 4_221_004, 4_221_006, 4_221_007,
        4_221_008,
    ];
    for id in effects {
        let mut sprites = Vec::new();
        let frames = append_skill_use_effects(
            &mut sprites,
            &archive,
            id,
            1,
            120,
            false,
            &mut MapArtCache::default(),
        )
        .unwrap();
        assert!(!frames.is_empty(), "missing use effect for {id}");
    }
    for id in [
        4_001_334, 4_001_344, 4_111_004, 4_121_003, 4_121_007, 4_121_008, 4_201_005, 4_211_002,
        4_211_004, 4_211_006, 4_221_003, 4_221_007,
    ] {
        let mut sprites = Vec::new();
        let frames = append_skill_hit_effects(
            &mut sprites,
            &archive,
            id,
            1,
            120,
            false,
            &mut MapArtCache::default(),
        )
        .unwrap();
        assert!(!frames.is_empty(), "missing hit effect for {id}");
    }
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; renders thief effect placement sheets"]
fn preview_thief_use_effect_placement() {
    let directory = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let skills = NxArchive::open(Path::new(&directory).join("Skill.nx")).unwrap();
    let characters = NxArchive::open(Path::new(&directory).join("Character.nx")).unwrap();
    let cases = [
        4_001_003, 4_001_344, 4_101_003, 4_101_004, 4_101_005, 4_111_001, 4_111_002, 4_111_003,
        4_111_004, 4_111_005, 4_121_000, 4_121_003, 4_121_004, 4_121_006, 4_121_007, 4_121_008,
        4_121_009, 4_201_002, 4_201_003, 4_201_004, 4_201_005, 4_211_001, 4_211_003, 4_211_004,
        4_211_005, 4_211_006, 4_221_000, 4_221_001, 4_221_003, 4_221_004, 4_221_006, 4_221_007,
        4_221_008,
    ];
    for (page, ids) in cases.chunks(12).enumerate() {
        let mut canvas = vec![32_u8; 1024 * 768 * 4];
        for pixel in canvas.chunks_exact_mut(4) {
            pixel[3] = 255;
        }
        for (index, &id) in ids.iter().enumerate() {
            let x = 128.0 + (index % 4) as f32 * 256.0;
            let y = 215.0 + (index / 4) as f32 * 256.0;
            let mut sprites = Vec::new();
            let avatars = append_character_animations(
                &mut sprites,
                &characters,
                &fixture_look(),
                x,
                y,
                &mut MapArtCache::default(),
            )
            .unwrap();
            if let Some(frame) = avatars
                .iter()
                .find(|frame| frame.motion == AvatarMotion::Stand)
            {
                for sprite in &sprites[frame.sprites.clone()] {
                    composite_sprite(&mut canvas, 1024, 768, sprite);
                }
            }
            let mut effects = Vec::new();
            let animations = append_skill_use_effects(
                &mut effects,
                &skills,
                id,
                1,
                120,
                false,
                &mut MapArtCache::default(),
            )
            .unwrap();
            for animation in animations {
                let frame = &animation.frames[animation.frames.len() / 2];
                for sprite in &mut effects[frame.sprites.clone()] {
                    sprite.rect.x += x - 512.0;
                    sprite.rect.y += y - GAMEPLAY_CAMERA_CENTER_Y;
                    composite_sprite(&mut canvas, 1024, 768, sprite);
                }
            }
        }
        let output = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "../../target/ui-previews/thief-use-effects-{page}.png"
        ));
        std::fs::create_dir_all(output.parent().unwrap()).unwrap();
        write_png(&output, 1024, 768, &canvas).unwrap();
    }
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews skill screenshots"]
fn band_of_thieves_uses_level_hit_animation() {
    let archive =
        NxArchive::open(Path::new(&std::env::var("OPENSTORY_DATA_DIR").unwrap()).join("Skill.nx"))
            .unwrap();
    for level in [1, 30] {
        for two_handed in [false, true] {
            let mut sprites = Vec::new();
            let effects = append_skill_hit_effects(
                &mut sprites,
                &archive,
                4_211_004,
                level,
                100,
                two_handed,
                &mut MapArtCache::default(),
            )
            .unwrap();
            assert_eq!(effects.len(), 6);
            let effects =
                super::super::client_network::select_band_of_thieves(effects, 1, &mut 0x1234_5678);
            assert_eq!(effects.len(), 2);
            assert_eq!(effects[0].frames.len(), 3);
            assert!(effects[1..].iter().all(|effect| effect.frames.len() == 7));
            let indices = effects[1..]
                .iter()
                .flat_map(|effect| effect.frames[3].sprites.clone())
                .collect::<HashSet<_>>();
            let preview = sprites
                .into_iter()
                .enumerate()
                .filter_map(|(index, sprite)| indices.contains(&index).then_some(sprite))
                .collect::<Vec<_>>();
            let image = compose_scene(&preview, 1024, 768);
            let output = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
                "../../target/ui-previews/band-of-thieves-{level}-{two_handed}.png"
            ));
            std::fs::create_dir_all(output.parent().unwrap()).unwrap();
            write_png(&output, 1024, 768, &image).unwrap();
        }
    }
}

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
fn bow_booster_changes_physical_attack_speed_until_cancelled_or_expired() {
    let now = Instant::now();
    let key = character_buff_key(
        openstory_protocol::BuffMaskGroup::Second,
        0x0000_0800_0000_0000,
    );
    let mut buffs = CharacterBuffs::default();
    assert_eq!(attack_speed_with_booster(6, &buffs, false, now), 6);
    buffs.apply(key, -2, 3_101_002, 1_000, now);
    assert_eq!(attack_speed_with_booster(6, &buffs, false, now), 4);
    assert_eq!(attack_speed_with_booster(6, &buffs, true, now), 6);
    assert_eq!(
        attack_speed_with_booster(6, &buffs, false, now + Duration::from_secs(1)),
        6
    );
    buffs.apply(key, -1, 3_201_002, 1_000, now);
    assert_eq!(attack_speed_with_booster(6, &buffs, false, now), 5);
    buffs.cancel_masks(0, 0x0000_0800_0000_0000);
    assert_eq!(attack_speed_with_booster(6, &buffs, false, now), 6);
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
                gun_muzzle: None,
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
fn missing_attack_frames_do_not_lock_movement() {
    let mut scene = scene_with_mob();
    scene.avatar_frames.clear();
    scene.start_attack(10, &mut []);
    assert_eq!(scene.attack_stance, None);
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews/gun-shot.png"]
fn gun_shot_loads_and_finishes_its_authored_animation() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let characters = NxArchive::open(Path::new(&dir).join("Character.nx")).unwrap();
    let mut look = fixture_look();
    look.equips.retain(|(slot, _)| *slot != -11);
    look.weapon_id = 1_492_000;
    look.equips.push((-11, look.weapon_id));
    let mut sprites = Vec::new();
    let frames = append_character_animations(
        &mut sprites,
        &characters,
        &look,
        64.0,
        100.0,
        &mut MapArtCache::default(),
    )
    .unwrap();
    let shots: Vec<_> = frames
        .iter()
        .filter(|frame| frame.motion == AvatarMotion::Attack(10))
        .collect();
    assert!(!shots.is_empty(), "gun shot must have drawable frames");
    let mut canvas = vec![32_u8; 768 * 160 * 4];
    for pixel in canvas.chunks_exact_mut(4) {
        pixel[3] = 255;
    }
    for (column, frame) in shots.iter().take(6).enumerate() {
        for sprite in &sprites[frame.sprites.clone()] {
            let mut rect = sprite.rect;
            rect.x += column as f32 * 120.0;
            let copy = DecodedSprite {
                texture_key: sprite.texture_key.clone(),
                rect,
                depth_order: sprite.depth_order,
                texture_width: sprite.texture_width,
                texture_height: sprite.texture_height,
                pixels: sprite.pixels.clone(),
            };
            composite_sprite(&mut canvas, 768, 160, &copy);
        }
    }
    let output =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews/gun-shot.png");
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    write_png(&output, 768, 160, &canvas).unwrap();
    let mut scene = scene_with_mob();
    scene.avatar_frames = shots
        .iter()
        .map(|frame| AvatarFrameRuntime {
            motion: frame.motion,
            delay: Duration::from_millis(u64::from(frame.delay_ms)),
            face_offset: (0.0, 0.0),
            gun_muzzle: None,
            sprites: Vec::new(),
        })
        .collect();
    scene.start_attack(10, &mut []);
    scene.advance_avatar_animation(
        Duration::from_secs(10),
        AvatarMotion::Attack(10),
        AvatarMotion::Stand,
        &mut [],
    );
    assert_eq!(scene.attack_stance, None);
}

#[test]
fn warrior_finishers_require_combo_orbs_and_scale_with_the_server_values() {
    let now = Instant::now();
    let key = character_buff_key(
        openstory_protocol::BuffMaskGroup::Second,
        0x0020_0000_0000_0000,
    );
    let mut buffs = CharacterBuffs::default();
    for skill in 1_111_003..=1_111_006 {
        assert!(is_combo_finisher(skill));
        assert_eq!(combo_finisher_multiplier(skill, &buffs, now), None);
        for (value, expected) in [
            (1, None),
            (2, Some(1.0)),
            (3, Some(1.2)),
            (4, Some(1.54)),
            (5, Some(2.0)),
            (6, Some(2.5)),
            (11, Some(2.5)),
        ] {
            buffs.apply(key, value, 1_111_002, 1_000, now);
            assert_eq!(combo_finisher_multiplier(skill, &buffs, now), expected);
            assert_eq!(
                combo_finisher_multiplier(skill, &buffs, now + Duration::from_secs(1)),
                None
            );
        }
        buffs.cancel_skill(1_111_002);
    }
    buffs.apply(key, 6, 2_311_006, 1_000, now);
    assert_eq!(combo_finisher_multiplier(1_111_003, &buffs, now), None);
    assert!(!is_combo_finisher(1_112_008));
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks Berserk damage at its HP threshold"]
fn berserk_multiplies_damage_independently_of_weapon_attack() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = |name: &str| NxArchive::open(Path::new(&dir).join(name)).unwrap();
    let characters = archive("Character.nx");
    let items = archive("Item.nx");
    let skill_archive = archive("Skill.nx");
    let mut character = ui_preview::preview_character();
    character.stats.job = 132;
    character.stats.max_hp = 1_000;
    character.stats.hp = 501;
    character.look.equips.clear();
    character.look.weapon_id = 1_432_000;
    character.look.equips.push((-11, character.look.weapon_id));
    let skills = HashMap::from([(
        1_320_006,
        openstory_protocol::SkillEntry {
            id: 1_320_006,
            level: 30,
            ..Default::default()
        },
    )]);
    let buffs = CharacterBuffs::default();
    for weapon_attack in [50, 100, 200] {
        let forced = ForcedEquipmentStats {
            weapon_attack: Some(weapon_attack),
            ..Default::default()
        };
        character.stats.hp = 501;
        let ordinary = basic_attack_stats(
            &character,
            None,
            &characters,
            &items,
            &skill_archive,
            &skills,
            &buffs,
            &forced,
        )
        .unwrap()
        .unwrap();
        character.stats.hp = 500;
        let berserk = basic_attack_stats(
            &character,
            None,
            &characters,
            &items,
            &skill_archive,
            &skills,
            &buffs,
            &forced,
        )
        .unwrap()
        .unwrap();
        assert!((berserk.maximum_damage - ordinary.maximum_damage * 2.0).abs() <= 1.0);
        assert!((berserk.minimum_damage - ordinary.minimum_damage * 2.0).abs() <= 1.0);
    }
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews/mage-default-cast.png"]
fn mage_spells_without_action_use_shared_casting_pose() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let characters = NxArchive::open(Path::new(&dir).join("Character.nx")).unwrap();
    let skills = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    let mut look = fixture_look();
    look.equips.retain(|(slot, _)| *slot != -11);
    look.weapon_id = 1_382_000;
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
    let expected = magic_action_visual_stance("shoot1").unwrap();
    for id in [
        2_001_004, 2_001_005, 2_201_004, 2_201_005, 2_121_001, 2_221_001, 2_321_001, 2_121_003,
        2_221_003,
    ] {
        assert_eq!(
            character_skill_visual_stance(&skills, &look, id, 1),
            Some(expected),
            "{id}"
        );
    }
    let selected = frames
        .iter()
        .filter(|frame| frame.motion == AvatarMotion::Attack(expected))
        .collect::<Vec<_>>();
    assert!(selected.len() >= 3);
    let mut canvas = vec![32_u8; 1024 * 768 * 4];
    for pixel in canvas.chunks_exact_mut(4) {
        pixel[3] = 255;
    }
    for (column, frame) in selected.iter().take(5).enumerate() {
        for sprite in &sprites[frame.sprites.clone()] {
            let mut rect = sprite.rect;
            rect.x += column as f32 * 160.0;
            composite_sprite(
                &mut canvas,
                1024,
                768,
                &DecodedSprite {
                    texture_key: sprite.texture_key.clone(),
                    rect,
                    depth_order: sprite.depth_order,
                    texture_width: sprite.texture_width,
                    texture_height: sprite.texture_height,
                    pixels: sprite.pixels.clone(),
                },
            );
        }
    }
    let output = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/ui-previews/mage-default-cast.png");
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    write_png(&output, 1024, 768, &canvas).unwrap();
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
            gun_muzzle: frame.gun_muzzle,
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
            shadow_partner_frames: HashMap::new(),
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
                undead: false,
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
            doom_animations: None,
            skill_actions: HashMap::new(),
            combat: MobCombatRuntime::default(),
            nameplate: None,
            hit_effects: Vec::new(),
            dying: false,
            fade_remaining: None,
            fade_in_remaining: None,
            hp_percent: None,
            hp_updated_at: None,
            hp_bar_remaining: Duration::ZERO,
            statuses: HashSet::new(),
            control_acked: false,
            movement_dirty: false,
            ai_counter: 0,
            pursuit_edge_backoff: 0,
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
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews flash jump screenshot"]
fn preview_flash_jump_effect() {
    let archive =
        NxArchive::open(Path::new(&std::env::var("OPENSTORY_DATA_DIR").unwrap()).join("Effect.nx"))
            .unwrap();
    let effect = archive
        .root()
        .resolve("BasicEff.img/SoulRush")
        .unwrap()
        .unwrap();
    let mut sprites = Vec::new();
    let frames = append_summon_frames_from_node(
        &mut sprites,
        &effect,
        "effect:flash-jump",
        &mut MapArtCache::default(),
    )
    .unwrap();
    assert_eq!(frames.len(), 6);
    for (frame_index, frame) in frames.iter().enumerate() {
        for index in frame.sprites.clone() {
            sprites[index].rect.x += -412.0 + frame_index as f32 * 150.0;
            sprites[index].rect.y += 200.0 - GAMEPLAY_CAMERA_CENTER_Y;
        }
    }
    let output =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews/flash-jump.png");
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    write_png(&output, 1024, 768, &compose_scene(&sprites, 1024, 768)).unwrap();
}

#[test]
fn flash_jump_can_only_be_used_once_until_landing() {
    let mut scene = scene_with_mob();
    scene.player.on_ground = false;
    assert!(scene.apply_use_movement(4_111_006, 0, false, true, false, false));
    scene.player.horizontal_speed = 2.0;
    scene.player.vertical_speed = 1.0;
    assert!(!scene.apply_use_movement(4_111_006, 0, true, false, false, false));
    assert_eq!(scene.player.horizontal_speed, 2.0);
    assert_eq!(scene.player.vertical_speed, 1.0);
    scene.reset_flash_jump_on_ground();
    assert!(!scene.apply_use_movement(4_111_006, 0, true, false, false, false));
    scene.player.on_ground = true;
    scene.reset_flash_jump_on_ground();
    assert!(!scene.apply_use_movement(4_111_006, 0, true, false, false, false));
    scene.player.on_ground = false;
    assert!(scene.apply_use_movement(4_111_006, 0, true, false, false, false));
    assert_eq!(scene.player.horizontal_speed, -4.5);
}

#[test]
fn flash_jump_landing_preserves_momentum_and_ground_traction_slows_it() {
    for traction in [1.0, 0.2] {
        for direction in [-1.0, 1.0] {
            let mut scene = scene_with_mob();
            scene.footholds = Some(
                FootholdTree::new(vec![Foothold {
                    id: 1,
                    previous: 0,
                    next: 0,
                    layer: 1,
                    x1: -1000,
                    y1: 100,
                    x2: 1000,
                    y2: 100,
                }])
                .unwrap()
                .into(),
            );
            scene.player.y = 50.0;
            scene.player.vertical_speed = 1.0;
            scene.player.traction = traction;
            assert!(scene.apply_use_movement(
                4_111_006,
                0,
                direction < 0.0,
                direction > 0.0,
                false,
                false
            ));
            assert_eq!(scene.player.horizontal_speed, direction * 4.5);
            for _ in 0..100 {
                PhysicsEngine.move_body(scene.footholds.as_deref().unwrap(), &mut scene.player);
                if scene.player.on_ground {
                    break;
                }
            }
            assert!(scene.player.on_ground);
            assert!((scene.player.horizontal_speed - direction * 4.5).abs() < 1e-9);
            PhysicsEngine.move_body(scene.footholds.as_deref().unwrap(), &mut scene.player);
            assert!(scene.player.horizontal_speed * direction > 1.2);
            assert!(scene.player.horizontal_speed * direction < 4.5);
        }
    }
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
        .unwrap()
        .into(),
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
        PhysicsEngine.move_body(scene.footholds.as_deref().unwrap(), &mut scene.player);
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
        scene.footholds = Some(
            FootholdTree::new(vec![floor(1, -250, 250, 100), floor(2, 40, 80, -60)])
                .unwrap()
                .into(),
        );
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
        .unwrap()
        .into(),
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
            .unwrap()
            .into(),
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
        .unwrap()
        .into(),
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
    scene.footholds = Some(FootholdTree::new(vec![floor]).unwrap().into());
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
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews/summon-facing.png"]
fn golden_eagle_summon_facing_preview() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    let mut sprites = Vec::new();
    let frames = append_summon_animation(
        &mut sprites,
        &archive,
        3_211_005,
        &mut MapArtCache::default(),
    )
    .unwrap();
    assert!(!frames.is_empty());
    let mut canvas = vec![32_u8; 1024 * 768 * 4];
    for pixel in canvas.chunks_exact_mut(4) {
        pixel[3] = 255;
    }
    for sprite in &sprites[frames[0].sprites.clone()] {
        let mut original = DecodedSprite {
            texture_key: sprite.texture_key.clone(),
            rect: sprite.rect,
            depth_order: sprite.depth_order,
            texture_width: sprite.texture_width,
            texture_height: sprite.texture_height,
            pixels: sprite.pixels.clone(),
        };
        original.rect.x -= 220.0;
        composite_sprite(&mut canvas, 1024, 768, &original);
        let mut mirrored = DecodedSprite {
            texture_key: sprite.texture_key.clone(),
            rect: sprite.rect,
            depth_order: sprite.depth_order,
            texture_width: sprite.texture_width,
            texture_height: sprite.texture_height,
            pixels: sprite.pixels.clone(),
        };
        transform_action_sprites(
            std::slice::from_mut(&mut mirrored),
            (512.0, GAMEPLAY_CAMERA_CENTER_Y),
            true,
            0,
        );
        mirrored.rect.x += 220.0;
        composite_sprite(&mut canvas, 1024, 768, &mirrored);
    }
    let output =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews/summon-facing.png");
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    write_png(&output, 1024, 768, &canvas).unwrap();
}

#[test]
fn elemental_arrow_impact_effect_waits_at_target_position() {
    let mut scene = scene_with_mob();
    let frame = ProjectileFrameRuntime {
        delay: Duration::from_millis(100),
        sprites: Vec::new(),
    };
    let animation = CharacterSkillEffectAnimation {
        z: 0,
        flip_with_facing: true,
        frames: vec![frame],
    };
    scene.show_point_character_skill_effect(
        (120.0, 10.0),
        vec![animation],
        1.0,
        Duration::from_millis(80),
        true,
    );
    assert_eq!(
        scene.character_effects[0].point_position,
        Some((120.0, 10.0))
    );
    assert!(scene.character_effects[0].flip_with_facing);
    scene.advance_character_effects(5);
    assert_eq!(
        scene.character_effects[0].remaining,
        Duration::from_millis(40)
    );
    scene.advance_character_effects(5);
    assert_eq!(scene.character_effects[0].remaining, Duration::ZERO);
    scene.advance_character_effects(13);
    assert!(scene.character_effects.is_empty());
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews/elemental-arrow-impact.png"]
fn elemental_arrow_impact_uses_authored_effects() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    let mut canvas = vec![32_u8; 1024 * 768 * 4];
    for pixel in canvas.chunks_exact_mut(4) {
        pixel[3] = 255;
    }
    for (row, skill_id) in [3_111_003, 3_211_003].into_iter().enumerate() {
        assert!(is_exploding_archer_arrow(skill_id));
        let mut sprites = Vec::new();
        let effects = append_skill_use_effects(
            &mut sprites,
            &archive,
            skill_id,
            1,
            100,
            true,
            &mut MapArtCache::default(),
        )
        .unwrap();
        assert!(!effects.is_empty());
        for (column, frame) in effects[0].frames.iter().skip(3).take(4).enumerate() {
            for sprite in &sprites[frame.sprites.clone()] {
                let mut rect = sprite.rect;
                rect.x += column as f32 * 225.0 - 350.0;
                rect.y += row as f32 * 250.0 - 300.0;
                composite_sprite(
                    &mut canvas,
                    1024,
                    768,
                    &DecodedSprite {
                        texture_key: sprite.texture_key.clone(),
                        rect,
                        depth_order: sprite.depth_order,
                        texture_width: sprite.texture_width,
                        texture_height: sprite.texture_height,
                        pixels: sprite.pixels.clone(),
                    },
                );
            }
        }
    }
    let output = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/ui-previews/elemental-arrow-impact.png");
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    write_png(&output, 1024, 768, &canvas).unwrap();
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews/arrow-bomb-impact.png"]
fn arrow_bomb_explosion_preview() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let skills = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    let mut sprites = Vec::new();
    let effects = append_skill_hit_effects(
        &mut sprites,
        &skills,
        3_101_005,
        1,
        100,
        true,
        &mut MapArtCache::default(),
    )
    .unwrap();
    assert!(!effects.is_empty());
    let mut canvas = vec![32_u8; 1024 * 768 * 4];
    for pixel in canvas.chunks_exact_mut(4) {
        pixel[3] = 255;
    }
    for (column, frame) in effects[0].frames.iter().take(4).enumerate() {
        for sprite in &sprites[frame.sprites.clone()] {
            let mut rect = sprite.rect;
            rect.x += column as f32 * 220.0 - 350.0;
            rect.y -= 200.0;
            composite_sprite(
                &mut canvas,
                1024,
                768,
                &DecodedSprite {
                    texture_key: sprite.texture_key.clone(),
                    rect,
                    depth_order: sprite.depth_order,
                    texture_width: sprite.texture_width,
                    texture_height: sprite.texture_height,
                    pixels: sprite.pixels.clone(),
                },
            );
        }
    }
    let output = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/ui-previews/arrow-bomb-impact.png");
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    write_png(&output, 1024, 768, &canvas).unwrap();
}

#[test]
fn arrow_bomb_uses_only_one_explosion_effect() {
    let effects = Arc::new(vec![SkillHitEffectAnimation {
        pos: 0,
        z: 0,
        frames: Vec::new(),
    }]);
    assert_eq!(
        MapSceneRuntime::target_hit_effects(3_101_005, &effects, 0).len(),
        1
    );
    assert!(MapSceneRuntime::target_hit_effects(3_101_005, &effects, 1).is_empty());
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks Arrow Eruption texture cache isolation"]
fn arrow_eruption_frames_remain_stable_across_mixed_cached_art() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let skills = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    let mobs = NxArchive::open(Path::new(&dir).join("Mob.nx")).unwrap();
    let mut cache = MapArtCache::default();
    let mut expected = Vec::new();
    let first =
        append_skill_hit_effects(&mut expected, &skills, 3_211_004, 1, 100, true, &mut cache)
            .unwrap();
    assert!(!first.is_empty());
    assert_eq!(
        first[0].pos, 1,
        "Arrow Eruption must be anchored at the mob's feet"
    );
    let mut mixed = Vec::new();
    let _ = append_mob_attack_assets(&mut mixed, &mobs, 3_220_000, &mut cache).unwrap();
    let _ =
        append_skill_hit_effects(&mut mixed, &skills, 3_111_004, 1, 100, true, &mut cache).unwrap();
    let mut actual = Vec::new();
    let second =
        append_skill_hit_effects(&mut actual, &skills, 3_211_004, 30, 100, true, &mut cache)
            .unwrap();
    assert_eq!(first[0].frames.len(), second[0].frames.len());
    assert_eq!(expected.len(), actual.len());
    for (a, b) in expected.iter().zip(&actual) {
        assert_eq!(a.texture_key, b.texture_key);
        assert_eq!(
            (a.texture_width, a.texture_height),
            (b.texture_width, b.texture_height)
        );
        assert_eq!(a.pixels, b.pixels);
    }
}

#[test]
fn arrow_bomb_uses_first_target_as_explosion_center() {
    for skill in [3_101_005, 3_111_003, 3_211_003] {
        assert!(is_exploding_archer_arrow(skill));
        assert!(targeting_skill_range(skill, Some([-130, 130, -100, 100])).is_none());
    }
    let mut scene = scene_with_mob();
    for (id, x, y) in [
        (1, 120.0, 0.0),
        (2, 230.0, 0.0),
        (3, 280.0, 0.0),
        (4, 120.0, -90.0),
        (5, -60.0, 0.0),
    ] {
        let mut mob = scene_with_mob().mobs.remove(&1).unwrap();
        mob.x = x;
        mob.y = y;
        scene.mobs.insert(id, mob);
    }
    scene.facing_right = true;
    let targets = scene.exploding_arrow_targets(
        6,
        [-400, -5, -50, 50],
        1.0,
        0,
        Some(300.0),
        [-130, 130, -100, 100],
    );
    assert_eq!(targets[0].0, 1);
    let mut ids = targets.iter().map(|target| target.0).collect::<Vec<_>>();
    ids.sort_unstable();
    assert_eq!(ids, [1, 2, 4]);
    assert_eq!(
        scene
            .exploding_arrow_targets(
                2,
                [-400, -5, -50, 50],
                1.0,
                0,
                Some(300.0),
                [-130, 130, -100, 100]
            )
            .len(),
        2
    );
    scene.facing_right = false;
    assert_eq!(
        scene.exploding_arrow_targets(
            6,
            [-400, -5, -50, 50],
            1.0,
            0,
            Some(300.0),
            [-130, 130, -100, 100]
        )[0]
        .0,
        5
    );
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks elemental arrow blast bounds"]
fn elemental_arrow_blasts_use_level_specific_areas() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    for skill_id in [3_101_005, 3_111_003, 3_211_003] {
        for (level, half_width) in [(1, 130), (20, 150)] {
            let skills = HashMap::from([(
                skill_id,
                openstory_protocol::SkillEntry {
                    id: skill_id,
                    level,
                    ..Default::default()
                },
            )]);
            let node = learned_skill_level(&archive, &skills, skill_id).unwrap();
            assert_eq!(vector_path(&node, "lt"), Some((-half_width as f32, -100.0)));
            assert_eq!(vector_path(&node, "rb"), Some((half_width as f32, 100.0)));
        }
    }
}

#[test]
fn arrow_bomb_uses_normal_bow_and_crossbow_targeting_range() {
    use openstory_protocol::AttackType::Ranged;
    let authored_area = Some([-120, 0, -50, 50]);
    let range = targeting_skill_range(3_101_005, authored_area);
    assert_eq!(range, None);
    assert_eq!(
        targeting_skill_range(3_101_004, authored_area),
        authored_area
    );
    for weapon in [145, 146] {
        for bonus in [0, 100] {
            assert_eq!(
                stepped_target_reach(Ranged, weapon, 3_101_005, 6, range.is_some(), 1.0, bonus),
                stepped_target_reach(Ranged, weapon, 0, 1, false, 1.0, bonus)
            );
        }
    }
    assert_eq!(
        area_attack_range_parameters(6, range.is_some(), 1.5, 100),
        (1.5, 100)
    );
}

#[test]
fn archer_area_projectiles_acquire_targets_in_front() {
    use openstory_protocol::AttackType::Ranged;
    let mut scene = scene_with_mob();
    for skill in [3_101_005, 3_111_003, 3_211_003] {
        let range = targeting_skill_range(skill, Some([-130, 130, -100, 100]));
        assert_eq!(range, None);
        for weapon in [145, 146] {
            let reach = stepped_target_reach(Ranged, weapon, skill, 6, range.is_some(), 1.0, 0);
            for facing_right in [false, true] {
                scene.facing_right = facing_right;
                let direction = if facing_right { 1.0 } else { -1.0 };
                scene.mobs.get_mut(&1).unwrap().x = direction * 200.0;
                assert_eq!(
                    scene
                        .nearest_attack_targets(6, [-400, -5, -50, 50], 1.0, 0, reach)
                        .len(),
                    1,
                    "skill {skill}"
                );
                scene.mobs.get_mut(&1).unwrap().x = -direction * 100.0;
                assert!(
                    scene
                        .nearest_attack_targets(6, [-400, -5, -50, 50], 1.0, 0, reach)
                        .is_empty(),
                    "skill {skill}"
                );
            }
        }
    }
}

#[test]
fn arrow_rain_and_eruption_hit_both_sides_within_the_cast_area() {
    use openstory_protocol::AttackType::Ranged;
    for (skill, weapon) in [(3_111_004, 145), (3_211_004, 146)] {
        let mut scene = scene_with_mob();
        scene.mobs.get_mut(&1).unwrap().x = -120.0;
        let mut other = scene_with_mob().mobs.remove(&1).unwrap();
        other.x = 120.0;
        scene.mobs.insert(2, other);
        let mut outside = scene_with_mob().mobs.remove(&1).unwrap();
        outside.x = 250.0;
        scene.mobs.insert(3, outside);
        let range = targeting_skill_range(skill, Some([-170, 170, -100, 100])).unwrap();
        let reach = stepped_target_reach(Ranged, weapon, skill, 6, true, 1.0, 0);
        assert_eq!(reach, None);
        for facing_right in [false, true] {
            scene.facing_right = facing_right;
            let mut targets = scene
                .nearest_attack_targets(6, range, 1.0, 0, reach)
                .into_iter()
                .map(|target| target.0)
                .collect::<Vec<_>>();
            targets.sort_unstable();
            assert_eq!(
                targets,
                [1, 2],
                "skill {skill}, facing_right {facing_right}"
            );
        }
    }
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks authored Arrow Rain and Arrow Eruption areas"]
fn arrow_rain_and_eruption_ranges_follow_skill_level() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    for skill_id in [3_111_004, 3_211_004] {
        for (level, half_width) in [(1, 170), (20, 190), (30, 210)] {
            let skills = HashMap::from([(
                skill_id,
                openstory_protocol::SkillEntry {
                    id: skill_id,
                    level,
                    ..Default::default()
                },
            )]);
            let node = learned_skill_level(&archive, &skills, skill_id).unwrap();
            assert_eq!(vector_path(&node, "lt"), Some((-half_width as f32, -100.0)));
            assert_eq!(vector_path(&node, "rb"), Some((half_width as f32, 100.0)));
        }
    }
}

#[test]
fn arrow_bomb_projectile_keeps_moving_forward_for_close_targets() {
    for (facing_right, direction) in [(true, 1.0), (false, -1.0)] {
        let player_x = 100.0;
        for distance in [-100.0, 0.0, 20.0, 30.0] {
            assert_eq!(
                exploding_arrow_projectile_target(
                    player_x,
                    facing_right,
                    player_x + direction * distance
                ),
                player_x + direction * 40.0
            );
        }
        assert_eq!(
            exploding_arrow_projectile_target(player_x, facing_right, player_x + direction * 200.0),
            player_x + direction * 200.0
        );
    }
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
fn bowman_projectile_attacks_search_forward_at_each_range_boundary() {
    use openstory_protocol::AttackType::Ranged;
    for (skill, weapon, targets, multiplier) in [
        (3_001_004, 145, 1, 1.0), // Arrow Blow
        (3_001_004, 146, 1, 1.0),
        (3_001_005, 145, 1, 1.0), // Double Shot
        (3_001_005, 146, 1, 1.0),
        (3_100_001, 145, 1, 1.0), // Final Attack
        (3_110_001, 145, 1, 1.0), // Mortal Blow
        (3_101_005, 145, 6, 1.0), // Arrow Bomb
        (3_111_003, 145, 6, 1.0), // Inferno
        (3_111_006, 145, 1, 1.0), // Strafe
        (3_121_003, 145, 4, 4.4), // Dragon's Breath
        (3_121_004, 145, 1, 1.0), // Hurricane
        (3_201_005, 146, 6, 1.0), // Iron Arrow
        (3_200_001, 146, 1, 1.0), // Final Attack
        (3_210_001, 146, 1, 1.0), // Mortal Blow
        (3_211_003, 146, 6, 1.0), // Blizzard
        (3_211_006, 146, 1, 1.0), // Strafe
        (3_221_001, 146, 4, 1.0), // Piercing Arrow
        (3_221_003, 146, 4, 4.4), // Dragon's Breath
        (3_221_007, 146, 1, 1.0), // Snipe
    ] {
        let reach = stepped_target_reach(Ranged, weapon, skill, targets, false, multiplier, 0)
            .expect("projectile attack must have forward reach");
        for facing_right in [false, true] {
            let bounds = |near: f64, far: f64| {
                if facing_right {
                    (near, -30.0, far, -26.0)
                } else {
                    (-far, -30.0, -near, -26.0)
                }
            };
            assert!(
                stepped_target_overlap((0.0, 0.0), facing_right, reach, bounds(reach - 1.0, reach))
                    .is_some(),
                "skill {skill}"
            );
            assert!(
                stepped_target_overlap(
                    (0.0, 0.0),
                    facing_right,
                    reach,
                    bounds(reach + 1.0, reach + 2.0)
                )
                .is_none(),
                "skill {skill}"
            );
            assert!(
                stepped_target_overlap((0.0, 0.0), facing_right, reach, bounds(-100.0, -90.0))
                    .is_none(),
                "skill {skill}"
            );
        }
    }
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews/bow-point-blank-swings.png"]
fn bow_and_crossbow_point_blank_attacks_preview() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = |name: &str| NxArchive::open(Path::new(&dir).join(name)).unwrap();
    let characters = archive("Character.nx");
    let mobs = archive("Mob.nx");
    let ui = archive("UI.nx");
    let mut app = ClientApp::new(
        LoginSceneAssets {
            sprites: Vec::new(),
            actions: Vec::new(),
            map_scene: None,
            animated_art: Vec::new(),
            login_buttons: Vec::new(),
            save_id_indicator_draws: None,
        },
        HashMap::new(),
        load_system_font().unwrap(),
        None,
        archive("Map.nx"),
        ui.clone(),
        ui,
        characters.clone(),
        None,
        archive("Npc.nx"),
        mobs.clone(),
        archive("Effect.nx"),
        archive("Item.nx"),
        archive("Quest.nx"),
        archive("Skill.nx"),
        archive("String.nx"),
        archive("Reactor.nx"),
        archive("Etc.nx"),
        archive("Sound.nx"),
    );
    let mut canvas = [32_u8, 32, 32, 255].repeat(1024 * 768);
    for (row, (job, weapon, ammo, area, impact, shot, chance)) in [
        (311, 1_452_000, 2_060_000, 3_111_004, 3_101_005, 11, 0.36),
        (321, 1_462_000, 2_061_000, 3_211_004, 3_211_003, 12, 0.35),
    ]
    .into_iter()
    .enumerate()
    {
        let mut character = ui_preview::preview_character();
        character.stats.job = job;
        character.look.weapon_id = weapon;
        character.look.equips.retain(|(slot, _)| *slot != -11);
        character.look.equips.push((-11, weapon));
        assert_eq!(
            bow_swing_knockback_chance(&characters, &character.look),
            chance
        );
        let mut sprites = Vec::new();
        let mut cache = MapArtCache::default();
        let avatar = append_character_animations(
            &mut sprites,
            &characters,
            &character.look,
            512.0,
            GAMEPLAY_CAMERA_CENTER_Y,
            &mut cache,
        )
        .unwrap();
        let (mob_frames, _, _, _, _) =
            append_mob_animations(&mut sprites, &mobs, 100_100, &mut cache).unwrap();
        let arrows =
            append_projectile_animation(&mut sprites, &app.item_archive, ammo, &mut cache).unwrap();
        let draws: Vec<_> = sprites
            .iter()
            .map(|sprite| sprite.rect)
            .enumerate()
            .collect();
        let mut scene = scene_with_mob();
        scene.player.on_ground = true;
        scene.facing_right = false;
        scene.avatar_frames = avatar_frames_runtime(avatar, &draws);
        let mob = scene.mobs.get_mut(&1).unwrap();
        mob.x = -40.0;
        mob.body.x = mob.x;
        mob.control_mode = 1;
        mob.traits.knockback = 999;
        mob.traits.fixed_damage = Some(1);
        mob.animations = mob_frames_runtime(mob_frames, &draws);
        scene.attack_random_state = 1;
        app.sprite_draws = draws.clone();
        app.map_scene = Some(scene);
        app.active_character = Some(character);
        app.inventory = Some(openstory_protocol::InventorySnapshot {
            items: vec![openstory_protocol::InventoryItem {
                inventory_type: openstory_protocol::InventoryType::Use,
                slot: 1,
                item_id: ammo,
                count: 100,
                ..Default::default()
            }],
            ..Default::default()
        });
        app.projectile_frames_cache
            .insert(ammo, projectile_frames_runtime(arrows, &draws));
        for id in [3_001_005, area, impact] {
            app.skills.insert(
                id,
                openstory_protocol::SkillEntry {
                    id,
                    level: 1,
                    ..Default::default()
                },
            );
        }
        let double_shot = app.skill_ui_entry_by_id(3_001_005).unwrap();
        let area = app.skill_ui_entry_by_id(area).unwrap();
        let impact = app.skill_ui_entry_by_id(impact).unwrap();
        let look = &app.active_character.as_ref().unwrap().look;
        let scene = app.map_scene.as_ref().unwrap();
        assert!(point_blank_bow_swing(scene, &characters, look, Some(&area)).is_none());
        assert!(point_blank_bow_swing(scene, &characters, look, Some(&impact)).is_some());

        app.try_local_basic_attack();
        let scene = app.map_scene.as_mut().unwrap();
        assert_eq!(scene.attack_stance, Some(30));
        assert!(scene.projectiles.is_empty());
        let [hit] = scene.pending_mob_attack_impacts.as_slice() else {
            panic!("the swing must hit exactly one target");
        };
        assert_eq!(hit.hit_damage, Some(999));
        assert_eq!(hit.damage.as_ref().unwrap().digits, [1]);
        assert!(hit.knockback_left);
        let hit_ticks = u8::try_from(hit.remaining.as_millis().div_ceil(8)).unwrap();
        scene.advance_mobs(hit_ticks);
        assert_eq!(scene.mobs[&1].motion, MobMotion::Hit);

        let is_bow = weapon / 10_000 == 145;
        let (alternate_stance, alternate_action) = if is_bow {
            (32, "swingT3")
        } else {
            (18, "stabT1")
        };
        assert_eq!(attack_stance_name(alternate_stance), Some(alternate_action));
        let look = &app.active_character.as_ref().unwrap().look;
        assert!(normal_weapon_attack_range(&characters, look, alternate_stance).is_some());
        scene.attack_stance = None;
        scene.attack_random_state = 0x1234_5678;
        app.inventory.as_mut().unwrap().items[0].count = 0;
        app.use_skill(&double_shot);
        let scene = app.map_scene.as_mut().unwrap();
        assert_eq!(scene.attack_stance, Some(alternate_stance));
        assert!(scene.projectiles.is_empty());
        assert_eq!(scene.pending_mob_attack_impacts.len(), 1);
        assert_eq!(scene.pending_mob_attack_impacts[0].hit_damage, Some(1));

        let attack_rows = if is_bow {
            [(30, "Bow swing 1"), (alternate_stance, "Bow swing 2")]
        } else {
            [(30, "Crossbow swing"), (alternate_stance, "Crossbow poke")]
        };
        let mob = &scene.mobs[&1];
        for (variant, (stance, label)) in attack_rows.into_iter().enumerate() {
            let row_y = 159.0 + (row * 2 + variant) as f32 * 158.0;
            append_text_sprite(&mut sprites, &app.font, label, 94.0, row_y - 64.0, 19.0);
            composite_sprite(&mut canvas, 1024, 768, sprites.last().unwrap());
            for (column, frame) in scene
                .avatar_frames
                .iter()
                .filter(|frame| frame.motion == AvatarMotion::Attack(stance))
                .enumerate()
            {
                let target_motion = if variant == 0 && column > 0 {
                    MobMotion::Hit
                } else {
                    MobMotion::Stand
                };
                let mob_frame = &mob.animations[&target_motion][0];
                for (index, x_offset) in frame
                    .sprites
                    .iter()
                    .map(|sprite| (sprite.texture_index, 0.0))
                    .chain(
                        mob_frame
                            .sprites
                            .iter()
                            .map(|(index, _)| (*index, mob.x as f32)),
                    )
                {
                    let sprite = &sprites[index];
                    let mut rect = sprite.rect;
                    rect.x += 176.0 * column as f32 - 106.0 + x_offset;
                    rect.y += row_y - GAMEPLAY_CAMERA_CENTER_Y;
                    composite_sprite(
                        &mut canvas,
                        1024,
                        768,
                        &DecodedSprite {
                            texture_key: sprite.texture_key.clone(),
                            rect,
                            depth_order: sprite.depth_order,
                            texture_width: sprite.texture_width,
                            texture_height: sprite.texture_height,
                            pixels: sprite.pixels.clone(),
                        },
                    );
                }
            }
        }
        scene.attack_stance = None;
        scene.mobs.get_mut(&1).unwrap().x = -130.0;
        app.inventory.as_mut().unwrap().items[0].count = 100;
        app.try_local_basic_attack();
        let scene = app.map_scene.as_ref().unwrap();
        assert_eq!(scene.attack_stance, Some(shot));
        assert_eq!(scene.projectiles.len(), 1);
    }
    let output = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/ui-previews/bow-point-blank-swings.png");
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    write_png(&output, 1024, 768, &canvas).unwrap();
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks Dragon's Breath range metadata"]
fn dragons_breath_uses_authored_range_multiplier() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    for id in [3_121_003, 3_221_003] {
        let skill = archive
            .root()
            .resolve(&format!("{:03}.img/skill/{id:07}/level", id / 10_000))
            .unwrap()
            .unwrap();
        for level in skill.children().unwrap() {
            assert_eq!(integer_property(&level, "range"), Some(440), "skill {id}");
        }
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
    // Discover every job tree in the archive, including Cygnus, Aran, and
    // special jobs, rather than silently omitting jobs from a fixed list.
    let mut jobs: Vec<i32> = skills
        .root()
        .children()
        .unwrap()
        .into_iter()
        .filter_map(|node| {
            let name = node.name().ok()?;
            name.strip_suffix(".img")?.parse().ok()
        })
        .collect();
    jobs.sort_unstable();
    jobs.dedup();
    let mut csv = String::from(
        "skill_id,name,description,level,level_description,damage,mad,pad,mastery,fixed,targets,hits,bullets,range,time,x,y,prop,mp_cost,hp_cost,lt_x,lt_y,rb_x,rb_y,action,action_names,effect,hit,ball,summon,position_rule_ground,position_rule_air,position_rule_climbing\n",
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
            let string_node = strings
                .root()
                .resolve(&format!("Skill.img/{id:07}"))
                .unwrap();
            let text = |key: &str| {
                string_node
                    .as_ref()
                    .and_then(|node| string_property(node, key))
                    .unwrap_or_default()
                    .replace('"', "\"\"")
            };
            let name = text("name");
            let description = text("desc");
            let action_names = skill
                .child("action")
                .unwrap()
                .and_then(|actions| actions.children().ok())
                .unwrap_or_default()
                .iter()
                .filter_map(|action| match action.value().ok()? {
                    NodeValue::String(value) => Some(value),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join("|")
                .replace('"', "\"\"");
            let present = |key| skill.child(key).unwrap().is_some();
            for level in levels.children().unwrap() {
                let Ok(number) = level.name().unwrap().parse::<u16>() else {
                    continue;
                };
                let level_description = text(&format!("h{number}"));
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
                csv.push_str(&format!("{id},\"{name}\",\"{description}\",{number},\"{level_description}\",{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{lx},{ly},{rx},{ry},{},\"{action_names}\",{},{},{},{},{},{},{}\n",
                    property("damage"), property("mad"), property("pad"), property("mastery"),
                    property("fixdamage"), property("mobCount"), property("attackCount"),
                    property("bulletCount"), property("range"), property("time"), property("x"),
                    property("y"), property("prop"), property("mpCon"), property("hpCon"),
                    present("action"), present("effect"), present("hit"), present("ball"),
                    present("summon"), allows(id, true, false), allows(id, false, false),
                    allows(id, false, true)));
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
#[ignore = "requires OPENSTORY_DATA_DIR; checks Dragon Fury's authored attack stance"]
fn dragon_fury_uses_authored_swing_p2_animation() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let skills = NxArchive::open(Path::new(&data_dir).join("Skill.nx")).unwrap();
    let character_archive = NxArchive::open(Path::new(&data_dir).join("Character.nx")).unwrap();

    let mut saw_swing_p2 = false;
    let mut canvas = vec![32_u8; 1024 * 768 * 4];
    for pixel in canvas.chunks_exact_mut(4) {
        pixel[3] = 255;
    }
    for (row, (skill_id, weapon_id)) in [(1_311_003, 1_430_000), (1_311_004, 1_440_000)]
        .into_iter()
        .enumerate()
    {
        let mut look = fixture_look();
        look.equips.retain(|(slot, _)| *slot != -11);
        look.weapon_id = weapon_id;
        look.equips.push((-11, weapon_id));
        let action = character_skill_action_name(&skills, &look, skill_id, 1).unwrap();
        if action.as_deref() == Some("swingP2") {
            saw_swing_p2 = true;
            assert_eq!(
                character_skill_action_stance(&skills, &character_archive, &look, skill_id, 1,)
                    .unwrap(),
                Some(28),
                "Dragon Fury ({skill_id}) must use its authored swingP2 stance"
            );

            let mut sprites = Vec::new();
            let frames = append_character_animations(
                &mut sprites,
                &character_archive,
                &look,
                128.0,
                160.0,
                &mut MapArtCache::default(),
            )
            .unwrap();
            assert!(
                frames
                    .iter()
                    .any(|frame| frame.motion == AvatarMotion::Attack(28)),
                "Character.nx must provide swingP2 frames for Dragon Fury ({skill_id})"
            );
            let selected = frames
                .iter()
                .filter(|frame| frame.motion == AvatarMotion::Attack(28))
                .take(5)
                .collect::<Vec<_>>();
            for (column, frame) in selected.into_iter().enumerate() {
                for sprite in &sprites[frame.sprites.clone()] {
                    let mut rect = sprite.rect;
                    rect.x += column as f32 * 150.0;
                    rect.y += row as f32 * 150.0;
                    let copy = DecodedSprite {
                        texture_key: sprite.texture_key.clone(),
                        rect,
                        depth_order: sprite.depth_order,
                        texture_width: sprite.texture_width,
                        texture_height: sprite.texture_height,
                        pixels: sprite.pixels.clone(),
                    };
                    composite_sprite(&mut canvas, 1024, 768, &copy);
                }
            }
        }
    }
    assert!(
        saw_swing_p2,
        "Dragon Fury must select the authored swingP2 action"
    );
    let output = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/ui-previews/dragon-fury-swing-p2.png");
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    write_png(&output, 1024, 768, &canvas).unwrap();
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; audits Explorer skill action mappings"]
fn every_explorer_skill_action_has_a_visual_or_weapon_stance_mapping() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let skills = NxArchive::open(Path::new(&data_dir).join("Skill.nx")).unwrap();
    let character_archive = NxArchive::open(Path::new(&data_dir).join("Character.nx")).unwrap();
    let explorer_jobs = [
        0, 100, 110, 111, 112, 120, 121, 122, 130, 131, 132, 200, 210, 211, 212, 220, 221, 222,
        230, 231, 232, 300, 310, 311, 312, 320, 321, 322, 400, 410, 411, 412, 420, 421, 422, 430,
        431, 432, 433, 434, 500, 510, 511, 512, 520, 521, 522,
    ];
    let mut actions = std::collections::BTreeSet::new();
    for job in explorer_jobs {
        let Some(tree) = skills
            .root()
            .resolve(&format!("{job:03}.img/skill"))
            .unwrap()
        else {
            continue;
        };
        for skill in tree.children().unwrap() {
            let Ok(skill_id) = skill.name().unwrap().parse::<i32>() else {
                continue;
            };
            if skill_id / 10_000 != job {
                continue;
            }
            let Some(action_node) = skill.child("action").unwrap() else {
                continue;
            };
            for action in action_node.children().unwrap() {
                if let Ok(NodeValue::String(action)) = action.value() {
                    actions.insert(action);
                }
            }
        }
    }

    let mut weapon_actions = std::collections::BTreeSet::new();
    for weapon_id in [
        1_300_000, 1_430_000, 1_450_000, 1_460_000, 1_370_000, 1_470_000, 1_490_000,
    ] {
        let mut look = openstory_protocol::CharacterLook::default();
        look.weapon_id = weapon_id;
        for (_, action) in character_weapon_attack_stances(&character_archive, &look).unwrap() {
            weapon_actions.insert(*action);
        }
    }

    for action in actions {
        assert!(
            explorer_action_visual_stance(&action).is_some()
                || magic_action_visual_stance(&action).is_some()
                || pirate_action_visual_stance(&action).is_some()
                || weapon_actions.contains(action.as_str()),
            "Explorer skill action {action:?} has no visual or weapon stance mapping"
        );
        let action_path = format!("00002000.img/{action}");
        assert!(
            character_archive
                .root()
                .resolve(&action_path)
                .unwrap()
                .is_some()
                || weapon_actions.contains(action.as_str()),
            "Explorer skill action {action:?} has no corresponding Character.nx frames"
        );
    }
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
fn charged_effect_cancellation_only_removes_the_matching_player_and_skill() {
    let mut scene = scene_with_mob();
    let frame = ProjectileFrameRuntime {
        delay: Duration::from_millis(100),
        sprites: Vec::new(),
    };
    scene.show_charged_skill_effect(None, 3_221_001, vec![frame.clone()]);
    scene.show_charged_skill_effect(Some(2), 3_221_001, vec![frame.clone()]);
    scene.show_charged_skill_effect(Some(3), 3_221_001, vec![frame]);
    scene.cancel_charged_skill_effect(Some(2), 3_221_001);
    assert_eq!(scene.character_effects.len(), 2);
    assert!(
        scene
            .character_effects
            .iter()
            .any(|effect| effect.character_id.is_none())
    );
    assert!(
        scene
            .character_effects
            .iter()
            .any(|effect| effect.character_id == Some(3))
    );
    scene.cancel_charged_skill_effect(None, 3_221_001);
    assert_eq!(scene.character_effects.len(), 1);
}

#[test]
fn combo_effect_survives_local_charged_skill_cleanup() {
    let mut scene = scene_with_mob();
    let frame = ProjectileFrameRuntime {
        delay: Duration::from_millis(100),
        sprites: Vec::new(),
    };
    scene.show_charged_skill_effect(None, SKILL_CRUSADER_COMBO, vec![frame.clone()]);
    scene.show_charged_skill_effect(None, 3_221_001, vec![frame]);
    scene.retain_local_charged_skill_effects(None);
    assert_eq!(scene.character_effects.len(), 1);
    assert_eq!(
        scene.character_effects[0].held_skill_id,
        Some(SKILL_CRUSADER_COMBO)
    );
    scene.advance_character_effects(20);
    assert_eq!(scene.character_effects.len(), 1);
    scene.cancel_charged_skill_effect(None, SKILL_CRUSADER_COMBO);
    assert!(scene.character_effects.is_empty());
}

#[test]
fn piercing_arrow_uses_one_impact_for_each_successive_target() {
    let effects = Arc::new(
        (0..6)
            .map(|z| SkillHitEffectAnimation {
                pos: 0,
                z,
                frames: Vec::new(),
            })
            .collect::<Vec<_>>(),
    );
    for index in 0..8 {
        let selected = MapSceneRuntime::target_hit_effects(3_221_001, &effects, index);
        assert_eq!(selected.len(), 1);
        assert_eq!(selected[0].z, index.min(5) as i8);
    }
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews/piercing-arrow-hits.png"]
fn piercing_arrow_loads_every_ordered_impact_animation() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    let mut sprites = Vec::new();
    let effects = append_skill_hit_effects(
        &mut sprites,
        &archive,
        3_221_001,
        1,
        120,
        true,
        &mut MapArtCache::default(),
    )
    .unwrap();
    assert_eq!(effects.len(), 6);
    let mut canvas = vec![32_u8; 1024 * 768 * 4];
    for pixel in canvas.chunks_exact_mut(4) {
        pixel[3] = 255;
    }
    for (row, effect) in effects.iter().enumerate() {
        for (column, frame) in effect.frames.iter().take(4).enumerate() {
            for sprite in &sprites[frame.sprites.clone()] {
                let mut rect = sprite.rect;
                rect.x += column as f32 * 225.0 - 350.0;
                rect.y += row as f32 * 105.0 - 440.0;
                composite_sprite(
                    &mut canvas,
                    1024,
                    768,
                    &DecodedSprite {
                        texture_key: sprite.texture_key.clone(),
                        rect,
                        depth_order: sprite.depth_order,
                        texture_width: sprite.texture_width,
                        texture_height: sprite.texture_height,
                        pixels: sprite.pixels.clone(),
                    },
                );
            }
        }
    }
    let output = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/ui-previews/piercing-arrow-hits.png");
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    write_png(&output, 1024, 768, &canvas).unwrap();
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews/summon-impact.png"]
fn summon_impact_and_projectile_art_are_available() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    let attackers = [
        2_121_005, 2_221_005, 2_311_006, 2_321_003, 3_111_005, 3_121_006, 3_211_005, 3_221_005,
        5_211_001, 5_211_002, 5_220_002,
    ];
    let canvas_height = attackers.len() as u32 * 170;
    let mut canvas = vec![32_u8; 1024 * canvas_height as usize * 4];
    for pixel in canvas.chunks_exact_mut(4) {
        pixel[3] = 255;
    }
    for (row, id) in attackers.into_iter().enumerate() {
        let mut sprites = Vec::new();
        let mut cache = MapArtCache::default();
        let hits = append_skill_hit_effects(&mut sprites, &archive, id, 1, 100, false, &mut cache)
            .unwrap();
        assert!(!hits.is_empty(), "missing hit artwork for {id}");
        let attack =
            append_summon_attack_animation(&mut sprites, &archive, id, &mut cache).unwrap();
        assert!(!attack.is_empty(), "missing attack animation for {id}");
        for (column, frame) in hits[0].frames.iter().take(4).enumerate() {
            for sprite in &sprites[frame.sprites.clone()] {
                let mut rect = sprite.rect;
                rect.x += column as f32 * 230.0 - 380.0;
                rect.y += row as f32 * 170.0 - 350.0;
                composite_sprite(
                    &mut canvas,
                    1024,
                    canvas_height,
                    &DecodedSprite {
                        texture_key: sprite.texture_key.clone(),
                        rect,
                        depth_order: sprite.depth_order,
                        texture_width: sprite.texture_width,
                        texture_height: sprite.texture_height,
                        pixels: sprite.pixels.clone(),
                    },
                );
            }
        }
        if id == 5_211_001 {
            let frames =
                append_summon_projectile_animation(&mut sprites, &archive, id, &mut cache).unwrap();
            assert!(!frames.is_empty());
            for sprite in &sprites[frames[0].sprites.clone()] {
                assert!(sprite.rect.x.abs() < 200.0 && sprite.rect.y.abs() < 200.0);
            }
        }
    }
    let output =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews/summon-impact.png");
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    write_png(&output, 1024, canvas_height, &canvas).unwrap();
}

#[test]
fn grenade_targets_the_landing_area_and_longer_holds_throw_further() {
    let mut scene = scene_with_mob();
    scene.facing_right = true;
    let short = scene.grenade_landing(0);
    let long = scene.grenade_landing(1_000);
    assert!(long.0 > short.0);
    assert_eq!(scene.grenade_landing(5_000), long);
    let area = [-50, 50, -50, 20];
    assert_eq!(scene.nearest_targets_at_point(3, short, area).len(), 1);
    assert!(scene.nearest_targets_at_point(3, long, area).is_empty());
    scene.facing_right = false;
    assert!(scene.grenade_landing(1_000).0 < scene.player.x);
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews/grenade-blast.png"]
fn grenade_blast_uses_authored_special_animation() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    let path = "520.img/skill/5201002/special";
    let node = archive.root().resolve(path).unwrap().unwrap();
    let mut sprites = Vec::new();
    let frames =
        append_summon_frames_from_node(&mut sprites, &node, path, &mut MapArtCache::default())
            .unwrap();
    assert!(frames.len() > 1);
    let mut selected = Vec::new();
    for frame in frames.iter().take(4) {
        for sprite in &sprites[frame.sprites.clone()] {
            selected.push(DecodedSprite {
                texture_key: sprite.texture_key.clone(),
                rect: sprite.rect,
                depth_order: sprite.depth_order,
                texture_width: sprite.texture_width,
                texture_height: sprite.texture_height,
                pixels: sprite.pixels.clone(),
            });
        }
    }
    let output =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews/grenade-blast.png");
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    write_png(&output, 1024, 768, &compose_scene(&selected, 1024, 768)).unwrap();
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews/charged-skills.png"]
fn charged_explorer_skills_load_their_held_effects() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    let mut canvas = vec![32_u8; 1024 * 768 * 4];
    for pixel in canvas.chunks_exact_mut(4) {
        pixel[3] = 255;
    }
    for (row, id) in [2_121_001, 3_221_001, 5_101_004, 5_201_002]
        .into_iter()
        .enumerate()
    {
        assert!(is_release_charged_skill(id));
        let path = format!("{:03}.img/skill/{id:07}/keydown", id / 10_000);
        let node = archive.root().resolve(&path).unwrap().unwrap();
        let mut sprites = Vec::new();
        let frames =
            append_summon_frames_from_node(&mut sprites, &node, &path, &mut MapArtCache::default())
                .unwrap();
        assert!(!frames.is_empty());
        for (column, frame) in frames.iter().take(4).enumerate() {
            for sprite in &sprites[frame.sprites.clone()] {
                let mut rect = sprite.rect;
                rect.x += column as f32 * 240.0 - 380.0;
                rect.y += row as f32 * 175.0 - 350.0;
                composite_sprite(
                    &mut canvas,
                    1024,
                    768,
                    &DecodedSprite {
                        texture_key: sprite.texture_key.clone(),
                        rect,
                        depth_order: sprite.depth_order,
                        texture_width: sprite.texture_width,
                        texture_height: sprite.texture_height,
                        pixels: sprite.pixels.clone(),
                    },
                );
            }
        }
    }
    let output =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews/charged-skills.png");
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    write_png(&output, 1024, 768, &canvas).unwrap();
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews/rapid-fire.png"]
fn rapid_fire_uses_its_authored_action_and_held_effects() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let characters = NxArchive::open(Path::new(&dir).join("Character.nx")).unwrap();
    let skills = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    let mut look = fixture_look();
    look.equips.retain(|(slot, _)| *slot != -11);
    look.weapon_id = 1_492_000;
    look.equips.push((-11, look.weapon_id));
    let mut sprites = Vec::new();
    let mut cache = MapArtCache::default();
    let frames = append_character_animations(
        &mut sprites,
        &characters,
        &look,
        512.0,
        GAMEPLAY_CAMERA_CENTER_Y,
        &mut cache,
    )
    .unwrap();
    let visual = character_skill_visual_stance(&skills, &look, 5_221_004, 1).unwrap();
    assert_eq!(Some(visual), pirate_action_visual_stance("rapidfire"));
    let body = frames
        .iter()
        .find(|frame| frame.motion == AvatarMotion::Attack(visual))
        .unwrap();
    let body_range = body.sprites.clone();
    let effects =
        append_skill_use_effects(&mut sprites, &skills, 5_221_004, 1, 120, true, &mut cache)
            .unwrap();
    assert_eq!(effects.len(), 2);
    assert!(effects[0].z < 0);
    assert!(!effects[1].frames.is_empty());
    let mut selected = Vec::new();
    for range in [
        effects[0].frames[0].sprites.clone(),
        body_range,
        effects[1].frames[0].sprites.clone(),
    ] {
        selected.extend(sprites[range].iter().map(|sprite| DecodedSprite {
            texture_key: sprite.texture_key.clone(),
            rect: sprite.rect,
            depth_order: sprite.depth_order,
            texture_width: sprite.texture_width,
            texture_height: sprite.texture_height,
            pixels: sprite.pixels.clone(),
        }));
    }
    let output =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews/rapid-fire.png");
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    write_png(&output, 1024, 768, &compose_scene(&selected, 1024, 768)).unwrap();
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
        0.0,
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
fn chakra_requires_less_than_half_maximum_hp() {
    assert!(chakra_hp_allows_cast(49, 100));
    assert!(!chakra_hp_allows_cast(50, 100));
    assert!(chakra_hp_allows_cast(50, 101));
    assert!(!chakra_hp_allows_cast(0, 0));
}

#[test]
fn chakra_recovers_only_after_uninterrupted_time() {
    let make = || ChakraRecovery {
        level: 1,
        remaining: Duration::from_secs(1),
        origin: (10.0, 20.0),
    };
    let mut recovery = make();
    assert_eq!(
        recovery.advance(Duration::from_millis(999), (10.0, 20.0), false, false),
        ChakraProgress::Recovering
    );
    assert_eq!(
        recovery.advance(Duration::from_millis(1), (10.0, 20.0), false, false),
        ChakraProgress::Complete
    );
    for (position, movement, incapacitated) in [
        ((10.0, 20.0), true, false),
        ((11.0, 20.0), false, false),
        ((10.0, 21.0), false, false),
        ((10.0, 20.0), false, true),
    ] {
        assert_eq!(
            make().advance(Duration::from_secs(2), position, movement, incapacitated),
            ChakraProgress::Interrupted
        );
    }
}

#[test]
fn chakra_damage_penalty_matches_v83_descriptions() {
    assert_eq!(chakra_interrupted_damage(100, 1), 200);
    assert_eq!(chakra_interrupted_damage(100, 10), 164);
    assert_eq!(chakra_interrupted_damage(100, 20), 133);
    assert_eq!(chakra_interrupted_damage(100, 30), 112);
    assert_eq!(chakra_interrupted_damage(0, 1), 0);
    assert_eq!(chakra_interrupted_damage(-1, 1), -1);
    assert_eq!(chakra_interrupted_damage(i32::MAX, 1), i32::MAX);
}

#[test]
fn chakra_damage_interrupts_only_on_a_hit() {
    let mut scene = scene_with_mob();
    let mut input = GameplayInput::default();
    input.chakra = Some(ChakraRecovery {
        level: 10,
        remaining: Duration::from_secs(1),
        origin: (0.0, 0.0),
    });
    assert_eq!(
        interrupt_chakra_for_damage(&mut input, &mut scene, 0, true),
        0
    );
    assert!(input.chakra.is_some());
    assert_eq!(
        interrupt_chakra_for_damage(&mut input, &mut scene, 100, true),
        164
    );
    assert!(input.chakra.is_none());
    assert_eq!(
        interrupt_chakra_for_damage(&mut input, &mut scene, 100, true),
        100
    );
    input.chakra = Some(ChakraRecovery {
        level: 1,
        remaining: Duration::from_secs(1),
        origin: (0.0, 0.0),
    });
    assert_eq!(
        interrupt_chakra_for_damage(&mut input, &mut scene, 100, false),
        100
    );
    assert!(input.chakra.is_none());
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks Chakra's v83 recovery data"]
fn chakra_recovery_matches_authored_levels() {
    let directory = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let skills = NxArchive::open(Path::new(&directory).join("Skill.nx")).unwrap();
    let strings = NxArchive::open(Path::new(&directory).join("String.nx")).unwrap();
    let text = strings
        .root()
        .resolve("Skill.img/4211001")
        .unwrap()
        .unwrap();
    for level in 1..=30 {
        let stats = skills
            .root()
            .resolve(&format!("421.img/skill/4211001/level/{level}"))
            .unwrap()
            .unwrap();
        assert_eq!(integer_property(&stats, "time"), Some(1));
        let description = string_property(&text, &format!("h{level}")).unwrap();
        let expected: i32 = description
            .rsplit_once("if hit: ")
            .unwrap()
            .1
            .trim_end_matches('%')
            .parse()
            .unwrap();
        assert_eq!(chakra_interrupted_damage(100, level), expected);
    }
}

#[test]
fn assassinate_requires_an_unexpired_dark_sight() {
    let now = Instant::now();
    let mut character = openstory_protocol::CharacterInfo::default();
    character.stats.job = 422;
    character.stats.hp = 100;
    character.stats.mp = 100;
    let mut skill = preview_skill_entry();
    skill.id = 4_221_001;
    skill.attack = true;
    skill.required_weapon = None;
    skill.bullet_cost = 0;
    let mut buffs = CharacterBuffs::default();
    assert_eq!(
        skill_use_block_reason(&skill, &character, None, &buffs, now),
        Some("Assassinate requires Dark Sight.")
    );
    let key = character_buff_key(openstory_protocol::BuffMaskGroup::Second, STATUS_DARKSIGHT);
    buffs.apply(key, 1, 4_001_003, 1000, now);
    assert_eq!(
        skill_use_block_reason(&skill, &character, None, &buffs, now),
        None
    );
    assert_eq!(
        skill_use_block_reason(
            &skill,
            &character,
            None,
            &buffs,
            now + Duration::from_secs(1)
        ),
        Some("Assassinate requires Dark Sight.")
    );
}

#[test]
fn ranged_buffs_do_not_require_ammunition_but_attacks_do() {
    let mut character = openstory_protocol::CharacterInfo::default();
    character.stats.job = 310;
    character.stats.hp = 100;
    character.stats.mp = 100;
    character.look.weapon_id = 1_452_000;
    character.look.equips.push((-11, 1_452_000));
    let now = Instant::now();
    let buffs = CharacterBuffs::default();
    let mut skill = preview_skill_entry();
    skill.id = 3_101_004;
    skill.attack = false;
    skill.stat_buff = true;
    skill.bullet_cost = 1;
    assert_eq!(
        skill_use_block_reason(&skill, &character, None, &buffs, now),
        None
    );
    skill.id = 3_001_004;
    skill.attack = true;
    skill.stat_buff = false;
    assert_eq!(
        skill_use_block_reason(&skill, &character, None, &buffs, now),
        Some("You do not have enough ammunition to use that skill.")
    );
}

#[test]
fn soul_arrow_supplies_matching_weapon_ammunition_until_expiration() {
    let now = Instant::now();
    let key = character_buff_key(
        openstory_protocol::BuffMaskGroup::Second,
        0x0001_0000_0000_0000,
    );
    for (job, weapon_id, buff_id) in [(310, 1_452_000, 3_101_004), (320, 1_462_000, 3_201_004)] {
        let mut character = openstory_protocol::CharacterInfo::default();
        character.stats.job = job;
        character.stats.hp = 100;
        character.stats.mp = 100;
        character.look.weapon_id = weapon_id;
        character.look.equips.push((-11, weapon_id));
        let mut skill = preview_skill_entry();
        skill.id = 3_001_004;
        skill.attack = true;
        skill.bullet_cost = 1;
        let mut buffs = CharacterBuffs::default();
        buffs.apply(key, 1, buff_id, 1_000, now);
        let weapon_type = weapon_id / 10_000;
        assert_eq!(
            weapon_attack_type(false, weapon_type, &buffs, now),
            openstory_protocol::AttackType::Ranged
        );
        assert_eq!(
            weapon_attack_type(false, weapon_type, &buffs, now + Duration::from_secs(1)),
            openstory_protocol::AttackType::Close
        );
        assert_eq!(
            weapon_attack_type(
                false,
                if weapon_type == 145 { 146 } else { 145 },
                &buffs,
                now
            ),
            openstory_protocol::AttackType::Close
        );
        assert_eq!(
            skill_use_block_reason(&skill, &character, None, &buffs, now),
            None
        );
        assert_eq!(
            skill_use_block_reason(
                &skill,
                &character,
                None,
                &buffs,
                now + Duration::from_secs(1)
            ),
            Some("You do not have enough ammunition to use that skill.")
        );
        buffs.cancel_masks(0, key.flag);
        assert_eq!(
            skill_use_block_reason(&skill, &character, None, &buffs, now),
            Some("You do not have enough ammunition to use that skill.")
        );
    }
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
fn echo_and_elemental_reset_follow_buff_lifetime() {
    let now = Instant::now();
    let mut buffs = CharacterBuffs::default();
    buffs.apply(
        character_buff_key(openstory_protocol::BuffMaskGroup::Second, 0x8000),
        4,
        1005,
        1000,
        now,
    );
    buffs.apply(
        character_buff_key(openstory_protocol::BuffMaskGroup::First, 0x2_0000_0000),
        1,
        12_101_005,
        1000,
        now,
    );
    assert_eq!(echo_attack_total(200, &buffs, now, 999), 208);
    assert_eq!(
        magic_element_after_reset(Some(b'F'), true, &buffs, now),
        None
    );
    assert_eq!(
        magic_element_after_reset(Some(b'F'), false, &buffs, now),
        Some(b'F')
    );
    let expired = now + Duration::from_secs(1);
    assert_eq!(echo_attack_total(200, &buffs, expired, 999), 200);
    assert_eq!(
        magic_element_after_reset(Some(b'F'), true, &buffs, expired),
        Some(b'F')
    );
}

#[test]
fn lucky_seven_and_triple_throw_use_luck_and_total_attack() {
    let mut attack = BasicAttackStats {
        physical_basis: None,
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
        critical_minimum_multiplier: 1.5,
        critical_multiplier: 1.5,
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
fn weapon_stances_and_special_ranges_use_character_stats() {
    let mut attack = BasicAttackStats {
        physical_basis: None,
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
        critical_minimum_multiplier: 1.5,
        critical_multiplier: 1.5,
    };
    attack.physical_basis = Some(PhysicalDamageBasis {
        strength: 100,
        dexterity: 20,
        luck: 200,
        mastery: 0.6,
        factor: 0.5,
    });
    attack.attack_type = openstory_protocol::AttackType::Close;
    attack.weapon_type = 143;
    apply_physical_attack_stance(&mut attack, 0, 18);
    assert_eq!(attack.maximum_damage, 260.0);
    apply_physical_attack_stance(&mut attack, 0, 27);
    assert_eq!(attack.maximum_damage, 160.0);
    attack.weapon_type = 144;
    apply_physical_attack_stance(&mut attack, 0, 18);
    assert_eq!(attack.maximum_damage, 160.0);
    apply_physical_attack_stance(&mut attack, 0, 27);
    assert_eq!(attack.maximum_damage, 260.0);
    attack.weapon_type = 146;
    apply_physical_attack_stance(&mut attack, 3_201_003, 30);
    assert!((attack.maximum_damage - 56.0).abs() < 1e-9);
    attack.weapon_type = 147;
    apply_physical_attack_stance(&mut attack, 0, 23);
    assert!((attack.minimum_damage - (140.0 / 3.0)).abs() < 1e-9);
    assert!((attack.maximum_damage - (320.0 / 3.0)).abs() < 1e-9);
    let mut mob = scene_with_mob().mobs[&1].traits;
    mob.elemental_resistances[2] = 3;
    attack.element = Some(b'L');
    attack.minimum_damage = 100.0;
    attack.maximum_damage = 100.0;
    apply_special_elemental_modifier(&mut attack, mob, Some(20), 15_100_004, 0);
    // The shared attack resolver later applies the ordinary 1.5 weakness;
    // this pre-adjustment makes the final charge bonus 1.35 instead.
    assert!((attack.maximum_damage * 1.5 - 135.0).abs() < 1e-9);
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
        physical_basis: None,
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
        critical_minimum_multiplier: 1.5,
        critical_multiplier: 1.5,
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
        critical_minimum_multiplier: 1.5,
        critical_multiplier: 1.5,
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
fn minimum_critical_damage_bonus_only_raises_the_low_end() {
    let mut baseline_scene = scene_with_mob();
    let baseline_mob = baseline_scene.mobs[&1].traits;
    let mut boosted_scene = scene_with_mob();
    let boosted_mob = boosted_scene.mobs[&1].traits;
    let mut baseline = BasicAttackStats {
        physical_basis: None,
        is_skill: false,
        weapon_type: 145,
        attack_type: openstory_protocol::AttackType::Ranged,
        projectile_id: None,
        attack_class: 0,
        speed: 6,
        level: 1,
        minimum_damage: 100.0,
        maximum_damage: 200.0,
        magic_total: 0,
        total_intelligence: 100,
        total_luck: 0,
        total_weapon_attack: 0,
        magic_damage: false,
        element: None,
        skill_damage_multiplier: 1.0,
        fixed_damage: None,
        accuracy: 100,
        critical: 1.0,
        critical_minimum_multiplier: 1.5,
        critical_multiplier: 1.5,
    };
    let baseline_damage = basic_attack_damage(&mut baseline_scene, baseline, baseline_mob).0;
    baseline.critical_minimum_multiplier += 0.15;
    let boosted_damage = basic_attack_damage(&mut boosted_scene, baseline, boosted_mob).0;
    assert!(boosted_damage > baseline_damage);
}

#[test]
fn physical_skill_percentage_applies_after_monster_defense() {
    let mut scene = scene_with_mob();
    let mut mob = scene.mobs[&1].traits;
    mob.physical_defense = 20.0;
    let attack = BasicAttackStats {
        physical_basis: None,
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
        critical_minimum_multiplier: 1.5,
        critical_multiplier: 1.5,
    };
    let (damage, _) = basic_attack_damage(&mut scene, attack, mob);
    assert!((176..=180).contains(&damage));
}

#[test]
fn mob_damage_and_hit_rate_use_upstream_v83_formulas() {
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
        critical_minimum_multiplier: 1.5,
        critical_multiplier: 1.5,
    };
    let mut scene = scene_with_mob();
    scene.attack_random_state = 1;
    let mut mob = scene.mobs[&1].traits;
    mob.level = 5;
    mob.physical_defense = 10.0;
    mob.magic_defense = 20.0;
    assert!((90..=91).contains(&basic_attack_damage(&mut scene, attack, mob).0));

    scene.attack_random_state = 1;
    attack.magic_damage = true;
    attack.total_intelligence = 10_000;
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
fn shadow_web_sends_a_positive_hit_for_the_server_status_roll() {
    let scene = scene_with_mob();
    let mob = scene.mobs[&1].traits;
    for skill in [
        4_001_002, 4_111_003, 14_111_001, 4_121_003, 4_221_003, 5_221_009,
    ] {
        assert_eq!(shadow_web_packet_damage(skill, true, mob, 0), 1);
        assert_eq!(shadow_web_packet_damage(skill, false, mob, 0), 0);
        assert_eq!(
            shadow_web_packet_damage(
                skill,
                true,
                MobTraits {
                    invincible: true,
                    ..mob
                },
                0
            ),
            0
        );
        assert_eq!(
            shadow_web_packet_damage(
                skill,
                true,
                MobTraits {
                    only_normal_attack: true,
                    ..mob
                },
                0
            ),
            0
        );
    }
    assert_eq!(shadow_web_packet_damage(0, true, mob, 0), 0);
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
        .unwrap()
        .into(),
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
fn neutral_mobs_roam_independently_of_player_position_and_local_hits() {
    for flying in [false, true] {
        let mut reference = scene_with_roaming_mob(1, flying);
        reference.player.x = -1000.0;
        let mut attacked = scene_with_roaming_mob(1, flying);
        attacked.player.x = 100.0;
        attacked.mark_mob_attacked(1);
        let mut paused = false;
        let mut moved = false;
        for _ in 0..1000 {
            let expected_packets = reference.advance_mobs(1);
            let packets = attacked.advance_mobs(1);
            let expected = &reference.mobs[&1];
            let actual = &attacked.mobs[&1];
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
fn aggressive_mobs_approach_and_make_repeated_passes_near_the_player() {
    for flying in [false, true] {
        let mut scene = scene_with_roaming_mob(2, flying);
        scene.player.x = 240.0;
        scene.player.y = if flying { -70.0 } else { 0.0 };
        let mob = scene.mobs.get_mut(&1).unwrap();
        mob.server_flip = false;
        mob.refresh_server_stance();
        scene.advance_mobs(240);
        let mut passed_left = false;
        let mut passed_right = false;
        for _ in 0..250 {
            scene.advance_mobs(1);
            let mob = &scene.mobs[&1];
            assert!((mob.x - scene.player.x).abs() < 40.0, "x = {}", mob.x);
            assert!((mob.y - scene.player.y).abs() <= 6.0, "y = {}", mob.y);
            passed_left |= mob.x < scene.player.x - 10.0;
            passed_right |= mob.x > scene.player.x + 10.0;
        }
        assert!(passed_left && passed_right);

        scene.player.x = 60.0;
        if flying {
            // Pursuit can cross the long foothold at y = 0.
            scene.player.y = 30.0;
        }
        scene.advance_mobs(240);
        let mob = &scene.mobs[&1];
        assert!((mob.x - scene.player.x).abs() < 40.0, "x = {}", mob.x);
        assert!((mob.y - scene.player.y).abs() <= 6.0, "y = {}", mob.y);
    }
}

#[test]
fn aggressive_ground_mob_patrols_the_ledge_toward_another_platform() {
    let mut scene = scene_with_roaming_mob(2, false);
    scene.footholds = Some(
        FootholdTree::new(vec![
            Foothold {
                id: 1,
                previous: 0,
                next: 0,
                layer: 1,
                x1: -2000,
                y1: 0,
                x2: 180,
                y2: 0,
            },
            Foothold {
                id: 2,
                previous: 0,
                next: 0,
                layer: 1,
                x1: 200,
                y1: 60,
                x2: 2000,
                y2: 60,
            },
        ])
        .unwrap()
        .into(),
    );
    scene.player.x = 250.0;
    scene.player.y = 60.0;
    scene.advance_mobs(150);
    let mut turned_at_edge = false;
    let mut moved_back = false;
    for _ in 0..150 {
        scene.advance_mobs(1);
        let mob = &scene.mobs[&1];
        assert_eq!(mob.foothold, 1);
        assert_eq!(mob.y, 0.0);
        assert!((155.0..=180.0).contains(&mob.x), "x = {}", mob.x);
        turned_at_edge |= mob.x == 180.0 && !mob.server_flip;
        moved_back |= mob.body.horizontal_speed < 0.0;
    }
    assert!(turned_at_edge && moved_back);
}

#[test]
fn server_aggro_updates_start_and_clear_pursuit_without_granting_control() {
    let mut scene = scene_with_roaming_mob(1, false);
    scene.player.x = 400.0;
    let response = |aggro| {
        let mut packet =
            openstory_protocol::PacketWriter::new(openstory_protocol::OPCODE_MOVE_MOB_RESPONSE);
        packet.write_i32(1);
        packet.write_i16(1);
        packet.write_u8(u8::from(aggro));
        packet.write_u16(100);
        packet.write_i8(0);
        packet.write_i8(0);
        openstory_protocol::parse_mob_movement_response(&packet.into_bytes()).unwrap()
    };
    assert!(scene.apply_mob_movement_response(response(true)).is_none());
    assert_eq!(scene.mobs[&1].control_mode, 2);
    scene.advance_mobs(40);
    assert!(scene.mobs[&1].x > 100.0);
    assert!(scene.apply_mob_movement_response(response(false)).is_none());
    assert_eq!(scene.mobs[&1].control_mode, 1);
    scene.player.x = -400.0;
    scene.advance_mobs(1);
    assert!(scene.mobs[&1].server_flip);

    scene.set_mob_control(1, 0);
    assert!(scene.apply_mob_movement_response(response(true)).is_none());
    assert_eq!(scene.mobs[&1].control_mode, 0);
    let before = scene.mobs[&1].body.clone();
    assert!(scene.advance_mobs(100).is_empty());
    assert_eq!(scene.mobs[&1].body, before);

    scene.apply_mob_movement(openstory_protocol::MapMobMovement {
        object_id: 1,
        skill_possible: false,
        action: -1,
        skill_id: 0,
        skill_level: 0,
        option: 0,
        start_x: 100,
        start_y: 0,
        fragments: vec![openstory_protocol::MovementFragment {
            command: 3,
            kind: openstory_protocol::MovementKind::Teleport,
            x: 350,
            y: -50,
            last_x: 100,
            stance: 4,
            ..Default::default()
        }],
    });
    assert_eq!(scene.mobs[&1].body.interpolate(0.5), (350.0, -50.0));
}

#[test]
fn knockback_pushes_an_aggressive_mob_away_before_it_resumes_pursuit() {
    let mut scene = scene_with_roaming_mob(2, false);
    scene.player.x = 35.0;
    scene.mobs.get_mut(&1).unwrap().animations.insert(
        MobMotion::Hit,
        vec![MobFrameRuntime {
            delay: Duration::from_millis(100),
            head_offset: None,
            sprites: Vec::new(),
        }],
    );
    scene.apply_mob_damage_reaction(1, 50, false);
    scene.advance_mobs(20);
    assert_eq!(scene.mobs[&1].motion, MobMotion::Hit);
    assert!(scene.mobs[&1].x > 100.0);
    scene.advance_mobs(80);
    assert_eq!(scene.mobs[&1].motion, MobMotion::Move);
    assert!(scene.mobs[&1].x < 100.0);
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
            .unwrap()
            .into(),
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

#[test]
fn final_attack_skills_match_their_weapon_families() {
    for (weapon, expected) in [
        (130, &[1_100_002, 1_200_002, 11_101_002][..]),
        (140, &[1_100_002, 1_200_002, 11_101_002][..]),
        (131, &[1_100_003][..]),
        (141, &[1_100_003][..]),
        (132, &[1_200_003][..]),
        (142, &[1_200_003][..]),
        (143, &[1_300_002][..]),
        (144, &[1_300_003][..]),
        (145, &[3_100_001, 13_101_002][..]),
        (146, &[3_200_001][..]),
    ] {
        assert_eq!(final_attack_skill_candidates(weapon), expected);
        assert!(expected.iter().all(|id| is_final_attack_skill(*id)));
    }
    assert!(final_attack_skill_candidates(147).is_empty());
    assert!(!is_final_attack_skill(1_000_000));
}

#[test]
fn warrior_final_attack_only_follows_power_strike_and_slash_blast() {
    for final_id in [
        1_100_002, 1_100_003, 1_200_002, 1_200_003, 1_300_002, 1_300_003, 11_101_002,
    ] {
        assert!(final_attack_can_follow(final_id, 1_001_004, 1, false));
        assert!(final_attack_can_follow(final_id, 1_001_005, 6, true));
        for skill_id in [0, 1_100_004, 1_100_005, 1_111_008, final_id] {
            assert!(!final_attack_can_follow(final_id, skill_id, 1, false));
        }
    }
}

#[test]
fn archer_final_attack_only_follows_first_job_skills_and_arrow_bomb_for_bows() {
    for final_id in [3_100_001, 3_200_001] {
        for skill_id in [3_001_004, 3_001_005] {
            assert!(final_attack_can_follow(final_id, skill_id, 1, false));
        }
        for skill_id in [0, 3_100_005, 3_111_004, 3_211_004, final_id] {
            assert!(!final_attack_can_follow(final_id, skill_id, 1, false));
        }
    }
    assert!(final_attack_can_follow(3_100_001, 3_101_005, 6, true));
    assert!(!final_attack_can_follow(3_200_001, 3_101_005, 6, true));
}

#[test]
fn power_knockback_pushes_low_damage_hits_but_not_misses() {
    let mut scene = scene_with_mob();
    let mob = scene.mobs.get_mut(&1).unwrap();
    mob.control_mode = 1;
    mob.traits.knockback = 100;
    mob.animations.insert(
        MobMotion::Hit,
        vec![MobFrameRuntime {
            delay: Duration::from_millis(100),
            head_offset: None,
            sprites: Vec::new(),
        }],
    );
    for (damage, expected) in [(0, MobMotion::Stand), (1, MobMotion::Hit)] {
        scene.schedule_mob_attack_impact_with_knockback(
            1,
            Arc::new(Vec::new()),
            false,
            Some(0.0),
            Some((
                openstory_protocol::MobDamage {
                    object_id: 1,
                    damage,
                },
                false,
                0.0,
            )),
            false,
            Duration::from_millis(8),
            true,
        );
        scene.advance_mobs(1);
        assert_eq!(scene.mobs[&1].motion, expected);
    }
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR"]
fn thrust_increases_movement_and_displayed_speed() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = |name: &str| NxArchive::open(Path::new(&dir).join(name)).unwrap();
    let characters = archive("Character.nx");
    let items = archive("Item.nx");
    let skill_archive = archive("Skill.nx");
    let buffs = CharacterBuffs::default();
    let forced = ForcedEquipmentStats::default();
    let mut character = ui_preview::preview_character();
    character.look.equips.clear();
    let mut skills = HashMap::new();
    for (job, skill_id) in [(311, 3_110_000), (321, 3_210_000)] {
        character.stats.job = job;
        let movement = |skills: &HashMap<i32, openstory_protocol::SkillEntry>| {
            player_movement_forces(
                &character,
                None,
                &characters,
                &skill_archive,
                skills,
                &buffs,
                &forced,
                false,
            )
        };
        assert_eq!(movement(&skills).2, 1.0);
        skills.insert(
            skill_id,
            openstory_protocol::SkillEntry {
                id: skill_id,
                level: 5,
                ..Default::default()
            },
        );
        let (walk, _, speed) = movement(&skills);
        assert!((speed - 1.1).abs() < 1e-9);
        assert!(walk > movement(&HashMap::new()).0);
        let detail = status_detail_combat_values(
            &character,
            None,
            &characters,
            &items,
            &skill_archive,
            &skills,
            &buffs,
            &forced,
        );
        assert_eq!(detail.speed, 110);
        skills.clear();
    }
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks equipment and active buffs in status details"]
fn status_details_include_equipment_and_active_buffs_without_weapon() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = |name: &str| NxArchive::open(Path::new(&dir).join(name)).unwrap();
    let characters = archive("Character.nx");
    let items = archive("Item.nx");
    let skill_archive = archive("Skill.nx");
    let mut character = ui_preview::preview_character();
    character.look.equips.clear();
    character.look.weapon_id = 0;
    character.stats.dexterity = 28;
    character.stats.luck = 12;
    character.stats.intelligence = 10;
    let inventory = openstory_protocol::InventorySnapshot {
        items: vec![openstory_protocol::InventoryItem {
            inventory_type: openstory_protocol::InventoryType::Equipped,
            slot: 1,
            item_id: 1_002_002,
            count: 1,
            equip: Some(openstory_protocol::EquipInventoryData {
                stats: [0, 5, 10, 7, 0, 0, 8, 5, 4, 6, 7, 3, 2, 5, 6],
                ..Default::default()
            }),
            ..Default::default()
        }],
        ..Default::default()
    };
    let now = Instant::now();
    let mut buffs = CharacterBuffs::default();
    for (index, (flag, value)) in [
        (0x8, 10),
        (0x0000_0001_0000_0000, 8),
        (0x0000_0004_0000_0000, 5),
        (0x0000_0002_0000_0000, 4),
        (0x0000_0008_0000_0000, 6),
        (0x0000_0010_0000_0000, 7),
        (0x0000_0020_0000_0000, 3),
        (BUFFSTAT_SPEED, 10),
        (0x0000_0100_0000_0000, 9),
    ]
    .into_iter()
    .enumerate()
    {
        buffs.apply(
            character_buff_key(openstory_protocol::BuffMaskGroup::Second, flag),
            value,
            900_000 + index as i32,
            60_000,
            now,
        );
    }
    let detail = status_detail_combat_values(
        &character,
        Some(&inventory),
        &characters,
        &items,
        &skill_archive,
        &HashMap::new(),
        &buffs,
        &ForcedEquipmentStats::default(),
    );
    assert_eq!(detail.attack_range, None);
    assert_eq!(detail.weapon_defense, 8);
    assert_eq!(detail.magic, 30);
    assert_eq!(detail.magic_defense, 12);
    assert_eq!(detail.accuracy, 49);
    assert_eq!(detail.avoidability, 25);
    assert_eq!(detail.hands, 2);
    assert_eq!(detail.speed, 115);
    assert_eq!(detail.jump, 115);
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks critical-hit descriptions"]
fn explorer_critical_skills_use_level_chance_and_damage() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    for (id, weapon, level, chance, multiplier) in [
        (3_000_001, 145, 1, 0.12, 1.05),
        (3_000_001, 145, 20, 0.40, 2.00),
        (4_100_001, 147, 10, 0.30, 1.40),
    ] {
        let skills = HashMap::from([(
            id,
            openstory_protocol::SkillEntry {
                id,
                level,
                ..Default::default()
            },
        )]);
        let (actual_chance, actual_multiplier) = physical_critical_stats(&archive, &skills, weapon);
        assert!((actual_chance - chance).abs() < 1e-9);
        assert!((actual_multiplier - multiplier).abs() < 1e-9);
    }
    let id = 5_110_000;
    let skills = HashMap::from([(
        id,
        openstory_protocol::SkillEntry {
            id,
            level: 20,
            ..Default::default()
        },
    )]);
    assert_eq!(stun_mastery_stats(&archive, &skills, 511), Some((0.6, 1.6)));
    assert_eq!(stun_mastery_stats(&archive, &skills, 521), None);
}

#[test]
fn sharp_eyes_adds_both_critical_rate_and_damage() {
    let mut chance = 0.4;
    let mut multiplier = 2.0;
    apply_sharp_eyes(&mut chance, &mut multiplier, Some((15 << 8) | 140));
    assert!((chance - 0.55).abs() < 1e-9);
    assert!((multiplier - 3.4).abs() < 1e-9);
    apply_sharp_eyes(&mut chance, &mut multiplier, None);
    assert!((chance - 0.55).abs() < 1e-9);
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks Shadow Partner attack and skill percentages"]
fn shadow_partner_uses_authored_percentages_for_each_attack_kind() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    let id = SKILL_SHADOW_PARTNER;
    let mut skills = HashMap::new();
    for (level, attack, skill) in [(1, 20, 21), (10, 49, 24), (20, 70, 34), (30, 80, 50)] {
        skills.insert(
            id,
            openstory_protocol::SkillEntry {
                id,
                level,
                ..Default::default()
            },
        );
        assert_eq!(
            shadow_partner_damage_percent(&archive, &skills, id, false),
            Some(attack)
        );
        assert_eq!(
            shadow_partner_damage_percent(&archive, &skills, id, true),
            Some(skill)
        );
    }
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks Explorer weapon expert bonuses"]
fn bow_and_crossbow_experts_use_absolute_authored_mastery_and_attack() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    for (job, weapon, id) in [(312, 145, 3_120_005), (322, 146, 3_220_004)] {
        let mut skills = HashMap::new();
        for (level, mastery, attack) in [(1, 0.65, 0), (10, 0.70, 3), (30, 0.90, 10)] {
            let _level_data = archive
                .root()
                .resolve(&format!(
                    "{:03}.img/skill/{id:07}/level/{level}",
                    id / 10_000
                ))
                .unwrap()
                .unwrap();
            skills.insert(
                id,
                openstory_protocol::SkillEntry {
                    id,
                    level,
                    ..Default::default()
                },
            );
            let (actual_mastery, actual_attack) =
                weapon_expert_bonus(&archive, &skills, job, weapon).unwrap();
            assert!((actual_mastery - mastery).abs() < 0.000_001);
            assert_eq!(actual_attack, attack);
            let expected_minimum_critical_bonus = if id == 3_120_005 {
                level as f64 / 30.0 * 0.15
            } else {
                0.0
            };
            assert!(
                (bow_expert_minimum_critical_bonus(&archive, &skills, job)
                    - expected_minimum_critical_bonus)
                    .abs()
                    < 0.000_001
            );
        }
        assert!(
            weapon_expert_bonus(
                &archive,
                &skills,
                job,
                if weapon == 145 { 146 } else { 145 }
            )
            .is_none()
        );
    }
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks the summoned Beholder mastery bonus"]
fn beholder_adds_its_authored_mastery_only_while_summoned() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    let id = 1_321_007;
    let now = Instant::now();
    for (level, expected_bonus) in [(1, 0.05), (10, 0.20)] {
        let mut buffs = CharacterBuffs::default();
        let skills = HashMap::from([(
            id,
            openstory_protocol::SkillEntry {
                id,
                level,
                ..Default::default()
            },
        )]);
        assert_eq!(
            beholder_mastery_bonus(&archive, &skills, 132, &buffs, now),
            0.0,
            "Beholder's bonus is inactive before its summon buff"
        );
        buffs.apply(
            character_buff_key(
                openstory_protocol::BuffMaskGroup::Second,
                0x0020_0000_0000_0000,
            ),
            1,
            id,
            60_000,
            now,
        );
        assert!(
            (beholder_mastery_bonus(&archive, &skills, 132, &buffs, now) - expected_bonus).abs()
                < 0.000_001
        );
        assert!(
            (add_mastery_bonus(0.60, expected_bonus) - (0.60 + expected_bonus)).abs() < 0.000_001,
            "Beholder mastery adds to weapon mastery"
        );
        assert_eq!(
            beholder_mastery_bonus(&archive, &skills, 131, &buffs, now),
            0.0,
            "the mastery bonus is Dark Knight only"
        );
    }
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks Explorer accuracy and avoidability passives"]
fn explorer_accuracy_and_avoidability_passives_use_their_level_data() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    for (id, job, expected) in [
        (3_000_000, 312, (10, 0)),
        (4_000_000, 412, (10, 10)),
        (5_000_000, 522, (10, 10)),
    ] {
        let skills = HashMap::from([(
            id,
            openstory_protocol::SkillEntry {
                id,
                level: 10,
                ..Default::default()
            },
        )]);
        assert_eq!(
            explorer_passive_accuracy_and_avoidability(&archive, &skills, job),
            expected
        );
        assert_eq!(
            explorer_passive_accuracy_and_avoidability(&archive, &skills, 112),
            (0, 0)
        );
    }
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks mage amplification"]
fn mage_element_amplification_changes_mp_cost_and_magic_damage() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    for (job, id) in [(211, 2_110_001), (221, 2_210_001)] {
        let skills = HashMap::from([(
            id,
            openstory_protocol::SkillEntry {
                id,
                level: 10,
                ..Default::default()
            },
        )]);
        assert_eq!(elemental_amplification(&archive, &skills, job), (150, 119));
        assert_eq!(elemental_amplification(&archive, &skills, 231), (100, 100));
        let mut skill = preview_skill_entry();
        skill.mp_cost = 11;
        assert_eq!(
            effective_skill_mp_cost(&skill, 150, &CharacterBuffs::default()),
            16
        );
    }
}

#[test]
fn energy_charge_updates_replace_old_gauge_and_reset() {
    let now = Instant::now();
    let mut buffs = CharacterBuffs::default();
    update_energy_charge(&mut buffs, 102, 511, now);
    assert!(!energy_charge_active(&buffs, now));
    update_energy_charge(&mut buffs, 10_000, 511, now);
    assert!(energy_charge_active(&buffs, now));
    update_energy_charge(&mut buffs, 15_000, 511, now);
    assert!(energy_charge_active(&buffs, now));
    assert_eq!(buffs.len(), 1);
    update_energy_charge(&mut buffs, 0, 511, now);
    assert!(!energy_charge_active(&buffs, now));
    assert!(buffs.is_empty());
    for id in [5_111_002, 5_111_004, 5_121_002] {
        assert!(requires_full_energy(id));
    }
    assert!(!requires_full_energy(5_111_001));
    assert!(requires_full_energy(15_101_005));
    assert!(requires_full_energy(15_111_001));
    assert_eq!(energy_charge_skill(511), Some(SKILL_ENERGY_CHARGE));
    assert_eq!(energy_charge_skill(1511), Some(SKILL_THUNDER_ENERGY_CHARGE));
    assert_eq!(energy_charge_skill(521), None);
    update_energy_charge(&mut buffs, 15_000, 1511, now);
    let key = character_buff_key(
        openstory_protocol::BuffMaskGroup::First,
        BUFFSTAT_ENERGY_CHARGE,
    );
    assert_eq!(
        buffs.get_active(&key, now).unwrap().skill_id,
        SKILL_THUNDER_ENERGY_CHARGE
    );
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks Energy Charge level data"]
fn full_energy_charge_applies_its_attack_accuracy_and_avoidability() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    let skills = HashMap::from([(
        SKILL_ENERGY_CHARGE,
        openstory_protocol::SkillEntry {
            id: SKILL_ENERGY_CHARGE,
            level: 20,
            ..Default::default()
        },
    )]);
    let mut buffs = CharacterBuffs::default();
    let now = Instant::now();
    update_energy_charge(&mut buffs, 9_999, 511, now);
    assert_eq!(
        energy_charge_stance(&archive, &skills, 511, &buffs, now),
        0.0
    );
    assert_eq!(
        energy_charge_bonuses(&archive, &skills, 511, &buffs, now),
        (0, 0, 0)
    );
    update_energy_charge(&mut buffs, 15_000, 511, now);
    let level = learned_skill_level(&archive, &skills, SKILL_ENERGY_CHARGE).unwrap();
    let stance = integer_property(&level, "prop").unwrap() as f64 / 100.0;
    assert_eq!(
        energy_charge_stance(&archive, &skills, 511, &buffs, now),
        stance
    );
    assert_eq!(
        energy_charge_bonuses(&archive, &skills, 511, &buffs, now),
        (15, 10, 10)
    );
    assert_eq!(
        energy_charge_bonuses(&archive, &skills, 521, &buffs, now),
        (0, 0, 0)
    );
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews/explorer-actions.png"]
fn explorer_custom_actions_use_authored_body_frames() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let character_archive = NxArchive::open(Path::new(&dir).join("Character.nx")).unwrap();
    let skills = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    let cases = [
        (1_121_006, "rush2", 1_402_000),
        (4_211_002, "assaulter", 1_332_000),
        (4_201_005, "savage", 1_332_000),
        (4_221_001, "assassination", 1_332_000),
        (1_101_007, "alert2", 1_402_000),
        (4_121_008, "ninjastorm", 1_472_000),
        (4_121_004, "alert3", 1_472_000),
    ];
    let mut canvas = vec![32_u8; 1024 * 768 * 4];
    for pixel in canvas.chunks_exact_mut(4) {
        pixel[3] = 255;
    }
    for (row, (skill, action, weapon)) in cases.into_iter().enumerate() {
        let mut look = fixture_look();
        look.equips.retain(|(slot, _)| *slot != -11);
        look.weapon_id = weapon;
        look.equips.push((-11, weapon));
        let mut sprites = Vec::new();
        let frames = append_character_animations(
            &mut sprites,
            &character_archive,
            &look,
            128.0,
            160.0,
            &mut MapArtCache::default(),
        )
        .unwrap();
        let visual = character_skill_visual_stance(&skills, &look, skill, 1).unwrap();
        assert_eq!(
            Some(visual),
            explorer_action_visual_stance(action).or_else(|| magic_action_visual_stance(action))
        );
        let selected = frames
            .iter()
            .filter(|frame| frame.motion == AvatarMotion::Attack(visual))
            .collect::<Vec<_>>();
        assert!(selected.len() >= 2, "missing authored frames for {action}");
        for (column, frame) in selected.iter().take(5).enumerate() {
            for sprite in &sprites[frame.sprites.clone()] {
                let mut rect = sprite.rect;
                rect.x += column as f32 * 120.0;
                rect.y += row as f32 * 85.0;
                let copy = DecodedSprite {
                    texture_key: sprite.texture_key.clone(),
                    rect,
                    depth_order: sprite.depth_order,
                    texture_width: sprite.texture_width,
                    texture_height: sprite.texture_height,
                    pixels: sprite.pixels.clone(),
                };
                composite_sprite(&mut canvas, 1024, 768, &copy);
            }
        }
    }
    let output =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews/explorer-actions.png");
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    write_png(&output, 1024, 768, &canvas).unwrap();
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews/archer-area-hits.png"]
fn preview_archer_area_hit_animations() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    let mut canvas = vec![32_u8; 1024 * 768 * 4];
    for pixel in canvas.chunks_exact_mut(4) {
        pixel[3] = 255;
    }
    for (row, id) in [3_111_004, 3_211_004, 3_111_003, 3_211_003]
        .into_iter()
        .enumerate()
    {
        let mut sprites = Vec::new();
        let effects = append_skill_hit_effects(
            &mut sprites,
            &archive,
            id,
            1,
            100,
            true,
            &mut MapArtCache::default(),
        )
        .unwrap();
        assert!(!effects.is_empty(), "missing hit effect {id}");
        for (column, frame) in effects[0].frames.iter().take(4).enumerate() {
            for sprite in &sprites[frame.sprites.clone()] {
                let mut rect = sprite.rect;
                rect.x += column as f32 * 230.0 - 350.0;
                rect.y += row as f32 * 175.0 - 300.0;
                let copy = DecodedSprite {
                    texture_key: sprite.texture_key.clone(),
                    rect,
                    depth_order: sprite.depth_order,
                    texture_width: sprite.texture_width,
                    texture_height: sprite.texture_height,
                    pixels: sprite.pixels.clone(),
                };
                composite_sprite(&mut canvas, 1024, 768, &copy);
            }
        }
    }
    let output =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews/archer-area-hits.png");
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    write_png(&output, 1024, 768, &canvas).unwrap();
}

#[test]
fn heal_targets_only_undead_even_when_living_monsters_are_closer() {
    let mut scene = scene_with_mob();
    scene.mobs.clear();
    for id in 1..=20 {
        let mut mob = scene_with_mob().mobs.remove(&1).unwrap();
        mob.x = f64::from(id * 3);
        mob.body.x = mob.x;
        mob.traits.undead = id == 20;
        scene.mobs.insert(id, mob);
    }
    let targets = scene.nearest_undead_heal_targets(6, [-250, 250, -150, 100]);
    assert_eq!(targets.len(), 1);
    assert_eq!(targets[0].0, 20);
    scene.mobs.get_mut(&20).unwrap().dying = true;
    assert!(
        scene
            .nearest_undead_heal_targets(6, [-250, 250, -150, 100])
            .is_empty()
    );
}

#[test]
fn heal_undead_selection_obeys_shared_character_slots() {
    let mut scene = scene_with_mob();
    scene.mobs.clear();
    for id in 1..=6 {
        let mut mob = scene_with_mob().mobs.remove(&1).unwrap();
        mob.x = f64::from(id * 3);
        mob.body.x = mob.x;
        mob.traits.undead = true;
        scene.mobs.insert(id, mob);
    }
    for (characters, expected) in [(1, 5), (2, 4), (3, 3), (6, 0)] {
        let slots = openstory_core::combat::heal_undead_slots(characters);
        let targets = scene.nearest_undead_heal_targets(slots, [-250, 250, -150, 100]);
        assert_eq!(targets.len(), expected);
    }
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks Heal damage cap"]
fn heal_undead_damage_uses_the_server_cap_and_skill_level() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    let first = archive
        .root()
        .resolve("230.img/skill/2301002/level/1")
        .unwrap()
        .unwrap();
    let last = archive
        .root()
        .resolve("230.img/skill/2301002/level/30")
        .unwrap()
        .unwrap();
    let first_hp = integer_property(&first, "hp").unwrap();
    let last_hp = integer_property(&last, "hp").unwrap();
    assert!(first_hp > 0 && last_hp > first_hp);
    let base = ((200.0_f64 * 4.8 + 30.0 * 4.0) * 300.0 / 1000.0).round() as i32;
    assert_eq!(
        heal_undead_max_damage(200, 30, 300, first_hp),
        base * first_hp as i32 / 100
    );
    assert!(
        heal_undead_max_damage(200, 30, 300, last_hp)
            > heal_undead_max_damage(200, 30, 300, first_hp)
    );
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews/heal-undead-hit.png"]
fn heal_undead_uses_authored_hit_animation() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    let mut sprites = Vec::new();
    let effects = append_skill_hit_effects(
        &mut sprites,
        &archive,
        SKILL_HEAL,
        1,
        30,
        false,
        &mut MapArtCache::default(),
    )
    .unwrap();
    assert!(!effects.is_empty());
    let frames = effects
        .iter()
        .flat_map(|effect| &effect.frames)
        .filter(|frame| !frame.sprites.is_empty())
        .collect::<Vec<_>>();
    let frame = frames[frames.len() / 2];
    let selected = sprites
        .into_iter()
        .enumerate()
        .filter_map(|(index, sprite)| frame.sprites.contains(&index).then_some(sprite))
        .collect::<Vec<_>>();
    let output =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews/heal-undead-hit.png");
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    write_png(&output, 1024, 768, &compose_scene(&selected, 1024, 768)).unwrap();
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks unarmed Heal stats"]
fn unarmed_heal_uses_equipment_and_buffed_stats() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let characters = NxArchive::open(Path::new(&dir).join("Character.nx")).unwrap();
    let skills = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    let mut character = ui_preview::preview_character();
    character.look.equips.clear();
    character.look.weapon_id = 0;
    character.stats.intelligence = 100;
    character.stats.luck = 30;
    let mut equip = openstory_protocol::EquipInventoryData::default();
    equip.stats[2] = 10;
    equip.stats[3] = 5;
    equip.stats[7] = 20;
    let mut inventory = openstory_protocol::InventorySnapshot::default();
    inventory.items.push(openstory_protocol::InventoryItem {
        inventory_type: openstory_protocol::InventoryType::Equipped,
        slot: 1,
        equip: Some(equip),
        ..Default::default()
    });
    let now = Instant::now();
    let mut buffs = CharacterBuffs::default();
    buffs.apply(
        character_buff_key(openstory_protocol::BuffMaskGroup::Second, 0x8),
        10,
        2_321_000,
        10000,
        now,
    );
    buffs.apply(
        character_buff_key(
            openstory_protocol::BuffMaskGroup::Second,
            0x0000_0004_0000_0000,
        ),
        5,
        2_101_001,
        10000,
        now,
    );
    let attack = unarmed_heal_attack_stats(
        &character,
        Some(&inventory),
        &characters,
        &skills,
        &HashMap::new(),
        &buffs,
        &ForcedEquipmentStats::default(),
    );
    assert_eq!(
        (
            attack.total_intelligence,
            attack.total_luck,
            attack.magic_total
        ),
        // Maple Warrior's INT increase also contributes to magic attack.
        (121, 38, 146)
    );
    assert!(
        heal_undead_max_damage(
            attack.total_intelligence,
            attack.total_luck,
            attack.magic_total,
            100
        ) > 0
    );
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks undead mob metadata"]
fn undead_mob_trait_is_loaded_from_nx() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&dir).join("Mob.nx")).unwrap();
    let id = archive
        .root()
        .children()
        .unwrap()
        .into_iter()
        .find_map(|mob| {
            let name = mob.name().ok()?;
            let id = name.strip_suffix(".img")?.parse::<i32>().ok()?;
            let info = mob.child("info").ok()??;
            (integer_property(&info, "undead").unwrap_or(0) != 0).then_some(id)
        })
        .expect("local NX archive contains undead monsters");
    let (_, _, _, traits, _) =
        append_mob_animations(&mut Vec::new(), &archive, id, &mut MapArtCache::default()).unwrap();
    assert!(traits.undead, "undead flag lost for mob {id}");
}

#[test]
fn combo_orb_animation_tracks_count_and_loops() {
    let art = (0..6)
        .map(|index| ProjectileFrameRuntime {
            delay: Duration::from_millis(300),
            sprites: vec![(
                index,
                SpriteRect {
                    x: 0.0,
                    y: 0.0,
                    width: 42.0,
                    height: 42.0,
                    blend_mode: BlendMode::Alpha,
                },
            )],
        })
        .collect::<Vec<_>>();
    assert!(combo_orb_frames(&art, 0).is_empty());
    for count in [1, 5, 10] {
        let frames = combo_orb_frames(&art, count);
        assert_eq!(frames.len(), 24);
        assert!(
            frames
                .iter()
                .all(|frame| frame.sprites.len() == count as usize)
        );
        assert_ne!(frames[0].sprites[0].1.x, frames[6].sprites[0].1.x);
    }
    assert_eq!(combo_orb_frames(&art, 100)[0].sprites.len(), 10);
}

#[test]
fn combo_zero_value_has_no_orbs() {
    let now = Instant::now();
    let key = character_buff_key(openstory_protocol::BuffMaskGroup::Second, BUFFSTAT_COMBO);
    let mut buffs = CharacterBuffs::default();
    buffs.apply(key, 0, SKILL_CRUSADER_COMBO, 1_000, now);
    assert!(buffs.get_active(&key, now).is_some());
    assert_eq!(combo_visible_orbs(0), 0);
    assert_eq!(combo_visible_orbs(1), 0);
    assert_eq!(combo_visible_orbs(2), 1);
    assert_eq!(combo_visible_orbs(6), 5);
    assert_eq!(combo_orb_art_skill(5, true), SKILL_CRUSADER_COMBO);
    assert_eq!(combo_orb_art_skill(6, true), SKILL_HERO_ADVANCED_COMBO);
    assert_eq!(combo_orb_art_skill(6, false), SKILL_CRUSADER_COMBO);
    assert!(!character_can_use_skill(111, SKILL_HERO_ADVANCED_COMBO));
    assert!(character_can_use_skill(112, SKILL_HERO_ADVANCED_COMBO));

    let art = (0..2)
        .map(|index| ProjectileFrameRuntime {
            delay: Duration::from_millis(100),
            sprites: vec![(
                index,
                SpriteRect {
                    x: 512.0,
                    y: GAMEPLAY_CAMERA_CENTER_Y,
                    width: 42.0,
                    height: 42.0,
                    blend_mode: BlendMode::Alpha,
                },
            )],
        })
        .collect::<Vec<_>>();
    let mut scene = scene_with_mob();
    scene.show_charged_skill_effect(
        None,
        SKILL_CRUSADER_COMBO,
        combo_orb_frames(&art, combo_visible_orbs(0)),
    );
    scene.advance_character_effects(10);
    assert!(scene.character_effects.is_empty());
    assert!(
        buffs
            .get_active(&key, now + Duration::from_secs(1))
            .is_none()
    );
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews/combo-orbs.png"]
fn preview_crusader_combo_orbs() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let skill = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    let character = NxArchive::open(Path::new(&dir).join("Character.nx")).unwrap();
    let mut orb_sprites = Vec::new();
    let path = if std::env::var_os("OPENSTORY_PREVIEW_ADVANCED_COMBO").is_some() {
        "112.img/skill/1120003/state"
    } else {
        "111.img/skill/1111002/state"
    };
    let node = skill.root().resolve(path).unwrap().unwrap();
    let assets =
        append_summon_frames_from_node(&mut orb_sprites, &node, path, &mut MapArtCache::default())
            .unwrap();
    let draws = orb_sprites
        .iter()
        .enumerate()
        .map(|(i, sprite)| (i, sprite.rect))
        .collect::<Vec<_>>();
    let art = projectile_frames_runtime(assets, &draws);
    let mut avatar = Vec::new();
    let avatars = append_character_animations(
        &mut avatar,
        &character,
        &fixture_look(),
        512.0,
        GAMEPLAY_CAMERA_CENTER_Y,
        &mut MapArtCache::default(),
    )
    .unwrap();
    let standing = avatars
        .iter()
        .find(|frame| frame.motion == AvatarMotion::Stand)
        .unwrap();
    let mut canvas = vec![32_u8; 1024 * 768 * 4];
    for pixel in canvas.chunks_exact_mut(4) {
        pixel[3] = 255;
    }
    let counts = if path.starts_with("112") {
        [6, 7, 8, 10]
    } else {
        [0, 1, 3, 5]
    };
    for (column, count) in counts.into_iter().enumerate() {
        for (row, phase) in [0, 6, 12].into_iter().enumerate() {
            let offset_x = column as f32 * 240.0 - 360.0;
            let offset_y = row as f32 * 180.0 - 350.0;
            for sprite in &avatar[standing.sprites.clone()] {
                let mut copy = DecodedSprite {
                    texture_key: sprite.texture_key.clone(),
                    rect: sprite.rect,
                    depth_order: sprite.depth_order,
                    texture_width: sprite.texture_width,
                    texture_height: sprite.texture_height,
                    pixels: sprite.pixels.clone(),
                };
                copy.rect.x += offset_x;
                copy.rect.y += offset_y;
                composite_sprite(&mut canvas, 1024, 768, &copy);
            }
            let frames = combo_orb_frames(&art, count);
            for (index, rect) in frames
                .get(phase)
                .into_iter()
                .flat_map(|frame| &frame.sprites)
            {
                let sprite = &orb_sprites[*index];
                let mut copy = DecodedSprite {
                    texture_key: sprite.texture_key.clone(),
                    rect: *rect,
                    depth_order: sprite.depth_order,
                    texture_width: sprite.texture_width,
                    texture_height: sprite.texture_height,
                    pixels: sprite.pixels.clone(),
                };
                copy.rect.x += offset_x;
                copy.rect.y += offset_y;
                composite_sprite(&mut canvas, 1024, 768, &copy);
            }
        }
    }
    let output = Path::new(env!("CARGO_MANIFEST_DIR")).join(if path.starts_with("112") {
        "../../target/ui-previews/combo-orbs-advanced.png"
    } else {
        "../../target/ui-previews/combo-orbs.png"
    });
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    write_png(&output, 1024, 768, &canvas).unwrap();
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR"]
fn dash_bonuses_change_movement_and_displayed_stats() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = |name: &str| NxArchive::open(Path::new(&dir).join(name)).unwrap();
    let characters = archive("Character.nx");
    let items = archive("Item.nx");
    let skills_archive = archive("Skill.nx");
    let mut character = ui_preview::preview_character();
    character.look.equips.clear();
    character.look.weapon_id = 0;
    let skills = HashMap::new();
    let forced = ForcedEquipmentStats::default();
    let mut buffs = CharacterBuffs::default();
    let now = Instant::now();
    for (flag, value) in [(0x0008_0000_0000_0000, 30), (0x0010_0000_0000_0000, 15)] {
        buffs.apply(
            character_buff_key(openstory_protocol::BuffMaskGroup::First, flag),
            value,
            5_001_005,
            60_000,
            now,
        );
    }
    let movement = player_movement_forces(
        &character,
        None,
        &characters,
        &skills_archive,
        &skills,
        &buffs,
        &forced,
        false,
    );
    assert!((movement.2 - 1.3).abs() < 1e-9);
    assert!((movement.1 - 5.025).abs() < 1e-9);
    let detail = status_detail_combat_values(
        &character,
        None,
        &characters,
        &items,
        &skills_archive,
        &skills,
        &buffs,
        &forced,
    );
    assert_eq!((detail.speed, detail.jump), (130, 115));
    buffs.cancel_skill(5_001_005);
    let detail = status_detail_combat_values(
        &character,
        None,
        &characters,
        &items,
        &skills_archive,
        &skills,
        &buffs,
        &forced,
    );
    assert_eq!((detail.speed, detail.jump), (100, 100));
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR"]
fn pirate_attacks_have_packet_stances_and_authored_actions() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let characters = NxArchive::open(Path::new(&dir).join("Character.nx")).unwrap();
    let skills = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    for (weapon_id, class, attack_type, cases) in [
        (
            1_482_000,
            8,
            openstory_protocol::AttackType::Close,
            &[(5_001_001, "straight"), (5_001_002, "somersault")][..],
        ),
        (
            1_492_000,
            9,
            openstory_protocol::AttackType::Ranged,
            &[(5_001_003, "doublefire")][..],
        ),
    ] {
        let mut look = fixture_look();
        look.equips.retain(|(slot, _)| *slot != -11);
        look.weapon_id = weapon_id;
        look.equips.push((-11, weapon_id));
        let stances = character_weapon_attack_stances(&characters, &look).unwrap();
        assert!(!stances.is_empty());
        for &(id, action) in cases {
            let packet_stance = character_skill_action_stance(&skills, &characters, &look, id, 1)
                .unwrap()
                .or_else(|| {
                    regular_attack_stance(
                        class,
                        weapon_id / 10_000,
                        attack_type == openstory_protocol::AttackType::Ranged,
                        0,
                    )
                })
                .unwrap();
            assert!(stances.iter().any(|(stance, _)| *stance == packet_stance));
            assert_eq!(
                character_skill_visual_stance(&skills, &look, id, 1),
                pirate_action_visual_stance(action)
            );
            let packet = openstory_protocol::build_player_attack_packet(
                &openstory_protocol::PlayerAttackPacket {
                    attack_type,
                    hit_count: if id == 5_001_003 { 2 } else { 1 },
                    skill_id: id,
                    charge: 0,
                    display: 0,
                    to_left: false,
                    stance: packet_stance,
                    speed: 5,
                    targets: vec![],
                },
            )
            .unwrap();
            assert!(!packet.is_empty());
        }
    }
}

#[test]
fn double_shot_requires_a_gun_and_bullets() {
    let mut character = openstory_protocol::CharacterInfo::default();
    character.stats.job = 500;
    character.stats.hp = 100;
    character.stats.mp = 100;
    let mut skill = preview_skill_entry();
    skill.id = 5_001_003;
    skill.level = 1;
    skill.attack = true;
    skill.required_weapon = Some(149);
    skill.bullet_cost = 2;
    let buffs = CharacterBuffs::default();
    let now = Instant::now();
    character.look.weapon_id = 1_482_000;
    assert_eq!(
        skill_use_block_reason(&skill, &character, None, &buffs, now),
        Some("You cannot use that skill with your current weapon.")
    );
    character.look.weapon_id = 1_492_000;
    assert_eq!(
        skill_use_block_reason(&skill, &character, None, &buffs, now),
        Some("You do not have enough ammunition to use that skill.")
    );
    let inventory = openstory_protocol::InventorySnapshot {
        items: vec![openstory_protocol::InventoryItem {
            inventory_type: openstory_protocol::InventoryType::Use,
            item_id: 2_330_000,
            count: 2,
            ..Default::default()
        }],
        ..Default::default()
    };
    assert_eq!(
        skill_use_block_reason(&skill, &character, Some(&inventory), &buffs, now),
        None
    );
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; verifies and renders knuckle basic attacks"]
fn knuckle_basic_attack_uses_real_weapon_stats_frames_and_packet() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = |name: &str| NxArchive::open(Path::new(&dir).join(name)).unwrap();
    let characters = archive("Character.nx");
    let items = archive("Item.nx");
    let skills = archive("Skill.nx");
    let mut character = ui_preview::preview_character();
    character.stats.job = 500;
    character.stats.strength = 30;
    character.stats.dexterity = 20;
    character.look = fixture_look();
    character.look.weapon_id = 1_482_000;
    character.look.equips.retain(|(slot, _)| *slot != -11);
    character.look.equips.push((-11, 1_482_000));
    let stats = basic_attack_stats(
        &character,
        None,
        &characters,
        &items,
        &skills,
        &HashMap::new(),
        &CharacterBuffs::default(),
        &ForcedEquipmentStats::default(),
    )
    .unwrap()
    .unwrap();
    assert_eq!(stats.attack_class, 8);
    assert_eq!(stats.attack_type, openstory_protocol::AttackType::Close);
    assert!(stats.maximum_damage > 0.0);
    let mut sprites = Vec::new();
    let frames = append_character_animations(
        &mut sprites,
        &characters,
        &character.look,
        128.0,
        160.0,
        &mut MapArtCache::default(),
    )
    .unwrap();
    let mut canvas = vec![0_u8; 480 * 240 * 4];
    for pixel in canvas.chunks_exact_mut(4) {
        pixel.copy_from_slice(&[32, 32, 32, 255]);
    }
    for index in 0..2 {
        let stance =
            regular_attack_stance(stats.attack_class, stats.weapon_type, false, index).unwrap();
        let frame = frames
            .iter()
            .find(|frame| frame.motion == AvatarMotion::Attack(stance))
            .expect("knuckle attack must have drawable avatar frames");
        assert!(!frame.sprites.is_empty());
        let range = normal_weapon_attack_range(&characters, &character.look, stance)
            .unwrap_or([-400, -5, -50, 50]);
        assert!(range[0] < range[1] && range[2] < range[3]);
        let packet = openstory_protocol::build_player_attack_packet(
            &openstory_protocol::PlayerAttackPacket {
                attack_type: stats.attack_type,
                hit_count: 1,
                skill_id: 0,
                charge: 0,
                display: 0,
                to_left: false,
                stance,
                speed: stats.speed,
                targets: vec![],
            },
        )
        .unwrap();
        assert!(!packet.is_empty());
        for sprite in &sprites[frame.sprites.clone()] {
            let mut rect = sprite.rect;
            rect.x += index as f32 * 180.0;
            let copy = DecodedSprite {
                texture_key: sprite.texture_key.clone(),
                rect,
                depth_order: sprite.depth_order,
                texture_width: sprite.texture_width,
                texture_height: sprite.texture_height,
                pixels: sprite.pixels.clone(),
            };
            composite_sprite(&mut canvas, 480, 240, &copy);
        }
    }
    let output = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/ui-previews/knuckle-basic-attack.png");
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    write_png(&output, 480, 240, &canvas).unwrap();
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; renders grenade preparation and projectile"]
fn grenade_preparation_and_projectile_use_authored_assets() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let characters = NxArchive::open(Path::new(&dir).join("Character.nx")).unwrap();
    let skills = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    let dash = characters
        .root()
        .resolve("00002000.img/dash/0")
        .unwrap()
        .unwrap();
    assert_eq!(string_property(&dash, "action").as_deref(), Some("walk1"));
    assert_eq!(integer_property(&dash, "frame"), Some(0));
    let mut look = fixture_look();
    look.equips.retain(|(slot, _)| *slot != -11);
    look.weapon_id = 1_492_000;
    look.equips.push((-11, look.weapon_id));
    let mut sprites = Vec::new();
    let frames = append_character_animations(
        &mut sprites,
        &characters,
        &look,
        120.0,
        160.0,
        &mut MapArtCache::default(),
    )
    .unwrap();
    let pose = frames
        .iter()
        .find(|frame| frame.motion == AvatarMotion::Walk)
        .unwrap();
    assert!(!pose.sprites.is_empty());
    let mut canvas = vec![32_u8; 480 * 240 * 4];
    for pixel in canvas.chunks_exact_mut(4) {
        pixel[3] = 255;
    }
    for sprite in &sprites[pose.sprites.clone()] {
        composite_sprite(&mut canvas, 480, 240, sprite);
    }
    let mut projectile_sprites = Vec::new();
    let projectile = append_skill_projectile_animation(
        &mut projectile_sprites,
        &skills,
        5_201_002,
        1,
        &mut MapArtCache::default(),
    )
    .unwrap()
    .unwrap();
    assert!(projectile.len() > 1);
    for sprite in &projectile_sprites[projectile[0].sprites.clone()] {
        let mut rect = sprite.rect;
        rect.x += 300.0;
        rect.y += 120.0;
        let copy = DecodedSprite {
            texture_key: sprite.texture_key.clone(),
            rect,
            depth_order: sprite.depth_order,
            texture_width: sprite.texture_width,
            texture_height: sprite.texture_height,
            pixels: sprite.pixels.clone(),
        };
        composite_sprite(&mut canvas, 480, 240, &copy);
    }
    let output = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/ui-previews/grenade-preparation.png");
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    write_png(&output, 480, 240, &canvas).unwrap();
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks first-job Pirate hit timing against NX"]
fn first_job_pirate_attack_hit_timing_follows_authored_actions() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let characters = NxArchive::open(Path::new(&dir).join("Character.nx")).unwrap();
    let skills = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    for (id, weapon, action, hits) in [
        (5_001_001, 1_482_000, "straight", 1),
        (5_001_002, 1_482_000, "somersault", 1),
        (5_001_003, 1_492_000, "doublefire", 2),
    ] {
        let mut look = fixture_look();
        look.equips.retain(|(slot, _)| *slot != -11);
        look.weapon_id = weapon;
        look.equips.push((-11, weapon));
        let authored = body_action_hit_delays_ms(&characters, action).unwrap();
        assert!(!authored.is_empty(), "{action} has no authored hit frame");
        let delays = attack_hit_delays(&characters, &skills, &look, id, 1, 0, 6, Some(1.0), hits);
        assert_eq!(delays[0], Duration::from_millis(u64::from(authored[0])));
        if hits == 2 {
            assert!(delays[1] >= delays[0] + Duration::from_millis(90));
        }
    }
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks second-job Pirate action timing"]
fn second_job_pirate_attacks_use_authored_hit_frames() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let characters = NxArchive::open(Path::new(&dir).join("Character.nx")).unwrap();
    let skills = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    for (id, weapon, action, hits) in [
        (5_101_002, 1_482_000, "backspin", 1),
        (5_101_003, 1_482_000, "doubleupper", 2),
        (5_101_004, 1_482_000, "screw", 1),
        (5_201_004, 1_492_000, "fake", 1),
        (5_201_006, 1_492_000, "backstep", 1),
    ] {
        let mut look = fixture_look();
        look.equips.retain(|(slot, _)| *slot != -11);
        look.weapon_id = weapon;
        look.equips.push((-11, weapon));
        assert_eq!(
            character_skill_visual_stance(&skills, &look, id, 1),
            pirate_action_visual_stance(action)
        );
        let authored = body_action_hit_delays_ms(&characters, action).unwrap();
        assert!(!authored.is_empty(), "{action} has no authored hit frame");
        let delays = attack_hit_delays(&characters, &skills, &look, id, 1, 0, 6, Some(1.0), hits);
        assert_eq!(delays[0], Duration::from_millis(u64::from(authored[0])));
        if hits == 2 {
            assert!(delays[1] >= delays[0] + Duration::from_millis(90));
        }
    }
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks second-job booster weapon restrictions"]
fn pirate_boosters_reject_the_wrong_weapon() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    let buffs = CharacterBuffs::default();
    for (id, job, required_weapon, valid, invalid) in [
        (5_101_006, 510, 148, 1_482_000, 1_492_000),
        (5_201_003, 520, 149, 1_492_000, 1_482_000),
    ] {
        let node = archive
            .root()
            .resolve(&format!("{:03}.img/skill/{id:07}", id / 10_000))
            .unwrap()
            .unwrap();
        let mut skill = preview_skill_entry();
        skill.id = id;
        skill.level = 1;
        skill.required_weapon =
            super::super::client_cash_skills::skill_weapon_requirement(id, &node);
        assert_eq!(skill.required_weapon, Some(required_weapon));
        let mut character = openstory_protocol::CharacterInfo::default();
        character.stats.job = job;
        character.stats.hp = 100;
        character.stats.mp = 100;
        character.look.weapon_id = invalid;
        assert_eq!(
            skill_use_block_reason(&skill, &character, None, &buffs, Instant::now()),
            Some("You cannot use that skill with your current weapon.")
        );
        character.look.weapon_id = valid;
        assert_eq!(
            skill_use_block_reason(&skill, &character, None, &buffs, Instant::now()),
            None
        );
    }
}

#[test]
fn second_job_pirate_movement_follows_facing_and_charge() {
    let range = Some([-160, 0, -50, 0]);
    assert_eq!(pirate_attack_displacement(5_101_002, None, 0), -60.0);
    assert_eq!(pirate_attack_displacement(5_201_006, None, 0), -80.0);
    assert_eq!(pirate_attack_displacement(5_101_004, range, 0), 60.0);
    assert_eq!(pirate_attack_displacement(5_101_004, range, 1_000), 160.0);
    assert_eq!(pirate_attack_displacement(5_101_004, range, 10_000), 160.0);
    assert_eq!(pirate_attack_displacement(5_001_001, range, 1_000), 0.0);
}

#[test]
fn wings_limits_falling_only_while_active_and_airborne() {
    let now = Instant::now();
    let mut body = PhysicsBody::new(0.0, 0.0);
    body.on_ground = false;
    body.vertical_speed = 5.0;
    let mut glide = Some((now + Duration::from_secs(5), wings_fall_speed(100)));
    prepare_wings_glide(&mut body, &mut glide, now);
    assert!((body.vertical_speed + 0.14 - 0.8).abs() < 0.00001);
    body.vertical_speed = -2.0;
    prepare_wings_glide(&mut body, &mut glide, now);
    assert_eq!(body.vertical_speed, -2.0);
    body.vertical_speed = 5.0;
    prepare_wings_glide(&mut body, &mut glide, now + Duration::from_secs(5));
    assert_eq!(body.vertical_speed, 5.0);
    assert!(glide.is_none());
    glide = Some((now + Duration::from_secs(5), 0.8));
    body.on_ground = true;
    prepare_wings_glide(&mut body, &mut glide, now);
    assert!(glide.is_none());
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews/oak-barrel.png"]
fn oak_barrel_morph_uses_authored_motion_frames() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&dir).join("Morph.nx")).unwrap();
    let mut canvas = vec![32_u8; 768 * 240 * 4];
    for pixel in canvas.chunks_exact_mut(4) {
        pixel[3] = 255;
    }
    for (index, action) in ["stand", "walk", "prone"].into_iter().enumerate() {
        let node = archive
            .root()
            .resolve(&format!("1002.img/{action}/0"))
            .unwrap()
            .unwrap();
        let mut sprites = Vec::new();
        append_map_art_sprite(
            &mut sprites,
            &node,
            &format!("oak:{action}"),
            128.0 + index as f32 * 240.0,
            180.0,
            255,
            false,
            &mut MapArtCache::default(),
        )
        .unwrap();
        assert!(!sprites.is_empty(), "missing {action} morph");
        for sprite in &sprites {
            composite_sprite(&mut canvas, 768, 240, sprite);
        }
    }
    let output =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews/oak-barrel.png");
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    write_png(&output, 768, 240, &canvas).unwrap();
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks third-job Pirate action timing"]
fn third_job_pirate_attacks_use_authored_hit_frames() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let characters = NxArchive::open(Path::new(&dir).join("Character.nx")).unwrap();
    let skills = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    for (id, weapon, action) in [
        (5_111_002, 1_482_000, "eburster"),
        (5_111_004, 1_482_000, "edrain"),
        (5_111_006, 1_482_000, "shockwave"),
        (5_211_004, 1_492_000, "fireburner"),
        (5_211_005, 1_492_000, "coolingeffect"),
        (5_211_006, 1_492_000, "homing"),
        (5_210_000, 1_492_000, "triplefire"),
    ] {
        let mut look = fixture_look();
        look.equips.retain(|(slot, _)| *slot != -11);
        look.weapon_id = weapon;
        look.equips.push((-11, weapon));
        assert_eq!(
            character_skill_visual_stance(&skills, &look, id, 1),
            pirate_action_visual_stance(action)
        );
        let authored = body_action_hit_delays_ms(&characters, action).unwrap();
        assert!(!authored.is_empty(), "{action} has no authored hit frame");
        let hits = if id == 5_210_000 { 3 } else { 1 };
        let delays = attack_hit_delays(&characters, &skills, &look, id, 1, 0, 6, Some(1.0), hits);
        assert_eq!(delays[0], Duration::from_millis(u64::from(authored[0])));
        if hits == 3 {
            assert!(delays[0] < delays[1] && delays[1] < delays[2]);
        }
    }
}

#[test]
fn shockwave_requires_a_live_transformation_buff() {
    let now = Instant::now();
    let key = character_buff_key(openstory_protocol::BuffMaskGroup::Second, 0x2);
    let mut buffs = CharacterBuffs::default();
    assert!(!shockwave_transformation_active(&buffs, now));
    buffs.apply(key, 1002, 5_101_007, 1_000, now);
    assert!(!shockwave_transformation_active(&buffs, now));
    buffs.apply(key, 1000, 5_111_005, 1_000, now);
    assert!(shockwave_transformation_active(&buffs, now));
    assert!(!shockwave_transformation_active(
        &buffs,
        now + Duration::from_secs(1)
    ));
    buffs.apply(key, 1001, 5_121_003, 1_000, now);
    assert!(shockwave_transformation_active(&buffs, now));
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews/pirate-transformation.png"]
fn pirate_transformation_has_authored_stand_and_attack_frames() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&dir).join("Morph.nx")).unwrap();
    let mut canvas = vec![32_u8; 768 * 320 * 4];
    for pixel in canvas.chunks_exact_mut(4) {
        pixel[3] = 255;
    }
    for (index, (morph, action)) in [(1000, "stand"), (1000, "shockwave"), (1100, "stand")]
        .into_iter()
        .enumerate()
    {
        let node = archive
            .root()
            .resolve(&format!("{morph}.img/{action}/0"))
            .unwrap()
            .unwrap();
        let mut sprites = Vec::new();
        append_map_art_sprite(
            &mut sprites,
            &node,
            &format!("morph:{morph}/{action}"),
            120.0 + index as f32 * 240.0,
            230.0,
            255,
            false,
            &mut MapArtCache::default(),
        )
        .unwrap();
        assert!(!sprites.is_empty());
        for sprite in &sprites {
            composite_sprite(&mut canvas, 768, 320, sprite);
        }
    }
    let output = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/ui-previews/pirate-transformation.png");
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    write_png(&output, 768, 320, &canvas).unwrap();
}

#[test]
fn elemental_pirate_attacks_require_the_correct_first_eligible_capsule() {
    let mut character = openstory_protocol::CharacterInfo::default();
    character.stats.job = 521;
    character.stats.level = 70;
    character.stats.hp = 100;
    character.stats.mp = 100;
    character.look.weapon_id = 1_492_000;
    let mut skill = preview_skill_entry();
    skill.id = 5_211_004;
    skill.level = 1;
    skill.attack = true;
    skill.required_weapon = Some(149);
    skill.item_requirement = Some((2_331_000, 1));
    skill.bullet_cost = 1;
    let bullet = |id, slot| openstory_protocol::InventoryItem {
        inventory_type: openstory_protocol::InventoryType::Use,
        item_id: id,
        slot,
        count: 5,
        ..Default::default()
    };
    let mut inventory = openstory_protocol::InventorySnapshot {
        items: vec![bullet(2_331_000, 2)],
        ..Default::default()
    };
    let buffs = CharacterBuffs::default();
    assert_eq!(
        skill_use_block_reason(&skill, &character, Some(&inventory), &buffs, Instant::now()),
        None
    );
    inventory.items.push(bullet(2_330_000, 1));
    assert!(
        skill_use_block_reason(&skill, &character, Some(&inventory), &buffs, Instant::now())
            .is_some()
    );
    inventory.items[1].slot = 3;
    assert_eq!(
        skill_use_block_reason(&skill, &character, Some(&inventory), &buffs, Instant::now()),
        None
    );
    character.stats.level = 69;
    assert!(
        skill_use_block_reason(&skill, &character, Some(&inventory), &buffs, Instant::now())
            .is_some()
    );
}

#[test]
fn burst_fire_replaces_only_a_learned_outlaws_gun_double_shot() {
    let skills = HashMap::from([(
        5_210_000,
        openstory_protocol::SkillEntry {
            id: 5_210_000,
            level: 1,
            ..Default::default()
        },
    )]);
    assert!(burst_fire_replaces_double_shot(
        5_001_003,
        521,
        Some(1_492_000),
        &skills
    ));
    assert!(!burst_fire_replaces_double_shot(
        5_001_003,
        520,
        Some(1_492_000),
        &skills
    ));
    assert!(!burst_fire_replaces_double_shot(
        5_001_003,
        521,
        Some(1_482_000),
        &skills
    ));
    assert!(!burst_fire_replaces_double_shot(
        5_001_003,
        521,
        Some(1_492_000),
        &HashMap::new()
    ));
    assert!(!burst_fire_replaces_double_shot(
        5_201_001,
        521,
        Some(1_492_000),
        &skills
    ));
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews/homing-beacon.png"]
fn homing_beacon_mark_uses_authored_frames() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    let node = archive
        .root()
        .resolve("521.img/skill/5211006/mob")
        .unwrap()
        .unwrap();
    let mut sprites = Vec::new();
    let frames = append_animation_frames_from_node_at(
        &mut sprites,
        &node,
        "homing-preview",
        512.0,
        GAMEPLAY_CAMERA_CENTER_Y,
        &mut MapArtCache::default(),
    )
    .unwrap();
    assert!(!frames.is_empty());
    let output =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews/homing-beacon.png");
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    write_png(&output, 1024, 768, &compose_scene(&sprites, 1024, 768)).unwrap();
}

#[test]
fn homing_beacon_prioritizes_only_targets_in_the_attack_area() {
    let mut scene = scene_with_mob();
    let mut marked = scene_with_mob().mobs.remove(&1).unwrap();
    marked.x = 150.0;
    marked.body.x = 150.0;
    scene.mobs.insert(42, marked);
    scene.facing_right = true;
    let mut targets = scene.nearest_attack_targets(15, [-400, 0, -150, 100], 1.0, 0, None);
    assert_eq!(targets.len(), 2);
    prioritize_homing_target(&mut targets, 42, 1);
    assert_eq!(targets[0].0, 42);
    scene.mobs.get_mut(&42).unwrap().x = 900.0;
    let mut targets = scene.nearest_attack_targets(15, [-400, 0, -150, 100], 1.0, 0, None);
    prioritize_homing_target(&mut targets, 42, 1);
    assert_eq!(targets[0].0, 1);
}

#[test]
fn cosmic_full_energy_packet_activates_marauder_gauge() {
    let mut packet = Vec::new();
    packet.extend_from_slice(&openstory_protocol::OPCODE_GIVE_BUFF.to_le_bytes());
    packet.extend_from_slice(&0x0004_0000_0000_0000_u64.to_le_bytes());
    packet.extend_from_slice(&0_u64.to_le_bytes());
    packet.extend_from_slice(&10_000_i16.to_le_bytes());
    packet.extend_from_slice(&10_000_i32.to_le_bytes());
    packet.extend_from_slice(&0_i32.to_le_bytes());
    let update = openstory_protocol::parse_character_buff_update(&packet).unwrap();
    let now = Instant::now();
    let mut buffs = CharacterBuffs::default();
    let entry = &update.entries[0];
    update_energy_charge(&mut buffs, entry.value, 511, now);
    assert!(energy_charge_active(&buffs, now));
    update_energy_charge(&mut buffs, 0, 511, now);
    assert!(!energy_charge_active(&buffs, now));
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews/gun-firing-alignment.png"]
fn gun_firing_alignment_preview() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let characters = NxArchive::open(Path::new(&dir).join("Character.nx")).unwrap();
    let skills = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    let mut look = fixture_look();
    look.equips.retain(|(slot, _)| *slot != -11);
    look.weapon_id = 1_492_000;
    look.equips.push((-11, look.weapon_id));
    let mut canvas = vec![32_u8; 768 * 1050 * 4];
    for pixel in canvas.chunks_exact_mut(4) {
        pixel[3] = 255;
    }
    for (row, (id, action)) in [
        (5_001_003, "doublefire"),
        (5_210_000, "triplefire"),
        (5_221_004, "rapidfire"),
        (5_201_004, "fake"),
        (5_211_004, "fireburner"),
        (5_211_005, "coolingeffect"),
        (5_001_003, "doublefire"),
    ]
    .into_iter()
    .enumerate()
    {
        let mut art = Vec::new();
        let frames = append_character_animations(
            &mut art,
            &characters,
            &look,
            100.0,
            130.0 + row as f32 * 150.0,
            &mut MapArtCache::default(),
        )
        .unwrap();
        let stance = pirate_action_visual_stance(action).unwrap();
        let selected: Vec<_> = frames
            .iter()
            .filter(|f| f.motion == AvatarMotion::Attack(stance))
            .take(4)
            .collect();
        let muzzle = selected.iter().find_map(|frame| frame.gun_muzzle).unwrap();
        let mut effects = Vec::new();
        let animations = append_skill_use_effects(
            &mut effects,
            &skills,
            id,
            1,
            100,
            false,
            &mut MapArtCache::default(),
        )
        .unwrap();
        for (column, frame) in selected.into_iter().enumerate() {
            for sprite in &art[frame.sprites.clone()] {
                let mut copy = DecodedSprite {
                    texture_key: sprite.texture_key.clone(),
                    rect: sprite.rect,
                    depth_order: sprite.depth_order,
                    texture_width: sprite.texture_width,
                    texture_height: sprite.texture_height,
                    pixels: sprite.pixels.clone(),
                };
                copy.rect.x += column as f32 * 170.0;
                if row == 6 {
                    transform_action_sprites(
                        std::slice::from_mut(&mut copy),
                        (100.0 + column as f32 * 170.0, 130.0 + row as f32 * 150.0),
                        true,
                        0,
                    );
                }
                composite_sprite(&mut canvas, 768, 1050, &copy);
            }
            for animation in &animations {
                if let Some(effect) = animation
                    .frames
                    .get(column.min(animation.frames.len().saturating_sub(1)))
                {
                    for sprite in &effects[effect.sprites.clone()] {
                        let mut copy = DecodedSprite {
                            texture_key: sprite.texture_key.clone(),
                            rect: sprite.rect,
                            depth_order: sprite.depth_order,
                            texture_width: sprite.texture_width,
                            texture_height: sprite.texture_height,
                            pixels: sprite.pixels.clone(),
                        };
                        copy.rect.x += 100.0 + column as f32 * 170.0 - 512.0;
                        copy.rect.y += 130.0 + row as f32 * 150.0 - GAMEPLAY_CAMERA_CENTER_Y;
                        if firearm_effect_uses_muzzle(id) {
                            copy.rect.x += muzzle.0;
                            copy.rect.y += muzzle.1;
                        }
                        if row == 6 {
                            transform_action_sprites(
                                std::slice::from_mut(&mut copy),
                                (100.0 + column as f32 * 170.0, 130.0 + row as f32 * 150.0),
                                true,
                                0,
                            );
                        }
                        composite_sprite(&mut canvas, 768, 1050, &copy);
                    }
                }
            }
        }
    }
    let output = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/ui-previews/gun-firing-alignment.png");
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    write_png(&output, 768, 1050, &canvas).unwrap();
}

#[test]
fn gun_firing_effects_follow_the_selected_weapon_frame() {
    let stance = 77;
    let frames = vec![AvatarFrameRuntime {
        motion: AvatarMotion::Attack(stance),
        delay: Duration::from_millis(100),
        face_offset: (0.0, 0.0),
        gun_muzzle: Some((-38.0, -29.0)),
        sprites: Vec::new(),
    }];
    let rect = SpriteRect {
        x: 512.0,
        y: 300.0,
        width: 10.0,
        height: 10.0,
        blend_mode: BlendMode::Alpha,
    };
    let effect = CharacterSkillEffectAnimation {
        z: 0,
        flip_with_facing: true,
        frames: vec![ProjectileFrameRuntime {
            delay: Duration::from_millis(90),
            sprites: vec![(0, rect)],
        }],
    };
    let mut shifted = vec![effect.clone()];
    align_firearm_use_effect(5_001_003, &frames, stance, &mut shifted);
    assert_eq!(shifted[0].frames[0].sprites[0].1.x, 474.0);
    assert_eq!(shifted[0].frames[0].sprites[0].1.y, 271.0);
    let mut background = vec![effect];
    align_firearm_use_effect(5_221_004, &frames, stance, &mut background);
    assert_eq!(background[0].frames[0].sprites[0].1.x, 512.0);
    assert_eq!(background[0].frames[0].sprites[0].1.y, 300.0);
}

#[test]
fn blank_shot_flag_tracks_each_weapon_pose_without_a_bullet() {
    assert!(!attack_shows_projectile(5_201_004));
    assert!(attack_shows_projectile(5_001_003));
    let stance = pirate_action_visual_stance("fake").unwrap();
    let poses = [(-30.0, -25.0), (-10.0, -40.0)]
        .into_iter()
        .map(|gun_muzzle| AvatarFrameRuntime {
            motion: AvatarMotion::Attack(stance),
            delay: Duration::from_millis(90),
            face_offset: (0.0, 0.0),
            gun_muzzle: Some(gun_muzzle),
            sprites: Vec::new(),
        })
        .collect::<Vec<_>>();
    let rect = SpriteRect {
        x: 512.0,
        y: 300.0,
        width: 5.0,
        height: 5.0,
        blend_mode: BlendMode::Alpha,
    };
    let frames = (0..2)
        .map(|_| ProjectileFrameRuntime {
            delay: Duration::from_millis(90),
            sprites: vec![(0, rect)],
        })
        .collect();
    let mut effects = vec![CharacterSkillEffectAnimation {
        z: 0,
        flip_with_facing: true,
        frames,
    }];
    align_firearm_use_effect(5_201_004, &poses, stance, &mut effects);
    assert_eq!(
        (
            effects[0].frames[0].sprites[0].1.x,
            effects[0].frames[0].sprites[0].1.y
        ),
        (482.0, 275.0)
    );
    assert_eq!(
        (
            effects[0].frames[1].sprites[0].1.x,
            effects[0].frames[1].sprites[0].1.y
        ),
        (502.0, 260.0)
    );
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews/blank-shot.png"]
fn blank_shot_flag_preview_follows_the_gun_in_both_directions() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let characters = NxArchive::open(Path::new(&dir).join("Character.nx")).unwrap();
    let skills = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    let mut look = fixture_look();
    look.equips.retain(|(slot, _)| *slot != -11);
    look.weapon_id = 1_492_000;
    look.equips.push((-11, look.weapon_id));
    let mut avatar_art = Vec::new();
    let avatars = append_character_animations(
        &mut avatar_art,
        &characters,
        &look,
        100.0,
        140.0,
        &mut MapArtCache::default(),
    )
    .unwrap();
    let stance = pirate_action_visual_stance("fake").unwrap();
    let poses = avatars
        .iter()
        .filter(|frame| frame.motion == AvatarMotion::Attack(stance))
        .collect::<Vec<_>>();
    let runtime_poses = poses
        .iter()
        .map(|frame| AvatarFrameRuntime {
            motion: frame.motion,
            delay: Duration::from_millis(u64::from(frame.delay_ms)),
            face_offset: frame.face_offset,
            gun_muzzle: frame.gun_muzzle,
            sprites: Vec::new(),
        })
        .collect::<Vec<_>>();
    let mut effect_art = Vec::new();
    let effects = append_skill_use_effects(
        &mut effect_art,
        &skills,
        5_201_004,
        1,
        100,
        false,
        &mut MapArtCache::default(),
    )
    .unwrap();
    let mut runtime_effects = effects
        .iter()
        .map(|animation| CharacterSkillEffectAnimation {
            z: animation.z,
            flip_with_facing: true,
            frames: animation
                .frames
                .iter()
                .map(|frame| ProjectileFrameRuntime {
                    delay: Duration::from_millis(u64::from(frame.delay_ms)),
                    sprites: frame
                        .sprites
                        .clone()
                        .map(|index| (index, effect_art[index].rect))
                        .collect(),
                })
                .collect(),
        })
        .collect::<Vec<_>>();
    align_firearm_use_effect(5_201_004, &runtime_poses, stance, &mut runtime_effects);
    let frames = &runtime_effects[0].frames;
    let mut canvas = vec![32_u8; 1200 * 320 * 4];
    for pixel in canvas.chunks_exact_mut(4) {
        pixel[3] = 255;
    }
    let mut elapsed = Duration::ZERO;
    for (column, effect) in frames.iter().take(10).enumerate() {
        let mut remaining = elapsed;
        let pose = poses
            .iter()
            .find(|pose| {
                let delay = Duration::from_millis(u64::from(pose.delay_ms));
                if remaining < delay {
                    true
                } else {
                    remaining = remaining.saturating_sub(delay);
                    false
                }
            })
            .copied()
            .unwrap_or(*poses.last().unwrap());
        for row in 0..2 {
            let pivot = (100.0 + column as f32 * 110.0, 140.0 + row as f32 * 160.0);
            for sprite in &avatar_art[pose.sprites.clone()] {
                let mut copy = DecodedSprite {
                    texture_key: sprite.texture_key.clone(),
                    rect: sprite.rect,
                    depth_order: sprite.depth_order,
                    texture_width: sprite.texture_width,
                    texture_height: sprite.texture_height,
                    pixels: sprite.pixels.clone(),
                };
                copy.rect.x += column as f32 * 110.0;
                copy.rect.y += row as f32 * 160.0;
                if row == 1 {
                    transform_action_sprites(std::slice::from_mut(&mut copy), pivot, true, 0);
                }
                composite_sprite(&mut canvas, 1200, 320, &copy);
            }
            for (index, rect) in &effect.sprites {
                let source = &effect_art[*index];
                let mut copy = DecodedSprite {
                    texture_key: source.texture_key.clone(),
                    rect: *rect,
                    depth_order: source.depth_order,
                    texture_width: source.texture_width,
                    texture_height: source.texture_height,
                    pixels: source.pixels.clone(),
                };
                copy.rect.x += pivot.0 - 512.0;
                copy.rect.y += pivot.1 - GAMEPLAY_CAMERA_CENTER_Y;
                if row == 1 {
                    transform_action_sprites(std::slice::from_mut(&mut copy), pivot, true, 0);
                }
                composite_sprite(&mut canvas, 1200, 320, &copy);
            }
        }
        elapsed += effect.delay;
    }
    let output =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews/blank-shot.png");
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    write_png(&output, 1200, 320, &canvas).unwrap();
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; checks Blank Shot's targeting area"]
fn blank_shot_uses_its_authored_range_in_both_directions() {
    let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
    let level = archive
        .root()
        .resolve("520.img/skill/5201004/level/1")
        .unwrap()
        .unwrap();
    let (left, top) = vector_path(&level, "lt").unwrap();
    let (right, bottom) = vector_path(&level, "rb").unwrap();
    let range = [left as i16, right as i16, top as i16, bottom as i16];
    assert_eq!(range, [-250, -20, -80, 30]);
    let reach = stepped_target_reach(
        openstory_protocol::AttackType::Ranged,
        149,
        5_201_004,
        3,
        true,
        1.0,
        0,
    );
    assert_eq!(reach, None);
    let mut scene = scene_with_mob();
    for facing_right in [false, true] {
        scene.facing_right = facing_right;
        let sign = if facing_right { 1.0 } else { -1.0 };
        scene.mobs.get_mut(&1).unwrap().x = 220.0 * sign;
        assert_eq!(
            scene.nearest_attack_targets(3, range, 1.0, 0, reach).len(),
            1
        );
        scene.mobs.get_mut(&1).unwrap().x = 320.0 * sign;
        assert!(
            scene
                .nearest_attack_targets(3, range, 1.0, 0, reach)
                .is_empty()
        );
    }
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes poison animation preview"]
fn render_poison_status_preview() {
    let directory = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&directory).join("Skill.nx")).unwrap();
    let mut sprites = Vec::new();
    let mut cache = MapArtCache::default();
    for source in [2_121_003, 2_221_003, 5_111_004] {
        assert!(
            append_player_mob_status_impact(&mut sprites, &archive, source, &mut cache)
                .unwrap()
                .is_none()
        );
    }
    let (frames, pos, repeat) =
        append_player_mob_status_impact(&mut sprites, &archive, 2_101_005, &mut cache)
            .unwrap()
            .unwrap();
    assert_eq!(pos, 2);
    assert!(repeat && frames.len() > 1);
    let mut canvas = vec![32_u8; 1024 * 768 * 4];
    for pixel in canvas.chunks_exact_mut(4) {
        pixel[3] = 255;
    }
    for (column, frame) in frames.iter().enumerate() {
        for sprite in &sprites[frame.sprites.clone()] {
            let mut rect = sprite.rect;
            rect.x += column as f32 * 180.0 - 360.0;
            rect.y -= 150.0;
            composite_sprite(
                &mut canvas,
                1024,
                768,
                &DecodedSprite {
                    texture_key: sprite.texture_key.clone(),
                    rect,
                    depth_order: sprite.depth_order,
                    texture_width: sprite.texture_width,
                    texture_height: sprite.texture_height,
                    pixels: sprite.pixels.clone(),
                },
            );
        }
    }
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews/poison-status.png");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    write_png(&path, 1024, 768, &canvas).unwrap();
}
