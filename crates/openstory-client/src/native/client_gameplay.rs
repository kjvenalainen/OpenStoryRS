use super::*;

fn adjusted_resource_maximum(maximum: u16, bonus: i16, cap: u16) -> u16 {
    let adjusted = i64::from(maximum) * (100 + i64::from(bonus.max(0))) / 100;
    adjusted.min(i64::from(cap.max(maximum))) as u16
}

fn prepare_charge_buff_update(
    buffs: &mut CharacterBuffs,
    entries: &[openstory_protocol::CharacterBuffEntry],
) {
    if let Some(skill_id) = entries
        .iter()
        .map(|entry| entry.skill_id)
        .find(|skill_id| openstory_core::combat::is_white_knight_charge_buff(*skill_id))
    {
        replace_white_knight_charge_buffs(buffs, skill_id);
    }
}

impl ClientApp {
    pub(super) fn has_crusader_combo_skill(&self) -> bool {
        [SKILL_CRUSADER_COMBO, SKILL_HERO_ADVANCED_COMBO]
            .into_iter()
            .any(|skill_id| {
                self.skills
                    .get(&skill_id)
                    .is_some_and(|skill| skill.level > 0)
            })
    }

    pub(super) fn update_boss_hp_gauge(&mut self, mob_id: i32, percentage: u8) {
        if self.boss_hp_health.is_some() {
            return;
        }
        self.render_boss_hp_gauge(mob_id, f64::from(percentage) / 100.0, 1, 0, false);
    }

    pub(super) fn apply_boss_health(&mut self, health: openstory_core::boss::BossHealth) {
        if !health.alive() {
            if self
                .boss_hp_health
                .is_some_and(|old| old.template_id == health.template_id)
            {
                self.clear_boss_hp_gauge();
            }
            return;
        }
        self.boss_hp_health = Some(health);
        self.render_boss_hp_gauge(
            health.template_id,
            health.fraction(),
            health.color,
            health.background_color,
            true,
        );
    }

    fn render_boss_hp_gauge(
        &mut self,
        mob_id: i32,
        fraction: f64,
        color: u8,
        background_color: u8,
        persistent: bool,
    ) {
        if fraction <= 0.0 {
            self.clear_boss_hp_gauge();
            return;
        }
        let name_path = format!("Mob.img/{mob_id}/name");
        let name = self
            .string_archive
            .root()
            .resolve(&name_path)
            .ok()
            .flatten()
            .and_then(|node| match node.value().ok()? {
                NodeValue::String(value) if !value.trim().is_empty() => Some(value),
                _ => None,
            })
            .unwrap_or_else(|| format!("Monster {mob_id}"));
        let panel = match build_boss_hp_gauge_panel_with_colors(
            &self.legacy_ui_archive,
            &self.mob_archive,
            &self.font,
            mob_id,
            &name,
            fraction,
            color,
            background_color,
        ) {
            Ok(panel) => panel,
            Err(error) => {
                eprintln!("OpenStoryRS: could not render v83 boss HP gauge: {error}");
                self.clear_boss_hp_gauge();
                return;
            }
        };
        let Some(renderer) = self.renderer.as_ref() else {
            return;
        };
        if let Some(texture) = self.boss_hp_gauge_texture.as_ref() {
            if let Err(error) = renderer.update_bgra(texture, &panel.pixels) {
                eprintln!("OpenStoryRS: could not update boss HP gauge: {error}");
                self.clear_boss_hp_gauge();
                return;
            }
        } else {
            match renderer.upload_bgra(panel.width, panel.height, &panel.pixels) {
                Ok(texture) => self.boss_hp_gauge_texture = Some(texture),
                Err(error) => {
                    eprintln!("OpenStoryRS: could not upload boss HP gauge: {error}");
                    self.clear_boss_hp_gauge();
                    return;
                }
            }
        }
        self.boss_hp_gauge_remaining = if persistent {
            Duration::MAX
        } else {
            Duration::from_secs(4)
        };
    }

    pub(super) fn clear_boss_hp_gauge(&mut self) {
        self.boss_hp_health = None;
        self.boss_hp_gauge_texture = None;
        self.boss_hp_gauge_remaining = Duration::ZERO;
    }

    pub(super) fn enter_death_state(&mut self) {
        if self.death_notice {
            return;
        }
        self.death_notice = true;
        self.death_respawn_pending = false;
        self.gameplay_input = GameplayInput::default();
        self.npc_dialogue = None;
        self.pending_scripted_quest_end = None;
        self.inventory_drag_source = None;
        self.inventory_drop_prompt = None;
        self.inventory_drop_prompt_texture = None;
        if let Some(look) = self
            .active_character
            .as_ref()
            .map(|character| character.look.clone())
        {
            let death_art = self.load_character_death_art(&look);
            if let Some(scene) = self.map_scene.as_mut() {
                scene.local_death_art = death_art;
            }
        }
        if let Some(scene) = self.map_scene.as_mut() {
            if !scene.player.on_ground
                && let Some((foothold_id, ground_y)) = scene
                    .footholds
                    .as_ref()
                    .and_then(|tree| tree.find_below(scene.player.x, scene.player.y))
            {
                scene.player.y = ground_y;
                scene.player.previous_x = scene.player.x;
                scene.player.previous_y = ground_y;
                scene.player.foothold_id = foothold_id;
                if let Some(foothold) = scene
                    .footholds
                    .as_ref()
                    .and_then(|tree| tree.get(foothold_id))
                {
                    scene.player.foothold_layer = foothold.layer;
                    scene.player.foothold_slope = foothold.slope();
                }
                scene.player.ground_below = ground_y;
                scene.player.on_ground = true;
            }
            scene.player.horizontal_speed = 0.0;
            scene.player.vertical_speed = 0.0;
            scene.attack_stance = None;
            scene.desired_avatar_motion = AvatarMotion::Stand;
            scene.active_avatar_frame =
                first_avatar_frame(&scene.avatar_frames, AvatarMotion::Stand);
            scene.avatar_elapsed = Duration::ZERO;
        }
        if let Some(scene) = self.map_scene.as_ref() {
            self.audio.play_world_sound(
                &self.sound_archive,
                "Game.img/Tombstone",
                (rounded_i16(scene.player.x), rounded_i16(scene.player.y)),
            );
        }
        self.refresh_death_notice_texture();
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
    }

