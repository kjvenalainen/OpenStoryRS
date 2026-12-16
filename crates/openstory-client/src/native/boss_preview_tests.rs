use super::combat_preview_tests::scene_with_mob;
use super::*;

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews boss portraits"]
fn render_boss_portrait_previews() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let ui = NxArchive::open(Path::new(&data_dir).join("UI.nx")).unwrap();
    let mobs = NxArchive::open(Path::new(&data_dir).join("Mob.nx")).unwrap();
    let font = load_system_font().unwrap();
    let output = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews");
    fs::create_dir_all(&output).unwrap();
    for (id, name) in [
        (6_090_001, "Snow Witch"),
        (8_800_000, "Zakum"),
        (8_220_013, "Centered origin"),
        (9_300_214, "Placeholder icon"),
    ] {
        let gauge =
            build_boss_hp_gauge_panel_with_colors(&ui, &mobs, &font, id, name, 1.0, 1, 0).unwrap();
        let blank =
            build_boss_hp_gauge_panel_with_colors(&ui, &mobs, &font, -1, name, 1.0, 1, 0).unwrap();
        assert!(
            (15..40).any(|y| (17..42).any(|x| {
                let index = (y * gauge.width as usize + x) * 4;
                gauge.pixels[index..index + 4] != blank.pixels[index..index + 4]
            })),
            "missing portrait for {name}"
        );
        for y in 0..gauge.height as usize {
            for x in 0..60 {
                if (17..42).contains(&x) && (15..40).contains(&y) {
                    continue;
                }
                let index = (y * gauge.width as usize + x) * 4;
                assert_eq!(
                    &gauge.pixels[index..index + 4],
                    &blank.pixels[index..index + 4],
                    "portrait for {name} spills outside its frame at {x},{y}"
                );
            }
        }
        write_png(
            &output.join(format!("boss-portrait-{id}.png")),
            gauge.width,
            gauge.height,
            &gauge.pixels,
        )
        .unwrap();
    }
}

fn spawn(object_id: i32, mob_id: i32) -> openstory_protocol::MapMobSpawn {
    openstory_protocol::MapMobSpawn {
        object_id,
        mob_id,
        control_mode: 0,
        x: 100,
        y: 0,
        stance: 4,
        foothold: 0,
        team: 0,
        is_new_spawn: false,
        spawn_effect: -1,
        parent_object_id: None,
        targetable: true,
        statuses: Vec::new(),
    }
}

fn fixture_mob(mob_id: i32) -> MapMobRuntime {
    let mut mob = scene_with_mob().mobs.remove(&1).unwrap();
    mob.mob_id = mob_id;
    for motion in [MobMotion::Regen, MobMotion::Die] {
        mob.animations.insert(
            motion,
            vec![MobFrameRuntime {
                delay: Duration::from_millis(100),
                head_offset: None,
                sprites: Vec::new(),
            }],
        );
    }
    mob
}

#[test]
fn zakum_body_stays_non_targetable_until_the_server_makes_it_real() {
    let mut scene = scene_with_mob();
    let mut body = fixture_mob(8_800_000);
    body.combat.untargetable = true;
    body.start_regen();
    scene.mobs.insert(1, body);
    for arm in 0..8 {
        scene.mobs.insert(10 + arm, fixture_mob(8_800_003 + arm));
    }
    scene.advance_mobs(20);
    assert!(!scene.mobs[&1].can_target());
    for arm in 0..8 {
        scene.kill_mob(10 + arm, 0);
    }
    // Local arm deaths must not invent the server's body activation.
    assert!(!scene.mobs[&1].can_target());
    assert!(scene.refresh_existing_mob(&spawn(1, 8_800_000)));
    assert!(scene.mobs[&1].can_target());
}

