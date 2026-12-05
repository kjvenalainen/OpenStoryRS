fn map_field_traction(map: &NxNode) -> Result<f64, String> {
    Ok(map
        .child("info")
        .map_err(|error| error.to_string())?
        .and_then(|info| number_property(&info, "fs"))
        .filter(|value| value.is_finite() && *value > 0.0)
        .map_or(1.0, f64::from))
}

fn restore_known_missing_portal_links(map_id: i32, portals: &mut [MapPortalAsset]) {
    // Ice Valley II ships a `top00` arrival marker but no outgoing link, while
    // Sharp Cliff I's matching `under00` portal points back to that marker.
    // Restore the reciprocal hidden exit without changing newer NX data that
    // already includes the destination.
    if map_id == 211_040_200
        && let Some(portal) = portals.iter_mut().find(|portal| {
            portal.name == "top00"
                && portal.portal_type == 1
                && portal.target_map_id == 999_999_999
        })
    {
        portal.portal_type = 10;
        portal.target_name = "under00".to_owned();
        portal.target_map_id = 211_040_300;
    }
}

fn load_map_scene(
    archive: &NxArchive,
    character_archive: Option<&NxArchive>,
    map_id: i32,
    portal_id: u8,
    character: Option<&openstory_protocol::CharacterInfo>,
    font: &fontdue::Font,
    view_width: f32,
) -> Result<LoginSceneAssets, String> {
    if map_id < 0 {
        return Err(format!("unsupported special map id {map_id}"));
    }
    let map_path = format!("Map/Map{}/{map_id:09}.img", map_id / 100_000_000);
    let map = archive
        .root()
        .resolve(&map_path)
        .map_err(|error| error.to_string())?
        .ok_or_else(|| format!("map node {map_path:?} was not found"))?;
    let field_traction = map_field_traction(&map)?;
    let underwater = map
        .child("info")
        .map_err(|error| error.to_string())?
        .and_then(|info| integer_property(&info, "swim"))
        .unwrap_or(0)
        != 0;
    let (_, map) = resolve_linked_map_node(archive, map_id)?;
    let minimap = match minimap::MiniMapData::load(archive, map_id) {
        Ok(minimap) => minimap,
        Err(error) => {
            eprintln!("OpenStoryRS: could not load minimap for map {map_id}: {error}");
            None
        }
    };
    let spawn = map_spawn_point(&map, portal_id)?;
    let footholds = load_map_footholds(&map)?;
    let spawn_y = footholds
        .as_ref()
        .map(|tree| tree.y_below(spawn.0 as i16, spawn.1 as i16))
        .map(f32::from)
        .unwrap_or(spawn.1);
    let camera_bounds = map_camera_bounds(&map, footholds.as_ref());
    let camera_offset = camera_bounds.map_or(
        (view_width * 0.5 - spawn.0, GAMEPLAY_CAMERA_CENTER_Y - spawn_y),
        |bounds| bounds.offset_for(f64::from(spawn.0), f64::from(spawn_y), view_width),
    );
    let camera_x = camera_offset.0;
    let camera_y = camera_offset.1;
    let seats = load_map_seats(&map)?;
    let ladders = load_map_ladders(&map)?;
    let hazards = load_static_map_hazards(archive, &map)?;
    let mut sprites = Vec::with_capacity(64);
    let mut cache = MapArtCache::default();
    let mut map_art_animations = Vec::new();
    let mut map_backgrounds = Vec::new();
    let mut portals = load_map_portals(&map)?;
    restore_known_missing_portal_links(map_id, &mut portals);

    if let Some(back) = map.child("back").map_err(|error| error.to_string())? {
        let entries = numeric_children(&back)?;
        // An empty first background set is the NX convention for a black
        // screen fill, used by the New Leaf City subway interior.
        if entries.first().is_some_and(|entry| {
            string_property(entry, "bS").is_none_or(|name| name.is_empty())
        }) {
            let index = sprites.len();
            sprites.push(DecodedSprite {
                texture_key: "solid:map-background-black".to_owned(),
                rect: SpriteRect {
                    x: 0.0,
                    y: 0.0,
                    width: view_width,
                    height: 768.0,
                    blend_mode: BlendMode::Alpha,
                },
                depth_order: 0,
                texture_width: 1,
                texture_height: 1,
                pixels: Arc::from([0_u8, 0, 0, 255]),
            });
            map_backgrounds.push(MapBackgroundAsset {
                sprites: index..index + 1,
                environment_name: None,
                frames: Vec::new(),
                horizontal_mobile: false,
                vertical_mobile: false,
                horizontal_speed: 0.0,
                vertical_speed: 0.0,
                horizontal_parallax: 0.0,
                vertical_parallax: 0.0,
            });
        }
        for entry in entries
            .iter()
            .filter(|entry| integer_property(entry, "front").unwrap_or(0) == 0)
        {
            // Magatia's fixed copy restarts the same sky gradient midway down
            // the moving copy. The moving gradient already fades into the base sky.
            if map_id == 261_000_000
                && string_property(entry, "bS").as_deref() == Some("nightDesert")
                && integer_property(entry, "no") == Some(1)
                && integer_property(entry, "y") == Some(-64)
                && integer_property(entry, "ry") == Some(0)
            {
                continue;
            }
            let first_sprite = sprites.len();
            let mut frames = append_map_background(
                &mut sprites,
                archive,
                entry,
                camera_x,
                camera_y,
                view_width,
                &mut cache,
                &mut map_art_animations,
            )?;
            align_map_background_to_viewport(
                map_id,
                entry,
                &mut sprites[first_sprite..],
                &mut frames,
            );
            if let Some(background) = map_background_asset(
                entry,
                first_sprite..sprites.len(),
                None,
                frames,
            ) {
                map_backgrounds.push(background);
            }
        }
    }
    let layer_insert_indices = append_map_layers(
        &mut sprites,
        archive,
        &map,
        camera_x,
        camera_y,
        &mut cache,
        &mut map_art_animations,
    )?;
    let regular_portal_frames = if portals.iter().any(|portal| portal.portal_type == 2) {
        append_portal_animation(
            &mut sprites,
            archive,
            "MapHelper.img/portal/game/pv",
            &mut cache,
        )?
    } else {
        Vec::new()
    };
    let hidden_portal_frames = if portals.iter().any(|portal| portal.portal_type == 10) {
        append_portal_animation(
            &mut sprites,
            archive,
            "MapHelper.img/portal/game/ph/default/portalContinue",
            &mut cache,
        )?
    } else {
        Vec::new()
    };
    let mut door_frames = append_portal_animation(
        &mut sprites,
        archive,
        "MapHelper.img/portal/game/portal",
        &mut cache,
    )?;
    // The supplied v83 Map.nx has no dedicated `portal` node under `game`;
    // reuse the authored visible-portal animation so server doors remain visible.
    if door_frames.is_empty() {
        door_frames = append_portal_animation(
            &mut sprites,
            archive,
            "MapHelper.img/portal/game/pv",
            &mut cache,
        )?;
    }
    let avatar_frames =
        if let (Some(character_archive), Some(character)) = (character_archive, character) {
            append_character_animations(
                &mut sprites,
                character_archive,
                &character.look,
                512.0,
                GAMEPLAY_CAMERA_CENTER_Y,
                &mut cache,
            )?
        } else {
            Vec::new()
        };
    let foreground_start_index = sprites.len();
    if let Some(back) = map.child("back").map_err(|error| error.to_string())? {
        for entry in numeric_children(&back)?
            .iter()
            .filter(|entry| integer_property(entry, "front").unwrap_or(0) != 0)
        {
            let first_sprite = sprites.len();
            let mut frames = append_map_background(
                &mut sprites,
                archive,
                entry,
                camera_x,
                camera_y,
                view_width,
                &mut cache,
                &mut map_art_animations,
            )?;
            align_map_background_to_viewport(
                map_id,
                entry,
                &mut sprites[first_sprite..],
                &mut frames,
            );
            if let Some(background) = map_background_asset(
                entry,
                first_sprite..sprites.len(),
                None,
                frames,
            ) {
                map_backgrounds.push(background);
            }
        }
    }

    if let Some(environments) = map.child("env").map_err(|error| error.to_string())? {
        for entry in numeric_children(&environments)? {
            let name = entry.name().map_err(|error| error.to_string())?;
            let first_sprite = sprites.len();
            let first_animation = map_art_animations.len();
            let frames = append_map_background(
                &mut sprites,
                archive,
                &entry,
                camera_x,
                camera_y,
                view_width,
                &mut cache,
                &mut map_art_animations,
            )?;
            for animation in &mut map_art_animations[first_animation..] {
                animation.environment_name = Some(name.clone());
            }
            if let Some(environment) = map_background_asset(
                &entry,
                first_sprite..sprites.len(),
                Some(name),
                frames,
            ) {
                map_backgrounds.push(environment);
            }
        }
    }

    let background_draw_indices = map_backgrounds
        .iter()
        .flat_map(|background| background.sprites.clone())
        .collect::<HashSet<_>>();
    let world_draw_indices = sprites
        .iter()
        .enumerate()
        .filter(|(index, sprite)| {
            !background_draw_indices.contains(index)
                && !sprite.texture_key.starts_with("character:")
                && !sprite.texture_key.starts_with("label:")
                && !sprite.texture_key.starts_with("portal:")
        })
        .map(|(index, _)| index)
        .collect();
    append_text_sprite(
        &mut sprites,
        font,
        &format!("Map {map_id}"),
        16.0,
        12.0,
        15.0,
    );
    Ok(LoginSceneAssets {
        sprites,
        actions: Vec::new(),
        map_scene: Some(MapSceneData {
            map_id,
            view_width,
            underwater,
            field_traction,
            footholds,
            spawn: (f64::from(spawn.0), f64::from(spawn_y)),
            camera_offset,
            camera_bounds,
            seats,
            ladders,
            hazards,
            world_draw_indices,
            map_backgrounds,
            layer_insert_indices,
            foreground_start_index,
            map_art_animations,
            avatar_frames,
            shadow_partner_frames: HashMap::new(),
            minimap,
            portals,
            regular_portal_frames,
            hidden_portal_frames,
            door_frames,
        }),
        animated_art: Vec::new(),
        login_buttons: Vec::new(),
        save_id_indicator_draws: None,
    })
}

