use super::*;

impl ClientApp {
    pub(super) fn logical_size(&self) -> LogicalSize {
        self.active_display_settings.logical_size()
    }

    pub(super) fn logical_width(&self) -> f32 {
        self.logical_size().width
    }

    pub(super) fn viewport_center_offset_x(&self) -> f32 {
        (self.logical_width() - 1024.0) * 0.5
    }

    pub(super) fn right_dock_offset_x(&self) -> f32 {
        self.logical_width() - 1024.0
    }

    pub(super) fn login_scene_offset_x(&self) -> f32 {
        if self.map_scene.is_none() && self.current_field.is_none() {
            self.viewport_center_offset_x()
        } else {
            0.0
        }
    }

    pub(super) fn login_scene_rect(&self, mut rect: SpriteRect) -> SpriteRect {
        rect.x += self.login_scene_offset_x();
        rect
    }

    pub(super) fn chat_panel_left(&self) -> f32 {
        CHAT_X + self.viewport_center_offset_x()
    }

    pub(super) fn quest_helper_panel_left(&self) -> f32 {
        (self.logical_width() - QUEST_HELPER_PANEL_WIDTH as f32 - 16.0).max(0.0)
    }

    pub(super) fn effective_music_volume(&self) -> u8 {
        if self.window_focused {
            self.settings.effective_music_volume()
        } else {
            0
        }
    }

    pub(super) fn new(
        mut scene: LoginSceneAssets,
        login_backdrops: LoginBackdropCache,
        font: fontdue::Font,
        connect_to: Option<String>,
        map_archive: NxArchive,
        legacy_ui_archive: NxArchive,
        ui_archive: NxArchive,
        character_archive: NxArchive,
        npc_archive: NxArchive,
        mob_archive: NxArchive,
        effect_archive: NxArchive,
        item_archive: NxArchive,
        quest_archive: NxArchive,
        skill_archive: NxArchive,
        string_archive: NxArchive,
        reactor_archive: NxArchive,
        etc_archive: NxArchive,
        sound_archive: NxArchive,
    ) -> Self {
        let display_settings = DisplaySettings::load();
        if scene.map_scene.is_none() {
            offset_login_scene(
                &mut scene,
                (display_settings.logical_size().width - 1024.0) * 0.5,
            );
        }
        let LoginSceneAssets {
            sprites,
            actions,
            animated_art,
            login_buttons,
            save_id_indicator_draws,
            ..
        } = scene;
        let (login_animations, login_animation_draw_indices, active_login_animation_draw_indices) =
            prepare_map_art_animations(animated_art);
        let (login_buttons, login_button_draw_indices, active_login_button_draw_indices) =
            prepare_login_buttons(login_buttons);
        let cash_products = load_cash_products(
            &etc_archive,
            &string_archive,
            &character_archive,
            &item_archive,
        );
        let login_preferences = LoginPreferences::load();
        let account_text = std::env::var("OPENSTORY_ACCOUNT").unwrap_or_else(|_| {
            if login_preferences.save_account_id {
                login_preferences.account_id.clone()
            } else {
                String::new()
            }
        });
        let password_text = std::env::var("OPENSTORY_PASSWORD").unwrap_or_default();
        let focused_field = if account_text.is_empty() {
            LoginField::Account
        } else {
            LoginField::Password
        };
        let settings = AudioSettings::load();
        let input_settings = InputSettings::load();
        let gameplay_settings = GameplaySettings::load();
        let social_settings = SocialSettings::load();
        let pet_item_filter = ui_pet_item_filter::State::load();
        let saved_quickslot_keys = load_quickslot_keys();
        let quickslot_keys_customized = saved_quickslot_keys.is_some();
        let mut dialog_window_offsets = DialogWindow::PERSISTED
            .iter()
            .filter_map(|window| {
                let name = format!("{window:?}");
                settings::load_dialog_window_offset(&name).map(|offset| (*window, offset))
            })
            .collect::<HashMap<_, _>>();
        if !dialog_window_offsets.contains_key(&DialogWindow::SkillBook)
            && let Some((x, y)) = settings::load_skill_book_position()
        {
            let position = ui_foundation::UiRect::new(
                x,
                y,
                SKILL_BOOK_PANEL_WIDTH as f32,
                SKILL_BOOK_PANEL_HEIGHT as f32,
            )
            .clamped_to_canvas_size(
                display_settings.logical_size().width,
                display_settings.logical_size().height,
            );
            dialog_window_offsets.insert(
                DialogWindow::SkillBook,
                (
                    position.x - SKILL_BOOK_PANEL_X,
                    position.y - SKILL_BOOK_PANEL_Y,
                ),
            );
        }
        let mut audio = audio::AudioEngine::new();
        audio.set_music_volume(settings.effective_music_volume());
        audio.set_sound_volume(settings.effective_effects_volume());
        apply_mouse_speed(input_settings.mouse_speed);
        audio.play_music(&sound_archive, "BgmUI.img/Title");
        let quest_start_npc_index = build_quest_start_npc_index(&quest_archive);
        let chat_balloon_skin = match load_chat_balloon_skin(&ui_archive) {
            Ok(skin) => Some(skin),
            Err(error) => {
                eprintln!("OpenStoryRS: chat balloons unavailable: {error}");
                None
            }
        };
        Self {
            window: None,
            window_placement: WindowPlacement::load(),
            window_placement_changed: None,
            renderer: None,
            next_frame: Instant::now(),
            pending_sprites: Some(sprites),
            sprite_draws: Vec::new(),
            sprite_textures: Vec::new(),
            solid_textures: Vec::new(),
            texture_indices: HashMap::new(),
            login_animations,
            login_backdrops,
            login_animation_draw_indices,
            active_login_animation_draw_indices,
            login_buttons,
            login_button_draw_indices,
            active_login_button_draw_indices,
            hovered_login_button: None,
            pressed_login_button: None,
            remote_art_cache: MapArtCache::default(),
            projectile_frames_cache: HashMap::new(),
            item_use_effect_cache: HashMap::new(),
            item_aura_frames_cache: HashMap::new(),
            summon_frames_cache: HashMap::new(),
            dragon_frames_cache: HashMap::new(),
            pet_frames_cache: HashMap::new(),
            pet_equipment_frames_cache: HashMap::new(),
            pet_interaction_frames_cache: HashMap::new(),
            skill_projectile_cache: HashMap::new(),
            skill_effect_cache: HashMap::new(),
            skill_point_effect_cache: HashMap::new(),
            mob_skill_visual_cache: HashMap::new(),
            mob_disease_effect_cache: HashMap::new(),
            character_effect_cache: HashMap::new(),
            field_effect_cache: HashMap::new(),
            weather_overlay: weather::WeatherOverlay::default(),
            weather_texture: None,
            scrolling_notice: None,
            server_notice_popup: None,
            pending_world_map_teleport: None,
            avatar_megaphone: None,
            monster_carnival: None,
            clock_state: None,
            clock_texture: None,
            clock_position: None,
            skill_hit_effect_cache: HashMap::new(),
            face_expression_cache: HashMap::new(),
            last_face_expression_at: None,
            teleport_effect_frames: None,
            login_actions: actions,
            last_login_double_click: None,
            cursor: None,
            cursor_physical: None,
            dialog_window_offsets,
            raised_dialog_windows: Vec::new(),
            dialog_window_drag: None,
            field_textures: Vec::with_capacity(2),
            account_text,
            password_text,
            focused_field,
            login_caret_visible: true,
            next_login_caret_toggle: Instant::now() + LOGIN_CARET_BLINK_INTERVAL,
            focused_login_button: None,
            character_action_focus: None,
            suppress_login_ime_space: false,
            login_key_text_for_ime_dedup: None,
            character_creation_key_text_for_ime_dedup: None,
            save_account_id: login_preferences.save_account_id,
            save_id_indicator_draws,
            pic_entry: None,
            pic_dialog_texture: None,
            character_delete_confirmation: None,
            character_delete_confirmation_draws: std::array::from_fn(|_| Vec::new()),
            character_delete_confirmation_buttons: [[None; 2]; 2],
            settings_texture: None,
            status_texture: None,
            status_detail_texture: None,
            status_auto_assign_texture: None,
            key_config_texture: None,
            skill_macro_texture: None,
            skill_macro_drag_texture: None,
            inventory_texture: None,
            inventory_drag_texture: None,
            equipment_inventory_texture: None,
            pet_item_filter_texture: None,
            inventory_tooltip_texture: None,
            inventory_comparison_tooltip_texture: None,
            npc_shop_texture: None,
            npc_shop: None,
            storage_texture: None,
            hired_merchant_texture: None,
            trade_texture: None,
            character_info_texture: None,
            inventory_drop_prompt_texture: None,
            death_notice_texture: None,
            cash_shop_texture: None,
            cash_shop_hit_regions: Vec::new(),
            cash_shop_hovered_item: None,
            owl_texture: None,
            skill_book_texture: None,
            skill_tooltip_texture: None,
            skill_tooltip_key: None,
            skill_tooltip_remaining: None,
            skill_tooltip_height: 0,
            quickslot_tooltip_skill_id: None,
            quest_log_texture: None,
            quest_helper_texture: None,
            quest_helper_texture_size: None,
            quest_helper_dismissed: false,
            monster_book: monster_book::State::default(),
            monster_book_animation_texture: None,
            world_map: world_map::State::default(),
            world_map_key_text_for_ime_dedup: None,
            channel_switch_open: false,
            channel_switch_texture: None,
            channel_switch_actions: Vec::new(),
            channel_switch_selected: 0,
            channel_switch_last_click: None,
            messenger: None,
            messenger_texture: None,
            messenger_actions: Vec::new(),
            messenger_bounds: None,
            messenger_chat_focused: false,
            messenger_drag_offset: None,
            minimap_ui_assets: None,
            minimap_texture: None,
            minimap_bounds: None,
            minimap_hit_regions: Vec::new(),
            minimap_search: minimap::NpcSearch::default(),
            minimap_npc_hit_regions: Vec::new(),
            minimap_hovered_npc: None,
            minimap_npc_tooltip_texture: None,
            minimap_npc_tooltip_size: None,
            minimap_npc_tooltip_bounds: None,
            next_minimap_refresh: Instant::now(),
            party_search: None,
            party_search_texture: None,
            party_search_actions: Vec::new(),
            chat_texture: None,
            item_megaphone_texture: None,
            whisper_texture: None,
            party_texture: None,
            buddy_texture: None,
            guild_texture: None,
            family_texture: None,
            family_tree_texture: None,
            alliance_texture: None,
            guild_bbs_texture: None,
            status_messages: VecDeque::new(),
            chat_lines: VecDeque::from([ChatLine {
                text: "[Welcome] Welcome to MapleStory!".to_owned(),
                color: [255, 255, 0],
            }]),
            chat_input: String::new(),
            chat_history: Default::default(),
            chat_modifiers: Default::default(),
            chat_key_text_for_ime_dedup: None,
            chat_scroll: 0,
            chat_open: true,
            chat_input_focused: false,
            chat_target: ChatTarget::Public,
            cash_item_compose: None,
            owl_search: None,
            pending_merchant_permit: None,
            pending_trade_invite: None,
            trade_request_pending: false,
            whisper_conversations: Vec::with_capacity(8),
            active_whisper: None,
            whisper_input_focused: false,
            whisper_target_focused: false,
            party_state: None,
            pending_party_invite: None,
            last_party_invite_target: String::new(),
            show_party_panel: false,
            guild_info: None,
            show_guild_panel: false,
            family_ui: FamilyUiState::default(),
            show_family_panel: false,
            show_family_tree: false,
            pending_family_join: None,
            pending_family_summon: None,
            guild_panel_mode: GuildPanelMode::Overview,
            guild_scroll: 0,
            pending_guild_invite: None,
            pending_guild_creation_invite: None,
            alliance_info: None,
            alliance_scroll: 0,
            show_alliance_panel: false,
            pending_alliance_invite: None,
            guild_bbs: None,
            buddy_entries: Vec::new(),
            buddy_capacity: 20,
            buddy_filter: None,
            pending_buddy_invite: None,
            show_buddy_panel: false,
            buddy_scroll: 0,
            chat_balloon_skin,
            pet_chat_balloon_skins: HashMap::new(),
            local_speech_texture: None,
            remote_speech_textures: HashMap::new(),
            local_chalkboard_texture: None,
            remote_chalkboard_textures: HashMap::new(),
            pet_speech_textures: HashMap::new(),
            inventory_icon_cache: HashMap::new(),
            anti_slip_shoe_cache: HashMap::new(),
            show_inventory: false,
            show_equipment_inventory: false,
            equipment_tab: EquipmentTab::Equip,
            pet_item_filter,
            show_settings: false,
            show_status: false,
            show_status_detail: false,
            show_key_config: false,
            key_config_capture: None,
            key_config_draft: None,
            key_config_quickslot_draft: None,
            quickslot_key_capture: None,
            key_config_scroll_row: 0,
            key_config_actions: Vec::new(),
            key_config_actions_dirty: true,
            server_keymap: None,
            quickslot_keys: saved_quickslot_keys.unwrap_or(DEFAULT_QUICKSLOT_KEYS),
            quickslot_hover_slot: None,
            quickslot_pointer_binding: None,
            quickslot_keys_customized,
            show_quickslots: true,
            quickslot_texture: None,
            quickslot_rendered_counts: None,
            quickslot_icon_cache: HashMap::new(),
            show_game_menu: false,
            game_menu_texture: None,
            combo_count: 0,
            combo_displayed: 0,
            combo_fade_remaining: Duration::ZERO,
            combo_texture: None,
            skill_macro_opened_at: None,
            skill_macros: vec![
                openstory_protocol::SkillMacro::default();
                openstory_protocol::SKILL_MACRO_COUNT
            ],
            skill_book_drag: None,
            skill_book_last_click: None,
            pending_macro_skills: VecDeque::new(),
            next_macro_skill_at: Instant::now(),
            status_auto_confirmation: false,
            status_waiting_for_stats: false,
            pending_experience_gain: None,
            pending_experience_update: None,
            settings_dragging: None,
            settings_selected_slider: OptionControl::Music,
            settings,
            settings_original: settings,
            display_settings,
            display_settings_original: display_settings,
            active_display_settings: display_settings,
            input_settings,
            input_settings_original: input_settings,
            gameplay_settings,
            gameplay_settings_original: gameplay_settings,
            social_settings,
            social_settings_original: social_settings,
            settings_notice: None,
            show_skill_book: false,
            show_quest_log: false,
            skill_book_tab: 0,
            skill_book_scroll_row: 0,
            skills: HashMap::new(),
            skill_book_entries: Vec::new(),
            active_buffs: CharacterBuffs::default(),
            auto_buff_skills: HashSet::new(),
            auto_buff_skill_entries: HashMap::new(),
            auto_buff_retry_at: HashMap::new(),
            pending_skill_hit_sounds: Vec::new(),
            pending_mob_hit_sounds: Vec::new(),
            skill_cooldowns: HashMap::new(),
            quickslot_cooldown_refreshed_at: None,
            forced_equipment_stats: ForcedEquipmentStats::default(),
            inventory_tab: openstory_protocol::InventoryType::Equip,
            marked_inventory_items: HashSet::new(),
            inventory_scroll_row: 0,
            inventory_hover_slot: None,
            equipment_hover: None,
            last_inventory_item_click: None,
            inventory_drag_source: None,
            inventory_pending_move: None,
            inventory_ui_refresh_pending: false,
            inventory_drag_refresh_pending: false,
            equipped_look_refresh_pending: false,
            pending_scroll_slot: None,
            inventory_drop_prompt: None,
            death_notice: false,
            death_respawn_pending: false,
            font,
            server_address: connect_to
                .clone()
                .unwrap_or_else(|| "127.0.0.1:8484".to_owned()),
            session: connect_to.map(session::connect),
            pending_login_packet: None,
            pending_relog_to_character_select: false,
            relog_retry: None,
            login_server_connected: false,
            channel_connected: false,
            server_ui_disabled: false,
            debug_event_loop_logged: false,
            audio,
            window_focused: true,
            map_archive,
            legacy_ui_archive,
            ui_archive,
            character_archive,
            npc_archive,
            mob_archive,
            effect_archive,
            item_archive,
            quest_archive,
            skill_archive,
            string_archive,
            reactor_archive,
            etc_archive,
            sound_archive,
            item_name_cache: HashMap::new(),
            owl_name_index: None,
            damage_glyph_texture: None,
            damage_glyphs: Vec::with_capacity(20),
            maple_tv_assets_loaded: false,
            maple_tv_base_pixels: None,
            maple_tv_idle_texture: None,
            maple_tv_ad_animations: Vec::with_capacity(3),
            maple_tv_ad_index: 0,
            maple_tv_theme_animations: [MapleTvAnimation::empty(), MapleTvAnimation::empty()],
            maple_tv_text_texture: None,
            maple_tv_broadcast: None,
            npc_dialogue: None,
            npc_dialogue_scroll_dragging: None,
            hired_merchant_room: None,
            trade_room: None,
            character_info: None,
            storage: None,
            pending_storage_restores: Vec::new(),
            cash_shop: None,
            cash_products,
            mts_open: false,
            mts_open_snapshot: None,
            mts_balances: None,
            mts_last_event: None,
            bot_inventory_snapshot: None,
            bot_inventory_last_event: None,
            session_energy: None,
            gm_account: false,
            gm_hidden: false,
            map_hud_texture: None,
            buff_list_texture: None,
            buff_list_skill_ids: Vec::new(),
            buff_list_refreshed_at: None,
            status_bar_draw_indices: Vec::new(),
            status_bar_gauges: [None; 3],
            status_bar_number_font: None,
            status_bar_level_font: None,
            status_bar_layout: StatusBarLayout::V83,
            boss_hp_gauge_texture: None,
            boss_hp_gauge_remaining: Duration::ZERO,
            boss_hp_health: None,
            event_list_open: false,
            event_list_texture: None,
            event_list: Vec::new(),
            event_list_received: false,
            event_list_offset: 0,
            event_list_selected: None,
            event_list_peak_durations: HashMap::new(),
            next_event_info_request: Instant::now(),
            next_event_second: Instant::now(),
            wedding_panel_open: false,
            wedding_panel_texture: None,
            wedding_countdown_seconds: 0,
            rps_game: None,
            quit_confirmation: false,
            quit_confirmation_draws: Vec::new(),
            quit_confirmation_buttons: [None; 2],
            quit_requested: false,
            scriptable_npc_ids: HashSet::new(),
            worlds: Vec::new(),
            preferred_world: None,
            selected_world: None,
            selected_channel: 0,
            character_list: None,
            character_page: 0,
            selected_character_index: 0,
            character_selection_status: None,
            character_creation: None,
            accept_tos_pending: false,
            active_character: None,
            taming_mount_stats: None,
            inventory: None,
            extra_pendant_slot: false,
            auto_hp_potion_id: 0,
            auto_mp_potion_id: 0,
            auto_hp_potion_cooldown: Duration::ZERO,
            auto_mp_potion_cooldown: Duration::ZERO,
            teleport_rock_locations: openstory_protocol::TeleportRockLocations::default(),
            quest_log: openstory_protocol::QuestLog::default(),
            quest_order_character_id: None,
            quest_acquisition_order: Vec::new(),
            quest_helper_order: Vec::new(),
            quest_helper_progress: HashMap::new(),
            quest_helper_tracking_initialized: false,
            quest_start_npc_index,
            available_quests: Vec::new(),
            quest_log_tab: QuestLogTab::Active,
            quest_log_detail_open: true,
            quest_log_selected: 0,
            quest_log_scroll: 0,
            quest_detail_scroll: 0,
            quest_detail_scroll_max: 0,
            quest_reward_selected: 0,
            quest_forfeit_confirmation: None,
            current_field: None,
            map_load_receiver: None,
            pending_map_scene_upload: None,
            map_loading_started_at: None,
            map_loading_frame_rendered: false,
            map_loading_texture: None,
            map_initial_npc_loading_until: None,
            initial_npc_spawns: VecDeque::new(),
            map_entry_refresh_pending: false,
            map_entry_refresh_step: 0,
            pending_map_transition_ack: None,
            map_prefetch_receiver: None,
            map_prefetch_cancel: None,
            prefetched_map_scenes: VecDeque::new(),
            prefetched_map_scene_bytes: 0,
            show_login_fields: true,
            map_scene: None,
            minimap_presentation: settings::load_minimap_presentation(),
            last_npc_talk_at: None,
            pending_scripted_quest_end: None,
            last_local_skill_cast: None,
            pending_zombify_heal_feedback_until: None,
            gameplay_input: GameplayInput::default(),
            key_config_pointer_start: None,
            simulation_clock: FixedStepClock::default(),
            client_started_at: Instant::now(),
            last_simulation_update: Instant::now(),
        }
    }

