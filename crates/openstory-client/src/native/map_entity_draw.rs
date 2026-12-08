fn append_death_art_draws<'a>(
    art: &LocalDeathArtRuntime,
    offset_x: f32,
    offset_y: f32,
    facing_left: bool,
    textures: &'a [GpuTexture],
    draws: &mut Vec<SpriteDraw<'a>>,
) {
    let tomb_sprites = if art.tomb_landed {
        &art.landed_sprites
    } else {
        art.fall_frames
            .get(art.tomb_frame_index)
            .map_or(&art.landed_sprites, |frame| &frame.sprites)
    };
    for (texture_index, rect) in tomb_sprites {
        let Some(texture) = textures.get(*texture_index) else {
            continue;
        };
        draws.push(SpriteDraw {
            texture,
            x: rect.x + offset_x,
            y: rect.y
                + offset_y
                + if art.tomb_landed {
                    0.0
                } else {
                    art.tomb_y_offset
                },
            width: rect.width,
            height: rect.height,
            uv: [0.0, 0.0, 1.0, 1.0],
            tint: [1.0, 1.0, 1.0],
            blend_mode: rect.blend_mode,
            flip_x: false,
            opacity: 1.0,
        });
    }
    let ghost_bob = (art.ghost_ticks as f32 / 45.0).sin() * 5.0;
    if let Some(frame) = art.ghost_frames.get(art.ghost_frame_index) {
        for (texture_index, rect) in &frame.sprites {
            let Some(texture) = textures.get(*texture_index) else {
                continue;
            };
            draws.push(SpriteDraw {
                texture,
                x: if facing_left {
                    1024.0 - (rect.x + rect.width) + offset_x
                } else {
                    rect.x + offset_x
                },
                y: rect.y + offset_y + ghost_bob,
                width: rect.width,
                height: rect.height,
                uv: [0.0, 0.0, 1.0, 1.0],
                tint: [1.0, 1.0, 1.0],
                blend_mode: rect.blend_mode,
                flip_x: facing_left,
                opacity: 1.0,
            });
        }
    }
}

fn append_chalkboard_draw<'a>(
    texture: &'a GpuTexture,
    offset_x: f32,
    offset_y: f32,
    draws: &mut Vec<SpriteDraw<'a>>,
) {
    draws.push(SpriteDraw {
        texture,
        x: 512.0 + offset_x - CHALKBOARD_WIDTH as f32 / 2.0,
        y: GAMEPLAY_CAMERA_CENTER_Y + offset_y - 136.0,
        width: CHALKBOARD_WIDTH as f32,
        height: CHALKBOARD_HEIGHT as f32,
        uv: [0.0, 0.0, 1.0, 1.0],
        tint: [1.0, 1.0, 1.0],
        blend_mode: BlendMode::Alpha,
        flip_x: false,
        opacity: 1.0,
    });
}

