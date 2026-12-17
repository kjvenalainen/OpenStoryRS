//! Runtime behavior for the active field scene and its entities.

use super::*;

impl MapSceneRuntime {
    pub(super) fn set_player_traction(&mut self, traction: f64) {
        self.field_traction = traction;
        self.player.traction = traction;
    }

    pub(super) fn spawn_door(&mut self, owner_id: i32, x: i16, y: i16) {
        self.doors.insert(
            owner_id,
            MapDoorRuntime {
                x: f64::from(x),
                y: f64::from(y),
                frame_index: 0,
                elapsed: Duration::ZERO,
            },
        );
    }

    pub(super) fn remove_door(&mut self, owner_id: i32) {
        self.doors.remove(&owner_id);
    }

    pub(super) fn new(scene: MapSceneData, draws: &mut [(usize, SpriteRect)]) -> Self {
        let avatar_frames = avatar_frames_runtime(scene.avatar_frames, draws);
        let shadow_partner_indices = scene
            .shadow_partner_frames
            .values()
            .flatten()
            .flat_map(|frame| frame.sprites.clone())
            .collect::<HashSet<_>>();
        let shadow_partner_frames = scene
            .shadow_partner_frames
            .into_iter()
            .map(|(motion, frames)| (motion, projectile_frames_runtime(frames, draws)))
            .collect();
        let portal_frame_indices = scene
            .regular_portal_frames
            .iter()
            .chain(&scene.hidden_portal_frames)
            .chain(&scene.door_frames)
            .flat_map(|frame| frame.sprites.clone())
            .collect();
        let regular_portal_frames: Vec<PortalFrameRuntime> = scene
            .regular_portal_frames
            .iter()
            .map(|frame| portal_frame_runtime(frame, draws))
            .collect();
        let hidden_portal_frames = scene
            .hidden_portal_frames
            .iter()
            .map(|frame| portal_frame_runtime(frame, draws))
            .collect();
        let door_frames = scene
            .door_frames
            .iter()
            .map(|frame| portal_frame_runtime(frame, draws))
            .collect();
        let portals: Vec<MapPortalRuntime> = scene
            .portals
            .into_iter()
            .map(|portal| MapPortalRuntime {
                portal_type: portal.portal_type,
                name: portal.name,
                target_name: portal.target_name,
                target_map_id: portal.target_map_id,
                x: portal.x,
                y: portal.y,
                touched: false,
            })
            .collect();
        let automatic_portal_entry_blocked = select_portal(
            &portals,
            scene.spawn.0,
            scene.spawn.1,
            false,
            &regular_portal_frames,
        )
        .is_some();
        let avatar_indices = avatar_frames
            .iter()
            .flat_map(|frame| frame.sprites.iter().filter_map(|sprite| sprite.draw_index))
            .chain(shadow_partner_indices)
            .collect();
        let active_avatar_frame = avatar_frames
            .iter()
            .position(|frame| frame.motion == AvatarMotion::Stand)
            .or_else(|| (!avatar_frames.is_empty()).then_some(0));
        let minimap_presentation = scene
            .minimap
            .as_ref()
            .map_or(minimap::Presentation::Collapsed, |_| {
                minimap::Presentation::Normal
            });
        let (map_art_animations, map_art_animation_draw_indices, active_map_art_draw_indices) =
            prepare_map_art_animations(scene.map_art_animations);
        let map_backgrounds = scene
            .map_backgrounds
            .into_iter()
            .map(|background| MapBackgroundRuntime {
                sprites: background.sprites,
                environment_name: background.environment_name,
                active: true,
                frames: background.frames,
                horizontal_mobile: background.horizontal_mobile,
                vertical_mobile: background.vertical_mobile,
                horizontal_speed: background.horizontal_speed,
                vertical_speed: background.vertical_speed,
                horizontal_parallax: background.horizontal_parallax,
                vertical_parallax: background.vertical_parallax,
                horizontal_offset: 0.0,
                vertical_offset: 0.0,
            })
            .collect();
        let runtime = Self {
            screen_shake: openstory_core::boss::BossScreenShake::default(),
            map_id: scene.map_id,
            view_width: scene.view_width,
            underwater: scene.underwater,
            field_traction: scene.field_traction,
            energy: None,
            gm_account: false,
            gm_hidden: false,
            camera_offset: scene.camera_offset,
            camera_bounds: scene.camera_bounds,
            minimap: scene.minimap,
            minimap_presentation,
            footholds: scene.footholds,
            map_seats: scene.seats,
            map_ladders: scene.ladders,
            hazards: scene.hazards,
            local_ladder: None,
            climb_cooldown: 0,
            cooldown_ladder: None,
            player: PhysicsBody::new(scene.spawn.0, scene.spawn.1),
            flash_jump_used_in_air: false,
            world_draw_indices: scene.world_draw_indices,
            map_backgrounds,
            map_art_animations,
            map_art_animation_draw_indices,
            active_map_art_draw_indices,
            inactive_environment_draw_indices: HashSet::new(),
            avatar_frames,
            shadow_partner_frames,
            avatar_indices,
            active_avatar_frame,
            local_name_label_draw_index: None,
            local_name_label: None,
            local_death_art: None,
            local_mount: None,
            local_morph: None,
            local_morph_id: None,
            desired_avatar_motion: AvatarMotion::Stand,
            attack_stance: None,
            rush_movement: None,
            wings_glide: None,
            homing_target: None,
            homing_marker: None,
            attack_animation_rate: 1.1,
            attack_count: 0,
            attack_random_state: ((scene.spawn.0 as i64 as u32).rotate_left(13)
                ^ scene.spawn.1 as i64 as u32
                ^ 0xC0FF_EE11)
                .max(1),
            avatar_elapsed: Duration::ZERO,
            facing_right: true,
            last_movement: None,
            remote_players: HashMap::new(),
            local_item_aura: None,
            local_face_expression: None,
            local_speech_bubble_remaining: None,
            local_chalkboard: None,
            npcs: HashMap::new(),
            hired_merchants: HashMap::new(),
            scriptable_npc_ids: HashSet::new(),
            drops: HashMap::new(),
            mobs: HashMap::new(),
            magnet_pulls: HashMap::new(),
            detached_mob_hit_effects: Vec::new(),
            mists: HashMap::new(),
            summons: HashMap::new(),
            dragons: HashMap::new(),
            pets: HashMap::new(),
            pet_teleport_effect: None,
            pet_loot_cooldown: 0,
            loot_search: LootSearchWorker::new(),
            character_effects: Vec::with_capacity(8),
            screen_effect: None,
            reactors: HashMap::new(),
            doors: HashMap::new(),
            portals,
            regular_portal_frames,
            hidden_portal_frames,
            door_frames,
            portal_frame_indices,
            regular_portal_frame_index: 0,
            regular_portal_elapsed: Duration::ZERO,
            hidden_portal_frame_index: 0,
            hidden_portal_elapsed: Duration::ZERO,
            automatic_portal_entry_blocked,
            portal_cooldown: 0,
            teleport_cooldown: 0,
            touch_damage_cooldown: Duration::ZERO,
            contact_attack_cooldowns: HashMap::new(),
            local_invincibility_remaining: Duration::ZERO,
            passive_recovery: openstory_core::recovery::PassiveRecovery::default(),
            regen_hit_lockout_remaining: Duration::ZERO,
            local_chair: None,
            local_map_seat: None,
            damage_numbers: Vec::with_capacity(64),
            pending_mob_attack_impacts: Vec::with_capacity(64),
            pending_mob_kills: HashMap::new(),
            quest_clear_effect: None,
            projectiles: Vec::with_capacity(8),
            layer_insert_indices: scene.layer_insert_indices,
            foreground_start_index: scene.foreground_start_index,
        };
        runtime.refresh_avatar_draws(draws);
        runtime
    }

    pub(super) fn is_locally_seated(&self) -> bool {
        self.local_chair.is_some() || self.local_map_seat.is_some()
    }

    pub(super) fn update_camera(&mut self) -> (f32, f32) {
        let old = self.camera_offset;
        if let Some(bounds) = self.camera_bounds {
            self.camera_offset = bounds.offset_for(self.player.x, self.player.y, self.view_width);
        } else {
            self.camera_offset = (
                self.view_width * 0.5 - self.player.x as f32,
                GAMEPLAY_CAMERA_CENTER_Y - self.player.y as f32,
            );
        }
        (self.camera_offset.0 - old.0, self.camera_offset.1 - old.1)
    }

    pub(super) fn advance_climb_cooldown(&mut self, updates: u8) {
        self.climb_cooldown = self.climb_cooldown.saturating_sub(updates);
        if self.climb_cooldown == 0 {
            self.cooldown_ladder = None;
        }
    }

    pub(super) fn apply_local_player_touch_knockback(
        &mut self,
        damage: i32,
        stance: f64,
        direction: u8,
    ) {
        if damage > 0 && self.local_ladder.is_none() && self.next_attack_random() > stance {
            let horizontal_speed = if direction == 0 { -1.5 } else { 1.5 };
            self.apply_local_player_knockback(horizontal_speed, -3.5);
        }
    }

    pub(super) fn apply_local_player_knockback(
        &mut self,
        horizontal_speed: f64,
        vertical_knockback: f64,
    ) {
        self.rush_movement = None;
        self.wings_glide = None;
        let released_ladder = self.local_ladder.take();
        let was_climbing = released_ladder.is_some();
        if was_climbing {
            self.player.mode = PhysicsMode::Normal;
            self.player.on_ground = false;
            self.player.vertical_speed = 0.0;
            self.player.foothold_layer = self
                .footholds
                .as_ref()
                .and_then(|tree| tree.get(self.player.foothold_id))
                .map_or(0, |foothold| foothold.layer);
            self.climb_cooldown = 32;
            self.cooldown_ladder = released_ladder;
            self.last_movement = None;
        }

        self.player.horizontal_speed = horizontal_speed;
        if was_climbing {
            // Fixated movement ignores forces, so convert the normal hit force
            // into an airborne impulse when the hit releases a rope or ladder.
            self.player.vertical_force = 0.0;
            self.player.vertical_speed = vertical_knockback;
        } else {
            self.player.vertical_force += vertical_knockback;
        }
    }

    pub(super) fn sit_on_nearby_map_seat(&mut self, draws: &mut [(usize, SpriteRect)]) -> bool {
        if self.is_locally_seated() || self.local_ladder.is_some() || self.attack_stance.is_some() {
            return false;
        }
        let Some((x, y)) = nearby_map_seat(&self.map_seats, &self.player) else {
            return false;
        };
        self.local_map_seat = Some((x, y));
        place_player_on_map_seat((x, y), &mut self.player, self.footholds.as_ref());
        self.last_movement = None;
        self.desired_avatar_motion = AvatarMotion::Sit;
        self.active_avatar_frame = first_avatar_frame(&self.avatar_frames, AvatarMotion::Sit);
        self.avatar_elapsed = Duration::ZERO;
        self.refresh_avatar_draws(draws);
        true
    }

    pub(super) fn advance_map_art_animations(&mut self, updates: u8) {
        if updates == 0 {
            return;
        }
        let elapsed = Duration::from_millis(8 * u64::from(updates));
        if let Some(marker) = self.homing_marker.as_mut() {
            marker.elapsed += elapsed;
            while let Some(frame) = marker.frames.get(marker.frame_index) {
                let delay = frame.delay.max(Duration::from_millis(1));
                if marker.elapsed < delay {
                    break;
                }
                marker.elapsed -= delay;
                marker.frame_index = (marker.frame_index + 1) % marker.frames.len();
            }
        }
        for animation in &mut self.map_art_animations {
            if animation.environment_name.as_ref().is_some_and(|name| {
                self.map_backgrounds.iter().any(|background| {
                    background.environment_name.as_ref() == Some(name) && !background.active
                })
            }) {
                continue;
            }
            animation.elapsed = animation.elapsed.saturating_add(elapsed);
            let mut changed = false;
            loop {
                if animation.hold_last && animation.frame_index + 1 == animation.frames.len() {
                    animation.elapsed = Duration::ZERO;
                    break;
                }
                let Some(frame) = animation.frames.get(animation.frame_index) else {
                    break;
                };
                let delay = Duration::from_millis(u64::from(frame.delay_ms.max(1)));
                if animation.elapsed < delay {
                    break;
                }
                animation.elapsed -= delay;
                animation.frame_index = if animation.frame_index + 1 == animation.frames.len() {
                    0
                } else {
                    animation.frame_index + 1
                };
                changed = true;
            }
            if changed {
                if let Some(frame) = animation.frames.get(animation.frame_index) {
                    for sprite_index in animation
                        .frames
                        .iter()
                        .flat_map(|frame| frame.sprites.clone())
                    {
                        self.active_map_art_draw_indices.remove(&sprite_index);
                    }
                    self.active_map_art_draw_indices
                        .extend(frame.sprites.clone());
                }
            }
        }
    }

    pub(super) fn toggle_environment(&mut self, name: &str, mode: i32) {
        let active = mode != 0;
        let sprite_ranges = self
            .map_backgrounds
            .iter_mut()
            .filter(|background| background.environment_name.as_deref() == Some(name))
            .map(|background| {
                background.active = active;
                background.sprites.clone()
            })
            .collect::<Vec<_>>();
        if sprite_ranges.is_empty() {
            return;
        }
        for range in sprite_ranges {
            for index in range {
                if active {
                    self.inactive_environment_draw_indices.remove(&index);
                } else {
                    self.inactive_environment_draw_indices.insert(index);
                }
            }
        }
        for animation in &mut self.map_art_animations {
            if animation.environment_name.as_deref() != Some(name) {
                continue;
            }
            for sprite_index in animation
                .frames
                .iter()
                .flat_map(|frame| frame.sprites.clone())
            {
                self.active_map_art_draw_indices.remove(&sprite_index);
            }
            animation.elapsed = Duration::ZERO;
            animation.frame_index = 0;
            if active {
                if let Some(frame) = animation.frames.first() {
                    self.active_map_art_draw_indices
                        .extend(frame.sprites.clone());
                }
            }
        }
    }

    pub(super) fn advance_portals(
        &mut self,
        up_pressed: bool,
        can_use_portal: bool,
        updates: u8,
    ) -> Option<PortalWarp> {
        for _ in 0..updates {
            advance_portal_animation(
                &self.regular_portal_frames,
                &mut self.regular_portal_frame_index,
                &mut self.regular_portal_elapsed,
            );
            advance_portal_animation(
                &self.hidden_portal_frames,
                &mut self.hidden_portal_frame_index,
                &mut self.hidden_portal_elapsed,
            );
            for door in self.doors.values_mut() {
                advance_portal_animation(
                    &self.door_frames,
                    &mut door.frame_index,
                    &mut door.elapsed,
                );
            }
            self.portal_cooldown = self.portal_cooldown.saturating_sub(1);
            self.teleport_cooldown = self.teleport_cooldown.saturating_sub(1);
            for portal in &mut self.portals {
                portal.touched = matches!(portal.portal_type, 3 | 10)
                    && portal_bounds_contains(portal, self.player.x, self.player.y);
            }
            if !can_use_portal || self.portal_cooldown != 0 {
                continue;
            }
            if self.automatic_portal_entry_blocked {
                self.automatic_portal_entry_blocked = select_portal(
                    &self.portals,
                    self.player.x,
                    self.player.y,
                    false,
                    &self.regular_portal_frames,
                )
                .is_some();
                if self.automatic_portal_entry_blocked && !up_pressed {
                    continue;
                }
            }
            let Some(portal) = select_portal(
                &self.portals,
                self.player.x,
                self.player.y,
                up_pressed,
                &self.regular_portal_frames,
            ) else {
                continue;
            };
            if portal.target_map_id == self.map_id && !matches!(portal.portal_type, 7..=9 | 11) {
                let Some(target) = self
                    .portals
                    .iter()
                    .find(|target| target.name == portal.target_name)
                else {
                    continue;
                };
                self.portal_cooldown = 48;
                return Some(PortalWarp::SameMap {
                    x: target.x,
                    y: target.y - 30.0,
                });
            }
            self.portal_cooldown = 48;
            return Some(PortalWarp::ChangeMap {
                map_id: portal.target_map_id,
                portal_name: portal.name.clone(),
            });
        }
        None
    }

    pub(super) fn is_touch_portal_at_player(&self) -> bool {
        select_portal(
            &self.portals,
            self.player.x,
            self.player.y,
            false,
            &self.regular_portal_frames,
        )
        .is_some()
    }

