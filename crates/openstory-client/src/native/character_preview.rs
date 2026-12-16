// Visual-only identifiers: these never go into attack packets.
const PIRATE_ACTIONS: &[&str] = &[
    "straight", "somersault", "backspin", "doubleupper", "screw", "eburster",
    "edrain", "shockwave", "dragonstrike", "fist", "eorb", "demolition",
    "snatch", "doublefire", "backstep", "octopus", "fireburner", "coolingeffect",
    "homing", "airstrike", "cannon", "torpedo", "wave", "alert2", "alert3",
    "alert4", "alert5", "fake", "recovery", "timeleap", "triplefire", "rapidfire",
];

fn pirate_action_visual_stance(action: &str) -> Option<u8> {
    PIRATE_ACTIONS
        .iter()
        .position(|name| *name == action)
        .and_then(|index| u8::try_from(index).ok())
        .map(|index| 64 + index)
}

const MAGIC_ACTIONS: &[&str] = &[
    "shoot1",
    "swingO3",
    "alert2",
    "alert3",
    "alert4",
    "magic1",
    "magic2",
    "magic3",
    "shoot6",
    "paralyze",
    "meteor",
    "blizzard",
    "chainlightning",
    "genesis",
    "magic5",
    "flamegear",
    "firestrike",
    "alert5",
];

fn magic_action_visual_stance(action: &str) -> Option<u8> {
    MAGIC_ACTIONS
        .iter()
        .position(|name| *name == action)
        .and_then(|index| u8::try_from(index).ok())
        .map(|index| 100 + index)
}

// Explorer actions that are authored as body sequences rather than ordinary
// weapon stances. These IDs are visual-only and never enter attack packets.
const EXPLORER_ACTIONS: &[&str] = &[
    "assassination",
    "assaulter",
    "avenger",
    "savage",
    "ninjastorm",
    "showdown",
    "rush",
    "rush2",
    "brandish1",
    "brandish2",
    "blast",
    "sanctuary",
    "smokeshell",
    "darksight",
    "prone2",
    "holyshield",
    "resurrection",
    "bamboo",
    "pyramid",
    "float",
    "alert",
];

fn explorer_action_visual_stance(action: &str) -> Option<u8> {
    EXPLORER_ACTIONS
        .iter()
        .position(|name| *name == action)
        .and_then(|index| u8::try_from(index).ok())
        .map(|index| 128 + index)
}

fn transform_action_sprites(
    sprites: &mut [DecodedSprite],
    pivot: (f32, f32),
    flip: bool,
    rotation: i64,
) {
    let turns = rotation.rem_euclid(360) / 90;
    for sprite in sprites {
        if flip {
            let width = sprite.texture_width as usize;
            let height = sprite.texture_height as usize;
            let mut pixels = sprite.pixels.to_vec();
            for y in 0..height {
                for x in 0..width / 2 {
                    let left = (y * width + x) * 4;
                    let right = (y * width + width - x - 1) * 4;
                    for channel in 0..4 {
                        pixels.swap(left + channel, right + channel);
                    }
                }
            }
            sprite.pixels = pixels.into();
            sprite.rect.x = 2.0 * pivot.0 - sprite.rect.x - sprite.rect.width;
            sprite.texture_key.push_str(":action-flip");
        }
        for _ in 0..turns {
            let width = sprite.texture_width as usize;
            let height = sprite.texture_height as usize;
            let mut pixels = vec![0; width * height * 4];
            for y in 0..height {
                for x in 0..width {
                    let source = (y * width + x) * 4;
                    let destination = (x * height + height - y - 1) * 4;
                    pixels[destination..destination + 4]
                        .copy_from_slice(&sprite.pixels[source..source + 4]);
                }
            }
            sprite.pixels = pixels.into();
            let old = sprite.rect;
            sprite.rect.x = pivot.0 - (old.y + old.height - pivot.1);
            sprite.rect.y = pivot.1 + old.x - pivot.0;
            sprite.rect.width = old.height;
            sprite.rect.height = old.width;
            std::mem::swap(&mut sprite.texture_width, &mut sprite.texture_height);
            sprite.texture_key.push_str(":action-rotate90");
        }
    }
}