    pub(super) fn advance_idle_regeneration(&mut self, elapsed: Duration, is_dead: bool) {
        const REGEN_INTERVAL: Duration = Duration::from_secs(10);
        let character = self.active_character.as_ref().map(|character| {
            (
                i32::from(character.stats.level),
                i32::from(character.stats.intelligence),
                i32::from(character.stats.hp),
                i32::from(character.stats.max_hp),
                i32::from(character.stats.mp),
                i32::from(character.stats.max_mp),
            )
        });
        let hp_recovery_skill_level = self
            .skills
            .get(&2_000_000)
            .map_or(0, |skill| skill.level.clamp(0, 255));
        let darksight = character_has_buff(
            &self.active_buffs,
            openstory_protocol::BuffMaskGroup::Second,
            STATUS_DARKSIGHT,
        );
        let packet = {
            let Some(scene) = self.map_scene.as_mut() else {
                return;
            };
            scene.regen_hit_lockout_remaining =
                scene.regen_hit_lockout_remaining.saturating_sub(elapsed);
            if is_dead
                || scene.attack_stance.is_some()
                || !scene.local_invincibility_remaining.is_zero()
                || darksight
                || !scene.regen_hit_lockout_remaining.is_zero()
            {
                scene.idle_regen_elapsed = Duration::ZERO;
                return;
            }
            scene.idle_regen_elapsed = scene.idle_regen_elapsed.saturating_add(elapsed);
            if scene.idle_regen_elapsed < REGEN_INTERVAL {
                return;
            }
            scene.idle_regen_elapsed = Duration::ZERO;
            let Some((level, intelligence, hp, max_hp, mp, max_mp)) = character else {
                return;
            };
            let chair_multiplier = if scene.local_chair.is_some() { 3 } else { 1 };
            let missing_hp = (max_hp - hp).max(0);
            let missing_mp = (max_mp - mp).max(0);
            let heal_hp = ((level / 5 + 2).max(1) * chair_multiplier)
                .min(missing_hp)
                .min(100);
            let heal_mp =
                ((level / 5 + intelligence / 20 + 3 + level * hp_recovery_skill_level / 10).max(1)
                    * chair_multiplier)
                    .min(missing_mp)
                    .min(999);
            if heal_hp == 0 && heal_mp == 0 {
                return;
            }
            Some(openstory_protocol::heal_over_time_packet(
                heal_hp as i16,
                heal_mp as i16,
            ))
        };
        if let Some(packet) = packet
            && self.channel_connected
            && let Some(session) = self.session.as_ref()
            && let Err(error) = session.send_packet(packet)
        {
            eprintln!("OpenStory: could not send passive HP/MP recovery: {error}");
            self.channel_connected = false;
        }
    }

    pub(super) fn advance_auto_potions(&mut self, elapsed: Duration, is_dead: bool) {
        // The legacy client waits 120 simulation ticks (8 ms each) between uses.
        const AUTO_POTION_COOLDOWN: Duration = Duration::from_millis(960);
        self.auto_hp_potion_cooldown = self.auto_hp_potion_cooldown.saturating_sub(elapsed);
        self.auto_mp_potion_cooldown = self.auto_mp_potion_cooldown.saturating_sub(elapsed);

        if is_dead
            || self.active_buff_value(openstory_protocol::BuffMaskGroup::Second, STATUS_SEDUCE) != 0
            || !self.channel_connected
            || self.session.is_none()
            || self.map_scene.is_none()
        {
            return;
        }
        let Some((character_id, hp, max_hp, mp, max_mp)) =
            self.active_character.as_ref().map(|character| {
                (
                    character.id,
                    character.stats.hp,
                    character.stats.max_hp,
                    character.stats.mp,
                    character.stats.max_mp,
                )
            })
        else {
            return;
        };
        let (max_hp, max_mp) = self.effective_resource_maxima(max_hp, max_mp);
        let has_pet = self.map_scene.as_ref().is_some_and(|scene| {
            scene
                .pets
                .keys()
                .any(|(owner_id, _)| *owner_id == character_id)
        });
        if !has_pet {
            return;
        }

        let find_use_slot = |item_id| {
            self.inventory
                .as_ref()?
                .items
                .iter()
                .find(|item| {
                    item.inventory_type == openstory_protocol::InventoryType::Use
                        && item.item_id == item_id
                        && item.count > 0
                })
                .and_then(|item| i16::try_from(item.slot).ok())
        };
        let hp_slot = (self.auto_hp_potion_id > 0
            && auto_potion_needed(hp, max_hp, self.gameplay_settings.hp_warning)
            && self.auto_hp_potion_cooldown.is_zero())
        .then(|| find_use_slot(self.auto_hp_potion_id))
        .flatten();
        let mp_slot = (self.auto_mp_potion_id > 0
            && auto_potion_needed(mp, max_mp, self.gameplay_settings.mp_warning)
            && self.auto_mp_potion_cooldown.is_zero())
        .then(|| find_use_slot(self.auto_mp_potion_id))
        .flatten();
        if hp_slot.is_none() && mp_slot.is_none() {
            return;
        }

        let client_tick = self.client_started_at.elapsed().as_millis() as i32;
        let mut packets = Vec::with_capacity(2);
        if let Some(slot) = hp_slot {
            self.audio
                .play_item_sound(&self.sound_archive, self.auto_hp_potion_id);
            packets.push(openstory_protocol::use_item_packet(
                slot,
                self.auto_hp_potion_id,
                client_tick,
            ));
            self.auto_hp_potion_cooldown = AUTO_POTION_COOLDOWN;
        }
        if let Some(slot) = mp_slot {
            if hp_slot.is_none() || self.auto_hp_potion_id != self.auto_mp_potion_id {
                self.audio
                    .play_item_sound(&self.sound_archive, self.auto_mp_potion_id);
                packets.push(openstory_protocol::use_item_packet(
                    slot,
                    self.auto_mp_potion_id,
                    client_tick,
                ));
            }
            self.auto_mp_potion_cooldown = AUTO_POTION_COOLDOWN;
        }
        for packet in packets {
            let Some(session) = self.session.as_ref() else {
                break;
            };
            if let Err(error) = session.send_packet(packet) {
                eprintln!("OpenStoryRS: could not send automatic potion request: {error}");
                self.channel_connected = false;
                break;
            }
        }
    }