    pub(super) fn apply_use_movement(
        &mut self,
        skill_id: i32,
        teleport_range: i16,
        left: bool,
        right: bool,
        up: bool,
        down: bool,
    ) -> bool {
        if skill_id == 4_111_006 {
            if self.player.on_ground || self.flash_jump_used_in_air {
                return false;
            }
            let direction = if left {
                -1.0
            } else if right {
                1.0
            } else if self.facing_right {
                1.0
            } else {
                -1.0
            };
            self.player.horizontal_speed = direction * 4.5;
            self.flash_jump_used_in_air = true;
            if self.player.vertical_speed > 0.0 {
                self.player.vertical_speed = -2.0;
            }
            return true;
        }
        if !is_teleport_skill(skill_id) || self.teleport_cooldown > 0 {
            return false;
        }
        let target = {
            let Some(footholds) = self.footholds.as_ref() else {
                return false;
            };
            let current_x = rounded_i16(self.player.x);
            let current_y = rounded_i16(self.player.y);
            let border = footholds.bounds().bottom;
            if up || down {
                let ground = if up {
                    footholds
                        .find_above(f64::from(current_x), f64::from(current_y.saturating_sub(1)))
                        .map(|(_, ground)| ground)
                } else {
                    footholds
                        .find_below(f64::from(current_x), f64::from(current_y.saturating_add(3)))
                        .map(|(_, ground)| ground)
                };
                let Some(ground) = ground else {
                    return false;
                };
                let target_y = (ground
                    .trunc()
                    .clamp(f64::from(i16::MIN), f64::from(i16::MAX))
                    as i16)
                    .saturating_sub(1);
                let delta_y = if up {
                    i32::from(current_y) - i32::from(target_y)
                } else {
                    i32::from(target_y) - i32::from(current_y)
                };
                (target_y < border && delta_y > 0 && delta_y <= i32::from(teleport_range))
                    .then_some((current_x, target_y))
            } else {
                let direction = if left {
                    -1_i32
                } else if right {
                    1_i32
                } else if self.facing_right {
                    1_i32
                } else {
                    -1_i32
                };
                if !self.player.on_ground || self.local_ladder.is_some() {
                    let Some(x) = footholds.airborne_horizontal_teleport_x(
                        current_x,
                        current_y,
                        direction,
                        teleport_range,
                    ) else {
                        return false;
                    };
                    self.player.x = f64::from(x);
                    self.player.previous_x = self.player.x;
                    self.player.previous_y = self.player.y;
                    self.player.horizontal_speed = 0.0;
                    if let Some(ladder) = self.local_ladder.take() {
                        self.climb_cooldown = 32;
                        self.cooldown_ladder = Some(ladder);
                        self.player.mode = PhysicsMode::Normal;
                    }
                    self.player.on_ground = false;
                    self.player.foothold_id = 0;
                    self.player.foothold_slope = 0.0;
                    self.player.ground_below = footholds
                        .find_below(self.player.x, self.player.y)
                        .map_or(f64::from(border), |(_, height)| height);
                    self.last_movement = None;
                    self.automatic_portal_entry_blocked = select_portal(
                        &self.portals,
                        self.player.x,
                        self.player.y,
                        false,
                        &self.regular_portal_frames,
                    )
                    .is_some();
                    self.teleport_cooldown = 44;
                    return true;
                }
                let Some((x, ground)) = footholds.horizontal_teleport_target(
                    current_x,
                    current_y,
                    direction,
                    teleport_range,
                ) else {
                    return false;
                };
                self.respawn_at_portal(f64::from(x), ground);
                self.teleport_cooldown = 44;
                return true;
            }
        };
        let Some((x, y)) = target else {
            return false;
        };
        if x == rounded_i16(self.player.x) && y == rounded_i16(self.player.y) {
            return false;
        }
        self.respawn_at_portal(f64::from(x), f64::from(y));
        self.teleport_cooldown = 44;
        true
    }

    pub(super) fn reset_flash_jump_on_ground(&mut self) {
        if self.player.on_ground {
            self.flash_jump_used_in_air = false;
        }
    }

    pub(super) fn respawn_at_portal(&mut self, x: f64, spawn_y: f64) {
        self.rush_movement = None;
        self.wings_glide = None;
        self.local_ladder = None;
        self.climb_cooldown = 0;
        self.cooldown_ladder = None;
        let (y, foothold_id) = if let Some(footholds) = self.footholds.as_ref() {
            footholds
                .find_below(x, spawn_y)
                .map(|(id, ground_y)| (ground_y - 1.0, id))
                .unwrap_or_else(|| {
                    (
                        f64::from(footholds.y_below(rounded_i16(x), rounded_i16(spawn_y))),
                        0,
                    )
                })
        } else {
            (spawn_y, 0)
        };
        self.player.x = x;
        self.player.y = y;
        self.player.previous_x = x;
        self.player.previous_y = y;
        self.player.horizontal_speed = 0.0;
        self.player.vertical_speed = 0.0;
        self.player.foothold_id = foothold_id;
        self.player.foothold_slope = self
            .footholds
            .as_ref()
            .and_then(|footholds| footholds.get(foothold_id))
            .map_or(0.0, |foothold| foothold.slope());
        self.player.ground_below = y + 1.0;
        self.player.on_ground = foothold_id != 0;
        self.player.mode = PhysicsMode::Normal;
        self.last_movement = None;
        self.automatic_portal_entry_blocked = select_portal(
            &self.portals,
            self.player.x,
            self.player.y,
            false,
            &self.regular_portal_frames,
        )
        .is_some();
    }

    pub(super) fn set_facing(&mut self, right: bool, draws: &mut [(usize, SpriteRect)]) {
        if self.facing_right == right {
            return;
        }
        self.facing_right = right;
        self.refresh_avatar_draws(draws);
    }

    pub(super) fn start_attack(&mut self, stance: u8, draws: &mut [(usize, SpriteRect)]) {
        self.attack_stance = self
            .avatar_frames
            .iter()
            .any(|frame| frame.motion == AvatarMotion::Attack(stance))
            .then_some(stance);
        self.attack_count = self.attack_count.wrapping_add(1);
        self.desired_avatar_motion = self
            .attack_stance
            .map_or(AvatarMotion::Stand, AvatarMotion::Attack);
        if let Some(morph) = self.local_morph.as_mut()
            && let Some(animation) = morph.animations.get_mut(&MountMotion::Attack(stance))
        {
            animation.frame_index = 0;
            animation.elapsed = Duration::ZERO;
        }
        self.active_avatar_frame =
            first_avatar_frame(&self.avatar_frames, self.desired_avatar_motion);
        self.avatar_elapsed = Duration::ZERO;
        self.refresh_avatar_draws(draws);
    }

    pub(super) fn next_attack_random(&mut self) -> f64 {
        let mut value = self.attack_random_state;
        value ^= value << 13;
        value ^= value >> 17;
        value ^= value << 5;
        self.attack_random_state = value.max(1);
        f64::from(self.attack_random_state) / f64::from(u32::MAX)
    }

    pub(super) fn advance_avatar_animation(
        &mut self,
        elapsed: Duration,
        desired: AvatarMotion,
        fallback: AvatarMotion,
        draws: &mut [(usize, SpriteRect)],
    ) {
        if self.avatar_frames.is_empty() {
            return;
        }
        if self.desired_avatar_motion != desired || self.active_avatar_frame.is_none() {
            self.desired_avatar_motion = desired;
            self.active_avatar_frame = self.first_frame_for_motion(desired);
            self.avatar_elapsed = Duration::ZERO;
            self.refresh_avatar_draws(draws);
            return;
        }

        self.avatar_elapsed = self.avatar_elapsed.saturating_add(elapsed);
        let mut changed = false;
        loop {
            let Some(active) = self.active_avatar_frame else {
                break;
            };
            let delay = self.avatar_frames[active].delay;
            if self.avatar_elapsed < delay {
                break;
            }
            self.avatar_elapsed -= delay;
            let motion = self.avatar_frames[active].motion;
            let next = if matches!(motion, AvatarMotion::Attack(_)) {
                (active + 1..self.avatar_frames.len())
                    .find(|candidate| self.avatar_frames[*candidate].motion == motion)
            } else {
                (1..=self.avatar_frames.len())
                    .map(|offset| (active + offset) % self.avatar_frames.len())
                    .find(|candidate| self.avatar_frames[*candidate].motion == motion)
            };
            let Some(next) = next else {
                if matches!(motion, AvatarMotion::Attack(_)) {
                    self.attack_stance = None;
                    self.desired_avatar_motion = fallback;
                    self.active_avatar_frame = self.first_frame_for_motion(fallback);
                    self.avatar_elapsed = Duration::ZERO;
                    changed = true;
                }
                break;
            };
            self.active_avatar_frame = Some(next);
            changed = true;
        }
        if changed {
            self.refresh_avatar_draws(draws);
        }
    }

    pub(super) fn advance_local_death_art(&mut self, updates: u8) {
        if let Some(art) = self.local_death_art.as_mut() {
            art.advance(updates);
        }
    }

    pub(super) fn apply_remote_movement(
        &mut self,
        movement: openstory_protocol::RemoteCharacterMovement,
    ) {
        let footholds = self.footholds.as_ref();
        let Some(player) = self.remote_players.get_mut(&movement.id) else {
            return;
        };
        for fragment in movement.fragments {
            if fragment.kind == openstory_protocol::MovementKind::None {
                continue;
            }
            player.previous_x = player.target_x;
            player.previous_y = player.target_y;
            player.target_x = f64::from(fragment.x);
            player.target_y = f64::from(fragment.y);
            let dx = player.target_x - player.x;
            let dy = player.target_y - player.y;
            if fragment.kind == openstory_protocol::MovementKind::Teleport
                || dx * dx + dy * dy > 200.0 * 200.0
            {
                player.x = player.target_x;
                player.y = player.target_y;
                player.recoil_offset_x = 0.0;
                player.recoil_velocity_x = 0.0;
            }
            if fragment.foothold != 0 {
                player.foothold = fragment.foothold;
            }
            let was_dead = player.dead;
            player.dead = fragment.stance & !1 == 18;
            if player.dead && !was_dead {
                player.attack_stance = None;
                if let Some(art) = player.death_art.as_mut() {
                    art.reset();
                }
            }
            player.stance = fragment.stance;
            player.facing_left = fragment.stance & 1 != 0;
            // Movement updates can arrive while a remote attack animation is
            // still playing (for example, an actor that keeps walking between
            // casts). Let the attack finish; advance_remote_players clears
            // attack_stance when its final frame has elapsed.
            if player.dead {
                player.snap_to_ground_if_needed(footholds);
            }
        }
    }

    pub(super) fn target_hit_effects(
        skill_id: i32,
        effects: &Arc<Vec<SkillHitEffectAnimation>>,
        target_index: usize,
    ) -> Arc<Vec<SkillHitEffectAnimation>> {
        if skill_id == 3_101_005 && target_index > 0 {
            return Arc::new(Vec::new());
        }
        if skill_id == 3_221_001 && !effects.is_empty() {
            return Arc::new(vec![effects[target_index.min(effects.len() - 1)].clone()]);
        }
        if skill_id != 4_211_004 || effects.len() <= 1 {
            return Arc::clone(effects);
        }
        Arc::new(vec![
            effects[0].clone(),
            effects[1 + target_index % (effects.len() - 1)].clone(),
        ])
    }

    pub(super) fn apply_remote_attack(
        &mut self,
        attack: openstory_protocol::RemoteCharacterAttack,
        projectile_frames: Option<Vec<ProjectileFrameRuntime>>,
        skill_hit_effects: Vec<SkillHitEffectAnimation>,
        hit_delays: Vec<Duration>,
        visual_stance: Option<u8>,
        knockback_chance: f64,
    ) {
        let hit_effect_flip = attack.to_left;
        let skill_hit_effects = Arc::new(skill_hit_effects);
        let source_position = self
            .remote_players
            .get(&attack.attacker_id)
            .map(|player| (player.x, player.y));
        // The server sends targets in map order rather than hit order. Recover
        // The first struck monster for each exploding arrow from its flight path.
        let exploding_arrow_primary = self.exploding_arrow_remote_primary(&attack);
        if let Some(player) = self.remote_players.get_mut(&attack.attacker_id) {
            player.facing_left = attack.to_left;
            player.attack_speed = attack.speed;
            let stance = visual_stance
                .filter(|visual| {
                    player
                        .avatar_frames
                        .iter()
                        .any(|frame| frame.motion == AvatarMotion::Attack(*visual))
                })
                .unwrap_or(attack.stance);
            let default_rate = projectile_speed_scale(attack.speed);
            player.attack_animation_rate = standard_spell_duration(attack.skill_id, attack.speed)
                .map_or(default_rate, |duration| {
                    action_animation_rate(&player.avatar_frames, stance, duration, default_rate)
                });
            player.attack_stance = Some(stance);
            if let Some(morph) = player.morph.as_mut()
                && let Some(animation) = morph.animations.get_mut(&MountMotion::Attack(stance))
            {
                animation.frame_index = 0;
                animation.elapsed = Duration::ZERO;
            }
            player.desired_avatar_motion = AvatarMotion::Attack(stance);
            player.active_avatar_frame =
                first_avatar_frame(&player.avatar_frames, player.desired_avatar_motion);
            player.avatar_elapsed = Duration::ZERO;
        }
        let has_projectile = projectile_frames
            .as_ref()
            .is_some_and(|frames| !frames.is_empty())
            && (attack.attack_type == openstory_protocol::RemoteAttackType::Ranged
                || attack.bullet_id > 0
                || attack.skill_id > 0);
        if let (Some(frames), Some((source_x, source_y))) = (projectile_frames, source_position) {
            let targets = attack
                .targets
                .iter()
                .filter(|target| {
                    exploding_arrow_primary.is_none_or(|primary| target.object_id == primary.0)
                })
                .filter_map(|target| {
                    self.mobs
                        .get(&target.object_id)
                        .map(|mob| (mob.x, mob.y - 24.0, target.damage_lines.len().min(15)))
                })
                .take(15)
                .collect::<Vec<_>>();
            if targets.is_empty() {
                for hit_index in 0..usize::from(attack.hit_count.max(1)) {
                    self.launch_projectile_from(
                        frames.clone(),
                        source_x,
                        source_y,
                        source_x
                            + if attack.to_left { -1.0 } else { 1.0 }
                                * if attack.skill_id == 2_101_004 {
                                    300.0
                                } else {
                                    400.0
                                },
                        source_y - 26.0,
                        attack.speed,
                        hit_delays.get(hit_index).copied().unwrap_or_default(),
                        true,
                    );
                }
            } else {
                for (target_x, target_y, target_hit_count) in targets {
                    for hit_index in 0..target_hit_count {
                        self.launch_projectile_from(
                            frames.clone(),
                            source_x,
                            source_y,
                            target_x,
                            target_y,
                            attack.speed,
                            hit_delays.get(hit_index).copied().unwrap_or_default(),
                            true,
                        );
                    }
                }
            }
        }
        let mut ordered_targets = attack.targets;
        if let Some(primary) = exploding_arrow_primary {
            ordered_targets.sort_by_key(|target| (target.object_id != primary.0, target.object_id));
        }
        if attack.skill_id == 3_221_001
            && let Some((source_x, _)) = source_position
        {
            ordered_targets.sort_by(|a, b| {
                let distance = |object_id| {
                    self.mobs
                        .get(&object_id)
                        .map_or(f64::INFINITY, |mob| (mob.x - source_x).abs())
                };
                distance(a.object_id)
                    .total_cmp(&distance(b.object_id))
                    .then_with(|| a.object_id.cmp(&b.object_id))
            });
        }
        for (target_index, target) in ordered_targets.into_iter().enumerate() {
            let target_hit_effects =
                Self::target_hit_effects(attack.skill_id, &skill_hit_effects, target_index);
            let projectile_travel = if has_projectile {
                source_position
                    .zip(self.mobs.get(&target.object_id).map(|mob| (mob.x, mob.y)))
                    .map_or(Duration::ZERO, |((source_x, _), (target_x, _))| {
                        projectile_flight_duration(
                            source_x,
                            exploding_arrow_primary.map_or(target_x, |primary| primary.1),
                            attack.speed,
                        )
                    })
            } else {
                Duration::ZERO
            };
            if source_position.is_some()
                && target.damage_lines.iter().any(|damage| damage.damage > 0)
            {
                self.mark_mob_attacked(target.object_id);
            }
            let mut stack_offset = 0.0;
            for (hit_index, damage) in target.damage_lines.into_iter().enumerate() {
                let critical = damage.critical
                    && attack.attack_type != openstory_protocol::RemoteAttackType::Magic;
                let mob_damage = openstory_protocol::MobDamage {
                    object_id: target.object_id,
                    damage: damage.damage,
                };
                let force_knockback = damage.damage > 0
                    && (!is_ninja_storm(attack.skill_id)
                        || self
                            .mobs
                            .get(&target.object_id)
                            .is_some_and(|mob| !mob.traits.boss))
                    && knockback_chance > 0.0
                    && self.next_attack_random() < knockback_chance;
                self.schedule_mob_attack_impact_with_knockback(
                    target.object_id,
                    Arc::clone(&target_hit_effects),
                    hit_effect_flip,
                    source_position.map(|(x, _)| x),
                    Some((mob_damage, critical, stack_offset)),
                    has_projectile,
                    hit_delays
                        .get(hit_index)
                        .copied()
                        .unwrap_or_default()
                        .saturating_add(projectile_travel),
                    force_knockback,
                );
                stack_offset += if critical { 36.0 } else { 30.0 };
            }
        }
    }

    pub(super) fn advance_background_positions(
        &mut self,
        camera_delta_x: f32,
        camera_delta_y: f32,
        updates: u8,
        draws: &mut [(usize, SpriteRect)],
    ) {
        let elapsed_updates = f64::from(updates);
        for background in &mut self.map_backgrounds {
            let raw_delta_x = if background.horizontal_mobile {
                f64::from(camera_delta_x)
                    + if background.active {
                        f64::from(background.horizontal_speed) * elapsed_updates
                    } else {
                        0.0
                    }
            } else {
                -f64::from(camera_delta_x) * f64::from(background.horizontal_parallax) / 100.0
            };
            let raw_delta_y = if background.vertical_mobile {
                f64::from(camera_delta_y)
                    + if background.active {
                        f64::from(background.vertical_speed) * elapsed_updates
                    } else {
                        0.0
                    }
            } else {
                -f64::from(camera_delta_y) * f64::from(background.vertical_parallax) / 100.0
            };
            if raw_delta_x == 0.0 && raw_delta_y == 0.0 {
                continue;
            }
            background.horizontal_offset += raw_delta_x;
            background.vertical_offset += raw_delta_y;
            for frame in &background.frames {
                let Some(tiles) = draws.get_mut(frame.sprites.clone()) else {
                    continue;
                };
                let Some((_, first)) = tiles.first() else {
                    continue;
                };
                let x = map_background_origin(
                    frame.origin.0 + background.horizontal_offset,
                    frame.repeat_x,
                    first.width,
                );
                let y = map_background_origin(
                    frame.origin.1 + background.vertical_offset,
                    frame.repeat_y,
                    first.height,
                );
                for (index, (_, rect)) in tiles.iter_mut().enumerate() {
                    (rect.x, rect.y) = frame.tile_position((x, y), index);
                }
            }
        }
    }

