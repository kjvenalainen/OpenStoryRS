fn append_npc_quest_mark_animation(
    sprites: &mut Vec<DecodedSprite>,
    ui_archive: &NxArchive,
    map_archive: &NxArchive,
    mark: NpcQuestMark,
    anchor_x: f32,
    anchor_y: f32,
    cache: &mut MapArtCache,
) -> Result<Vec<NpcQuestMarkFrameAsset>, String> {
    let (icon, fallback, label) = match mark {
        NpcQuestMark::None => return Ok(Vec::new()),
        NpcQuestMark::Available => (
            "UIWindow.img/QuestIcon/0",
            "MapHelper.img/quest/chatNext",
            "available",
        ),
        NpcQuestMark::InProgress => (
            "UIWindow.img/QuestIcon/1",
            "MapHelper.img/quest/chatSelf",
            "in-progress",
        ),
        NpcQuestMark::Complete => (
            "UIWindow.img/QuestIcon/2",
            "MapHelper.img/quest/chatComplete",
            "complete",
        ),
    };
    let source = ui_archive
        .root()
        .resolve(icon)
        .map_err(|error| error.to_string())?
        .or(map_archive
            .root()
            .resolve(fallback)
            .map_err(|error| error.to_string())?);
    let Some(source) = source else {
        return Ok(Vec::new());
    };
    let mut frames = numeric_children(&source)?;
    if frames.is_empty() {
        frames.push(source);
    }
    let mut assets = Vec::new();
    for (index, frame) in frames.iter().enumerate() {
        let first_sprite = sprites.len();
        append_map_art_sprite(
            sprites,
            frame,
            &format!("npc-quest-mark:{label}/{index}"),
            anchor_x,
            anchor_y,
            255,
            false,
            cache,
        )?;
        if sprites.len() == first_sprite {
            continue;
        }
        let delay_ms = integer_property(frame, "delay")
            .and_then(|delay| u16::try_from(delay).ok())
            .filter(|delay| *delay > 0)
            .unwrap_or(150);
        assets.push(NpcQuestMarkFrameAsset {
            delay_ms,
            sprites: first_sprite..sprites.len(),
        });
    }
    Ok(assets)
}

fn append_quest_clear_animation(
    sprites: &mut Vec<DecodedSprite>,
    archive: &NxArchive,
    cache: &mut MapArtCache,
) -> Result<Vec<NpcQuestMarkFrameAsset>, String> {
    let path = "BasicEff.img/QuestClear";
    let Some(effect) = archive
        .root()
        .resolve(path)
        .map_err(|error| error.to_string())?
    else {
        return Ok(Vec::new());
    };
    let mut frames = numeric_children(&effect)?;
    if frames.is_empty() {
        frames.push(effect);
    }
    let mut assets = Vec::new();
    for (index, frame) in frames.iter().enumerate() {
        let first_sprite = sprites.len();
        append_map_art_sprite(
            sprites,
            frame,
            &format!("effect:quest-clear/{index}"),
            512.0,
            GAMEPLAY_CAMERA_CENTER_Y,
            255,
            false,
            cache,
        )?;
        if sprites.len() == first_sprite {
            continue;
        }
        let delay_ms = integer_property(frame, "delay")
            .and_then(|delay| u16::try_from(delay).ok())
            .filter(|delay| *delay > 0)
            .unwrap_or(100);
        assets.push(NpcQuestMarkFrameAsset {
            delay_ms,
            sprites: first_sprite..sprites.len(),
        });
    }
    Ok(assets)
}

fn append_npc_animations(
    sprites: &mut Vec<DecodedSprite>,
    archive: &NxArchive,
    npc_id: i32,
    cache: &mut MapArtCache,
) -> Result<(Vec<NpcFrameAsset>, NpcTraits), String> {
    let image_path = format!("{npc_id:07}.img");
    let mut resolved_path = image_path.clone();
    let mut npc = archive
        .root()
        .resolve(&image_path)
        .map_err(|error| error.to_string())?
        .ok_or_else(|| format!("NPC node {image_path:?} was not found"))?;
    let link = npc
        .child("info")
        .map_err(|error| error.to_string())?
        .and_then(|info| string_property(&info, "link"));
    if let Some(link) = link.filter(|link| !link.is_empty()) {
        resolved_path = format!("{link}.img");
        npc = archive
            .root()
            .resolve(&resolved_path)
            .map_err(|error| error.to_string())?
            .ok_or_else(|| format!("linked NPC node {resolved_path:?} was not found"))?;
    }
    let info = npc.child("info").map_err(|error| error.to_string())?;
    let script = info
        .as_ref()
        .and_then(|info| info.child("script").ok().flatten());
    let script_present = script.is_some_and(|script| {
        script.children().is_ok_and(|children| !children.is_empty())
            || matches!(script.value(), Ok(NodeValue::String(ref value)) if !value.is_empty())
    });
    let has_shop = info
        .as_ref()
        .and_then(|info| integer_property(info, "shop"))
        .is_some_and(|value| value != 0);
    let traits = NpcTraits {
        scripted: script_present || has_shop,
    };
    let mut frames = Vec::new();
    let states = npc.children().map_err(|error| error.to_string())?;
    for state in states {
        let state_name = state.name().map_err(|error| error.to_string())?;
        if state_name == "info" {
            continue;
        }
        let motion = NpcMotion::from_state_name(state_name.clone());
        let mut frame_nodes = numeric_children(&state)?;
        if frame_nodes.is_empty() {
            frame_nodes.push(state);
        }
        for (index, frame_node) in frame_nodes.iter().enumerate() {
            let first_sprite = sprites.len();
            append_map_art_sprite(
                sprites,
                frame_node,
                &format!("npc:{resolved_path}/{state_name}/{index}"),
                512.0,
                GAMEPLAY_CAMERA_CENTER_Y,
                255,
                false,
                cache,
            )?;
            if sprites.len() > first_sprite {
                let delay_ms = integer_property(frame_node, "delay")
                    .and_then(|delay| u16::try_from(delay).ok())
                    .filter(|delay| *delay > 0)
                    .unwrap_or(100);
                frames.push(NpcFrameAsset {
                    motion: motion.clone(),
                    delay_ms,
                    sprites: first_sprite..sprites.len(),
                });
            }
        }
    }
    Ok((frames, traits))
}

fn append_hired_merchant_art(
    sprites: &mut Vec<DecodedSprite>,
    item_archive: &NxArchive,
    ui_archive: &NxArchive,
    item_id: i32,
    requested_skin: i8,
    owner_name: &str,
    description: &str,
    font: &fontdue::Font,
    cache: &mut MapArtCache,
) -> Result<(Vec<ProjectileFrameAsset>, usize, usize, u8), String> {
    let item_path = format!("Cash/0503.img/{item_id:08}/employee/say");
    let say = item_archive
        .root()
        .resolve(&item_path)
        .map_err(|error| error.to_string())?
        .ok_or_else(|| format!("hired merchant animation {item_path:?} is missing"))?;
    let mut frame_nodes = numeric_children(&say)?;
    if frame_nodes.is_empty() {
        frame_nodes.push(say);
    }
    let mut frames = Vec::new();
    for (frame_index, frame_node) in frame_nodes.iter().enumerate() {
        let first_sprite = sprites.len();
        append_map_art_sprite(
            sprites,
            frame_node,
            &format!("merchant:{item_path}/{frame_index}"),
            512.0,
            GAMEPLAY_CAMERA_CENTER_Y,
            255,
            false,
            cache,
        )?;
        if sprites.len() > first_sprite {
            let delay_ms = integer_property(frame_node, "delay")
                .and_then(|delay| u16::try_from(delay).ok())
                .filter(|delay| *delay > 0)
                .unwrap_or(100);
            frames.push(ProjectileFrameAsset {
                delay_ms,
                sprites: first_sprite..sprites.len(),
            });
        }
    }
    if frames.is_empty() {
        return Err(format!(
            "hired merchant animation {item_path:?} has no frames"
        ));
    }

    let mut skin = u8::try_from(requested_skin)
        .ok()
        .filter(|skin| *skin < 7)
        .unwrap_or(0);
    let sign_path = |skin: u8| format!("ChatBalloon.img/miniroom/PSSkin/{skin}");
    let mut resolved_sign = ui_archive
        .root()
        .resolve(&sign_path(skin))
        .map_err(|error| error.to_string())?;
    if resolved_sign.is_none() && skin != 0 {
        skin = 0;
        resolved_sign = ui_archive
            .root()
            .resolve(&sign_path(skin))
            .map_err(|error| error.to_string())?;
    }
    let sign_node = resolved_sign.ok_or_else(|| "hired merchant sign art is missing".to_owned())?;
    let sign_index = sprites.len();
    append_map_art_sprite(
        sprites,
        &sign_node,
        &format!("merchant-sign:{skin}"),
        512.0,
        302.0,
        255,
        false,
        cache,
    )?;
    let sign_label_y = {
        let sign = sprites
            .get_mut(sign_index)
            .ok_or_else(|| format!("hired merchant sign {skin} has no bitmap"))?;
        let sign_width = sign.rect.width;
        let sign_height = sign.rect.height;
        sign.rect.x = 512.0 - sign_width / 2.0;
        sign.rect.y = GAMEPLAY_CAMERA_CENTER_Y - 82.0 - sign_height;
        sign.rect.y + if skin == 0 { 9.0 } else { 68.0 }
    };

    let label = if description.is_empty() {
        owner_name
    } else {
        description
    }
    .chars()
    .take(14)
    .collect::<String>();
    let label_index = sprites.len();
    append_text_sprite(
        sprites,
        font,
        &label,
        centered_text_x(font, &label, 12.0),
        sign_label_y,
        12.0,
    );
    Ok((frames, sign_index, label_index, skin))
}