#[test]
fn linked_phase_waits_for_parent_death_then_plays_its_intro_once() {
    let mut scene = scene_with_mob();
    scene.mobs.insert(1, fixture_mob(8_800_000));
    let mut next = fixture_mob(8_800_001);
    next.combat.parent_object_id = Some(1);
    scene.mobs.insert(2, next);
    assert!(!scene.mobs[&2].can_target());
    scene.kill_mob(1, 1);
    scene.advance_mobs(12);
    assert!(scene.mobs.contains_key(&1));
    assert!(!scene.mobs[&2].can_target());
    scene.advance_mobs(1);
    assert!(!scene.mobs.contains_key(&1));
    scene.advance_mobs(1);
    assert_eq!(scene.mobs[&2].motion, MobMotion::Regen);
    assert!(!scene.mobs[&2].can_target());
    let mut claim = spawn(2, 8_800_001);
    claim.control_mode = 1;
    assert!(scene.refresh_existing_mob(&claim));
    assert_eq!(scene.mobs[&2].motion, MobMotion::Regen);
    scene.advance_mobs(20);
    assert_eq!(scene.mobs[&2].motion, MobMotion::Stand);
    assert!(scene.mobs[&2].can_target());
}

#[test]
fn reused_object_id_reloads_the_new_phase_instead_of_reusing_old_art_and_statuses() {
    let mut scene = scene_with_mob();
    scene.mobs.insert(1, fixture_mob(8_800_001));
    scene
        .mobs
        .get_mut(&1)
        .unwrap()
        .statuses
        .insert((openstory_protocol::MobStatusMaskGroup::Second, 0x40000));
    assert!(!scene.refresh_existing_mob(&spawn(1, 8_800_002)));
    assert!(!scene.mobs.contains_key(&1));
}