    pub(super) fn advance_remote_players(&mut self, updates: u8) {
        advance_face_expression(&mut self.local_face_expression, updates);
        let aura_elapsed = Duration::from_millis(8 * u64::from(updates));
        if let Some(mount) = self.local_mount.as_mut() {
            mount.advance(
                MountLookRuntime::motion_for_avatar(self.desired_avatar_motion),
                aura_elapsed,
            );
        }
        if let Some(morph) = self.local_morph.as_mut() {
            morph.advance(
                MountLookRuntime::motion_for_morph(self.desired_avatar_motion),
                if matches!(self.desired_avatar_motion, AvatarMotion::Attack(_)) {
                    aura_elapsed.mul_f64(self.attack_animation_rate.max(0.01))
                } else {
                    aura_elapsed
                },
            );
        }
        if let Some(aura) = self.local_item_aura.as_mut() {
            aura.advance(aura_elapsed);
        }
        for player in self.remote_players.values_mut() {
            advance_face_expression(&mut player.face_expression, updates);
            if player.dead
                && let Some(art) = player.death_art.as_mut()
            {
                art.advance(updates);
            }
            if let Some(aura) = player.item_aura.as_mut() {
                aura.advance(aura_elapsed);
            }
            player.invincibility_remaining = player
                .invincibility_remaining
                .saturating_sub(Duration::from_millis(8 * u64::from(updates)));
            player.speech_bubble_remaining = player.speech_bubble_remaining.and_then(|remaining| {
                let remaining =
                    remaining.saturating_sub(Duration::from_millis(8 * u64::from(updates)));
                (!remaining.is_zero()).then_some(remaining)
            });
            let mut horizontal_animation_elapsed = Duration::ZERO;
            let mut vertical_animation_elapsed = Duration::ZERO;
            for _ in 0..updates {
                let horizontal_speed = (player.target_x - player.x) * 0.18;
                let vertical_speed = (player.target_y - player.y) * 0.18;
                player.x += horizontal_speed;
                player.y += vertical_speed;
                horizontal_animation_elapsed = horizontal_animation_elapsed
                    .saturating_add(character_movement_animation_elapsed(horizontal_speed.abs()));
                vertical_animation_elapsed = vertical_animation_elapsed
                    .saturating_add(character_movement_animation_elapsed(vertical_speed.abs()));
                if player.recoil_velocity_x.abs() >= 0.05 {
                    player.recoil_offset_x += player.recoil_velocity_x;
                    player.recoil_velocity_x *= 0.82;
                } else {
                    player.recoil_velocity_x = 0.0;
                    player.recoil_offset_x *= 0.72;
                    if player.recoil_offset_x.abs() < 0.1 {
                        player.recoil_offset_x = 0.0;
                    }
                }
            }
            let desired = player
                .attack_stance
                .map(AvatarMotion::Attack)
                .unwrap_or_else(|| avatar_motion_for_stance(player.stance));
            if let Some(mount) = player.mount.as_mut() {
                mount.advance(
                    MountLookRuntime::motion_for_avatar(desired),
                    Duration::from_millis(8 * u64::from(updates)),
                );
            }
            if let Some(morph) = player.morph.as_mut() {
                let elapsed = Duration::from_secs_f64(
                    0.008
                        * f64::from(updates)
                        * if player.attack_stance.is_some() {
                            player.attack_animation_rate.max(0.01)
                        } else {
                            1.0
                        },
                );
                morph.advance(MountLookRuntime::motion_for_morph(desired), elapsed);
            }
            if desired != player.desired_avatar_motion || player.active_avatar_frame.is_none() {
                player.desired_avatar_motion = desired;
                player.active_avatar_frame = first_avatar_frame(&player.avatar_frames, desired);
                player.avatar_elapsed = Duration::ZERO;
                continue;
            }
            let stance_elapsed = if player.attack_stance.is_some() {
                Duration::from_secs_f64(0.008 * player.attack_animation_rate * f64::from(updates))
            } else {
                match desired {
                    AvatarMotion::Walk => horizontal_animation_elapsed,
                    AvatarMotion::Ladder | AvatarMotion::Rope => vertical_animation_elapsed,
                    _ => Duration::from_millis(8 * u64::from(updates)),
                }
            };
            player.avatar_elapsed = player.avatar_elapsed.saturating_add(stance_elapsed);
            loop {
                let Some(active) = player.active_avatar_frame else {
                    break;
                };
                let delay = player.avatar_frames[active].delay;
                if player.avatar_elapsed < delay {
                    break;
                }
                player.avatar_elapsed -= delay;
                let motion = player.avatar_frames[active].motion;
                let next = match motion {
                    AvatarMotion::Attack(_) => (active + 1..player.avatar_frames.len())
                        .find(|candidate| player.avatar_frames[*candidate].motion == motion),
                    _ => (1..=player.avatar_frames.len())
                        .map(|offset| (active + offset) % player.avatar_frames.len())
                        .find(|candidate| player.avatar_frames[*candidate].motion == motion),
                };
                let Some(next) = next else {
                    if matches!(motion, AvatarMotion::Attack(_)) {
                        player.attack_stance = None;
                        player.desired_avatar_motion = avatar_motion_for_stance(player.stance);
                        player.active_avatar_frame =
                            first_avatar_frame(&player.avatar_frames, player.desired_avatar_motion);
                        player.avatar_elapsed = Duration::ZERO;
                    }
                    break;
                };
                player.active_avatar_frame = Some(next);
            }
        }
    }

    pub(super) fn advance_npcs(&mut self, updates: u8) {
        let footholds = self.footholds.as_ref();
        for npc in self.npcs.values_mut() {
            for _ in 0..updates {
                if let Some(footholds) = footholds {
                    PhysicsEngine.move_body(footholds, &mut npc.body);
                } else {
                    npc.body.previous_x = npc.body.x;
                    npc.body.previous_y = npc.body.y;
                    npc.body.x += npc.body.horizontal_speed;
                    npc.body.y += npc.body.vertical_speed;
                }
                if npc.motion.is_walking() && !npc.body.flags.turn_at_edges {
                    npc.flipped = !npc.flipped;
                    npc.body.horizontal_speed = if npc.flipped { 1.0 } else { -1.0 };
                    npc.body.flags.turn_at_edges = true;
                }
                npc.x = npc.body.x;
                npc.y = npc.body.y;
                npc.foothold = npc.body.foothold_id;

                if !npc.frames().is_empty() {
                    npc.elapsed = npc.elapsed.saturating_add(Duration::from_millis(8));
                    loop {
                        let frame_count = npc.frames().len();
                        let Some(delay) =
                            npc.frames().get(npc.frame_index).map(|frame| frame.delay)
                        else {
                            break;
                        };
                        if npc.elapsed < delay {
                            break;
                        }
                        npc.elapsed -= delay;
                        if npc.frame_index + 1 < frame_count {
                            npc.frame_index += 1;
                        } else {
                            // The legacy NPC animation is one-shot: after a
                            // clip completes it chooses another authored NX state.
                            npc.frame_index = 0;
                            if let Some(next) = npc.next_random_motion() {
                                npc.set_motion(next);
                            }
                        }
                    }
                }
                if npc.quest_mark_frames.len() >= 2 {
                    npc.quest_mark_elapsed = npc
                        .quest_mark_elapsed
                        .saturating_add(Duration::from_millis(8));
                    loop {
                        let Some(delay) = npc
                            .quest_mark_frames
                            .get(npc.quest_mark_frame_index)
                            .map(|frame| frame.delay)
                        else {
                            break;
                        };
                        if npc.quest_mark_elapsed < delay {
                            break;
                        }
                        npc.quest_mark_elapsed -= delay;
                        npc.quest_mark_frame_index =
                            (npc.quest_mark_frame_index + 1) % npc.quest_mark_frames.len();
                    }
                }
            }
        }
    }

    pub(super) fn advance_hired_merchants(&mut self, updates: u8) {
        let elapsed = Duration::from_millis(8 * u64::from(updates));
        for merchant in self.hired_merchants.values_mut() {
            if merchant.frames.len() < 2 {
                continue;
            }
            merchant.elapsed = merchant.elapsed.saturating_add(elapsed);
            loop {
                let Some(delay) = merchant
                    .frames
                    .get(merchant.frame_index)
                    .map(|frame| frame.delay)
                else {
                    break;
                };
                if merchant.elapsed < delay {
                    break;
                }
                merchant.elapsed -= delay;
                merchant.frame_index = (merchant.frame_index + 1) % merchant.frames.len();
            }
        }
    }

    pub(super) fn advance_quest_clear_effect(&mut self, updates: u8) {
        let mut finished = false;
        if let Some(effect) = self.quest_clear_effect.as_mut() {
            for _ in 0..updates {
                effect.elapsed = effect.elapsed.saturating_add(Duration::from_millis(8));
                loop {
                    let Some(frame) = effect.frames.get(effect.frame_index) else {
                        finished = true;
                        break;
                    };
                    if effect.elapsed < frame.delay {
                        break;
                    }
                    effect.elapsed -= frame.delay;
                    if effect.frame_index + 1 >= effect.frames.len() {
                        finished = true;
                        break;
                    }
                    effect.frame_index += 1;
                }
                if finished {
                    break;
                }
            }
        }
        if finished {
            self.quest_clear_effect = None;
        }
    }

    pub(super) fn apply_npc_action(&mut self, action: openstory_protocol::NpcAction) {
        let Some(action_code) = action.action else {
            return;
        };
        let motion = match action_code {
            1 => NpcMotion::Move,
            2 => NpcMotion::Say,
            _ => NpcMotion::Stand,
        };
        if let Some(npc) = self.npcs.get_mut(&action.object_id) {
            npc.set_motion(motion);
        }
    }

    pub(super) fn set_remote_chair(&mut self, character_id: i32, item_id: i32) {
        let Some(player) = self.remote_players.get_mut(&character_id) else {
            return;
        };
        player.stance = if item_id > 0 { 20 } else { 0 };
        player.attack_stance = None;
        player.desired_avatar_motion = if item_id > 0 {
            AvatarMotion::Sit
        } else {
            AvatarMotion::Stand
        };
        player.active_avatar_frame =
            first_avatar_frame(&player.avatar_frames, player.desired_avatar_motion);
        player.avatar_elapsed = Duration::ZERO;
    }

    pub(super) fn mark_npcs_scriptable(&mut self, npc_ids: &[i32]) {
        self.scriptable_npc_ids.extend(npc_ids.iter().copied());
        for npc in self.npcs.values_mut() {
            if self.scriptable_npc_ids.contains(&npc.npc_id) {
                npc.scripted = true;
            }
        }
    }

    pub(super) fn npc_at(&self, point: Point) -> Option<i32> {
        let camera_bias_x = self.camera_offset.0 + self.player.x as f32 - 512.0;
        let camera_bias_y = self.camera_offset.1 + self.player.y as f32 - GAMEPLAY_CAMERA_CENTER_Y;
        self.npcs
            .iter()
            .filter_map(|(object_id, npc)| {
                let frame = npc.frames().get(npc.frame_index)?;
                let offset_x = (npc.x - self.player.x) as f32 + camera_bias_x;
                let offset_y = (npc.y - self.player.y) as f32 + camera_bias_y;
                let sprite_contains = |rect: &SpriteRect, flip: bool| {
                    let x = if flip {
                        1024.0 - (rect.x + rect.width) + offset_x
                    } else {
                        rect.x + offset_x
                    };
                    rect_contains(
                        SpriteRect {
                            x,
                            y: rect.y + offset_y,
                            width: rect.width,
                            height: rect.height,
                            blend_mode: rect.blend_mode,
                        },
                        point,
                    )
                };
                let on_npc = frame
                    .sprites
                    .iter()
                    .any(|(_, rect)| sprite_contains(rect, npc.flipped));
                let on_quest_mark = npc
                    .quest_mark_frames
                    .get(npc.quest_mark_frame_index)
                    .is_some_and(|mark| {
                        mark.sprites
                            .iter()
                            .any(|(_, rect)| sprite_contains(rect, false))
                    });
                (on_npc || on_quest_mark)
                    // Prefer a server-marked or NX-scripted NPC when hitboxes
                    // overlap, while still allowing the legacy click-to-talk
                    // action on NPCs whose scripts are provided by the server.
                    .then_some((*object_id, npc.scripted))
            })
            .max_by_key(|(_, scripted)| *scripted)
            .map(|(object_id, _)| object_id)
    }

    pub(super) fn hired_merchant_at(&self, point: Point) -> Option<i32> {
        let camera_bias_x = self.camera_offset.0 + self.player.x as f32 - 512.0;
        let camera_bias_y = self.camera_offset.1 + self.player.y as f32 - GAMEPLAY_CAMERA_CENTER_Y;
        self.hired_merchants
            .iter()
            .filter_map(|(&owner_id, merchant)| {
                let x = 512.0 + (merchant.x - self.player.x) as f32 + camera_bias_x;
                let y =
                    GAMEPLAY_CAMERA_CENTER_Y + (merchant.y - self.player.y) as f32 + camera_bias_y;
                (point.x >= x - 28.0 && point.x <= x + 28.0 && point.y >= y - 85.0 && point.y <= y)
                    .then_some((owner_id, (point.x - x).abs() + (point.y - y).abs()))
            })
            .min_by(|left, right| left.1.total_cmp(&right.1))
            .map(|(owner_id, _)| owner_id)
    }

    pub(super) fn personal_shop_at(&self, point: Point) -> Option<i32> {
        let camera_bias_x = self.camera_offset.0 + self.player.x as f32 - 512.0;
        let camera_bias_y = self.camera_offset.1 + self.player.y as f32 - GAMEPLAY_CAMERA_CENTER_Y;
        self.remote_players
            .values()
            .filter_map(|player| {
                let room = player.mini_room.as_ref()?;
                if room.room_type != 4 {
                    return None;
                }
                let x = 512.0 + player.x as f32 + player.recoil_offset_x as f32
                    - self.player.x as f32
                    + camera_bias_x;
                let y = GAMEPLAY_CAMERA_CENTER_Y + player.y as f32 - self.player.y as f32
                    + camera_bias_y;
                (point.x >= x - 30.0 && point.x <= x + 30.0 && point.y >= y - 70.0 && point.y <= y)
                    .then_some((room.object_id, (point.x - x).abs() + (point.y - y).abs()))
            })
            .min_by(|left, right| left.1.total_cmp(&right.1))
            .map(|(object_id, _)| object_id)
    }

    pub(super) fn remote_character_at(&self, point: Point) -> Option<i32> {
        let camera_bias_x = self.camera_offset.0 + self.player.x as f32 - 512.0;
        let camera_bias_y = self.camera_offset.1 + self.player.y as f32 - GAMEPLAY_CAMERA_CENTER_Y;
        self.remote_players
            .iter()
            .filter_map(|(&character_id, player)| {
                let x = 512.0 + player.x as f32 + player.recoil_offset_x as f32
                    - self.player.x as f32
                    + camera_bias_x;
                let y = GAMEPLAY_CAMERA_CENTER_Y + player.y as f32 - self.player.y as f32
                    + camera_bias_y;
                (point.x >= x - 30.0 && point.x <= x + 30.0 && point.y >= y - 70.0 && point.y <= y)
                    .then_some((character_id, (point.x - x).abs() + (point.y - y).abs()))
            })
            .min_by(|left, right| left.1.total_cmp(&right.1))
            .map(|(character_id, _)| character_id)
    }

    pub(super) fn refresh_existing_drop(
        &mut self,
        spawn: openstory_protocol::MapDropSpawn,
    ) -> bool {
        // Legacy MapDrops reactivates an existing object without rebuilding its
        // motion, icon, or ownership state. Active map drops need no further work.
        self.drops.contains_key(&spawn.object_id)
    }

    pub(super) fn spawn_drop(
        &mut self,
        spawn: openstory_protocol::MapDropSpawn,
        frames: Vec<DropFrameRuntime>,
        required_level: Option<i64>,
        pet_pickup_blocked: bool,
    ) {
        let mut body = PhysicsBody::new(f64::from(spawn.source_x), f64::from(spawn.source_y) - 4.0);
        body.horizontal_speed = (f64::from(spawn.destination_x) - f64::from(spawn.source_x)) / 48.0;
        body.vertical_speed = -5.0;
        if spawn.mode == 2 {
            body.x = f64::from(spawn.destination_x);
            body.y = f64::from(spawn.destination_y) - 4.0;
            body.previous_x = body.x;
            body.previous_y = body.y;
            body.mode = PhysicsMode::Fixated;
            body.horizontal_speed = 0.0;
            body.vertical_speed = 0.0;
        }
        let mut drop = MapDropRuntime {
            item_id: spawn.item_id,
            owner_id: spawn.owner_id,
            required_level,
            meso: spawn.meso,
            pet_pickup_blocked,
            x: f64::from(spawn.source_x),
            y: f64::from(spawn.source_y) - 4.0,
            destination_x: f64::from(spawn.destination_x),
            destination_y: f64::from(spawn.destination_y) - 4.0,
            body,
            frames,
            frame_index: 0,
            frame_elapsed: Duration::ZERO,
            motion: DropMotion::Falling {
                elapsed: Duration::ZERO,
            },
            pickup_attempt: None,
            pet_pickup_attempt: None,
        };
        if spawn.mode == 2 {
            drop.x = drop.destination_x;
            drop.y = drop.destination_y;
            drop.motion = DropMotion::Floating { phase: 0.0 };
        } else if spawn.mode == 3 {
            drop.motion = DropMotion::PickedUp {
                mode: 0,
                looter_id: None,
                elapsed: Duration::ZERO,
            };
        }
        for pet in self.pets.values_mut() {
            pet.failed_loot_drops.remove(&spawn.object_id);
        }
        self.drops.insert(spawn.object_id, drop);
    }