    pub(super) fn advance_login_animations(&mut self, elapsed: Duration) {
        if elapsed.is_zero() || self.login_animations.is_empty() {
            return;
        }
        for animation in &mut self.login_animations {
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
                for frame in &animation.frames {
                    for draw_index in frame.sprites.clone() {
                        self.active_login_animation_draw_indices.remove(&draw_index);
                    }
                }
                if let Some(frame) = animation.frames.get(animation.frame_index) {
                    self.active_login_animation_draw_indices
                        .extend(frame.sprites.clone());
                }
            }
        }
    }

    pub(super) fn update_map_simulation(&mut self, elapsed: Duration) {
        let frame = self.simulation_clock.advance(elapsed);
        self.advance_clock(elapsed);
        if frame.updates > 0 && !self.boss_hp_gauge_remaining.is_zero() {
            self.boss_hp_gauge_remaining = self
                .boss_hp_gauge_remaining
                .saturating_sub(Duration::from_millis(8 * u64::from(frame.updates)));
            if self.boss_hp_gauge_remaining.is_zero() {
                self.boss_hp_gauge_texture = None;
            }
        }
        if frame.updates > 0 {
            self.advance_combo_counter(Duration::from_millis(8 * u64::from(frame.updates)));
        }
        if frame.updates > 0 {
            let texture_width = self.weather_texture.as_ref().map_or(0, GpuTexture::width);
            self.weather_overlay.advance(frame.updates, texture_width);
            self.advance_scrolling_notice(frame.updates);
        }
        if let Some(shop) = self.cash_shop.as_mut() {
            self.gameplay_input = GameplayInput::default();
            let character = self.active_character.as_ref();
            let mut climb_speed = 1.0;
            if shop.preview_on_ladder
                && shop.preview_up_held != shop.preview_down_held
                && frame.updates > 0
                && let Some(character) = character
            {
                climb_speed = player_movement_forces(
                    character,
                    &self.character_archive,
                    &self.active_buffs,
                    &self.forced_equipment_stats,
                    false,
                )
                .2;
            }
            if cash_shop_ui::advance_preview_animation(
                shop,
                character.map(|character| &character.look),
                &self.item_archive,
                &self.character_archive,
                elapsed,
                frame.updates,
                climb_speed,
            ) {
                self.refresh_cash_shop_texture();
            }
            return;
        }
        if frame.updates == 0 {
            return;
        }
        self.repeat_held_attacks();
        let is_stunned =
            self.active_buff_value(openstory_protocol::BuffMaskGroup::Second, STATUS_STUN) != 0;
        let is_confused =
            self.active_buff_value(openstory_protocol::BuffMaskGroup::Second, STATUS_CONFUSE) != 0;
        let seduced = openstory_core::boss::seduced_input(
            self.active_buff_value(openstory_protocol::BuffMaskGroup::Second, STATUS_SEDUCE),
        );
        let is_weakened =
            self.active_buff_value(openstory_protocol::BuffMaskGroup::Second, STATUS_WEAKEN) != 0;
        let is_slowed =
            self.active_buff_value(openstory_protocol::BuffMaskGroup::Second, STATUS_SLOW) != 0;
        if is_stunned || is_weakened {
            self.gameplay_input.jump_buffer = 0;
        }
        let is_dead = self.death_notice
            || self
                .active_character
                .as_ref()
                .is_some_and(|character| character.stats.hp == 0);
        self.advance_idle_regeneration(
            Duration::from_millis(8 * u64::from(frame.updates)),
            is_dead,
        );
        self.advance_auto_potions(Duration::from_millis(8 * u64::from(frame.updates)), is_dead);
        let (walk_force, jump_force, climb_force) =
            self.active_character
                .as_ref()
                .map_or((0.16, 4.5, 1.0), |character| {
                    player_movement_forces(
                        character,
                        &self.character_archive,
                        &self.active_buffs,
                        &self.forced_equipment_stats,
                        is_slowed,
                    )
                });
        let anti_slip = equipped_shoes_prevent_slipping(
            self.inventory.as_ref(),
            &self.character_archive,
            &mut self.anti_slip_shoe_cache,
        );
        let Some(scene) = self.map_scene.as_mut() else {
            self.gameplay_input.jump_buffer = 0;
            return;
        };
        scene.player.traction = effective_ground_traction(scene.field_traction, anti_slip);
        let local_character_id = self.active_character.as_ref().map(|character| character.id);
        scene.advance_map_art_animations(frame.updates);
        scene.advance_climb_cooldown(frame.updates);
        scene.advance_local_chair_animations(frame.updates);
        scene.advance_remote_players(frame.updates);
        scene.local_speech_bubble_remaining =
            scene.local_speech_bubble_remaining.and_then(|remaining| {
                let remaining =
                    remaining.saturating_sub(Duration::from_millis(8 * u64::from(frame.updates)));
                (!remaining.is_zero()).then_some(remaining)
            });
        scene.advance_npcs(frame.updates);
        scene.advance_hired_merchants(frame.updates);
        scene.advance_quest_clear_effect(frame.updates);
        scene.advance_drops(frame.updates, local_character_id);
        scene.advance_reactors(frame.updates);
        scene.advance_projectiles(frame.updates);
        scene.advance_mists(frame.updates);
        scene.advance_summons(frame.updates);
        scene.advance_dragons(frame.updates);
        let player_level = self
            .active_character
            .as_ref()
            .map_or(1, |character| character.stats.level);
        let pet_filter = self.pet_item_filter.loot_snapshot(player_level);
        let pet_packets = scene.advance_pets(
            frame.updates,
            local_character_id,
            self.inventory.as_ref(),
            &pet_filter,
        );
        scene.advance_character_effects(frame.updates);
        scene.advance_screen_effect(frame.updates);
        let mob_packets = scene.advance_mobs(frame.updates);
        if self.channel_connected {
            for packet in pet_packets {
                let Some(session) = self.session.as_ref() else {
                    break;
                };
                if let Err(error) = session.send_packet(packet) {
                    eprintln!("OpenStoryRS: could not send pet update: {error}");
                    self.channel_connected = false;
                    break;
                }
            }
        }
        if self.channel_connected {
            for packet in mob_packets {
                let Some(session) = self.session.as_ref() else {
                    break;
                };
                if let Err(error) = session.send_packet(packet) {
                    eprintln!("OpenStory: could not send controlled mob movement: {error}");
                    self.channel_connected = false;
                    break;
                }
            }
        }
        if is_dead {
            self.gameplay_input = GameplayInput::default();
            scene.player.horizontal_speed = 0.0;
            scene.player.vertical_speed = 0.0;
            scene.player.on_ground = true;
            scene.attack_stance = None;
            scene.advance_local_death_art(frame.updates);
            if scene.local_death_art.is_none() {
                scene.advance_avatar_animation(
                    Duration::from_millis(8 * u64::from(frame.updates)),
                    AvatarMotion::Stand,
                    AvatarMotion::Stand,
                    &mut self.sprite_draws,
                );
            }
            return;
        }
        let (left, right) = if let Some(forced) = seduced {
            (forced.left, forced.right)
        } else if scene.is_locally_seated() {
            (false, false)
        } else if is_confused {
            (self.gameplay_input.right, self.gameplay_input.left)
        } else {
            (self.gameplay_input.left, self.gameplay_input.right)
        };
        // Upstream ignores player movement input during attacks but still lets
        // the physics step resolve existing momentum.
        let attack_active = scene.attack_stance.is_some();
        let movement_left = left && !attack_active;
        let movement_right = right && !attack_active;
        let movement_up = seduced.is_none() && self.gameplay_input.up && !attack_active;
        let movement_down =
            seduced.map_or(self.gameplay_input.down, |forced| forced.crouch) && !attack_active;
        if let Some(forced) = seduced {
            self.gameplay_input.jump_buffer = if forced.jump && !is_stunned { 1 } else { 0 };
        }
        if attack_active {
            self.gameplay_input.jump_buffer = 0;
        }
        let facing = match (movement_left && !is_stunned, movement_right && !is_stunned) {
            (true, false) => Some(false),
            (false, true) => Some(true),
            _ => None,
        };
        if let Some(facing_right) = facing {
            scene.set_facing(facing_right, &mut self.sprite_draws);
        }
        self.audio
            .set_listener((rounded_i16(scene.player.x), rounded_i16(scene.player.y)));
        if seduced.is_none() && self.gameplay_input.sit {
            scene.sit_on_nearby_map_seat(&mut self.sprite_draws);
        }
        if scene.local_chair.is_some() {
            scene.player.horizontal_speed = 0.0;
            scene.player.vertical_speed = 0.0;
            scene.player.on_ground = true;
            self.gameplay_input.jump_buffer = 0;
        } else if scene.local_map_seat.is_some() {
            scene.player.horizontal_speed = 0.0;
            scene.player.vertical_speed = 0.0;
            scene.player.on_ground = true;
            self.gameplay_input.jump_buffer = 0;
            let movement = player_movement(
                &scene.player,
                scene.facing_right,
                false,
                false,
                true,
                false,
                None,
            );
            if scene.last_movement != Some(movement) && self.channel_connected {
                if let Some(session) = self.session.as_ref() {
                    match session.send_packet(openstory_protocol::move_player(movement)) {
                        Ok(()) => scene.last_movement = Some(movement),
                        Err(error) => {
                            eprintln!("OpenStory: could not send seated player movement: {error}");
                            self.channel_connected = false;
                        }
                    }
                }
            }
        } else if let Some(footholds) = scene.footholds.as_ref() {
            for _ in 0..frame.updates {
                if seduced.is_some_and(|forced| forced.jump) && !is_stunned {
                    self.gameplay_input.jump_buffer = 1;
                }
                self.gameplay_input.pickup_cooldown_ticks =
                    self.gameplay_input.pickup_cooldown_ticks.saturating_sub(1);
                if let Some(ladder) = scene.local_ladder {
                    scene.player.mode = PhysicsMode::Fixated;
                    scene.player.x = f64::from(ladder.x);
                    scene.player.horizontal_speed = 0.0;
                    if self.gameplay_input.jump_buffer > 0
                        && (movement_left || movement_right)
                        && !is_stunned
                    {
                        self.audio.play_world_sound(
                            &self.sound_archive,
                            "Game.img/Jump",
                            (rounded_i16(scene.player.x), rounded_i16(scene.player.y)),
                        );
                        let jump_right = movement_right;
                        if scene.facing_right != jump_right {
                            scene.facing_right = jump_right;
                            scene.refresh_avatar_draws(&mut self.sprite_draws);
                        }
                        scene.player.horizontal_speed = if movement_left {
                            -walk_force * 8.0
                        } else {
                            walk_force * 8.0
                        };
                        scene.player.vertical_speed = -jump_force / 1.5;
                        scene.local_ladder = None;
                        scene.player.mode = PhysicsMode::Normal;
                        scene.player.on_ground = false;
                        scene.player.foothold_layer = scene
                            .footholds
                            .as_ref()
                            .and_then(|tree| tree.get(scene.player.foothold_id))
                            .map_or(0, |foothold| foothold.layer);
                        scene.climb_cooldown = 32;
                        scene.cooldown_ladder = Some(ladder);
                        self.gameplay_input.jump_buffer = 0;
                    } else {
                        scene.player.vertical_speed = if is_stunned {
                            0.0
                        } else if movement_up && !movement_down {
                            -climb_force
                        } else if movement_down && !movement_up {
                            climb_force
                        } else {
                            0.0
                        };
                    }
                } else {
                    let swimming = scene.underwater && !scene.player.on_ground;
                    scene.player.mode = if swimming {
                        PhysicsMode::Swimming
                    } else {
                        PhysicsMode::Normal
                    };
                    if swimming {
                        const SWIM_FORCE: f64 = 0.25;
                        let horizontal = if is_stunned {
                            0.0
                        } else if movement_left && !movement_right {
                            -SWIM_FORCE
                        } else if movement_right && !movement_left {
                            SWIM_FORCE
                        } else {
                            0.0
                        };
                        let vertical = if is_stunned {
                            0.0
                        } else if movement_up && !movement_down {
                            -SWIM_FORCE
                        } else if movement_down && !movement_up {
                            SWIM_FORCE
                        } else {
                            0.0
                        };
                        scene.player.apply_force(horizontal, vertical);
                        self.gameplay_input.jump_buffer = 0;
                        self.gameplay_input.jump_down_ticks = 0;
                    } else {
                        if is_stunned {
                            scene.player.horizontal_speed = 0.0;
                        }
                        if scene.player.on_ground {
                            let crouching = movement_down;
                            if crouching {
                                scene.player.horizontal_speed = 0.0;
                            }
                            let direction = if is_stunned || crouching {
                                0.0
                            } else {
                                match (movement_left, movement_right) {
                                    (true, false) => -1.0,
                                    (false, true) => 1.0,
                                    _ => 0.0,
                                }
                            };
                            if direction != 0.0 {
                                scene
                                    .player
                                    .apply_ground_walking_force(direction * walk_force);
                            }
                            if self.gameplay_input.jump_buffer > 0 && !is_stunned && !attack_active
                            {
                                if movement_down && self.gameplay_input.jump_down_ticks < 5 {
                                    self.gameplay_input.jump_down_ticks += 1;
                                } else {
                                    self.audio.play_world_sound(
                                        &self.sound_archive,
                                        "Game.img/Jump",
                                        (rounded_i16(scene.player.x), rounded_i16(scene.player.y)),
                                    );
                                    let lower_foothold = self
                                        .gameplay_input
                                        .down
                                        .then(|| {
                                            scene.footholds.as_ref().and_then(|tree| {
                                                let ground = tree
                                                    .get(scene.player.foothold_id)
                                                    .and_then(|foothold| {
                                                        foothold.ground_y(scene.player.x)
                                                    })
                                                    .unwrap_or(scene.player.y);
                                                tree.find_below(scene.player.x, ground + 1.0)
                                            })
                                        })
                                        .flatten();
                                    if let Some((foothold_id, _)) = lower_foothold {
                                        scene.player.y += 1.0;
                                        scene.player.foothold_id = foothold_id;
                                        scene.player.foothold_layer = scene
                                            .footholds
                                            .as_ref()
                                            .and_then(|tree| tree.get(foothold_id))
                                            .map_or(0, |foothold| foothold.layer);
                                        scene.player.vertical_speed = 0.0;
                                        scene.player.on_ground = false;
                                        scene.player.jump_down_enabled = false;
                                    } else {
                                        scene.player.apply_force(0.0, -jump_force);
                                    }
                                    self.gameplay_input.jump_buffer = 0;
                                    self.gameplay_input.jump_down_ticks = 0;
                                }
                            } else if !movement_down {
                                self.gameplay_input.jump_down_ticks = 0;
                            }
                        } else {
                            self.gameplay_input.jump_down_ticks = 0;
                            if is_stunned {
                                scene.player.horizontal_speed = 0.0;
                            } else if movement_left
                                && !movement_right
                                && scene.player.horizontal_speed > 0.0
                            {
                                scene.player.horizontal_speed =
                                    (scene.player.horizontal_speed - 0.025).max(0.0);
                            } else if movement_right
                                && !movement_left
                                && scene.player.horizontal_speed < 0.0
                            {
                                scene.player.horizontal_speed =
                                    (scene.player.horizontal_speed + 0.025).min(0.0);
                            }
                            self.gameplay_input.jump_buffer =
                                self.gameplay_input.jump_buffer.saturating_sub(1);
                        }
                    }
                }
                PhysicsEngine.move_body(footholds, &mut scene.player);
                if let Some(ladder) = scene.local_ladder {
                    ladder.stop_at_unsupported_top(footholds, &mut scene.player);
                    if ladder.fell_off(rounded_i16(scene.player.y), movement_down) {
                        scene.local_ladder = None;
                        scene.player.mode = PhysicsMode::Normal;
                        scene.player.on_ground = false;
                        scene.player.foothold_layer = scene
                            .footholds
                            .as_ref()
                            .and_then(|tree| tree.get(scene.player.foothold_id))
                            .map_or(0, |foothold| foothold.layer);
                        scene.climb_cooldown = 32;
                        scene.cooldown_ladder = Some(ladder);
                    }
                } else if seduced.is_none() && !is_stunned && scene.attack_stance.is_none() {
                    let upwards = self.gameplay_input.up && !self.gameplay_input.down;
                    if upwards || self.gameplay_input.down {
                        let x = rounded_i16(scene.player.x);
                        let y = rounded_i16(scene.player.y);
                        if let Some(ladder) = find_climbable_ladder(
                            &scene.map_ladders,
                            x,
                            y,
                            upwards,
                            scene.cooldown_ladder,
                        ) {
                            scene.local_ladder = Some(ladder);
                            scene.player.x = f64::from(ladder.x);
                            scene.player.horizontal_speed = 0.0;
                            scene.player.vertical_speed = 0.0;
                            scene.player.foothold_layer = 7;
                            scene.player.mode = PhysicsMode::Fixated;
                        }
                    }
                }
                let seated_on_map = if seduced.is_none()
                    && self.gameplay_input.sit
                    && scene.local_chair.is_none()
                    && scene.local_map_seat.is_none()
                    && scene.local_ladder.is_none()
                    && scene.attack_stance.is_none()
                {
                    nearby_map_seat(&scene.map_seats, &scene.player).is_some_and(|(x, y)| {
                        scene.local_map_seat = Some((x, y));
                        place_player_on_map_seat(
                            (x, y),
                            &mut scene.player,
                            scene.footholds.as_ref(),
                        );
                        scene.last_movement = None;
                        scene.desired_avatar_motion = AvatarMotion::Sit;
                        scene.active_avatar_frame =
                            first_avatar_frame(&scene.avatar_frames, AvatarMotion::Sit);
                        scene.avatar_elapsed = Duration::ZERO;
                        true
                    })
                } else {
                    false
                };
                if self.channel_connected {
                    let movement = player_movement(
                        &scene.player,
                        scene.facing_right,
                        left && !is_stunned,
                        right && !is_stunned,
                        scene.local_map_seat.is_some(),
                        movement_down,
                        scene.local_ladder.map(|ladder| ladder.is_ladder),
                    );
                    if scene.last_movement != Some(movement) {
                        if let Some(session) = self.session.as_ref() {
                            match session.send_packet(openstory_protocol::move_player(movement)) {
                                Ok(()) => scene.last_movement = Some(movement),
                                Err(error) => {
                                    eprintln!("OpenStory: could not send player movement: {error}");
                                    self.channel_connected = false;
                                }
                            }
                        }
                    }
                }
                if seated_on_map {
                    self.gameplay_input.jump_buffer = 0;
                    break;
                }
            }
        } else {
            self.gameplay_input.jump_buffer = 0;
        }

        let player_pickup_search_result = scene.take_player_pickup_search_result();
        if scene.footholds.is_some()
            && scene.local_chair.is_none()
            && scene.local_map_seat.is_none()
            && self.channel_connected
            && seduced.is_none()
            && self.gameplay_input.pickup
            && self.gameplay_input.pickup_cooldown_ticks == 0
        {
            if let Some(candidate) = player_pickup_search_result {
                // Keep the legacy pickup cadence after each completed scan,
                // including scans which found no eligible drop.
                self.gameplay_input.pickup_cooldown_ticks = 2;
                if let Some((object_id, _)) = candidate
                    && let Some((drop_x, drop_y)) =
                        scene.player_pickup_candidate_is_valid(object_id)
                {
                    // The v83 request carries the drop's map position, as in
                    // the legacy client, rather than the player's position.
                    let (x, y) = (rounded_i16(drop_x), rounded_i16(drop_y));
                    if let Some(session) = self.session.as_ref() {
                        match session.send_packet(openstory_protocol::pickup_item(object_id, x, y))
                        {
                            Ok(()) => scene.mark_drop_pickup_attempt(object_id),
                            Err(error) => {
                                eprintln!("OpenStory: could not request item pickup: {error}");
                                self.channel_connected = false;
                            }
                        }
                    }
                }
            } else {
                scene.request_player_pickup_search();
            }
        }

        let active_character = self.active_character.as_ref();
        let touch_protected = !self.channel_connected
            || active_character.is_none_or(|character| character.stats.hp == 0)
            || scene.gm_hidden;
        let darksight = character_has_buff(
            &self.active_buffs,
            openstory_protocol::BuffMaskGroup::Second,
            STATUS_DARKSIGHT,
        );
        let player_level = active_character.map_or(1, |character| i32::from(character.stats.level));
        let local_avoidability = active_character.map_or(0, |character| {
            player_avoidability(
                character,
                self.inventory.as_ref(),
                &self.skill_archive,
                &self.skills,
                &self.active_buffs,
                &self.forced_equipment_stats,
            )
        });
        let touch_elapsed = Duration::from_millis(8 * u64::from(frame.updates));
        if let Some(touch) = scene.check_mob_touch(
            touch_elapsed,
            touch_protected,
            darksight,
            player_level,
            local_avoidability,
        ) && let Some(character) = active_character
        {
            let damage = if touch.deadly {
                openstory_core::boss::deadly_attack_damage(character.stats.hp, touch.damage > 0)
            } else {
                calculate_player_mob_damage(
                    touch.magic,
                    character,
                    self.inventory.as_ref(),
                    touch.damage,
                    &self.character_archive,
                    &self.skill_archive,
                    &self.skills,
                    &self.active_buffs,
                    &self.forced_equipment_stats,
                )
            };
            let direction = u8::from(touch.origin_x <= scene.player.x);
            let stance = f64::from(character_buff_value(
                &self.active_buffs,
                openstory_protocol::BuffMaskGroup::Second,
                0x10,
            )) / 100.0;
            self.pending_zombify_heal_feedback_until = None;
            scene.show_local_player_damage(damage);
            if damage > 0 {
                self.audio.play_world_sound(
                    &self.sound_archive,
                    "Game.img/Damage",
                    (rounded_i16(scene.player.x), rounded_i16(scene.player.y)),
                );
            }
            scene.apply_local_player_touch_knockback(
                damage,
                if touch.forced_knockback { 0.0 } else { stance },
                direction,
            );
            let timestamp = self.client_started_at.elapsed().as_millis() as u32;
            let packet = openstory_protocol::mob_attack_damage_packet(
                timestamp,
                damage,
                touch.mob_id,
                touch.object_id,
                direction,
                touch.attack_index.map_or(-1, |index| index as i8),
            );
            if let Some(session) = self.session.as_ref()
                && let Err(error) = session.send_packet(packet)
            {
                eprintln!("OpenStory: could not report touch damage: {error}");
                self.channel_connected = false;
            }
        }

        if self.channel_connected
            && active_character.is_some_and(|character| character.stats.hp > 0)
            && !scene.gm_hidden
            && let Some(hazard) = scene.check_map_hazard()
        {
            self.pending_zombify_heal_feedback_until = None;
            scene.show_local_player_damage(hazard.damage);
            self.audio.play_world_sound(
                &self.sound_archive,
                "Game.img/Damage",
                (rounded_i16(scene.player.x), rounded_i16(scene.player.y)),
            );
            let direction = u8::from((hazard.left + hazard.right) * 0.5 <= scene.player.x);
            scene.apply_local_player_touch_knockback(hazard.damage, 0.0, direction);
            let timestamp = self.client_started_at.elapsed().as_millis() as u32;
            if let Some(session) = self.session.as_ref()
                && let Err(error) = session.send_packet(
                    openstory_protocol::environmental_damage_packet(timestamp, hazard.damage),
                )
            {
                eprintln!("OpenStory: could not report environmental damage: {error}");
                self.channel_connected = false;
            }
        }

        let climbing = scene.local_ladder.is_some();
        let touching_portal_while_climbing = climbing && scene.is_touch_portal_at_player();
        match scene.advance_portals(
            seduced.is_none() && self.gameplay_input.up && !climbing,
            scene.attack_stance.is_none()
                && !scene.is_locally_seated()
                && (!climbing || touching_portal_while_climbing),
            frame.updates,
        ) {
            Some(PortalWarp::SameMap { x, y }) => {
                if self.gameplay_input.up {
                    self.gameplay_input.suppress_up_until_release = true;
                    self.gameplay_input.up = false;
                }
                self.audio.play_world_sound(
                    &self.sound_archive,
                    "Game.img/Portal",
                    (rounded_i16(scene.player.x), rounded_i16(scene.player.y)),
                );
                scene.respawn_at_portal(x, y);
            }
            Some(PortalWarp::ChangeMap {
                map_id,
                portal_name,
            }) => {
                if self.gameplay_input.up {
                    self.gameplay_input.suppress_up_until_release = true;
                    self.gameplay_input.up = false;
                }
                self.audio.play_world_sound(
                    &self.sound_archive,
                    "Game.img/Portal",
                    (rounded_i16(scene.player.x), rounded_i16(scene.player.y)),
                );
                match openstory_protocol::change_map_packet(false, -1, &portal_name, false) {
                    Ok(packet) => {
                        if let Some(session) = self.session.as_ref() {
                            if let Err(error) = session.send_packet(packet) {
                                eprintln!("OpenStory: could not request portal warp: {error}");
                                self.channel_connected = false;
                            }
                        } else {
                            eprintln!(
                                "OpenStory: could not request portal warp to map {map_id}: no active session"
                            );
                        }
                    }
                    Err(error) => {
                        eprintln!("OpenStory: could not encode portal warp request: {error}")
                    }
                }
            }
            None => {}
        }

        let fallback_motion = if let Some(ladder) = scene.local_ladder {
            if ladder.is_ladder {
                AvatarMotion::Ladder
            } else {
                AvatarMotion::Rope
            }
        } else if scene.player.mode == PhysicsMode::Swimming && !scene.player.on_ground {
            AvatarMotion::Swim
        } else if scene.player.on_ground && movement_down {
            AvatarMotion::Crouch
        } else if !scene.player.on_ground {
            AvatarMotion::Jump
        } else if scene.is_locally_seated() {
            AvatarMotion::Sit
        } else if movement_left != movement_right {
            AvatarMotion::Walk
        } else {
            AvatarMotion::Stand
        };
        let motion = scene
            .attack_stance
            .map(AvatarMotion::Attack)
            .unwrap_or(fallback_motion);
        let animation_elapsed = match motion {
            AvatarMotion::Walk => Duration::from_millis(
                character_movement_animation_elapsed(scene.player.horizontal_speed.abs())
                    .as_millis() as u64
                    * u64::from(frame.updates),
            ),
            AvatarMotion::Ladder | AvatarMotion::Rope => Duration::from_millis(
                character_movement_animation_elapsed(scene.player.vertical_speed.abs()).as_millis()
                    as u64
                    * u64::from(frame.updates),
            ),
            AvatarMotion::Attack(_) => Duration::from_secs_f64(
                0.008 * f64::from(frame.updates) * scene.attack_animation_rate,
            ),
            _ => Duration::from_millis(8 * u64::from(frame.updates)),
        };
        scene.advance_avatar_animation(
            animation_elapsed,
            motion,
            fallback_motion,
            &mut self.sprite_draws,
        );
        self.audio
            .set_listener((rounded_i16(scene.player.x), rounded_i16(scene.player.y)));
        let camera_delta = scene.update_camera();
        scene.advance_background_positions(
            camera_delta.0,
            camera_delta.1,
            frame.updates,
            &mut self.sprite_draws,
        );
        if camera_delta.0 == 0.0 && camera_delta.1 == 0.0 {
            return;
        }
        for index in &scene.world_draw_indices {
            if let Some((_, rect)) = self.sprite_draws.get_mut(*index) {
                rect.x += camera_delta.0;
                rect.y += camera_delta.1;
            }
        }
    }

    pub(super) fn stand_from_local_seat(&mut self) -> bool {
        let Some(scene) = self.map_scene.as_mut() else {
            return false;
        };
        let was_sitting_in_chair = scene.local_chair.take().is_some();
        let was_sitting_on_map_seat = scene.local_map_seat.take().is_some();
        if !was_sitting_in_chair && !was_sitting_on_map_seat {
            return false;
        }
        scene.player.horizontal_speed = 0.0;
        scene.player.vertical_speed = 0.0;
        scene.player.on_ground = true;
        scene.last_movement = None;
        scene.desired_avatar_motion = AvatarMotion::Stand;
        scene.active_avatar_frame = first_avatar_frame(&scene.avatar_frames, AvatarMotion::Stand);
        scene.avatar_elapsed = Duration::ZERO;
        scene.refresh_avatar_draws(&mut self.sprite_draws);
        if was_sitting_in_chair
            && self.channel_connected
            && let Some(session) = self.session.as_ref()
            && let Err(error) = session.send_packet(openstory_protocol::cancel_chair_packet())
        {
            eprintln!("OpenStory: could not cancel chair use: {error}");
            self.channel_connected = false;
        }
        true
    }

    pub(super) fn try_local_basic_attack(&mut self) {
        self.try_local_attack(None);
    }

    pub(super) fn try_local_skill_attack(&mut self, skill: &SkillUiEntry) {
        self.try_local_attack(Some(skill));
    }

    fn repeat_held_attacks(&mut self) {
        if !self
            .map_scene
            .as_ref()
            .is_some_and(|scene| scene.attack_stance.is_none() && scene.local_ladder.is_none())
        {
            return;
        }

        let mut bindings: Vec<_> = self
            .gameplay_input
            .held_bindings
            .values()
            .copied()
            .filter(|binding| (binding.kind == 5 && binding.action == 52) || binding.kind == 1)
            .collect();
        bindings.sort_by_key(|binding| (binding.kind, binding.action));
        bindings.dedup_by_key(|binding| (binding.kind, binding.action));

        let now = Instant::now();
        for binding in bindings {
            match binding.kind {
                5 if binding.action == 52 => {
                    self.try_local_basic_attack();
                    return;
                }
                1 => {
                    // The key-down handler already toggled buffs. Holding the key
                    // must not repeatedly flip their auto-recast state.
                    if super::client_cash_skills::held_skill_is_toggleable_buff(
                        &self.skill_archive,
                        &self.skills,
                        binding.action,
                    ) {
                        continue;
                    }
                    if teleport_cast_blocked(binding.action, self.map_scene.as_ref()) {
                        continue;
                    }
                    if self
                        .skill_cooldowns
                        .get(&binding.action)
                        .is_some_and(|cooldown| cooldown.expires_at > now)
                    {
                        continue;
                    }
                    self.use_keybound_skill(binding.action);
                    return;
                }
                _ => {}
            }
        }
    }

    pub(super) fn try_local_attack(&mut self, skill: Option<&SkillUiEntry>) {
        let skill_id = skill.map_or(0, |skill| skill.id);
        let status_only_skill = skill.is_some_and(|skill| skill.fixed_damage == Some(0));
        if self
            .map_scene
            .as_ref()
            .is_some_and(|scene| scene.local_ladder.is_some())
        {
            return;
        }
        let now = Instant::now();
        self.active_buffs.expire(now);
        if character_has_buff(
            &self.active_buffs,
            openstory_protocol::BuffMaskGroup::Second,
            STATUS_SEDUCE,
        ) {
            return;
        }
        if character_has_buff(
            &self.active_buffs,
            openstory_protocol::BuffMaskGroup::Second,
            STATUS_STUN,
        ) {
            return;
        }
        if self
            .map_scene
            .as_ref()
            .is_some_and(MapSceneRuntime::is_locally_seated)
        {
            self.stand_from_local_seat();
        }
        let Some(character) = self.active_character.clone() else {
            return;
        };
        let mut attack_stats = match basic_attack_stats(
            &character,
            self.inventory.as_ref(),
            &self.character_archive,
            &self.item_archive,
            &self.skill_archive,
            &self.skills,
            &self.active_buffs,
            &self.forced_equipment_stats,
        ) {
            Ok(Some(stats)) => stats,
            Ok(None) => return,
            Err(error) => {
                eprintln!("OpenStory: could not prepare a basic attack: {error}");
                return;
            }
        };
        let ranged_weapon = matches!(attack_stats.weapon_type, 145 | 146 | 147 | 149);
        attack_stats.attack_type = if skill.is_some_and(|skill| skill.bullet_cost == 0)
            && ranged_weapon
        {
            openstory_protocol::AttackType::Ranged
        } else {
            player_skill_attack_type(
                attack_stats.attack_type,
                attack_stats.weapon_type,
                skill.map(|skill| skill.magic_damage),
            )
        };
        if skill.is_some()
            && attack_stats.attack_type == openstory_protocol::AttackType::Magic
            && skill_id != 2_111_002
        {
            attack_stats.speed =
                attack_speed_with_booster(attack_stats.speed, &self.active_buffs, true, now);
        }
        if let Some(skill) = skill {
            apply_special_skill_damage_range(&mut attack_stats, skill.id);
            attack_stats.magic_damage = skill.magic_damage;
            attack_stats.element = self
                .skill_archive
                .root()
                .resolve(&format!(
                    "{:03}.img/skill/{:07}",
                    skill.id / 10_000,
                    skill.id
                ))
                .ok()
                .flatten()
                .and_then(|node| string_property(&node, "elemAttr"))
                .and_then(|value| value.bytes().next());
            attack_stats.fixed_damage = skill.fixed_damage;
            let current_level_stats = learned_skill_level(
                &self.skill_archive,
                &self.skills,
                skill.id,
            );
            let money_attack_stats = current_level_stats.as_ref().filter(|level| {
                integer_property(level, "moneyCon").is_some_and(|cost| cost > 0)
                    && level.child("hit").ok().flatten().is_some()
            });
            if let Some(level) = money_attack_stats {
                let meso_damage = integer_property(&level, "moneyCon")
                    .unwrap_or(0)
                    .saturating_mul(10)
                    .clamp(0, i64::from(i32::MAX)) as i32;
                attack_stats.fixed_damage = Some(meso_damage);
                attack_stats.critical = integer_property(&level, "prop")
                    .unwrap_or(0)
                    .clamp(0, 100) as f64
                    / 100.0;
                let critical_bonus = integer_property(&level, "x")
                    .unwrap_or(0)
                    .max(0) as f64
                    / 100.0;
                // Fixed-damage coin attacks use the WZ value as their
                // critical multiplier, read from the learned level on cast.
                attack_stats.skill_damage_multiplier = 1.0 + critical_bonus;
            } else if skill.magic_damage && attack_stats.fixed_damage.is_none() {
                if let Some(level) = current_level_stats {
                    let power = integer_property(&level, "mad").unwrap_or(0);
                    let mastery = integer_property(&level, "mastery").unwrap_or(0);
                    if power > 0 {
                        (attack_stats.minimum_damage, attack_stats.maximum_damage) =
                            v83_spell_damage_range(
                                attack_stats.magic_total,
                                attack_stats.total_intelligence,
                                power,
                                mastery,
                            );
                    }
                }
            } else if attack_stats.fixed_damage.is_none() {
                attack_stats.skill_damage_multiplier = skill.damage_multiplier;
            }
        }
        // Upstream prepare_attack reduces degenerate close-range attacks to
        // one tenth. Empty-projectile bow/claw/gun attacks always degenerate;
        // wand/staff regular swings do, while their skills remain magic.
        let degenerate_ranged = attack_stats.attack_type == openstory_protocol::AttackType::Close
            && matches!(attack_stats.weapon_type, 145 | 146 | 147 | 149);
        let degenerate_magic = skill.is_none() && matches!(attack_stats.weapon_type, 137 | 138);
        if degenerate_ranged || degenerate_magic {
            attack_stats.minimum_damage /= 10.0;
            attack_stats.maximum_damage /= 10.0;
        }
        let base_hit_count = skill.map_or(1, |skill| {
            if attack_stats.attack_type == openstory_protocol::AttackType::Ranged {
                skill.bullet_count
            } else {
                skill.attack_count
            }
        });
        let shadow_partner_active = attack_stats.attack_type
            != openstory_protocol::AttackType::Magic
            && self.active_buffs.values().any(|buff| {
                is_shadow_partner_skill(buff.skill_id) && buff.is_active_at(Instant::now())
            });
        let hit_count = if shadow_partner_active {
            base_hit_count.saturating_mul(2).min(15)
        } else {
            base_hit_count
        };
        let target_count = skill.map_or(1, |skill| usize::from(skill.mob_count));
        let horizontal_range_multiplier =
            skill.map_or(1.0, |skill| skill.horizontal_range_multiplier);
        let horizontal_range_bonus = if attack_stats.attack_type
            == openstory_protocol::AttackType::Ranged
        {
            projectile_range_extension(&self.skill_archive, &self.skills, attack_stats.weapon_type)
        } else {
            0
        };
        let skill_level = skill.map_or(0, |skill| skill.level.clamp(0, 255) as u8);
        let skill_projectile_frames = if skill_id > 0 {
            match self.load_skill_projectile_frames(skill_id, skill_level) {
                Ok(frames) => frames,
                Err(error) => {
                    eprintln!("OpenStory: could not load skill {skill_id} projectile: {error}");
                    None
                }
            }
        } else {
            None
        };
        let projectile_frames = match skill_projectile_frames {
            Some(frames) => Some(frames),
            None => attack_stats.projectile_id.and_then(|item_id| {
                match self.load_projectile_frames(item_id) {
                    Ok(frames) => Some(frames),
                    Err(error) => {
                        eprintln!("OpenStory: could not load projectile {item_id}: {error}");
                        None
                    }
                }
            }),
        };
        if self
            .map_scene
            .as_ref()
            .is_none_or(|scene| scene.attack_stance.is_some())
        {
            return;
        }
        let skill_stance = (skill_id > 0)
            .then(|| {
                character_skill_action_stance(
                    &self.skill_archive,
                    &self.character_archive,
                    &character.look,
                    skill_id,
                    skill_level,
                )
                .ok()
                .flatten()
            })
            .flatten();
        let two_handed = character_weapon_id(&character.look).is_some_and(is_two_handed_weapon);
        let skill_effects = if skill_id > 0 {
            match self.load_character_skill_effects(
                skill_id,
                skill_level,
                character.stats.level,
                two_handed,
            ) {
                Ok(animations) => animations,
                Err(error) => {
                    eprintln!("OpenStory: could not load skill {skill_id} effect: {error}");
                    Vec::new()
                }
            }
        } else {
            Vec::new()
        };
        let skill_hit_effects = if skill_id > 0 {
            match self.load_skill_hit_effects(
                skill_id,
                skill_level,
                character.stats.level,
                two_handed,
            ) {
                Ok(animations) => animations,
                Err(error) => {
                    eprintln!("OpenStory: could not load skill {skill_id} hit effect: {error}");
                    Vec::new()
                }
            }
        } else {
            Vec::new()
        };
        let skill_hit_effects = Arc::new(skill_hit_effects);
        let Some(scene) = self.map_scene.as_mut() else {
            return;
        };
        let attack_index = scene.attack_count;
        let Some(stance) = skill_stance.or_else(|| {
            regular_attack_stance(
                attack_stats.attack_class,
                attack_stats.weapon_type,
                attack_stats.attack_type == openstory_protocol::AttackType::Ranged,
                attack_index,
            )
        }) else {
            return;
        };
        let visual_stance = character_skill_visual_stance(
            &self.skill_archive,
            &character.look,
            skill_id,
            skill_level,
        )
        .filter(|visual| {
            scene
                .avatar_frames
                .iter()
                .any(|frame| frame.motion == AvatarMotion::Attack(*visual))
        })
        .unwrap_or(stance);
        let default_rate = (1.7 - f64::from(attack_stats.speed) / 10.0).clamp(0.2, 3.0);
        let animation_rate = standard_spell_duration(skill_id, attack_stats.speed).map_or(
            default_rate,
            |duration| {
                action_animation_rate(&scene.avatar_frames, visual_stance, duration, default_rate)
            },
        );
        let skill_effect_speed_factor = animation_rate as f32;
        let attack_range = skill
            .and_then(|skill| skill.attack_range)
            .or_else(|| {
                let regular_action = skill_id == 0
                    || character_skill_action_name(
                        &self.skill_archive,
                        &character.look,
                        skill_id,
                        skill_level,
                    )
                    .ok()
                    .flatten()
                    .is_none();
                (regular_action
                    && attack_stats.attack_type == openstory_protocol::AttackType::Close)
                    .then(|| {
                        normal_weapon_attack_range(&self.character_archive, &character.look, stance)
                    })
                    .flatten()
            })
            .unwrap_or([-400, -5, -50, 50]);
        let (horizontal_range_multiplier, horizontal_range_bonus) = area_attack_range_parameters(
            target_count,
            skill.is_some_and(|skill| skill.attack_range.is_some()),
            horizontal_range_multiplier,
            horizontal_range_bonus,
        );
        let skill_hit_delays = attack_hit_delays(
            &self.character_archive,
            &self.skill_archive,
            &character.look,
            skill_id,
            skill_level,
            stance,
            attack_stats.speed,
            Some(animation_rate),
            usize::from(hit_count.clamp(1, 15)),
        );
        let target_reach = stepped_target_reach(
            attack_stats.attack_type,
            attack_stats.weapon_type,
            skill_id,
            target_count,
            skill.is_some_and(|skill| skill.attack_range.is_some()),
            horizontal_range_multiplier,
            horizontal_range_bonus,
        );
        let target_positions = scene.nearest_attack_targets(
            target_count,
            attack_range,
            horizontal_range_multiplier,
            horizontal_range_bonus,
            target_reach,
        );
        let shows_projectile = projectile_frames
            .as_ref()
            .is_some_and(|frames| !frames.is_empty())
            && !skill.is_some_and(|skill| skill.fixed_damage == Some(0))
            && (attack_stats.attack_type == openstory_protocol::AttackType::Ranged || skill_id > 0);
        let mut mob_hit_sound_events = Vec::new();
        let mut skill_hit_sound_events = Vec::new();
        for (object_id, _, (target_x, target_y)) in &target_positions {
            let Some(mob_id) = scene.mobs.get(object_id).map(|mob| mob.mob_id) else {
                continue;
            };
            let position = (rounded_i16(*target_x), rounded_i16(*target_y));
            let projectile_travel = if shows_projectile {
                projectile_flight_duration(scene.player.x, *target_x, attack_stats.speed)
            } else {
                Duration::ZERO
            };
            for hit_index in 0..hit_count.clamp(1, 15) {
                let delay =
                    skill_hit_delays[usize::from(hit_index)].saturating_add(projectile_travel);
                mob_hit_sound_events.push((*object_id, mob_id, position, delay));
                if skill_id > 0 {
                    skill_hit_sound_events.push((*object_id, position, delay));
                }
            }
        }
        let projectile_targets = target_positions
            .iter()
            .map(|(_, _, (x, y))| (*x, *y - 24.0))
            .take(15)
            .collect::<Vec<_>>();
        let reactor_target = scene.nearest_reactor_target(
            attack_range,
            horizontal_range_multiplier,
            horizontal_range_bonus,
        );
        let reactor_target_position = reactor_target.and_then(|object_id| {
            scene
                .reactors
                .get(&object_id)
                .map(|reactor| (reactor.x, reactor.y))
        });
        // The server broadcasts attacks to other players, so local damage must
        // be presented from the same rolls used in the outgoing packet.
        attack_stats.is_skill = skill.is_some();
        let mut impacts = Vec::new();
        let targets = target_positions
            .into_iter()
            .map(|(object_id, mob, (target_x, _))| {
                let projectile_travel = if shows_projectile {
                    projectile_flight_duration(scene.player.x, target_x, attack_stats.speed)
                } else {
                    Duration::ZERO
                };
                let mut stack_offset = 0.0;
                let mut damage_lines = Vec::with_capacity(usize::from(hit_count.clamp(1, 15)));
                for hit_index in 0..base_hit_count.clamp(1, 15) {
                    if damage_lines.len() >= usize::from(hit_count) {
                        break;
                    }
                    let (damage, critical) = basic_attack_damage(scene, attack_stats, mob);
                    if !status_only_skill {
                        impacts.push((
                            openstory_protocol::MobDamage { object_id, damage },
                            critical,
                            stack_offset,
                            skill_hit_delays[usize::from(hit_index)]
                                .saturating_add(projectile_travel),
                        ));
                    }
                    stack_offset += if critical { 36.0 } else { 30.0 };
                    damage_lines.push(damage);
                    if shadow_partner_active && damage_lines.len() < usize::from(hit_count) {
                        let partner_damage = damage.saturating_mul(50) / 100;
                        impacts.push((
                            openstory_protocol::MobDamage {
                                object_id,
                                damage: partner_damage,
                            },
                            critical,
                            stack_offset,
                            skill_hit_delays[usize::from(hit_index)]
                                .saturating_add(projectile_travel),
                        ));
                        stack_offset += if critical { 36.0 } else { 30.0 };
                        damage_lines.push(partner_damage);
                    }
                }
                if damage_lines.iter().any(|damage| *damage > 0) {
                    scene.mark_mob_attacked(object_id);
                }
                openstory_protocol::AttackDamageTarget {
                    object_id,
                    damage_lines,
                }
            })
            .collect();
        let packet = match openstory_protocol::build_player_attack_packet(
            &openstory_protocol::PlayerAttackPacket {
                attack_type: attack_stats.attack_type,
                hit_count: hit_count.clamp(1, 15),
                skill_id,
                charge: 0,
                display: 0,
                to_left: !scene.facing_right,
                stance,
                speed: attack_stats.speed,
                targets,
            },
        ) {
            Ok(packet) => packet,
            Err(error) => {
                eprintln!("OpenStory: could not encode a basic attack: {error}");
                return;
            }
        };
        if skill_id > 0 {
            scene.show_character_skill_effect(None, skill_effects, skill_effect_speed_factor);
            self.audio.play_skill_use(
                &self.sound_archive,
                skill_id,
                (rounded_i16(scene.player.x), rounded_i16(scene.player.y)),
            );
        }
        scene.attack_animation_rate = animation_rate;
        scene.start_attack(visual_stance, &mut self.sprite_draws);
        let regular_action = skill_id == 0
            || character_skill_action_name(
                &self.skill_archive,
                &character.look,
                skill_id,
                skill_level,
            )
            .ok()
            .flatten()
            .is_none();
        if regular_action && let Some(weapon_id) = character_weapon_id(&character.look) {
            let degenerate = attack_stats.attack_type == openstory_protocol::AttackType::Close
                && matches!(attack_stats.weapon_type, 145 | 146 | 147 | 149);
            self.audio.play_weapon_attack(
                &self.character_archive,
                &self.sound_archive,
                weapon_id,
                degenerate,
                (rounded_i16(scene.player.x), rounded_i16(scene.player.y)),
            );
        }
        if !status_only_skill && let Some(frames) = projectile_frames {
            if attack_stats.attack_type == openstory_protocol::AttackType::Ranged || skill_id > 0 {
                if projectile_targets.is_empty() {
                    let (target_x, target_y) = reactor_target_position.unwrap_or_else(|| {
                        (
                            scene.player.x
                                + if scene.facing_right { 1.0 } else { -1.0 }
                                    * target_reach.unwrap_or(400.0),
                            scene.player.y - 26.0,
                        )
                    });
                    for hit_index in 0..hit_count.clamp(1, 15) {
                        scene.launch_projectile(
                            frames.clone(),
                            target_x,
                            target_y,
                            attack_stats.speed,
                            skill_hit_delays[usize::from(hit_index)],
                        );
                    }
                } else if attack_stats.attack_type == openstory_protocol::AttackType::Ranged
                    && target_count > 1
                {
                    let target = projectile_targets.iter().copied().max_by(|left, right| {
                        if scene.facing_right {
                            left.0.total_cmp(&right.0)
                        } else {
                            right.0.total_cmp(&left.0)
                        }
                    });
                    if let Some((target_x, target_y)) = target {
                        for hit_index in 0..hit_count.clamp(1, 15) {
                            scene.launch_projectile(
                                frames.clone(),
                                target_x,
                                target_y,
                                attack_stats.speed,
                                skill_hit_delays[usize::from(hit_index)],
                            );
                        }
                    }
                } else {
                    for (target_x, target_y) in projectile_targets {
                        for hit_index in 0..hit_count.clamp(1, 15) {
                            scene.launch_projectile(
                                frames.clone(),
                                target_x,
                                target_y,
                                attack_stats.speed,
                                skill_hit_delays[usize::from(hit_index)],
                            );
                        }
                    }
                }
            }
        }
        for (damage, critical, stack_offset, delay) in impacts {
            scene.schedule_mob_attack_impact(
                damage.object_id,
                Arc::clone(&skill_hit_effects),
                !scene.facing_right,
                Some(scene.player.x),
                Some((damage, critical, stack_offset)),
                shows_projectile,
                delay,
            );
        }
        if self.channel_connected {
            if let Some(session) = self.session.as_ref() {
                match session.send_packet(packet) {
                    Err(error) => {
                        eprintln!("OpenStory: could not send a basic attack: {error}");
                        self.channel_connected = false;
                    }
                    Ok(()) => {
                        if skill_id > 0 {
                            self.last_local_skill_cast = Some((skill_id, Instant::now()));
                        }
                        if let Some(object_id) = reactor_target {
                            let stance = if matches!(stance, 0 | 2) {
                                if scene.facing_right { 3 } else { 1 }
                            } else {
                                stance
                            };
                            let packet = openstory_protocol::damage_reactor_packet(
                                object_id,
                                rounded_i16(scene.player.x),
                                rounded_i16(scene.player.y),
                                i16::from(stance),
                                0,
                            );
                            if let Err(error) = session.send_packet(packet) {
                                eprintln!("OpenStory: could not request reactor hit: {error}");
                                self.channel_connected = false;
                            }
                        }
                    }
                }
            }
        }
        // Dark Sight ends when the character attacks. Clear it locally now so
        // rendering and touch protection match the action while the server's
        // cancellation packet is still handled normally when it arrives.
        if self.active_buffs.cancel_masks(0, STATUS_DARKSIGHT) > 0 {
            self.refresh_map_hud();
        }
        self.schedule_mob_hit_sounds(&mob_hit_sound_events);
        if skill_id > 0 {
            self.schedule_skill_hit_sounds(skill_id, &skill_hit_sound_events);
        }
    }

    pub(super) fn toggle_key_config(&mut self) {
        if self.show_key_config {
            self.close_key_config(true);
            return;
        }
        self.show_key_config = true;
        self.gameplay_input = GameplayInput::default();
        self.quickslot_pointer_binding = None;
        self.key_config_pointer_start = None;
        self.chat_open = false;
        self.chat_input_focused = false;
        self.whisper_input_focused = false;
        self.key_config_capture = None;
        self.quickslot_key_capture = None;
        if self.show_key_config {
            self.key_config_draft = Some(
                self.server_keymap
                    .clone()
                    .unwrap_or_else(default_keymap_bindings),
            );
            self.key_config_quickslot_draft = Some(self.quickslot_keys);
            self.key_config_scroll_row = 0;
            self.key_config_actions_dirty = true;
            self.refresh_key_config_texture();
        }
    }

    pub(super) fn toggle_quickslots(&mut self) {
        if self.current_field.is_none() {
            return;
        }
        self.finish_quickslot_drag();
        self.show_quickslots = !self.show_quickslots;
        if self.show_quickslots {
            self.refresh_quickslots_texture();
        }
        self.update_inventory_hover();
        self.refresh_inventory_tooltip_texture();
    }

    pub(super) fn toggle_game_menu(&mut self) {
        self.show_game_menu = !self.show_game_menu;
        if self.show_game_menu {
            self.refresh_game_menu_texture();
        }
    }

    pub(super) fn refresh_game_menu_texture(&mut self) {
        if !self.show_game_menu {
            return;
        }
        let pixels = match render_game_menu(&self.ui_archive, &self.font) {
            Ok(pixels) => pixels,
            Err(error) => {
                eprintln!("OpenStoryRS: could not render the game menu: {error}");
                return;
            }
        };
        let Some(renderer) = self.renderer.as_ref() else {
            return;
        };
        let result = if let Some(texture) = self.game_menu_texture.as_ref() {
            renderer.update_bgra(texture, &pixels).map(|()| None)
        } else {
            renderer
                .upload_bgra(GAME_MENU_WIDTH, GAME_MENU_HEIGHT, &pixels)
                .map(Some)
        };
        match result {
            Ok(Some(texture)) => self.game_menu_texture = Some(texture),
            Ok(None) => {}
            Err(error) => eprintln!("OpenStoryRS: could not update the game menu: {error}"),
        }
    }

    pub(super) fn set_combo_count(&mut self, count: i32) {
        self.combo_count = count.max(0);
    }

    pub(super) fn apply_skill_cooldown(&mut self, skill_id: i32, duration_seconds: i16) {
        if duration_seconds <= 0 {
            self.skill_cooldowns.remove(&skill_id);
        } else {
            let started_at = Instant::now();
            if let Some(expires_at) =
                started_at.checked_add(Duration::from_secs(duration_seconds as u64))
            {
                self.skill_cooldowns.insert(
                    skill_id,
                    SkillCooldownState {
                        started_at,
                        expires_at,
                    },
                );
            }
        }
        if self.current_field.is_some() {
            self.refresh_quickslots_texture();
        }
    }

    fn advance_combo_counter(&mut self, elapsed: Duration) {
        if self.combo_count != self.combo_displayed {
            self.combo_displayed = self.combo_count;
            self.combo_fade_remaining = Duration::from_secs(3);
            self.refresh_combo_counter_texture();
        } else {
            self.combo_fade_remaining = self.combo_fade_remaining.saturating_sub(elapsed);
        }
    }

    fn refresh_combo_counter_texture(&mut self) {
        let pixels = render_combo_counter(&self.font, self.combo_displayed);
        let Some(renderer) = self.renderer.as_ref() else {
            return;
        };
        let result = if let Some(texture) = self.combo_texture.as_ref() {
            renderer.update_bgra(texture, &pixels).map(|()| None)
        } else {
            renderer
                .upload_bgra(COMBO_COUNTER_WIDTH, COMBO_COUNTER_HEIGHT, &pixels)
                .map(Some)
        };
        match result {
            Ok(Some(texture)) => self.combo_texture = Some(texture),
            Ok(None) => {}
            Err(error) => eprintln!("OpenStoryRS: could not update the combo counter: {error}"),
        }
    }

    pub(super) fn open_inventory_tab(&mut self, tab: openstory_protocol::InventoryType) {
        if self.show_inventory && self.inventory_tab == tab {
            if self.npc_dialogue.is_some()
                && self.raised_dialog_windows.first() != Some(&DialogWindow::Inventory)
            {
                self.raise_dialog_window(DialogWindow::Inventory);
                return;
            }
            self.show_inventory = false;
            self.inventory_drag_source = None;
            self.inventory_hover_slot = None;
            self.pending_scroll_slot = None;
            return;
        }
        self.show_inventory = true;
        self.raise_dialog_window(DialogWindow::Inventory);
        self.inventory_tab = tab;
        self.inventory_scroll_row = 0;
        self.inventory_drag_source = None;
        self.inventory_hover_slot = None;
        self.pending_scroll_slot = None;
        self.update_inventory_hover();
        self.refresh_inventory_texture();
    }

    pub(super) fn toggle_equipment_inventory(&mut self) {
        self.show_equipment_inventory = !self.show_equipment_inventory;
        if self.show_equipment_inventory {
            self.raise_dialog_window(DialogWindow::EquipmentInventory);
            self.refresh_equipment_inventory_texture();
        } else if self.pet_item_filter.open {
            self.close_pet_item_filter();
        }
        self.update_inventory_hover();
        self.refresh_inventory_tooltip_texture();
    }

    pub(super) fn activate_game_menu_item(&mut self, item: usize) {
        self.show_game_menu = false;
        match item {
            0 => self.open_channel_switch(),
            1 => self.open_settings(),
            2 => self.return_to_character_select(),
            3 => self.open_quit_confirmation(),
            _ => {}
        }
    }

    pub(super) fn game_menu_position(&self) -> (f32, f32) {
        let (x, y) = game_menu_position_for_layout(self.status_bar_layout);
        (x + self.viewport_center_offset_x(), y)
    }

    pub(super) fn open_quest_log(&mut self) {
        self.show_quest_log = true;
        self.raise_dialog_window(DialogWindow::QuestLog);
        self.quest_log_tab = QuestLogTab::Active;
        self.quest_log_detail_open = true;
        self.quest_log_scroll = 0;
        self.quest_detail_scroll = 0;
        self.quest_log_selected = 0;
        self.quest_reward_selected = 0;
        self.quest_forfeit_confirmation = None;
        self.refresh_quest_log_texture();
    }

    pub(super) fn click_native_status_bar(
        &mut self,
        cursor: Point,
        allow_quickslots: bool,
    ) -> bool {
        if self.current_field.is_none() {
            return false;
        }

        // The status bar is drawn centered in the wider viewport, while its
        // authored button positions remain relative to the 1024px canvas.
        let bar_cursor = Point {
            x: cursor.x - self.viewport_center_offset_x(),
            y: cursor.y,
        };

        if self.show_game_menu {
            let (menu_x, menu_y) = self.game_menu_position();
            let menu_bounds = SpriteRect {
                x: menu_x,
                y: menu_y,
                width: GAME_MENU_WIDTH as f32,
                height: GAME_MENU_HEIGHT as f32,
                blend_mode: BlendMode::Alpha,
            };
            if rect_contains(menu_bounds, cursor) {
                let local_x = cursor.x - menu_x;
                let local_y = cursor.y - menu_y;
                if GAME_MENU_CLOSE.contains(local_x, local_y) {
                    self.audio
                        .play_ui_sound(&self.sound_archive, "UI.img/BtMouseClick");
                    self.show_game_menu = false;
                } else if let Some(row) = (0..GAME_MENU_ROWS.len())
                    .find(|index| game_menu_row(*index).contains(local_x, local_y))
                {
                    self.audio
                        .play_ui_sound(&self.sound_archive, "UI.img/BtMouseClick");
                    self.activate_game_menu_item(row);
                }
                return true;
            }
            self.show_game_menu = false;
            self.game_menu_texture = None;
            let (button_x, button_width) = match self.status_bar_layout {
                StatusBarLayout::Modern => (794.0, 54.0),
                StatusBarLayout::V83 => (
                    V83_STATUS_BAR_BIG_BUTTON_X + V83_STATUS_BAR_BIG_BUTTON_STEP,
                    V83_STATUS_BAR_BIG_BUTTON_WIDTH,
                ),
            };
            let button_y = STATUS_BAR_TOP + 35.0;
            if rect_contains(
                SpriteRect {
                    x: button_x,
                    y: button_y,
                    width: button_width,
                    height: 34.0,
                    blend_mode: BlendMode::Alpha,
                },
                bar_cursor,
            ) {
                return true;
            }
        }

        if allow_quickslots && (self.begin_quickslot_drag(cursor) || self.click_quickslot(cursor)) {
            return true;
        }

        let small_x = match self.status_bar_layout {
            StatusBarLayout::Modern => 838.0,
            StatusBarLayout::V83 => {
                V83_STATUS_BAR_WIDTH - V83_STATUS_BAR_EDGE_PAD - (6.0 * 28.0 + 5.0 * 2.0)
            }
        };
        let small_y = STATUS_BAR_TOP + 6.0;
        if (small_y..small_y + 20.0).contains(&bar_cursor.y) {
            let icon = (0..6).find(|index| {
                let left = small_x + *index as f32 * 30.0;
                (left..left + 28.0).contains(&bar_cursor.x)
            });
            match icon {
                Some(0..=5) => {
                    self.audio
                        .play_ui_sound(&self.sound_archive, "UI.img/BtMouseClick");
                    match icon {
                        Some(0) => self.open_status_window(),
                        Some(1) => self.open_inventory_tab(openstory_protocol::InventoryType::Use),
                        Some(2) => {
                            self.open_inventory_tab(openstory_protocol::InventoryType::Equip)
                        }
                        Some(3) => {
                            if self.show_skill_book {
                                self.close_skill_book();
                            } else {
                                self.open_skill_book();
                            }
                        }
                        Some(4) => self.toggle_key_config(),
                        Some(5) => self.toggle_quickslots(),
                        _ => {}
                    }
                }
                _ => return false,
            }
            return true;
        }

        let v83 = self.status_bar_layout == StatusBarLayout::V83;
        let big_x = if v83 {
            V83_STATUS_BAR_BIG_BUTTON_X
        } else {
            794.0
        };
        let big_y = STATUS_BAR_TOP + 35.0;
        let big_button_width = if v83 {
            V83_STATUS_BAR_BIG_BUTTON_WIDTH
        } else {
            54.0
        };
        let big_button_step = if v83 {
            V83_STATUS_BAR_BIG_BUTTON_STEP
        } else {
            56.0
        };
        let big_button_count = if v83 { 3 } else { 4 };
        if (big_y..big_y + 34.0).contains(&bar_cursor.y) {
            let button = (0..big_button_count).find(|index| {
                let left = big_x + *index as f32 * big_button_step;
                (left..left + big_button_width).contains(&bar_cursor.x)
            });
            match button {
                Some(_) => {
                    self.audio
                        .play_ui_sound(&self.sound_archive, "UI.img/BtMouseClick");
                    if v83 {
                        match button {
                            Some(0) => self.open_cash_shop(),
                            Some(1) => self.toggle_game_menu(),
                            Some(2) => self.toggle_key_config(),
                            _ => {}
                        }
                    } else {
                        match button {
                            Some(0) => self.toggle_game_menu(),
                            Some(1) => self.open_cash_shop(),
                            Some(2) => self.open_settings(),
                            Some(3) => {
                                self.chat_target = ChatTarget::Public;
                                self.chat_input = "/trade ".to_owned();
                                self.chat_open = true;
                                self.chat_input_focused = true;
                                self.refresh_chat_texture();
                            }
                            _ => {}
                        }
                    }
                }
                _ => return false,
            }
            return true;
        }

        false
    }

    pub(super) fn quickslot_at(&self, cursor: Point) -> Option<usize> {
        let panel = self.quickslot_panel_rect()?;
        ui_foundation::QUICKSLOT_GRID.hit(cursor.x - panel.x, cursor.y - panel.y)
    }

    pub(super) fn current_quickslot_binding(
        &self,
        slot: usize,
    ) -> Option<openstory_protocol::KeyBinding> {
        let key = *self.current_quickslot_keys().get(slot)?;
        if let Some(bindings) = self
            .key_config_draft
            .as_deref()
            .or(self.server_keymap.as_deref())
        {
            return bindings.get(usize::from(key)).copied();
        }
        default_keymap_bindings().get(usize::from(key)).copied()
    }

    fn click_quickslot(&mut self, cursor: Point) -> bool {
        let Some(slot) = self.quickslot_at(cursor) else {
            return false;
        };
        let key = self.current_quickslot_keys()[slot];
        let fallback = default_keymap_bindings();
        if let Some(binding) = self
            .key_config_draft
            .as_deref()
            .or(self.server_keymap.as_deref())
            .unwrap_or(&fallback)
            .get(usize::from(key))
            .copied()
            && binding.kind != 0
        {
            self.apply_keymap_binding(ElementState::Pressed, false, binding);
            if binding.kind == 5 && matches!(binding.action, 51 | 200..=203) {
                self.quickslot_pointer_binding = Some(binding);
            }
        }
        true
    }

    pub(super) fn finish_quickslot_pointer(&mut self) {
        if let Some(binding) = self.quickslot_pointer_binding.take()
            && !self
                .gameplay_input
                .held_bindings
                .values()
                .any(|held| *held == binding)
        {
            self.apply_keymap_binding(ElementState::Released, false, binding);
        }
    }

    pub(super) fn quickslot_icon_pixels(
        &mut self,
        binding: openstory_protocol::KeyBinding,
    ) -> Option<(u32, u32, Arc<[u8]>)> {
        if binding.action < 0 || (binding.action == 0 && binding.kind != 8) {
            return None;
        }
        let cache_key = (binding.kind, binding.action);
        if let Some(cached) = self.quickslot_icon_cache.get(&cache_key) {
            return cached.clone();
        }
        let icon = match binding.kind {
            1 => decode_nx_icon(
                &self.skill_archive,
                &format!(
                    "{:03}.img/skill/{:07}/icon",
                    binding.action / 10_000,
                    binding.action
                ),
            ),
            2 | 3 => inventory_item_icon(
                binding.action,
                &self.item_archive,
                &self.character_archive,
                &mut self.inventory_icon_cache,
            ),
            4 | 5 => {
                let path = format!("UIWindow.img/KeyConfig/icon/{}", binding.action);
                decode_nx_icon(&self.ui_archive, &path).or_else(|| {
                    decode_nx_icon(
                        &self.ui_archive,
                        &format!("UIWindow2.img/KeyConfig/icon/{}", binding.action),
                    )
                })
            }
            8 => decode_nx_icon(
                &self.ui_archive,
                &format!("UIWindow.img/SkillMacro/Macroicon/{}/icon", binding.action),
            ),
            _ => None,
        };
        if self.quickslot_icon_cache.len() >= 256 {
            self.quickslot_icon_cache.clear();
        }
        self.quickslot_icon_cache.insert(cache_key, icon.clone());
        icon
    }

    pub(super) fn refresh_quickslots_texture(&mut self) {
        if !self.show_quickslots {
            return;
        }
        let now = Instant::now();
        self.quickslot_cooldown_refreshed_at = Some(now);
        self.skill_cooldowns
            .retain(|_, cooldown| cooldown.expires_at > now);
        let fallback = default_keymap_bindings();
        let bindings = self
            .key_config_draft
            .as_deref()
            .or(self.server_keymap.as_deref())
            .unwrap_or(&fallback);
        let quickslot_keys = self.current_quickslot_keys();
        let slot_bindings = quickslot_keys
            .iter()
            .map(|key| bindings.get(usize::from(*key)).copied().unwrap_or_default())
            .collect::<Vec<_>>();
        let item_counts = self.current_quickslot_item_counts();
        let icons: [Option<(u32, u32, Arc<[u8]>)>; 8] = std::array::from_fn(|slot| {
            let binding = slot_bindings.get(slot).copied().unwrap_or_default();
            (binding.kind != 0)
                .then(|| self.quickslot_icon_pixels(binding))
                .flatten()
        });
        let active_skill_slots = std::array::from_fn(|slot| {
            let binding = slot_bindings.get(slot).copied().unwrap_or_default();
            binding.kind == 1 && self.auto_buff_skills.contains(&binding.action)
        });
        let cooldown_remaining: [f32; 8] = std::array::from_fn(|slot| {
            let binding = slot_bindings.get(slot).copied().unwrap_or_default();
            if binding.kind != 1 {
                return 0.0;
            }
            let Some(cooldown) = self.skill_cooldowns.get(&binding.action) else {
                return 0.0;
            };
            let total = cooldown
                .expires_at
                .saturating_duration_since(cooldown.started_at)
                .as_secs_f32();
            if total <= 0.0 {
                return 0.0;
            }
            cooldown
                .expires_at
                .saturating_duration_since(now)
                .as_secs_f32()
                / total
        });
        let pixels = render_quickslot_panel_pixels(
            quickslot_background_image(&self.legacy_ui_archive),
            &self.ui_archive,
            &quickslot_keys,
            &icons,
            &item_counts,
            &cooldown_remaining,
            &active_skill_slots,
        );

        let Some(renderer) = self.renderer.as_ref() else {
            return;
        };
        let result = if let Some(texture) = self.quickslot_texture.as_ref() {
            renderer.update_bgra(texture, &pixels).map(|()| None)
        } else {
            renderer
                .upload_bgra(QUICKSLOT_PANEL_WIDTH, QUICKSLOT_PANEL_HEIGHT, &pixels)
                .map(Some)
        };
        match result {
            Ok(Some(texture)) => {
                self.quickslot_texture = Some(texture);
                self.quickslot_rendered_counts = Some(item_counts);
            }
            Ok(None) => self.quickslot_rendered_counts = Some(item_counts),
            Err(error) => eprintln!("OpenStoryRS: could not refresh quick slots: {error}"),
        }
        self.refresh_inventory_tooltip_texture();
    }

    fn current_quickslot_item_counts(&self) -> [u32; 8] {
        let fallback = default_keymap_bindings();
        let bindings = self
            .key_config_draft
            .as_deref()
            .or(self.server_keymap.as_deref())
            .unwrap_or(&fallback);
        let inventory = self.inventory.as_ref();
        let quickslot_keys = self.current_quickslot_keys();
        std::array::from_fn(|slot| {
            let binding = bindings
                .get(usize::from(quickslot_keys[slot]))
                .copied()
                .unwrap_or_default();
            if matches!(binding.kind, 2 | 3) {
                inventory.map_or(0, |inventory| inventory.item_count(binding.action))
            } else {
                0
            }
        })
    }

    pub(super) fn refresh_quickslot_counts_if_changed(&mut self) {
        if !self.show_quickslots {
            return;
        }
        let counts = self.current_quickslot_item_counts();
        if self.quickslot_texture.is_none() || self.quickslot_rendered_counts != Some(counts) {
            self.refresh_quickslots_texture();
        }
    }

    pub(super) fn refresh_key_config_texture(&mut self) {
        if !self.show_key_config {
            return;
        }
        if self.key_config_actions_dirty {
            let captured_action = self.key_config_capture.and_then(|index| {
                self.key_config_actions
                    .get(index)
                    .map(|entry| (entry.kind, entry.action))
            });
            self.key_config_actions = build_key_config_actions(
                self.inventory.as_ref(),
                &self.skills,
                self.key_config_draft
                    .as_deref()
                    .or(self.server_keymap.as_deref()),
                &self.string_archive,
                &mut self.item_name_cache,
            );
            self.key_config_capture = captured_action.and_then(|(kind, action)| {
                self.key_config_actions
                    .iter()
                    .position(|entry| entry.kind == kind && entry.action == action)
            });
            self.key_config_actions_dirty = false;
        }
        let fallback = default_keymap_bindings();
        let bindings = self
            .key_config_draft
            .as_deref()
            .or(self.server_keymap.as_deref())
            .unwrap_or(&fallback);
        self.key_config_scroll_row = self
            .key_config_scroll_row
            .min(keyboard_settings::scroll_max(
                &self.key_config_actions,
                bindings,
            ));
        let mut counts = HashMap::new();
        if let Some(inventory) = self.inventory.as_ref() {
            for item in &inventory.items {
                *counts.entry(item.item_id).or_insert(0_u32) += u32::from(item.count);
            }
        }
        let pixels = render_key_config_panel(
            &self.font,
            &self.ui_archive,
            &self.skill_archive,
            &self.item_archive,
            &self.character_archive,
            bindings,
            self.key_config_quickslot_draft
                .as_ref()
                .unwrap_or(&self.quickslot_keys),
            self.key_config_capture,
            self.quickslot_key_capture,
            self.key_config_scroll_row,
            &self.key_config_actions,
            &self.auto_buff_skills,
            &mut self.inventory_icon_cache,
            &counts,
        );
        let Some(renderer) = self.renderer.as_ref() else {
            return;
        };
        let result = if let Some(texture) = self.key_config_texture.as_ref() {
            renderer.update_bgra(texture, &pixels).map(|()| None)
        } else {
            renderer
                .upload_bgra(KEY_CONFIG_PANEL_WIDTH, KEY_CONFIG_PANEL_HEIGHT, &pixels)
                .map(Some)
        };
        match result {
            Ok(Some(texture)) => self.key_config_texture = Some(texture),
            Ok(None) => {}
            Err(error) => eprintln!("OpenStory: could not update key bindings panel: {error}"),
        }
    }

    pub(super) fn skill_macro_width(&self) -> f32 {
        self.skill_macro_opened_at
            .filter(|_| self.show_skill_book)
            .map_or(0.0, |opened| {
                let progress = (opened.elapsed().as_secs_f32() / 0.16).min(1.0);
                (skill_macros::PANEL_WIDTH as f32 * (1.0 - (1.0 - progress).powi(3))).ceil()
            })
    }

    pub(super) fn toggle_skill_macro_panel(&mut self) {
        if self.skill_macro_opened_at.take().is_none() {
            self.skill_macro_opened_at = Some(Instant::now());
            self.refresh_skill_macro_texture();
        }
        self.refresh_skill_book_texture();
    }

    pub(super) fn close_skill_book(&mut self) {
        self.show_skill_book = false;
        self.skill_macro_opened_at = None;
    }

    pub(super) fn refresh_skill_macro_texture(&mut self) {
        if self.skill_macro_opened_at.is_none() {
            return;
        }
        let Some(renderer) = self.renderer.as_ref() else {
            return;
        };
        let pixels = skill_macros::render(
            &self.font,
            &self.ui_archive,
            &self.skill_archive,
            &self.skill_macros,
        );
        let result = match self.skill_macro_texture.as_ref() {
            Some(texture) => renderer.update_bgra(texture, &pixels).map(|()| None),
            None => renderer
                .upload_bgra(
                    skill_macros::PANEL_WIDTH,
                    skill_macros::PANEL_HEIGHT,
                    &pixels,
                )
                .map(Some),
        };
        match result {
            Ok(Some(texture)) => self.skill_macro_texture = Some(texture),
            Ok(None) => {}
            Err(error) => eprintln!("OpenStoryRS: could not update skill macros: {error}"),
        }
    }

    pub(super) fn skill_macro_point(&self, cursor: Point) -> Option<Point> {
        if !self.dialog_window_hit_test(DialogWindow::SkillBook, cursor) {
            return None;
        }
        let (offset_x, offset_y) = self.dialog_window_offset(DialogWindow::SkillBook);
        let visible_width = self.skill_macro_width();
        let point = Point {
            x: cursor.x - offset_x - skill_macros::PANEL_X,
            y: cursor.y - offset_y - skill_macros::PANEL_Y,
        };
        ((skill_macros::DOCK_OVERLAP..visible_width).contains(&point.x)
            && (0.0..skill_macros::PANEL_HEIGHT as f32).contains(&point.y))
        .then_some(Point {
            x: point.x + skill_macros::PANEL_WIDTH as f32 - visible_width,
            y: point.y,
        })
    }

    pub(super) fn set_macro_skill(&mut self, row: usize, slot: usize, skill_id: i32) {
        if !self.channel_connected {
            return;
        }
        let mut macros = self.skill_macros.clone();
        let Some(current) = macros
            .get_mut(row)
            .and_then(|entry| entry.skills.get_mut(slot))
        else {
            return;
        };
        if *current == skill_id {
            return;
        }
        *current = skill_id;
        for (entry, name) in macros.iter_mut().zip(skill_macros::NAMES) {
            entry.name = name.to_owned();
            entry.shout = false;
        }

        let Some(session) = self.session.as_ref() else {
            return;
        };
        let packet = match openstory_protocol::save_skill_macros_packet(&macros) {
            Ok(packet) => packet,
            Err(error) => {
                eprintln!("OpenStoryRS: could not encode skill macros: {error}");
                return;
            }
        };
        if let Err(error) = session.send_packet(packet) {
            eprintln!("OpenStoryRS: could not save skill macros: {error}");
            self.channel_connected = false;
            return;
        }
        self.skill_macros = macros;
        self.key_config_actions_dirty = true;
        self.refresh_key_config_texture();
        self.refresh_skill_macro_texture();
    }

    pub(super) fn capture_key_config_tray_action(&mut self, offset: usize) {
        let fallback = default_keymap_bindings();
        let bindings = self
            .key_config_draft
            .as_deref()
            .or(self.server_keymap.as_deref())
            .unwrap_or(&fallback);
        let mut entries = keyboard_settings::tray_entries(&self.key_config_actions, bindings);
        entries.sort_by_key(|(_, cell)| *cell);
        let index = entries
            .into_iter()
            .filter(|(_, cell)| {
                *cell >= self.key_config_scroll_row * 18
                    && *cell < (self.key_config_scroll_row + 2) * 18
            })
            .nth(offset)
            .map(|(index, _)| index);
        if let Some(index) = index {
            self.begin_key_config_capture(index);
        }
    }

    pub(super) fn begin_key_config_capture(&mut self, row: usize) {
        if row < self.key_config_actions.len() {
            self.quickslot_key_capture = None;
            self.key_config_capture = Some(row);
            self.refresh_key_config_texture();
        }
    }

    pub(super) fn begin_quickslot_key_capture(&mut self, slot: usize) {
        if slot < self.quickslot_keys.len() {
            self.key_config_capture = None;
            self.quickslot_key_capture = Some(slot);
            self.refresh_key_config_texture();
        }
    }

    fn close_key_config(&mut self, apply: bool) {
        if apply {
            if let Some(draft) = self.key_config_draft.take() {
                let previous = self
                    .server_keymap
                    .clone()
                    .unwrap_or_else(default_keymap_bindings);
                let updates = keyboard_settings::changes(&previous, &draft);
                self.server_keymap = Some(draft);
                self.send_key_config_updates(&updates);
            }
            if let Some(keys) = self.key_config_quickslot_draft.take()
                && keys != self.quickslot_keys
            {
                self.quickslot_keys = keys;
                self.quickslot_keys_customized = true;
                if let Err(error) = save_quickslot_keys(keys) {
                    eprintln!("OpenStoryRS: could not save quick-slot keys: {error}");
                }
            }
        }
        self.key_config_draft = None;
        self.key_config_quickslot_draft = None;
        self.key_config_capture = None;
        self.quickslot_key_capture = None;
        self.show_key_config = false;
        self.key_config_pointer_start = None;
        self.gameplay_input = GameplayInput::default();
        self.refresh_quickslots_texture();
    }

    pub(super) fn current_quickslot_keys(&self) -> [u8; 8] {
        self.key_config_quickslot_draft
            .unwrap_or(self.quickslot_keys)
    }

    pub(super) fn key_config_drop_target(&self, x: f32, y: f32) -> Option<u8> {
        if self.quickslot_key_capture.is_some() && keyboard_settings::QUICKSLOT_POPUP.contains(x, y)
        {
            return keyboard_settings::quickslot_at(x, y)
                .map(|slot| self.current_quickslot_keys()[slot]);
        }
        keyboard_settings::key_at(x, y)
    }

    pub(super) fn click_key_config(&mut self, cursor: Point) {
        let (x, y) = (cursor.x - KEY_CONFIG_PANEL_X, cursor.y - KEY_CONFIG_PANEL_Y);
        if self.quickslot_key_capture.is_some() && keyboard_settings::QUICKSLOT_POPUP.contains(x, y)
        {
            if let Some(slot) = keyboard_settings::quickslot_at(x, y) {
                self.begin_quickslot_key_capture(slot);
            }
            self.refresh_key_config_texture();
            return;
        }
        if let Some(button) = keyboard_settings::button_at(x, y) {
            match button {
                keyboard_settings::Button::Ok | keyboard_settings::Button::Close => {
                    self.close_key_config(true)
                }
                keyboard_settings::Button::Cancel => self.close_key_config(false),
                keyboard_settings::Button::Quickslots => {
                    if self.quickslot_key_capture.is_some() {
                        self.quickslot_key_capture = None;
                    } else {
                        self.begin_quickslot_key_capture(0);
                    }
                }
                keyboard_settings::Button::Default => {
                    self.key_config_quickslot_draft = Some(DEFAULT_QUICKSLOT_KEYS);
                    self.key_config_draft = Some(keyboard_settings::defaults());
                    self.key_config_actions_dirty = true;
                    self.key_config_scroll_row = 0;
                    self.key_config_capture = None;
                    self.quickslot_key_capture = None;
                    self.refresh_quickslots_texture();
                }
                keyboard_settings::Button::Clear => {
                    self.key_config_draft = Some(vec![
                        openstory_protocol::KeyBinding::default();
                        openstory_protocol::KEYMAP_ENTRY_COUNT
                    ]);
                    self.key_config_actions_dirty = true;
                    self.key_config_scroll_row = 0;
                    self.key_config_capture = None;
                    self.quickslot_key_capture = None;
                    self.refresh_quickslots_texture();
                }
            }
        } else if self.quickslot_key_capture.is_some() {
            if let Some(slot) = keyboard_settings::quickslot_at(x, y) {
                self.begin_quickslot_key_capture(slot);
            } else if let Some(key) = keyboard_settings::key_at(x, y) {
                self.assign_quickslot_key_capture(key);
            }
        } else if let Some(key) = keyboard_settings::key_at(x, y)
            && self.key_config_capture.is_some()
        {
            self.assign_key_config_capture(key);
        } else {
            let fallback = default_keymap_bindings();
            let bindings = self
                .key_config_draft
                .as_deref()
                .or(self.server_keymap.as_deref())
                .unwrap_or(&fallback);
            let action = keyboard_settings::key_at(x, y)
                .and_then(|key| bindings.get(key as usize))
                .filter(|binding| binding.kind != 0)
                .and_then(|binding| {
                    self.key_config_actions.iter().position(|action| {
                        action.kind == binding.kind && action.action == binding.action
                    })
                })
                .or_else(|| {
                    keyboard_settings::tray_action_at(
                        x,
                        y,
                        self.key_config_scroll_row,
                        &self.key_config_actions,
                        bindings,
                    )
                });
            if let Some(index) = action {
                self.begin_key_config_capture(index);
            }
        }
        self.key_config_pointer_start = self.key_config_capture.map(|_| cursor);
        self.refresh_key_config_texture();
    }

    pub(super) fn finish_key_config_pointer(&mut self, cursor: Option<Point>) {
        let Some(start) = self.key_config_pointer_start.take() else {
            return;
        };
        let Some(cursor) = cursor else {
            return;
        };
        if (cursor.x - start.x).abs() < 4.0 && (cursor.y - start.y).abs() < 4.0 {
            return;
        }
        let (x, y) = (cursor.x - KEY_CONFIG_PANEL_X, cursor.y - KEY_CONFIG_PANEL_Y);
        if let Some(key) = keyboard_settings::key_at(x, y) {
            self.assign_key_config_capture(key);
        } else if keyboard_settings::TRAY.hit(x, y).is_some()
            && let Some(row) = self.key_config_capture.take()
        {
            self.clear_key_config_binding(row);
        }
        self.refresh_key_config_texture();
    }

    pub(super) fn assign_quickslot_key_capture(&mut self, key: u8) {
        let Some(slot) = self.quickslot_key_capture else {
            return;
        };
        let keys = self
            .key_config_quickslot_draft
            .get_or_insert(self.quickslot_keys);
        keyboard_settings::assign_quickslot(keys, slot, key);
        self.refresh_key_config_texture();
        self.refresh_quickslots_texture();
    }

    pub(super) fn scroll_key_config(&mut self, direction: isize) {
        let fallback = default_keymap_bindings();
        let bindings = self
            .key_config_draft
            .as_deref()
            .or(self.server_keymap.as_deref())
            .unwrap_or(&fallback);
        let maximum = keyboard_settings::scroll_max(&self.key_config_actions, bindings);
        self.key_config_scroll_row = self
            .key_config_scroll_row
            .saturating_add_signed(direction)
            .min(maximum);
        self.refresh_key_config_texture();
    }

    pub(super) fn send_key_config_updates(
        &mut self,
        updates: &[(u8, openstory_protocol::KeyBinding)],
    ) {
        if updates.is_empty() {
            return;
        }
        match openstory_protocol::change_keymap_packet(updates) {
            Ok(packet) => {
                if let Some(session) = self.session.as_ref()
                    && let Err(error) = session.send_packet(packet)
                {
                    eprintln!("OpenStory: could not save key binding: {error}");
                    self.channel_connected = false;
                }
            }
            Err(error) => eprintln!("OpenStory: could not encode key binding: {error}"),
        }
    }

    pub(super) fn assign_key_config_capture(&mut self, key: u8) {
        let Some(row) = self.key_config_capture.take() else {
            return;
        };
        if key == 0 || key >= openstory_protocol::KEYMAP_ENTRY_COUNT as u8 {
            self.refresh_key_config_texture();
            return;
        }
        let Some(action_entry) = self.key_config_actions.get(row) else {
            self.refresh_key_config_texture();
            return;
        };
        let (kind, action, assignable) = (
            action_entry.kind,
            action_entry.action,
            action_entry.assignable,
        );
        if !assignable {
            self.refresh_key_config_texture();
            return;
        }

        let mut bindings = self
            .key_config_draft
            .clone()
            .or_else(|| self.server_keymap.clone())
            .unwrap_or_else(default_keymap_bindings);
        keyboard_settings::assign(
            &mut bindings,
            key,
            openstory_protocol::KeyBinding { kind, action },
        );
        self.key_config_draft = Some(bindings);
        self.refresh_key_config_texture();
        self.refresh_quickslots_texture();
    }

    pub(super) fn update_skill_book_drag(&mut self, cursor: Point) -> bool {
        let Some(drag) = self.skill_book_drag.as_mut() else {
            return false;
        };
        if !drag.moved
            && ((cursor.x - drag.start.x).abs() >= 4.0 || (cursor.y - drag.start.y).abs() >= 4.0)
        {
            drag.moved = true;
        }
        drag.moved
    }

    pub(super) fn finish_skill_book_drag(&mut self, cursor: Option<Point>) {
        let Some(drag) = self.skill_book_drag.take() else {
            return;
        };
        self.skill_macro_drag_texture = None;
        let Some(cursor) = cursor else {
            self.skill_book_last_click = None;
            return;
        };
        if !drag.moved {
            let now = Instant::now();
            let double_clicked =
                self.skill_book_last_click
                    .take()
                    .is_some_and(|(previous_skill, previous_at)| {
                        previous_skill == drag.skill_id
                            && now.duration_since(previous_at) <= Duration::from_millis(500)
                    });
            if double_clicked {
                self.use_keybound_skill(drag.skill_id);
            } else {
                self.skill_book_last_click = Some((drag.skill_id, now));
            }
            return;
        }
        self.skill_book_last_click = None;

        if let Some(point) = self.skill_macro_point(cursor) {
            let target = skill_macros::slot_at(point.x, point.y).or_else(|| {
                let row = skill_macros::emblem_at(point.x, point.y)?;
                let slot = self
                    .skill_macros
                    .get(row)?
                    .skills
                    .iter()
                    .position(|&id| id == 0)?;
                Some((row, slot))
            });
            if let Some((row, slot)) = target {
                self.set_macro_skill(row, slot, drag.skill_id);
            }
            return;
        }

        if self.show_key_config
            && self.dialog_window_hit_test(DialogWindow::KeyConfig, cursor)
            && self.topmost_dialog_window_at(cursor) == Some(DialogWindow::KeyConfig)
        {
            let (offset_x, offset_y) = self.dialog_window_offset(DialogWindow::KeyConfig);
            let (x, y) = (
                cursor.x - KEY_CONFIG_PANEL_X - offset_x,
                cursor.y - KEY_CONFIG_PANEL_Y - offset_y,
            );
            if let Some(key) = self.key_config_drop_target(x, y) {
                self.assign_skill_to_key(drag.skill_id, key);
            }
        } else if self.current_field.is_some()
            && let Some(slot) = self.quickslot_at(cursor)
        {
            let topmost_window = self.topmost_dialog_window_at(cursor);
            if topmost_window.is_none() || topmost_window == Some(DialogWindow::SkillBook) {
                let key = self.current_quickslot_keys()[slot];
                self.assign_skill_to_key(drag.skill_id, key);
            }
        }
    }

    fn assign_skill_to_key(&mut self, skill_id: i32, key: u8) -> bool {
        let Some(skill) = self
            .skills
            .get(&skill_id)
            .filter(|skill| skill.level > 0 && (skill.id % 10_000) / 1_000 != 0)
        else {
            return false;
        };
        let value = openstory_protocol::KeyBinding {
            kind: 1,
            action: skill.id,
        };
        let previous = self
            .key_config_draft
            .clone()
            .or_else(|| self.server_keymap.clone())
            .unwrap_or_else(default_keymap_bindings);
        let mut updated = previous.clone();
        if !keyboard_settings::assign(&mut updated, key, value) {
            return false;
        }
        if self.show_key_config {
            self.key_config_draft = Some(updated);
        } else {
            let updates = keyboard_settings::changes(&previous, &updated);
            self.server_keymap = Some(updated);
            self.send_key_config_updates(&updates);
        }
        self.key_config_actions_dirty = true;
        self.refresh_key_config_texture();
        self.refresh_quickslots_texture();
        true
    }

    pub(super) fn clear_key_config_binding(&mut self, row: usize) {
        let Some(action_entry) = self.key_config_actions.get(row) else {
            return;
        };
        let (kind, action) = (action_entry.kind, action_entry.action);
        let mut bindings = self
            .key_config_draft
            .clone()
            .or_else(|| self.server_keymap.clone())
            .unwrap_or_else(default_keymap_bindings);
        for binding in &mut bindings {
            if binding.kind == kind && binding.action == action {
                *binding = openstory_protocol::KeyBinding::default();
            }
        }
        self.key_config_draft = Some(bindings);
        self.key_config_actions_dirty = true;
        self.refresh_key_config_texture();
        self.refresh_quickslots_texture();
    }

    pub(super) fn use_keybound_skill(&mut self, skill_id: i32) {
        let Some(skill) = self
            .skill_ui_entry_by_id(skill_id)
            .filter(|skill| skill.level > 0 && !skill.passive)
        else {
            self.push_chat_line(
                "[Notice] That skill is not learned or available to this character.".to_owned(),
                [255, 215, 128],
            );
            return;
        };
        if skill.stat_buff {
            if self.auto_buff_skills.remove(&skill_id) {
                self.auto_buff_skill_entries.remove(&skill_id);
                self.auto_buff_retry_at.remove(&skill_id);
                self.push_chat_line(
                    format!("[Skills] {} auto-recast disabled.", skill.name),
                    [180, 220, 255],
                );
            } else {
                self.auto_buff_skills.insert(skill_id);
                self.auto_buff_skill_entries.insert(skill_id, skill.clone());
                self.auto_buff_retry_at.remove(&skill_id);
                self.push_chat_line(
                    format!("[Skills] {} auto-recast enabled.", skill.name),
                    [180, 255, 190],
                );
                self.maintain_auto_buff_skills(Instant::now());
            }
            self.refresh_auto_buff_indicators();
            self.refresh_chat_texture();
            return;
        }
        self.use_skill(&skill);
    }

    pub(super) fn refresh_auto_buff_indicators(&mut self) {
        if self.show_skill_book {
            self.refresh_skill_book_texture();
        }
        if self.show_quickslots {
            self.refresh_quickslots_texture();
        }
        if self.show_key_config {
            self.refresh_key_config_texture();
        }
    }

    pub(super) fn skill_ui_entry_by_id(&mut self, skill_id: i32) -> Option<SkillUiEntry> {
        if let Some(skill) = self
            .skill_book_entries
            .iter()
            .find(|skill| skill.id == skill_id)
            .cloned()
        {
            return Some(skill);
        }
        let job = self.active_character.as_ref()?.stats.job;
        let original_tab = self.skill_book_tab;
        let mut found = None;
        for tab in 0..5 {
            if skill_subjob_for_tab(job, tab).is_none() {
                continue;
            }
            self.skill_book_tab = tab;
            self.refresh_skill_book_entries();
            if let Some(skill) = self
                .skill_book_entries
                .iter()
                .find(|skill| skill.id == skill_id)
                .cloned()
            {
                found = Some(skill);
                break;
            }
        }
        self.skill_book_tab = original_tab;
        self.refresh_skill_book_entries();
        if self.show_skill_book {
            self.refresh_skill_book_texture();
        }
        found
    }

    pub(super) fn trigger_skill_macro(&mut self, macro_index: i32) {
        let Some(macro_entry) = usize::try_from(macro_index)
            .ok()
            .and_then(|index| self.skill_macros.get(index))
            .cloned()
        else {
            return;
        };
        self.pending_macro_skills.clear();
        self.pending_macro_skills.extend(
            macro_entry
                .skills
                .into_iter()
                .filter(|skill_id| *skill_id > 0),
        );
        self.next_macro_skill_at = Instant::now();
        self.advance_skill_macro();
    }

    pub(super) fn advance_skill_macro(&mut self) {
        if self.pending_macro_skills.is_empty() {
            return;
        }
        if self.map_loading_started_at.is_some() {
            return;
        }
        if self.current_field.is_none() || !self.channel_connected {
            self.pending_macro_skills.clear();
            return;
        }
        let now = Instant::now();
        if now < self.next_macro_skill_at
            || self
                .map_scene
                .as_ref()
                .is_some_and(|scene| scene.attack_stance.is_some())
        {
            return;
        }
        if let Some(skill_id) = self.pending_macro_skills.pop_front() {
            if let Some(skill) = self.skill_ui_entry_by_id(skill_id) {
                self.use_skill(&skill);
            }
            self.next_macro_skill_at = now + Duration::from_millis(250);
        }
    }

    pub(super) fn use_keybound_item(&mut self, item_id: i32) {
        let item = self.inventory.as_ref().and_then(|inventory| {
            inventory
                .items
                .iter()
                .find(|item| {
                    item.item_id == item_id
                        && item.count > 0
                        && matches!(
                            item.inventory_type,
                            openstory_protocol::InventoryType::Use
                                | openstory_protocol::InventoryType::Setup
                                | openstory_protocol::InventoryType::Cash
                        )
                })
                .map(|item| (item.inventory_type, item.slot))
        });
        let Some((inventory_type, slot)) = item else {
            return;
        };
        self.activate_inventory_item(inventory_type, slot);
    }

    pub(super) fn assign_inventory_item_to_quickslot(
        &mut self,
        quickslot: usize,
        inventory_type: openstory_protocol::InventoryType,
        inventory_slot: u16,
    ) {
        let Some(key) = self.current_quickslot_keys().get(quickslot).copied() else {
            return;
        };
        self.assign_inventory_item_to_key(inventory_type, inventory_slot, key);
    }

    pub(super) fn assign_inventory_item_to_key(
        &mut self,
        inventory_type: openstory_protocol::InventoryType,
        inventory_slot: u16,
        key: u8,
    ) -> bool {
        let Some(item_id) = self.inventory.as_ref().and_then(|inventory| {
            inventory
                .items
                .iter()
                .find(|item| {
                    item.inventory_type == inventory_type
                        && item.slot == inventory_slot
                        && item.count > 0
                })
                .map(|item| item.item_id)
        }) else {
            return false;
        };
        let kind = match inventory_type {
            openstory_protocol::InventoryType::Use | openstory_protocol::InventoryType::Setup => 2,
            openstory_protocol::InventoryType::Cash => 3,
            _ => {
                self.push_chat_line(
                    "[Quick slots] Only Use, Setup, and Cash items can be assigned.".to_owned(),
                    [255, 215, 128],
                );
                self.refresh_chat_texture();
                return false;
            }
        };
        if !self.show_key_config && !self.channel_connected {
            self.push_chat_line(
                "[Quick slots] Connect to a field before changing bindings.".to_owned(),
                [255, 215, 128],
            );
            self.refresh_chat_texture();
            return false;
        }
        let binding = openstory_protocol::KeyBinding {
            kind,
            action: item_id,
        };
        let previous = self
            .server_keymap
            .clone()
            .unwrap_or_else(default_keymap_bindings);
        let mut updated = self
            .key_config_draft
            .clone()
            .unwrap_or_else(|| previous.clone());
        if !keyboard_settings::assign(&mut updated, key, binding) {
            return false;
        }
        if self.show_key_config {
            self.key_config_draft = Some(updated);
        } else {
            let updates = keyboard_settings::changes(&previous, &updated);
            self.server_keymap = Some(updated);
            self.send_key_config_updates(&updates);
        }
        self.key_config_actions_dirty = true;
        self.refresh_key_config_texture();
        self.refresh_quickslots_texture();
        self.refresh_inventory_texture();
        true
    }

    pub(super) fn apply_keymap_binding(
        &mut self,
        state: ElementState,
        repeat: bool,
        binding: openstory_protocol::KeyBinding,
    ) -> bool {
        let pressed = state == ElementState::Pressed;
        if binding.kind == 0 {
            return false;
        }
        match binding.kind {
            1 => {
                if pressed && !repeat {
                    self.use_keybound_skill(binding.action);
                }
            }
            2 | 3 => {
                if pressed && !repeat {
                    self.use_keybound_item(binding.action);
                }
            }
            8 => {
                if pressed && !repeat {
                    self.trigger_skill_macro(binding.action);
                }
            }
            4 if pressed && !repeat => match binding.action {
                0 => self.toggle_equipment_inventory(),
                1 => self.open_inventory_tab(self.inventory_tab),
                2 => self.open_status_window(),
                3 => {
                    if self.show_skill_book {
                        self.close_skill_book();
                    } else {
                        self.open_skill_book();
                    }
                }
                4 => {
                    self.show_buddy_panel = !self.show_buddy_panel;
                    self.refresh_buddy_texture();
                }
                5 => {
                    if self.world_map.open {
                        self.world_map.open = false;
                        self.refresh_world_map_texture();
                    } else {
                        self.open_world_map();
                    }
                }
                6 => self.open_messenger(),
                10 => {
                    self.chat_target = ChatTarget::Public;
                    self.chat_open = true;
                    self.chat_input_focused = false;
                    self.refresh_chat_texture();
                }
                7 => self.toggle_minimap(),
                8 => {
                    if !self.show_quest_log {
                        self.quest_log_detail_open = true;
                        self.quest_detail_scroll = 0;
                    }
                    self.show_quest_log = !self.show_quest_log;
                    self.refresh_quest_log_texture();
                }
                9 => self.toggle_key_config(),
                11 => self.open_new_whisper_window(),
                14 => self.toggle_game_menu(),
                12 => {
                    self.chat_target = ChatTarget::Party;
                    self.chat_open = true;
                    self.chat_input_focused = false;
                    self.refresh_chat_texture();
                }
                13 => {
                    self.chat_target = ChatTarget::Buddy;
                    self.chat_open = true;
                    self.chat_input_focused = false;
                    self.refresh_chat_texture();
                }
                15 => {
                    self.toggle_quickslots();
                }
                16 => {
                    self.chat_open = !self.chat_open;
                    self.chat_input_focused = false;
                    self.refresh_chat_texture();
                }
                17 => {
                    self.show_guild_panel = !self.show_guild_panel;
                    self.refresh_guild_texture();
                }
                18 => {
                    self.chat_target = ChatTarget::Guild;
                    self.chat_open = true;
                    self.chat_input_focused = false;
                    self.refresh_chat_texture();
                }
                19 => {
                    self.show_party_panel = !self.show_party_panel;
                    self.refresh_party_texture();
                }
                21 => {
                    if let Some(character_id) =
                        self.active_character.as_ref().map(|character| character.id)
                    {
                        self.request_character_info(character_id);
                    }
                }
                22 => {
                    if self.monster_book.open {
                        self.monster_book.open = false;
                        self.monster_book.texture = None;
                        self.monster_book.clear_selected_card();
                        self.monster_book_animation_texture = None;
                    } else {
                        self.monster_book.open = true;
                        self.refresh_monster_book_texture();
                    }
                }
                23 => self.open_cash_shop(),
                24 => {
                    self.chat_target = ChatTarget::Alliance;
                    self.chat_open = true;
                    self.chat_input_focused = false;
                    self.refresh_chat_texture();
                }
                25 => self.open_channel_switch(),
                // v83 assigns menu action 26 to Family (the old UI has no
                // Family icon, so the C++ client aliases this to MEDALS).
                26 | 42 => self.toggle_family_panel(),
                // 27 is Boss Party in the v83 keymap. That panel is not
                // implemented here, so keep the saved action a no-op instead
                // of opening the unrelated party-search window.
                27 => {}
                28 => self.open_settings(),
                32 => self.toggle_event_list(),
                43 => self.open_guild_bbs(),
                44 => {
                    if self.show_alliance_panel {
                        self.show_alliance_panel = false;
                    } else {
                        self.open_alliance_panel();
                    }
                }
                45 => self.toggle_equipment_pet_tab(),
                _ => {}
            },
            5 => match binding.action {
                50 => self.gameplay_input.pickup = pressed,
                51 if !pressed || !repeat => {
                    if pressed
                        && !repeat
                        && self
                            .map_scene
                            .as_ref()
                            .is_some_and(MapSceneRuntime::is_locally_seated)
                    {
                        self.gameplay_input.sit = false;
                        self.stand_from_local_seat();
                    } else {
                        self.gameplay_input.sit = pressed;
                    }
                }
                52 if pressed && !repeat => self.try_local_basic_attack(),
                53 if pressed && !repeat => {
                    self.stand_from_local_seat();
                    self.gameplay_input.jump_buffer = 12;
                }
                54 if pressed && !repeat => self.request_nearest_npc_talk(),
                200 | 201 => {
                    if pressed {
                        self.stand_from_local_seat();
                    }
                    if binding.action == 200 {
                        self.gameplay_input.left = pressed;
                    } else {
                        self.gameplay_input.right = pressed;
                    }
                }
                202 => {
                    self.gameplay_input.up =
                        pressed && !self.gameplay_input.suppress_up_until_release;
                }
                203 => self.gameplay_input.down = pressed,
                _ => {}
            },
            6 if pressed && !repeat => {
                self.send_face_expression(binding.action);
            }
            _ => {}
        }
        if pressed && !repeat && binding.kind == 4 {
            let dialog_window = match binding.action {
                0 | 45 => Some(DialogWindow::EquipmentInventory),
                1 => Some(DialogWindow::Inventory),
                2 => Some(DialogWindow::Status),
                3 => Some(DialogWindow::SkillBook),
                4 => Some(DialogWindow::Buddy),
                5 => Some(DialogWindow::WorldMap),
                8 => Some(DialogWindow::QuestLog),
                9 => Some(DialogWindow::KeyConfig),
                11 => Some(DialogWindow::Whisper),
                17 => Some(DialogWindow::Guild),
                19 => Some(DialogWindow::Party),
                22 => Some(DialogWindow::MonsterBook),
                25 => Some(DialogWindow::ChannelSwitch),
                26 | 42 => Some(DialogWindow::Family),
                28 => Some(DialogWindow::Settings),
                32 => Some(DialogWindow::EventList),
                43 => Some(DialogWindow::GuildBbs),
                44 => Some(DialogWindow::Alliance),
                _ => None,
            };
            if let Some(window) = dialog_window {
                self.raise_dialog_window_if_open(window);
            }
        }
        if pressed && !repeat && binding.kind == 4 && self.chat_input_focused {
            self.gameplay_input = GameplayInput::default();
        }
        true
    }

    pub(super) fn handle_key_config_key(&mut self, key: PhysicalKey, repeat: bool) -> bool {
        if repeat {
            return true;
        }
        if self.quickslot_key_capture.is_some() {
            match key {
                PhysicalKey::Code(KeyCode::Escape | KeyCode::Backspace) => {
                    self.quickslot_key_capture = None;
                }
                _ => {
                    if let Some(maple_key) = maple_key_from_physical(key) {
                        self.assign_quickslot_key_capture(maple_key);
                    }
                }
            }
        } else if let Some(row) = self.key_config_capture {
            match key {
                PhysicalKey::Code(KeyCode::Escape) => self.key_config_capture = None,
                PhysicalKey::Code(KeyCode::Backspace) => {
                    self.key_config_capture = None;
                    self.clear_key_config_binding(row);
                }
                _ => {
                    if let Some(maple_key) = maple_key_from_physical(key) {
                        self.assign_key_config_capture(maple_key);
                    }
                }
            }
        } else {
            match key {
                PhysicalKey::Code(KeyCode::Escape | KeyCode::Enter | KeyCode::NumpadEnter) => {
                    self.close_key_config(true)
                }
                PhysicalKey::Code(KeyCode::F12) => self.begin_quickslot_key_capture(0),
                PhysicalKey::Code(KeyCode::Digit1) => self.capture_key_config_tray_action(0),
                PhysicalKey::Code(KeyCode::Digit2) => self.capture_key_config_tray_action(1),
                PhysicalKey::Code(KeyCode::Digit3) => self.capture_key_config_tray_action(2),
                PhysicalKey::Code(KeyCode::Digit4) => self.capture_key_config_tray_action(3),
                PhysicalKey::Code(KeyCode::Digit5) => self.capture_key_config_tray_action(4),
                PhysicalKey::Code(KeyCode::Digit6) => self.capture_key_config_tray_action(5),
                PhysicalKey::Code(KeyCode::Digit7) => self.capture_key_config_tray_action(6),
                PhysicalKey::Code(KeyCode::Digit8) => self.capture_key_config_tray_action(7),
                PhysicalKey::Code(KeyCode::ArrowUp) => self.scroll_key_config(-1),
                PhysicalKey::Code(KeyCode::ArrowDown) => self.scroll_key_config(1),
                PhysicalKey::Code(KeyCode::PageUp) => {
                    self.scroll_key_config(-(KEY_CONFIG_VISIBLE_ROWS as isize))
                }
                PhysicalKey::Code(KeyCode::PageDown) => {
                    self.scroll_key_config(KEY_CONFIG_VISIBLE_ROWS as isize)
                }
                _ => {}
            }
        }
        self.refresh_key_config_texture();
        true
    }

    pub(super) fn is_menu_binding(&self, key: PhysicalKey, action: i32) -> bool {
        gameplay_key_binding(self.server_keymap.as_deref(), key)
            .is_some_and(|binding| binding.kind == 4 && binding.action == action)
    }

    pub(super) fn release_gameplay_key(&mut self, key: PhysicalKey) {
        self.gameplay_input.release_key(key);
    }

    pub(super) fn set_gameplay_key(
        &mut self,
        key: PhysicalKey,
        state: ElementState,
        repeat: bool,
    ) -> bool {
        if self.quit_confirmation {
            if state == ElementState::Pressed && !repeat {
                match key {
                    PhysicalKey::Code(KeyCode::Escape) => {
                        self.quit_confirmation = false;
                    }
                    PhysicalKey::Code(KeyCode::Enter | KeyCode::NumpadEnter) => {
                        self.quit_requested = true;
                    }
                    _ => {}
                }
            }
            return true;
        }
        if self.status_auto_confirmation {
            if state == ElementState::Pressed && !repeat {
                match key {
                    PhysicalKey::Code(KeyCode::Escape) => {
                        self.resolve_status_auto_allocate(false);
                    }
                    PhysicalKey::Code(KeyCode::Enter | KeyCode::NumpadEnter) => {
                        self.resolve_status_auto_allocate(true);
                    }
                    _ => {}
                }
            }
            return true;
        }
        if self.current_field.is_none() || self.map_scene.is_none() {
            return false;
        }
        if self.show_key_config {
            if state == ElementState::Pressed {
                return self.handle_key_config_key(key, repeat);
            }
            return true;
        }
        if self.show_settings {
            return true;
        }
        if self.show_status && state == ElementState::Pressed && !repeat {
            if self.is_menu_binding(key, 2) {
                self.show_status = false;
                return true;
            }
            match key {
                PhysicalKey::Code(KeyCode::Escape) => {
                    self.show_status = false;
                    return true;
                }
                _ => {}
            }
        }
        let pressed = state == ElementState::Pressed;
        if !pressed {
            return true;
        }
        if self.handle_messenger_key(key, state, repeat) {
            return true;
        }
        if self.channel_switch_open {
            if pressed && !repeat {
                match key {
                    PhysicalKey::Code(KeyCode::Escape) => self.close_channel_switch(),
                    PhysicalKey::Code(KeyCode::ArrowLeft) => {
                        self.move_channel_switch_selection(-1, 0)
                    }
                    PhysicalKey::Code(KeyCode::ArrowRight) => {
                        self.move_channel_switch_selection(1, 0)
                    }
                    PhysicalKey::Code(KeyCode::ArrowUp) => {
                        self.move_channel_switch_selection(0, -1)
                    }
                    PhysicalKey::Code(KeyCode::ArrowDown) => {
                        self.move_channel_switch_selection(0, 1)
                    }
                    PhysicalKey::Code(KeyCode::Enter | KeyCode::NumpadEnter) => {
                        self.request_channel_switch()
                    }
                    _ => {}
                }
                if let Some(window) = self.window.as_ref() {
                    window.request_redraw();
                }
            }
            return true;
        }
        if self.npc_dialogue.is_some() {
            return false;
        }
        if self.show_skill_book
            && pressed
            && !repeat
            && matches!(key, PhysicalKey::Code(KeyCode::Escape))
        {
            self.close_skill_book();
            self.skill_book_texture = None;
            return true;
        }
        if self.monster_book.open {
            if pressed
                && !repeat
                && (matches!(key, PhysicalKey::Code(KeyCode::Escape))
                    || self.is_menu_binding(key, 22))
            {
                self.monster_book.open = false;
                self.monster_book.texture = None;
                self.monster_book.clear_selected_card();
                self.monster_book_animation_texture = None;
            }
            return true;
        }
        if self.party_search.is_some() {
            if pressed && !repeat && matches!(key, PhysicalKey::Code(KeyCode::Escape)) {
                self.party_search = None;
                self.party_search_texture = None;
                self.party_search_actions.clear();
            }
            return true;
        }
        if self.world_map.open
            && pressed
            && !repeat
            && matches!(key, PhysicalKey::Code(KeyCode::Escape))
        {
            self.escape_world_map();
            return true;
        }
        if self.show_quest_log
            && !self.is_menu_binding(key, 8)
            && matches!(
                key,
                PhysicalKey::Code(KeyCode::Escape | KeyCode::ArrowLeft | KeyCode::ArrowRight)
            )
        {
            if pressed && !repeat {
                match key {
                    PhysicalKey::Code(KeyCode::Escape) => {
                        self.show_quest_log = false;
                        self.quest_forfeit_confirmation = None;
                    }
                    PhysicalKey::Code(KeyCode::ArrowLeft) => {
                        self.change_selected_quest_reward(-1);
                    }
                    PhysicalKey::Code(KeyCode::ArrowRight) => {
                        self.change_selected_quest_reward(1);
                    }
                    _ => {}
                }
            }
            return true;
        }
        if self.cash_shop.is_some() {
            if self.handle_cash_shop_preview_key(key, state, repeat) {
                return true;
            }
            if pressed && !repeat {
                match key {
                    PhysicalKey::Code(KeyCode::Escape) => {
                        let modal = self.cash_shop.as_ref().map_or(0, |shop| {
                            if shop.confirmation {
                                1
                            } else if shop.coupon_open {
                                2
                            } else {
                                0
                            }
                        });
                        if let Some(shop) = self.cash_shop.as_mut() {
                            match modal {
                                1 => {
                                    shop.confirmation = false;
                                    shop.expand_slots = None;
                                }
                                2 => {
                                    shop.coupon_open = false;
                                    shop.coupon_focused = false;
                                }
                                _ => {}
                            }
                        }
                        if modal == 0 {
                            self.exit_cash_shop();
                        }
                        self.refresh_cash_shop_texture();
                    }
                    PhysicalKey::Code(KeyCode::Enter | KeyCode::NumpadEnter) => {
                        let (confirming, coupon_focused) =
                            self.cash_shop.as_ref().map_or((false, false), |shop| {
                                (shop.confirmation, shop.coupon_focused)
                            });
                        if confirming {
                            self.buy_selected_cash_item();
                        } else if coupon_focused {
                            self.redeem_cash_shop_coupon();
                        } else if let Some(shop) = self.cash_shop.as_mut() {
                            shop.search_focused = false;
                            self.refresh_cash_shop_texture();
                        }
                    }
                    PhysicalKey::Code(KeyCode::Backspace) => {
                        if let Some(shop) = self.cash_shop.as_mut() {
                            if shop.search_focused {
                                shop.query.pop();
                                shop.page = 0;
                            } else if shop.coupon_focused {
                                shop.coupon_code.pop();
                            }
                        }
                        self.refresh_cash_shop_texture();
                    }
                    _ => {}
                }
            }
            return true;
        }
        if !matches!(key, PhysicalKey::Code(KeyCode::Escape))
            && let Some(binding) = gameplay_key_binding(self.server_keymap.as_deref(), key)
            && binding.kind != 0
        {
            if pressed
                && !repeat
                && (binding.kind == 5 && matches!(binding.action, 50 | 51 | 52 | 200..=203)
                    || binding.kind == 1
                        && self
                            .skill_ui_entry_by_id(binding.action)
                            .is_some_and(|skill| skill.attack))
            {
                self.gameplay_input.held_bindings.insert(key, binding);
            }
            return self.apply_keymap_binding(state, repeat, binding);
        }
        if !matches!(
            key,
            PhysicalKey::Code(KeyCode::Escape | KeyCode::Enter | KeyCode::NumpadEnter)
        ) {
            let action = match key {
                PhysicalKey::Code(KeyCode::ArrowLeft) => Some(200),
                PhysicalKey::Code(KeyCode::ArrowRight) => Some(201),
                PhysicalKey::Code(KeyCode::ArrowUp) => Some(202),
                PhysicalKey::Code(KeyCode::ArrowDown) => Some(203),
                _ => None,
            };
            if let Some(action) = action {
                let binding = openstory_protocol::KeyBinding { kind: 5, action };
                if pressed {
                    self.gameplay_input.held_bindings.insert(key, binding);
                }
                self.apply_keymap_binding(state, repeat, binding);
            }
            return true;
        }
        if pressed && !repeat && matches!(key, PhysicalKey::Code(KeyCode::Escape)) {
            if self.show_skill_book {
                self.close_skill_book();
            } else if self.show_family_tree {
                self.show_family_tree = false;
                self.refresh_family_tree_texture();
            } else if self.show_family_panel {
                self.show_family_panel = false;
            } else if self.show_alliance_panel {
                self.show_alliance_panel = false;
            } else if self.show_guild_panel {
                self.show_guild_panel = false;
                self.guild_panel_mode = GuildPanelMode::Overview;
            } else if self.show_party_panel {
                self.show_party_panel = false;
            } else if self.show_buddy_panel {
                self.show_buddy_panel = false;
            } else if self.show_equipment_inventory {
                self.toggle_equipment_inventory();
            } else if self.show_inventory {
                if self.pending_scroll_slot.take().is_some() {
                    self.refresh_inventory_texture();
                } else {
                    self.show_inventory = false;
                    self.inventory_drag_source = None;
                    self.inventory_hover_slot = None;
                }
            } else {
                self.toggle_game_menu();
            }
            return true;
        }
        false
    }

    pub(super) fn replace_scene(&mut self, mut scene: LoginSceneAssets) -> Result<(), String> {
        if scene.map_scene.is_none() {
            offset_login_scene(&mut scene, self.viewport_center_offset_x());
        }
        let local_name_label_index = append_scene_local_name_tag(
            &mut scene.sprites,
            scene.map_scene.is_some(),
            self.active_character.as_ref(),
            &self.font,
            &self.ui_archive,
            &self.character_archive,
        );
        let renderer = self
            .renderer
            .as_ref()
            .ok_or_else(|| "graphics are not ready to change screens".to_owned())?;
        let (textures, draws, texture_indices) = upload_scene_sprites(renderer, &scene.sprites)?;
        self.finish_scene_replacement(
            scene,
            local_name_label_index,
            textures,
            draws,
            texture_indices,
        )
    }

    pub(super) fn replace_scene_with_uploaded(
        &mut self,
        scene: LoginSceneAssets,
        local_name_label_index: Option<usize>,
        textures: Vec<GpuTexture>,
        texture_indices: HashMap<String, usize>,
    ) -> Result<(), String> {
        let draws = scene
            .sprites
            .iter()
            .map(|sprite| {
                let texture_index = texture_indices
                    .get(&sprite.texture_key)
                    .copied()
                    .expect("scene texture was indexed before upload");
                (texture_index, sprite.rect)
            })
            .collect();
        self.finish_scene_replacement(
            scene,
            local_name_label_index,
            textures,
            draws,
            texture_indices,
        )
    }

    fn finish_scene_replacement(
        &mut self,
        scene: LoginSceneAssets,
        local_name_label_index: Option<usize>,
        textures: Vec<GpuTexture>,
        mut draws: Vec<(usize, SpriteRect)>,
        texture_indices: HashMap<String, usize>,
    ) -> Result<(), String> {
        let LoginSceneAssets {
            sprites: _,
            actions,
            map_scene,
            animated_art,
            login_buttons,
            save_id_indicator_draws,
        } = scene;
        let mut map_scene = map_scene.map(|scene| MapSceneRuntime::new(scene, &mut draws));
        if let Some(scene) = map_scene.as_mut() {
            if let Some(previous) = self.map_scene.as_ref() {
                scene.set_facing(previous.facing_right, &mut draws);
            }
            scene.minimap_presentation = self.minimap_presentation;
            scene.local_name_label_draw_index = local_name_label_index;
            scene.local_name_label =
                local_name_label_index.and_then(|index| draws.get(index).copied());
            scene.energy = self.session_energy;
            scene.gm_account = self.gm_account;
            scene.gm_hidden = self.gm_hidden;
            scene
                .mark_npcs_scriptable(&self.scriptable_npc_ids.iter().copied().collect::<Vec<_>>());
        }
        self.sprite_textures = textures;
        self.texture_indices = texture_indices;
        // Quit dialog draws index the scene's texture table, which has just been replaced.
        self.quit_confirmation_draws.clear();
        self.quit_confirmation_buttons = [None; 2];
        if self.quit_confirmation {
            self.quit_confirmation = false;
            self.open_quit_confirmation();
        }
        self.remote_art_cache.clear();
        // Runtime frame caches contain indices into the sprite table above.
        // Replacing the scene rebuilds that table, so cached frames must be
        // discarded before they can resolve to unrelated textures.
        self.projectile_frames_cache.clear();
        self.item_use_effect_cache.clear();
        self.item_aura_frames_cache.clear();
        self.summon_frames_cache.clear();
        self.dragon_frames_cache.clear();
        self.pet_frames_cache.clear();
        self.pet_equipment_frames_cache.clear();
        self.pet_interaction_frames_cache.clear();
        self.skill_projectile_cache.clear();
        self.skill_effect_cache.clear();
        self.skill_point_effect_cache.clear();
        self.mob_disease_effect_cache.clear();
        self.character_effect_cache.clear();
        self.field_effect_cache.clear();
        self.skill_hit_effect_cache.clear();
        self.face_expression_cache.clear();
        self.teleport_effect_frames = None;
        self.npc_dialogue = None;
        self.pending_scripted_quest_end = None;
        self.rps_game = None;
        self.inventory_drag_source = None;
        self.inventory_hover_slot = None;
        self.inventory_drop_prompt = None;
        self.inventory_drop_prompt_texture = None;
        self.death_notice = false;
        self.death_respawn_pending = false;
        self.death_notice_texture = None;
        self.pending_scroll_slot = None;
        self.pending_skill_hit_sounds.clear();
        self.pending_mob_hit_sounds.clear();
        self.sprite_draws = draws;
        self.login_actions = actions;
        let map_changed = self.map_scene.as_ref().map(|scene| scene.map_id)
            != map_scene.as_ref().map(|scene| scene.map_id);
        self.map_scene = map_scene;
        self.minimap_search.scene_replaced(map_changed);
        self.event_list_open = false;
        self.event_list_texture = None;
        self.event_list.clear();
        self.event_list_received = false;
        self.event_list_offset = 0;
        self.event_list_selected = None;
        self.event_list_peak_durations.clear();
        self.local_chalkboard_texture = None;
        self.remote_chalkboard_textures.clear();
        if self.map_scene.is_none() {
            self.clear_boss_hp_gauge();
        }
        let defer_map_ui_refresh =
            self.map_loading_started_at.is_some() && self.map_scene.is_some();
        if let Some(look) = self
            .active_character
            .as_ref()
            .map(|character| character.look.clone())
            && !defer_map_ui_refresh
        {
            self.refresh_local_mount(&look);
        }
        self.save_id_indicator_draws = save_id_indicator_draws;
        let (login_animations, login_animation_draw_indices, active_login_animation_draw_indices) =
            prepare_map_art_animations(animated_art);
        self.login_animations = login_animations;
        self.login_animation_draw_indices = login_animation_draw_indices;
        self.active_login_animation_draw_indices = active_login_animation_draw_indices;
        let (login_buttons, login_button_draw_indices, active_login_button_draw_indices) =
            prepare_login_buttons(login_buttons);
        self.login_buttons = login_buttons;
        self.login_button_draw_indices = login_button_draw_indices;
        self.active_login_button_draw_indices = active_login_button_draw_indices;
        self.focused_login_button = None;
        self.refresh_field_texture(self.focused_field);
        self.hovered_login_button = None;
        self.pressed_login_button = None;
        self.refresh_login_button_visuals();
        self.refresh_save_id_indicator();
        self.local_speech_texture = None;
        self.remote_speech_textures.clear();
        self.local_chalkboard_texture = None;
        self.remote_chalkboard_textures.clear();
        self.pet_speech_textures.clear();
        if self.map_scene.is_some() {
            if !defer_map_ui_refresh {
                self.refresh_map_hud();
            }
        } else {
            self.map_hud_texture = None;
        }
        if !defer_map_ui_refresh {
            self.refresh_minimap_texture();
        }
        if self.map_scene.is_none() {
            self.current_field = None;
            self.clear_clock();
            self.gameplay_input = GameplayInput::default();
            self.show_game_menu = false;
        }
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
        Ok(())
    }
}