#[test]
fn boss_spawn_animation_blocks_hits_and_honors_noregen() {
    let mut mob = fixture_mob(8_810_000);
    mob.start_regen();
    assert_eq!(mob.motion, MobMotion::Regen);
    assert!(!mob.can_act());
    advance_mob_animation(&mut mob, Duration::from_millis(100));
    assert_eq!(mob.motion, MobMotion::Stand);
    assert!(mob.can_act());
    mob.traits.no_regen = true;
    mob.start_regen();
    assert_eq!(mob.motion, MobMotion::Stand);
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; audits every boss template and writes target/ui-previews/boss-audit.csv"]
fn audit_all_boss_assets() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let mobs = NxArchive::open(Path::new(&data_dir).join("Mob.nx")).unwrap();
    let skills = NxArchive::open(Path::new(&data_dir).join("Skill.nx")).unwrap();
    let mut report = String::from(
        "mob_id,art_source,frames,attack_count,skill_count,regen,deadly,linked,revives\n",
    );
    let mut total = 0;
    let mut errors = Vec::new();
    for node in mobs.root().children().unwrap() {
        let Some(info) = node.child("info").unwrap() else {
            continue;
        };
        if integer_property(&info, "boss").unwrap_or(0) == 0 {
            continue;
        }
        let name = node.name().unwrap();
        let Ok(id) = name.trim_end_matches(".img").parse::<i32>() else {
            continue;
        };
        total += 1;
        let result = (|| -> Result<String, String> {
            let (source, path, _) = resolve_mob_source(&mobs, id)?;
            let mut art = Vec::new();
            let mut cache = MapArtCache::default();
            let (frames, _, _, traits, actions) =
                append_mob_animations(&mut art, &mobs, id, &mut cache)?;
            if frames.is_empty() {
                return Err("no drawable animation".to_owned());
            }
            if !traits.boss
                || traits.level != integer_property(&info, "level").unwrap_or(1) as i32
                || traits.physical_attack != integer_property(&info, "PADamage").unwrap_or(0) as i32
                || traits.magic_attack != integer_property(&info, "MADamage").unwrap_or(0) as i32
            {
                return Err("linked art replaced the boss's own stats".to_owned());
            }
            let frame_count = frames.len();
            art.clear();
            let attacks = append_mob_attack_assets(&mut art, &mobs, id, &mut cache)?;
            let expected = (1..=9)
                .filter(|n| {
                    source
                        .resolve(&format!("attack{n}/info"))
                        .ok()
                        .flatten()
                        .is_some()
                })
                .count();
            if attacks.len() != expected {
                return Err(format!("loaded {} of {expected} attacks", attacks.len()));
            }
            if let Some(list) = info.child("skill").map_err(|e| e.to_string())? {
                for entry in numeric_children(&list)? {
                    let skill = integer_property(&entry, "skill").unwrap_or(0) as u8;
                    let level = integer_property(&entry, "level").unwrap_or(0) as u8;
                    if !actions.contains_key(&(skill, level)) {
                        return Err(format!("missing skill {skill}/{level}"));
                    }
                    if skills
                        .root()
                        .resolve(&format!("MobSkill.img/{skill}/level/{level}"))
                        .map_err(|e| e.to_string())?
                        .is_none()
                    {
                        return Err(format!("missing skill data {skill}/{level}"));
                    }
                }
            }
            let regen =
                source.child("regen").map_err(|e| e.to_string())?.is_some() && !traits.no_regen;
            let revives = info
                .child("revive")
                .map_err(|e| e.to_string())?
                .map(|n| n.children().map(|c| c.len()).unwrap_or(0))
                .unwrap_or(0);
            Ok(format!(
                "{id},{path},{frame_count},{},{},{regen},{},{},{revives}\n",
                attacks.len(),
                actions.len(),
                attacks.iter().any(|(_, attack, _)| attack.deadly),
                string_property(&info, "link").is_some()
            ))
        })();
        match result {
            Ok(row) => report.push_str(&row),
            Err(error) => errors.push(format!("{id}: {error}")),
        }
        if total % 50 == 0 {
            println!("Audited {total} boss templates");
        }
    }
    let output = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews");
    fs::create_dir_all(&output).unwrap();
    fs::write(output.join("boss-audit.csv"), report).unwrap();
    fs::write(output.join("boss-audit-errors.txt"), errors.join("\n")).unwrap();
    println!("Audited {total} boss templates; {} errors", errors.len());
    assert!(total >= 400);
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews boss encounter screenshots"]
fn render_boss_encounter_previews() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = |name| NxArchive::open(Path::new(&data_dir).join(name)).unwrap();
    let maps = archive("Map.nx");
    let mobs = archive("Mob.nx");
    let characters = archive("Character.nx");
    let effects = archive("Effect.nx");
    let ui = archive("UI.nx");
    let font = load_system_font().unwrap();
    let output = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews");
    fs::create_dir_all(&output).unwrap();
    for (name, map_id, id, motion, arms, fraction) in [
        (
            "zakum-spawn",
            280030000,
            8800000,
            MobMotion::Regen,
            true,
            1.0,
        ),
        (
            "zakum-arms",
            280030000,
            8800000,
            MobMotion::Stand,
            true,
            1.0,
        ),
        (
            "zakum-body-1",
            280030000,
            8800000,
            MobMotion::Stand,
            false,
            0.75,
        ),
        (
            "zakum-body-2",
            280030000,
            8800001,
            MobMotion::Stand,
            false,
            0.55,
        ),
        (
            "zakum-body-3",
            280030000,
            8800002,
            MobMotion::Stand,
            false,
            0.03,
        ),
        (
            "zakum-deadly-hit",
            280030000,
            8800000,
            MobMotion::Attack(1),
            false,
            0.75,
        ),
        (
            "papulatus-lightning",
            220080001,
            8500001,
            MobMotion::Attack(3),
            false,
            0.55,
        ),
        (
            "horntail-parts",
            240060200,
            8810002,
            MobMotion::Stand,
            false,
            0.55,
        ),
        (
            "pink-bean",
            270050100,
            8820001,
            MobMotion::Stand,
            false,
            0.55,
        ),
        ("pianus", 230040420, 8510000, MobMotion::Stand, false, 0.55),
    ] {
        let mut assets = load_map_scene(&maps, None, map_id, 0, None, &font, 1024.0).unwrap();
        let data = assets.map_scene.take().unwrap();
        let boss_x = if map_id == 280030000 {
            -10.0
        } else {
            data.spawn.0 + 220.0
        };
        let boss_y = data
            .footholds
            .as_ref()
            .and_then(|tree| {
                tree.find_below(
                    boss_x,
                    if map_id == 280030000 {
                        -204.0
                    } else {
                        data.spawn.1 - 1.0
                    },
                )
            })
            .map(|(_, y)| y)
            .unwrap_or(data.spawn.1);
        let camera = data
            .camera_bounds
            .map(|b| b.offset_for(boss_x, boss_y, 1024.0))
            .unwrap_or((
                512.0 - boss_x as f32,
                GAMEPLAY_CAMERA_CENTER_Y - boss_y as f32,
            ));
        let mut visible = vec![false; assets.sprites.len()];
        for &index in &data.world_draw_indices {
            visible[index] = true;
        }
        for background in &data.map_backgrounds {
            visible[background.sprites.clone()].fill(true);
        }
        for animation in &data.map_art_animations {
            for frame in animation.frames.iter().skip(1) {
                visible[frame.sprites.clone()].fill(false);
            }
        }
        let mut background: Vec<_> = assets
            .sprites
            .into_iter()
            .zip(visible)
            .filter_map(|(mut sprite, visible)| {
                if !visible {
                    return None;
                }
                sprite.rect.x += camera.0 - data.camera_offset.0;
                sprite.rect.y += camera.1 - data.camera_offset.1;
                Some(sprite)
            })
            .collect();
        let mut scene = scene_with_mob();
        scene.mobs.clear();
        scene.camera_offset = camera;
        scene.player.x = boss_x - 260.0;
        scene.player.y = boss_y;
        append_character_preview(
            &mut background,
            &characters,
            &preview_character().look,
            scene.player.x as f32 + camera.0,
            boss_y as f32 + camera.1,
            1.0,
            true,
            &mut MapArtCache::default(),
        )
        .unwrap();
        let ids: Vec<_> = if arms {
            std::iter::once(id).chain(8800003..=8800010).collect()
        } else if name == "horntail-parts" {
            (8810002..=8810009).collect()
        } else {
            vec![id]
        };
        let mut art = Vec::new();
        let mut cache = MapArtCache::default();
        for (index, mob_id) in ids.iter().copied().enumerate() {
            let (frames, no_flip, faces_right, traits, actions) =
                append_mob_animations(&mut art, &mobs, mob_id, &mut cache).unwrap();
            let attack_assets =
                append_mob_attack_assets(&mut art, &mobs, mob_id, &mut cache).unwrap();
            let draws: Vec<_> = art.iter().enumerate().map(|(i, s)| (i, s.rect)).collect();
            let mut mob = fixture_mob(mob_id);
            mob.x = boss_x;
            mob.y = boss_y;
            mob.body.x = boss_x;
            mob.body.y = boss_y;
            mob.no_flip = no_flip;
            mob.faces_right = faces_right;
            mob.traits = traits;
            mob.skill_actions = actions;
            mob.animations = mob_frames_runtime(frames, &draws);
            mob.motion = first_mob_motion(&mob.animations, motion).unwrap();
            mob.frame_index = if motion == MobMotion::Regen {
                4.min(mob.animations[&mob.motion].len() - 1)
            } else if matches!(motion, MobMotion::Attack(_)) {
                12.min(mob.animations[&mob.motion].len() - 1)
            } else {
                0
            };
            for (slot, mut attack, frames) in attack_assets {
                attack.hit_frames = projectile_frames_runtime(frames.hit, &draws);
                attack.effect_frames = projectile_frames_runtime(frames.effect, &draws);
                attack.ball_frames = projectile_frames_runtime(frames.ball, &draws);
                attack.warning_frames = projectile_frames_runtime(frames.warning, &draws);
                attack.extra_effects = frames
                    .extra
                    .into_iter()
                    .map(|extra| MobAttackExtraEffect {
                        frames: projectile_frames_runtime(extra.frames, &draws),
                        delay: extra.delay,
                        offset: extra.offset,
                    })
                    .collect();
                mob.combat.attacks.insert(slot, attack);
            }
            if name == "zakum-arms" && index == 0 {
                mob.combat.untargetable = true;
            }
            scene.mobs.insert(index as i32, mob);
        }
        if name == "zakum-deadly-hit" || name == "papulatus-lightning" {
            let index = if name == "zakum-deadly-hit" { 1 } else { 3 };
            scene.mobs.get_mut(&0).unwrap().schedule_attack(index);
            scene.prepare_mob_attack_visuals();
            if name == "zakum-deadly-hit" {
                let attack = scene.mobs[&0].combat.attacks[&index].clone();
                assert!(attack.deadly);
                scene.show_character_skill_effect(
                    None,
                    vec![CharacterSkillEffectAnimation {
                        z: 1,
                        flip_with_facing: false,
                        frames: attack.hit_frames,
                    }],
                    1.0,
                );
                scene.show_local_player_damage(openstory_core::boss::deadly_attack_damage(
                    30000, true,
                ));
            }
            for effect in &mut scene.character_effects {
                effect.remaining = Duration::ZERO;
                effect.frame_index = 2.min(effect.frames.len() - 1);
            }
        }
        let mut pixels = compose_scene(&background, CANVAS_WIDTH, CANVAS_HEIGHT);
        let mut paint = |index: usize, rect: SpriteRect, flip: bool, world: (f64, f64)| {
            let source = &art[index];
            let mut rect = rect;
            if flip {
                rect.x = 1024.0 - rect.x - rect.width;
            }
            rect.x += camera.0 + world.0 as f32 - 512.0;
            rect.y += camera.1 + world.1 as f32 - GAMEPLAY_CAMERA_CENTER_Y;
            let mut bytes = source.pixels.to_vec();
            if flip {
                let stride = source.texture_width as usize * 4;
                for row in bytes.chunks_exact_mut(stride) {
                    for x in 0..source.texture_width as usize / 2 {
                        for c in 0..4 {
                            row.swap(x * 4 + c, stride - 4 - x * 4 + c);
                        }
                    }
                }
            }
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
                    pixels: Arc::from(bytes),
                },
            );
        };
        let mut ids: Vec<_> = scene.mobs.keys().copied().collect();
        ids.sort();
        for key in ids {
            let mob = &scene.mobs[&key];
            for &(index, rect) in &mob.animations[&mob.motion][mob.frame_index].sprites {
                paint(
                    index,
                    rect,
                    !mob.no_flip && mob.server_flip != mob.faces_right,
                    (mob.x, mob.y),
                );
            }
            for effect in &mob.hit_effects {
                if effect.remaining.is_zero() {
                    for &(index, rect) in &effect.frames[effect.frame_index].sprites {
                        paint(
                            index,
                            rect,
                            effect.flip_x,
                            (
                                mob.x + f64::from(effect.anchor_x),
                                mob.y + f64::from(effect.anchor_y),
                            ),
                        );
                    }
                }
            }
        }
        for effect in &scene.character_effects {
            if !effect.remaining.is_zero() {
                continue;
            }
            for &(index, rect) in &effect.frames[effect.frame_index].sprites {
                paint(
                    index,
                    rect,
                    false,
                    effect
                        .point_position
                        .unwrap_or((scene.player.x, scene.player.y)),
                );
            }
        }
        drop(paint);
        let gauge = build_boss_hp_gauge_panel_with_colors(
            &ui,
            &mobs,
            &font,
            if name == "horntail-parts" {
                8810018
            } else {
                id
            },
            if name.starts_with("zakum") {
                "Zakum"
            } else if name.starts_with("papulatus") {
                "Papulatus"
            } else if name.starts_with("horntail") {
                "Horntail"
            } else if name == "pink-bean" {
                "Pink Bean"
            } else {
                "Pianus"
            },
            fraction,
            if id == 8800001 {
                2
            } else if id == 8800002 {
                3
            } else {
                1
            },
            3,
        )
        .unwrap();
        composite_bgra_pixels(
            &mut pixels,
            1024,
            768,
            &gauge.pixels,
            gauge.width as usize,
            gauge.height as usize,
            302,
            12,
        );
        if !scene.damage_numbers.is_empty() {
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
                for_each_damage_glyph(number, camera, &glyphs, |glyph, x, y, _| {
                    let source = &glyph_art[glyph.uv[0] as usize];
                    composite_sprite(
                        &mut pixels,
                        CANVAS_WIDTH,
                        CANVAS_HEIGHT,
                        &DecodedSprite {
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
                        },
                    );
                });
            }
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
        println!("Rendered {name}");
    }
}