    pub(super) fn refresh_death_notice_texture(&mut self) {
        if !self.death_notice {
            self.death_notice_texture = None;
            return;
        }
        let pixels = render_death_notice(
            &self.font,
            &self.legacy_ui_archive,
            self.death_respawn_pending,
        );
        let Some(renderer) = self.renderer.as_ref() else {
            return;
        };
        let result = if let Some(texture) = self.death_notice_texture.as_ref() {
            renderer.update_bgra(texture, &pixels).map(|()| None)
        } else {
            renderer.upload_bgra(1024, 768, &pixels).map(Some)
        };
        match result {
            Ok(Some(texture)) => self.death_notice_texture = Some(texture),
            Ok(None) => {}
            Err(error) => eprintln!("OpenStoryRS: could not render death notice: {error}"),
        }
    }

    pub(super) fn clear_death_state(&mut self) {
        self.death_notice = false;
        self.death_respawn_pending = false;
        self.death_notice_texture = None;
        if let Some(scene) = self.map_scene.as_mut() {
            scene.local_death_art = None;
        }
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
    }

    pub(super) fn request_death_respawn(&mut self) {
        if !self.death_notice || self.death_respawn_pending || !self.channel_connected {
            return;
        }
        // The legacy server only enters its dead-player respawn path when the
        // target map is not -1; target 0 asks it to use this map's return map.
        let Ok(packet) = openstory_protocol::change_map_packet(true, 0, "", false) else {
            eprintln!("OpenStoryRS: could not encode nearest-town respawn request");
            return;
        };
        let Some(session) = self.session.as_ref() else {
            return;
        };
        match session.send_packet(packet) {
            Ok(()) => {
                self.death_respawn_pending = true;
                self.refresh_death_notice_texture();
            }
            Err(error) => {
                eprintln!("OpenStoryRS: could not request nearest-town respawn: {error}");
                self.channel_connected = false;
            }
        }
    }

    pub(super) fn apply_character_buffs(
        &mut self,
        update: openstory_protocol::CharacterBuffUpdate,
    ) {
        let combo_count = update
            .entries
            .iter()
            .find(|entry| {
                entry.key.group == openstory_protocol::BuffMaskGroup::Second
                    && entry.key.flag == BUFFSTAT_COMBO
            })
            .map(|entry| combo_visible_orbs(i32::from(entry.value)));
        let mount_changed = update.entries.iter().any(|entry| {
            entry.key.group == openstory_protocol::BuffMaskGroup::First
                && entry.key.flag == STATUS_MONSTER_RIDING
        });
        let disease_effects = update
            .entries
            .iter()
            .filter(|entry| {
                !(entry.key.group == openstory_protocol::BuffMaskGroup::First
                    && entry.key.flag == BUFFSTAT_ENERGY_CHARGE)
            })
            .filter_map(|entry| mob_disease_skill_parts(entry.skill_id))
            .collect::<HashSet<_>>();
        let now = Instant::now();
        if let Some(target) = update.homing_target {
            let marker = (target > 0)
                .then(|| self.load_skill_point_effect(5_211_006).ok().flatten())
                .flatten();
            if let Some(scene) = self.map_scene.as_mut() {
                scene.homing_target = (target > 0).then_some(target);
                scene.homing_marker = marker.map(|frames| MapScreenEffect {
                    frames,
                    frame_index: 0,
                    elapsed: Duration::ZERO,
                });
            }
        }
        // A charge can contribute more than the WK_CHARGE stat. Clear the old
        // source once before applying any entries, regardless of their flags.
        prepare_charge_buff_update(&mut self.active_buffs, &update.entries);
        for entry in update.entries {
            if entry.key.group == openstory_protocol::BuffMaskGroup::First
                && entry.key.flag == 0x0080_0000_0000_0000
            {
                continue;
            }
            if entry.key.group == openstory_protocol::BuffMaskGroup::First
                && entry.key.flag == BUFFSTAT_ENERGY_CHARGE
            {
                update_energy_charge(
                    &mut self.active_buffs,
                    entry.value,
                    self.active_character
                        .as_ref()
                        .map_or(0, |character| character.stats.job),
                    now,
                );
                continue;
            }
            let _ = self.active_buffs.apply(
                character_buff_key(entry.key.group, entry.key.flag),
                entry.value,
                entry.skill_id,
                entry.duration_ms,
                now,
            );
        }
        if let Some(combo_count) = combo_count
            && self.has_crusader_combo_skill()
        {
            self.show_combo_orbs(None, combo_count);
        }
        if character_has_buff(
            &self.active_buffs,
            openstory_protocol::BuffMaskGroup::Second,
            STATUS_SEDUCE,
        ) {
            self.stand_from_local_seat();
            if let Some(scene) = self.map_scene.as_mut() {
                if scene.local_ladder.take().is_some() {
                    scene.player.on_ground = false;
                    scene.player.mode = PhysicsMode::Normal;
                }
                scene.attack_stance = None;
            }
        }
        for (skill_type, skill_level) in disease_effects {
            self.show_mob_disease_effect(None, skill_type, skill_level);
        }
        if mount_changed
            && let Some(look) = self
                .active_character
                .as_ref()
                .map(|character| character.look.clone())
        {
            self.refresh_local_mount(&look);
        }
        self.refresh_map_hud();
        self.refresh_status_texture();
    }

    pub(super) fn retain_active_disease_visuals(&mut self) {
        let active: HashSet<_> = self
            .active_buffs
            .values()
            .filter_map(|buff| mob_disease_skill_parts(buff.skill_id))
            .collect();
        if let Some(scene) = self.map_scene.as_mut() {
            scene.character_effects.retain(|effect| {
                effect.character_id.is_some()
                    || effect
                        .disease
                        .is_none_or(|disease| active.contains(&disease))
            });
        }
    }

