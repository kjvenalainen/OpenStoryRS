use super::*;

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews altar screenshot"]
fn render_snowfield_altar_preview() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let maps = NxArchive::open(Path::new(&data_dir).join("Map.nx")).unwrap();
    let reactors = NxArchive::open(Path::new(&data_dir).join("Reactor.nx")).unwrap();
    let font = load_system_font().unwrap();
    let mut assets = load_map_scene(&maps, None, 211_010_000, 0, None, &font, 1024.0).unwrap();
    let mut draws = assets
        .sprites
        .iter()
        .enumerate()
        .map(|(i, sprite)| (i, sprite.rect))
        .collect::<Vec<_>>();
    let mut scene = MapSceneRuntime::new(assets.map_scene.take().unwrap(), &mut draws);
    let spawn = openstory_protocol::MapReactorSpawn {
        object_id: 1,
        reactor_id: 2_119_004,
        state: 0,
        x: 1406,
        y: -519,
    };
    let mut reactor_sprites = Vec::new();
    let art = append_reactor_animations(
        &mut reactor_sprites,
        &reactors,
        spawn.reactor_id,
        &mut MapArtCache::default(),
    )
    .unwrap();
    let reactor_draws = reactor_sprites
        .iter()
        .enumerate()
        .map(|(i, sprite)| (i, sprite.rect))
        .collect::<Vec<_>>();
    let reactor =
        MapReactorRuntime::new(spawn, scene.footholds.as_deref(), art, &reactor_draws).unwrap();
    let target = scene
        .camera_bounds
        .unwrap()
        .offset_for(reactor.x, reactor.y, 1024.0);
    let dx = target.0 - scene.camera_offset.0;
    let dy = target.1 - scene.camera_offset.1;
    scene.advance_background_positions(dx, dy, 0, &mut draws);
    for &index in &scene.world_draw_indices {
        draws[index].1.x += dx;
        draws[index].1.y += dy;
    }
    let camera_anchor = (
        f64::from(512.0 - target.0),
        f64::from(GAMEPLAY_CAMERA_CENTER_Y - target.1),
    );
    let (index, rect) = reactor.draw_sprites(camera_anchor).next().unwrap();
    let original = reactor_draws[index].1;
    assert_eq!(
        rect.y - target.1,
        reactor.y as f32 + original.y - GAMEPLAY_CAMERA_CENTER_Y
    );
    let insert_at = scene.layer_insert_indices[usize::from(reactor.foothold_layer)];
    let sprites = map_preview_sprites(assets.sprites, draws, &scene);
    let insert_at = sprites.partition_point(|(index, _)| *index < insert_at);
    let mut sprites = sprites
        .into_iter()
        .map(|(_, sprite)| sprite)
        .collect::<Vec<_>>();
    let mut sprite = reactor_sprites.remove(index);
    sprite.rect = rect;
    sprites.insert(insert_at, sprite);
    write_map_preview(&sprites, 1024, "snowfield-altar.png");
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews narrow map screenshot"]
fn render_sharp_cliff_ii_centering_preview() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&data_dir).join("Map.nx")).unwrap();
    let font = load_system_font().unwrap();
    let assets = load_map_scene(&archive, None, 211_040_400, 0, None, &font, 1024.0).unwrap();
    let scene = assets.map_scene.as_ref().unwrap();
    let bounds = scene.camera_bounds.unwrap();
    assert!(bounds.right - bounds.left < 1024.0);
    assert_eq!(
        bounds.left + scene.camera_offset.0,
        1024.0 - bounds.right - scene.camera_offset.0
    );
    write_map_preview(&assets.sprites, 1024, "sharp-cliff-ii-centered.png");
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR"]
fn orbis_ground_teleport_ignores_walls_on_other_layers() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let maps = NxArchive::open(Path::new(&data_dir).join("Map.nx")).unwrap();
    let map = maps
        .root()
        .resolve("Map/Map2/200000000.img")
        .unwrap()
        .unwrap();
    let tree = load_map_footholds(&map).unwrap().unwrap();
    assert_eq!(
        tree.horizontal_teleport_target(135, 142, 1, 130),
        Some((265, 143.0))
    );
    assert_eq!(
        tree.horizontal_teleport_target(225, 142, -1, 130),
        Some((95, 143.0))
    );
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews forest background screenshot"]
fn render_forest_background_preview() {
    render_moving_background_preview(101_000_100, 1024, "forest-background-101000100.png");
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews Perion edge screenshots"]
fn render_perion_background_edges() {
    render_map_background_edges(102_000_000, "perion");
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews background edge screenshots"]
fn render_background_audit_edges() {
    for (id, name) in [
        (801_000_000, "showa"),
        (211_041_100, "snowy"),
        (980_031_000, "toy-dungeon"),
    ] {
        render_map_background_edges(id, name);
    }
}

fn render_map_background_edges(map_id: i32, name: &str) {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&data_dir).join("Map.nx")).unwrap();
    let font = load_system_font().unwrap();
    for (edge, right) in [("left", false), ("right", true)] {
        let mut assets = load_map_scene(&archive, None, map_id, 0, None, &font, 1024.0).unwrap();
        let mut draws = assets
            .sprites
            .iter()
            .enumerate()
            .map(|(i, sprite)| (i, sprite.rect))
            .collect::<Vec<_>>();
        let mut scene = MapSceneRuntime::new(assets.map_scene.take().unwrap(), &mut draws);
        let bounds = scene.camera_bounds.unwrap();
        let target_x = if right { bounds.right } else { bounds.left };
        let target = bounds.offset_for(f64::from(target_x), scene.player.y, 1024.0);
        let dx = target.0 - scene.camera_offset.0;
        let dy = target.1 - scene.camera_offset.1;
        scene.advance_background_positions(dx, dy, 0, &mut draws);
        for &index in &scene.world_draw_indices {
            draws[index].1.x += dx;
            draws[index].1.y += dy;
        }
        let paths: &[&str] = match map_id {
            102_000_000 => &["Back/dryRock.img/back/1:"],
            801_000_000 => &["Back/shouwa_jp.img/back/0:", "Back/shouwa_jp.img/back/1:"],
            211_041_100 => &[
                "Back/snowyLightrock2.img/back/28:",
                "Back/snowyLightrock2.img/back/33:",
            ],
            980_031_000 => &[
                "Back/toyCastleDungeon.img/back/0:",
                "Back/toyCastleDungeon.img/back/1:",
            ],
            _ => &[],
        };
        for path in paths {
            let background = scene
                .map_backgrounds
                .iter()
                .find(|background| {
                    assets.sprites[background.sprites.start]
                        .texture_key
                        .starts_with(path)
                })
                .unwrap();
            let tiles = &draws[background.frames[0].sprites.clone()];
            assert!(tiles[0].1.x <= 0.0, "{path}");
            assert!(
                tiles.last().unwrap().1.x + tiles.last().unwrap().1.width >= 1024.0,
                "{path}"
            );
        }
        let sprites = map_preview_sprites(assets.sprites, draws, &scene)
            .into_iter()
            .map(|(_, sprite)| sprite)
            .collect::<Vec<_>>();
        write_map_preview(&sprites, 1024, &format!("{name}-background-{edge}.png"));
    }
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews widescreen background screenshot"]
fn render_orbis_background_preview() {
    render_moving_background_preview(200_000_000, 1365, "orbis-background-widescreen.png");
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews animated background screenshot"]
fn render_magatia_background_preview() {
    render_moving_background_preview(261_000_000, 1365, "magatia-background-widescreen.png");
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews elevator screenshots"]
fn render_helios_tower_elevator_preview() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&data_dir).join("Map.nx")).unwrap();
    let reactor_archive = NxArchive::open(Path::new(&data_dir).join("Reactor.nx")).unwrap();
    let authored_reactor = archive
        .root()
        .resolve("Map/Map2/222020100.img/reactor/0")
        .unwrap()
        .unwrap();
    let spawn = openstory_protocol::MapReactorSpawn {
        object_id: 1,
        reactor_id: string_property(&authored_reactor, "id")
            .unwrap()
            .parse()
            .unwrap(),
        state: 0,
        x: integer_property(&authored_reactor, "x")
            .unwrap()
            .try_into()
            .unwrap(),
        y: integer_property(&authored_reactor, "y")
            .unwrap()
            .try_into()
            .unwrap(),
    };
    let font = load_system_font().unwrap();
    let mut assets = load_map_scene(&archive, None, 222_020_100, 0, None, &font, 1024.0).unwrap();
    let mut draws = assets
        .sprites
        .iter()
        .enumerate()
        .map(|(index, sprite)| (index, sprite.rect))
        .collect::<Vec<_>>();
    let mut scene = MapSceneRuntime::new(assets.map_scene.take().unwrap(), &mut draws);

    let mut reactor_sprites = Vec::new();
    let reactor_art = append_reactor_animations(
        &mut reactor_sprites,
        &reactor_archive,
        spawn.reactor_id,
        &mut MapArtCache::default(),
    )
    .unwrap();
    let reactor_draws = reactor_sprites
        .iter()
        .enumerate()
        .map(|(index, sprite)| (index, sprite.rect))
        .collect::<Vec<_>>();
    let reactor = MapReactorRuntime::new(
        spawn,
        scene.footholds.as_deref(),
        reactor_art,
        &reactor_draws,
    )
    .unwrap();
    let layer_end = scene.layer_insert_indices[usize::from(reactor.foothold_layer)];
    scene.reactors.insert(spawn.object_id, reactor);

    let camera_anchor = (
        f64::from(512.0 - scene.camera_offset.0),
        f64::from(GAMEPLAY_CAMERA_CENTER_Y - scene.camera_offset.1),
    );
    let sprites = map_preview_sprites(assets.sprites, draws, &scene);
    let insert_at = sprites.partition_point(|(index, _)| *index < layer_end);
    let mut sprites: Vec<_> = sprites.into_iter().map(|(_, sprite)| sprite).collect();
    let mut previous_frame = None;
    for state in [0, 1, 0] {
        scene.set_reactor_state(spawn.object_id, state);
        let reactor = &scene.reactors[&spawn.object_id];
        assert_eq!(reactor.active_frames.is_some(), previous_frame.is_some());
        let (_, transition_rect) = reactor.draw_sprites(camera_anchor).next().unwrap();
        for _ in 0..4 {
            scene.advance_reactors(32);
        }
        let reactor = &scene.reactors[&spawn.object_id];
        assert!(reactor.active_frames.is_none());
        let (index, rect) = reactor.draw_sprites(camera_anchor).next().unwrap();
        assert_eq!(
            (
                rect.x - scene.camera_offset.0,
                rect.y - scene.camera_offset.1
            ),
            (-281.0, 201.0)
        );
        assert_eq!((transition_rect.x, transition_rect.y), (rect.x, rect.y));
        assert_ne!(previous_frame, Some(index));
        previous_frame = Some(index);
        let art = &reactor_sprites[index];
        sprites.insert(
            insert_at,
            DecodedSprite {
                texture_key: art.texture_key.clone(),
                rect,
                depth_order: art.depth_order,
                texture_width: art.texture_width,
                texture_height: art.texture_height,
                pixels: Arc::clone(&art.pixels),
            },
        );
        let filename = format!("helios-tower-elevator-state-{state}.png");
        write_map_preview(&sprites, 1024, &filename);
        sprites.remove(insert_at);
    }
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews subway screenshot"]
fn render_subway_background_preview() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&data_dir).join("Map.nx")).unwrap();
    let font = load_system_font().unwrap();
    for map_id in [600_010_003, 600_010_005] {
        let assets = load_map_scene(&archive, None, map_id, 0, None, &font, 1024.0).unwrap();
        let scene = assets.map_scene.unwrap();
        let fill = &scene.map_backgrounds[0];
        assert_eq!(
            assets.sprites[fill.sprites.start].pixels.as_ref(),
            &[0, 0, 0, 255]
        );
        assert!(!scene.world_draw_indices.contains(&fill.sprites.start));
    }
    render_moving_background_preview(600_010_003, 1024, "subway-background.png");
}

