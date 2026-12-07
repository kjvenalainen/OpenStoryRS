fn first_bitmap_node(
    node: &openstory_assets::NxNode,
) -> Result<Option<openstory_assets::NxNode>, String> {
    if node.bitmap().map_err(|error| error.to_string())?.is_some() {
        return Ok(Some(node.clone()));
    }
    for child in numeric_children(node)? {
        if child.bitmap().map_err(|error| error.to_string())?.is_some() {
            return Ok(Some(child));
        }
    }
    Ok(None)
}

fn decode_nx_icon(archive: &NxArchive, path: &str) -> Option<(u32, u32, Arc<[u8]>)> {
    let node = resolve_ui_path(&archive.root(), path).ok().flatten()?;
    let bitmap = first_bitmap_node(&node)
        .ok()
        .flatten()?
        .bitmap()
        .ok()
        .flatten()?;
    let width = u32::from(bitmap.width());
    let height = u32::from(bitmap.height());
    if width == 0 || height == 0 || width > 256 || height > 256 {
        return None;
    }
    Some((width, height, bitmap.decode_bgra_shared().ok()?))
}

fn quickslot_background_image(archive: &NxArchive) -> Option<(u32, u32, Arc<[u8]>)> {
    let node = archive
        .root()
        .resolve("StatusBar.img/base/quickSlot")
        .ok()
        .flatten()?;
    let bitmap = first_bitmap_node(&node)
        .ok()
        .flatten()?
        .bitmap()
        .ok()
        .flatten()?;
    let width = u32::from(bitmap.width());
    let height = u32::from(bitmap.height());
    if width == 0 || height == 0 || width > 512 || height > 512 {
        return None;
    }
    Some((width, height, bitmap.decode_bgra_shared().ok()?))
}

fn render_quickslot_panel_pixels(
    background: Option<(u32, u32, Arc<[u8]>)>,
    ui_archive: &NxArchive,
    keys: &[u8; 8],
    icons: &[Option<(u32, u32, Arc<[u8]>)>; 8],
    item_counts: &[u32; 8],
    cooldown_remaining: &[f32; 8],
    active_skill_slots: &[bool; 8],
) -> Vec<u8> {
    const WIDTH: usize = QUICKSLOT_PANEL_WIDTH as usize;
    const HEIGHT: usize = QUICKSLOT_PANEL_HEIGHT as usize;
    let mut pixels = vec![0_u8; WIDTH * HEIGHT * 4];
    let has_nx_background = background.is_some();
    if let Some((source_width, source_height, source)) = background {
        for y in 0..HEIGHT.min(source_height as usize) {
            let source_start = y * source_width as usize * 4;
            let destination_start = y * WIDTH * 4;
            let row_bytes = WIDTH.min(source_width as usize) * 4;
            pixels[destination_start..destination_start + row_bytes]
                .copy_from_slice(&source[source_start..source_start + row_bytes]);
        }
    } else {
        fill_dialogue_rect(
            &mut pixels,
            WIDTH,
            HEIGHT,
            0,
            0,
            WIDTH,
            HEIGHT,
            [42, 38, 31, 245],
        );
        fill_dialogue_rect(
            &mut pixels,
            WIDTH,
            HEIGHT,
            0,
            0,
            WIDTH,
            2,
            [196, 157, 91, 255],
        );
        for row in 0..2 {
            for column in 0..4 {
                fill_dialogue_rect(
                    &mut pixels,
                    WIDTH,
                    HEIGHT,
                    7 + column * 35,
                    8 + row * 34,
                    32,
                    30,
                    [67, 61, 49, 255],
                );
            }
        }
    }
    for slot in 0..8 {
        let cell = ui_foundation::QUICKSLOT_GRID.cell(slot);
        let (x, y) = (cell.x as usize, cell.y as usize);
        if has_nx_background && keys[slot] != DEFAULT_QUICKSLOT_KEYS[slot] {
            // Clear the caption strip when replacing a key assignment.
            fill_dialogue_rect(
                &mut pixels,
                WIDTH,
                HEIGHT,
                x + 3,
                y + 2,
                26,
                13,
                [235, 238, 240, 255],
            );
        }
        if let Some((icon_width, icon_height, icon)) = &icons[slot] {
            composite_inventory_icon(
                &mut pixels,
                WIDTH,
                HEIGHT,
                icon,
                *icon_width as usize,
                *icon_height as usize,
                x,
                y,
                32,
            );
            shade_cooldown_icon(
                &mut pixels,
                WIDTH,
                HEIGHT,
                icon,
                *icon_width as usize,
                *icon_height as usize,
                x,
                y,
                32,
                cooldown_remaining[slot],
            );
        }
        if item_counts[slot] > 0 {
            let _ = draw_item_stack_count(
                &mut pixels,
                WIDTH,
                HEIGHT,
                ui_archive,
                item_counts[slot],
                x as i32,
                y as i32 + 20,
                32,
            );
        }
        let path = format!("UIWindow.img/KeyConfig/quickslotConfig/key/{}", keys[slot]);
        if let Some((glyph_width, _glyph_height, _)) = decode_nx_icon(ui_archive, &path) {
            let glyph_x = x as i32 + (32 - glyph_width as i32) / 2;
            let glyph_y = y as i32 + 2;
            let _ = composite_nx_ui_bitmap(
                &mut pixels,
                WIDTH,
                HEIGHT,
                ui_archive,
                &path,
                glyph_x,
                glyph_y,
            );
        }
        if active_skill_slots[slot] {
            draw_auto_buff_sparkle(&mut pixels, WIDTH, HEIGHT, x + 32, y + 30);
        }
    }
    pixels
}