fn append_summon_animation(
    sprites: &mut Vec<DecodedSprite>,
    archive: &NxArchive,
    skill_id: i32,
    cache: &mut MapArtCache,
) -> Result<Vec<ProjectileFrameAsset>, String> {
    let job_id = skill_id / 10_000;
    let skill_path = format!("{job_id:03}.img/skill/{skill_id}");
    let skill = archive
        .root()
        .resolve(&skill_path)
        .map_err(|error| error.to_string())?
        .ok_or_else(|| format!("summon skill node {skill_path:?} was not found"))?;

    if let Some(summon) = skill.child("summon").map_err(|error| error.to_string())? {
        for state_name in ["stand", "fly"] {
            if let Some(state) = summon
                .child(state_name)
                .map_err(|error| error.to_string())?
            {
                let frames = append_summon_frames_from_node(
                    sprites,
                    &state,
                    &format!("skill:{skill_path}/summon/{state_name}"),
                    cache,
                )?;
                if !frames.is_empty() {
                    return Ok(frames);
                }
            }
        }
        let frames = append_summon_frames_from_node(
            sprites,
            &summon,
            &format!("skill:{skill_path}/summon"),
            cache,
        )?;
        if !frames.is_empty() {
            return Ok(frames);
        }
    }

    if let Some(effect) = skill.child("effect").map_err(|error| error.to_string())? {
        return append_summon_frames_from_node(
            sprites,
            &effect,
            &format!("skill:{skill_path}/effect"),
            cache,
        );
    }
    Ok(Vec::new())
}

fn append_summon_attack_animation(
    sprites: &mut Vec<DecodedSprite>,
    archive: &NxArchive,
    skill_id: i32,
    cache: &mut MapArtCache,
) -> Result<Vec<ProjectileFrameAsset>, String> {
    let path = format!(
        "{:03}.img/skill/{skill_id}/summon/attack1",
        skill_id / 10_000
    );
    let Some(node) = archive
        .root()
        .resolve(&path)
        .map_err(|error| error.to_string())?
    else {
        return Ok(Vec::new());
    };
    append_summon_frames_from_node(sprites, &node, &format!("skill:{path}"), cache)
}

fn append_summon_projectile_animation(
    sprites: &mut Vec<DecodedSprite>,
    archive: &NxArchive,
    skill_id: i32,
    cache: &mut MapArtCache,
) -> Result<Vec<ProjectileFrameAsset>, String> {
    let path = format!("{:03}.img/skill/{skill_id:07}/summon/attack1/info/ball", skill_id / 10_000);
    let Some(node) = archive.root().resolve(&path).map_err(|error| error.to_string())? else {
        return Ok(Vec::new());
    };
    append_animation_frames_from_node_at(sprites, &node, &format!("summon-ball:{path}"), 0.0, 0.0, cache)
}

fn append_shadow_partner_animations(
    sprites: &mut Vec<DecodedSprite>,
    skill_archive: &NxArchive,
    character_archive: &NxArchive,
    look: &openstory_protocol::CharacterLook,
    skill_id: i32,
    cache: &mut MapArtCache,
) -> Result<HashMap<AvatarMotion, Vec<ProjectileFrameAsset>>, String> {
    let skill_path = format!("{:03}.img/skill/{skill_id}", skill_id / 10_000);
    let Some(special) = skill_archive
        .root()
        .resolve(&skill_path)
        .map_err(|error| error.to_string())?
        .and_then(|skill| skill.child("special").ok().flatten())
    else {
        return Ok(HashMap::new());
    };
    let two_handed = character_weapon_id(look).is_some_and(is_two_handed_weapon);
    let (stand, walk) = if two_handed {
        ("stand2", "walk2")
    } else {
        ("stand1", "walk1")
    };
    let attack_stances = character_weapon_attack_stances(character_archive, look)?;
    let mut animations = HashMap::new();
    for state in special.children().map_err(|error| error.to_string())? {
        let state_name = state.name().map_err(|error| error.to_string())?;
        let motion = match state_name.as_str() {
            "stand1" | "stand2" if state_name == stand => AvatarMotion::Stand,
            "walk1" | "walk2" if state_name == walk => AvatarMotion::Walk,
            "alert" => AvatarMotion::Alert,
            "prone" => AvatarMotion::Crouch,
            _ => {
                let Some((stance, _)) = attack_stances
                    .iter()
                    .find(|(_, stance_name)| *stance_name == state_name)
                else {
                    continue;
                };
                AvatarMotion::Attack(*stance)
            }
        };
        let frames = append_summon_frames_from_node(
            sprites,
            &state,
            &format!("skill:{skill_path}/special/{state_name}"),
            cache,
        )?;
        if !frames.is_empty() {
            animations.insert(motion, frames);
        }
    }
    Ok(animations)
}

fn append_dragon_animation(
    sprites: &mut Vec<DecodedSprite>,
    archive: &NxArchive,
    job: i16,
    cache: &mut MapArtCache,
) -> Result<Vec<ProjectileFrameAsset>, String> {
    let mob_id = if job >= 2215 {
        9_300_093
    } else if job >= 2213 {
        9_300_092
    } else if job >= 2211 {
        9_300_091
    } else if job >= 2210 {
        9_300_090
    } else {
        9_300_089
    };
    let image_path = format!("{mob_id:07}.img");
    let Some(dragon) = archive
        .root()
        .resolve(&image_path)
        .map_err(|error| error.to_string())?
    else {
        return Ok(Vec::new());
    };

    for state_name in ["stand", "fly", "move"] {
        let Some(state) = dragon
            .child(state_name)
            .map_err(|error| error.to_string())?
        else {
            continue;
        };
        let frames = append_summon_frames_from_node(
            sprites,
            &state,
            &format!("dragon:{image_path}/{state_name}"),
            cache,
        )?;
        if !frames.is_empty() {
            return Ok(frames);
        }
    }
    Ok(Vec::new())
}

fn append_pet_animations(
    sprites: &mut Vec<DecodedSprite>,
    archive: &NxArchive,
    item_id: i32,
    cache: &mut MapArtCache,
) -> Result<HashMap<u8, Vec<ProjectileFrameAsset>>, String> {
    let pet_path = format!("Pet/{item_id}.img");
    let Some(pet) = archive
        .root()
        .resolve(&pet_path)
        .map_err(|error| error.to_string())?
    else {
        return Ok(HashMap::new());
    };
    let mut animations = HashMap::new();
    for (state, state_name) in [
        (0, "move"),
        (1, "stand0"),
        (2, "jump"),
        (3, "alert"),
        (4, "prone"),
        (5, "fly"),
        (6, "hang"),
    ] {
        let Some(source) = pet.child(state_name).map_err(|error| error.to_string())? else {
            continue;
        };
        let frames = append_summon_frames_from_node(
            sprites,
            &source,
            &format!("pet:{pet_path}/{state_name}"),
            cache,
        )?;
        if !frames.is_empty() {
            animations.insert(state, frames);
        }
    }
    Ok(animations)
}

fn append_pet_teleport_effect(
    sprites: &mut Vec<DecodedSprite>,
    archive: &NxArchive,
    cache: &mut MapArtCache,
) -> Result<Vec<ProjectileFrameAsset>, String> {
    let path = "PetEff.img/Basic/Teleport";
    let Some(effect) = archive
        .root()
        .resolve(path)
        .map_err(|error| error.to_string())?
    else {
        return Ok(Vec::new());
    };
    append_summon_frames_from_node(sprites, &effect, path, cache)
}

fn append_pet_equipment_animations(
    sprites: &mut Vec<DecodedSprite>,
    archive: &NxArchive,
    pet_id: i32,
    equipment_id: i32,
    cache: &mut MapArtCache,
) -> Result<PetEquipmentAnimationAssets, String> {
    let path = format!("PetEquip/{equipment_id:08}.img/{pet_id}");
    let Some(equipment) = archive
        .root()
        .resolve(&path)
        .map_err(|error| error.to_string())?
    else {
        return Ok(PetEquipmentAnimationAssets::default());
    };
    let mut animations = PetEquipmentAnimationAssets::default();
    for source in equipment.children().map_err(|error| error.to_string())? {
        let action = source.name().map_err(|error| error.to_string())?;
        if action == "info" {
            continue;
        }
        let frames = append_summon_frames_from_node(
            sprites,
            &source,
            &format!("pet-equip:{path}/{action}"),
            cache,
        )?;
        if frames.is_empty() {
            continue;
        }
        let state = match action.as_str() {
            "move" => Some(0),
            "stand0" | "stand1" => Some(1),
            "jump" => Some(2),
            "alert" => Some(3),
            "prone" => Some(4),
            "fly" => Some(5),
            "hang" => Some(6),
            _ => None,
        };
        if let Some(state) = state {
            animations
                .stances
                .entry(state)
                .or_insert_with(|| frames.clone());
        }
        animations.actions.insert(action, frames);
    }
    Ok(animations)
}