    pub(super) fn show_mob_disease_effect(
        &mut self,
        character_id: Option<i32>,
        skill_type: u16,
        skill_level: u16,
    ) {
        if self.map_scene.is_none() {
            return;
        }
        let animations = match self.load_mob_disease_effect(skill_type, skill_level) {
            Ok(animations) => animations,
            Err(error) => {
                eprintln!(
                    "OpenStoryRS: could not load mob disease effect {skill_type}/{skill_level}: {error}"
                );
                Vec::new()
            }
        };
        let repeat = self
            .skill_archive
            .root()
            .resolve(&format!(
                "MobSkill.img/{skill_type}/level/{skill_level}/affected"
            ))
            .ok()
            .flatten()
            .is_some_and(|node| integer_property(&node, "repeat").unwrap_or(0) != 0);
        if let Some(scene) = self.map_scene.as_mut() {
            scene.character_effects.retain(|effect| {
                !(effect.character_id == character_id
                    && effect.disease == Some((skill_type, skill_level)))
            });
            let first = scene.character_effects.len();
            scene.show_character_skill_effect(character_id, animations, 1.0);
            if repeat {
                for effect in &mut scene.character_effects[first..] {
                    effect.disease = Some((skill_type, skill_level));
                }
            }
        }
    }

    pub(super) fn cancel_character_buffs(
        &mut self,
        update: openstory_protocol::CharacterBuffCancel,
    ) {
        let mount_cancelled = update.first_mask & STATUS_MONSTER_RIDING != 0;
        let combo_cancelled = update.second_mask & BUFFSTAT_COMBO != 0;
        if update.first_mask & 0x0080_0000_0000_0000 != 0
            && let Some(scene) = self.map_scene.as_mut()
        {
            scene.homing_target = None;
            scene.homing_marker = None;
        }
        self.active_buffs
            .cancel_masks(update.first_mask, update.second_mask);
        if combo_cancelled {
            self.show_combo_orbs(None, 0);
        }
        self.retain_active_disease_visuals();
        if mount_cancelled
            && let Some(look) = self
                .active_character
                .as_ref()
                .map(|character| character.look.clone())
        {
            self.refresh_local_mount(&look);
        }
        self.refresh_map_hud();
        self.refresh_status_texture();
    }

    pub(super) fn cancel_active_buff_at(&mut self, cursor: Point) -> bool {
        let skill_id = self
            .buff_list_skill_ids
            .iter()
            .enumerate()
            .find_map(|(index, skill_id)| {
                let left = self.logical_width() - 35.0 - 32.0 * index as f32;
                (cursor.x >= left
                    && cursor.x < left + 32.0
                    && (BUFF_LIST_Y..BUFF_LIST_Y + 32.0).contains(&cursor.y))
                .then_some(*skill_id)
            });
        let Some(skill_id) = skill_id else {
            return false;
        };
        if !self.channel_connected {
            return false;
        }
        let Some(session) = self.session.as_ref() else {
            return false;
        };
        if let Err(error) = session.send_packet(openstory_protocol::cancel_buff_packet(skill_id)) {
            eprintln!("OpenStoryRS: could not cancel active buff {skill_id}: {error}");
            self.channel_connected = false;
            return false;
        }

        let was_riding = self
            .active_buffs
            .get(&character_buff_key(
                openstory_protocol::BuffMaskGroup::First,
                STATUS_MONSTER_RIDING,
            ))
            .is_some_and(|buff| buff.value > 0);
        self.active_buffs.cancel_skill(skill_id);
        if skill_id == SKILL_CRUSADER_COMBO {
            self.show_combo_orbs(None, 0);
        }
        let auto_buff_changed = self.auto_buff_skills.remove(&skill_id);
        if auto_buff_changed {
            self.auto_buff_skill_entries.remove(&skill_id);
            self.auto_buff_retry_at.remove(&skill_id);
            self.refresh_auto_buff_indicators();
        }
        self.refresh_buff_list_texture(Instant::now());
        self.refresh_map_hud();
        self.refresh_status_texture();
        if was_riding
            && !self.active_buffs.contains_key(&character_buff_key(
                openstory_protocol::BuffMaskGroup::First,
                STATUS_MONSTER_RIDING,
            ))
            && let Some(look) = self
                .active_character
                .as_ref()
                .map(|character| character.look.clone())
        {
            self.refresh_local_mount(&look);
        }
        true
    }

    pub(super) fn active_buff_value(
        &self,
        group: openstory_protocol::BuffMaskGroup,
        flag: u64,
    ) -> i16 {
        self.active_buffs
            .value(&character_buff_key(group, flag), Instant::now())
    }

    pub(super) fn effective_resource_maxima(&self, hp: u16, mp: u16) -> (u16, u16) {
        let bonus = |flag| self.active_buff_value(openstory_protocol::BuffMaskGroup::Second, flag);
        (
            adjusted_resource_maximum(hp, bonus(0x0000_2000_0000_0000), 30_000),
            adjusted_resource_maximum(mp, bonus(0x0000_4000_0000_0000), u16::MAX),
        )
    }

    pub(super) fn expire_character_buffs(&mut self, now: Instant) {
        let initial_count = self.active_buffs.len();
        let was_riding = self
            .active_buffs
            .get(&character_buff_key(
                openstory_protocol::BuffMaskGroup::First,
                STATUS_MONSTER_RIDING,
            ))
            .is_some_and(|buff| buff.value > 0);
        self.active_buffs.expire(now);
        if self
            .active_buffs
            .get_active(
                &character_buff_key(openstory_protocol::BuffMaskGroup::Second, BUFFSTAT_COMBO),
                now,
            )
            .is_none()
        {
            self.show_combo_orbs(None, 0);
        }
        self.retain_active_disease_visuals();
        let map_loading = self.map_loading_started_at.is_some();
        if self.active_buffs.len() != initial_count && !map_loading {
            self.refresh_map_hud();
            self.refresh_status_texture();
        }
        if !map_loading
            && self.buff_list_refreshed_at.is_none_or(|last| {
                now.saturating_duration_since(last) >= Duration::from_millis(125)
            })
        {
            self.refresh_buff_list_texture(now);
        }
        if !map_loading
            && self.current_field.is_some()
            && !self.skill_cooldowns.is_empty()
            && self
                .quickslot_cooldown_refreshed_at
                .is_none_or(|last| now.saturating_duration_since(last) >= Duration::from_millis(50))
        {
            self.quickslot_cooldown_refreshed_at = Some(now);
            self.refresh_quickslots_texture();
            self.refresh_key_config_texture();
            self.refresh_skill_book_texture();
            self.skill_cooldowns
                .retain(|_, cooldown| cooldown.expires_at > now);
        }
        if was_riding
            && !self.active_buffs.contains_key(&character_buff_key(
                openstory_protocol::BuffMaskGroup::First,
                STATUS_MONSTER_RIDING,
            ))
            && !map_loading
            && let Some(look) = self
                .active_character
                .as_ref()
                .map(|character| character.look.clone())
        {
            self.refresh_local_mount(&look);
        }
        self.maintain_auto_buff_skills(now);
    }