fn draw_auto_buff_sparkle(
    pixels: &mut [u8],
    width: usize,
    height: usize,
    icon_right: usize,
    icon_bottom: usize,
) {
    // A dark outline keeps the sparkle readable over both light and dark skill art.
    const SPARKLE: [&[u8; 11]; 11] = [
        b".....o.....",
        b"....ogo....",
        b"....ogo....",
        b"...og*go...",
        b".oog***goo.",
        b"ogg*****ggo",
        b".oog***goo.",
        b"...og*go...",
        b"....ogo....",
        b"....ogo....",
        b".....o.....",
    ];
    let (x, y) = (icon_right - 12, icon_bottom - 12);
    for (row, pattern) in SPARKLE.iter().enumerate() {
        for (column, &pixel) in pattern.iter().enumerate() {
            let color = match pixel {
                b'o' => [23, 42, 79, 255],
                b'g' => [62, 184, 255, 255],
                b'*' => [191, 248, 255, 255],
                _ => continue,
            };
            fill_dialogue_rect(pixels, width, height, x + column, y + row, 1, 1, color);
        }
    }
}

fn map_texture_key(path: &str, opacity: u8, flipped: bool) -> String {
    format!("{path}:opacity={opacity}:flip={flipped}")
}

// Map art can reach the same NX bitmap through more than one path. Key these
// scene textures by archive bitmap identity, as the legacy atlas does by id.
fn map_bitmap_texture_key(
    path: &str,
    bitmap_key: (usize, u32, u16, u16),
    opacity: u8,
    flipped: bool,
) -> String {
    let namespace = if path.starts_with("portal:") {
        "portal"
    } else {
        "map-art"
    };
    format!(
        "{namespace}:{}:opacity={opacity}:flip={flipped}",
        bitmap_cache_key(bitmap_key)
    )
}

fn bitmap_cache_key(bitmap_key: (usize, u32, u16, u16)) -> String {
    let (archive, index, width, height) = bitmap_key;
    format!("bitmap={archive:x}:{index}:{width}x{height}")
}