    pub(super) fn remove_drop(&mut self, update: openstory_protocol::MapDropRemove) {
        if update.looted_by_pet || update.mode == 5 {
            // Pet pickups use removal mode 5. Fade the confirmed drop locally
            // instead of deleting it outright so the pickup is visible.
            if let Some(drop) = self.drops.get_mut(&update.object_id) {
                drop.body.mode = PhysicsMode::Fixated;
                drop.body.horizontal_speed = 0.0;
                drop.body.vertical_speed = 0.0;
                drop.motion = DropMotion::PickedUp {
                    mode: 0,
                    looter_id: None,
                    elapsed: Duration::ZERO,
                };
            }
            return;
        }

        match update.mode {
            1 => {
                self.drops.remove(&update.object_id);
            }
            0 | 2 => {
                if let Some(drop) = self.drops.get_mut(&update.object_id) {
                    if update.mode == 2 {
                        drop.body.mode = PhysicsMode::Normal;
                        drop.body.vertical_speed = -4.5;
                    }
                    drop.motion = DropMotion::PickedUp {
                        mode: update.mode,
                        looter_id: update.looter_id,
                        elapsed: Duration::ZERO,
                    };
                }
            }
            _ => {}
        }
    }

    pub(super) fn mark_drop_pickup_attempt(&mut self, object_id: i32) {
        if let Some(drop) = self.drops.get_mut(&object_id) {
            drop.pickup_attempt = Some(Instant::now());
        }
    }

    pub(super) fn loot_drop_snapshots(&self) -> Vec<LootDropSnapshot> {
        self.drops
            .iter()
            .map(|(&object_id, drop)| LootDropSnapshot {
                object_id,
                item_id: drop.item_id,
                required_level: drop.required_level,
                meso: drop.meso,
                pet_pickup_blocked: drop.pet_pickup_blocked,
                x: drop.x,
                y: drop.y,
                picked_up: matches!(drop.motion, DropMotion::PickedUp { .. }),
                pickup_attempt: drop.pickup_attempt,
                pet_pickup_attempt: drop.pet_pickup_attempt,
            })
            .collect()
    }

    pub(super) fn request_player_pickup_search(&mut self) {
        if self.loot_search.player_pending {
            return;
        }
        let now = Instant::now();
        let player = (self.player.x, self.player.y);
        let drops = self.loot_drop_snapshots();
        if self.loot_search.requests.is_none() {
            self.loot_search.player_result = Some(search_player_drop(player, &drops, now));
            return;
        }
        self.loot_search
            .request_player(LootSearchRequest::Player { player, drops, now });
    }

    pub(super) fn take_player_pickup_search_result(&mut self) -> Option<Option<(i32, (f64, f64))>> {
        self.loot_search.take_player_result()
    }

    pub(super) fn player_pickup_candidate_is_valid(&self, object_id: i32) -> Option<(f64, f64)> {
        let now = Instant::now();
        let drop = self.drops.get(&object_id)?;
        let snapshot = LootDropSnapshot {
            object_id,
            item_id: drop.item_id,
            required_level: drop.required_level,
            meso: drop.meso,
            pet_pickup_blocked: drop.pet_pickup_blocked,
            x: drop.x,
            y: drop.y,
            picked_up: matches!(drop.motion, DropMotion::PickedUp { .. }),
            pickup_attempt: drop.pickup_attempt,
            pet_pickup_attempt: drop.pet_pickup_attempt,
        };
        (drop_pickup_is_available(&snapshot, now)
            && self.player.x >= drop.x
            && self.player.x <= drop.x + 32.0
            && self.player.y >= drop.y
            && self.player.y <= drop.y + 32.0)
            .then_some((drop.x, drop.y))
    }

    pub(super) fn nearest_attack_targets(
        &self,
        maximum_targets: usize,
        range: [i16; 4],
        horizontal_range_multiplier: f64,
        horizontal_range_bonus: i16,
        stepped_reach: Option<f64>,
    ) -> Vec<(i32, MobTraits, (f64, f64))> {
        if maximum_targets == 0 {
            return Vec::new();
        }
        let (range_left, range_right) = attack_horizontal_bounds(
            self.player.x,
            self.facing_right,
            range,
            horizontal_range_multiplier,
            horizontal_range_bonus,
        );
        let range_top = self.player.y + f64::from(range[2]);
        let range_bottom = self.player.y + f64::from(range[3]);
        let mut targets = self
            .mobs
            .iter()
            .filter(|(_, mob)| mob.can_target())
            .filter_map(|(object_id, mob)| {
                let (mob_left, mob_top, mob_right, mob_bottom) = mob.current_bounds()?;
                let dx = mob.x - self.player.x;
                let dy = mob.y - self.player.y;
                let rank = if let Some(reach) = stepped_reach {
                    let step = stepped_target_overlap(
                        (self.player.x, self.player.y),
                        self.facing_right,
                        reach,
                        (mob_left, mob_top, mob_right, mob_bottom),
                    )?;
                    (step, dx.abs())
                } else {
                    if !(range_left <= mob_right
                        && range_right >= mob_left
                        && range_top <= mob_bottom
                        && range_bottom >= mob_top)
                    {
                        return None;
                    }
                    (dx * dx + dy * dy, 0.0)
                };
                Some((*object_id, mob.combat_traits(), (mob.x, mob.y), rank))
            })
            .collect::<Vec<_>>();
        targets.sort_by(|left, right| {
            left.3
                .0
                .total_cmp(&right.3.0)
                .then_with(|| left.3.1.total_cmp(&right.3.1))
        });
        targets
            .into_iter()
            .take(maximum_targets.min(15))
            .map(|(object_id, traits, position, _)| (object_id, traits, position))
            .collect()
    }

    pub(super) fn nearest_undead_heal_targets(
        &self,
        maximum_targets: usize,
        range: [i16; 4],
    ) -> Vec<(i32, MobTraits, (f64, f64))> {
        let (left, right) =
            attack_horizontal_bounds(self.player.x, self.facing_right, range, 1.0, 0);
        let top = self.player.y + f64::from(range[2]);
        let bottom = self.player.y + f64::from(range[3]);
        let mut targets = self
            .mobs
            .iter()
            .filter(|(_, mob)| mob.can_target() && mob.traits.undead)
            .filter_map(|(&id, mob)| {
                let (mob_left, mob_top, mob_right, mob_bottom) = mob.current_bounds()?;
                if left > mob_right || right < mob_left || top > mob_bottom || bottom < mob_top {
                    return None;
                }
                let dx = mob.x - self.player.x;
                let dy = mob.y - self.player.y;
                Some((id, mob.combat_traits(), (mob.x, mob.y), dx * dx + dy * dy))
            })
            .collect::<Vec<_>>();
        targets.sort_by(|a, b| a.3.total_cmp(&b.3).then_with(|| a.0.cmp(&b.0)));
        targets
            .into_iter()
            .take(maximum_targets.min(15))
            .map(|(id, traits, position, _)| (id, traits, position))
            .collect()
    }

    pub(super) fn nearest_targets_at_point(
        &self,
        maximum: usize,
        position: (f64, f64),
        range: [i16; 4],
    ) -> Vec<(i32, MobTraits, (f64, f64))> {
        let (x, y) = position;
        let mut targets = self
            .mobs
            .iter()
            .filter(|(_, mob)| mob.can_target())
            .filter_map(|(&id, mob)| {
                let (left, top, right, bottom) = mob.current_bounds()?;
                if x + f64::from(range[0]) > right
                    || x + f64::from(range[1]) < left
                    || y + f64::from(range[2]) > bottom
                    || y + f64::from(range[3]) < top
                {
                    return None;
                }
                let dx = mob.x - x;
                let dy = mob.y - y;
                Some((id, mob.combat_traits(), (mob.x, mob.y), dx * dx + dy * dy))
            })
            .collect::<Vec<_>>();
        targets.sort_by(|a, b| a.3.total_cmp(&b.3).then_with(|| a.0.cmp(&b.0)));
        targets
            .into_iter()
            .take(maximum.min(15))
            .map(|(id, traits, pos, _)| (id, traits, pos))
            .collect()
    }

    pub(super) fn exploding_arrow_remote_primary(
        &self,
        attack: &openstory_protocol::RemoteCharacterAttack,
    ) -> Option<(i32, f64, f64, f64)> {
        if !is_exploding_archer_arrow(attack.skill_id) {
            return None;
        }
        let source = self
            .remote_players
            .get(&attack.attacker_id)
            .map(|player| (player.x, player.y))?;
        attack
            .targets
            .iter()
            .filter_map(|target| {
                let mob = self.mobs.get(&target.object_id)?;
                let step = stepped_target_overlap(
                    source,
                    !attack.to_left,
                    1_000.0,
                    mob.current_bounds()?,
                )?;
                Some((target.object_id, mob.x, mob.y, step))
            })
            .min_by(|a, b| {
                a.3.total_cmp(&b.3)
                    .then_with(|| (a.1 - source.0).abs().total_cmp(&(b.1 - source.0).abs()))
                    .then_with(|| a.0.cmp(&b.0))
            })
    }

    pub(super) fn exploding_arrow_targets(
        &self,
        maximum: usize,
        search_range: [i16; 4],
        multiplier: f64,
        bonus: i16,
        reach: Option<f64>,
        blast_range: [i16; 4],
    ) -> Vec<(i32, MobTraits, (f64, f64))> {
        if maximum == 0 {
            return Vec::new();
        }
        let Some(primary) = self
            .nearest_attack_targets(1, search_range, multiplier, bonus, reach)
            .into_iter()
            .next()
        else {
            return Vec::new();
        };
        let mut targets = vec![primary];
        targets.extend(
            self.nearest_targets_at_point(15, primary.2, blast_range)
                .into_iter()
                .filter(|target| target.0 != primary.0)
                .take(maximum.min(15) - 1),
        );
        targets
    }

    pub(super) fn grenade_landing(&self, held_ms: i32) -> (f64, f64) {
        // The NX archive specifies the explosion bounds but no throw velocity.
        // Approximate a short-to-long throw over one second until verified in game.
        let distance = 80.0 + 320.0 * f64::from(held_ms.clamp(0, 1000)) / 1000.0;
        let x = self.player.x
            + if self.facing_right {
                distance
            } else {
                -distance
            };
        let y = self
            .footholds
            .as_ref()
            .and_then(|tree| tree.find_below(x, self.player.y - 1.0))
            .map_or(self.player.y, |(_, y)| y);
        (x, y)
    }

    pub(super) fn check_map_hazard(&self) -> Option<MapHazard> {
        if !self.local_invincibility_remaining.is_zero() {
            return None;
        }
        self.hazards.iter().copied().find(|hazard| {
            self.player.x - 10.0 < hazard.right
                && self.player.x + 10.0 > hazard.left
                && self.player.y - 46.0 < hazard.bottom
                && self.player.y > hazard.top
        })
    }

    /// Contact attacks have their own per-monster timer, independent of the
    /// player's damage immunity and incoming-contact cooldown.
    pub(super) fn contact_attack_targets(
        &mut self,
        elapsed: Duration,
        active: bool,
    ) -> Vec<(i32, MobTraits)> {
        self.contact_attack_cooldowns.retain(|id, remaining| {
            *remaining = remaining.saturating_sub(elapsed);
            !remaining.is_zero() && self.mobs.contains_key(id)
        });
        if !active {
            return Vec::new();
        }
        let (left, right) = (self.player.x - 10.0, self.player.x + 10.0);
        let (top, bottom) = (self.player.y - 46.0, self.player.y);
        let mut targets = self
            .mobs
            .iter()
            .filter_map(|(&id, mob)| {
                if !mob.can_target() || self.contact_attack_cooldowns.contains_key(&id) {
                    return None;
                }
                let (ml, mt, mr, mb) = mob.current_bounds()?;
                (left < mr && right > ml && top < mb && bottom > mt)
                    .then_some((id, mob.combat_traits()))
            })
            .collect::<Vec<_>>();
        targets.sort_by_key(|(id, _)| *id);
        for (id, _) in &targets {
            self.contact_attack_cooldowns
                .insert(*id, Duration::from_millis(500));
        }
        targets
    }

    pub(super) fn check_mob_touch(
        &mut self,
        elapsed: Duration,
        protected: bool,
        darksight: bool,
        player_level: i32,
        player_avoidability: i32,
    ) -> Option<MobTouchAttack> {
        self.touch_damage_cooldown = self.touch_damage_cooldown.saturating_sub(elapsed);
        self.local_invincibility_remaining =
            self.local_invincibility_remaining.saturating_sub(elapsed);
        let attack = self.check_mob_attack_hits(
            elapsed,
            protected,
            darksight,
            player_level,
            player_avoidability,
        );
        if attack.is_some() {
            return attack;
        }
        if protected
            || darksight
            || !self.touch_damage_cooldown.is_zero()
            || !self.local_invincibility_remaining.is_zero()
        {
            return None;
        }

        let player_left = self.player.x - 10.0;
        let player_right = self.player.x + 10.0;
        let player_top = self.player.y - 46.0;
        let player_bottom = self.player.y;
        let candidate = self
            .mobs
            .iter()
            .filter(|(_, mob)| {
                mob.can_act() && mob.combat_traits().body_attack && !mob.prevents_player_damage()
            })
            .filter_map(|(object_id, mob)| {
                let (mob_left, mob_top, mob_right, mob_bottom) = mob.current_bounds()?;
                let overlaps = player_left < mob_right
                    && player_right > mob_left
                    && player_top < mob_bottom
                    && player_bottom > mob_top;
                overlaps.then_some((
                    *object_id,
                    mob.mob_id,
                    mob.combat_traits(),
                    mob.x,
                    (mob.x - self.player.x).powi(2) + (mob.y - self.player.y).powi(2),
                ))
            })
            .min_by(|left, right| left.4.total_cmp(&right.4));
        let (object_id, mob_id, traits, origin_x, _) = candidate?;
        let hit_chance = combat_hit_chance(
            traits.accuracy,
            traits.level,
            player_level,
            f64::from(player_avoidability),
        );
        let hit = self.next_attack_random() < hit_chance;
        let raw_damage = if hit {
            f64::from(traits.physical_attack.max(1))
        } else {
            0.0
        };
        let damage = raw_damage as i32;
        self.touch_damage_cooldown = Duration::from_millis(500);
        Some(MobTouchAttack {
            raw_damage,
            mp_burn: 0,
            object_id,
            mob_id,
            damage,
            origin_x,
            attack_index: None,
            magic: false,
            deadly: false,
            forced_knockback: false,
        })
    }

    pub(super) fn nearest_reactor_target(
        &self,
        range: [i16; 4],
        horizontal_range_multiplier: f64,
        horizontal_range_bonus: i16,
    ) -> Option<i32> {
        let (range_left, range_right) = attack_horizontal_bounds(
            self.player.x,
            self.facing_right,
            range,
            horizontal_range_multiplier,
            horizontal_range_bonus,
        );
        let range_top = self.player.y + f64::from(range[2]);
        let range_bottom = self.player.y + f64::from(range[3]);
        self.reactors
            .iter()
            .filter(|(_, reactor)| reactor.hittable && !reactor.dead)
            .filter_map(|(object_id, reactor)| {
                let reactor_left = reactor.x - 30.0;
                let reactor_right = reactor.x + reactor.width - 10.0;
                let reactor_top = reactor.y - reactor.height;
                let reactor_bottom = reactor.y;
                let overlaps = range_left <= reactor_right
                    && range_right >= reactor_left
                    && range_top <= reactor_bottom
                    && range_bottom >= reactor_top;
                overlaps.then_some((
                    *object_id,
                    (reactor.x - self.player.x).powi(2) + (reactor.y - self.player.y).powi(2),
                ))
            })
            .min_by(|left, right| left.1.total_cmp(&right.1))
            .map(|(object_id, _)| object_id)
    }

    pub(super) fn set_reactor_state(&mut self, object_id: i32, state: i8) {
        let Some(reactor) = self.reactors.get_mut(&object_id) else {
            return;
        };
        let previous_state = reactor.state;
        if reactor.hittable
            && (reactor.reactor_id != HELIOS_TOWER_ELEVATOR_REACTOR_ID || state != previous_state)
        {
            reactor.active_frames = reactor.hit_animations.get(&previous_state).cloned();
            reactor.frame_index = 0;
            reactor.frame_elapsed = Duration::ZERO;
        }
        reactor.state = state;
    }

    pub(super) fn remove_reactor(&mut self, object_id: i32, _state: i8) {
        let Some(reactor) = self.reactors.get_mut(&object_id) else {
            return;
        };
        reactor.active_frames = reactor.hit_animations.get(&reactor.state).cloned();
        reactor.frame_index = 0;
        reactor.frame_elapsed = Duration::ZERO;
        reactor.dead = true;
        if reactor.active_frames.is_none() {
            self.reactors.remove(&object_id);
        }
    }

    pub(super) fn advance_reactors(&mut self, updates: u8) {
        let elapsed = Duration::from_millis(8 * u64::from(updates));
        self.reactors.retain(|_, reactor| {
            let Some(frames) = reactor.active_frames.as_ref() else {
                return !reactor.dead;
            };
            if frames.is_empty() {
                return !reactor.dead;
            }
            reactor.frame_elapsed = reactor.frame_elapsed.saturating_add(elapsed);
            loop {
                let Some(frame) = frames.get(reactor.frame_index) else {
                    break;
                };
                if reactor.frame_elapsed < frame.delay {
                    break;
                }
                reactor.frame_elapsed -= frame.delay;
                if reactor.frame_index + 1 >= frames.len() {
                    if reactor.dead {
                        return false;
                    }
                    reactor.active_frames = None;
                    reactor.frame_index = 0;
                    reactor.frame_elapsed = Duration::ZERO;
                    break;
                }
                reactor.frame_index += 1;
            }
            true
        });
    }