fn load_map_scene_with_skills(
    map_archive: &NxArchive,
    character_archive: &NxArchive,
    skill_archive: &NxArchive,
    map_id: i32,
    portal_id: u8,
    character: &openstory_protocol::CharacterInfo,
    font: &fontdue::Font,
    view_width: f32,
) -> Result<LoginSceneAssets, String> {
    let mut scene = load_map_scene(
        map_archive,
        Some(character_archive),
        map_id,
        portal_id,
        Some(character),
        font,
        view_width,
    )?;
    let skill_id = match character.stats.job {
        411 | 412 => Some(SKILL_SHADOW_PARTNER),
        1411 | 1412 => Some(SKILL_NIGHTWALKER_SHADOW_PARTNER),
        _ => None,
    };
    let (Some(skill_id), Some(map_scene)) = (skill_id, scene.map_scene.as_mut()) else {
        return Ok(scene);
    };
    let mut cache = MapArtCache::default();
    map_scene.shadow_partner_frames = append_shadow_partner_animations(
        &mut scene.sprites,
        skill_archive,
        character_archive,
        &character.look,
        skill_id,
        &mut cache,
    )?;
    Ok(scene)
}

fn map_portal_id_for_target(archive: &NxArchive, map_id: i32, target_name: &str) -> u8 {
    if map_id < 0 {
        return u8::MAX;
    }
    let Ok((_, map)) = resolve_linked_map_node(archive, map_id) else {
        return u8::MAX;
    };
    let Some(portals) = map.child("portal").ok().flatten() else {
        return u8::MAX;
    };
    let target_name = if target_name.is_empty() {
        "sp"
    } else {
        target_name
    };
    let mut spawn_portal = None;
    for portal in portals.children().unwrap_or_default() {
        let Some(portal_id) = portal.name().ok().and_then(|name| name.parse::<u8>().ok()) else {
            continue;
        };
        let name = string_property(&portal, "pn").unwrap_or_default();
        if name == target_name {
            return portal_id;
        }
        if name == "sp" {
            spawn_portal = Some(portal_id);
        }
    }
    spawn_portal.unwrap_or(u8::MAX)
}