fn prepare_map_pixels(
    pixels: &Arc<[u8]>,
    width: u32,
    height: u32,
    opacity: u8,
    flipped: bool,
) -> Arc<[u8]> {
    if width == 0 || height == 0 {
        return Arc::clone(pixels);
    }
    if opacity == 255 && !flipped {
        return Arc::clone(pixels);
    }
    let mut output = pixels.to_vec();
    if flipped {
        let row_bytes = width as usize * 4;
        for row in output.chunks_exact_mut(row_bytes).take(height as usize) {
            for x in 0..width as usize / 2 {
                let opposite = width as usize - 1 - x;
                for channel in 0..4 {
                    row.swap(x * 4 + channel, opposite * 4 + channel);
                }
            }
        }
    }
    if opacity != 255 {
        for pixel in output.chunks_exact_mut(4) {
            pixel[3] = ((u16::from(pixel[3]) * u16::from(opacity)) / 255) as u8;
        }
    }
    Arc::from(output)
}

fn append_map_background(
    sprites: &mut Vec<DecodedSprite>,
    archive: &NxArchive,
    entry: &openstory_assets::NxNode,
    camera_x: f32,
    camera_y: f32,
    view_width: f32,
    cache: &mut MapArtCache,
    animations: &mut Vec<MapArtAnimationAsset>,
) -> Result<Vec<MapBackgroundFrame>, String> {
    let background_set = string_property(entry, "bS").unwrap_or_default();
    if background_set.is_empty() {
        return Ok(Vec::new());
    }
    let art_index = integer_property(entry, "no").unwrap_or(0);
    let animated = integer_property(entry, "ani").unwrap_or(0) != 0;
    let folder = if animated { "ani" } else { "back" };
    let path = format!("Back/{background_set}.img/{folder}/{art_index}");
    let Some(art_root) = archive
        .root()
        .resolve(&path)
        .map_err(|error| error.to_string())?
    else {
        return Ok(Vec::new());
    };
    let root_is_bitmap = art_root
        .bitmap()
        .map_err(|error| error.to_string())?
        .is_some();
    let mut frame_nodes = if animated && !root_is_bitmap {
        numeric_children(&art_root)?
    } else {
        Vec::new()
    };
    if frame_nodes.is_empty() {
        frame_nodes.push(art_root);
    }
    let mut animation_frames = Vec::new();
    let mut background_frames = Vec::new();
    for frame_node in &frame_nodes {
        let first_sprite = sprites.len();
        let frame_path = if animated && !root_is_bitmap {
            format!(
                "{path}/{}",
                frame_node.name().map_err(|error| error.to_string())?
            )
        } else {
            path.clone()
        };
        if let Some(background) = append_map_background_frame(
            sprites,
            entry,
            frame_node,
            &frame_path,
            camera_x,
            camera_y,
            view_width,
            cache,
        )? {
            background_frames.push(background);
        }
        let delay_ms = integer_property(frame_node, "delay")
            .and_then(|delay| u16::try_from(delay).ok())
            .filter(|delay| *delay > 0)
            .unwrap_or(100);
        animation_frames.push(SpriteFrameAsset {
            delay_ms,
            sprites: first_sprite..sprites.len(),
        });
    }
    if animation_frames.len() > 1 {
        animations.push(MapArtAnimationAsset {
            frames: animation_frames,
            environment_name: None,
            hold_last: false,
        });
    }
    Ok(background_frames)
}