fn effective_ground_traction(field_traction: f64, anti_slip: bool) -> f64 {
    if anti_slip {
        field_traction.max(1.0)
    } else {
        field_traction
    }
}

fn equipped_shoes_prevent_slipping(
    inventory: Option<&openstory_protocol::InventorySnapshot>,
    archive: &NxArchive,
    cache: &mut HashMap<i32, bool>,
) -> bool {
    let Some(shoes) = inventory.and_then(|inventory| {
        inventory.items.iter().find(|item| {
            item.inventory_type == openstory_protocol::InventoryType::Equipped && item.slot == 7
        })
    }) else {
        return false;
    };
    if shoes.flags & 0x02 != 0 {
        return true;
    }
    *cache.entry(shoes.item_id).or_insert_with(|| {
        archive
            .root()
            .resolve(&format!("Shoes/{:08}.img/info", shoes.item_id))
            .ok()
            .flatten()
            .and_then(|info| integer_property(&info, "fs"))
            .is_some_and(|value| value > 0)
    })
}

fn auto_potion_needed(current: u16, maximum: u16, warning_threshold: u8) -> bool {
    let threshold = warning_threshold.saturating_add(10).clamp(50, 100);
    maximum > 0
        && current < maximum
        && u32::from(current) * 100 <= u32::from(maximum) * u32::from(threshold)
}