fn append_pet_interaction_animation(
    sprites: &mut Vec<DecodedSprite>,
    archive: &NxArchive,
    item_id: i32,
    feed: bool,
    index: u8,
    success: bool,
    cache: &mut MapArtCache,
) -> Result<Option<(String, Vec<ProjectileFrameAsset>)>, String> {
    let pet_path = format!("Pet/{item_id}.img");
    let Some(pet) = archive
        .root()
        .resolve(&pet_path)
        .map_err(|error| error.to_string())?
    else {
        return Ok(None);
    };
    let group = if feed {
        pet.child("food")
            .map_err(|error| error.to_string())?
            .map(|food| food.child("0"))
            .transpose()
            .map_err(|error| error.to_string())?
            .flatten()
    } else {
        pet.child("interact")
            .map_err(|error| error.to_string())?
            .map(|interactions| interactions.child(&index.to_string()))
            .transpose()
            .map_err(|error| error.to_string())?
            .flatten()
    };
    let Some(group) = group else {
        return Ok(None);
    };
    let result_name = if success { "success" } else { "fail" };
    let alternate_name = if success { "fail" } else { "success" };
    let branch = match group
        .child(result_name)
        .map_err(|error| error.to_string())?
    {
        Some(branch) => Some(branch),
        None => group
            .child(alternate_name)
            .map_err(|error| error.to_string())?,
    };
    let Some(branch) = branch else {
        return Ok(None);
    };
    let Some(first_frame) = branch.child("0").map_err(|error| error.to_string())? else {
        return Ok(None);
    };
    let Some(action) = string_property(&first_frame, "act") else {
        return Ok(None);
    };
    let Some(source) = pet.child(&action).map_err(|error| error.to_string())? else {
        return Ok(None);
    };
    let frames = append_summon_frames_from_node(
        sprites,
        &source,
        &format!("pet:{pet_path}/{action}"),
        cache,
    )?;
    Ok((!frames.is_empty()).then_some((action, frames)))
}

fn append_summon_frames_from_node(
    sprites: &mut Vec<DecodedSprite>,
    node: &openstory_assets::NxNode,
    path: &str,
    cache: &mut MapArtCache,
) -> Result<Vec<ProjectileFrameAsset>, String> {
    append_animation_frames_from_node_at(
        sprites,
        node,
        path,
        512.0,
        GAMEPLAY_CAMERA_CENTER_Y,
        cache,
    )
}

fn append_animation_frames_from_node_at(
    sprites: &mut Vec<DecodedSprite>,
    node: &openstory_assets::NxNode,
    path: &str,
    anchor_x: f32,
    anchor_y: f32,
    cache: &mut MapArtCache,
) -> Result<Vec<ProjectileFrameAsset>, String> {
    let mut frame_nodes = numeric_children(node)?;
    if frame_nodes.is_empty() {
        if node.bitmap().map_err(|error| error.to_string())?.is_some() {
            frame_nodes.push(node.clone());
        } else if let Some(bitmap) = first_bitmap_node(node)? {
            frame_nodes.push(bitmap);
        }
    }
    let mut frames = Vec::new();
    for (index, frame_node) in frame_nodes.into_iter().enumerate() {
        let first_sprite = sprites.len();
        append_map_art_sprite(
            sprites,
            &frame_node,
            &format!("{path}/{index}"),
            anchor_x,
            anchor_y,
            255,
            false,
            cache,
        )?;
        if sprites.len() > first_sprite {
            let delay_ms = integer_property(&frame_node, "delay")
                .and_then(|delay| u16::try_from(delay).ok())
                .filter(|delay| *delay > 0)
                .unwrap_or(100);
            frames.push(ProjectileFrameAsset {
                delay_ms,
                sprites: first_sprite..sprites.len(),
            });
        }
    }
    Ok(frames)
}

fn append_item_aura_animations(
    sprites: &mut Vec<DecodedSprite>,
    archive: &NxArchive,
    item_id: i32,
    cache: &mut MapArtCache,
) -> Result<PersistentItemAuraAsset, String> {
    let path = format!("ItemEff.img/{item_id}");
    let Some(effect) = archive
        .root()
        .resolve(&path)
        .map_err(|error| error.to_string())?
    else {
        return Ok(PersistentItemAuraAsset::default());
    };
    let top = numeric_children(&effect)?;
    let mut aura = PersistentItemAuraAsset::default();
    let Some(first) = top.first() else {
        return Ok(aura);
    };
    if first.bitmap().map_err(|error| error.to_string())?.is_some() {
        aura.front = append_animation_frames_from_node_at(
            sprites,
            &effect,
            &format!("item-aura:{item_id}/flat"),
            512.0,
            GAMEPLAY_CAMERA_CENTER_Y,
            cache,
        )?;
        return Ok(aura);
    }

    let inner = numeric_children(first)?;
    let inner_is_bitmap = inner
        .first()
        .map(|node| node.bitmap().map(|bitmap| bitmap.is_some()))
        .transpose()
        .map_err(|error| error.to_string())?
        .unwrap_or(false);
    if !inner_is_bitmap {
        aura.front = append_animation_frames_from_node_at(
            sprites,
            first,
            &format!("item-aura:{item_id}/fallback"),
            512.0,
            GAMEPLAY_CAMERA_CENTER_Y,
            cache,
        )?;
    } else if top.len() <= 2 {
        if let Some(back) = effect.child("0").map_err(|error| error.to_string())? {
            aura.back = append_animation_frames_from_node_at(
                sprites,
                &back,
                &format!("item-aura:{item_id}/back"),
                512.0,
                GAMEPLAY_CAMERA_CENTER_Y,
                cache,
            )?;
        }
        if let Some(front) = effect.child("1").map_err(|error| error.to_string())? {
            aura.front = append_animation_frames_from_node_at(
                sprites,
                &front,
                &format!("item-aura:{item_id}/front"),
                512.0,
                GAMEPLAY_CAMERA_CENTER_Y,
                cache,
            )?;
        }
    } else {
        for (index, frame) in top.iter().enumerate() {
            let delay_ms = integer_property(frame, "delay")
                .and_then(|delay| u16::try_from(delay).ok())
                .filter(|delay| *delay > 0)
                .unwrap_or(100);
            for (layer_name, target) in [("0", &mut aura.back), ("1", &mut aura.front)] {
                let Some(layer) = frame.child(layer_name).map_err(|error| error.to_string())?
                else {
                    continue;
                };
                if layer.bitmap().map_err(|error| error.to_string())?.is_none() {
                    continue;
                }
                let mut layer_frames = append_animation_frames_from_node_at(
                    sprites,
                    &layer,
                    &format!("item-aura:{item_id}/{layer_name}/{index}"),
                    512.0,
                    GAMEPLAY_CAMERA_CENTER_Y,
                    cache,
                )?;
                for frame in &mut layer_frames {
                    frame.delay_ms = delay_ms;
                }
                target.extend(layer_frames);
            }
        }
    }

    aura.split = !aura.back.is_empty() && !aura.front.is_empty();
    if aura.front.is_empty() {
        aura.front = std::mem::take(&mut aura.back);
        aura.split = false;
    }
    Ok(aura)
}

#[cfg(test)]
fn append_skill_use_effects(
    sprites: &mut Vec<DecodedSprite>,
    archive: &NxArchive,
    skill_id: i32,
    skill_level: u8,
    character_level: u8,
    two_handed: bool,
    cache: &mut MapArtCache,
) -> Result<Vec<CharacterSkillEffectAsset>, String> {
    append_skill_use_effects_with_charge(
        sprites, archive, skill_id, skill_level, character_level, two_handed, None, cache,
    )
}

fn append_skill_use_effects_with_charge(
    sprites: &mut Vec<DecodedSprite>,
    archive: &NxArchive,
    skill_id: i32,
    skill_level: u8,
    character_level: u8,
    two_handed: bool,
    charge_element: Option<u8>,
    cache: &mut MapArtCache,
) -> Result<Vec<CharacterSkillEffectAsset>, String> {
    let skill_path = format!("{:03}.img/skill/{skill_id:07}", skill_id / 10_000);
    let Some(skill) = archive
        .root()
        .resolve(&skill_path)
        .map_err(|error| error.to_string())?
    else {
        return Ok(Vec::new());
    };
    let mut sources = Vec::new();
    if skill_id == 1_211_002
        && let Some(variant) = charge_element.and_then(charged_blow_effect_variant)
        && let Some(effect) = skill
            .resolve(&format!("effect/{variant}"))
            .map_err(|error| error.to_string())?
    {
        sources.push((format!("skill:{skill_path}/effect/{variant}"), effect));
    }
    if let Some(char_levels) = skill
        .child("CharLevel")
        .map_err(|error| error.to_string())?
    {
        let mut levels = numeric_children(&char_levels)?;
        levels.sort_by_key(|node| {
            node.name()
                .ok()
                .and_then(|name| name.parse::<u8>().ok())
                .unwrap_or(u8::MAX)
        });
        let selected = levels
            .iter()
            .filter_map(|node| {
                let required = node.name().ok()?.parse::<u8>().ok()?;
                (required <= character_level).then_some((required, node))
            })
            .max_by_key(|(required, _)| *required)
            .map(|(_, node)| node.clone())
            .or_else(|| levels.first().cloned());
        if let Some(level_node) = selected
            && let Some(effect) = level_node
                .child("effect")
                .map_err(|error| error.to_string())?
        {
            sources.push((format!("skill:{skill_path}/CharLevel/effect"), effect));
        }
    }

    if sources.is_empty()
        && skill
            .child("effect0")
            .map_err(|error| error.to_string())?
            .is_some()
    {
        for index in 0..8 {
            let name = if index == 0 {
                "effect".to_owned()
            } else {
                format!("effect{}", index - 1)
            };
            let Some(effect) = skill.child(&name).map_err(|error| error.to_string())? else {
                break;
            };
            sources.push((format!("skill:{skill_path}/{name}"), effect));
        }
    }

    if sources.is_empty()
        && let Some(effect) = skill.child("effect").map_err(|error| error.to_string())?
    {
        let zero = effect.child("0").map_err(|error| error.to_string())?;
        let zero_is_bitmap = zero
            .as_ref()
            .is_some_and(|node| node.bitmap().is_ok_and(|bitmap| bitmap.is_some()));
        let one = effect.child("1").map_err(|error| error.to_string())?;
        if !zero_is_bitmap && one.is_some() {
            let selected = if two_handed { one } else { zero };
            if let Some(selected) = selected {
                sources.push((format!("skill:{skill_path}/effect/variant"), selected));
            }
        } else {
            sources.push((format!("skill:{skill_path}/effect"), effect));
        }
    }

    // Rapid Fire has no ordinary effect: its muzzle flash and background are
    // authored as separate held-key layers.
    if skill_id == 5_221_004 {
        for name in ["keydown0", "keydown"] {
            if let Some(effect) = skill.child(name).map_err(|error| error.to_string())? {
                sources.push((format!("skill:{skill_path}/{name}"), effect));
            }
        }
    }

    let mut animations = Vec::new();
    for (path, source) in sources {
        let z = integer_property(&source, "z")
            .unwrap_or(0)
            .clamp(i64::from(i8::MIN), i64::from(i8::MAX)) as i8;
        let first_sprite = sprites.len();
        let frames = append_summon_frames_from_node(sprites, &source, &path, cache)?;
        shift_magic_claw_use_effect(sprites, first_sprite, skill_id);
        if !frames.is_empty() {
            animations.push(CharacterSkillEffectAsset { z, frames });
        }
    }
    if animations.is_empty()
        && skill_level > 0
        && let Some(effect) = skill
            .child("level")
            .map_err(|error| error.to_string())?
            .and_then(|levels| levels.child(&skill_level.to_string()).ok().flatten())
            .and_then(|level| level.child("effect").ok().flatten())
    {
        let z = integer_property(&effect, "z")
            .unwrap_or(0)
            .clamp(i64::from(i8::MIN), i64::from(i8::MAX)) as i8;
        let first_sprite = sprites.len();
        let frames = append_summon_frames_from_node(
            sprites,
            &effect,
            &format!("skill:{skill_path}/level/{skill_level}/effect"),
            cache,
        )?;
        shift_magic_claw_use_effect(sprites, first_sprite, skill_id);
        if !frames.is_empty() {
            animations.push(CharacterSkillEffectAsset { z, frames });
        }
    }
    Ok(animations)
}