    pub(super) fn advance_drops(&mut self, updates: u8, local_character_id: Option<i32>) {
        let local = (self.player.x, self.player.y, self.player.horizontal_speed);
        let remote_players = &self.remote_players;
        let footholds = self.footholds.as_ref();
        let mut removed = Vec::new();
        for (object_id, drop) in &mut self.drops {
            let mut expired = false;
            for _ in 0..updates {
                if drop.frames.len() > 1 {
                    drop.frame_elapsed =
                        drop.frame_elapsed.saturating_add(Duration::from_millis(8));
                    while let Some(frame) = drop.frames.get(drop.frame_index) {
                        if drop.frame_elapsed < frame.delay {
                            break;
                        }
                        drop.frame_elapsed -= frame.delay;
                        drop.frame_index = (drop.frame_index + 1) % drop.frames.len();
                    }
                }
                if let Some(footholds) = footholds {
                    PhysicsEngine.move_body(footholds, &mut drop.body);
                } else if drop.body.mode != PhysicsMode::Fixated {
                    drop.body.previous_x = drop.body.x;
                    drop.body.previous_y = drop.body.y;
                    drop.body.vertical_speed += 0.14;
                    drop.body.x += drop.body.horizontal_speed;
                    drop.body.y += drop.body.vertical_speed;
                    if drop.body.y >= drop.destination_y {
                        drop.body.y = drop.destination_y;
                        drop.body.vertical_speed = 0.0;
                        drop.body.on_ground = true;
                    }
                }
                drop.x = drop.body.x;
                drop.y = drop.body.y;
                match &mut drop.motion {
                    DropMotion::Falling { elapsed } => {
                        *elapsed = elapsed.saturating_add(Duration::from_millis(8));
                        if drop.body.on_ground {
                            drop.body.mode = PhysicsMode::Fixated;
                            drop.body.horizontal_speed = 0.0;
                            drop.body.vertical_speed = 0.0;
                            drop.body.x = drop.destination_x;
                            drop.body.y = drop.destination_y;
                            drop.body.previous_x = drop.body.x;
                            drop.body.previous_y = drop.body.y;
                            drop.x = drop.destination_x;
                            drop.y = drop.destination_y;
                            drop.motion = DropMotion::Floating { phase: 0.0 };
                        }
                    }
                    DropMotion::Floating { phase } => {
                        *phase = (*phase + 0.025).rem_euclid(std::f64::consts::TAU);
                        drop.x = drop.destination_x;
                        drop.y = drop.destination_y + 5.0 + (phase.cos() - 1.0) * 2.5;
                        drop.body.x = drop.x;
                        drop.body.y = drop.y;
                    }
                    DropMotion::PickedUp {
                        mode,
                        looter_id,
                        elapsed,
                    } => {
                        if *mode == 2 {
                            let looter = looter_id.and_then(|id| {
                                if Some(id) == local_character_id {
                                    Some(local)
                                } else {
                                    remote_players
                                        .get(&id)
                                        .map(|player| (player.x, player.y, 0.0))
                                }
                            });
                            if let Some((x, _, horizontal_speed)) = looter {
                                drop.body.horizontal_speed =
                                    horizontal_speed / 2.0 + (x - drop.body.x - 16.0) / 48.0;
                            }
                        }
                        *elapsed = elapsed.saturating_add(Duration::from_millis(8));
                        expired = *elapsed >= Duration::from_millis(384);
                        if expired {
                            break;
                        }
                    }
                }
            }
            if expired {
                removed.push(*object_id);
            }
        }
        for object_id in removed {
            self.drops.remove(&object_id);
        }
    }

    pub(super) fn launch_projectile(
        &mut self,
        frames: Vec<ProjectileFrameRuntime>,
        target_x: f64,
        target_y: f64,
        attack_speed: i8,
        launch_delay: Duration,
    ) {
        let (source_x, source_y) = (self.player.x, self.player.y);
        self.launch_projectile_from(
            frames,
            source_x,
            source_y,
            target_x,
            target_y,
            attack_speed,
            launch_delay,
            true,
        );
    }

    pub(super) fn launch_projectile_from(
        &mut self,
        frames: Vec<ProjectileFrameRuntime>,
        source_x: f64,
        source_y: f64,
        target_x: f64,
        target_y: f64,
        attack_speed: i8,
        launch_delay: Duration,
        art_faces_left: bool,
    ) {
        if frames.is_empty() {
            return;
        }
        if self.projectiles.len() >= 64 {
            self.projectiles.remove(0);
        }
        let facing_left = target_x < source_x;
        self.projectiles.push(MapProjectileRuntime {
            frames,
            frame_index: 0,
            frame_elapsed: Duration::ZERO,
            launch_delay,
            velocity_scale: projectile_speed_scale(attack_speed),
            x: source_x + if facing_left { -30.0 } else { 30.0 },
            y: source_y - 26.0,
            target_x,
            target_y,
            facing_left,
            art_faces_left,
        });
    }

    pub(super) fn advance_projectiles(&mut self, updates: u8) {
        for _ in 0..updates {
            self.projectiles.retain_mut(|projectile| {
                if !projectile.launch_delay.is_zero() {
                    projectile.launch_delay = projectile
                        .launch_delay
                        .saturating_sub(Duration::from_millis(8));
                    return true;
                }
                projectile.frame_elapsed = projectile
                    .frame_elapsed
                    .saturating_add(Duration::from_millis(8));
                while let Some(frame) = projectile.frames.get(projectile.frame_index) {
                    if projectile.frame_elapsed < frame.delay {
                        break;
                    }
                    projectile.frame_elapsed -= frame.delay;
                    projectile.frame_index = (projectile.frame_index + 1) % projectile.frames.len();
                }

                let dx = projectile.target_x - projectile.x;
                let dy = projectile.target_y - projectile.y;
                if dx.abs() < 10.0 {
                    return false;
                }
                let horizontal_speed = projectile_horizontal_step(dx) * projectile.velocity_scale;
                projectile.x += horizontal_speed;
                projectile.y += horizontal_speed * dy / dx;
                projectile.facing_left = horizontal_speed < 0.0;
                true
            });
        }
    }

    pub(super) fn advance_local_chair_animations(&mut self, updates: u8) {
        let Some(chair) = self.local_chair.as_mut() else {
            return;
        };
        for animation in [&mut chair.behind, &mut chair.front] {
            if animation.frames.len() < 2 {
                continue;
            }
            animation.elapsed = animation
                .elapsed
                .saturating_add(Duration::from_millis(8 * u64::from(updates)));
            while let Some(frame) = animation.frames.get(animation.frame_index) {
                if animation.elapsed < frame.delay {
                    break;
                }
                animation.elapsed -= frame.delay;
                animation.frame_index = (animation.frame_index + 1) % animation.frames.len();
            }
        }
    }

    pub(super) fn advance_summons(&mut self, updates: u8) {
        let footholds = self.footholds.as_ref();
        for summon in self.summons.values_mut() {
            for _ in 0..updates {
                if !summon.active_frames().is_empty() {
                    summon.elapsed = summon.elapsed.saturating_add(Duration::from_millis(8));
                    while let Some(frame) = summon.active_frames().get(summon.frame_index) {
                        let delay = frame.delay.max(Duration::from_millis(1));
                        if summon.elapsed < delay {
                            break;
                        }
                        summon.elapsed -= delay;
                        summon.frame_index += 1;
                        if summon.frame_index >= summon.active_frames().len() {
                            summon.frame_index = 0;
                            if summon.attack_playing {
                                summon.attack_playing = false;
                                summon.elapsed = Duration::ZERO;
                                break;
                            }
                        }
                    }
                }
                if let Some(footholds) = footholds {
                    PhysicsEngine.move_body(footholds, &mut summon.body);
                    summon.x = summon.body.x;
                    summon.y = summon.body.y;
                }
            }
        }
    }

    pub(super) fn apply_summon_attack(&mut self, attack: &openstory_protocol::SummonAttack) {
        let Some(summon) = self.summons.get_mut(&attack.summon_object_id) else {
            return;
        };
        if summon.owner_id != attack.owner_id {
            return;
        }
        summon.start_attack(attack.direction);
        let summon_x = summon.x;
        let summon_y = summon.y;
        let hit_effects = Arc::clone(&summon.attack_hit_effects);
        let projectile = summon.attack_projectile.clone();
        let hit_delay = summon
            .attack_spec
            .map_or(Duration::ZERO, |spec| spec.hit_delay);
        for target in &attack.targets {
            if !projectile.is_empty()
                && let Some(mob) = self.mobs.get(&target.object_id)
            {
                self.launch_projectile_from(
                    projectile.clone(),
                    summon_x,
                    summon_y,
                    mob.x,
                    mob.y - 24.0,
                    6,
                    Duration::ZERO,
                    true,
                );
            }
            if target.damage > 0 {
                self.mark_mob_attacked(target.object_id);
            }
            self.schedule_mob_attack_impact(
                target.object_id,
                Arc::clone(&hit_effects),
                attack.direction & 1 == 0,
                Some(summon_x),
                Some((
                    openstory_protocol::MobDamage {
                        object_id: target.object_id,
                        damage: target.damage,
                    },
                    false,
                    0.0,
                )),
                false,
                hit_delay,
            );
        }
    }

    pub(super) fn advance_dragons(&mut self, updates: u8) {
        let footholds = self.footholds.as_ref();
        for dragon in self.dragons.values_mut() {
            for _ in 0..updates {
                if dragon.frames.len() > 1 {
                    dragon.elapsed = dragon.elapsed.saturating_add(Duration::from_millis(8));
                    while let Some(frame) = dragon.frames.get(dragon.frame_index) {
                        if dragon.elapsed < frame.delay {
                            break;
                        }
                        dragon.elapsed -= frame.delay;
                        dragon.frame_index = (dragon.frame_index + 1) % dragon.frames.len();
                    }
                }
                if let Some(footholds) = footholds {
                    PhysicsEngine.move_body(footholds, &mut dragon.body);
                    dragon.x = dragon.body.x;
                    dragon.y = dragon.body.y;
                }
            }
        }
    }

    pub(super) fn advance_pets(
        &mut self,
        updates: u8,
        local_character_id: Option<i32>,
        inventory: Option<&openstory_protocol::InventorySnapshot>,
        filter: &PetLootFilterSnapshot,
    ) -> Vec<Vec<u8>> {
        self.loot_search.poll();
        let owner = (self.player.x, self.player.y);
        let owner_horizontal_speed = self.player.horizontal_speed;
        let owner_vertical_speed = self.player.vertical_speed;
        let owner_foothold_id = self.player.foothold_id;
        let owner_on_ground = self.player.on_ground;
        let owner_is_climbing = self.local_ladder.is_some();
        let mut packets = self.apply_pet_loot_search_result(local_character_id, inventory, filter);
        let mut teleport_positions = Vec::new();
        for _ in 0..updates {
            if self.pet_loot_cooldown > 0 {
                self.pet_loot_cooldown -= 1;
            }
            let footholds = self.footholds.as_ref();
            let mut pet_teleported = false;
            for pet in self.pets.values_mut() {
                pet.advance(1);
                if Some(pet.owner_id) == local_character_id {
                    if pet.follow_local(
                        owner,
                        owner_horizontal_speed,
                        owner_vertical_speed,
                        owner_foothold_id,
                        owner_on_ground,
                        owner_is_climbing,
                        footholds,
                    ) {
                        pet_teleported = true;
                        teleport_positions.push((pet.x, pet.y));
                    }
                    if owner_is_climbing {
                        // The pet is drawn with the player while climbing, so
                        // carry the player's foothold through the ladder exit
                        // as well. Otherwise its stale ground layer can briefly
                        // hide it when the player reaches the bottom.
                        pet.body.foothold_id = owner_foothold_id;
                    }
                    pet.movement_ticks = pet.movement_ticks.saturating_add(1);
                    if pet.movement_ticks >= PET_MOVEMENT_INTERVAL_TICKS {
                        pet.movement_ticks = 0;
                        let position =
                            (rounded_i16(pet.body.x), rounded_i16(pet.body.y), pet.stance);
                        if pet.last_sent_movement != Some(position) {
                            packets.push(openstory_protocol::move_pet(
                                pet.unique_id,
                                openstory_protocol::PlayerMovement {
                                    x: position.0,
                                    y: position.1,
                                    last_x: rounded_i16(pet.body.previous_x),
                                    last_y: rounded_i16(pet.body.previous_y),
                                    foothold: pet.body.foothold_id,
                                    stance: position.2,
                                    duration: 80,
                                },
                            ));
                            pet.last_sent_movement = Some(position);
                        }
                    }
                }
            }
            if pet_teleported {
                // Rankings and reservations were made from the previous positions.
                self.loot_search.invalidate_pet_search();
                self.pet_loot_cooldown = 0;
            }
            if self.pet_loot_cooldown == 0 && !self.loot_search.pet_pending {
                self.pet_loot_cooldown = 10;
                self.request_pet_loot_search(local_character_id, inventory, filter);
            }
        }
        for (x, y) in teleport_positions {
            if let Some(frames) = self.pet_teleport_effect.clone() {
                self.show_point_skill_effect(x, y, frames);
            }
        }
        packets
    }

    pub(super) fn request_pet_loot_search(
        &mut self,
        local_character_id: Option<i32>,
        inventory: Option<&openstory_protocol::InventorySnapshot>,
        filter: &PetLootFilterSnapshot,
    ) {
        let Some(local_character_id) = local_character_id else {
            return;
        };
        // Pet looting is best-effort. Never scan a map's full drop list on the
        // simulation thread if the background worker could not be started.
        if self.loot_search.requests.is_none() {
            return;
        }
        if self.loot_search.pet_pending {
            return;
        }
        let pets = (0..3)
            .filter_map(|slot| {
                self.pets
                    .get(&(local_character_id, slot))
                    .map(|pet| LootPetSnapshot {
                        failed_drops: pet.failed_loot_drops.clone(),
                        slot,
                        unique_id: pet.unique_id,
                        x: pet.x,
                        y: pet.y,
                    })
            })
            .collect::<Vec<_>>();
        if pets.is_empty() {
            return;
        }
        let now = Instant::now();
        let player = (self.player.x, self.player.y);
        let drops = self.loot_drop_snapshots();
        let inventory_has_space = inventory_has_free_slots(inventory);
        let target_range = pet_loot_target_range(inventory);
        self.loot_search.request_pets(LootSearchRequest::Pets {
            player,
            target_range,
            pets,
            drops,
            inventory_has_space,
            filter: filter.clone(),
            now,
        });
    }

    pub(super) fn apply_pet_loot_search_result(
        &mut self,
        local_character_id: Option<i32>,
        inventory: Option<&openstory_protocol::InventorySnapshot>,
        filter: &PetLootFilterSnapshot,
    ) -> Vec<Vec<u8>> {
        let Some(local_character_id) = local_character_id else {
            self.loot_search.take_pet_result();
            return Vec::new();
        };
        let Some(decisions) = self.loot_search.take_pet_result() else {
            return Vec::new();
        };
        let player = (self.player.x, self.player.y);
        let inventory_has_space = inventory_has_free_slots(inventory);
        let target_range = pet_loot_target_range(inventory);
        let now = Instant::now();
        let mut packets = Vec::new();
        for decision in decisions {
            let Some(pet) = self.pets.get_mut(&(local_character_id, decision.slot)) else {
                continue;
            };
            if pet.unique_id != decision.unique_id {
                continue;
            }

            pet.failed_loot_drops
                .retain(|id| self.drops.contains_key(id));
            let pickup_valid = decision.pickup.is_some_and(|object_id| {
                if pet.failed_loot_drops.contains(&object_id) {
                    return false;
                }
                let Some(drop) = self.drops.get(&object_id) else {
                    return false;
                };
                let snapshot = LootDropSnapshot {
                    object_id,
                    item_id: drop.item_id,
                    required_level: drop.required_level,
                    meso: drop.meso,
                    pet_pickup_blocked: drop.pet_pickup_blocked,
                    x: drop.x,
                    y: drop.y,
                    picked_up: matches!(drop.motion, DropMotion::PickedUp { .. }),
                    pickup_attempt: drop.pickup_attempt,
                    pet_pickup_attempt: drop.pet_pickup_attempt,
                };
                !snapshot.picked_up
                    && !filter.ignores(&snapshot)
                    && drop_can_fit_inventory(&snapshot, inventory_has_space)
                    && drop.pet_pickup_attempt.is_none_or(|last| {
                        now.saturating_duration_since(last) >= Duration::from_secs(2)
                    })
                    && pet_loot_in_pickup_range((pet.x, pet.y), (drop.x, drop.y))
            });

            if let Some(object_id) = decision.pickup.filter(|_| pickup_valid) {
                if let Some(drop) = self.drops.get_mut(&object_id) {
                    drop.pet_pickup_attempt = Some(now);
                }
                pet.loot_excursion = true;
                packets.push(openstory_protocol::pet_loot_packet(
                    pet.unique_id,
                    object_id,
                ));
            }

            // Aim for the settled position so the bobbing sprite cannot change the landing floor.
            let target = decision.target.and_then(|(object_id, _, _)| {
                if pet.failed_loot_drops.contains(&object_id) {
                    return None;
                }
                let drop = self.drops.get(&object_id)?;
                let snapshot = LootDropSnapshot {
                    object_id,
                    item_id: drop.item_id,
                    required_level: drop.required_level,
                    meso: drop.meso,
                    pet_pickup_blocked: drop.pet_pickup_blocked,
                    x: drop.x,
                    y: drop.y,
                    picked_up: matches!(drop.motion, DropMotion::PickedUp { .. }),
                    pickup_attempt: drop.pickup_attempt,
                    pet_pickup_attempt: drop.pet_pickup_attempt,
                };
                (!snapshot.picked_up
                    && !filter.ignores(&snapshot)
                    && drop_can_fit_inventory(&snapshot, inventory_has_space)
                    && drop.pet_pickup_attempt.is_none_or(|last| {
                        now.saturating_duration_since(last) >= Duration::from_secs(2)
                    })
                    && pet_loot_target_in_range(
                        player,
                        drop.destination_x,
                        drop.destination_y,
                        target_range,
                    ))
                .then_some((drop.destination_x, drop.destination_y))
            });
            if decision.pickup.is_some() && !pickup_valid {
                pet.loot_target = decision.pickup.and_then(|object_id| {
                    if pet.failed_loot_drops.contains(&object_id) {
                        return None;
                    }
                    let drop = self.drops.get(&object_id)?;
                    let snapshot = LootDropSnapshot {
                        object_id,
                        item_id: drop.item_id,
                        required_level: drop.required_level,
                        meso: drop.meso,
                        pet_pickup_blocked: drop.pet_pickup_blocked,
                        x: drop.x,
                        y: drop.y,
                        picked_up: matches!(drop.motion, DropMotion::PickedUp { .. }),
                        pickup_attempt: drop.pickup_attempt,
                        pet_pickup_attempt: drop.pet_pickup_attempt,
                    };
                    (!snapshot.picked_up
                        && !filter.ignores(&snapshot)
                        && drop_can_fit_inventory(&snapshot, inventory_has_space)
                        && pet_loot_target_in_range(
                            player,
                            drop.destination_x,
                            drop.destination_y,
                            target_range,
                        ))
                    .then_some((drop.destination_x, drop.destination_y))
                });
                pet.loot_target_id = pet.loot_target.and(decision.pickup);
                continue;
            }
            if target.is_some() {
                pet.loot_excursion = true;
            }
            pet.loot_target = target;
            pet.loot_target_id = target.and(decision.target.map(|(id, _, _)| id));
        }
        packets
    }