fn map_music_path(archive: &NxArchive, map_id: i32) -> Option<String> {
    if map_id < 0 {
        return None;
    }
    let map_path = format!("Map/Map{}/{map_id:09}.img", map_id / 100_000_000);
    let map = archive.root().resolve(&map_path).ok()??;
    let info = map.child("info").ok()??;
    let bgm = string_property(&info, "bgm")?;
    let (category, track) = bgm.split_once('/')?;
    Some(format!("{category}.img/{track}"))
}

const MAP_ART_CACHE_MAX_ENTRIES: usize = 16_384;
const MAP_ART_CACHE_MAX_BYTES: usize = 128 * 1024 * 1024;

type MapArtEntry = (u32, u32, (f32, f32), Arc<[u8]>);

fn map_background_asset(
    entry: &openstory_assets::NxNode,
    sprites: Range<usize>,
    environment_name: Option<String>,
    frames: Vec<MapBackgroundFrame>,
) -> Option<MapBackgroundAsset> {
    if frames.is_empty() {
        return None;
    }
    let kind = integer_property(entry, "type").unwrap_or(0);
    let rx = number_property(entry, "rx").unwrap_or(0.0);
    let ry = number_property(entry, "ry").unwrap_or(0.0);
    let horizontal_mobile = matches!(kind, 4 | 6) && rx != 0.0;
    let vertical_mobile = matches!(kind, 5 | 7) && ry != 0.0;
    Some(MapBackgroundAsset {
        sprites,
        environment_name,
        frames,
        horizontal_mobile,
        vertical_mobile,
        horizontal_speed: if horizontal_mobile { rx / 16.0 } else { 0.0 },
        vertical_speed: if vertical_mobile { ry / 16.0 } else { 0.0 },
        horizontal_parallax: if horizontal_mobile { 0.0 } else { rx },
        vertical_parallax: if vertical_mobile { 0.0 } else { ry },
    })
}