fn firearm_effect_uses_muzzle(skill_id: i32) -> bool {
    matches!(skill_id, 5_001_003 | 5_210_000 | 5_201_004 | 5_211_004 | 5_211_005)
}

fn align_firearm_use_effect(
    skill_id: i32,
    frames: &[AvatarFrameRuntime],
    stance: u8,
    animations: &mut [CharacterSkillEffectAnimation],
) {
    if !firearm_effect_uses_muzzle(skill_id) { return; }
    let pose_frames = frames.iter()
        .filter(|frame| frame.motion == AvatarMotion::Attack(stance))
        .collect::<Vec<_>>();
    if pose_frames.is_empty() { return; }
    for animation in animations {
        let mut elapsed = Duration::ZERO;
        for frame in &mut animation.frames {
            let mut remaining = elapsed;
            let pose = pose_frames.iter().find(|pose| {
                if remaining < pose.delay { true } else {
                    remaining = remaining.saturating_sub(pose.delay);
                    false
                }
            }).copied().or_else(|| pose_frames.last().copied());
            if let Some((x, y)) = pose.and_then(|pose| pose.gun_muzzle)
                .or_else(|| pose_frames.iter().find_map(|pose| pose.gun_muzzle))
            {
                for (_, rect) in &mut frame.sprites {
                    rect.x += x;
                    rect.y += y;
                }
            }
            elapsed = elapsed.saturating_add(frame.delay);
        }
    }
}

fn charged_blow_effect_variant(element: u8) -> Option<u8> {
    match element.to_ascii_uppercase() {
        b'F' => Some(2),
        b'I' => Some(1),
        b'L' => Some(3),
        b'H' => Some(5),
        _ => None,
    }
}

fn shift_magic_claw_use_effect(sprites: &mut [DecodedSprite], first_sprite: usize, skill_id: i32) {
    const MAGIC_CLAW_REARWARD_OFFSET: f32 = 32.0;
    if skill_id == 2_001_005 {
        for sprite in &mut sprites[first_sprite..] {
            // The NX origin places the yellow slash too far forward. Shifting
            // it in source coordinates moves it back for either facing.
            sprite.rect.x += MAGIC_CLAW_REARWARD_OFFSET;
        }
    }
}

fn append_skill_hit_effects(
    sprites: &mut Vec<DecodedSprite>,
    archive: &NxArchive,
    skill_id: i32,
    skill_level: u8,
    character_level: u8,
    two_handed: bool,
    cache: &mut MapArtCache,
) -> Result<Vec<SkillHitEffectAsset>, String> {
    let skill_path = format!("{:03}.img/skill/{skill_id:07}", skill_id / 10_000);
    let Some(skill) = archive
        .root()
        .resolve(&skill_path)
        .map_err(|error| error.to_string())?
    else {
        return Ok(Vec::new());
    };
    let base_hit = skill.child("hit").map_err(|error| error.to_string())?;
    let has_hand_variant = base_hit
        .as_ref()
        .and_then(|hit| hit.child("1").ok().flatten())
        .is_some();
    let hand = if two_handed && has_hand_variant {
        "1"
    } else {
        "0"
    };

    let mut selected = None;
    // Band of Thieves and Piercing Arrow have indexed impact sequences, not
    // one- and two-handed variants. Selection happens for each target.
    if matches!(skill_id, 4_211_004 | 3_221_001) {
        let mut animations = Vec::new();
        if let Some(hit) = base_hit.as_ref() {
            for index in 0..=5 {
                let Some(source) = hit
                    .child(&index.to_string())
                    .map_err(|error| error.to_string())?
                else {
                    continue;
                };
                let pos = integer_property(&source, "pos")
                    .unwrap_or(0)
                    .clamp(i64::from(i8::MIN), i64::from(i8::MAX)) as i8;
                let z = integer_property(&source, "z")
                    .unwrap_or(0)
                    .clamp(i64::from(i8::MIN), i64::from(i8::MAX)) as i8;
                let frames = append_summon_frames_from_node(
                    sprites,
                    &source,
                    &format!("skill:{skill_path}/hit/{index}"),
                    cache,
                )?;
                if !frames.is_empty() {
                    animations.push(SkillHitEffectAsset { pos, z, frames });
                }
            }
        }
        return Ok(animations);
    }
    if let Some(char_levels) = skill
        .child("CharLevel")
        .map_err(|error| error.to_string())?
    {
        let levels = numeric_children(&char_levels)?;
        let selected_level = levels
            .iter()
            .filter_map(|node| {
                let required = node.name().ok()?.parse::<u8>().ok()?;
                let has_hit = node
                    .child("hit")
                    .ok()?
                    .and_then(|hit| hit.child("0").ok().flatten())
                    .is_some();
                (required <= character_level && has_hit).then_some((required, node))
            })
            .max_by_key(|(required, _)| *required)
            .map(|(_, node)| (*node).clone())
            .or_else(|| {
                levels.iter().find_map(|node| {
                    let has_hit = node
                        .child("hit")
                        .ok()?
                        .and_then(|hit| hit.child("0").ok().flatten())
                        .is_some();
                    has_hit.then(|| node.clone())
                })
            });
        if let Some(level_node) = selected_level {
            let level_name = level_node.name().unwrap_or_default();
            selected = level_node
                .child("hit")
                .map_err(|error| error.to_string())?
                .and_then(|hit| hit.child(hand).ok().flatten())
                .map(|hit| {
                    (
                        format!("skill:{skill_path}/CharLevel/{level_name}/hit/{hand}"),
                        hit,
                    )
                });
        }
    }

    if selected.is_none()
        && let Some(levels) = skill.child("level").map_err(|error| error.to_string())?
        && let Some(level) = levels
            .child(&skill_level.to_string())
            .map_err(|error| error.to_string())?
        && let Some(hit) = level.child("hit").map_err(|error| error.to_string())?
        && let Some(hit) = hit.child("0").map_err(|error| error.to_string())?
    {
        selected = Some((format!("skill:{skill_path}/level/{skill_level}/hit/0"), hit));
    }

    if selected.is_none()
        && let Some(hit) = base_hit
        && let Some(hit) = hit.child(hand).map_err(|error| error.to_string())?
    {
        selected = Some((format!("skill:{skill_path}/hit/{hand}"), hit));
    }

    let Some((path, source)) = selected else {
        return Ok(Vec::new());
    };
    // Arrow Eruption rises from the target's feet, even when its NX hit
    // animation omits the position property (which otherwise means head).
    let pos = if skill_id == 3_211_004 {
        1
    } else {
        integer_property(&source, "pos")
            .unwrap_or(0)
            .clamp(i64::from(i8::MIN), i64::from(i8::MAX)) as i8
    };
    let z = integer_property(&source, "z")
        .unwrap_or(0)
        .clamp(i64::from(i8::MIN), i64::from(i8::MAX)) as i8;
    let frames = append_summon_frames_from_node(sprites, &source, &path, cache)?;
    Ok((!frames.is_empty())
        .then_some(SkillHitEffectAsset { pos, z, frames })
        .into_iter()
        .collect())
}