    pub(super) fn show_character_skill_effect(
        &mut self,
        character_id: Option<i32>,
        animations: Vec<CharacterSkillEffectAnimation>,
        speed_factor: f32,
    ) {
        for animation in animations {
            if !animation.frames.is_empty() {
                self.character_effects.push(MapCharacterSkillEffect {
                    disease: None,
                    held_skill_id: None,
                    held_expiry: None,
                    remaining: Duration::ZERO,
                    character_id,
                    point_position: None,
                    z: animation.z,
                    flip_with_facing: animation.flip_with_facing,
                    speed_factor,
                    frames: animation.frames,
                    frame_index: 0,
                    elapsed: Duration::ZERO,
                });
            }
        }
    }

    pub(super) fn show_point_skill_effect(
        &mut self,
        x: f64,
        y: f64,
        frames: Vec<ProjectileFrameRuntime>,
    ) {
        if !frames.is_empty() {
            self.character_effects.push(MapCharacterSkillEffect {
                disease: None,
                held_skill_id: None,
                held_expiry: None,
                remaining: Duration::ZERO,
                character_id: None,
                point_position: Some((x, y)),
                z: 0,
                flip_with_facing: false,
                speed_factor: 1.0,
                frames,
                frame_index: 0,
                elapsed: Duration::ZERO,
            });
        }
    }

    pub(super) fn show_point_character_skill_effect(
        &mut self,
        position: (f64, f64),
        animations: Vec<CharacterSkillEffectAnimation>,
        speed_factor: f32,
        delay: Duration,
        flip: bool,
    ) {
        for animation in animations {
            if !animation.frames.is_empty() {
                self.character_effects.push(MapCharacterSkillEffect {
                    disease: None,
                    held_skill_id: None,
                    held_expiry: None,
                    remaining: delay,
                    character_id: None,
                    point_position: Some(position),
                    z: animation.z,
                    flip_with_facing: animation.flip_with_facing && flip,
                    speed_factor,
                    frames: animation.frames,
                    frame_index: 0,
                    elapsed: Duration::ZERO,
                });
            }
        }
    }

    pub(super) fn show_charged_skill_effect(
        &mut self,
        character_id: Option<i32>,
        skill_id: i32,
        frames: Vec<ProjectileFrameRuntime>,
    ) {
        self.cancel_charged_skill_effect(character_id, skill_id);
        if !frames.is_empty() {
            self.character_effects.push(MapCharacterSkillEffect {
                disease: None,
                held_skill_id: Some(skill_id),
                held_expiry: character_id
                    .and_then(|_| Instant::now().checked_add(Duration::from_secs(15))),
                remaining: Duration::ZERO,
                character_id,
                point_position: None,
                z: 0,
                flip_with_facing: true,
                speed_factor: 1.0,
                frames,
                frame_index: 0,
                elapsed: Duration::ZERO,
            });
        }
    }

    pub(super) fn cancel_charged_skill_effect(&mut self, character_id: Option<i32>, skill_id: i32) {
        self.character_effects.retain(|effect| {
            effect.character_id != character_id || effect.held_skill_id != Some(skill_id)
        });
    }

    pub(super) fn retain_local_charged_skill_effects(&mut self, charged_skill: Option<i32>) {
        self.character_effects.retain(|effect| {
            effect.character_id.is_some()
                || effect.held_skill_id.is_none()
                || effect.held_skill_id == Some(SKILL_CRUSADER_COMBO)
                || effect.held_skill_id == charged_skill
        });
    }

    pub(super) fn advance_character_effects(&mut self, updates: u8) {
        let delta = Duration::from_millis(8 * u64::from(updates));
        self.character_effects.retain_mut(|effect| {
            if effect
                .held_expiry
                .is_some_and(|expiry| Instant::now() >= expiry)
            {
                return false;
            }
            if effect
                .character_id
                .is_some_and(|id| !self.remote_players.contains_key(&id))
            {
                return false;
            }
            let active = delta.saturating_sub(effect.remaining);
            effect.remaining = effect.remaining.saturating_sub(delta);
            if !effect.remaining.is_zero() {
                return true;
            }
            effect.elapsed = effect
                .elapsed
                .saturating_add(active.mul_f32(effect.speed_factor.clamp(0.2, 3.0)));
            loop {
                let Some(frame) = effect.frames.get(effect.frame_index) else {
                    return false;
                };
                let delay = frame.delay.max(Duration::from_millis(1));
                if effect.elapsed < delay {
                    break;
                }
                effect.elapsed -= delay;
                if effect.frame_index + 1 >= effect.frames.len() {
                    if effect.disease.is_some() || effect.held_skill_id.is_some() {
                        effect.frame_index = 0;
                    } else {
                        return false;
                    }
                } else {
                    effect.frame_index += 1;
                }
            }
            true
        });
    }

    pub(super) fn show_screen_effect(&mut self, frames: Vec<ProjectileFrameRuntime>) {
        self.screen_effect = (!frames.is_empty()).then_some(MapScreenEffect {
            frames,
            frame_index: 0,
            elapsed: Duration::ZERO,
        });
    }

    pub(super) fn advance_screen_effect(&mut self, updates: u8) {
        let mut finished = false;
        if let Some(effect) = self.screen_effect.as_mut() {
            for _ in 0..updates {
                let Some(frame) = effect.frames.get(effect.frame_index) else {
                    finished = true;
                    break;
                };
                effect.elapsed = effect.elapsed.saturating_add(Duration::from_millis(6));
                if effect.elapsed < frame.delay {
                    continue;
                }
                effect.elapsed -= frame.delay;
                if effect.frame_index + 1 >= effect.frames.len() {
                    finished = true;
                    break;
                }
                effect.frame_index += 1;
            }
        }
        if finished {
            self.screen_effect = None;
        }
    }

    pub(super) fn show_mob_hit_effects(
        &mut self,
        object_id: i32,
        animations: &[SkillHitEffectAnimation],
        flip_x: bool,
    ) {
        let Some(mob) = self.mobs.get_mut(&object_id).filter(|mob| !mob.dying) else {
            return;
        };
        let head_anchor = mob
            .animations
            .get(&mob.motion)
            .and_then(|frames| frames.get(mob.frame_index))
            .map(|frame| mob_head_offset(mob, frame))
            .unwrap_or((0.0, 0.0));
        for animation in animations {
            if animation.frames.is_empty() {
                continue;
            }
            if !make_room_for_mob_effect(&mut mob.hit_effects, false) {
                continue;
            }
            let (anchor_x, anchor_y) = if animation.pos == 0 {
                head_anchor
            } else {
                (0.0, 0.0)
            };
            mob.hit_effects.push(MapMobHitEffect {
                status: None,
                remaining: Duration::ZERO,
                z: animation.z,
                flip_x,
                anchor_x,
                anchor_y,
                frames: animation.frames.clone(),
                frame_index: 0,
                elapsed: Duration::ZERO,
            });
        }
    }

    pub(super) fn schedule_mob_attack_impact(
        &mut self,
        object_id: i32,
        hit_effects: Arc<Vec<SkillHitEffectAnimation>>,
        hit_effect_flip: bool,
        attacker_x: Option<f64>,
        damage: Option<(openstory_protocol::MobDamage, bool, f32)>,
        cancel_if_target_missing: bool,
        delay: Duration,
    ) {
        self.schedule_mob_attack_impact_with_knockback(
            object_id,
            hit_effects,
            hit_effect_flip,
            attacker_x,
            damage,
            cancel_if_target_missing,
            delay,
            false,
        );
    }

    pub(super) fn schedule_mob_attack_impact_with_knockback(
        &mut self,
        object_id: i32,
        hit_effects: Arc<Vec<SkillHitEffectAnimation>>,
        hit_effect_flip: bool,
        attacker_x: Option<f64>,
        damage: Option<(openstory_protocol::MobDamage, bool, f32)>,
        cancel_if_target_missing: bool,
        delay: Duration,
        force_knockback: bool,
    ) {
        let knockback_left =
            attacker_x
                .zip(self.mobs.get(&object_id))
                .map_or(hit_effect_flip, |(x, mob)| {
                    if mob.x == x {
                        hit_effect_flip
                    } else {
                        mob.x < x
                    }
                });
        let hit_damage = damage.map(|(damage, _, _)| {
            if force_knockback && damage.damage > 0 {
                self.mobs
                    .get(&object_id)
                    .map_or(damage.damage, |mob| damage.damage.max(mob.traits.knockback))
            } else {
                damage.damage
            }
        });
        // Capture the head position before a server death/removal can discard
        // the mob. A delayed killing hit must still display its damage.
        let damage = damage.and_then(|(damage, critical, stack_offset)| {
            self.mob_damage_number(damage, critical, stack_offset)
        });
        if hit_effects.is_empty() && hit_damage.is_none() && damage.is_none() {
            return;
        }
        if delay.is_zero() {
            self.apply_mob_attack_impact(
                object_id,
                &hit_effects,
                hit_effect_flip,
                knockback_left,
                hit_damage,
                damage,
                cancel_if_target_missing,
            );
            return;
        }
        if self.pending_mob_attack_impacts.len() >= 512 {
            self.pending_mob_attack_impacts.remove(0);
        }
        self.pending_mob_attack_impacts
            .push(PendingMobAttackImpact {
                object_id,
                remaining: delay,
                cancel_if_target_missing,
                hit_effects,
                hit_effect_flip,
                knockback_left,
                hit_damage,
                damage,
            });
        if let Some(kill) = self.pending_mob_kills.get_mut(&object_id) {
            kill.remaining = kill.remaining.max(delay);
        }
    }

    pub(super) fn apply_mob_attack_impact(
        &mut self,
        object_id: i32,
        hit_effects: &[SkillHitEffectAnimation],
        hit_effect_flip: bool,
        knockback_left: bool,
        hit_damage: Option<i32>,
        damage: Option<MobDamageNumber>,
        cancel_if_target_missing: bool,
    ) {
        if cancel_if_target_missing && !self.mobs.contains_key(&object_id) {
            return;
        }
        if let Some(number) = damage {
            self.push_mob_damage_number(number);
        }
        if let Some(damage) = hit_damage {
            self.apply_mob_damage_reaction(object_id, damage, knockback_left);
        }
        self.show_mob_hit_effects(object_id, hit_effects, hit_effect_flip);
    }

    pub(super) fn queue_magnet_pulls(&mut self, targets: &[(i32, bool)]) {
        let target_x = self.player.x + if self.facing_right { 30.0 } else { -30.0 };
        for &(object_id, success) in targets {
            if success
                && self
                    .mobs
                    .get(&object_id)
                    .is_some_and(|mob| !mob.traits.boss && mob.traits.can_move)
            {
                self.magnet_pulls.insert(
                    object_id,
                    MagnetPull {
                        target_x,
                        remaining: Duration::from_secs(3),
                        report_ticks: 0,
                    },
                );
            }
        }
    }

    #[cfg(test)]
    pub(super) fn advance_mobs(&mut self, updates: u8) -> Vec<Vec<u8>> {
        self.advance_mobs_with_owner(updates, None)
    }