fn append_map_background_frame(
    sprites: &mut Vec<DecodedSprite>,
    entry: &openstory_assets::NxNode,
    art: &openstory_assets::NxNode,
    path: &str,
    camera_x: f32,
    camera_y: f32,
    view_width: f32,
    cache: &mut MapArtCache,
) -> Result<Option<MapBackgroundFrame>, String> {
    let Some(bitmap) = art.bitmap().map_err(|error| error.to_string())? else {
        return Ok(None);
    };
    let cache_entry = if let Some(cached) = cache.get(path) {
        cached
    } else {
        let origin = match art
            .child("origin")
            .map_err(|error| error.to_string())?
            .map(|node| node.value())
            .transpose()
            .map_err(|error| error.to_string())?
        {
            Some(NodeValue::Vector { x, y }) => (x as f32, y as f32),
            Some(_) => return Err(format!("map background {path:?} has a malformed origin")),
            None => (0.0, 0.0),
        };
        let pixels = bitmap
            .decode_bgra_shared()
            .map_err(|error| error.to_string())?;
        let width = u32::from(bitmap.width());
        let height = u32::from(bitmap.height());
        let pixels = openstory_render::soften_dither_bgra(width, height, &pixels);
        let cached = (width, height, origin, pixels);
        cache.insert(path.to_owned(), cached.clone());
        cached
    };

    let kind = integer_property(entry, "type").unwrap_or(0);
    let rx = number_property(entry, "rx").unwrap_or(0.0);
    let ry = number_property(entry, "ry").unwrap_or(0.0);
    let horizontal_mobile = matches!(kind, 4 | 6) && rx != 0.0;
    let vertical_mobile = matches!(kind, 5 | 7) && ry != 0.0;
    let anchor_x = if horizontal_mobile {
        camera_x + number_property(entry, "x").unwrap_or(0.0)
    } else {
        view_width * 0.5
            + number_property(entry, "x").unwrap_or(0.0)
            + rx * (view_width * 0.5 - camera_x) / 100.0
    };
    // Backdrop parallax uses the viewport midpoint. The lower gameplay camera
    // anchor positions the player and must not pull the sky down with it.
    let view_center_y = LogicalSize::LEGACY_1024X768.height * 0.5;
    let anchor_y = if vertical_mobile {
        camera_y + number_property(entry, "y").unwrap_or(0.0)
    } else {
        view_center_y
            + number_property(entry, "y").unwrap_or(0.0)
            + ry * (view_center_y - camera_y) / 100.0
    };
    // These v83 backdrops were authored as single images for an 800px view.
    // Extend them across wider views without repeating unrelated scenery.
    let extend_backdrop = kind == 0
        && cache_entry.0 > 0
        && matches!(
            path,
            "Back/dryRock.img/back/1"
                | "Back/shouwa_jp.img/back/0"
                | "Back/shouwa_jp.img/back/1"
                | "Back/snowyLightrock2.img/back/28"
                | "Back/snowyLightrock2.img/back/33"
                | "Back/toyCastleDungeon.img/back/0"
                | "Back/toyCastleDungeon.img/back/1"
        );
    let repeat_x = if extend_backdrop {
        Some(cache_entry.0.max(1) as f32 * 2.0)
    } else {
        matches!(kind, 1 | 3 | 4 | 6).then(|| {
            integer_property(entry, "cx")
                .filter(|value| *value > 0)
                .unwrap_or(i64::from(cache_entry.0.max(1))) as f32
        })
    };
    let repeat_y = matches!(kind, 2 | 3 | 5 | 7).then(|| {
        integer_property(entry, "cy")
            .filter(|value| *value > 0)
            .unwrap_or(i64::from(cache_entry.1.max(1))) as f32
    });
    let horizontal_scrolls = horizontal_mobile || rx != 0.0;
    let vertical_scrolls = vertical_mobile || ry != 0.0;
    let origin = (
        f64::from(anchor_x) - f64::from(cache_entry.2.0),
        f64::from(anchor_y) - f64::from(cache_entry.2.1),
    );
    let texture_width = cache_entry.0 * if extend_backdrop { 2 } else { 1 };
    let (width, height) = (texture_width as f32, cache_entry.1 as f32);
    let start = (
        map_background_origin(origin.0, repeat_x, width),
        map_background_origin(origin.1, repeat_y, height),
    );
    // Preserve offscreen moving art so it can scroll into view.
    if (repeat_x.is_none()
        && !horizontal_scrolls
        && (start.0 + width <= 0.0 || start.0 >= view_width))
        || (repeat_y.is_none()
            && !vertical_scrolls
            && (start.1 + height <= 0.0 || start.1 >= 768.0))
    {
        return Ok(None);
    }
    let (columns, rows) = map_background_tile_counts(repeat_x, repeat_y, width, height, view_width);
    let copies = columns * rows;
    let frame = MapBackgroundFrame {
        sprites: sprites.len()..sprites.len() + copies,
        origin,
        repeat_x,
        repeat_y,
        rows,
    };
    let opacity = integer_property(entry, "a").unwrap_or(255).clamp(0, 255) as u8;
    let flipped = integer_property(entry, "f").unwrap_or(0) != 0;
    let mut texture_key = map_texture_key(&path, opacity, flipped);
    let mut pixels = prepare_map_pixels(
        &cache_entry.3,
        cache_entry.0,
        cache_entry.1,
        opacity,
        flipped,
    );
    if extend_backdrop {
        // Reflect the original image at both edges. A plain repeat leaves a
        // visible vertical seam when the two sides of the art differ.
        texture_key.push_str(":mirrored-extension");
        let source_width = cache_entry.0 as usize;
        let mut extended = Vec::with_capacity(pixels.len() * 2);
        for row in pixels.chunks_exact(source_width * 4) {
            extended.extend_from_slice(row);
            for pixel in row.chunks_exact(4).rev() {
                extended.extend_from_slice(pixel);
            }
        }
        pixels = extended.into();
    }
    let additive = integer_property(&art, "blend").unwrap_or(0) != 0
        || art
            .child("0")
            .ok()
            .flatten()
            .and_then(|frame| integer_property(&frame, "blend"))
            .unwrap_or(0)
            != 0;
    let blend_mode = if additive {
        BlendMode::Additive
    } else {
        BlendMode::Alpha
    };
    for index in 0..copies {
        let (x, y) = frame.tile_position(start, index);
        sprites.push(DecodedSprite {
            texture_key: texture_key.clone(),
            rect: SpriteRect {
                x,
                y,
                width,
                height,
                blend_mode,
            },
            depth_order: 0,
            texture_width,
            texture_height: cache_entry.1,
            pixels: pixels.clone(),
        });
    }
    Ok(Some(frame))
}