fn append_skill_projectile_animation(
    sprites: &mut Vec<DecodedSprite>,
    archive: &NxArchive,
    skill_id: i32,
    skill_level: u8,
    cache: &mut MapArtCache,
) -> Result<Option<Vec<ProjectileFrameAsset>>, String> {
    let skill_path = format!("{:03}.img/skill/{skill_id:07}", skill_id / 10_000);
    let Some(skill) = archive
        .root()
        .resolve(&skill_path)
        .map_err(|error| error.to_string())?
    else {
        return Ok(None);
    };
    let levels = skill.child("level").map_err(|error| error.to_string())?;
    let level_balls = levels
        .as_ref()
        .and_then(|levels| levels.child("1").ok().flatten())
        .and_then(|level| level.child("ball").ok().flatten());
    let (source, source_path) = if level_balls.is_some() {
        let selected_ball = levels
            .and_then(|levels| levels.child(&skill_level.to_string()).ok().flatten())
            .and_then(|level| level.child("ball").ok().flatten());
        let Some(ball) = selected_ball else {
            return Ok(Some(Vec::new()));
        };
        (ball, format!("skill:{skill_path}/level/{skill_level}/ball"))
    } else {
        let Some(ball) = skill.child("ball").map_err(|error| error.to_string())? else {
            return Ok(None);
        };
        (ball, format!("skill:{skill_path}/ball"))
    };
    // Projectile sprites are positioned relative to their moving actor at draw
    // time, so keep their art offsets relative to (0, 0), like item bullets.
    let frames = append_animation_frames_from_node_at(
        sprites,
        &source,
        &source_path,
        0.0,
        0.0,
        cache,
    )?;
    Ok(Some(frames))
}

fn is_teleport_skill(skill_id: i32) -> bool {
    matches!(
        skill_id,
        2_101_002 | 2_201_002 | 2_301_001 | 9_001_002 | 9_101_002
    )
}

fn teleport_skill_range(archive: &NxArchive, skill_id: i32, skill_level: u8) -> i16 {
    let path = format!(
        "{:03}.img/skill/{skill_id:07}/level/{}",
        skill_id / 10_000,
        skill_level.max(1)
    );
    let range = archive
        .root()
        .resolve(&path)
        .ok()
        .flatten()
        .and_then(|level| number_property(&level, "range"))
        .filter(|range| range.is_finite() && *range > 0.0)
        .map(|range| range.round().clamp(1.0, f32::from(i16::MAX)) as i16);
    range.unwrap_or(130)
}

fn character_skill_action_name(
    archive: &NxArchive,
    look: &openstory_protocol::CharacterLook,
    skill_id: i32,
    skill_level: u8,
) -> Result<Option<String>, String> {
    let skill_path = format!("{:03}.img/skill/{skill_id:07}", skill_id / 10_000);
    let Some(skill) = archive
        .root()
        .resolve(&skill_path)
        .map_err(|error| error.to_string())?
    else {
        return Ok(None);
    };
    let two_handed = character_weapon_id(look).is_some_and(is_two_handed_weapon);
    let action = skill
        .child("action")
        .map_err(|error| error.to_string())?
        .and_then(|actions| {
            actions
                .child(if two_handed { "1" } else { "0" })
                .ok()
                .flatten()
                .or_else(|| actions.child("0").ok().flatten())
                .and_then(|node| node.value().ok())
                .and_then(|value| match value {
                    NodeValue::String(action) => Some(action),
                    _ => None,
                })
        })
        .or_else(|| {
            skill
                .child("level")
                .ok()
                .flatten()?
                .child(&skill_level.max(1).to_string())
                .ok()
                .flatten()?
                .child("action")
                .ok()
                .flatten()?
                .value()
                .ok()
                .and_then(|value| match value {
                    NodeValue::String(action) => Some(action),
                    _ => None,
                })
        })
        .or_else(|| {
            (skill_id == 5_221_004)
                .then(|| skill.child("prepare").ok().flatten())
                .flatten()
                .and_then(|prepare| string_property(&prepare, "action"))
        });
    Ok(action)
}

fn character_skill_visual_stance(
    archive: &NxArchive,
    look: &openstory_protocol::CharacterLook,
    skill_id: i32,
    skill_level: u8,
) -> Option<u8> {
    let action = character_skill_action_name(archive, look, skill_id, skill_level).ok()?;
    let Some(action) = action else {
        // These Explorer spells omit an action in Skill.nx. Use the shared
        // casting pose, which is also authored for Fire Arrow and similar spells.
        return matches!(skill_id, 2_001_004 | 2_001_005 | 2_201_004 | 2_201_005
            | 2_121_001 | 2_221_001 | 2_321_001 | 2_121_003 | 2_221_003)
            .then(|| magic_action_visual_stance("shoot1"))
            .flatten();
    };
    if let Some(stance) = explorer_action_visual_stance(&action) {
        return Some(stance);
    }
    if character_weapon_id(look).is_some_and(|id| matches!(id / 10_000, 148 | 149)) {
        pirate_action_visual_stance(&action)
    } else {
        // Shared actions such as alert2/3/4 are used by buffs across jobs.
        magic_action_visual_stance(&action)
    }
}

fn character_skill_action_stance(
    archive: &NxArchive,
    character_archive: &NxArchive,
    look: &openstory_protocol::CharacterLook,
    skill_id: i32,
    skill_level: u8,
) -> Result<Option<u8>, String> {
    let skill_path = format!("{:03}.img/skill/{skill_id:07}", skill_id / 10_000);
    let Some(skill) = archive
        .root()
        .resolve(&skill_path)
        .map_err(|error| error.to_string())?
    else {
        return Ok(None);
    };
    let action = character_skill_action_name(archive, look, skill_id, skill_level)?;
    if skill_id == 4_211_004 && action.is_none() {
        return Ok(None);
    }
    let stances = character_weapon_attack_stances(character_archive, look)?;
    let action_stance = action.as_deref().and_then(|action| {
        stances
            .iter()
            .find_map(|(stance, name)| (*name == action).then_some(*stance))
    });
    if action_stance.is_some() {
        return Ok(action_stance);
    }
    let level_node = skill
        .child("level")
        .map_err(|error| error.to_string())?
        .and_then(|levels| levels.child(&skill_level.max(1).to_string()).ok().flatten());
    let attack_count = level_node
        .as_ref()
        .and_then(|node| integer_property(node, "attackCount"))
        .unwrap_or(0);
    Ok((is_known_attack_skill(skill_id) || attack_count > 0)
        .then(|| stances.first().map(|(stance, _)| *stance))
        .flatten())
}

fn attack_hit_delays(
    character_archive: &NxArchive,
    skill_archive: &NxArchive,
    look: &openstory_protocol::CharacterLook,
    skill_id: i32,
    skill_level: u8,
    stance: u8,
    attack_speed: i8,
    speed_override: Option<f64>,
    hit_count: usize,
) -> Vec<Duration> {
    let action = character_skill_action_name(skill_archive, look, skill_id, skill_level)
        .ok()
        .flatten();
    let mut hit_delays_ms = if let Some(action) = action {
        body_action_hit_delays_ms(character_archive, &action).unwrap_or_default()
    } else {
        vec![
            afterimage_hit_delay_ms(
                character_archive,
                skill_archive,
                look,
                skill_id,
                stance,
            )
            .unwrap_or(0);
            hit_count
        ]
    };
    // Multi-hit skills can share one animation hit frame. Separate those hits
    // so their projectiles and impact sounds don't overlap.
    if skill_id > 0 && hit_count > 1 {
        const HIT_SEPARATION_MS: u32 = 90;
        if hit_delays_ms.is_empty() {
            hit_delays_ms.push(0);
        }
        for index in 1..hit_count {
            let previous = hit_delays_ms[index - 1];
            let candidate = hit_delays_ms.get(index).copied().unwrap_or(0);
            let delay = candidate.max(previous.saturating_add(HIT_SEPARATION_MS));
            if index < hit_delays_ms.len() {
                hit_delays_ms[index] = delay;
            } else {
                hit_delays_ms.push(delay);
            }
        }
    }
    let real_speed = speed_override.unwrap_or_else(|| (1.7 - f64::from(attack_speed) / 10.0).max(0.01));
    (0..hit_count)
        .map(|index| {
            let delay_ms = hit_delays_ms.get(index).copied().unwrap_or(0);
            Duration::from_millis((f64::from(delay_ms) / real_speed).max(0.0) as u64)
        })
        .collect()
}

fn body_action_hit_delays_ms(archive: &NxArchive, action: &str) -> Option<Vec<u32>> {
    let action_path = format!("00002000.img/{action}");
    let action_node = archive.root().resolve(&action_path).ok().flatten()?;
    let frames = numeric_children(&action_node).ok()?;
    let mut elapsed_ms = 0_u32;
    let mut hits = Vec::new();
    for frame in frames {
        if string_property(&frame, "action").is_none() {
            continue;
        }
        let signed_delay = integer_property(&frame, "delay").unwrap_or(0);
        let signed_delay = if signed_delay == 0 {
            100
        } else {
            signed_delay
        };
        if signed_delay > 0 {
            hits.push(elapsed_ms);
        }
        elapsed_ms = elapsed_ms.saturating_add(
            u32::try_from(signed_delay.unsigned_abs()).unwrap_or(u32::MAX),
        );
    }
    Some(hits)
}