    pub(super) fn maintain_auto_buff_skills(&mut self, now: Instant) {
        if self.auto_buff_skills.is_empty()
            || self.current_field.is_none()
            || self.map_loading_started_at.is_some()
            || !self.channel_connected
            || self.session.is_none()
            || self
                .map_scene
                .as_ref()
                .is_some_and(|scene| scene.attack_stance.is_some())
        {
            return;
        }

        let skill_ids = self.auto_buff_skills.iter().copied().collect::<Vec<_>>();
        let mut indicators_changed = false;
        for skill_id in skill_ids {
            let Some(learned) = self.skills.get(&skill_id).copied() else {
                self.auto_buff_skills.remove(&skill_id);
                self.auto_buff_skill_entries.remove(&skill_id);
                self.auto_buff_retry_at.remove(&skill_id);
                indicators_changed = true;
                continue;
            };
            if learned.level <= 0 {
                self.auto_buff_skills.remove(&skill_id);
                self.auto_buff_skill_entries.remove(&skill_id);
                self.auto_buff_retry_at.remove(&skill_id);
                indicators_changed = true;
                continue;
            }

            let cached_entry = self.auto_buff_skill_entries.get(&skill_id).cloned();
            let skill = match cached_entry {
                Some(skill)
                    if skill.level == learned.level
                        && skill.master_level == learned.master_level =>
                {
                    skill
                }
                _ => {
                    let Some(skill) = self.skill_ui_entry_by_id(skill_id) else {
                        continue;
                    };
                    if !skill.stat_buff || skill.level <= 0 {
                        self.auto_buff_skills.remove(&skill_id);
                        self.auto_buff_skill_entries.remove(&skill_id);
                        self.auto_buff_retry_at.remove(&skill_id);
                        indicators_changed = true;
                        continue;
                    }
                    self.auto_buff_skill_entries.insert(skill_id, skill.clone());
                    skill
                }
            };

            if self
                .active_buffs
                .values()
                .any(|buff| buff.skill_id == skill_id && buff.is_active_at(now))
            {
                self.auto_buff_retry_at.remove(&skill_id);
                continue;
            }
            if self
                .auto_buff_retry_at
                .get(&skill_id)
                .is_some_and(|retry_at| *retry_at > now)
                || self
                    .skill_cooldowns
                    .get(&skill_id)
                    .is_some_and(|cooldown| cooldown.expires_at > now)
                || character_has_buff(
                    &self.active_buffs,
                    openstory_protocol::BuffMaskGroup::Second,
                    STATUS_STUN,
                )
                || character_has_buff(
                    &self.active_buffs,
                    openstory_protocol::BuffMaskGroup::Second,
                    STATUS_SEAL,
                )
            {
                continue;
            }
            let Some(character) = self.active_character.as_ref() else {
                continue;
            };
            if skill_missing_required_item(&skill, self.inventory.as_ref()) {
                self.auto_buff_skills.remove(&skill_id);
                self.auto_buff_skill_entries.remove(&skill_id);
                self.auto_buff_retry_at.remove(&skill_id);
                indicators_changed = true;
                let required_item = skill
                    .item_requirement
                    .map(|(item_id, _)| {
                        item_name(item_id, &self.string_archive, &mut self.item_name_cache)
                    })
                    .unwrap_or_else(|| "the required item".to_owned());
                self.push_chat_line(
                    format!(
                        "[Skills] {} auto-recast disabled: you need {} to cast this skill.",
                        skill.name, required_item
                    ),
                    [255, 215, 128],
                );
                continue;
            }
            let mut checked_skill = skill.clone();
            let (mp_percent, _) =
                elemental_amplification(&self.skill_archive, &self.skills, character.stats.job);
            checked_skill.mp_cost = effective_skill_mp_cost(&skill, mp_percent, &self.active_buffs);
            if skill_use_block_reason(
                &checked_skill,
                character,
                self.inventory.as_ref(),
                &self.active_buffs,
                now,
            )
            .is_some()
            {
                // Keep the skill armed while its MP or another use requirement
                // is unavailable; the next frame checks again.
                continue;
            }

            self.auto_buff_retry_at
                .insert(skill_id, now + Duration::from_secs(2));
            self.use_skill(&skill);
            if self
                .map_scene
                .as_ref()
                .is_some_and(|scene| scene.attack_stance.is_some())
            {
                break;
            }
        }
        if indicators_changed {
            self.refresh_auto_buff_indicators();
        }
    }

    pub(super) fn schedule_skill_hit_sounds(
        &mut self,
        skill_id: i32,
        events: &[(i32, (i16, i16), Duration)],
    ) {
        if skill_id <= 0 {
            return;
        }
        let start = Instant::now();
        for (object_id, position, delay) in events {
            if delay.is_zero() {
                self.audio
                    .play_skill_hit(&self.sound_archive, skill_id, *position);
                continue;
            }
            if self.pending_skill_hit_sounds.len() >= 512 {
                self.pending_skill_hit_sounds.remove(0);
            }
            if let Some(play_at) = start.checked_add(*delay) {
                self.pending_skill_hit_sounds.push(PendingSkillHitSound {
                    object_id: *object_id,
                    skill_id,
                    play_at,
                });
            }
        }
    }

    pub(super) fn play_due_skill_hit_sounds(&mut self, now: Instant) {
        let mut due = Vec::new();
        self.pending_skill_hit_sounds.retain(|sound| {
            if sound.play_at <= now {
                due.push(*sound);
                false
            } else {
                true
            }
        });
        for sound in due {
            let target_position = self
                .map_scene
                .as_ref()
                .and_then(|scene| scene.mobs.get(&sound.object_id))
                .map(|mob| (rounded_i16(mob.x), rounded_i16(mob.y)));
            if let Some(position) = target_position {
                self.audio
                    .play_skill_hit(&self.sound_archive, sound.skill_id, position);
            }
        }
    }