fn map_spawn_point(map: &openstory_assets::NxNode, portal_id: u8) -> Result<(f32, f32), String> {
    let Some(portals) = map.child("portal").map_err(|error| error.to_string())? else {
        return Ok((0.0, 0.0));
    };
    let selected = portals
        .child(&portal_id.to_string())
        .map_err(|error| error.to_string())?;
    let portal = if let Some(selected) = selected {
        Some(selected)
    } else {
        numeric_children(&portals)?
            .into_iter()
            .find(|node| string_property(node, "pn").as_deref() == Some("sp"))
    };
    let Some(portal) = portal else {
        return Ok((0.0, 0.0));
    };
    Ok((
        number_property(&portal, "x").unwrap_or(0.0),
        // The legacy MapPortals::get_portal_by_id spawn point sits 30 px
        // above the portal anchor before snapping down to a foothold.
        number_property(&portal, "y").unwrap_or(0.0) - 30.0,
    ))
}

fn map_camera_bounds(
    map: &openstory_assets::NxNode,
    footholds: Option<&FootholdTree>,
) -> Option<MapCameraBounds> {
    let info = map.child("info").ok().flatten();
    let authored = info.and_then(|info| {
        Some(MapCameraBounds {
            left: integer_property(&info, "VRLeft")? as f32,
            right: integer_property(&info, "VRRight")? as f32,
            top: integer_property(&info, "VRTop")? as f32,
            bottom: integer_property(&info, "VRBottom")? as f32,
        })
    });
    if let Some(bounds) =
        authored.filter(|bounds| bounds.right > bounds.left && bounds.bottom > bounds.top)
    {
        return Some(bounds);
    }
    footholds.map(|footholds| {
        let bounds = footholds.bounds();
        MapCameraBounds {
            left: f32::from(bounds.left_wall),
            right: f32::from(bounds.right_wall),
            top: f32::from(bounds.top),
            bottom: f32::from(bounds.bottom),
        }
    })
}