/// Resolves custom and fallback NX afterimages for one weapon attack stance.
fn weapon_afterimage_candidates(
    archive: &NxArchive,
    look: &openstory_protocol::CharacterLook,
    stance_name: &str,
) -> Vec<(String, openstory_assets::NxNode)> {
    let Some(weapon_id) = character_weapon_id(look) else {
        return Vec::new();
    };
    let weapon_type = weapon_id / 10_000;
    let weapon_info = archive
        .root()
        .resolve(&format!("Weapon/0{weapon_id}.img/info"))
        .ok()
        .flatten();
    let custom_afterimage = weapon_info
        .as_ref()
        .and_then(|info| string_property(info, "afterImage"))
        .filter(|name| !name.is_empty());
    let default_afterimage = default_weapon_afterimage(weapon_type);
    let mut afterimage_names = Vec::with_capacity(2);
    if let Some(name) = custom_afterimage.as_deref() {
        afterimage_names.push(name);
    }
    if !afterimage_names.contains(&default_afterimage) {
        afterimage_names.push(default_afterimage);
    }
    let weapon_level = weapon_info
        .as_ref()
        .and_then(|info| integer_property(info, "reqLevel"))
        .unwrap_or(0)
        .max(0)
        / 10;
    let levels = if weapon_level == 0 {
        vec![0]
    } else {
        vec![weapon_level, 0]
    };

    let mut candidates = Vec::new();
    for level in levels {
        for afterimage_name in &afterimage_names {
            let path = format!("Afterimage/{afterimage_name}.img/{level}/{stance_name}");
            if let Some(node) = archive.root().resolve(&path).ok().flatten() {
                candidates.push((path, node));
            }
        }
    }
    candidates
}

/// Mirrors the legacy regular close attack range selected from the weapon's afterimage.
fn normal_weapon_attack_range(
    character_archive: &NxArchive,
    look: &openstory_protocol::CharacterLook,
    stance: u8,
) -> Option<[i16; 4]> {
    let stance_name = attack_stance_name(stance)?;
    weapon_afterimage_candidates(character_archive, look, stance_name)
        .into_iter()
        .find_map(|(_, afterimage)| {
            let read_point = |name: &str| {
                let node = afterimage.child(name).ok().flatten()?;
                match node.value().ok()? {
                    openstory_assets::NodeValue::Vector { x, y } => Some((x, y)),
                    _ => None,
                }
            };
            let (left, top) = read_point("lt")?;
            let (right, bottom) = read_point("rb")?;
            // Some custom weapons point at a blank or incomplete afterimage.
            // Treat its zero-sized rectangle as missing so the type's valid
            // afterimage supplies both a visible swing and usable range.
            if left >= right || top >= bottom {
                return None;
            }
            Some(
                [left, right, top, bottom]
                    .map(|value| value.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16),
            )
        })
}

fn afterimage_hit_delay_ms(
    character_archive: &NxArchive,
    skill_archive: &NxArchive,
    look: &openstory_protocol::CharacterLook,
    skill_id: i32,
    stance: u8,
) -> Option<u32> {
    let weapon_id = character_weapon_id(look)?;
    let weapon_info_path = format!("Weapon/0{weapon_id}.img/info");
    let weapon_info = character_archive
        .root()
        .resolve(&weapon_info_path)
        .ok()
        .flatten();
    let weapon_type = weapon_id / 10_000;
    let afterimage_name = weapon_info
        .as_ref()
        .and_then(|info| string_property(info, "afterImage"))
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| default_weapon_afterimage(weapon_type).to_owned());
    let stance_name = attack_stance_name(stance)?;

    let skill_afterimage = (skill_id > 0)
        .then(|| {
            skill_archive
                .root()
                .resolve(&format!(
                    "{:03}.img/skill/{skill_id:07}/afterimage/{afterimage_name}/{stance_name}",
                    skill_id / 10_000
                ))
                .ok()
                .flatten()
        })
        .flatten();
    let afterimage = skill_afterimage.or_else(|| {
        let weapon_level = weapon_info
            .as_ref()
            .and_then(|info| integer_property(info, "reqLevel"))
            .unwrap_or(0)
            .max(0)
            / 10;
        character_archive
            .root()
            .resolve(&format!(
                "Afterimage/{afterimage_name}.img/{weapon_level}/{stance_name}"
            ))
            .ok()
            .flatten()
    });
    let first_frame = afterimage
        .as_ref()
        .and_then(|node| numeric_children(node).ok())
        .and_then(|frames| {
            frames
                .iter()
                .filter_map(|frame| frame.name().ok()?.parse::<u8>().ok())
                .max()
        })
        .unwrap_or(0);

    let mut delay_ms = 0_u32;
    for frame in 0..first_frame {
        let frame_path = format!("00002000.img/{stance_name}/{frame}");
        let delay = character_archive
            .root()
            .resolve(&frame_path)
            .ok()
            .flatten()
            .and_then(|frame| integer_property(&frame, "delay"))
            .filter(|delay| *delay > 0)
            .unwrap_or(100);
        delay_ms = delay_ms.saturating_add(u32::try_from(delay).unwrap_or(u32::MAX));
    }
    Some(delay_ms)
}

fn attack_stance_name(stance: u8) -> Option<&'static str> {
    Some(match stance {
        8 => "proneStab",
        10 => "shot",
        11 => "shoot1",
        12 => "shoot2",
        13 => "shootF",
        15 => "stabO1",
        16 => "stabO2",
        17 => "stabOF",
        18 => "stabT1",
        19 => "stabT2",
        20 => "stabTF",
        23 => "swingO1",
        24 => "swingO2",
        25 => "swingO3",
        26 => "swingOF",
        27 => "swingP1",
        28 => "swingP2",
        29 => "swingPF",
        30 => "swingT1",
        31 => "swingT2",
        32 => "swingT3",
        33 => "swingTF",
        _ => return None,
    })
}

fn default_weapon_afterimage(weapon_type: i32) -> &'static str {
    match weapon_type {
        130 | 133 | 147 => "swordOL",
        140 => "swordTS",
        131 | 141 => "axe",
        132 | 137 | 138 | 142 => "mace",
        143 => "spear",
        144 => "poleArm",
        145 => "bow",
        146 => "crossBow",
        148 => "knuckle",
        149 => "gun",
        _ => "swordOL",
    }
}

fn append_reactor_frame(
    sprites: &mut Vec<DecodedSprite>,
    node: &openstory_assets::NxNode,
    path: &str,
    cache: &mut MapArtCache,
) -> Result<Option<ReactorFrameAsset>, String> {
    let first_sprite = sprites.len();
    append_map_art_sprite(
        sprites,
        node,
        path,
        512.0,
        GAMEPLAY_CAMERA_CENTER_Y,
        255,
        false,
        cache,
    )?;
    if sprites.len() == first_sprite {
        return Ok(None);
    }
    let delay_ms = integer_property(node, "delay")
        .and_then(|delay| u16::try_from(delay).ok())
        .filter(|delay| *delay > 0)
        .unwrap_or(100);
    Ok(Some(ReactorFrameAsset {
        delay_ms,
        sprites: first_sprite..sprites.len(),
    }))
}

fn append_reactor_animations(
    sprites: &mut Vec<DecodedSprite>,
    archive: &NxArchive,
    reactor_id: i32,
    cache: &mut MapArtCache,
) -> Result<ReactorArtAssets, String> {
    let mut image_path = format!("{reactor_id:07}.img");
    let mut visited = HashSet::new();
    let reactor = loop {
        if !visited.insert(image_path.clone()) || visited.len() > 32 {
            return Err(format!("cyclic or excessively deep reactor link at {image_path:?}"));
        }
        let reactor = archive.root().resolve(&image_path)
            .map_err(|error| error.to_string())?
            .ok_or_else(|| format!("reactor node {image_path:?} was not found"))?;
        let link = reactor.child("info").map_err(|error| error.to_string())?
            .and_then(|info| string_property(&info, "link"));
        let Some(link) = link.filter(|link| !link.is_empty()) else { break reactor };
        let linked_id = link.parse::<i32>().ok().filter(|id| (0..=9_999_999).contains(id))
            .ok_or_else(|| format!("invalid reactor link {link:?} in {image_path:?}"))?;
        image_path = format!("{linked_id:07}.img");
    };
    let mut states = numeric_children(&reactor)?;
    states.sort_by_key(|state| {
        state
            .name()
            .ok()
            .and_then(|name| name.parse::<i8>().ok())
            .unwrap_or(i8::MAX)
    });
    let mut hittable = false;
    for state in &states {
        if state
            .child("event")
            .map_err(|error| error.to_string())?
            .is_some()
        {
            hittable = true;
            break;
        }
    }

    let idle_state = reactor
        .child("0")
        .map_err(|error| error.to_string())?
        .ok_or_else(|| format!("reactor {reactor_id} has no idle state"))?;
    let mut idle_nodes = numeric_children(&idle_state)?;
    if idle_nodes.is_empty() {
        idle_nodes.push(idle_state);
    }
    let idle = idle_nodes
        .first()
        .ok_or_else(|| format!("reactor {reactor_id} has no idle frame node"))?;
    let idle = append_reactor_frame(sprites, idle, &format!("reactor:{image_path}/0/0"), cache)?
        .ok_or_else(|| format!("reactor {reactor_id} has no drawable idle frame"))?;

    let mut state_frames = HashMap::new();
    let mut hits = HashMap::new();
    for state in states {
        let Some(state_id) = state
            .name()
            .map_err(|error| error.to_string())?
            .parse::<i8>()
            .ok()
        else {
            continue;
        };
        if reactor_id == HELIOS_TOWER_ELEVATOR_REACTOR_ID
            && state_id != 0
            && let Some(node) = state.child("0").map_err(|error| error.to_string())?
            && let Some(frame) = append_reactor_frame(
                sprites,
                &node,
                &format!("reactor:{image_path}/{state_id}/0"),
                cache,
            )?
        {
            state_frames.insert(state_id, frame);
        }
        let Some(hit) = state.child("hit").map_err(|error| error.to_string())? else {
            continue;
        };
        let mut frame_nodes = numeric_children(&hit)?;
        if frame_nodes.is_empty() {
            frame_nodes.push(hit);
        }
        let mut frames = Vec::new();
        for (index, frame_node) in frame_nodes.iter().enumerate() {
            if let Some(frame) = append_reactor_frame(
                sprites,
                frame_node,
                &format!("reactor:{image_path}/{state_id}/hit/{index}"),
                cache,
            )? {
                frames.push(frame);
            }
        }
        if !frames.is_empty() {
            hits.insert(state_id, frames);
        }
    }
    Ok(ReactorArtAssets {
        idle,
        state_frames,
        hits,
        hittable,
    })
}