fn render_moving_background_preview(map_id: i32, width: u32, filename: &str) {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
    let archive = NxArchive::open(Path::new(&data_dir).join("Map.nx")).unwrap();
    let font = load_system_font().unwrap();
    let mut assets = load_map_scene(&archive, None, map_id, 0, None, &font, width as f32).unwrap();
    let mut draws = assets
        .sprites
        .iter()
        .enumerate()
        .map(|(index, sprite)| (index, sprite.rect))
        .collect::<Vec<_>>();
    let mut scene = MapSceneRuntime::new(assets.map_scene.take().unwrap(), &mut draws);
    for (dx, dy) in [(0.0, 0.0), (-0.5, 0.5), (913.75, -411.5), (-963.5, 448.25)] {
        scene.advance_map_art_animations(32);
        scene.advance_background_positions(dx, dy, 32, &mut draws);
        for &index in &scene.world_draw_indices {
            draws[index].1.x += dx;
            draws[index].1.y += dy;
        }
        for frame in scene.map_backgrounds.iter().flat_map(|layer| &layer.frames) {
            let tiles = &draws[frame.sprites.clone()];
            let first = tiles[0].1;
            let last = tiles[tiles.len() - 1].1;
            if frame.repeat_x == Some(first.width) {
                assert!(first.x <= 0.0 && last.x + last.width >= width as f32);
                for (left, right) in tiles.iter().zip(tiles.iter().skip(frame.rows)) {
                    assert_eq!(left.1.x + left.1.width, right.1.x);
                }
            }
            if frame.repeat_y == Some(first.height) {
                assert!(first.y <= 0.0 && last.y + last.height >= 768.0);
                for column in tiles.chunks_exact(frame.rows) {
                    for pair in column.windows(2) {
                        assert_eq!(pair[0].1.y + pair[0].1.height, pair[1].1.y);
                    }
                }
            }
        }
    }
    if map_id == 261_000_000 {
        let mut gradients = scene.map_backgrounds.iter().filter(|background| {
            assets.sprites[background.sprites.start]
                .texture_key
                .starts_with("Back/nightDesert.img/back/1:")
        });
        let gradient = gradients.next().unwrap();
        assert!(gradients.next().is_none());
        let cap = scene
            .map_backgrounds
            .iter()
            .find(|background| {
                assets.sprites[background.sprites.start]
                    .texture_key
                    .starts_with("Back/nightDesert.img/back/2:")
            })
            .unwrap();
        let cap = draws[cap.sprites.start].1;
        let gradient = draws[gradient.sprites.start].1;
        assert!(cap.y <= 0.0 && cap.y + cap.height >= gradient.y);
    }
    let sprites = map_preview_sprites(assets.sprites, draws, &scene)
        .into_iter()
        .map(|(_, sprite)| sprite)
        .collect::<Vec<_>>();
    write_map_preview(&sprites, width, filename);
}