    pub(super) fn schedule_mob_hit_sounds(&mut self, events: &[(i32, i32, (i16, i16), Duration)]) {
        let start = Instant::now();
        for (object_id, mob_id, position, delay) in events {
            if delay.is_zero() {
                self.audio
                    .play_mob_hit(&self.sound_archive, *mob_id, *position);
                continue;
            }
            if self.pending_mob_hit_sounds.len() >= 512 {
                self.pending_mob_hit_sounds.remove(0);
            }
            if let Some(play_at) = start.checked_add(*delay) {
                self.pending_mob_hit_sounds.push(PendingMobHitSound {
                    object_id: *object_id,
                    mob_id: *mob_id,
                    play_at,
                });
            }
        }
    }

    pub(super) fn play_due_mob_hit_sounds(&mut self, now: Instant) {
        let mut due = Vec::new();
        self.pending_mob_hit_sounds.retain(|sound| {
            if sound.play_at <= now {
                due.push(*sound);
                false
            } else {
                true
            }
        });
        for sound in due {
            let target_position = self
                .map_scene
                .as_ref()
                .and_then(|scene| scene.mobs.get(&sound.object_id))
                .map(|mob| (rounded_i16(mob.x), rounded_i16(mob.y)));
            if let Some(position) = target_position {
                self.audio
                    .play_mob_hit(&self.sound_archive, sound.mob_id, position);
            }
        }
    }

    pub(super) fn refresh_map_hud(&mut self) {
        if self.map_scene.is_none() {
            self.map_hud_texture = None;
            self.buff_list_texture = None;
            return;
        }
        let Some(character) = self.active_character.as_ref() else {
            self.map_hud_texture = None;
            self.buff_list_texture = None;
            return;
        };
        let mut stats = character.stats.clone();
        (stats.max_hp, stats.max_mp) = self.effective_resource_maxima(stats.max_hp, stats.max_mp);
        let collapsed_chat_line = self
            .chat_lines
            .back()
            .map(|line| (line.text.as_str(), line.color));
        let pixels = render_map_hud(
            &self.font,
            self.status_bar_number_font.as_ref(),
            self.status_bar_level_font.as_ref(),
            self.status_bar_layout,
            &stats,
            &self.active_buffs,
            collapsed_chat_line,
            None,
        );
        let Some(renderer) = self.renderer.as_ref() else {
            return;
        };
        const WIDTH: u32 = 1024;
        let height = self.status_bar_layout.height();
        let result = if let Some(texture) = self.map_hud_texture.as_ref() {
            renderer.update_bgra(texture, &pixels).map(|()| None)
        } else {
            renderer.upload_bgra(WIDTH, height, &pixels).map(Some)
        };
        match result {
            Ok(Some(texture)) => self.map_hud_texture = Some(texture),
            Ok(None) => {}
            Err(error) => eprintln!("OpenStory: could not update map HUD: {error}"),
        }
        self.refresh_buff_list_texture(Instant::now());
    }

    pub(super) fn refresh_buff_list_texture(&mut self, now: Instant) {
        self.buff_list_refreshed_at = Some(now);
        self.buff_list_skill_ids.clear();
        if self.map_scene.is_none() || self.active_character.is_none() {
            self.buff_list_texture = None;
            return;
        }

        let mut unique_buffs = std::collections::BTreeMap::new();
        for buff in self.active_buffs.values().copied().filter(|buff| {
            buff.expires_at.is_none_or(|expires_at| expires_at > now) && buff.skill_id != 0
        }) {
            unique_buffs.entry(buff.skill_id).or_insert(buff);
        }
        let mut icons = Vec::with_capacity(unique_buffs.len());
        for (buff_id, buff) in unique_buffs {
            let Some(action) = buff_id.checked_abs() else {
                continue;
            };
            let kind = if buff_id > 0 { 1 } else { 2 };
            let Some((width, height, pixels)) =
                self.quickslot_icon_pixels(openstory_protocol::KeyBinding { kind, action })
            else {
                continue;
            };
            let remaining = buff
                .expires_at
                .map(|expires_at| expires_at.saturating_duration_since(now));
            if self.buff_list_skill_ids.len() < 31 {
                self.buff_list_skill_ids.push(buff_id);
            }
            icons.push((
                width,
                height,
                pixels,
                remaining,
                buff.duration_ms,
                now.saturating_duration_since(buff.applied_at),
            ));
        }
        if icons.is_empty() {
            self.buff_list_texture = None;
            return;
        }

        let pixels = render_buff_list_pixels(&icons);
        let Some(renderer) = self.renderer.as_ref() else {
            return;
        };
        let result = if let Some(texture) = self.buff_list_texture.as_ref() {
            renderer.update_bgra(texture, &pixels).map(|()| None)
        } else {
            renderer
                .upload_bgra(1024, BUFF_LIST_HEIGHT, &pixels)
                .map(Some)
        };
        match result {
            Ok(Some(texture)) => self.buff_list_texture = Some(texture),
            Ok(None) => {}
            Err(error) => eprintln!("OpenStoryRS: could not update buff icons: {error}"),
        }
    }