    pub(super) fn advance_mobs_with_owner(
        &mut self,
        updates: u8,
        owner: Option<i32>,
    ) -> Vec<Vec<u8>> {
        self.screen_shake.advance(updates);
        let elapsed = Duration::from_millis(8 * u64::from(updates));
        self.detached_mob_hit_effects
            .retain_mut(|effect| advance_mob_hit_effect(&mut effect.effect, elapsed));
        self.damage_numbers.retain_mut(|number| {
            number.elapsed = number.elapsed.saturating_add(elapsed);
            number.elapsed < number.lifetime
        });
        let mut due_impacts = Vec::new();
        self.pending_mob_attack_impacts.retain_mut(|impact| {
            impact.remaining = impact.remaining.saturating_sub(elapsed);
            if impact.remaining.is_zero() {
                due_impacts.push(PendingMobAttackImpact {
                    object_id: impact.object_id,
                    remaining: impact.remaining,
                    cancel_if_target_missing: impact.cancel_if_target_missing,
                    hit_effects: Arc::clone(&impact.hit_effects),
                    hit_effect_flip: impact.hit_effect_flip,
                    knockback_left: impact.knockback_left,
                    hit_damage: impact.hit_damage,
                    damage: impact.damage.take(),
                });
                false
            } else {
                true
            }
        });
        let mut due_kills = Vec::new();
        self.pending_mob_kills.retain(|object_id, kill| {
            kill.remaining = kill.remaining.saturating_sub(elapsed);
            if kill.remaining.is_zero() {
                due_kills.push((*object_id, kill.animation));
                false
            } else {
                true
            }
        });
        self.activate_linked_mobs();
        let player_position = (self.player.x, self.player.y);
        let puppet = self
            .summons
            .values()
            .find(|summon| {
                Some(summon.owner_id) == owner
                    && client_cash_skills::is_puppet_skill(summon.skill_id)
            })
            .map(|summon| (summon.x, summon.y));
        let footholds = self.footholds.as_ref();
        let mut packets = Vec::new();
        let mut poison_ticks = Vec::new();
        self.magnet_pulls.retain(|_, pull| {
            pull.remaining = pull.remaining.saturating_sub(elapsed);
            !pull.remaining.is_zero()
        });
        let magnet_pulls = &mut self.magnet_pulls;
        self.mobs.retain(|object_id, mob| {
            if mob.combat.parent_object_id.is_some() {
                return true;
            }
            if mob.combat.self_destructing && mob.combat.pending_attack.is_none() {
                return false;
            }
            let had_guardian_prediction = !mob.combat.guardian_stun_remaining.is_zero();
            mob.combat.guardian_stun_remaining =
                mob.combat.guardian_stun_remaining.saturating_sub(elapsed);
            if had_guardian_prediction
                && mob.combat.guardian_stun_remaining.is_zero()
                && !mob.is_immobilized()
                && !mob.dying
            {
                let desired = mob_motion_for_stance(mob.server_stance);
                if let Some(motion) = first_mob_motion(&mob.animations, desired) {
                    mob.set_motion(motion);
                }
            }
            mob.combat.cooldown = mob.combat.cooldown.saturating_sub(elapsed);
            mob.hp_bar_remaining = mob.hp_bar_remaining.saturating_sub(elapsed);
            if !mob.dying
                && let Some(remaining) = mob.combat.poison_tick_remaining.as_mut()
            {
                *remaining = remaining.saturating_sub(elapsed);
                if remaining.is_zero() {
                    let key = (openstory_protocol::MobStatusMaskGroup::Second, 0x200);
                    if let Some(&value) = mob.combat.status_values.get(&key)
                        && value > 0
                    {
                        poison_ticks.push(openstory_protocol::MobDamage {
                            object_id: *object_id,
                            damage: i32::from(value),
                        });
                    }
                    *remaining = Duration::from_secs(1);
                }
            }
            mob.hit_effects.retain_mut(|effect| {
                if effect
                    .status
                    .is_some_and(|status| !mob.statuses.contains(&status))
                {
                    return false;
                }
                advance_mob_hit_effect(effect, elapsed)
            });
            if let Some(remaining) = mob.fade_remaining.as_mut() {
                *remaining = remaining.saturating_sub(elapsed);
                if remaining.is_zero() {
                    return false;
                }
            }
            if let Some(remaining) = mob.fade_in_remaining.as_mut() {
                *remaining = remaining.saturating_sub(elapsed);
                if remaining.is_zero() {
                    mob.fade_in_remaining = None;
                }
            }
            if mob.dying && mob.fade_remaining.is_some() {
                return true;
            }
            for _ in 0..updates {
                let animation_ended = if (mob.is_frozen() || mob.is_stunned()) && !mob.dying {
                    false
                } else {
                    advance_mob_animation(mob, Duration::from_millis(8))
                };
                if mob.dying && mob.motion == MobMotion::Die && animation_ended {
                    return false;
                }
                if mob.dying || !mob.can_act() {
                    continue;
                }
                mob.nameplate_remaining = mob
                    .nameplate_remaining
                    .saturating_sub(Duration::from_millis(8));
                let immobilized = mob.is_immobilized();
                if mob.control_mode <= 0 && !immobilized {
                    continue;
                }
                if immobilized {
                    if !mob.is_frozen()
                        && let Some(footholds) = footholds
                    {
                        mob.body.apply_force(0.0, 0.0);
                        PhysicsEngine.move_body(footholds, &mut mob.body);
                        mob.x = mob.body.x;
                        mob.y = mob.body.y;
                        mob.foothold = mob.body.foothold_id;
                    }
                    if mob.control_mode > 0 && mob.movement_dirty {
                        packets.push(mob_movement_packet(*object_id, mob, 0));
                        mob.movement_dirty = false;
                    }
                    continue;
                }

                if let Some(pull) = magnet_pulls.get_mut(object_id) {
                    let dx = pull.target_x - mob.x;
                    if dx.abs() <= 20.0 || mob.traits.boss || !mob.traits.can_move {
                        mob.body.horizontal_speed = 0.0;
                        mob.set_motion(MobMotion::Stand);
                        mob.refresh_server_stance();
                        packets.push(mob_movement_packet(*object_id, mob, 0));
                        magnet_pulls.remove(object_id);
                    } else {
                        mob.server_flip = dx > 0.0;
                        mob.set_motion(MobMotion::Move);
                        mob.refresh_server_stance();
                        mob.body.horizontal_speed = dx.signum() * 4.0;
                        if let Some(footholds) = footholds {
                            mob.body.apply_force(0.0, 0.0);
                            PhysicsEngine.move_body(footholds, &mut mob.body);
                            mob.x = mob.body.x;
                            mob.y = mob.body.y;
                            mob.foothold = mob.body.foothold_id;
                        } else {
                            mob.body.previous_x = mob.body.x;
                            mob.body.x += dx.clamp(-4.0, 4.0);
                            mob.x = mob.body.x;
                        }
                        pull.report_ticks = pull.report_ticks.saturating_add(1);
                        if !mob.control_acked || pull.report_ticks >= 10 {
                            mob.control_acked = true;
                            pull.report_ticks = 0;
                            packets.push(mob_movement_packet(*object_id, mob, 0));
                        }
                        continue;
                    }
                }

                let puppet_target =
                    puppet.filter(|&(x, y)| (mob.x - x).powi(2) + (mob.y - y).powi(2) < 177_777.0);
                let pursues_player = mob.control_mode == 2 && puppet_target.is_none();
                let target = puppet_target.unwrap_or(player_position);
                let previous_stance = mob.server_stance;
                if mob.try_start_attack(*object_id, target, &mut packets) {
                    if pursues_player {
                        mob.body.horizontal_speed = 0.0;
                        mob.body.vertical_speed = 0.0;
                        mob.pursuit_edge_backoff = 0;
                    }
                    continue;
                }
                let can_steer =
                    mob.traits.can_move && matches!(mob.motion, MobMotion::Stand | MobMotion::Move);
                let drive_horizontal = if pursues_player && can_steer {
                    mob.steer_in_pursuit(player_position)
                } else {
                    mob.pursuit_edge_backoff = 0;
                    true
                };
                if let Some((x, y)) = puppet_target
                    && can_steer
                {
                    let moving = (x - mob.x).abs() > 25.0;
                    let facing = x >= mob.x;
                    if mob.server_flip != facing || (mob.motion == MobMotion::Move) != moving {
                        mob.server_flip = facing;
                        mob.set_motion(if moving {
                            MobMotion::Move
                        } else {
                            MobMotion::Stand
                        });
                        mob.refresh_server_stance();
                        mob.movement_dirty = true;
                    }
                    if mob.traits.can_fly {
                        mob.fly_direction = if (y - mob.y).abs() <= 20.0 {
                            0
                        } else if y > mob.y {
                            1
                        } else {
                            -1
                        };
                    }
                }
                mob.ai_counter = mob.ai_counter.saturating_add(1);
                if let Some(footholds) = footholds {
                    let movement_traits = mob.combat_traits();
                    match mob.motion {
                        MobMotion::Move if mob.traits.can_fly => {
                            let horizontal = if !drive_horizontal {
                                mob.body.horizontal_speed = 0.0;
                                0.0
                            } else if mob.server_flip {
                                movement_traits.fly_speed
                            } else {
                                -movement_traits.fly_speed
                            };
                            let vertical = f64::from(mob.fly_direction) * movement_traits.fly_speed;
                            mob.body.apply_force(horizontal, vertical);
                        }
                        MobMotion::Move => {
                            let horizontal = if mob.server_flip {
                                movement_traits.speed
                            } else {
                                -movement_traits.speed
                            };
                            mob.body.apply_force(horizontal, 0.0);
                        }
                        MobMotion::Hit if mob.traits.can_move => {
                            let force = if mob.body.on_ground { 0.2 } else { 0.1 };
                            mob.body
                                .apply_force(if mob.server_flip { -force } else { force }, 0.0);
                        }
                        MobMotion::Jump => mob.body.apply_force(0.0, -5.0),
                        _ => mob.body.apply_force(0.0, 0.0),
                    }
                    if mob.motion == MobMotion::Jump
                        && mob.body.on_ground
                        && mob.jump_origin_foothold.is_none()
                    {
                        mob.jump_origin_foothold = Some(mob.body.foothold_id);
                    }
                    let return_drop_allowed = mob.motion == MobMotion::Move
                        && !pursues_player
                        && mob.can_drop_to_return_foothold_toward(footholds, mob.server_flip);
                    mob.body.flags.turn_at_edges = !return_drop_allowed;
                    if pursues_player && mob.traits.can_fly {
                        PhysicsEngine.move_flying_unobstructed(&mut mob.body);
                    } else {
                        PhysicsEngine.move_body_with_airborne_edge_origin(
                            footholds,
                            &mut mob.body,
                            if mob.motion == MobMotion::Jump && !mob.traits.can_fly {
                                mob.jump_origin_foothold
                            } else {
                                None
                            },
                        );
                    }
                    mob.x = mob.body.x;
                    mob.y = mob.body.y;
                    mob.foothold = mob.body.foothold_id;
                    if !mob.body.flags.turn_at_edges {
                        mob.body.flags.turn_at_edges = true;
                        let stopped_at_edge =
                            mob.body.on_ground && mob.body.horizontal_speed == 0.0;
                        if !return_drop_allowed || stopped_at_edge {
                            mob.server_flip = !mob.server_flip;
                            if pursues_player && mob.motion == MobMotion::Move && mob.body.on_ground
                            {
                                // Take a few steps back before approaching the ledge again.
                                mob.pursuit_edge_backoff = 24;
                                mob.refresh_server_stance();
                            }
                            if mob.motion == MobMotion::Hit {
                                mob.set_motion(MobMotion::Stand);
                            }
                        }
                    }
                    if mob.traits.can_fly {
                        mob.keep_flying_in_bounds(footholds);
                    }
                }

                if mob.motion == MobMotion::Jump && mob.body.on_ground {
                    if let Some(origin) = mob.jump_origin_foothold.take()
                        && origin != mob.body.foothold_id
                        && footholds
                            .and_then(|tree| tree.get(origin))
                            .and_then(|floor| {
                                floor.ground_y(
                                    mob.body
                                        .x
                                        .clamp(f64::from(floor.left()), f64::from(floor.right())),
                                )
                            })
                            .is_some_and(|ground_y| ground_y > mob.body.y)
                        && mob.return_foothold.is_none()
                    {
                        mob.return_foothold = Some(origin);
                    }
                    if footholds.is_some_and(|tree| mob.has_reached_return_foothold(tree)) {
                        mob.return_foothold = None;
                    }
                    if pursues_player {
                        mob.set_motion(MobMotion::Stand);
                        mob.refresh_server_stance();
                    } else {
                        mob.choose_next_move();
                    }
                    packets.push(mob_movement_packet(*object_id, mob, 0));
                    mob.ai_counter = 0;
                    continue;
                }
                if footholds.is_some_and(|tree| mob.has_reached_return_foothold(tree)) {
                    mob.return_foothold = None;
                }

                let just_claimed = !mob.control_acked;
                if just_claimed || mob.movement_dirty {
                    mob.control_acked = true;
                    mob.movement_dirty = false;
                    packets.push(mob_movement_packet(*object_id, mob, 0));
                } else if (pursues_player && mob.server_stance != previous_stance)
                    || ((mob.body.horizontal_speed != 0.0 || mob.body.vertical_speed != 0.0)
                        && (mob.body.on_ground || mob.traits.can_fly)
                        && mob.ai_counter % 16 == 0)
                {
                    packets.push(mob_movement_packet(*object_id, mob, 1));
                }

                // The roaming cycle also sets the cadence for skill offers and
                // aggro replies while a pursuing mob is held at an obstacle.
                let next = match mob.motion {
                    MobMotion::Hit => mob.ai_counter > 200,
                    MobMotion::Jump => false,
                    _ => animation_ended && mob.ai_counter > 200,
                };
                if next {
                    if pursues_player || puppet_target.is_some() {
                        let recovered = matches!(
                            mob.motion,
                            MobMotion::Attack(_) | MobMotion::Skill(_) | MobMotion::Hit
                        );
                        if recovered {
                            mob.set_motion(MobMotion::Stand);
                            mob.refresh_server_stance();
                        }
                        if pursues_player || recovered {
                            packets.push(mob_movement_packet(*object_id, mob, 0));
                            mob.ai_counter = 0;
                        }
                    } else {
                        mob.choose_next_move();
                        packets.push(mob_movement_packet(*object_id, mob, 0));
                        mob.ai_counter = 0;
                    }
                }
            }
            true
        });
        for damage in poison_ticks {
            self.show_mob_damage_line(damage, false, 0.0);
        }
        for impact in due_impacts {
            self.apply_mob_attack_impact(
                impact.object_id,
                &impact.hit_effects,
                impact.hit_effect_flip,
                impact.knockback_left,
                impact.hit_damage,
                impact.damage,
                impact.cancel_if_target_missing,
            );
        }
        for (object_id, animation) in due_kills {
            self.apply_mob_kill_animation(object_id, animation);
        }
        self.prepare_mob_attack_visuals();
        packets
    }

    pub(super) fn apply_mob_movement(&mut self, movement: openstory_protocol::MapMobMovement) {
        let Some(mob) = self.mobs.get_mut(&movement.object_id) else {
            return;
        };
        if mob.control_mode > 0 || mob.is_frozen() || mob.motion == MobMotion::Regen {
            return;
        }
        // Equip/status-only fragments have no position fields. A trailing
        // command 10/14/21 must not reset a mob to the parser's zero defaults.
        if let Some(fragment) = movement
            .fragments
            .iter()
            .rev()
            .find(|fragment| fragment.kind != openstory_protocol::MovementKind::None)
        {
            mob.x = f64::from(fragment.x);
            mob.y = f64::from(fragment.y);
            if fragment.foothold != 0 {
                mob.foothold = fragment.foothold;
            }
            let previous = if fragment.kind == openstory_protocol::MovementKind::Teleport {
                (mob.x, mob.y)
            } else {
                (f64::from(fragment.last_x), f64::from(fragment.last_y))
            };
            (mob.body.previous_x, mob.body.previous_y) = previous;
            mob.body.x = mob.x;
            mob.body.y = mob.y;
            mob.body.foothold_id = mob.foothold;
            mob.body.horizontal_speed = 0.0;
            mob.body.vertical_speed = 0.0;
            mob.server_flip = fragment.stance & 1 == 0;
            mob.server_stance = fragment.stance;
            let desired = if mob.is_immobilized() {
                mob.immobilized_motion()
            } else {
                mob_motion_for_stance(fragment.stance)
            };
            if let Some(motion) = first_mob_motion(&mob.animations, desired) {
                if mob.motion != motion {
                    mob.motion = motion;
                    mob.frame_index = 0;
                    mob.elapsed = Duration::ZERO;
                }
            }
        }
        if !mob.is_immobilized() {
            if let Some(action) = mob_motion_for_movement(mob, &movement)
                && !(mob.is_doomed()
                    && matches!(action, MobMotion::Attack(_) | MobMotion::Skill(_)))
            {
                mob.set_action_motion(action);
                if let MobMotion::Attack(index) = action {
                    mob.combat.attack_option = movement.option as u16;
                    mob.schedule_attack(index);
                }
            }
        }
        self.prepare_mob_attack_visuals();
    }

    pub(super) fn apply_mob_movement_response(
        &mut self,
        response: openstory_protocol::MobMovementResponse,
    ) -> Option<Vec<u8>> {
        let mob = self.mobs.get_mut(&response.object_id)?;
        mob.combat.current_mp = Some(response.current_mp);
        // Cosmic sends the controller's current aggro here even without a skill offer.
        if matches!(mob.control_mode, 1 | 2) {
            mob.control_mode = if response.use_skills { 2 } else { 1 };
        }
        if !response.use_skills {
            return None;
        }
        if mob.control_mode <= 0
            || !mob.can_act()
            || mob.is_immobilized()
            || mob.prevents_mob_skills()
            || matches!(
                mob.motion,
                MobMotion::Attack(_) | MobMotion::Skill(_) | MobMotion::Hit
            )
        {
            return None;
        }
        let skill_id = response.skill_id as u8;
        let skill_level = response.skill_level as u8;
        let (slot, action) = *mob.skill_actions.get(&(skill_id, skill_level))?;
        mob.set_action_motion(MobMotion::Skill(slot));
        mob.combat.cooldown = Duration::from_secs(2);
        Some(openstory_protocol::move_mob_action(
            response.object_id,
            0,
            action + i8::from(!mob.server_flip),
            skill_id,
            skill_level,
            0,
            openstory_protocol::PlayerMovement {
                x: rounded_i16(mob.body.x),
                y: rounded_i16(mob.body.y),
                last_x: rounded_i16(mob.body.previous_x),
                last_y: rounded_i16(mob.body.previous_y),
                foothold: mob.body.foothold_id,
                stance: mob.server_stance,
                duration: 1,
            },
        ))
    }

    pub(super) fn spawn_mist(
        &mut self,
        mist: openstory_protocol::MapMistSpawn,
        frames: Vec<ProjectileFrameRuntime>,
    ) {
        self.mists.insert(
            mist.object_id,
            MapMistRuntime {
                spawn: mist,
                frames,
                elapsed: Duration::ZERO,
            },
        );
    }

    pub(super) fn advance_mists(&mut self, updates: u8) {
        let elapsed = Duration::from_millis(8 * u64::from(updates));
        for mist in self.mists.values_mut() {
            mist.elapsed = mist.elapsed.saturating_add(elapsed);
        }
    }

    pub(super) fn remove_mist(&mut self, object_id: i32) {
        self.mists.remove(&object_id);
    }

    pub(super) fn show_mob_hp(
        &mut self,
        update: openstory_protocol::MobHpUpdate,
    ) -> Option<(i32, u8)> {
        let Some(mob) = self.mobs.get_mut(&update.object_id) else {
            return None;
        };
        let percent = update.percentage.clamp(0, 100) as u8;
        mob.hp_percent = Some(percent);
        mob.hp_updated_at = Some(Instant::now());
        mob.hp_bar_remaining = Duration::from_secs(2);
        mob.traits.boss.then_some((mob.mob_id, percent))
    }

    pub(super) fn show_mob_damage(&mut self, damage: openstory_protocol::MobDamage) {
        if damage.damage == 0 {
            return;
        }
        if damage.damage < 0 {
            self.show_mob_damage_line(damage, false, 0.0);
            return;
        }
        // Server-originated damage (DoT, mist, Body Pressure, and similar)
        // follows the reference client's controller-side hit reaction.
        self.show_mob_damage_line(damage, false, 0.0);
        self.apply_mob_damage_reaction(damage.object_id, damage.damage, false);
    }

    pub(super) fn apply_mob_damage_reaction(&mut self, object_id: i32, damage: i32, to_left: bool) {
        let Some(mob) = self.mobs.get_mut(&object_id) else {
            return;
        };
        if mob.dying && mob.motion != MobMotion::Die {
            mob.set_motion(MobMotion::Die);
            mob.refresh_server_stance();
            return;
        }
        if mob.control_mode <= 0 || mob.dying || mob.is_frozen() || damage < mob.traits.knockback {
            return;
        }

        // Only the controller drives and reports the mob. Other clients get
        // this reaction from the controller's authoritative stance/movement.
        mob.server_flip = to_left;
        mob.ai_counter = 170;
        mob.pursuit_edge_backoff = 0;
        mob.set_motion(MobMotion::Hit);
        mob.refresh_server_stance();
        mob.movement_dirty = true;
    }

    pub(super) fn mark_mob_attacked(&mut self, object_id: i32) {
        if let Some(mob) = self.mobs.get_mut(&object_id)
            && !mob.dying
        {
            mob.nameplate_remaining = MOB_NAMEPLATE_DURATION;
        }
    }

    pub(super) fn show_mob_damage_line(
        &mut self,
        damage: openstory_protocol::MobDamage,
        critical: bool,
        stack_offset: f32,
    ) {
        if let Some(number) = self.mob_damage_number(damage, critical, stack_offset) {
            self.push_mob_damage_number(number);
        }
    }

    pub(super) fn push_mob_damage_number(&mut self, number: MobDamageNumber) {
        if self.damage_numbers.len() == 64 {
            self.damage_numbers.remove(0);
        }
        self.damage_numbers.push(number);
    }

    pub(super) fn mob_damage_number(
        &self,
        damage: openstory_protocol::MobDamage,
        critical: bool,
        stack_offset: f32,
    ) -> Option<MobDamageNumber> {
        let Some(mob) = self.mobs.get(&damage.object_id) else {
            return None;
        };
        let Some(frame) = mob
            .animations
            .get(&mob.motion)
            .and_then(|frames| frames.get(mob.frame_index))
        else {
            return None;
        };
        if frame.sprites.is_empty() {
            return None;
        }
        let (head_x, head_y) = mob_head_offset(mob, frame);
        let world_x = mob.x + f64::from(head_x);
        let world_y = mob.y + f64::from(head_y - 4.0 - stack_offset);
        Some(MobDamageNumber {
            world_x,
            world_y,
            digits: if damage.damage == 0 {
                Vec::new()
            } else {
                damage
                    .damage
                    .unsigned_abs()
                    .min(999_999)
                    .to_string()
                    .bytes()
                    .map(|digit| digit - b'0')
                    .collect()
            },
            miss: damage.damage == 0,
            critical,
            heal: damage.damage < 0,
            player_damage: false,
            lifetime: Duration::from_millis(1500),
            rise_speed: 31.25,
            elapsed: Duration::ZERO,
        })
    }