pub(super) fn map_preview_sprites(
    sprites: Vec<DecodedSprite>,
    draws: Vec<(usize, SpriteRect)>,
    scene: &MapSceneRuntime,
) -> Vec<(usize, DecodedSprite)> {
    sprites
        .into_iter()
        .zip(draws)
        .filter_map(|(mut sprite, (index, rect))| {
            if scene.portal_frame_indices.contains(&index)
                || (scene.map_art_animation_draw_indices.contains(&index)
                    && !scene.active_map_art_draw_indices.contains(&index))
            {
                return None;
            }
            sprite.rect = rect;
            Some((index, sprite))
        })
        .collect()
}

fn write_map_preview(sprites: &[DecodedSprite], width: u32, filename: &str) {
    let image = compose_scene(sprites, width, 768);
    let output = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/ui-previews")
        .join(filename);
    fs::create_dir_all(output.parent().unwrap()).unwrap();
    write_png(&output, width, 768, &image).unwrap();
}

#[test]
fn scripted_portals_reach_the_server_and_exits_take_priority() {
    let portal = |portal_type, name: &str, target_map_id| MapPortalRuntime {
        portal_type,
        name: name.into(),
        target_name: String::new(),
        target_map_id,
        x: 0.0,
        y: 0.0,
        touched: false,
    };
    let portals = [portal(7, "script", 999_999_999), portal(2, "exit", 100)];
    assert_eq!(
        select_portal(&portals, 0.0, 0.0, true, &[]).unwrap().name,
        "exit"
    );
    assert_eq!(
        select_portal(&portals[..1], 0.0, 0.0, true, &[])
            .unwrap()
            .name,
        "script"
    );
    assert!(select_portal(&portals[..1], 0.0, 0.0, false, &[]).is_none());
    let touch = [portal(9, "touch", 999_999_999)];
    assert_eq!(
        select_portal(&touch, 0.0, 0.0, false, &[]).unwrap().name,
        "touch"
    );
    assert!(select_portal(&touch, 100.0, 0.0, true, &[]).is_none());
}