#[cfg(test)]
mod auto_potion_tests {
    use super::super::settings::GameplaySettings;
    use super::auto_potion_needed;

    #[test]
    fn triggers_before_configured_hp_and_mp_warnings() {
        let settings = GameplaySettings {
            hp_warning: 50,
            mp_warning: 70,
            ..GameplaySettings::default()
        };
        assert!(auto_potion_needed(60, 100, settings.hp_warning));
        assert!(settings.hp_warning_opacity(60, 100).is_none());
        assert!(!auto_potion_needed(61, 100, settings.hp_warning));
        assert!(auto_potion_needed(80, 100, settings.mp_warning));
        assert!(settings.mp_warning_opacity(80, 100).is_none());
        assert!(!auto_potion_needed(81, 100, settings.mp_warning));
    }

    #[test]
    fn handles_disabled_or_extreme_warnings_and_buffed_maxima() {
        assert!(auto_potion_needed(50, 100, 0));
        assert!(!auto_potion_needed(51, 100, 0));
        assert!(!auto_potion_needed(100, 100, 100));
        assert!(auto_potion_needed(99, 100, 100));
        assert!(!auto_potion_needed(0, 0, 50));
        assert!(!auto_potion_needed(80, 100, 50));
        assert!(auto_potion_needed(80, 150, 50));
    }
}