#[derive(Clone, Copy)]
enum MapActor<'a> {
    Drop(&'a MapDropRuntime),
    Door(&'a MapDoorRuntime),
    Reactor(&'a MapReactorRuntime),
    Summon(&'a MapSummonRuntime),
    Dragon(&'a MapDragonRuntime),
    Pet(&'a MapPetRuntime),
    Mob(&'a MapMobRuntime),
    DetachedMobHitEffect(&'a DetachedMobHitEffect),
    Mist(&'a MapMistRuntime),
    Npc(&'a MapNpcRuntime),
    HiredMerchant(&'a MapHiredMerchantRuntime),
    CharacterSkillEffect(&'a MapCharacterSkillEffect),
    RemotePlayer(i32, &'a RemotePlayerState),
    RemoteDeath(&'a RemotePlayerState, &'a LocalDeathArtRuntime),
    LocalPlayer(&'a AvatarFrameRuntime),
    LocalDeath(&'a LocalDeathArtRuntime),
    Projectile(&'a MapProjectileRuntime),
}

type MapActorDraw<'a> = (f64, u8, i32, MapActor<'a>);

struct MapEntityDrawFrame<'a> {
    layers: [Vec<MapActorDraw<'a>>; 8],
    overlays: Vec<MapActorDraw<'a>>,
}

impl<'a> MapEntityDrawFrame<'a> {
    fn new(scene: &'a MapSceneRuntime, graphics_quality: u8) -> Self {
        let layer_capacity = (scene.drops.len()
            + scene.doors.len()
            + scene.reactors.len()
            + scene.summons.len()
            + scene.dragons.len()
            + scene.pets.len()
            + scene.mobs.len()
            + scene.npcs.len()
            + scene.character_effects.len()
            + scene.remote_players.len()
            + 1)
            .div_ceil(8);
        let mut frame = Self {
            layers: std::array::from_fn(|_| Vec::with_capacity(layer_capacity)),
            overlays: Vec::with_capacity(
                scene.hired_merchants.len() + scene.projectiles.len(),
            ),
        };
        let local_player_layer = if scene.local_ladder.is_some() {
            scene.player.foothold_layer
        } else {
            map_entity_foothold_layer(
                scene,
                scene.player.foothold_id,
                scene.player.x,
                scene.player.y,
            )
        };
        for (&object_id, drop) in &scene.drops {
            if drop.frames.get(drop.frame_index).is_some() {
                let layer = map_entity_foothold_layer(scene, drop.body.foothold_id, drop.x, drop.y);
                frame.push_layer(layer, (drop.y, 0, object_id, MapActor::Drop(drop)));
            }
        }
        for (&object_id, reactor) in &scene.reactors {
            frame.push_layer(
                reactor.foothold_layer,
                (reactor.y, 1, object_id, MapActor::Reactor(reactor)),
            );
        }
        for (&object_id, door) in &scene.doors {
            if scene.door_frames.get(door.frame_index).is_some() {
                frame.push_layer(7, (door.y, 5, object_id, MapActor::Door(door)));
            }
        }
        for (&object_id, summon) in &scene.summons {
            if summon.active_frames().get(summon.frame_index).is_some() {
                let layer = map_entity_foothold_layer(
                    scene,
                    summon.body.foothold_id,
                    summon.x,
                    summon.y,
                );
                frame.push_layer(layer, (summon.y, 2, object_id, MapActor::Summon(summon)));
            }
        }
        for (&owner_id, dragon) in &scene.dragons {
            if dragon.frames.get(dragon.frame_index).is_some() {
                let layer = map_entity_foothold_layer(
                    scene,
                    dragon.body.foothold_id,
                    dragon.x,
                    dragon.y,
                );
                frame.push_layer(layer, (dragon.y, 2, owner_id, MapActor::Dragon(dragon)));
            }
        }
        for (&(owner_id, slot), pet) in &scene.pets {
            let local_pet_on_ladder = scene.local_ladder.is_some()
                && !scene.remote_players.contains_key(&owner_id);
            let layer = if local_pet_on_ladder {
                local_player_layer
            } else {
                map_entity_foothold_layer(scene, pet.body.foothold_id, pet.x, pet.y)
            };
            if pet.frames().get(pet.frame_index()).is_some() {
                let (sort_priority, sort_id) = if local_pet_on_ladder {
                    (6, i32::MAX - 3 + i32::from(slot))
                } else {
                    (
                        3,
                        owner_id.saturating_mul(3).saturating_add(i32::from(slot)),
                    )
                };
                frame.push_layer(
                    layer,
                    (pet.y, sort_priority, sort_id, MapActor::Pet(pet)),
                );
            }
        }
        for (&object_id, mob) in &scene.mobs {
            if mob
                .animations
                .get(&mob.motion)
                .and_then(|frames| frames.get(mob.frame_index))
                .is_some()
            {
                let layer =
                    map_entity_foothold_layer(scene, mob.body.foothold_id, mob.x, mob.y);
                frame.push_layer(layer, (mob.y, 3, object_id, MapActor::Mob(mob)));
            }
        }
        for effect in &scene.detached_mob_hit_effects {
            if effect.effect.remaining.is_zero() {
                let layer =
                    map_entity_foothold_layer(scene, effect.foothold_id, effect.x, effect.y);
                let priority = if effect.effect.z < 0 { 2 } else { 4 };
                frame.push_layer(
                    layer,
                    (
                        effect.y,
                        priority,
                        effect.object_id,
                        MapActor::DetachedMobHitEffect(effect),
                    ),
                );
            }
        }
        for (&object_id, npc) in &scene.npcs {
            if npc.imitated_look_sprites.is_some() || npc.frames().get(npc.frame_index).is_some() {
                let layer = map_entity_foothold_layer(scene, npc.foothold, npc.x, npc.y);
                frame.push_layer(layer, (npc.y, 4, object_id, MapActor::Npc(npc)));
            }
        }
        if graphics_quality > 25 {
            for (&object_id, mist) in &scene.mists {
                let spawn = &mist.spawn;
                if spawn.right <= spawn.left || spawn.bottom <= spawn.top {
                    continue;
                }
                let layer = map_entity_foothold_layer(
                    scene,
                    0,
                    (f64::from(spawn.left) + f64::from(spawn.right)) / 2.0,
                    f64::from(spawn.bottom),
                );
                let y = (f64::from(spawn.top) + f64::from(spawn.bottom)) / 2.0;
                frame.push_layer(layer, (y, 5, object_id, MapActor::Mist(mist)));
            }
        }
        for (&owner_id, merchant) in &scene.hired_merchants {
            frame.overlays.push((
                merchant.y,
                4,
                owner_id,
                MapActor::HiredMerchant(merchant),
            ));
        }
        for (index, effect) in scene.character_effects.iter().enumerate() {
            let (actor_y, foothold, actor_x) = if let Some((x, y)) = effect.point_position {
                (Some(y), 0, x)
            } else {
                effect.character_id.map_or(
                    (
                        Some(scene.player.y),
                        scene.player.foothold_id,
                        scene.player.x,
                    ),
                    |character_id| {
                        scene
                            .remote_players
                            .get(&character_id)
                            .map_or((None, 0, 0.0), |player| {
                                (Some(player.y), player.foothold, player.x)
                            })
                    },
                )
            };
            let layer = if effect.point_position.is_some() {
                7
            } else {
                map_entity_foothold_layer(scene, foothold, actor_x, actor_y.unwrap_or(0.0))
            };
            if let Some(actor_y) = actor_y
                && effect.frames.get(effect.frame_index).is_some()
            {
                frame.push_layer(
                    layer,
                    (
                        actor_y,
                        if effect.point_position.is_some() || effect.z < 0 {
                            5
                        } else {
                            7
                        },
                        index as i32,
                        MapActor::CharacterSkillEffect(effect),
                    ),
                );
            }
        }
        for (&character_id, player) in &scene.remote_players {
            let layer = map_entity_foothold_layer(scene, player.foothold, player.x, player.y);
            if player.dead
                && let Some(art) = player.death_art.as_ref()
            {
                frame.push_layer(
                    layer,
                    (
                        player.y,
                        6,
                        character_id,
                        MapActor::RemoteDeath(player, art),
                    ),
                );
            } else if player
                .active_avatar_frame
                .and_then(|index| player.avatar_frames.get(index))
                .is_some()
            {
                frame.push_layer(
                    layer,
                    (player.y, 6, character_id, MapActor::RemotePlayer(character_id, player)),
                );
            }
        }
        if let Some(death_art) = scene.local_death_art.as_ref() {
            frame.push_layer(
                local_player_layer,
                (scene.player.y, 6, 0, MapActor::LocalDeath(death_art)),
            );
        } else if let Some(avatar_frame) = scene
            .active_avatar_frame
            .and_then(|index| scene.avatar_frames.get(index))
        {
            frame.push_layer(
                local_player_layer,
                (scene.player.y, 6, 0, MapActor::LocalPlayer(avatar_frame)),
            );
        }
        for (index, projectile) in scene.projectiles.iter().enumerate() {
            if projectile.launch_delay.is_zero()
                && projectile.frames.get(projectile.frame_index).is_some()
            {
                frame.overlays.push((
                    projectile.y,
                    8,
                    index as i32,
                    MapActor::Projectile(projectile),
                ));
            }
        }
        for actors in &mut frame.layers {
            actors.sort_by(sort_map_actor_draws);
        }
        frame.overlays.sort_by(sort_map_actor_draws);
        frame
    }

    fn push_layer(&mut self, layer: u8, actor: MapActorDraw<'a>) {
        if let Some(actors) = self.layers.get_mut(usize::from(layer)) {
            actors.push(actor);
        }
    }

    fn actors(&self, pass: MapEntityDrawPass) -> &[MapActorDraw<'a>] {
        match pass {
            MapEntityDrawPass::Layer(layer) => self
                .layers
                .get(usize::from(layer))
                .map_or(&[], Vec::as_slice),
            MapEntityDrawPass::Overlays => &self.overlays,
        }
    }
}

fn sort_map_actor_draws(left: &MapActorDraw<'_>, right: &MapActorDraw<'_>) -> std::cmp::Ordering {
    left.0
        .total_cmp(&right.0)
        .then_with(|| left.1.cmp(&right.1))
        .then_with(|| left.2.cmp(&right.2))
}

fn append_map_entity_draws<'a>(
    scene: &MapSceneRuntime,
    active_buffs: &CharacterBuffs,
    textures: &'a [GpuTexture],
    solid_textures: &'a [GpuTexture],
    maple_tv_idle_texture: Option<&'a GpuTexture>,
    maple_tv_ad_texture: Option<&'a GpuTexture>,
    maple_tv_theme_frames: [Option<&'a MapleTvAnimationFrame>; 2],
    maple_tv_text_texture: Option<&'a GpuTexture>,
    maple_tv_broadcast: Option<&MapleTvBroadcastRuntime>,
    damage_texture: Option<&'a GpuTexture>,
    speech_textures: &'a HashMap<i32, GpuTexture>,
    chalkboard_textures: &'a HashMap<i32, GpuTexture>,
    pet_speech_textures: &'a HashMap<(i32, u8), GpuTexture>,
    local_speech_texture: Option<&'a GpuTexture>,
    local_chalkboard_texture: Option<&'a GpuTexture>,
    damage_glyphs: &[DamageGlyph],
    effect_budget: &mut usize,
    pass: MapEntityDrawPass,
    actor_frame: &MapEntityDrawFrame<'_>,
    draws: &mut Vec<SpriteDraw<'a>>,
) {
    let actor_draw_start = draws.len();
    let actors = actor_frame.actors(pass);
    for (_, _, object_id, actor) in actors.iter().copied() {
        match actor {
            MapActor::Drop(drop) => {
                let Some(frame) = drop.frames.get(drop.frame_index) else {
                    continue;
                };
                let (texture_index, rect) = frame.sprite;
                let Some(texture) = textures.get(texture_index) else {
                    continue;
                };
                let opacity = match &drop.motion {
                    DropMotion::PickedUp { elapsed, .. } => {
                        (1.0 - elapsed.as_secs_f32() / 0.384).clamp(0.0, 1.0)
                    }
                    _ => 1.0,
                };
                draws.push(SpriteDraw {
                    texture,
                    x: rect.x + (drop.x - scene.player.x) as f32,
                    y: rect.y + (drop.y - scene.player.y) as f32,
                    width: rect.width,
                    height: rect.height,
                    uv: [0.0, 0.0, 1.0, 1.0],
                    tint: [1.0, 1.0, 1.0],
                    blend_mode: rect.blend_mode,
                    flip_x: false,
                    opacity,
                });
            }
            MapActor::Door(door) => {
                let Some(frame) = scene.door_frames.get(door.frame_index) else {
                    continue;
                };
                let offset_x = (door.x - scene.player.x) as f32;
                let offset_y = (door.y - scene.player.y) as f32;
                for (texture_index, rect) in &frame.sprites {
                    let Some(texture) = textures.get(*texture_index) else {
                        continue;
                    };
                    draws.push(SpriteDraw {
                        texture,
                        x: rect.x + offset_x,
                        y: rect.y + offset_y,
                        width: rect.width,
                        height: rect.height,
                        uv: [0.0, 0.0, 1.0, 1.0],
                        tint: [1.0, 1.0, 1.0],
                        blend_mode: rect.blend_mode,
                        flip_x: false,
                        opacity: 1.0,
                    });
                }
            }
            MapActor::Reactor(reactor) => {
                for (texture_index, rect) in reactor.draw_sprites((scene.player.x, scene.player.y)) {
                    let Some(texture) = textures.get(texture_index) else {
                        continue;
                    };
                    draws.push(SpriteDraw {
                        texture,
                        x: rect.x,
                        y: rect.y,
                        width: rect.width,
                        height: rect.height,
                        uv: [0.0, 0.0, 1.0, 1.0],
                        tint: [1.0, 1.0, 1.0],
                        blend_mode: rect.blend_mode,
                        flip_x: false,
                        opacity: 1.0,
                    });
                }
            }
            MapActor::Summon(summon) => {
                let Some(frame) = summon.active_frames().get(summon.frame_index) else {
                    continue;
                };
                let offset_x = (summon.x - scene.player.x) as f32;
                let offset_y = (summon.y - scene.player.y) as f32;
                let flipped = summon.stance & 1 == 0;
                for (texture_index, rect) in &frame.sprites {
                    let Some(texture) = textures.get(*texture_index) else {
                        continue;
                    };
                    draws.push(SpriteDraw {
                        texture,
                        x: if flipped {
                            1024.0 - (rect.x + rect.width) + offset_x
                        } else {
                            rect.x + offset_x
                        },
                        y: rect.y + offset_y,
                        width: rect.width,
                        height: rect.height,
                        uv: [0.0, 0.0, 1.0, 1.0],
                        tint: [1.0, 1.0, 1.0],
                        blend_mode: rect.blend_mode,
                        flip_x: flipped,
                        opacity: 1.0,
                    });
                }
            }
            MapActor::Dragon(dragon) => {
                let Some(frame) = dragon.frames.get(dragon.frame_index) else {
                    continue;
                };
                let offset_x = (dragon.x - scene.player.x) as f32;
                let offset_y = (dragon.y - scene.player.y) as f32;
                for (texture_index, rect) in &frame.sprites {
                    let Some(texture) = textures.get(*texture_index) else {
                        continue;
                    };
                    draws.push(SpriteDraw {
                        texture,
                        x: if dragon.flipped {
                            1024.0 - (rect.x + rect.width) + offset_x
                        } else {
                            rect.x + offset_x
                        },
                        y: rect.y + offset_y,
                        width: rect.width,
                        height: rect.height,
                        uv: [0.0, 0.0, 1.0, 1.0],
                        tint: [1.0, 1.0, 1.0],
                        blend_mode: rect.blend_mode,
                        flip_x: dragon.flipped,
                        opacity: 1.0,
                    });
                }
            }
            MapActor::Pet(pet) => {
                let Some(frame) = pet.frames().get(pet.frame_index()) else {
                    continue;
                };
                let offset_x = (pet.x - scene.player.x) as f32;
                let offset_y = (pet.y - scene.player.y) as f32;
                let flipped = pet.stance & 1 == 1;
                for (texture_index, rect) in &frame.sprites {
                    let Some(texture) = textures.get(*texture_index) else {
                        continue;
                    };
                    draws.push(SpriteDraw {
                        texture,
                        x: if flipped {
                            1024.0 - (rect.x + rect.width) + offset_x
                        } else {
                            rect.x + offset_x
                        },
                        y: rect.y + offset_y,
                        width: rect.width,
                        height: rect.height,
                        uv: [0.0, 0.0, 1.0, 1.0],
                        tint: [1.0, 1.0, 1.0],
                        blend_mode: rect.blend_mode,
                        flip_x: flipped,
                        opacity: 1.0,
                    });
                }
                if let Some(frame) = pet.equipment_frame() {
                    for (texture_index, rect) in &frame.sprites {
                        let Some(texture) = textures.get(*texture_index) else {
                            continue;
                        };
                        draws.push(SpriteDraw {
                            texture,
                            x: if flipped {
                                1024.0 - (rect.x + rect.width) + offset_x
                            } else {
                                rect.x + offset_x
                            },
                            y: rect.y + offset_y,
                            width: rect.width,
                            height: rect.height,
                            uv: [0.0, 0.0, 1.0, 1.0],
                            tint: [1.0, 1.0, 1.0],
                            blend_mode: rect.blend_mode,
                            flip_x: flipped,
                            opacity: 1.0,
                        });
                    }
                }
                if pet.speech_bubble_remaining.is_some()
                    && let Some(texture) = pet_speech_textures.get(&(pet.owner_id, pet.slot))
                {
                    draws.push(SpriteDraw {
                        texture,
                        x: 512.0 + offset_x - SPEECH_BUBBLE_ANCHOR.0 as f32,
                        y: GAMEPLAY_CAMERA_CENTER_Y + offset_y
                            - 48.0
                            - SPEECH_BUBBLE_ANCHOR.1 as f32,
                        width: SPEECH_BUBBLE_WIDTH as f32,
                        height: SPEECH_BUBBLE_HEIGHT as f32,
                        uv: [0.0, 0.0, 1.0, 1.0],
                        tint: [1.0, 1.0, 1.0],
                        blend_mode: BlendMode::Alpha,
                        flip_x: false,
                        opacity: 1.0,
                    });
                }
            }
            MapActor::DetachedMobHitEffect(effect) => {
                append_single_mob_hit_effect_draws(
                    &effect.effect,
                    (effect.x - scene.player.x) as f32,
                    (effect.y - scene.player.y) as f32,
                    textures,
                    draws,
                );
            }
            MapActor::Mob(mob) => {
                if mob.combat.parent_object_id.is_some() { continue; }
                let Some((frame, no_flip, faces_right)) = mob.display_frame()
                else {
                    continue;
                };
                let offset_x = (mob.x - scene.player.x) as f32;
                let offset_y = (mob.y - scene.player.y) as f32;
                let flipped = !no_flip && (mob.server_flip != faces_right);
                let tint = mob.status_tint();
                let opacity = if let Some(remaining) = mob.fade_remaining {
                    (remaining.as_secs_f32() / MOB_FADE_DURATION.as_secs_f32()).clamp(0.0, 1.0)
                } else if let Some(remaining) = mob.fade_in_remaining {
                    (1.0 - remaining.as_secs_f32() / MOB_FADE_DURATION.as_secs_f32())
                        .clamp(0.0, 1.0)
                } else {
                    1.0
                };
                append_mob_hit_effect_draws(mob, scene, textures, false, draws);
                for (texture_index, rect) in &frame.sprites {
                    let Some(texture) = textures.get(*texture_index) else {
                        continue;
                    };
                    let x = if flipped {
                        1024.0 - (rect.x + rect.width) + offset_x
                    } else {
                        rect.x + offset_x
                    };
                    if mob.is_frozen() {
                        draws.push(SpriteDraw {
                            texture,
                            x,
                            y: rect.y + offset_y,
                            width: rect.width,
                            height: rect.height,
                            uv: [0.0, 0.0, 1.0, 1.0],
                            tint: [1.0, 1.0, 1.0],
                            blend_mode: rect.blend_mode,
                            flip_x: flipped,
                            opacity: 1.0,
                        });
                    }
                    draws.push(SpriteDraw {
                        texture,
                        x,
                        y: rect.y + offset_y,
                        width: rect.width,
                        height: rect.height,
                        uv: [0.0, 0.0, 1.0, 1.0],
                        tint,
                        blend_mode: rect.blend_mode,
                        flip_x: flipped,
                        opacity,
                    });
                }
                append_mob_hit_effect_draws(mob, scene, textures, true, draws);
                if scene.homing_target == Some(object_id) && !mob.dying
                    && let Some(marker) = scene.homing_marker.as_ref()
                    && let Some(marker_frame) = marker.frames.get(marker.frame_index)
                {
                    for (texture_index, rect) in &marker_frame.sprites {
                        if let Some(texture) = textures.get(*texture_index) {
                            draws.push(SpriteDraw {
                                texture, x: rect.x + offset_x, y: rect.y + offset_y,
                                width: rect.width, height: rect.height, uv: [0.0, 0.0, 1.0, 1.0],
                                tint: [1.0, 1.0, 1.0], blend_mode: rect.blend_mode,
                                flip_x: false, opacity: 1.0,
                            });
                        }
                    }
                }
                if !mob.dying && !mob.traits.hide_hp && !mob.hp_bar_remaining.is_zero() {
                    if let Some(percent) = mob.hp_percent.filter(|percent| *percent > 0) {
                        let top = frame
                            .sprites
                            .iter()
                            .map(|(_, rect)| rect.y)
                            .fold(f32::INFINITY, f32::min)
                            + offset_y;
                        if top.is_finite() {
                            append_mob_hp_bar(
                                draws,
                                solid_textures,
                                512.0 + offset_x - 25.0,
                                top - 13.0,
                                percent,
                            );
                        }
                    }
                }
                if !mob.dying
                    && !mob.nameplate_remaining.is_zero()
                    && let Some((texture_index, rect)) = mob.nameplate
                    && let Some(texture) = textures.get(texture_index)
                {
                    let sprite_bottom = frame
                        .sprites
                        .iter()
                        .map(|(_, sprite)| sprite.y + sprite.height)
                        .fold(f32::NEG_INFINITY, f32::max);
                    let x = 512.0 + offset_x - rect.width / 2.0;
                    let y = sprite_bottom + offset_y + 2.0;
                    if y.is_finite() {
                        draws.push(SpriteDraw {
                            texture,
                            x: x + 1.0,
                            y: y + 1.0,
                            width: rect.width,
                            height: rect.height,
                            uv: [0.0, 0.0, 1.0, 1.0],
                            tint: [0.0, 0.0, 0.0],
                            blend_mode: BlendMode::Alpha,
                            flip_x: false,
                            opacity,
                        });
                        draws.push(SpriteDraw {
                            texture,
                            x,
                            y,
                            width: rect.width,
                            height: rect.height,
                            uv: [0.0, 0.0, 1.0, 1.0],
                            tint: [1.0, 1.0, 1.0],
                            blend_mode: BlendMode::Alpha,
                            flip_x: false,
                            opacity,
                        });
                    }
                }
            }
            MapActor::Npc(npc) => {
                let offset_x = (npc.x - scene.player.x) as f32;
                let offset_y = (npc.y - scene.player.y) as f32;
                let sprite_draws = if let Some(imitated) = npc.imitated_look_sprites.as_ref() {
                    imitated.as_slice()
                } else if let Some(frame) = npc.frames().get(npc.frame_index) {
                    frame.sprites.as_slice()
                } else {
                    continue;
                };
                for (texture_index, rect) in sprite_draws {
                    let Some(texture) = textures.get(*texture_index) else {
                        continue;
                    };
                    draws.push(SpriteDraw {
                        texture,
                        x: if npc.flipped {
                            1024.0 - (rect.x + rect.width) + offset_x
                        } else {
                            rect.x + offset_x
                        },
                        y: rect.y + offset_y,
                        width: rect.width,
                        height: rect.height,
                        uv: [0.0, 0.0, 1.0, 1.0],
                        tint: [1.0, 1.0, 1.0],
                        blend_mode: rect.blend_mode,
                        flip_x: npc.flipped,
                        opacity: 1.0,
                    });
                }
                if let Some(mark) = npc.quest_mark_frames.get(npc.quest_mark_frame_index) {
                    for (texture_index, rect) in &mark.sprites {
                        let Some(texture) = textures.get(*texture_index) else {
                            continue;
                        };
                        draws.push(SpriteDraw {
                            texture,
                            x: rect.x + offset_x,
                            y: rect.y + offset_y,
                            width: rect.width,
                            height: rect.height,
                            uv: [0.0, 0.0, 1.0, 1.0],
                            tint: [1.0, 1.0, 1.0],
                            blend_mode: rect.blend_mode,
                            flip_x: false,
                            opacity: 1.0,
                        });
                    }
                }
                if let Some(anchors) = npc.maple_tv_anchors {
                    let message_x = 512.0 + offset_x + f32::from(anchors.message_x);
                    let message_y =
                        GAMEPLAY_CAMERA_CENTER_Y + offset_y + f32::from(anchors.message_y);
                    if let Some(texture) = maple_tv_idle_texture {
                        draws.push(SpriteDraw {
                            texture,
                            x: message_x,
                            y: message_y,
                            width: texture.width() as f32,
                            height: texture.height() as f32,
                            uv: [0.0, 0.0, 1.0, 1.0],
                            tint: [1.0, 1.0, 1.0],
                            blend_mode: BlendMode::Alpha,
                            flip_x: false,
                            opacity: 1.0,
                        });
                    }
                    if let Some(texture) = maple_tv_ad_texture {
                        draws.push(SpriteDraw {
                            texture,
                            x: 512.0 + offset_x + f32::from(anchors.ad_x),
                            y: GAMEPLAY_CAMERA_CENTER_Y + offset_y + f32::from(anchors.ad_y),
                            width: texture.width() as f32,
                            height: texture.height() as f32,
                            uv: [0.0, 0.0, 1.0, 1.0],
                            tint: [1.0, 1.0, 1.0],
                            blend_mode: BlendMode::Alpha,
                            flip_x: false,
                            opacity: 1.0,
                        });
                    }
                    if let Some(broadcast) = maple_tv_broadcast {
                        let theme_index = match broadcast.type_id % 4 {
                            1 => Some(0),
                            2 => Some(1),
                            _ => None,
                        };
                        if let Some(index) = theme_index
                            && let Some(frame) = maple_tv_theme_frames[index]
                        {
                            let texture = &frame.texture;
                            let origin = frame.origin;
                            draws.push(SpriteDraw {
                                texture,
                                x: message_x + 120.0 - f32::from(origin.0),
                                y: message_y + 45.0 - f32::from(origin.1),
                                width: texture.width() as f32,
                                height: texture.height() as f32,
                                uv: [0.0, 0.0, 1.0, 1.0],
                                tint: [1.0, 1.0, 1.0],
                                blend_mode: BlendMode::Alpha,
                                flip_x: false,
                                opacity: 1.0,
                            });
                        }
                        for (texture_index, rect) in &broadcast.sender_avatar_draws {
                            if let Some(texture) = textures.get(*texture_index) {
                                draws.push(SpriteDraw {
                                    texture,
                                    x: message_x + rect.x,
                                    y: message_y + rect.y,
                                    width: rect.width,
                                    height: rect.height,
                                    uv: [0.0, 0.0, 1.0, 1.0],
                                    tint: [1.0, 1.0, 1.0],
                                    blend_mode: rect.blend_mode,
                                    flip_x: false,
                                    opacity: 1.0,
                                });
                            }
                        }
                        if broadcast.has_partner {
                            for (texture_index, rect) in &broadcast.partner_avatar_draws {
                                if let Some(texture) = textures.get(*texture_index) {
                                    draws.push(SpriteDraw {
                                        texture,
                                        x: message_x + rect.x,
                                        y: message_y + rect.y,
                                        width: rect.width,
                                        height: rect.height,
                                        uv: [0.0, 0.0, 1.0, 1.0],
                                        tint: [1.0, 1.0, 1.0],
                                        blend_mode: rect.blend_mode,
                                        flip_x: false,
                                        opacity: 1.0,
                                    });
                                }
                            }
                        }
                        if let Some(texture) = maple_tv_text_texture {
                            draws.push(SpriteDraw {
                                texture,
                                x: message_x,
                                y: message_y,
                                width: 240.0,
                                height: 90.0,
                                uv: [0.0, 0.0, 1.0, 1.0],
                                tint: [1.0, 1.0, 1.0],
                                blend_mode: BlendMode::Alpha,
                                flip_x: false,
                                opacity: 1.0,
                            });
                        }
                    }
                }
            }
            MapActor::Mist(mist) => {
                if !mist.frames.is_empty() {
                    for (x, y, tile) in mist_tiles(&mist.spawn) {
                        let frame =
                            &mist.frames[mist_frame_index(&mist.frames, mist.elapsed, tile)];
                        for (texture_index, rect) in &frame.sprites {
                            let Some(texture) = textures.get(*texture_index) else {
                                continue;
                            };
                            draws.push(SpriteDraw {
                                texture,
                                x: 512.0 + (x - scene.player.x) as f32 + rect.x,
                                y: GAMEPLAY_CAMERA_CENTER_Y + (y - scene.player.y) as f32 + rect.y,
                                width: rect.width,
                                height: rect.height,
                                uv: [0.0, 0.0, 1.0, 1.0],
                                tint: [1.0, 1.0, 1.0],
                                blend_mode: rect.blend_mode,
                                flip_x: false,
                                opacity: 1.0,
                            });
                        }
                    }
                    continue;
                }
                let mist = &mist.spawn;
                let Some(texture) = solid_textures.get(1) else {
                    continue;
                };
                let tint = match mist.mist_type {
                    1 => [0.60, 0.60, 0.54],
                    2 => [1.0, 1.0, 1.0],
                    _ => [0.50, 0.0, 0.50],
                };
                draws.push(SpriteDraw {
                    texture,
                    x: 512.0 + (f64::from(mist.left) - scene.player.x) as f32,
                    y: GAMEPLAY_CAMERA_CENTER_Y + (f64::from(mist.top) - scene.player.y) as f32,
                    width: (i64::from(mist.right) - i64::from(mist.left)) as f32,
                    height: (i64::from(mist.bottom) - i64::from(mist.top)) as f32,
                    uv: [0.0, 0.0, 1.0, 1.0],
                    tint,
                    blend_mode: BlendMode::Alpha,
                    flip_x: false,
                    opacity: 0.3,
                });
            }
            MapActor::HiredMerchant(merchant) => {
                let offset_x = (merchant.x - scene.player.x) as f32;
                let offset_y = (merchant.y - scene.player.y) as f32;
                if let Some(frame) = merchant.frames.get(merchant.frame_index) {
                    for (texture_index, rect) in &frame.sprites {
                        let Some(texture) = textures.get(*texture_index) else {
                            continue;
                        };
                        draws.push(SpriteDraw {
                            texture,
                            x: rect.x + offset_x,
                            y: rect.y + offset_y,
                            width: rect.width,
                            height: rect.height,
                            uv: [0.0, 0.0, 1.0, 1.0],
                            tint: [1.0, 1.0, 1.0],
                            blend_mode: rect.blend_mode,
                            flip_x: false,
                            opacity: 1.0,
                        });
                    }
                }
                if let Some((texture_index, rect)) = merchant.sign {
                    if let Some(texture) = textures.get(texture_index) {
                        draws.push(SpriteDraw {
                            texture,
                            x: rect.x + offset_x,
                            y: rect.y + offset_y,
                            width: rect.width,
                            height: rect.height,
                            uv: [0.0, 0.0, 1.0, 1.0],
                            tint: [1.0, 1.0, 1.0],
                            blend_mode: rect.blend_mode,
                            flip_x: false,
                            opacity: 1.0,
                        });
                    }
                }
                if let Some((texture_index, rect)) = merchant.label {
                    if let Some(texture) = textures.get(texture_index) {
                        draws.push(SpriteDraw {
                            texture,
                            x: rect.x + offset_x,
                            y: rect.y + offset_y,
                            width: rect.width,
                            height: rect.height,
                            uv: [0.0, 0.0, 1.0, 1.0],
                            tint: [0.0, 0.0, 0.0],
                            blend_mode: rect.blend_mode,
                            flip_x: false,
                            opacity: 1.0,
                        });
                    }
                }
            }
            MapActor::CharacterSkillEffect(effect) => {
                if !effect.remaining.is_zero() { continue; }
                if effect.held_skill_id != Some(SKILL_CRUSADER_COMBO) {
                    if *effect_budget == 0 {
                        continue;
                    }
                    *effect_budget -= 1;
                }
                let Some(frame) = effect.frames.get(effect.frame_index) else {
                    continue;
                };
                let (offset_x, offset_y, flipped) = if let Some((x, y)) = effect.point_position {
                    ((x - scene.player.x) as f32, (y - scene.player.y) as f32, effect.flip_with_facing)
                } else if let Some(character_id) = effect.character_id {
                    let Some(player) = scene.remote_players.get(&character_id) else {
                        continue;
                    };
                    (
                        (player.x - scene.player.x + player.recoil_offset_x) as f32,
                        (player.y - scene.player.y) as f32,
                        effect.flip_with_facing && !player.facing_left,
                    )
                } else {
                    (0.0, 0.0, effect.flip_with_facing && scene.facing_right)
                };
                for (texture_index, rect) in &frame.sprites {
                    let Some(texture) = textures.get(*texture_index) else {
                        continue;
                    };
                    draws.push(SpriteDraw {
                        texture,
                        x: if flipped {
                            1024.0 - (rect.x + rect.width) + offset_x
                        } else {
                            rect.x + offset_x
                        },
                        y: rect.y + offset_y,
                        width: rect.width,
                        height: rect.height,
                        uv: [0.0, 0.0, 1.0, 1.0],
                        tint: [1.0, 1.0, 1.0],
                        blend_mode: rect.blend_mode,
                        flip_x: flipped,
                        opacity: 1.0,
                    });
                }
            }
            MapActor::RemoteDeath(player, art) => {
                let offset_x = (player.x - scene.player.x + player.recoil_offset_x) as f32;
                let offset_y = (player.y - scene.player.y) as f32;
                append_item_aura_draws(
                    player.item_aura.as_ref(),
                    true,
                    offset_x,
                    offset_y,
                    textures,
                    draws,
                );
                append_death_art_draws(
                    art,
                    offset_x,
                    offset_y,
                    player.facing_left,
                    textures,
                    draws,
                );
                append_item_aura_draws(
                    player.item_aura.as_ref(),
                    false,
                    offset_x,
                    offset_y,
                    textures,
                    draws,
                );
                if let Some((texture_index, rect)) = player.guild_label
                    && let Some(texture) = textures.get(texture_index)
                {
                    draws.push(SpriteDraw {
                        texture,
                        x: rect.x + offset_x,
                        y: rect.y + offset_y,
                        width: rect.width,
                        height: rect.height,
                        uv: [0.0, 0.0, 1.0, 1.0],
                        tint: [0.0, 0.75, 1.0],
                        blend_mode: rect.blend_mode,
                        flip_x: false,
                        opacity: if player.hidden { 0.5 } else { 1.0 },
                    });
                }
                if player.chalkboard.is_some()
                    && let Some(texture) = chalkboard_textures.get(&object_id)
                {
                    append_chalkboard_draw(texture, offset_x, offset_y, draws);
                }
                if player.speech_bubble_remaining.is_some()
                    && let Some(texture) = speech_textures.get(&object_id)
                {
                    draws.push(SpriteDraw {
                        texture,
                        x: 512.0 + offset_x - SPEECH_BUBBLE_ANCHOR.0 as f32,
                        y: GAMEPLAY_CAMERA_CENTER_Y + offset_y
                            - 85.0
                            - SPEECH_BUBBLE_ANCHOR.1 as f32,
                        width: SPEECH_BUBBLE_WIDTH as f32,
                        height: SPEECH_BUBBLE_HEIGHT as f32,
                        uv: [0.0, 0.0, 1.0, 1.0],
                        tint: [1.0, 1.0, 1.0],
                        blend_mode: BlendMode::Alpha,
                        flip_x: false,
                        opacity: 1.0,
                    });
                }
            }
            MapActor::RemotePlayer(character_id, player) => {
                let Some(frame) = player
                    .active_avatar_frame
                    .and_then(|index| player.avatar_frames.get(index))
                else {
                    continue;
                };
                let offset_x = (player.x - scene.player.x + player.recoil_offset_x) as f32;
                let offset_y = (player.y - scene.player.y) as f32;
                let facing_right = !player.facing_left;
                let mount_motion = player
                    .mount
                    .as_ref()
                    .map(|_| MountLookRuntime::motion_for_avatar(player.desired_avatar_motion));
                let rider_offset = player
                    .mount
                    .as_ref()
                    .zip(mount_motion)
                    .map_or((offset_x, offset_y), |(mount, motion)| {
                        let seat = mount.seat_offset(motion);
                        (offset_x + seat.0, offset_y + seat.1)
                    });
                if let Some(frame) = player
                    .mount
                    .as_ref()
                    .zip(mount_motion)
                    .and_then(|(mount, motion)| mount.current_frame(motion))
                {
                    for (texture_index, rect) in &frame.sprites {
                        let Some(texture) = textures.get(*texture_index) else {
                            continue;
                        };
                        draws.push(SpriteDraw {
                            texture,
                            x: if facing_right {
                                1024.0 - (rect.x + rect.width) + offset_x
                            } else {
                                rect.x + offset_x
                            },
                            y: rect.y + offset_y,
                            width: rect.width,
                            height: rect.height,
                            uv: [0.0, 0.0, 1.0, 1.0],
                            tint: [1.0, 1.0, 1.0],
                            blend_mode: rect.blend_mode,
                            flip_x: facing_right,
                            opacity: 1.0,
                        });
                    }
                }
                let (rider_offset_x, rider_offset_y) = rider_offset;
                let (tint, opacity) =
                    character_damage_tint(player.invincibility_remaining, player.hidden);
                append_item_aura_draws(
                    player.item_aura.as_ref(),
                    true,
                    rider_offset_x,
                    rider_offset_y,
                    textures,
                    draws,
                );
                let charge_replaces_avatar = scene.character_effects.iter().any(|effect|
                    effect.character_id == Some(character_id) && effect.held_skill_id == Some(3_221_001));
                let morph_frame = player.morph.as_ref().and_then(|morph| {
                    morph.current_frame(MountLookRuntime::motion_for_morph(player.desired_avatar_motion))
                });
                if let Some(morph_frame) = morph_frame {
                    for (texture_index, rect) in &morph_frame.sprites {
                        if let Some(texture) = textures.get(*texture_index) {
                            draws.push(SpriteDraw {
                                texture, x: if facing_right { 1024.0 - (rect.x + rect.width) + offset_x } else { rect.x + offset_x },
                                y: rect.y + offset_y, width: rect.width, height: rect.height,
                                uv: [0.0, 0.0, 1.0, 1.0], tint, blend_mode: rect.blend_mode,
                                flip_x: facing_right, opacity,
                            });
                        }
                    }
                }
                for sprite in frame.sprites.iter().filter(|_| !charge_replaces_avatar && morph_frame.is_none()) {
                    if sprite.is_face
                        && let Some(expression) = player.face_expression.as_ref()
                    {
                        append_face_expression_draws(
                            expression,
                            frame.face_offset,
                            rider_offset_x,
                            rider_offset_y,
                            facing_right,
                            tint,
                            opacity,
                            textures,
                            draws,
                        );
                        continue;
                    }
                    let Some(texture) = textures.get(sprite.texture_index) else {
                        continue;
                    };
                    let original = &sprite.rect;
                    let x = if facing_right {
                        1024.0 - (original.x + original.width) + rider_offset_x
                    } else {
                        original.x + rider_offset_x
                    };
                    draws.push(SpriteDraw {
                        texture,
                        x,
                        y: original.y + rider_offset_y,
                        width: original.width,
                        height: original.height,
                        uv: [0.0, 0.0, 1.0, 1.0],
                        tint,
                        blend_mode: original.blend_mode,
                        flip_x: facing_right,
                        opacity,
                    });
                }
                append_item_aura_draws(
                    player.item_aura.as_ref(),
                    false,
                    rider_offset_x,
                    rider_offset_y,
                    textures,
                    draws,
                );
                if let Some((texture_index, rect)) = player.guild_label {
                    if let Some(texture) = textures.get(texture_index) {
                        draws.push(SpriteDraw {
                            texture,
                            x: rect.x + rider_offset_x,
                            y: rect.y + rider_offset_y,
                            width: rect.width,
                            height: rect.height,
                            uv: [0.0, 0.0, 1.0, 1.0],
                            tint: [0.0, 0.75, 1.0],
                            blend_mode: rect.blend_mode,
                            flip_x: false,
                            opacity: if player.hidden { 0.5 } else { 1.0 },
                        });
                    }
                }
                if player.chalkboard.is_some()
                    && let Some(texture) = chalkboard_textures.get(&object_id)
                {
                    append_chalkboard_draw(texture, rider_offset_x, rider_offset_y, draws);
                }
                if player.speech_bubble_remaining.is_some()
                    && let Some(texture) = speech_textures.get(&object_id)
                {
                    draws.push(SpriteDraw {
                        texture,
                        x: 512.0 + rider_offset_x - SPEECH_BUBBLE_ANCHOR.0 as f32,
                        y: GAMEPLAY_CAMERA_CENTER_Y + rider_offset_y
                            - 85.0
                            - SPEECH_BUBBLE_ANCHOR.1 as f32,
                        width: SPEECH_BUBBLE_WIDTH as f32,
                        height: SPEECH_BUBBLE_HEIGHT as f32,
                        uv: [0.0, 0.0, 1.0, 1.0],
                        tint: [1.0, 1.0, 1.0],
                        blend_mode: BlendMode::Alpha,
                        flip_x: false,
                        opacity: 1.0,
                    });
                }
            }
            MapActor::LocalPlayer(frame) => {
                let facing_right = scene.facing_right;
                let hidden = scene.gm_hidden
                    || character_has_buff(
                        active_buffs,
                        openstory_protocol::BuffMaskGroup::Second,
                        STATUS_DARKSIGHT,
                    );
                let shadow_partner_active = active_buffs.values().any(|buff| {
                    is_shadow_partner_skill(buff.skill_id) && buff.is_active_at(Instant::now())
                });
                let shadow_partner_frame = if shadow_partner_active {
                    scene.active_avatar_frame.and_then(|active_index| {
                        let sequence_index = scene.avatar_frames[..=active_index]
                            .iter()
                            .filter(|avatar_frame| avatar_frame.motion == frame.motion)
                            .count()
                            .saturating_sub(1);
                        scene
                            .shadow_partner_frames
                            .get(&frame.motion)
                            .and_then(|frames| frames.get(sequence_index % frames.len().max(1)))
                    })
                } else {
                    None
                };
                let (tint, opacity) =
                    character_damage_tint(scene.local_invincibility_remaining, hidden);
                let sit_offset_y = scene
                    .local_chair
                    .as_ref()
                    .map_or(0.0, |chair| chair.sit_offset_y);
                let mount_motion = scene
                    .local_mount
                    .as_ref()
                    .map(|_| MountLookRuntime::motion_for_avatar(scene.desired_avatar_motion));
                let rider_offset = scene
                    .local_mount
                    .as_ref()
                    .zip(mount_motion)
                    .map_or((0.0, sit_offset_y), |(mount, motion)| {
                        let seat = mount.seat_offset(motion);
                        (seat.0, sit_offset_y + seat.1)
                    });
                if let Some(chair) = scene.local_chair.as_ref() {
                    append_chair_animation_draws(
                        &chair.behind,
                        scene.facing_right,
                        tint,
                        opacity,
                        textures,
                        draws,
                    );
                }
                if let Some(frame) = scene
                    .local_mount
                    .as_ref()
                    .zip(mount_motion)
                    .and_then(|(mount, motion)| mount.current_frame(motion))
                {
                    for (texture_index, rect) in &frame.sprites {
                        let Some(texture) = textures.get(*texture_index) else {
                            continue;
                        };
                        draws.push(SpriteDraw {
                            texture,
                            x: if facing_right {
                                1024.0 - (rect.x + rect.width)
                            } else {
                                rect.x
                            },
                            y: rect.y + sit_offset_y,
                            width: rect.width,
                            height: rect.height,
                            uv: [0.0, 0.0, 1.0, 1.0],
                            tint: [1.0, 1.0, 1.0],
                            blend_mode: rect.blend_mode,
                            flip_x: facing_right,
                            opacity: 1.0,
                        });
                    }
                }
                let (rider_offset_x, rider_offset_y) = rider_offset;
                append_item_aura_draws(
                    scene.local_item_aura.as_ref(),
                    true,
                    rider_offset_x,
                    rider_offset_y,
                    textures,
                    draws,
                );
                if !hidden && let Some(shadow_frame) = shadow_partner_frame {
                    let shadow_offset_x = if facing_right { -14.0 } else { 14.0 };
                    for (texture_index, rect) in &shadow_frame.sprites {
                        let Some(texture) = textures.get(*texture_index) else {
                            continue;
                        };
                        draws.push(SpriteDraw {
                            texture,
                            x: if facing_right {
                                1024.0 - (rect.x + rect.width) + rider_offset_x + shadow_offset_x
                            } else {
                                rect.x + rider_offset_x + shadow_offset_x
                            },
                            y: rect.y + rider_offset_y,
                            width: rect.width,
                            height: rect.height,
                            uv: [0.0, 0.0, 1.0, 1.0],
                            tint: [1.0, 1.0, 1.0],
                            blend_mode: rect.blend_mode,
                            flip_x: facing_right,
                            opacity: opacity * 0.9,
                        });
                    }
                }
                let charge_replaces_avatar = scene.character_effects.iter().any(|effect| effect.character_id.is_none() && effect.held_skill_id == Some(3_221_001));
                let morph_frame = scene.local_morph.as_ref().and_then(|morph| {
                    morph.current_frame(MountLookRuntime::motion_for_morph(scene.desired_avatar_motion))
                });
                if let Some(morph_frame) = morph_frame {
                    for (texture_index, rect) in &morph_frame.sprites {
                        let Some(texture) = textures.get(*texture_index) else { continue };
                        draws.push(SpriteDraw {
                            texture,
                            x: if facing_right { 1024.0 - (rect.x + rect.width) } else { rect.x },
                            y: rect.y,
                            width: rect.width,
                            height: rect.height,
                            uv: [0.0, 0.0, 1.0, 1.0],
                            tint,
                            blend_mode: rect.blend_mode,
                            flip_x: facing_right,
                            opacity,
                        });
                    }
                }
                for sprite in frame.sprites.iter().filter(|_| !charge_replaces_avatar && morph_frame.is_none()) {
                    if sprite.is_face
                        && let Some(expression) = scene.local_face_expression.as_ref()
                    {
                        append_face_expression_draws(
                            expression,
                            frame.face_offset,
                            rider_offset_x,
                            rider_offset_y,
                            facing_right,
                            tint,
                            opacity,
                            textures,
                            draws,
                        );
                        continue;
                    }
                    let Some(texture) = textures.get(sprite.texture_index) else {
                        continue;
                    };
                    let rect = &sprite.rect;
                    let x = if scene.facing_right {
                        1024.0 - (rect.x + rect.width) + rider_offset_x
                    } else {
                        rect.x + rider_offset_x
                    };
                    draws.push(SpriteDraw {
                        texture,
                        x,
                        y: rect.y + rider_offset_y,
                        width: rect.width,
                        height: rect.height,
                        uv: [0.0, 0.0, 1.0, 1.0],
                        tint,
                        blend_mode: rect.blend_mode,
                        flip_x: scene.facing_right,
                        opacity,
                    });
                }
                if let Some(chair) = scene.local_chair.as_ref() {
                    append_chair_animation_draws(
                        &chair.front,
                        scene.facing_right,
                        tint,
                        opacity,
                        textures,
                        draws,
                    );
                }
                append_item_aura_draws(
                    scene.local_item_aura.as_ref(),
                    false,
                    rider_offset_x,
                    rider_offset_y,
                    textures,
                    draws,
                );
                if scene.local_chalkboard.is_some()
                    && let Some(texture) = local_chalkboard_texture
                {
                    append_chalkboard_draw(texture, rider_offset_x, rider_offset_y, draws);
                }
                if scene.local_speech_bubble_remaining.is_some()
                    && let Some(texture) = local_speech_texture
                {
                    draws.push(SpriteDraw {
                        texture,
                        x: 512.0 + rider_offset_x - SPEECH_BUBBLE_ANCHOR.0 as f32,
                        y: GAMEPLAY_CAMERA_CENTER_Y + rider_offset_y
                            - 85.0
                            - SPEECH_BUBBLE_ANCHOR.1 as f32,
                        width: SPEECH_BUBBLE_WIDTH as f32,
                        height: SPEECH_BUBBLE_HEIGHT as f32,
                        uv: [0.0, 0.0, 1.0, 1.0],
                        tint: [1.0, 1.0, 1.0],
                        blend_mode: BlendMode::Alpha,
                        flip_x: false,
                        opacity: 1.0,
                    });
                }
            }
            MapActor::LocalDeath(art) => {
                append_item_aura_draws(
                    scene.local_item_aura.as_ref(),
                    true,
                    0.0,
                    0.0,
                    textures,
                    draws,
                );
                append_death_art_draws(
                    art,
                    0.0,
                    0.0,
                    !scene.facing_right,
                    textures,
                    draws,
                );
                append_item_aura_draws(
                    scene.local_item_aura.as_ref(),
                    false,
                    0.0,
                    0.0,
                    textures,
                    draws,
                );
            }
            MapActor::Projectile(projectile) => {
                if *effect_budget == 0 {
                    continue;
                }
                *effect_budget -= 1;
                let Some(frame) = projectile.frames.get(projectile.frame_index) else {
                    continue;
                };
                let anchor_x = 512.0 + (projectile.x - scene.player.x) as f32;
                let anchor_y = GAMEPLAY_CAMERA_CENTER_Y + (projectile.y - scene.player.y) as f32;
                for (texture_index, rect) in &frame.sprites {
                    let Some(texture) = textures.get(*texture_index) else {
                        continue;
                    };
                    let flip_x = projectile.flip_x();
                    let x = if flip_x {
                        anchor_x - (rect.x + rect.width)
                    } else {
                        anchor_x + rect.x
                    };
                    draws.push(SpriteDraw {
                        texture,
                        x,
                        y: anchor_y + rect.y,
                        width: rect.width,
                        height: rect.height,
                        uv: [0.0, 0.0, 1.0, 1.0],
                        tint: [1.0, 1.0, 1.0],
                        blend_mode: rect.blend_mode,
                        flip_x,
                        opacity: 1.0,
                    });
                }
            }
        }
    }

    let camera_bias_x = scene.camera_offset.0 + scene.player.x as f32 - 512.0;
    let camera_bias_y = scene.camera_offset.1 + scene.player.y as f32 - GAMEPLAY_CAMERA_CENTER_Y;
    for draw in &mut draws[actor_draw_start..] {
        draw.x += camera_bias_x;
        draw.y += camera_bias_y;
    }

    if matches!(pass, MapEntityDrawPass::Overlays) {
        if let Some(frame) = scene
            .quest_clear_effect
            .as_ref()
            .and_then(|effect| effect.frames.get(effect.frame_index))
            && *effect_budget > 0
        {
            *effect_budget -= 1;
            for (texture_index, rect) in &frame.sprites {
                let Some(texture) = textures.get(*texture_index) else {
                    continue;
                };
                draws.push(SpriteDraw {
                    texture,
                    x: rect.x,
                    y: rect.y,
                    width: rect.width,
                    height: rect.height,
                    uv: [0.0, 0.0, 1.0, 1.0],
                    tint: [1.0, 1.0, 1.0],
                    blend_mode: rect.blend_mode,
                    flip_x: false,
                    opacity: 1.0,
                });
            }
        }

        for portal in &scene.portals {
            let (frames, frame_index) = match portal.portal_type {
                2 => (
                    &scene.regular_portal_frames,
                    scene.regular_portal_frame_index,
                ),
                10 if portal.touched => {
                    (&scene.hidden_portal_frames, scene.hidden_portal_frame_index)
                }
                _ => continue,
            };
            let Some(frame) = frames.get(frame_index) else {
                continue;
            };
            let offset_x = (portal.x - scene.player.x) as f32 + camera_bias_x;
            let offset_y = (portal.y - scene.player.y) as f32 + camera_bias_y;
            for (texture_index, rect) in &frame.sprites {
                let Some(texture) = textures.get(*texture_index) else {
                    continue;
                };
                draws.push(SpriteDraw {
                    texture,
                    x: rect.x + offset_x,
                    y: rect.y + offset_y,
                    width: rect.width,
                    height: rect.height,
                    uv: [0.0, 0.0, 1.0, 1.0],
                    tint: [1.0, 1.0, 1.0],
                    blend_mode: rect.blend_mode,
                    flip_x: false,
                    opacity: 1.0,
                });
            }
        }

        if let Some(texture) = damage_texture {
            append_mob_damage_draws(scene, texture, damage_glyphs, effect_budget, draws);
        }
    }
}