fn map_background_origin(position: f64, repeat: Option<f32>, extent: f32) -> f32 {
    let Some(repeat) = repeat else {
        return position as f32;
    };
    // Start at the first copy that can reach the viewport, even when the
    // authored spacing overlaps the images. Snap once for the entire grid.
    let extent = f64::from(extent);
    ((position + extent).rem_euclid(f64::from(repeat)) - extent).round() as f32
}

fn map_background_tile_counts(
    repeat_x: Option<f32>,
    repeat_y: Option<f32>,
    width: f32,
    height: f32,
    view_width: f32,
) -> (usize, usize) {
    // Bound the two-dimensional grid while allowing narrow strips to fill the viewport.
    const MAX_COPIES: usize = 4096;
    let copies = |repeat: Option<f32>, view_extent: f32, image_extent: f32| {
        repeat.map_or(1, |pitch| {
            ((view_extent + image_extent) / pitch).ceil() as usize + 1
        })
    };
    let columns = copies(repeat_x, view_width, width).min(MAX_COPIES);
    let rows = copies(repeat_y, 768.0, height).min(MAX_COPIES / columns);
    (columns, rows)
}

#[cfg(test)]
mod map_background_tiling_tests {
    use super::*;

    #[test]
    fn tile_grid_keeps_shared_edges_at_fractional_camera_positions() {
        let frame = MapBackgroundFrame {
            sprites: 0..4,
            origin: (-0.5, -0.5),
            repeat_x: Some(265.0),
            repeat_y: Some(180.0),
            rows: 2,
        };
        for offset in [0.0, 0.25, 765.5, -499.5] {
            let start = (
                map_background_origin(frame.origin.0 + offset, frame.repeat_x, 265.0),
                map_background_origin(frame.origin.1 + offset, frame.repeat_y, 180.0),
            );
            let first = frame.tile_position(start, 0);
            let diagonal = frame.tile_position(start, 3);
            assert_eq!(first.0 + 265.0, diagonal.0);
            assert_eq!(first.1 + 180.0, diagonal.1);
            assert!(first.0 <= 0.0 && first.0 + 265.0 >= 0.0);
            assert!(first.1 <= 0.0 && first.1 + 180.0 >= 0.0);
        }
        assert_eq!(map_background_origin(10.25, None, 265.0), 10.25);
    }
}

fn align_map_background_to_viewport(
    map_id: i32,
    entry: &openstory_assets::NxNode,
    sprites: &mut [DecodedSprite],
    frames: &mut [MapBackgroundFrame],
) {
    // This full-width backdrop in map 30001 starts 112px into the 1024px
    // viewport, exposing a vertical strip of the flat sky layer on the left.
    if map_id == 30_001
        && integer_property(entry, "no") == Some(1)
        && string_property(entry, "bS").as_deref() == Some("grassySoil")
    {
        for sprite in sprites {
            sprite.rect.x -= 112.0;
        }
        for frame in frames {
            frame.origin.0 -= 112.0;
        }
    }
}

#[derive(Default)]
struct MapArtCache {
    entries: HashMap<String, MapArtEntry>,
    prepared_entries: HashMap<String, Arc<[u8]>>,
    last_access: HashMap<String, u64>,
    access_clock: u64,
    cached_bytes: usize,
}