fn offset_login_scene(scene: &mut LoginSceneAssets, offset_x: f32) {
    if offset_x == 0.0 {
        return;
    }
    for sprite in &mut scene.sprites {
        sprite.rect.x += offset_x;
    }
    for action in &mut scene.actions {
        action.rect.x += offset_x;
    }
    for button in &mut scene.login_buttons {
        button.hit_rect.x += offset_x;
    }
    if let Some((_, unchecked, _, checked)) = scene.save_id_indicator_draws.as_mut() {
        unchecked.x += offset_x;
        checked.x += offset_x;
    }
}

fn projectile_range_extension(
    skill_archive: &NxArchive,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
    weapon_type: i32,
) -> i16 {
    let skill_ids: &[i32] = match weapon_type {
        145 | 146 => &[3_000_002, 13_000_001], // Eye of Amazon
        147 => &[4_000_001, 14_000_001],       // Keen Eyes
        _ => return 0,
    };
    skill_ids
        .iter()
        .filter_map(|skill_id| {
            let level = skills.get(skill_id)?.level;
            if level <= 0 {
                return None;
            }
            let skill_path = format!("{:03}.img/skill/{skill_id:07}", skill_id / 10_000);
            let skill = skill_archive.root().resolve(&skill_path).ok()??;
            let level = skill
                .child("level")
                .ok()??
                .child(&level.to_string())
                .ok()??;
            integer_property(&level, "range")
                .filter(|range| *range > 0)
                .map(|range| range.clamp(0, i64::from(i16::MAX)) as i16)
        })
        .max()
        .unwrap_or(0)
}