fn append_character_animations(
    sprites: &mut Vec<DecodedSprite>,
    archive: &NxArchive,
    look: &openstory_protocol::CharacterLook,
    anchor_x: f32,
    anchor_y: f32,
    cache: &mut MapArtCache,
) -> Result<Vec<AvatarFrameAsset>, String> {
    let mut frames = Vec::new();
    let two_handed = character_weapon_id(look).is_some_and(is_two_handed_weapon);
    let (stand_stance, walk_stance) = if two_handed {
        ("stand2", "walk2")
    } else {
        ("stand1", "walk1")
    };
    let mut stance_motions = vec![
        (stand_stance, AvatarMotion::Stand),
        (walk_stance, AvatarMotion::Walk),
        ("alert", AvatarMotion::Alert),
        ("prone", AvatarMotion::Crouch),
        ("jump", AvatarMotion::Jump),
        ("fly", AvatarMotion::Swim),
        ("ladder", AvatarMotion::Ladder),
        ("rope", AvatarMotion::Rope),
        ("sit", AvatarMotion::Sit),
    ];
    for &(stance_id, stance_name) in character_weapon_attack_stances(archive, look)? {
        // The gun's shot is an authored action sequence, not body artwork.
        if stance_name == "shot" {
            continue;
        }
        stance_motions.push((stance_name, AvatarMotion::Attack(stance_id)));
    }
    for (stance, motion) in stance_motions {
        let stance_path = format!("000020{:02}.img/{stance}", look.skin);
        let Some(stance_node) = archive
            .root()
            .resolve(&stance_path)
            .map_err(|error| error.to_string())?
        else {
            continue;
        };
        for frame_node in numeric_children(&stance_node)? {
            let frame_id = frame_node
                .name()
                .map_err(|error| error.to_string())?
                .parse::<u8>()
                .map_err(|error| format!("invalid avatar frame id: {error}"))?;
            let first_sprite = sprites.len();
            let (delay_ms, face_sprite, face_offset, gun_muzzle) = append_character_avatar(
                sprites, archive, look, stance, frame_id, anchor_x, anchor_y, cache,
            )?;
            if sprites.len() > first_sprite
                && let AvatarMotion::Attack(stance_id) = motion
            {
                append_character_afterimage_frame(
                    sprites, archive, look, stance_id, frame_id, anchor_x, anchor_y, cache,
                )?;
            }
            if sprites.len() > first_sprite {
                frames.push(AvatarFrameAsset {
                    motion,
                    delay_ms,
                    sprites: first_sprite..sprites.len(),
                    face_sprite,
                    face_offset,
                    gun_muzzle,
                });
            }
        }
    }
    {
        let pirate = character_weapon_id(look).is_some_and(|id| matches!(id / 10_000, 148 | 149));
        let actions = if pirate { PIRATE_ACTIONS } else { MAGIC_ACTIONS };
        for &action in actions.iter().chain(EXPLORER_ACTIONS.iter()).chain(
            if pirate { &["shot"][..] } else { &[] },
        ) {
            let Some(visual_stance) = (action == "shot").then_some(10).or_else(|| explorer_action_visual_stance(action)).or_else(|| {
                if pirate {
                    pirate_action_visual_stance(action)
                } else {
                    magic_action_visual_stance(action)
                }
            }) else {
                continue;
            };
            let path = format!("000020{:02}.img/{action}", look.skin);
            let Some(sequence) = archive
                .root()
                .resolve(&path)
                .map_err(|error| error.to_string())?
            else {
                continue;
            };
            for frame in numeric_children(&sequence)? {
                let body_action = string_property(&frame, "action").unwrap_or_else(|| action.to_owned());
                let Some(body_frame) = integer_property(&frame, "frame")
                    .and_then(|v| u8::try_from(v).ok())
                    .or_else(|| frame.name().ok()?.parse::<u8>().ok())
                else {
                    continue;
                };
                let raw_delay = integer_property(&frame, "delay").unwrap_or(100);
                let delay = if raw_delay == 0 {
                    100
                } else {
                    raw_delay.unsigned_abs().min(u16::MAX as u64) as u16
                };
                let (move_x, move_y) = vector_path(&frame, "move").unwrap_or((0.0, 0.0));
                let first_sprite = sprites.len();
                let (_, face_sprite, face_offset, gun_muzzle) = append_character_avatar(
                    sprites,
                    archive,
                    look,
                    &body_action,
                    body_frame,
                    anchor_x + move_x,
                    anchor_y + move_y,
                    cache,
                )?;
                if sprites.len() > first_sprite {
                    let flip = integer_property(&frame, "flip").unwrap_or(0) != 0;
                    let rotation = integer_property(&frame, "rotate").unwrap_or(0);
                    transform_action_sprites(
                        &mut sprites[first_sprite..],
                        (anchor_x + move_x, anchor_y + move_y),
                        flip,
                        rotation,
                    );
                    let (mut face_x, mut face_y) = face_offset;
                    if flip {
                        face_x = -face_x;
                    }
                    for _ in 0..rotation.rem_euclid(360) / 90 {
                        (face_x, face_y) = (-face_y, face_x);
                    }
                    let gun_muzzle = gun_muzzle.map(|(mut x, mut y)| {
                        if flip { x = -x; }
                        for _ in 0..rotation.rem_euclid(360) / 90 { (x, y) = (-y, x); }
                        (x + move_x, y + move_y)
                    });
                    frames.push(AvatarFrameAsset {
                        motion: AvatarMotion::Attack(visual_stance),
                        delay_ms: delay,
                        sprites: first_sprite..sprites.len(),
                        // Expression overlays are not transformed by the renderer.
                        // Retain the rotated default face until they can be transformed too.
                        face_sprite: if flip || rotation.rem_euclid(360) != 0 { None } else { face_sprite },
                        face_offset: (face_x + move_x, face_y + move_y),
                        gun_muzzle,
                    });
                }
            }
        }
    }
    Ok(frames)
}