fn load_map_footholds(map: &openstory_assets::NxNode) -> Result<Option<FootholdTree>, String> {
    let Some(root) = map.child("foothold").map_err(|error| error.to_string())? else {
        return Ok(None);
    };
    let mut footholds = Vec::new();
    for layer_node in numeric_children(&root)? {
        let layer = layer_node
            .name()
            .map_err(|error| error.to_string())?
            .parse::<u8>()
            .ok();
        let Some(layer) = layer else {
            continue;
        };
        for group in numeric_children(&layer_node)? {
            for segment in numeric_children(&group)? {
                let id = segment
                    .name()
                    .map_err(|error| error.to_string())?
                    .parse::<u16>()
                    .ok();
                let Some(id) = id.filter(|id| *id != 0) else {
                    continue;
                };
                let Some(previous) =
                    integer_property(&segment, "prev").and_then(|value| u16::try_from(value).ok())
                else {
                    continue;
                };
                let Some(next) =
                    integer_property(&segment, "next").and_then(|value| u16::try_from(value).ok())
                else {
                    continue;
                };
                let point = |name| {
                    integer_property(&segment, name).and_then(|value| i16::try_from(value).ok())
                };
                let (Some(x1), Some(y1), Some(x2), Some(y2)) =
                    (point("x1"), point("y1"), point("x2"), point("y2"))
                else {
                    continue;
                };
                footholds.push(Foothold {
                    id,
                    previous,
                    next,
                    layer,
                    x1,
                    y1,
                    x2,
                    y2,
                });
            }
        }
    }
    if footholds.is_empty() {
        return Ok(None);
    }
    FootholdTree::new(footholds)
        .map(Some)
        .map_err(|error| format!("invalid map footholds: {error}"))
}

fn numeric_children(
    node: &openstory_assets::NxNode,
) -> Result<Vec<openstory_assets::NxNode>, String> {
    let mut children = node
        .children()
        .map_err(|error| error.to_string())?
        .into_iter()
        .filter_map(|child| {
            child
                .name()
                .ok()
                .and_then(|name| name.parse::<u32>().ok().map(|index| (index, child)))
        })
        .collect::<Vec<_>>();
    children.sort_by_key(|(index, _)| *index);
    Ok(children.into_iter().map(|(_, child)| child).collect())
}

fn learned_skill_level(
    archive: &NxArchive,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
    skill_id: i32,
) -> Option<openstory_assets::NxNode> {
    let level = skills.get(&skill_id)?.level;
    if level <= 0 {
        return None;
    }
    let path = format!(
        "{:03}.img/skill/{skill_id:07}/level/{level}",
        skill_id / 10_000
    );
    resolve_ui_path(&archive.root(), &path).ok().flatten()
}

fn integer_property(node: &openstory_assets::NxNode, name: &str) -> Option<i64> {
    match node
        .child(name)
        .ok()?
        .and_then(|value| value.value().ok())?
    {
        NodeValue::Integer(value) => Some(value),
        NodeValue::String(value) => value.trim().parse().ok(),
        _ => None,
    }
}

fn maple_tv_screen_anchors(archive: &NxArchive, npc_id: i32) -> Option<MapleTvAnchors> {
    let is_maple_tv_npc = npc_id == 9_201_066
        || (9_250_020..=9_250_100).contains(&npc_id)
        || (9_270_000..9_271_000).contains(&npc_id);
    if !is_maple_tv_npc {
        return None;
    }
    let path = format!("{npc_id:07}.img/info");
    let info = archive
        .root()
        .resolve(&path)
        .ok()?
        .and_then(|npc| npc.child("info").ok().flatten())?;
    let read_short = |name| integer_property(&info, name).map_or(0, |value| value as u16 as i16);
    let anchors = MapleTvAnchors {
        message_x: read_short("MapleTVmsgX"),
        message_y: read_short("MapleTVmsgY"),
        ad_x: read_short("MapleTVadX"),
        ad_y: read_short("MapleTVadY"),
    };
    (anchors.ad_x != 0 || anchors.ad_y != 0).then_some(anchors)
}