    pub(super) fn show_remote_player_damage(
        &mut self,
        damage: openstory_protocol::RemotePlayerDamage,
    ) {
        let (world_x, world_y) = {
            let Some(player) = self.remote_players.get_mut(&damage.character_id) else {
                return;
            };
            player.invincibility_remaining = Duration::from_secs(2);
            if damage.damage > 0
                && let Some(direction) = damage.direction.filter(|direction| *direction <= 1)
            {
                player.recoil_velocity_x = if direction == 0 { -1.5 } else { 1.5 };
            }
            (player.x + player.recoil_offset_x, player.y - 48.0)
        };
        if self.damage_numbers.len() == 64 {
            self.damage_numbers.remove(0);
        }
        self.damage_numbers.push(MobDamageNumber {
            world_x,
            world_y,
            digits: if damage.damage <= 0 {
                Vec::new()
            } else {
                damage
                    .damage
                    .to_string()
                    .bytes()
                    .map(|digit| digit - b'0')
                    .collect()
            },
            miss: damage.damage <= 0,
            critical: false,
            heal: false,
            player_damage: true,
            lifetime: Duration::from_millis(1500),
            rise_speed: 31.25,
            elapsed: Duration::ZERO,
        });
    }

    pub(super) fn show_local_player_damage(&mut self, damage: i32) {
        // Legacy Char::show_damage grants two seconds of contact immunity,
        // including when the displayed result is a miss.
        self.local_invincibility_remaining = Duration::from_secs(2);
        if self.damage_numbers.len() == 64 {
            self.damage_numbers.remove(0);
        }
        self.damage_numbers.push(MobDamageNumber {
            world_x: self.player.x,
            world_y: self.player.y - 48.0,
            digits: if damage <= 0 {
                Vec::new()
            } else {
                damage
                    .to_string()
                    .bytes()
                    .map(|digit| digit - b'0')
                    .collect()
            },
            miss: damage <= 0,
            critical: false,
            heal: false,
            player_damage: true,
            lifetime: Duration::from_millis(1500),
            rise_speed: 31.25,
            elapsed: Duration::ZERO,
        });
    }

    pub(super) fn show_local_heal_backlash(&mut self, damage: i32) {
        if damage <= 0 {
            return;
        }
        if self.damage_numbers.len() == 64 {
            self.damage_numbers.remove(0);
        }
        self.damage_numbers.push(MobDamageNumber {
            world_x: self.player.x,
            world_y: self.player.y - 48.0,
            digits: damage
                .to_string()
                .bytes()
                .map(|digit| digit - b'0')
                .collect(),
            miss: false,
            critical: false,
            heal: false,
            player_damage: true,
            lifetime: Duration::from_millis(1500),
            rise_speed: 31.25,
            elapsed: Duration::ZERO,
        });
    }

    pub(super) fn show_local_player_heal(&mut self, amount: i32) {
        if amount <= 0 {
            return;
        }
        if self.damage_numbers.len() == 64 {
            self.damage_numbers.remove(0);
        }
        self.damage_numbers.push(MobDamageNumber {
            world_x: self.player.x,
            world_y: self.player.y - 60.0,
            digits: amount
                .to_string()
                .bytes()
                .map(|digit| digit - b'0')
                .collect(),
            miss: false,
            critical: false,
            heal: true,
            player_damage: false,
            lifetime: Duration::from_millis(500),
            rise_speed: 7.5,
            elapsed: Duration::ZERO,
        });
    }

    pub(super) fn show_remote_player_heal(&mut self, character_id: i32, amount: i32) {
        if amount <= 0 {
            return;
        }
        let Some(player) = self.remote_players.get(&character_id) else {
            return;
        };
        let world_x = player.x + player.recoil_offset_x;
        let world_y = player.y - 60.0;
        if self.damage_numbers.len() == 64 {
            self.damage_numbers.remove(0);
        }
        self.damage_numbers.push(MobDamageNumber {
            world_x,
            world_y,
            digits: amount
                .to_string()
                .bytes()
                .map(|digit| digit - b'0')
                .collect(),
            miss: false,
            critical: false,
            heal: true,
            player_damage: false,
            lifetime: Duration::from_millis(500),
            rise_speed: 7.5,
            elapsed: Duration::ZERO,
        });
    }

    /// Predict only the locally controlled presentation. The authoritative
    /// server status replaces this timer and controls actual monster HP/state.
    pub(super) fn predict_guardian_stun(&mut self, object_id: i32, duration: Duration) {
        if let Some(mob) = self.mobs.get_mut(&object_id)
            && mob.can_target()
            && !mob.traits.boss
            && !duration.is_zero()
        {
            mob.combat.guardian_stun_remaining = duration;
            mob.combat.pending_attack = None;
            mob.apply_immobilized_pose();
        }
    }

    pub(super) fn apply_mob_status(&mut self, update: openstory_protocol::MobStatusUpdate) {
        let Some(mob) = self.mobs.get_mut(&update.object_id) else {
            return;
        };
        for entry in update.entries {
            let key = (entry.group, entry.flag);
            if mob
                .combat
                .status_sources
                .get(&key)
                .is_some_and(|source| *source != entry.skill_id)
            {
                mob.hit_effects.retain(|effect| effect.status != Some(key));
            }
            if entry.group == openstory_protocol::MobStatusMaskGroup::Second && entry.flag == 0x80 {
                mob.combat.guardian_stun_remaining = Duration::ZERO;
            }
            mob.statuses.insert((entry.group, entry.flag));
            mob.combat
                .status_values
                .insert((entry.group, entry.flag), entry.value);
            mob.combat
                .status_sources
                .insert((entry.group, entry.flag), entry.skill_id);
            if entry.group == openstory_protocol::MobStatusMaskGroup::Second
                && entry.flag == 0x10000
            {
                mob.combat.pending_attack = None;
                if matches!(mob.motion, MobMotion::Attack(_) | MobMotion::Skill(_)) {
                    mob.set_motion(MobMotion::Stand);
                }
            }
            if entry.group == openstory_protocol::MobStatusMaskGroup::Second && entry.flag == 0x200
            {
                mob.combat.poison_tick_remaining = Some(Duration::from_secs(1));
            }
        }
        if mob.is_immobilized() {
            mob.combat.pending_attack = None;
            mob.apply_immobilized_pose();
        }
    }

    pub(super) fn cancel_mob_status(&mut self, update: openstory_protocol::MobStatusCancel) {
        let Some(mob) = self.mobs.get_mut(&update.object_id) else {
            return;
        };
        for (group, mut mask) in [
            (
                openstory_protocol::MobStatusMaskGroup::First,
                update.first_mask,
            ),
            (
                openstory_protocol::MobStatusMaskGroup::Second,
                update.second_mask,
            ),
        ] {
            while mask != 0 {
                let flag = 1_u32 << mask.trailing_zeros();
                mob.statuses.remove(&(group, flag));
                if group == openstory_protocol::MobStatusMaskGroup::Second && flag == 0x80 {
                    mob.combat.guardian_stun_remaining = Duration::ZERO;
                }
                mob.combat.status_values.remove(&(group, flag));
                mob.combat.status_sources.remove(&(group, flag));
                if group == openstory_protocol::MobStatusMaskGroup::Second && flag == 0x200 {
                    mob.combat.poison_tick_remaining = None;
                }
                mask &= !flag;
            }
        }
        if mob.is_immobilized() {
            mob.apply_immobilized_pose();
        } else if !mob.dying {
            let desired = mob_motion_for_stance(mob.server_stance);
            if let Some(motion) = first_mob_motion(&mob.animations, desired) {
                if mob.motion != motion {
                    mob.motion = motion;
                    mob.frame_index = 0;
                    mob.elapsed = Duration::ZERO;
                }
            }
        }
    }

    pub(super) fn set_mob_control(&mut self, object_id: i32, mode: i8) {
        if let Some(mob) = self.mobs.get_mut(&object_id) {
            let newly_controlled = mob.control_mode <= 0 && mode > 0;
            mob.control_mode = mode;
            if mode != 2 {
                mob.pursuit_edge_backoff = 0;
            }
            if newly_controlled {
                mob.control_acked = false;
                if mob.motion == MobMotion::Stand && !mob.is_immobilized() {
                    mob.choose_next_move();
                }
            }
        }
    }

    pub(super) fn refresh_existing_mob(&mut self, spawn: &openstory_protocol::MapMobSpawn) -> bool {
        let Some(existing) = self.mobs.get(&spawn.object_id) else {
            return false;
        };
        if existing.mob_id != spawn.mob_id {
            self.mobs.remove(&spawn.object_id);
            self.pending_mob_kills.remove(&spawn.object_id);
            self.pending_mob_attack_impacts
                .retain(|impact| impact.object_id != spawn.object_id);
            return false;
        }
        if spawn.is_new_spawn {
            self.pending_mob_kills.remove(&spawn.object_id);
            self.pending_mob_attack_impacts
                .retain(|impact| impact.object_id != spawn.object_id);
        }
        let Some(mob) = self.mobs.get_mut(&spawn.object_id) else {
            return false;
        };
        mob.combat.untargetable = !spawn.targetable;
        if spawn.is_new_spawn || spawn.parent_object_id.is_some() {
            mob.combat.parent_object_id = spawn.parent_object_id;
        }
        if spawn.is_new_spawn {
            mob.statuses.clear();
            mob.combat.status_values.clear();
            mob.combat.status_sources.clear();
            mob.combat.poison_tick_remaining = None;
            mob.combat.guardian_stun_remaining = Duration::ZERO;
            mob.combat.pending_attack = None;
            mob.combat.cooldown = Duration::ZERO;
            mob.combat.current_mp = None;
            mob.combat.first_attack_done = false;
            mob.combat.self_destructing = false;
            mob.hit_effects.clear();
            mob.hp_percent = None;
            mob.hp_updated_at = None;
            mob.hp_bar_remaining = Duration::ZERO;
            mob.nameplate_remaining = Duration::ZERO;
            mob.jump_origin_foothold = None;
            mob.return_foothold = None;
            mob.pursuit_edge_backoff = 0;
        }
        for status in &spawn.statuses {
            let key = (status.group, status.flag);
            if mob
                .combat
                .status_sources
                .get(&key)
                .is_some_and(|source| *source != status.skill_id)
            {
                mob.hit_effects.retain(|effect| effect.status != Some(key));
            }
            mob.statuses.insert((status.group, status.flag));
            mob.combat
                .status_values
                .insert((status.group, status.flag), status.value);
            mob.combat
                .status_sources
                .insert((status.group, status.flag), status.skill_id);
            if status.group == openstory_protocol::MobStatusMaskGroup::Second
                && status.flag == 0x200
            {
                mob.combat.poison_tick_remaining = Some(Duration::from_secs(1));
            }
        }
        if mob.control_mode <= 0 {
            mob.x = f64::from(spawn.x);
            mob.y = f64::from(spawn.y);
            mob.body.x = mob.x;
            mob.body.y = mob.y;
            mob.body.previous_x = mob.x;
            mob.body.previous_y = mob.y;
            mob.body.horizontal_speed = 0.0;
            mob.body.vertical_speed = 0.0;
            mob.body.foothold_id = spawn.foothold;
            mob.foothold = spawn.foothold;
            mob.jump_origin_foothold = None;
            mob.return_foothold = None;
            mob.server_flip = spawn.stance & 1 == 0;
            mob.server_stance = spawn.stance;
            let desired = if mob.is_immobilized() {
                mob.immobilized_motion()
            } else {
                mob_motion_for_stance(spawn.stance)
            };
            if mob.motion != MobMotion::Regen || mob.is_immobilized() {
                mob.set_motion(desired);
            }
        }
        if spawn.control_mode > 0 && mob.control_mode <= 0 {
            mob.control_mode = spawn.control_mode;
            mob.control_acked = false;
        } else if spawn.control_mode > 0 {
            mob.control_mode = spawn.control_mode;
        }
        mob.dying = false;
        mob.fade_remaining = None;
        mob.fade_in_remaining = None;
        if mob.motion == MobMotion::Die {
            mob.set_motion(MobMotion::Stand);
            mob.refresh_server_stance();
        }
        if spawn.is_new_spawn {
            mob.start_regen();
        }
        true
    }

    pub(super) fn kill_mob(&mut self, object_id: i32, animation: i8) {
        if !self.mobs.contains_key(&object_id) {
            return;
        }
        if (0..=2).contains(&animation)
            && let Some(mob) = self.mobs.get_mut(&object_id)
        {
            mob.combat.untargetable = true;
            mob.combat.pending_attack = None;
        }
        if animation == 3
            && self
                .mobs
                .get(&object_id)
                .is_some_and(|mob| mob.traits.self_destruct_action == Some(3))
        {
            if self.mobs[&object_id].combat.self_destructing {
                return;
            }
            self.apply_mob_kill_animation(object_id, animation);
            self.prepare_mob_attack_visuals();
            return;
        }
        let impact_delay = self
            .pending_mob_attack_impacts
            .iter()
            .filter(|impact| impact.object_id == object_id)
            .map(|impact| impact.remaining)
            .max()
            .unwrap_or_default();
        if !impact_delay.is_zero() {
            self.pending_mob_kills.insert(
                object_id,
                PendingMobKill {
                    animation,
                    remaining: impact_delay,
                },
            );
            return;
        }
        self.apply_mob_kill_animation(object_id, animation);
    }

    pub(super) fn apply_mob_kill_animation(&mut self, object_id: i32, animation: i8) {
        if let Some(mob) = self.mobs.get_mut(&object_id) {
            self.detached_mob_hit_effects.extend(
                mob.hit_effects
                    .drain(..)
                    .filter(|effect| effect.status.is_none())
                    .map(|effect| DetachedMobHitEffect {
                        x: mob.x,
                        y: mob.y,
                        foothold_id: mob.body.foothold_id,
                        object_id,
                        effect,
                    }),
            );
        }
        if animation == 0 {
            self.mobs.remove(&object_id);
            return;
        }
        let Some(mob) = self.mobs.get_mut(&object_id) else {
            return;
        };
        mob.combat.pending_attack = None;
        mob.combat.attack_visuals_pending = false;
        match animation {
            3 if mob.traits.self_destruct_action == Some(3) => {
                if let Some(index) = mob.combat.attacks.keys().copied().next() {
                    mob.set_action_motion(MobMotion::Attack(index));
                    mob.schedule_attack(index);
                    mob.combat.self_destructing = true;
                    mob.combat.untargetable = true;
                    mob.dying = true;
                } else {
                    mob.set_motion(MobMotion::Die);
                    mob.dying = true;
                }
            }
            1 => {
                // The legacy client falls back to a stance the mob has when its
                // NX archive has no DIE clip, then keeps it until server removal.
                mob.set_motion(MobMotion::Die);
                mob.dying = true;
            }
            2 => {
                mob.dying = true;
                let opacity = if let Some(remaining) = mob.fade_remaining {
                    remaining.as_secs_f32() / MOB_FADE_DURATION.as_secs_f32()
                } else if let Some(remaining) = mob.fade_in_remaining {
                    1.0 - remaining.as_secs_f32() / MOB_FADE_DURATION.as_secs_f32()
                } else {
                    1.0
                }
                .clamp(0.0, 1.0);
                mob.fade_remaining = Some(MOB_FADE_DURATION.mul_f32(opacity));
                mob.fade_in_remaining = None;
            }
            _ => {}
        }
    }

    pub(super) fn remote_summary(&self, id: i32) -> Option<String> {
        let player = self.remote_players.get(&id)?;
        Some(format!(
            "{} id={} level={} job={} at ({:.1},{:.1}) from ({:.1},{:.1}) foothold={} stance={} skin={} face={} hair={}",
            player.name,
            id,
            player.level,
            player.job,
            player.x,
            player.y,
            player.previous_x,
            player.previous_y,
            player.foothold,
            player.stance,
            player.look.skin,
            player.look.face_id,
            player.look.hair_id,
        ))
    }

    pub(super) fn first_frame_for_motion(&self, motion: AvatarMotion) -> Option<usize> {
        self.avatar_frames
            .iter()
            .position(|frame| frame.motion == motion)
            .or_else(|| {
                let fallback = match motion {
                    AvatarMotion::Stand => AvatarMotion::Walk,
                    AvatarMotion::Sit => AvatarMotion::Stand,
                    AvatarMotion::Alert | AvatarMotion::Crouch | AvatarMotion::Swim => {
                        AvatarMotion::Stand
                    }
                    AvatarMotion::Walk
                    | AvatarMotion::Jump
                    | AvatarMotion::Ladder
                    | AvatarMotion::Rope => AvatarMotion::Stand,
                    AvatarMotion::Attack(_) => AvatarMotion::Stand,
                };
                self.avatar_frames
                    .iter()
                    .position(|frame| frame.motion == fallback)
            })
            .or_else(|| (!self.avatar_frames.is_empty()).then_some(0))
    }

    pub(super) fn refresh_avatar_draws(&self, draws: &mut [(usize, SpriteRect)]) {
        for (frame_index, frame) in self.avatar_frames.iter().enumerate() {
            let active = self.active_avatar_frame == Some(frame_index);
            for sprite in &frame.sprites {
                let Some(index) = sprite.draw_index else {
                    continue;
                };
                let Some((_, rect)) = draws.get_mut(index) else {
                    continue;
                };
                *rect = sprite.rect;
                if active && self.facing_right {
                    rect.x = 1024.0 - (rect.x + rect.width);
                }
                if !active {
                    rect.width = 0.0;
                    rect.height = 0.0;
                }
            }
        }
    }
}