fn append_character_afterimage_frame(
    sprites: &mut Vec<DecodedSprite>,
    archive: &NxArchive,
    look: &openstory_protocol::CharacterLook,
    stance: u8,
    body_frame: u8,
    anchor_x: f32,
    anchor_y: f32,
    cache: &mut MapArtCache,
) -> Result<(), String> {
    let Some(stance_name) = attack_stance_name(stance) else {
        return Ok(());
    };
    for (afterimage_path, afterimage) in weapon_afterimage_candidates(archive, look, stance_name) {
        let numeric_frames = numeric_children(&afterimage)?;
        let Some((first_body_frame, animation)) = numeric_frames
            .into_iter()
            .filter_map(|node| {
                let frame = node.name().ok()?.parse::<u8>().ok()?;
                Some((frame, node))
            })
            .last()
        else {
            continue;
        };
        if body_frame < first_body_frame {
            return Ok(());
        }

        let animation_frames = numeric_children(&animation)?;
        let animation_frame = if animation_frames.is_empty() {
            animation
        } else {
            let frame_index = usize::from(body_frame - first_body_frame);
            let Some(frame) = animation_frames.get(frame_index) else {
                return Ok(());
            };
            frame.clone()
        };
        let first_sprite = sprites.len();
        append_map_art_sprite(
            sprites,
            &animation_frame,
            &format!("character:afterimage:{afterimage_path}/{body_frame}"),
            // Nudge the trail toward the swing direction so it clears the
            // torso; avatar rendering mirrors this offset when facing right.
            anchor_x - 12.0,
            anchor_y,
            255,
            false,
            cache,
        )?;
        set_sprite_depth(sprites, first_sprite, 50);
        if sprites.len() > first_sprite {
            return Ok(());
        }
    }
    Ok(())
}

fn append_character_preview(
    sprites: &mut Vec<DecodedSprite>,
    archive: &NxArchive,
    look: &openstory_protocol::CharacterLook,
    anchor_x: f32,
    anchor_y: f32,
    scale: f32,
    facing_right: bool,
    cache: &mut MapArtCache,
) -> Result<(), String> {
    let stance = if character_weapon_id(look).is_some_and(is_two_handed_weapon) {
        "stand2"
    } else {
        "stand1"
    };
    let first_sprite = sprites.len();
    append_character_avatar(sprites, archive, look, stance, 0, anchor_x, anchor_y, cache)?;
    for sprite in &mut sprites[first_sprite..] {
        sprite.rect.x = anchor_x + (sprite.rect.x - anchor_x) * scale;
        sprite.rect.y = anchor_y + (sprite.rect.y - anchor_y) * scale;
        sprite.rect.width *= scale;
        sprite.rect.height *= scale;
        if facing_right {
            sprite.rect.x = 2.0 * anchor_x - (sprite.rect.x + sprite.rect.width);
            sprite.pixels = prepare_map_pixels(
                &sprite.pixels,
                sprite.texture_width,
                sprite.texture_height,
                255,
                true,
            );
            sprite.texture_key.push_str(":mirror-right");
        }
    }
    Ok(())
}