    pub(super) fn load_native_status_bar(&mut self) {
        self.map_hud_texture = None;
        self.status_bar_draw_indices.clear();
        self.status_bar_gauges = [None; 3];
        self.status_bar_number_font = None;
        self.status_bar_level_font = None;
        let (sprites, gauge_sprite_indices, layout) =
            match build_status_bar_sprites(&self.legacy_ui_archive) {
                Ok(assets) => assets,
                Err(error) => {
                    eprintln!("OpenStoryRS: native status bar is unavailable: {error}");
                    return;
                }
            };
        self.status_bar_layout = layout;
        let number_path = match layout {
            StatusBarLayout::Modern => "StatusBar2.img/mainBar/gauge/number",
            StatusBarLayout::V83 => "StatusBar.img/number",
        };
        let number_archive = match layout {
            StatusBarLayout::Modern => &self.ui_archive,
            StatusBarLayout::V83 => &self.legacy_ui_archive,
        };
        match load_status_bar_number_font(number_archive, number_path) {
            Ok(font) => self.status_bar_number_font = Some(font),
            Err(error) => {
                eprintln!("OpenStoryRS: native status-bar number font is unavailable: {error}");
                self.status_bar_number_font = None;
            }
        }
        if layout == StatusBarLayout::V83 {
            match load_v83_status_bar_level_font(&self.legacy_ui_archive) {
                Ok(font) => self.status_bar_level_font = Some(font),
                Err(error) => {
                    eprintln!("OpenStoryRS: native level digits are unavailable: {error}")
                }
            }
        }
        let uploaded = match self.upload_dynamic_sprites(sprites) {
            Ok(draws) => draws,
            Err(error) => {
                eprintln!("OpenStoryRS: could not upload native status bar: {error}");
                return;
            }
        };
        let gauge_set: HashSet<usize> = gauge_sprite_indices
            .iter()
            .flat_map(|gauge| {
                [Some(gauge.fill_index), gauge.start_index, gauge.end_index]
                    .into_iter()
                    .flatten()
            })
            .collect();
        self.status_bar_draw_indices = uploaded
            .iter()
            .enumerate()
            .filter(|(index, _)| !gauge_set.contains(index))
            .map(|(_, draw)| *draw)
            .collect();
        self.status_bar_gauges = gauge_sprite_indices.map(|gauge| {
            let (texture_index, rect) = uploaded[gauge.fill_index];
            Some(StatusBarGauge {
                texture_index,
                start_texture_index: gauge.start_index.map(|index| uploaded[index].0),
                end_texture_index: gauge.end_index.map(|index| uploaded[index].0),
                x: rect.x,
                y: rect.y,
                width: rect.width,
                height: rect.height,
            })
        });
    }

    pub(super) fn refresh_minimap_texture(&mut self) {
        if self.minimap_ui_assets.is_none() {
            let loaded = minimap::UiAssets::load(&self.ui_archive);
            if let Err(error) = &loaded {
                eprintln!("OpenStoryRS: minimap UI art unavailable: {error}");
            }
            self.minimap_ui_assets = Some(loaded);
        }
        let Some(Ok(ui_assets)) = self.minimap_ui_assets.as_ref() else {
            self.clear_minimap_texture();
            return;
        };
        let Some(scene) = self.map_scene.as_ref() else {
            self.clear_minimap_texture();
            return;
        };
        let Some(data) = scene.minimap.as_ref().filter(|data| !data.hidden) else {
            self.clear_minimap_texture();
            return;
        };
        if let Some(object_id) = self.minimap_search.selected_object_id(scene.map_id)
            && let Some(npc) = scene.npcs.get(&object_id)
        {
            self.minimap_search.update_selected_position(
                scene.map_id,
                object_id,
                npc.x as f32,
                npc.y as f32,
            );
        }
        let presentation = scene.minimap_presentation;
        if presentation != minimap::Presentation::Expanded || !data.has_map() {
            self.minimap_search.blur();
        }

        let mut markers = Vec::with_capacity(
            1 + scene.npcs.len() + scene.mobs.len() + scene.remote_players.len(),
        );
        markers.push(minimap::Marker {
            kind: minimap::MarkerKind::Player,
            x: scene.player.x as f32,
            y: scene.player.y as f32,
            facing_left: !scene.facing_right,
            name: None,
            npc_object_id: None,
            sprite: None,
        });
        let named_npcs: Vec<_> = scene
            .npcs
            .iter()
            .map(|(&object_id, npc)| {
                let name = nx_string_value(
                    &self.string_archive,
                    &format!("Npc.img/{}/name", npc.npc_id),
                )
                .unwrap_or_else(|| format!("NPC {}", npc.npc_id));
                (object_id, npc, name)
            })
            .collect();
        markers.extend(
            named_npcs
                .iter()
                .map(|(object_id, npc, name)| minimap::Marker {
                    kind: minimap::MarkerKind::Npc,
                    x: npc.x as f32,
                    y: npc.y as f32,
                    facing_left: npc.flipped,
                    name: Some(name),
                    npc_object_id: Some(*object_id),
                    sprite: None,
                }),
        );
        markers.extend(
            scene
                .mobs
                .values()
                .filter(|mob| !mob.dying)
                .map(|mob| minimap::Marker {
                    kind: minimap::MarkerKind::Mob,
                    x: mob.body.x as f32,
                    y: mob.body.y as f32,
                    facing_left: !mob.faces_right,
                    name: None,
                    npc_object_id: None,
                    sprite: None,
                }),
        );
        markers.extend(scene.remote_players.values().map(|player| minimap::Marker {
            kind: minimap::MarkerKind::OtherPlayer,
            x: player.x as f32,
            y: player.y as f32,
            facing_left: player.facing_left,
            name: None,
            npc_object_id: None,
            sprite: None,
        }));

        let map_id = scene.map_id;
        let map_name = map_string_name(&self.string_archive, map_id)
            .unwrap_or_else(|| format!("Map {map_id}"));
        let street_name = map_string_street_name(&self.string_archive, map_id)
            .unwrap_or_else(|| map_name.clone());
        let panel = match minimap::render(
            data,
            &self.ui_archive,
            ui_assets,
            LogicalSize::LEGACY_1024X768,
            &map_name,
            &street_name,
            presentation,
            Some(minimap::WorldViewport {
                left: -scene.camera_offset.0,
                top: -scene.camera_offset.1,
                width: self.logical_width(),
                height: GAMEPLAY_VIEW_HEIGHT,
            }),
            &markers,
            &self.minimap_search,
            Instant::now(),
            &self.font,
        ) {
            Ok(panel) => panel,
            Err(error) => {
                eprintln!("OpenStoryRS: could not render minimap for map {map_id}: {error}");
                self.clear_minimap_texture();
                return;
            }
        };
        let Some(renderer) = self.renderer.as_ref() else {
            return;
        };
        let same_size = self.minimap_bounds.is_some_and(|bounds| {
            bounds.width == panel.width as f32 && bounds.height == panel.height as f32
        });
        let result = if same_size {
            self.minimap_texture.as_ref().map_or_else(
                || {
                    renderer
                        .upload_bgra(panel.width, panel.height, &panel.pixels)
                        .map(Some)
                },
                |texture| renderer.update_bgra(texture, &panel.pixels).map(|()| None),
            )
        } else {
            renderer
                .upload_bgra(panel.width, panel.height, &panel.pixels)
                .map(Some)
        };
        match result {
            Ok(texture) => {
                if let Some(texture) = texture {
                    self.minimap_texture = Some(texture);
                }
                self.minimap_bounds = Some(minimap::HitRect {
                    x: panel.x,
                    y: panel.y,
                    width: panel.width as f32,
                    height: panel.height as f32,
                });
                self.minimap_hit_regions = panel.hit_regions;
                self.minimap_search.layout = panel.search;
                self.minimap_npc_hit_regions = panel.npc_hit_regions;
            }
            Err(error) => {
                eprintln!("OpenStoryRS: could not upload minimap: {error}");
                self.clear_minimap_texture();
                return;
            }
        }
        self.update_minimap_hover(self.cursor);
    }