#[test]
fn regular_touch_portal_rows_fill_gaps_without_joining_separate_exits() {
    let portal = |index: usize, x: f64| MapPortalRuntime {
        portal_type: 3,
        name: format!("under{index:02}"),
        target_name: "st00".to_owned(),
        target_map_id: 200,
        x,
        y: 0.0,
        touched: false,
    };
    let row = [portal(0, -100.0), portal(1, 0.0), portal(2, 100.0)];
    assert!(select_portal(&row, 50.0, 0.0, false, &[]).is_some());
    assert!(select_portal(&row, 150.0, 0.0, false, &[]).is_some());
    assert!(select_portal(&row, 151.0, 0.0, false, &[]).is_none());
    assert!(select_portal(&row, 50.0, 26.0, false, &[]).is_none());

    let separate = [portal(0, -300.0), portal(1, 0.0), portal(2, 300.0)];
    assert!(select_portal(&separate, 100.0, 0.0, false, &[]).is_none());
}

#[test]
fn missing_ice_valley_portal_link_repairs_only_the_unlinked_arrival_marker() {
    let portal = || MapPortalAsset {
        portal_type: 1,
        name: "top00".to_owned(),
        target_name: String::new(),
        target_map_id: 999_999_999,
        x: -114.0,
        y: -2587.0,
    };
    let mut missing = [portal()];
    restore_known_missing_portal_links(211_040_200, &mut missing);
    assert_eq!(missing[0].portal_type, 10);
    assert_eq!(missing[0].target_name, "under00");
    assert_eq!(missing[0].target_map_id, 211_040_300);

    let mut other_map = [portal()];
    restore_known_missing_portal_links(211_040_300, &mut other_map);
    assert_eq!(other_map[0].target_map_id, 999_999_999);

    let mut already_linked = [MapPortalAsset {
        target_map_id: 123_456_789,
        ..portal()
    }];
    restore_known_missing_portal_links(211_040_200, &mut already_linked);
    assert_eq!(already_linked[0].target_map_id, 123_456_789);
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews portal screenshots"]
fn mushroom_town_portal_coordinates_and_warp() {
    check_portal(10_000, (1077.0, 480.0), 485.0, 20_000);
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews portal screenshots"]
fn second_map_portal_coordinates_and_warp() {
    check_portal(20_000, (630.0, 210.0), 215.0, 30_000);
}

fn check_portal(map_id: i32, anchor: (f64, f64), floor_y: f64, destination: i32) {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").expect("set OPENSTORY_DATA_DIR");
    let archive = |name: &str| NxArchive::open(Path::new(&data_dir).join(name)).unwrap();
    let maps = archive("Map.nx");
    let characters = archive("Character.nx");
    let ui = archive("UI.nx");
    let font = load_system_font().unwrap();
    let mut assets = load_map_scene(
        &maps,
        None,
        map_id,
        0,
        None,
        &font,
        LogicalSize::LEGACY_1024X768.width,
    )
    .unwrap();
    let data = assets.map_scene.take().unwrap();
    let mut draws = assets
        .sprites
        .iter()
        .enumerate()
        .map(|(i, s)| (i, s.rect))
        .collect::<Vec<_>>();
    let mut scene = MapSceneRuntime::new(data, &mut draws);
    let exit = scene.portals.iter().find(|p| p.name == "out00").unwrap();
    assert_eq!(
        (exit.x, exit.y, exit.target_map_id),
        (anchor.0, anchor.1, destination)
    );
    scene.player = PhysicsBody::new(exit.x, exit.y);
    for _ in 0..60 {
        PhysicsEngine.move_body(scene.footholds.as_deref().unwrap(), &mut scene.player);
    }
    assert_eq!(scene.player.y, floor_y);
    // Preview the outer glow where the old horizontal hitbox rejected Up.
    scene.player.x = anchor.0 + 35.0;
    let delta = scene.update_camera();
    for i in &scene.world_draw_indices {
        assets.sprites[*i].rect.x += delta.0;
        assets.sprites[*i].rect.y += delta.1;
    }
    let mut visible = scene
        .world_draw_indices
        .iter()
        .copied()
        .collect::<HashSet<_>>();
    for (i, rect) in &scene.regular_portal_frames[0].sprites {
        let sprite = &mut assets.sprites[*i];
        sprite.rect = *rect;
        sprite.rect.x += anchor.0 as f32 + scene.camera_offset.0 - 512.0;
        sprite.rect.y += anchor.1 as f32 + scene.camera_offset.1 - GAMEPLAY_CAMERA_CENTER_Y;
        visible.insert(*i);
    }
    let mut sprites = assets
        .sprites
        .into_iter()
        .enumerate()
        .filter_map(|(i, s)| visible.contains(&i).then_some(s))
        .collect::<Vec<_>>();
    append_character_preview(
        &mut sprites,
        &characters,
        &preview_character().look,
        scene.player.x as f32 + scene.camera_offset.0,
        scene.player.y as f32 + scene.camera_offset.1,
        1.0,
        true,
        &mut MapArtCache::default(),
    )
    .unwrap();
    if let Some(minimap) = scene.minimap.as_ref() {
        let map_name = format!("Map {map_id}");
        let panel = minimap::render(
            minimap,
            &ui,
            &minimap::UiAssets::load(&ui).unwrap(),
            LogicalSize::new(1024.0, 768.0),
            &map_name,
            &map_name,
            minimap::Presentation::Normal,
            None,
            &[minimap::Marker {
                kind: minimap::MarkerKind::Player,
                x: scene.player.x as f32,
                y: scene.player.y as f32,
                facing_left: false,
                name: None,
                npc_object_id: None,
                sprite: None,
            }],
            &minimap::NpcSearch::default(),
            Instant::now(),
            &font,
        )
        .unwrap();
        sprites.push(DecodedSprite {
            texture_key: "portal-test:minimap".into(),
            rect: SpriteRect {
                x: panel.x,
                y: panel.y,
                width: panel.width as f32,
                height: panel.height as f32,
                blend_mode: BlendMode::Alpha,
            },
            depth_order: 0,
            texture_width: panel.width,
            texture_height: panel.height,
            pixels: panel.pixels.into(),
        });
    }
    let output = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews");
    fs::create_dir_all(&output).unwrap();
    write_png(
        &output.join(format!("map-{map_id}-portal.png")),
        1024,
        768,
        &compose_scene(&sprites, 1024, 768),
    )
    .unwrap();
    // The animation extends across the platform above. Its visible glow must
    // not make that platform (or the floor below) an entry point.
    for y in [floor_y - 120.0, floor_y + 120.0] {
        scene.player.y = y;
        assert!(scene.advance_portals(true, true, 1).is_none());
    }
    scene.player.y = floor_y;
    assert!(scene.advance_portals(false, true, 1).is_none());
    assert!(scene.advance_portals(true, false, 1).is_none());
    let Some(PortalWarp::ChangeMap {
        map_id,
        portal_name,
    }) = scene.advance_portals(true, true, 1)
    else {
        panic!("Up at Mushroom Town's exit should request a map change");
    };
    assert_eq!(map_id, destination);
    assert_eq!(portal_name, "out00");
    assert_eq!(
        openstory_protocol::change_map_packet(false, -1, &portal_name, false).unwrap(),
        [
            38, 0, 0, 255, 255, 255, 255, 5, 0, b'o', b'u', b't', b'0', b'0', 0, 0, 0
        ]
    );
    assert!(scene.advance_portals(true, true, 1).is_none());
    // Inside either edge of the authored 87 px glow, outside the old 50 px box.
    for dx in [-35.0, 35.0] {
        scene.portal_cooldown = 0;
        scene.player.x = anchor.0 + dx;
        assert!(
            matches!(
                scene.advance_portals(true, true, 1),
                Some(PortalWarp::ChangeMap { .. })
            ),
            "visible portal edge dx={dx} should be usable"
        );
    }
    scene.portal_cooldown = 0;
    scene.player.x = anchor.0 + 60.0;
    assert!(scene.advance_portals(true, true, 1).is_none());
}

#[test]
fn visible_portal_glow_is_usable_without_crossing_platforms() {
    let mut portal = MapPortalRuntime {
        portal_type: 2,
        name: "out00".into(),
        target_name: "in00".into(),
        target_map_id: 30_000,
        x: 630.0,
        y: 210.0,
        touched: false,
    };
    let frames = [PortalFrameRuntime {
        delay: Duration::from_millis(100),
        sprites: vec![(
            0,
            SpriteRect {
                x: 512.0 - 43.0,
                y: GAMEPLAY_CAMERA_CENTER_Y - 173.0,
                width: 87.0,
                height: 182.0,
                blend_mode: BlendMode::Alpha,
            },
        )],
    }];
    assert!(!portal_bounds_contains(&portal, 665.0, 215.0));
    for dx in [-35.0, 0.0, 35.0] {
        assert!(portal_activation_contains(
            &portal,
            portal.x + dx,
            215.0,
            &frames
        ));
    }
    for (dx, y) in [(60.0, 215.0), (0.0, 95.0), (0.0, 335.0)] {
        assert!(!portal_activation_contains(
            &portal,
            portal.x + dx,
            y,
            &frames
        ));
    }
    // Missing animation and hidden portals retain the legacy bounds.
    assert!(portal_activation_contains(&portal, 630.0, 215.0, &[]));
    assert!(!portal_activation_contains(&portal, 665.0, 215.0, &[]));
    portal.portal_type = 10;
    assert!(!portal_activation_contains(&portal, 665.0, 215.0, &frames));
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR"]
fn orbis_boat_cabin_ladder_exits_are_touch_portals() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").expect("set OPENSTORY_DATA_DIR");
    let maps = NxArchive::open(Path::new(&data_dir).join("Map.nx")).unwrap();
    let font = load_system_font().unwrap();
    for (map_id, destination) in [(200_090_001, 200_090_000), (200_090_011, 200_090_010)] {
        for (name, ladder_x) in [("out00", -291), ("out01", 61)] {
            let mut assets = load_map_scene(
                &maps,
                None,
                map_id,
                0,
                None,
                &font,
                LogicalSize::LEGACY_1024X768.width,
            )
            .unwrap();
            let data = assets.map_scene.take().unwrap();
            let mut draws = assets
                .sprites
                .iter()
                .enumerate()
                .map(|(i, s)| (i, s.rect))
                .collect::<Vec<_>>();
            let mut scene = MapSceneRuntime::new(data, &mut draws);
            let portal = scene
                .portals
                .iter()
                .find(|portal| portal.name == name)
                .unwrap();
            let (x, y) = (f64::from(ladder_x), portal.y);
            assert!(scene.map_ladders.iter().any(|ladder| ladder.x == ladder_x
                && (f64::from(ladder.y1)..=f64::from(ladder.y2)).contains(&y)));
            scene.player.x = x;
            scene.player.y = y;
            assert!(scene.is_touch_portal_at_player());
            match scene.advance_portals(false, true, 1) {
                Some(PortalWarp::ChangeMap {
                    map_id,
                    portal_name,
                }) => {
                    assert_eq!((map_id, portal_name.as_str()), (destination, name));
                }
                _ => panic!("{map_id} ladder exit {name} did not request a map change"),
            }
        }
    }
}