fn maple_tv_avatar_sprites(
    archive: &NxArchive,
    broadcast: &openstory_protocol::MapleTvBroadcast,
) -> Vec<DecodedSprite> {
    let mut sprites = Vec::new();
    let mut cache = MapArtCache::default();
    let looks = [Some(&broadcast.sender_look), broadcast.partner_look.as_ref()];
    for (look, x) in looks.into_iter().zip([30.0, 72.0]) {
        let Some(look) = look else { continue };
        let first_sprite = sprites.len();
        if let Err(error) =
            append_character_preview(&mut sprites, archive, look, x, 82.0, 0.65, false, &mut cache)
        {
            eprintln!("OpenStory: could not render Maple TV avatar: {error}");
            sprites.truncate(first_sprite);
        }
    }
    sprites
}

fn character_weapon_id(look: &openstory_protocol::CharacterLook) -> Option<i32> {
    look.masked_equips
        .iter()
        .chain(look.equips.iter())
        .map(|(_, item_id)| *item_id)
        .find(|item_id| (130..=170).contains(&(item_id / 10_000)))
        .or_else(|| (look.weapon_id > 0).then_some(look.weapon_id))
}

fn equipped_mount_id(look: &openstory_protocol::CharacterLook) -> i32 {
    look.equips
        .iter()
        .find(|(slot, _)| slot.unsigned_abs() == 18)
        .map_or(0, |(_, item_id)| *item_id)
}

fn equipped_ring_effect_id(
    look: &openstory_protocol::CharacterLook,
    effect_archive: &NxArchive,
) -> i32 {
    look.equips
        .iter()
        .filter(|(slot, _)| matches!(slot.unsigned_abs(), 12 | 13 | 15 | 16))
        .map(|(_, item_id)| *item_id)
        .find(|item_id| {
            effect_archive
                .root()
                .resolve(&format!("ItemEff.img/{item_id}"))
                .ok()
                .flatten()
                .is_some()
        })
        .unwrap_or(0)
}

fn is_weapon_item(item_id: i32) -> bool {
    matches!(item_id / 10_000, 130..=133 | 137..=138 | 140..=149)
}

fn equipped_weapon_id(look: &openstory_protocol::CharacterLook) -> Option<i32> {
    look.equips
        .iter()
        .map(|(_, item_id)| *item_id)
        .find(|item_id| is_weapon_item(*item_id))
        .or_else(|| is_weapon_item(look.weapon_id).then_some(look.weapon_id))
}

fn is_valid_weapon_type(weapon_type: i32) -> bool {
    matches!(weapon_type, 130..=133 | 137..=138 | 140..=149 | 170)
}

fn weapon_projectile_prefix(weapon_type: i32) -> Option<i32> {
    match weapon_type {
        145 => Some(2060),
        146 => Some(2061),
        147 => Some(2070),
        149 => Some(2330),
        _ => None,
    }
}

fn weapon_projectile_matches(weapon_type: i32, item_id: i32) -> bool {
    if weapon_type == 149 {
        item_id / 10_000 == 233
    } else {
        weapon_projectile_prefix(weapon_type).is_some_and(|prefix| item_id / 1_000 == prefix)
    }
}

fn weapon_projectile_count(
    inventory: Option<&openstory_protocol::InventorySnapshot>,
    weapon_type: i32,
) -> u16 {
    let Some(_) = weapon_projectile_prefix(weapon_type) else {
        return 0;
    };
    inventory.map_or(0, |inventory| {
        inventory
            .items
            .iter()
            .filter(|item| {
                item.inventory_type == openstory_protocol::InventoryType::Use
                    && item.count > 0
                    && weapon_projectile_matches(weapon_type, item.item_id)
            })
            .fold(0_u16, |total, item| total.saturating_add(item.count))
    })
}