#[test]
fn other_boss_phase_families_wait_for_their_server_linked_parent() {
    for (first, next) in [
        (8500000, 8500001),
        (8500001, 8500002),
        (8810002, 8810010),
        (8820000, 8820001),
    ] {
        let mut scene = scene_with_mob();
        scene.mobs.insert(1, fixture_mob(first));
        let mut child = fixture_mob(next);
        child.combat.parent_object_id = Some(1);
        scene.mobs.insert(2, child);
        scene.activate_linked_mobs();
        assert!(!scene.mobs[&2].can_target());
        scene.kill_mob(1, 0);
        scene.activate_linked_mobs();
        assert_eq!(scene.mobs[&2].motion, MobMotion::Regen);
        scene.advance_mobs(20);
        assert!(scene.mobs[&2].can_target());
    }
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR"]
fn boss_deadly_openers_and_supplemental_attack_effects_load_from_real_data() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let mobs = NxArchive::open(Path::new(&data_dir).join("Mob.nx")).unwrap();
    let mut art = Vec::new();
    let mut cache = MapArtCache::default();
    let attacks = append_mob_attack_assets(&mut art, &mobs, 8800000, &mut cache).unwrap();
    let (_, attack, _) = attacks.iter().find(|(index, _, _)| *index == 1).unwrap();
    assert!(attack.deadly && attack.do_first);
    assert_eq!(attack.delay, Duration::from_millis(2110));
    let attacks = append_mob_attack_assets(&mut art, &mobs, 8500001, &mut cache).unwrap();
    let (_, _, frames) = attacks.iter().find(|(index, _, _)| *index == 3).unwrap();
    assert!(!frames.extra.is_empty());
    assert!(frames.extra.iter().all(|effect| !effect.frames.is_empty()));
    for (id, magic, power) in [(9400609, false, 130), (9400610, true, 130)] {
        let attacks = append_mob_attack_assets(&mut art, &mobs, id, &mut cache).unwrap();
        let (_, attack, _) = attacks.iter().find(|(index, _, _)| *index == 1).unwrap();
        assert_eq!(attack.magic, magic);
        assert_eq!(attack.damage, Some(power));
    }
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR"]
fn papulatus_fake_bombs_explode_once_then_leave_the_scene() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let mobs = NxArchive::open(Path::new(&data_dir).join("Mob.nx")).unwrap();
    let mut art = Vec::new();
    let mut cache = MapArtCache::default();
    let (frames, _, _, traits, _) =
        append_mob_animations(&mut art, &mobs, 8500004, &mut cache).unwrap();
    let attacks = append_mob_attack_assets(&mut art, &mobs, 8500004, &mut cache).unwrap();
    let draws: Vec<_> = art.iter().enumerate().map(|(i, s)| (i, s.rect)).collect();
    let mut scene = scene_with_mob();
    let mob = scene.mobs.get_mut(&1).unwrap();
    mob.mob_id = 8500004;
    mob.x = 0.0;
    mob.y = 0.0;
    mob.body.x = 0.0;
    mob.combat.untargetable = true;
    mob.animations = mob_frames_runtime(frames, &draws);
    mob.traits = traits;
    mob.traits.accuracy = 1000;
    for (index, attack, _) in attacks {
        mob.combat.attacks.insert(index, attack);
    }
    assert!(!mob.can_target());
    scene.kill_mob(1, 3);
    assert!(scene.mobs[&1].dying);
    assert!(scene.mobs[&1].combat.self_destructing);
    assert!(
        scene
            .check_mob_touch(Duration::from_millis(899), false, false, 1, 0)
            .is_none()
    );
    scene.kill_mob(1, 3); // Duplicate death notifications must not restart the explosion.
    let hit = scene
        .check_mob_touch(Duration::from_millis(1), false, false, 1, 0)
        .unwrap();
    assert_eq!(hit.mob_id, 8500004);
    assert_eq!(hit.attack_index, Some(0));
    assert!((560..=700).contains(&hit.damage));
    scene.advance_mobs(1);
    assert!(!scene.mobs.contains_key(&1));
    assert!(
        scene
            .check_mob_touch(Duration::from_secs(1), false, false, 1, 0)
            .is_none()
    );
}