    fn clear_minimap_texture(&mut self) {
        self.minimap_texture = None;
        self.minimap_bounds = None;
        self.minimap_hit_regions.clear();
        self.minimap_npc_hit_regions.clear();
        self.minimap_search.layout = None;
        self.minimap_search.blur();
        self.update_minimap_hover(None);
    }

    pub(super) fn update_minimap_hover(&mut self, cursor: Option<Point>) -> bool {
        let target = cursor.and_then(|cursor| {
            if self.minimap_search.layout.as_ref().is_some_and(|layout| {
                layout.input.contains(cursor.x, cursor.y)
                    || layout
                        .list
                        .is_some_and(|list| list.contains(cursor.x, cursor.y))
            }) {
                return None;
            }
            self.minimap_npc_hit_regions
                .iter()
                .rev()
                .find(|region| region.bounds.contains(cursor.x, cursor.y))
                .map(|region| (region.name.clone(), region.bounds))
        });
        let target_changed = self.minimap_hovered_npc != target;
        if target_changed || (target.is_some() && self.minimap_npc_tooltip_texture.is_none()) {
            self.minimap_hovered_npc = target.clone();
            self.minimap_npc_tooltip_texture = None;
            self.minimap_npc_tooltip_size = None;
            if let Some((name, _)) = target.as_ref() {
                match minimap::render_npc_tooltip(name, &self.font) {
                    Ok(tooltip) => {
                        self.minimap_npc_tooltip_size = Some((tooltip.width, tooltip.height));
                        if let Some(renderer) = self.renderer.as_ref() {
                            match renderer.upload_bgra(
                                tooltip.width,
                                tooltip.height,
                                &tooltip.pixels,
                            ) {
                                Ok(texture) => self.minimap_npc_tooltip_texture = Some(texture),
                                Err(error) => eprintln!(
                                    "OpenStoryRS: could not upload minimap NPC tooltip: {error}"
                                ),
                            }
                        }
                    }
                    Err(error) => {
                        eprintln!("OpenStoryRS: could not render minimap NPC tooltip: {error}")
                    }
                }
            }
        }
        let tooltip_bounds = target.as_ref().zip(self.minimap_npc_tooltip_size).map(
            |((_, target_bounds), (width, height))| {
                let (x, y) = minimap::npc_tooltip_position(
                    *target_bounds,
                    width,
                    height,
                    LogicalSize::LEGACY_1024X768,
                );
                minimap::HitRect {
                    x,
                    y,
                    width: width as f32,
                    height: height as f32,
                }
            },
        );
        let position_changed = self.minimap_npc_tooltip_bounds != tooltip_bounds;
        self.minimap_npc_tooltip_bounds = tooltip_bounds;
        target_changed || position_changed
    }

    pub(super) fn toggle_minimap(&mut self) {
        if let Some(scene) = self.map_scene.as_mut()
            && scene
                .minimap
                .as_ref()
                .is_some_and(|data| !data.hidden && data.has_map())
        {
            scene.minimap_presentation = match scene.minimap_presentation {
                minimap::Presentation::Collapsed => minimap::Presentation::Normal,
                minimap::Presentation::Normal => minimap::Presentation::Expanded,
                minimap::Presentation::Expanded => minimap::Presentation::Collapsed,
            };
            let presentation = scene.minimap_presentation;
            self.remember_minimap_presentation(presentation);
            self.refresh_minimap_texture();
            if let Some(window) = self.window.as_ref() {
                window.request_redraw();
            }
        }
    }

    pub(super) fn adjust_minimap_presentation(&mut self, expand: bool) {
        if let Some(scene) = self.map_scene.as_mut()
            && scene
                .minimap
                .as_ref()
                .is_some_and(|data| !data.hidden && data.has_map())
        {
            scene.minimap_presentation = match (scene.minimap_presentation, expand) {
                (minimap::Presentation::Collapsed, true) => minimap::Presentation::Normal,
                (minimap::Presentation::Normal, true) => minimap::Presentation::Expanded,
                (minimap::Presentation::Expanded, false) => minimap::Presentation::Normal,
                (minimap::Presentation::Normal, false) => minimap::Presentation::Collapsed,
                (presentation, _) => presentation,
            };
            let presentation = scene.minimap_presentation;
            self.remember_minimap_presentation(presentation);
            self.refresh_minimap_texture();
            if let Some(window) = self.window.as_ref() {
                window.request_redraw();
            }
        }
    }

    fn remember_minimap_presentation(&mut self, presentation: minimap::Presentation) {
        if self.minimap_presentation != presentation {
            self.minimap_presentation = presentation;
            if let Err(error) = settings::save_minimap_presentation(presentation) {
                eprintln!("OpenStoryRS: could not save minimap size: {error}");
            }
        }
    }