#[cfg(test)]
mod traction_tests {
    use super::*;
    use std::path::Path;

    #[test]
    #[ignore = "requires OPENSTORY_DATA_DIR"]
    fn icy_maps_and_snowshoes_apply_their_asset_traction() {
        let data_dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
        let maps = NxArchive::open(Path::new(&data_dir).join("Map.nx")).unwrap();
        let characters = NxArchive::open(Path::new(&data_dir).join("Character.nx")).unwrap();
        let map = |path| maps.root().resolve(path).unwrap().unwrap();
        let ice = map_field_traction(&map("Map/Map2/211000000.img")).unwrap();
        let normal = map_field_traction(&map("Map/Map1/100000000.img")).unwrap();
        assert!((ice - 0.2).abs() < 0.0001);
        assert_eq!(normal, 1.0);
        let mut inventory = openstory_protocol::InventorySnapshot::default();
        let mut cache = HashMap::new();
        let mut shoes = openstory_protocol::InventoryItem {
            inventory_type: openstory_protocol::InventoryType::Equipped,
            slot: 7,
            item_id: 1_072_168,
            ..Default::default()
        };
        inventory.items.push(shoes.clone());
        let protected = equipped_shoes_prevent_slipping(Some(&inventory), &characters, &mut cache);
        assert!(protected);
        assert_eq!(effective_ground_traction(ice, protected), 1.0);
        shoes.item_id = 1_070_000;
        inventory.items[0] = shoes.clone();
        assert!(!equipped_shoes_prevent_slipping(
            Some(&inventory),
            &characters,
            &mut cache
        ));
        shoes.flags = 0x02;
        inventory.items[0] = shoes;
        assert!(equipped_shoes_prevent_slipping(
            Some(&inventory),
            &characters,
            &mut cache
        ));
        inventory.items.clear();
        assert!(!equipped_shoes_prevent_slipping(
            Some(&inventory),
            &characters,
            &mut cache
        ));
        assert_eq!(effective_ground_traction(ice, false), ice);
        assert_eq!(effective_ground_traction(normal, false), normal);
    }
}