impl MapArtCache {
    fn get(&mut self, key: &str) -> Option<MapArtEntry> {
        if !self.entries.contains_key(key) {
            return None;
        }
        let access = self.next_access_stamp();
        self.last_access.insert(key.to_owned(), access);
        self.entries.get(key).cloned()
    }

    fn insert(&mut self, key: String, entry: MapArtEntry) {
        if self.entries.contains_key(&key) {
            let access = self.next_access_stamp();
            self.last_access.insert(key, access);
            return;
        }
        let entry_bytes = entry.3.len();
        if entry_bytes > MAP_ART_CACHE_MAX_BYTES {
            return;
        }
        while self.entries.len() >= MAP_ART_CACHE_MAX_ENTRIES
            || self.cached_bytes.saturating_add(entry_bytes) > MAP_ART_CACHE_MAX_BYTES
        {
            let Some(evicted_key) = self
                .last_access
                .iter()
                .min_by_key(|(_, access)| *access)
                .map(|(path, _)| path.clone())
            else {
                break;
            };
            self.last_access.remove(&evicted_key);
            if let Some(evicted) = self.entries.remove(&evicted_key) {
                self.cached_bytes = self.cached_bytes.saturating_sub(evicted.3.len());
            }
        }
        let access = self.next_access_stamp();
        self.last_access.insert(key.clone(), access);
        self.cached_bytes += entry_bytes;
        self.entries.insert(key, entry);
    }

    fn get_prepared(&self, texture_key: &str) -> Option<Arc<[u8]>> {
        self.prepared_entries.get(texture_key).map(Arc::clone)
    }

    fn insert_prepared(&mut self, texture_key: String, pixels: Arc<[u8]>) {
        self.prepared_entries.entry(texture_key).or_insert(pixels);
    }

    fn clear(&mut self) {
        self.entries.clear();
        self.prepared_entries.clear();
        self.last_access.clear();
        self.access_clock = 0;
        self.cached_bytes = 0;
    }

    fn next_access_stamp(&mut self) -> u64 {
        if self.access_clock == u64::MAX {
            let mut entries = self
                .last_access
                .iter()
                .map(|(path, access)| (path.clone(), *access))
                .collect::<Vec<_>>();
            entries.sort_by_key(|(_, access)| *access);
            for (rank, (path, _)) in entries.into_iter().enumerate() {
                self.last_access.insert(path, rank as u64);
            }
            self.access_clock = self.last_access.len() as u64;
        }
        self.access_clock += 1;
        self.access_clock
    }
}

// Static obstacle frames carry their collision rectangle relative to the object anchor.
fn load_static_map_hazards(archive: &NxArchive, map: &NxNode) -> Result<Vec<MapHazard>, String> {
    let mut hazards = Vec::new();
    for layer in numeric_children(map)? {
        let Some(objects) = layer.child("obj").map_err(|error| error.to_string())? else { continue };
        for object in numeric_children(&objects)? {
            let (Some(set), Some(l0), Some(l1), Some(l2)) = (
                string_property(&object, "oS"), string_property(&object, "l0"),
                string_property(&object, "l1"), string_property(&object, "l2"),
            ) else { continue };
            let path = format!("Obj/{set}.img/{l0}/{l1}/{l2}");
            let Some(art) = archive.root().resolve(&path).map_err(|error| error.to_string())? else { continue };
            if integer_property(&art, "obstacle").unwrap_or(0) == 0 { continue; }
            let Some(damage) = integer_property(&art, "damage").and_then(|n| i32::try_from(n).ok()).filter(|n| *n > 0) else { continue };
            let frames = numeric_children(&art)?;
            if frames.len() != 1 { continue; }
            let point = |name| -> Option<(f64, f64)> {
                match frames[0].child(name).ok().flatten()?.value().ok()? {
                    NodeValue::Vector { x, y } => Some((f64::from(x), f64::from(y))),
                    _ => None,
                }
            };
            let (Some((left, top)), Some((right, bottom))) = (point("lt"), point("rb")) else { continue };
            let x = f64::from(number_property(&object, "x").unwrap_or(0.0));
            let y = f64::from(number_property(&object, "y").unwrap_or(0.0));
            let (left, right) = if integer_property(&object, "f").unwrap_or(0) != 0 { (-right, -left) } else { (left, right) };
            if left < right && top < bottom {
                hazards.push(MapHazard { left: x + left, top: y + top, right: x + right, bottom: y + bottom, damage });
            }
        }
    }
    Ok(hazards)
}