fn read_ui_bitmap(
    archive: &NxArchive,
    path: &str,
) -> Result<(u32, u32, Arc<[u8]>, (i16, i16)), String> {
    let node = resolve_ui_path(&archive.root(), path)?
        .ok_or_else(|| format!("UI bitmap {path:?} was not found"))?;
    let bitmap = node
        .bitmap()
        .map_err(|error| error.to_string())?
        .ok_or_else(|| format!("UI node {path:?} is not a bitmap"))?;
    let origin = match node
        .child("origin")
        .map_err(|error| error.to_string())?
        .map(|origin| origin.value())
        .transpose()
        .map_err(|error| error.to_string())?
    {
        Some(NodeValue::Vector { x, y }) => (x as i16, y as i16),
        _ => (0, 0),
    };
    Ok((
        u32::from(bitmap.width()),
        u32::from(bitmap.height()),
        bitmap
            .decode_bgra_shared()
            .map_err(|error| error.to_string())?,
        origin,
    ))
}

fn number_property(node: &openstory_assets::NxNode, name: &str) -> Option<f32> {
    match node
        .child(name)
        .ok()?
        .and_then(|value| value.value().ok())?
    {
        NodeValue::Integer(value) => Some(value as f32),
        NodeValue::Real(value) => Some(value as f32),
        NodeValue::String(value) => value
            .trim()
            .parse::<f32>()
            .ok()
            .filter(|value| value.is_finite()),
        _ => None,
    }
}

fn string_property(node: &openstory_assets::NxNode, name: &str) -> Option<String> {
    match node
        .child(name)
        .ok()?
        .and_then(|value| value.value().ok())?
    {
        NodeValue::String(value) => Some(value),
        _ => None,
    }
}

#[allow(clippy::too_many_arguments)]
fn shade_cooldown_icon(
    canvas: &mut [u8],
    width: usize,
    height: usize,
    icon: &[u8],
    icon_width: usize,
    icon_height: usize,
    x: usize,
    y: usize,
    size: usize,
    remaining: f32,
) {
    if icon_width == 0 || icon_height == 0 || size == 0 {
        return;
    }
    let shadow_height = (size as f32 * remaining.clamp(0.0, 1.0)).ceil() as usize;
    for target_y in size - shadow_height..size {
        for target_x in 0..size {
            if x + target_x >= width || y + target_y >= height {
                continue;
            }
            let source_index =
                ((target_y * icon_height / size) * icon_width + target_x * icon_width / size) * 4;
            let inverse = 255 - 160 * u16::from(icon[source_index + 3]) / 255;
            let destination = ((y + target_y) * width + x + target_x) * 4;
            for channel in 0..3 {
                canvas[destination + channel] =
                    (u16::from(canvas[destination + channel]) * inverse / 255) as u8;
            }
        }
    }
}

#[cfg(test)]
mod cooldown_shade_tests {
    use super::*;

    #[test]
    fn shade_rises_from_bottom_and_respects_icon_transparency() {
        let mut canvas = vec![200; 4 * 4 * 4];
        let mut icon = vec![255; 4 * 4 * 4];
        icon[(2 * 4 + 1) * 4 + 3] = 0;
        shade_cooldown_icon(&mut canvas, 4, 4, &icon, 4, 4, 0, 0, 4, 0.5);
        assert_eq!(canvas[0], 200);
        assert_eq!(canvas[(2 * 4) * 4], 74);
        assert_eq!(canvas[(2 * 4 + 1) * 4], 200);
        assert_eq!(canvas[(3 * 4) * 4], 74);
    }

    #[test]
    fn cooldown_fraction_clamps_at_start_and_expiry() {
        let start = Instant::now();
        let cooldown = SkillCooldownState {
            started_at: start,
            expires_at: start + Duration::from_secs(10),
        };
        assert_eq!(cooldown.remaining(start), 1.0);
        assert_eq!(cooldown.remaining(start + Duration::from_secs(5)), 0.5);
        assert_eq!(cooldown.remaining(start + Duration::from_secs(11)), 0.0);
    }
}