fn append_drop_icons(
    sprites: &mut Vec<DecodedSprite>,
    item_archive: &NxArchive,
    character_archive: &NxArchive,
    drop: openstory_protocol::MapDropSpawn,
    cache: &mut MapArtCache,
) -> Result<Vec<DropFrameAsset>, String> {
    let (archive, path) = if drop.meso {
        let icon = if drop.item_id > 999 {
            3
        } else if drop.item_id > 99 {
            2
        } else if drop.item_id > 49 {
            1
        } else {
            0
        };
        (
            item_archive,
            format!("Special/0900.img/0900000{icon}/iconRaw"),
        )
    } else {
        let item_id = drop.item_id;
        if item_id <= 0 {
            return Err(format!("invalid drop item id {item_id}"));
        }
        let item_file = format!("0{item_id}.img");
        let item_node = format!("0{item_id}");
        let item_prefix = item_id / 10_000;
        match item_id / 1_000_000 {
            1 => {
                let category = match item_prefix - 100 {
                    0 => "Cap",
                    1..=3 | 12..=14 => "Accessory",
                    4 => "Coat",
                    5 => "Longcoat",
                    6 => "Pants",
                    7 => "Shoes",
                    8 => "Glove",
                    9 => "Shield",
                    10 => "Cape",
                    11 => "Ring",
                    30..=70 => "Weapon",
                    _ => return Err(format!("unsupported equipment drop id {item_id}")),
                };
                (
                    character_archive,
                    format!("{category}/{item_file}/info/iconRaw"),
                )
            }
            2 => (
                item_archive,
                format!("Consume/0{item_prefix}.img/{item_node}/info/iconRaw"),
            ),
            3 => (
                item_archive,
                format!("Install/0{item_prefix}.img/{item_node}/info/iconRaw"),
            ),
            4 => (
                item_archive,
                format!("Etc/0{item_prefix}.img/{item_node}/info/iconRaw"),
            ),
            5 if item_prefix == 500 => (item_archive, format!("Pet/{item_id}.img/info/iconRaw")),
            5 => (
                item_archive,
                format!("Cash/0{item_prefix}.img/{item_node}/info/iconRaw"),
            ),
            _ => return Err(format!("unsupported drop item id {item_id}")),
        }
    };
    let icon = archive
        .root()
        .resolve(&path)
        .map_err(|error| error.to_string())?
        .ok_or_else(|| format!("drop icon {path:?} was not found"))?;
    let mut frame_nodes = numeric_children(&icon)?;
    if frame_nodes.is_empty() {
        frame_nodes.push(icon);
    }
    let mut frames = Vec::new();
    for (frame_number, frame_node) in frame_nodes.iter().enumerate() {
        let sprite_index = sprites.len();
        append_map_art_sprite(
            sprites,
            frame_node,
            &format!("drop:{path}/{frame_number}"),
            512.0,
            GAMEPLAY_CAMERA_CENTER_Y,
            255,
            false,
            cache,
        )?;
        if sprites.len() > sprite_index {
            let delay_ms = integer_property(frame_node, "delay")
                .and_then(|delay| u16::try_from(delay).ok())
                .filter(|delay| *delay > 0)
                .unwrap_or(100);
            frames.push(DropFrameAsset {
                delay_ms,
                sprite_index,
            });
        }
    }
    Ok(frames)
}

fn chair_ground_offset(
    frame: &openstory_assets::NxNode,
) -> Result<Option<((f32, f32), f32)>, String> {
    let Some(art) = first_bitmap_node(frame)? else {
        return Ok(None);
    };
    let bitmap = art
        .bitmap()
        .map_err(|error| error.to_string())?
        .ok_or_else(|| "chair frame has no bitmap".to_owned())?;
    let width = f32::from(bitmap.width());
    let height = f32::from(bitmap.height());
    let origin = vector_path(&art, "origin").unwrap_or((0.0, 0.0));
    Ok(Some(((origin.0 - width / 2.0, origin.1 - height), height)))
}

fn append_chair_animation(
    sprites: &mut Vec<DecodedSprite>,
    source: Option<&openstory_assets::NxNode>,
    item_id: i32,
    part_name: &str,
    offset: (f32, f32),
    cache: &mut MapArtCache,
) -> Result<Vec<ProjectileFrameAsset>, String> {
    let Some(source) = source else {
        return Ok(Vec::new());
    };
    let mut frame_nodes = numeric_children(source)?;
    if frame_nodes.is_empty() {
        frame_nodes.push(source.clone());
    }
    let mut frames = Vec::new();
    for (index, frame) in frame_nodes.iter().enumerate() {
        let first_sprite = sprites.len();
        append_map_art_sprite(
            sprites,
            frame,
            &format!("chair:{item_id}/{part_name}/{index}"),
            512.0 + offset.0,
            GAMEPLAY_CAMERA_CENTER_Y + offset.1,
            255,
            false,
            cache,
        )?;
        if sprites.len() > first_sprite {
            let delay_ms = integer_property(frame, "delay")
                .and_then(|delay| u16::try_from(delay).ok())
                .filter(|delay| *delay > 0)
                .unwrap_or(100);
            frames.push(ProjectileFrameAsset {
                delay_ms,
                sprites: first_sprite..sprites.len(),
            });
        }
    }
    Ok(frames)
}

fn append_local_chair(
    sprites: &mut Vec<DecodedSprite>,
    archive: &NxArchive,
    item_id: i32,
    cache: &mut MapArtCache,
) -> Result<LocalChairAsset, String> {
    let item_prefix = item_id / 10_000;
    let path = format!("Install/0{item_prefix}.img/0{item_id}");
    let item = archive
        .root()
        .resolve(&path)
        .map_err(|error| error.to_string())?
        .ok_or_else(|| format!("chair item {path:?} was not found"))?;
    let info = item.child("info").map_err(|error| error.to_string())?;
    let behind = item.child("effect").map_err(|error| error.to_string())?;
    let front = item.child("effect2").map_err(|error| error.to_string())?;
    let auto_fit = info
        .as_ref()
        .and_then(|info| integer_property(info, "ai"))
        .is_some_and(|value| value != 0);

    let (behind_offset, front_offset, sit_offset_y) = if auto_fit {
        let behind_first = behind
            .as_ref()
            .map(numeric_children)
            .transpose()?
            .and_then(|frames| frames.into_iter().next())
            .or_else(|| behind.clone());
        let (behind_offset, height) = behind_first
            .as_ref()
            .map(chair_ground_offset)
            .transpose()?
            .flatten()
            .unwrap_or(((0.0, 0.0), 0.0));
        let chair_height = height;
        let front_first = front
            .as_ref()
            .map(numeric_children)
            .transpose()?
            .and_then(|frames| frames.into_iter().next())
            .or_else(|| front.clone());
        let front_offset = front_first
            .as_ref()
            .map(chair_ground_offset)
            .transpose()?
            .flatten()
            .map(|(offset, _)| (offset.0, offset.1 - chair_height))
            .unwrap_or((0.0, -chair_height));
        let seat_y = info
            .as_ref()
            .and_then(|info| info.child("seat").ok().flatten())
            .and_then(|seat| integer_property(&seat, "y"))
            .map(|y| y as f32);
        let sit_offset_y = if chair_height > 0.0 {
            seat_y.map_or(-(chair_height / 2.0), |seat_y| seat_y - chair_height) + 12.0
        } else {
            0.0
        };
        (behind_offset, front_offset, sit_offset_y)
    } else {
        let behind_offset = behind
            .as_ref()
            .and_then(|effect| vector_path(effect, "pos"))
            .unwrap_or((0.0, 0.0));
        let front_offset = front
            .as_ref()
            .and_then(|effect| vector_path(effect, "pos"))
            .unwrap_or((0.0, 0.0));
        (
            (behind_offset.0, behind_offset.1 - 50.0),
            (front_offset.0, front_offset.1 - 50.0),
            0.0,
        )
    };

    let behind_frames = append_chair_animation(
        sprites,
        behind.as_ref(),
        item_id,
        "effect",
        behind_offset,
        cache,
    )?;
    let front_frames = append_chair_animation(
        sprites,
        front.as_ref(),
        item_id,
        "effect2",
        front_offset,
        cache,
    )?;
    Ok(LocalChairAsset {
        behind: behind_frames,
        front: front_frames,
        sit_offset_y,
    })
}

fn append_projectile_animation(
    sprites: &mut Vec<DecodedSprite>,
    item_archive: &NxArchive,
    item_id: i32,
    cache: &mut MapArtCache,
) -> Result<Vec<ProjectileFrameAsset>, String> {
    let item_prefix = item_id / 10_000;
    let item_node = format!("0{item_id}");
    let path = format!("Consume/0{item_prefix}.img/{item_node}/bullet");
    let bullet = item_archive
        .root()
        .resolve(&path)
        .map_err(|error| error.to_string())?
        .ok_or_else(|| format!("projectile animation {path:?} was not found"))?;
    let mut frame_nodes = numeric_children(&bullet)?;
    if frame_nodes.is_empty() {
        frame_nodes.push(bullet);
    }

    let mut frames = Vec::new();
    for (index, frame) in frame_nodes.iter().enumerate() {
        let first_sprite = sprites.len();
        append_map_art_sprite(
            sprites,
            frame,
            &format!("projectile:{path}/{index}"),
            0.0,
            0.0,
            255,
            false,
            cache,
        )?;
        if sprites.len() > first_sprite {
            let delay_ms = integer_property(frame, "delay")
                .and_then(|delay| u16::try_from(delay).ok())
                .filter(|delay| *delay > 0)
                .unwrap_or(100);
            frames.push(ProjectileFrameAsset {
                delay_ms,
                sprites: first_sprite..sprites.len(),
            });
        }
    }
    Ok(frames)
}