    pub(super) fn click_minimap(&mut self, cursor: Point) -> bool {
        let Some(bounds) = self.minimap_bounds else {
            return false;
        };
        if !bounds.contains(cursor.x, cursor.y) {
            return false;
        }
        if let Some(layout) = self.minimap_search.layout.as_ref() {
            let contains = |bounds: minimap::HitRect| bounds.contains(cursor.x, cursor.y);
            if contains(layout.input) {
                if layout.clear.is_some_and(contains) {
                    self.minimap_search.clear();
                } else {
                    self.minimap_search
                        .click_caret(&self.font, cursor.x, layout.input);
                }
                self.minimap_search.focused = true;
                self.gameplay_input = GameplayInput::default();
                if std::mem::take(&mut self.chat_input_focused) {
                    self.refresh_chat_texture();
                }
                if std::mem::take(&mut self.world_map.search_focused) {
                    self.world_map_key_text_for_ime_dedup = None;
                    self.refresh_world_map_texture();
                }
                self.messenger_chat_focused = false;
                self.refresh_minimap_texture();
                return true;
            }
            if let Some(&(_, object_id)) =
                layout.results.iter().find(|(bounds, _)| contains(*bounds))
            {
                self.select_minimap_npc(object_id);
                self.refresh_minimap_texture();
                return true;
            }
            if layout.list.is_some_and(contains) {
                return true;
            }
        }
        self.blur_minimap_search();
        let action = self
            .minimap_hit_regions
            .iter()
            .rev()
            .find(|hit| hit.bounds.contains(cursor.x, cursor.y))
            .map(|hit| hit.action);
        match action {
            Some(minimap::HitAction::Expand) => self.adjust_minimap_presentation(true),
            Some(minimap::HitAction::Collapse) => self.adjust_minimap_presentation(false),
            Some(minimap::HitAction::OpenWorldMap) => {
                self.open_world_map();
                self.raise_dialog_window(DialogWindow::WorldMap);
            }
            None => {}
        }
        true
    }

    pub(super) fn select_minimap_npc(&mut self, object_id: i32) {
        if let Some(scene) = self.map_scene.as_ref()
            && let Some(npc) = scene.npcs.get(&object_id)
        {
            self.minimap_search.select(
                scene.map_id,
                object_id,
                npc.x as f32,
                npc.y as f32,
                Instant::now(),
            );
        }
    }

    pub(super) fn blur_minimap_search(&mut self) {
        if self.minimap_search.blur() {
            self.redraw_minimap_search();
        }
    }

    pub(super) fn minimap_search_has_focus(&self) -> bool {
        self.minimap_search.focused
            && self.map_loading_started_at.is_none()
            && self.cash_shop.is_none()
            && !self.show_key_config
            && !self.server_ui_disabled
            && self.server_notice_popup.is_none()
            && !self.quit_confirmation
            && !self.death_notice
    }

    pub(super) fn redraw_minimap_search(&mut self) {
        self.refresh_minimap_texture();
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
    }

    pub(super) fn open_messenger(&mut self) {
        self.messenger
            .get_or_insert_with(messenger::State::default)
            .open();
        self.messenger_chat_focused = false;
        self.refresh_messenger_texture();
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
    }
}

#[cfg(test)]
mod resource_maximum_tests {
    use super::{
        CharacterBuffs, adjusted_resource_maximum, character_buff_key, prepare_charge_buff_update,
    };
    use openstory_protocol::{BuffMaskGroup, BuffStatKey, CharacterBuffEntry};
    use std::time::Instant;

    #[test]
    fn charge_update_replaces_all_old_source_stats_before_applying_new_ones() {
        let now = Instant::now();
        let mut buffs = CharacterBuffs::default();
        let stat = BuffStatKey {
            group: BuffMaskGroup::Second,
            flag: 1,
        };
        let other = BuffStatKey {
            group: BuffMaskGroup::First,
            flag: 2,
        };
        let charge = BuffStatKey {
            group: BuffMaskGroup::Second,
            flag: openstory_core::combat::BUFFSTAT_WK_CHARGE,
        };
        let key = |key: BuffStatKey| character_buff_key(key.group, key.flag);
        buffs.apply(key(stat), 3, 1_211_003, 60_000, now);
        buffs.apply(key(charge), 1, 1_211_003, 60_000, now);
        buffs.apply(key(other), 5, 123, 60_000, now);
        let entries = [stat, charge].map(|key| CharacterBuffEntry {
            key,
            value: 7,
            skill_id: 1_211_005,
            duration_ms: 60_000,
        });
        prepare_charge_buff_update(&mut buffs, &entries);
        for entry in entries {
            buffs.apply(
                key(entry.key),
                entry.value,
                entry.skill_id,
                entry.duration_ms,
                now,
            );
        }
        assert_eq!(buffs.value(&key(stat), now), 7);
        assert_eq!(
            buffs.get_active(&key(charge), now).unwrap().skill_id,
            1_211_005
        );
        buffs.cancel_skill(1_211_005);
        assert!(!buffs.contains_key(&key(stat)));
        assert!(!buffs.contains_key(&key(charge)));
        assert_eq!(buffs.value(&key(other), now), 5);
    }

    #[test]
    fn charge_update_without_charge_flag_still_replaces_previous_charge() {
        let now = Instant::now();
        let stat = BuffStatKey {
            group: BuffMaskGroup::Second,
            flag: 1,
        };
        let key = character_buff_key(stat.group, stat.flag);
        let mut buffs = CharacterBuffs::default();
        buffs.apply(key, 3, 1_211_003, 60_000, now);
        let entry = CharacterBuffEntry {
            key: stat,
            value: 7,
            skill_id: 1_211_005,
            duration_ms: 60_000,
        };
        prepare_charge_buff_update(&mut buffs, &[entry]);
        buffs.apply(key, entry.value, entry.skill_id, entry.duration_ms, now);
        buffs.cancel_skill(entry.skill_id);
        assert!(buffs.is_empty());
    }

    #[test]
    fn hyper_body_hp_bonus_respects_the_cap() {
        assert_eq!(adjusted_resource_maximum(10_000, 60, 30_000), 16_000);
        assert_eq!(adjusted_resource_maximum(20_000, 60, 30_000), 30_000);
        assert_eq!(adjusted_resource_maximum(30_000, 60, 30_000), 30_000);
        assert_eq!(adjusted_resource_maximum(31_000, 60, 30_000), 31_000);
        assert_eq!(adjusted_resource_maximum(20_000, 0, 30_000), 20_000);
    }

    #[test]
    fn mp_bonus_keeps_its_existing_limit() {
        assert_eq!(adjusted_resource_maximum(20_000, 60, u16::MAX), 32_000);
        assert_eq!(
            adjusted_resource_maximum(u16::MAX, i16::MAX, u16::MAX),
            u16::MAX
        );
    }
}