fn append_mob_animations(
    sprites: &mut Vec<DecodedSprite>,
    archive: &NxArchive,
    mob_id: i32,
    cache: &mut MapArtCache,
) -> Result<
    (
        Vec<MobFrameAsset>,
        bool,
        bool,
        MobTraits,
        HashMap<(u8, u8), (u8, i8)>,
    ),
    String,
> {
    let (mob, resolved_path, info) = resolve_mob_source(archive, mob_id)?;
    let no_flip = info
        .as_ref()
        .and_then(|node| integer_property(node, "noFlip"))
        .unwrap_or(0)
        != 0;
    let faces_right = info
        .as_ref()
        .and_then(|node| integer_property(node, "ai"))
        .unwrap_or(0)
        != 0;
    let has_state_frames = |state: &str| -> Result<bool, String> {
        let Some(node) = mob.child(state).map_err(|error| error.to_string())? else {
            return Ok(false);
        };
        Ok(!numeric_children(&node)?.is_empty())
    };
    let can_fly = has_state_frames("fly")?;
    let can_jump = has_state_frames("jump")?;
    let can_move = can_fly || has_state_frames("move")?;
    let speed = info
        .as_ref()
        .and_then(|node| integer_property(node, "speed"))
        .unwrap_or(0)
        .saturating_add(100) as f64
        * 0.001;
    let fly_speed = info
        .as_ref()
        .and_then(|node| integer_property(node, "flySpeed"))
        .unwrap_or(0)
        .saturating_add(100) as f64
        * 0.0005;
    let traits = MobTraits {
        can_move,
        can_jump,
        can_fly,
        body_attack: info
            .as_ref()
            .and_then(|node| integer_property(node, "bodyAttack"))
            .unwrap_or(0)
            != 0,
        boss: info
            .as_ref()
            .and_then(|node| integer_property(node, "boss"))
            .unwrap_or(0)
            != 0,
        undead: info.as_ref().and_then(|node| integer_property(node, "undead")).unwrap_or(0) != 0,
        invincible: info.as_ref().and_then(|node| integer_property(node,"invincible")).unwrap_or(0) != 0,
        fixed_damage: info.as_ref().and_then(|node| integer_property(node,"fixedDamage").or_else(|| integer_property(node,"fixDamage"))).filter(|damage| *damage > 0).map(|damage| damage.min(999999) as i32),
        only_normal_attack: info.as_ref().and_then(|node| integer_property(node,"onlyNormalAttack")).unwrap_or(0) != 0,
        self_destruct_action: info.as_ref().and_then(|node|node.child("selfDestruction").ok().flatten()).and_then(|node|integer_property(&node,"action")).and_then(|action|i8::try_from(action).ok()),
        no_regen: info.as_ref().and_then(|node| integer_property(node,"noregen")).unwrap_or(0) != 0,
        hide_hp: info.as_ref().is_some_and(|node| integer_property(node,"hideHP").unwrap_or(0) != 0 || integer_property(node,"HPgaugeHide").unwrap_or(0) != 0),
        knockback: info
            .as_ref()
            .and_then(|node| integer_property(node, "pushed"))
            .unwrap_or(0)
            .clamp(0, i32::MAX as i64) as i32,
        speed,
        fly_speed,
        physical_attack: info
            .as_ref()
            .and_then(|node| integer_property(node, "PADamage"))
            .unwrap_or(0)
            .clamp(0, i32::MAX as i64) as i32,
        magic_attack: info
            .as_ref()
            .and_then(|node| integer_property(node, "MADamage"))
            .unwrap_or(0)
            .clamp(0, i32::MAX as i64) as i32,
        weapon_immune: false,
        magic_immune: false,
        elemental_resistances: info.as_ref().and_then(|node| string_property(node, "elemAttr"))
            .map_or([0; 6], |value| parse_mob_elemental_resistances(&value)),
        level: info
            .as_ref()
            .and_then(|node| integer_property(node, "level"))
            .unwrap_or(1)
            .clamp(1, i32::MAX as i64) as i32,
        accuracy: info
            .as_ref()
            .and_then(|node| integer_property(node, "acc"))
            .unwrap_or(0)
            .clamp(0, i32::MAX as i64) as i32,
        physical_defense: info
            .as_ref()
            .and_then(|node| integer_property(node, "PDDamage"))
            .unwrap_or(0)
            .max(0) as f64,
        magic_defense: info
            .as_ref()
            .and_then(|node| integer_property(node, "MDDamage"))
            .unwrap_or(0)
            .max(0) as f64,
        avoid: info
            .as_ref()
            .and_then(|node| integer_property(node, "eva"))
            .unwrap_or(0)
            .max(0) as f64,
    };
    let mut sources = vec![
        (MobMotion::Stand, if can_fly { "fly" } else { "stand" }),
        (MobMotion::Move, if can_fly { "fly" } else { "move" }),
        (MobMotion::Jump, "jump"),
        (MobMotion::Hit, "hit1"),
        (MobMotion::Die, "die1"),
        (MobMotion::Regen, "regen"),
    ]
    .into_iter()
    .map(|(motion, state)| (motion, state.to_owned()))
    .collect::<Vec<_>>();
    for index in 1..=9 {
        sources.push((MobMotion::Attack(index), format!("attack{index}")));
        sources.push((MobMotion::Skill(index), format!("skill{index}")));
    }
    let mut frames = Vec::new();
    for (motion, state) in sources {
        let Some(state_node) = mob.child(&state).map_err(|error| error.to_string())? else {
            continue;
        };
        for frame_node in numeric_children(&state_node)? {
            let frame_name = frame_node.name().map_err(|error| error.to_string())?;
            let head_offset = mob_frame_head_offset(&frame_node)?;
            let first_sprite = sprites.len();
            append_map_art_sprite(
                sprites,
                &frame_node,
                &format!("mob:{resolved_path}/{state}/{frame_name}"),
                512.0,
                GAMEPLAY_CAMERA_CENTER_Y,
                255,
                false,
                cache,
            )?;
            if sprites.len() > first_sprite {
                let delay_ms = integer_property(&frame_node, "delay")
                    .and_then(|delay| u16::try_from(delay).ok())
                    .filter(|delay| *delay > 0)
                    .unwrap_or(100);
                frames.push(MobFrameAsset {
                    motion,
                    delay_ms,
                    head_offset,
                    sprites: first_sprite..sprites.len(),
                });
            }
        }
    }
    let mut skill_actions = HashMap::new();
    if let Some(skill_list) = info
        .as_ref()
        .and_then(|node| node.child("skill").ok().flatten())
    {
        for (index, skill) in numeric_children(&skill_list)?.into_iter().enumerate() {
            let Some(skill_id) =
                integer_property(&skill, "skill").and_then(|value| u8::try_from(value).ok())
            else {
                continue;
            };
            let Some(skill_level) =
                integer_property(&skill, "level").and_then(|value| u8::try_from(value).ok())
            else {
                continue;
            };
            let slot = integer_property(&skill, "action")
                .and_then(|value| u8::try_from(value).ok())
                .filter(|slot| (1..=9).contains(slot))
                .unwrap_or(if index < 9 { index as u8 + 1 } else { 1 });
            // MOVE_MONSTER carries the activity with an additional facing bit;
            // the server shifts it before interpreting skill activities 42..59.
            let action = (42 + (slot as i8 - 1) * 2) * 2;
            skill_actions.insert((skill_id, skill_level), (slot, action));
        }
    }
    Ok((frames, no_flip, faces_right, traits, skill_actions))
}

fn mob_frame_head_offset(frame: &openstory_assets::NxNode) -> Result<Option<(f32, f32)>, String> {
    let art = if frame
        .bitmap()
        .map_err(|error| error.to_string())?
        .is_some()
    {
        frame.clone()
    } else {
        let Some(bitmap_frame) = frame.child("0").map_err(|error| error.to_string())? else {
            return Ok(None);
        };
        if bitmap_frame
            .bitmap()
            .map_err(|error| error.to_string())?
            .is_none()
        {
            return Ok(None);
        }
        bitmap_frame
    };
    let Some(head) = art.child("head").map_err(|error| error.to_string())? else {
        return Ok(None);
    };
    Ok(match head.value().map_err(|error| error.to_string())? {
        openstory_assets::NodeValue::Vector { x, y } => Some((x as f32, y as f32)),
        _ => None,
    })
}


fn resolve_mob_source(archive: &NxArchive, mob_id: i32) -> Result<(openstory_assets::NxNode, String, Option<openstory_assets::NxNode>), String> {
    let mut path = format!("{mob_id:07}.img");
    let mut seen = HashSet::new();
    let mut original_info = None;
    loop {
        if !seen.insert(path.clone()) || seen.len() > 32 { return Err(format!("cyclic or deep monster link at {path}")); }
        let mob = archive.root().resolve(&path).map_err(|e| e.to_string())?.ok_or_else(|| format!("missing monster {path}"))?;
        let info = mob.child("info").map_err(|e| e.to_string())?;
        if original_info.is_none() { original_info = info.clone(); }
        let link = info.as_ref().and_then(|info| string_property(info,"link")).filter(|link| !link.is_empty());
        if let Some(link) = link { path = format!("{link}.img"); } else { return Ok((mob,path,original_info)); }
    }
}
