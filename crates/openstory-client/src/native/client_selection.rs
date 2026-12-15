use super::*;

fn ability_only_stat_changes(changes: &[openstory_protocol::CharacterStatChange]) -> bool {
    use openstory_protocol::CharacterStatChange as Change;
    !changes.is_empty()
        && changes.iter().all(|change| {
            matches!(
                change,
                Change::Strength(_)
                    | Change::Dexterity(_)
                    | Change::Intelligence(_)
                    | Change::Luck(_)
                    | Change::AbilityPoints(_)
            )
        })
}

#[cfg(test)]
mod ability_update_tests {
    use super::ability_only_stat_changes;
    use openstory_protocol::CharacterStatChange as Change;

    #[test]
    fn only_ability_updates_can_share_a_refresh() {
        assert!(ability_only_stat_changes(&[
            Change::Strength(20),
            Change::AbilityPoints(10),
        ]));
        assert!(!ability_only_stat_changes(&[]));
        assert!(!ability_only_stat_changes(&[
            Change::AbilityPoints(10),
            Change::Hp(0),
        ]));
    }
}

impl ClientApp {
    pub(super) fn register_login_double_click(
        &mut self,
        target: Option<LoginDoubleClickTarget>,
    ) -> bool {
        const DOUBLE_CLICK_INTERVAL: Duration = Duration::from_millis(500);

        let Some(target) = target else {
            self.last_login_double_click = None;
            return false;
        };

        let now = Instant::now();
        if self.last_login_double_click.is_some_and(|(previous, at)| {
            previous == target && now.saturating_duration_since(at) <= DOUBLE_CLICK_INTERVAL
        }) {
            self.last_login_double_click = None;
            true
        } else {
            self.last_login_double_click = Some((target, now));
            false
        }
    }

    pub(super) fn show_world_selection(&mut self, worlds: Vec<openstory_protocol::WorldInfo>) {
        self.worlds = worlds;
        self.selected_world = self
            .preferred_world
            .filter(|id| {
                self.worlds
                    .iter()
                    .any(|world| world.id == *id && !world.channels.is_empty())
            })
            .or_else(|| {
                self.worlds
                    .iter()
                    .find(|world| !world.channels.is_empty())
                    .map(|world| world.id)
            });
        self.selected_channel = 0;
        self.show_login_fields = false;
        self.refresh_world_scene();
    }

    pub(super) fn refresh_world_scene(&mut self) {
        let scene = load_world_selection_scene(
            &self.map_archive,
            &self.legacy_ui_archive,
            &self.worlds,
            self.selected_world,
            self.selected_channel,
            &mut self.login_backdrops,
        );
        match scene.and_then(|scene| self.replace_scene(scene)) {
            Ok(()) => {}
            Err(error) => eprintln!("OpenStory: could not display world selection: {error}"),
        }
    }

    pub(super) fn return_to_login(&mut self) {
        let scene = load_login_scene(
            &self.map_archive,
            &self.legacy_ui_archive,
            &mut self.login_backdrops,
        );
        match scene.and_then(|scene| self.replace_scene(scene)) {
            Ok(()) => {
                self.character_list = None;
                self.character_selection_status = None;
                self.character_creation = None;
                self.show_login_fields = true;
                self.focused_field = LoginField::Account;
                self.reset_login_caret();
                self.refresh_field_texture(LoginField::Account);
                self.refresh_field_texture(LoginField::Password);
            }
            Err(error) => eprintln!("OpenStory: could not return to login: {error}"),
        }
    }

    pub(super) fn select_world(&mut self, world_id: u8) {
        if self
            .worlds
            .iter()
            .any(|world| world.id == world_id && !world.channels.is_empty())
            && self.selected_world != Some(world_id)
        {
            self.selected_world = Some(world_id);
            self.selected_channel = 0;
            self.refresh_world_scene();
        }
    }

    pub(super) fn select_channel(&mut self, channel_id: u8) {
        let Some(world) = self
            .selected_world
            .and_then(|id| self.worlds.iter().find(|world| world.id == id))
        else {
            return;
        };
        if usize::from(channel_id) < world.channels.len() && self.selected_channel != channel_id {
            self.selected_channel = channel_id;
            self.refresh_world_scene();
        }
    }

    pub(super) fn change_character_page(&mut self, direction: i8) {
        let Some(characters) = self.character_list.as_ref() else {
            return;
        };
        let character_count = characters.characters.len();
        let page_count = character_count.div_ceil(CHARACTER_PAGE_SIZE);
        if page_count <= 1 {
            return;
        }
        self.character_page = if direction < 0 {
            if self.character_page == 0 {
                page_count - 1
            } else {
                self.character_page - 1
            }
        } else if self.character_page + 1 == page_count {
            0
        } else {
            self.character_page + 1
        };
        let page_start = self.character_page * CHARACTER_PAGE_SIZE;
        self.selected_character_index = if direction < 0 {
            (page_start + CHARACTER_PAGE_SIZE).min(character_count) - 1
        } else {
            page_start
        };
        self.refresh_character_scene();
    }

    pub(super) fn focus_character(&mut self, index: usize) {
        let Some(characters) = self.character_list.as_ref() else {
            return;
        };
        if index >= characters.characters.len() {
            return;
        }
        self.selected_character_index = index;
        self.character_page = index / CHARACTER_PAGE_SIZE;
        self.refresh_character_scene();
    }

    pub(super) fn click_character_slot(&mut self, index: usize) {
        self.focus_character(index);
    }

    pub(super) fn character_action_enabled(&self, action: usize) -> bool {
        let Some(characters) = self.character_list.as_ref() else {
            return false;
        };
        match action {
            0 | 2 => self.selected_character_index < characters.characters.len(),
            1 => {
                characters.characters.len() < usize::try_from(characters.slots.max(0)).unwrap_or(0)
                    && characters.characters.len() < 64
            }
            _ => false,
        }
    }

    pub(super) fn advance_character_action_focus(&mut self) {
        let enabled = (0..3)
            .filter(|action| self.character_action_enabled(*action))
            .collect::<Vec<_>>();
        let next = self
            .character_action_focus
            .and_then(|current| enabled.iter().position(|action| *action == current))
            .map_or(0, |index| index + 1);
        self.character_action_focus = enabled.get(next).copied();
        self.refresh_character_scene();
    }

    pub(super) fn activate_focused_character_action(&mut self) {
        let Some(action) = self.character_action_focus else {
            self.select_character(self.selected_character_index);
            return;
        };
        if !self.character_action_enabled(action) {
            return;
        }
        match action {
            0 => self.select_character(self.selected_character_index),
            1 => self.begin_character_creation(),
            2 => self.request_character_deletion(self.selected_character_index),
            _ => {}
        }
    }

    pub(super) fn click_character_selection(&mut self, cursor: Point) -> bool {
        if self.character_list.is_none()
            || self.character_creation.is_some()
            || self.character_delete_confirmation.is_some()
            || self.show_login_fields
            || self.current_field.is_some()
        {
            return false;
        }

        let action = self
            .login_actions
            .iter()
            .rev()
            .find(|hit| rect_contains(hit.rect, cursor))
            .map(|hit| hit.action);
        let double_click_target = match action {
            Some(LoginAction::HighlightCharacter(index)) => {
                Some(LoginDoubleClickTarget::Character(index))
            }
            _ => None,
        };
        let is_double_click = self.register_login_double_click(double_click_target);
        if is_double_click
            && let Some(LoginDoubleClickTarget::Character(index)) = double_click_target
        {
            self.audio
                .play_ui_sound(&self.sound_archive, "UI.img/BtMouseClick");
            self.select_character(index);
            if let Some(window) = self.window.as_ref() {
                window.request_redraw();
            }
            return true;
        }
        if let Some(action) = action {
            self.audio
                .play_ui_sound(&self.sound_archive, "UI.img/BtMouseClick");
            match action {
                LoginAction::HighlightCharacter(index) => self.click_character_slot(index),
                // The action region is rebuilt after every selection change. Read the
                // current index here as well so a stale draw cannot send the old one.
                LoginAction::SelectCharacter(_) => {
                    self.select_character(self.selected_character_index)
                }
                LoginAction::DeleteCharacter(index) => self.request_character_deletion(index),
                LoginAction::PreviousCharacterPage => self.change_character_page(-1),
                LoginAction::NextCharacterPage => self.change_character_page(1),
                LoginAction::BeginCharacterCreation => self.begin_character_creation(),
                LoginAction::ReturnToWorld => {
                    self.character_list = None;
                    self.character_selection_status = None;
                    self.refresh_world_scene();
                    self.show_login_fields = false;
                }
                _ => {}
            }
        }
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
        // Character selection is a top-level screen. Do not let an unrelated
        // gameplay panel consume clicks while this screen is active.
        true
    }

    pub(super) fn move_character_selection(&mut self, direction: isize) {
        let Some(character_count) = self
            .character_list
            .as_ref()
            .map(|characters| characters.characters.len())
        else {
            return;
        };
        if character_count == 0 {
            return;
        }
        let index = self
            .selected_character_index
            .saturating_add_signed(direction)
            .min(character_count - 1);
        self.focus_character(index);
    }

    pub(super) fn request_characters(&self) {
        let (Some(session), Some(world_id)) = (self.session.as_ref(), self.selected_world) else {
            return;
        };
        if let Err(error) = session.send_packet(openstory_protocol::request_characters(
            world_id,
            self.selected_channel,
        )) {
            eprintln!("OpenStory: could not request characters: {error}");
        }
    }

    pub(super) fn return_to_character_select(&mut self) {
        if !self.channel_connected {
            eprintln!(
                "OpenStory: cannot return to character selection without a channel connection"
            );
            return;
        }
        self.reconnect_for_character_select();
    }

    pub(super) fn reconnect_for_character_select(&mut self) {
        let login = self.login_packet().or_else(|_| configured_login_packet());
        self.session = None;
        self.login_server_connected = false;
        self.channel_connected = false;
        self.server_ui_disabled = false;
        self.active_character = None;
        self.taming_mount_stats = None;
        self.inventory = None;
        self.marked_inventory_items.clear();
        self.inventory_pending_move = None;
        self.session_energy = None;
        self.gm_account = false;
        self.gm_hidden = false;
        self.mts_open = false;
        self.mts_open_snapshot = None;
        self.mts_balances = None;
        self.auto_buff_skills.clear();
        self.auto_buff_skill_entries.clear();
        self.auto_buff_retry_at.clear();
        self.channel_switch_open = false;
        self.return_to_login();
        self.pending_relog_to_character_select = login.is_ok() && self.selected_world.is_some();
        self.relog_retry = None;
        self.pending_login_packet = login.ok();
        self.session = Some(session::connect(self.server_address.clone()));
    }

    pub(super) fn show_character_selection(
        &mut self,
        characters: openstory_protocol::CharacterList,
    ) {
        self.character_creation = None;
        self.character_page = 0;
        self.selected_character_index = 0;
        self.character_action_focus = None;
        self.character_selection_status = None;
        self.character_list = Some(characters);
        self.show_login_fields = false;
        self.refresh_character_scene();
    }

    pub(super) fn begin_character_creation(&mut self) {
        const EXPLORER_CREATION_JOB: u16 = 1;
        let job = EXPLORER_CREATION_JOB;
        let creation = match load_character_creation_options(&self.etc_archive, job, false) {
            Ok(options) => CharacterCreationState::customize(job, options),
            Err(error) => {
                eprintln!("OpenStory: could not load character creation options: {error}");
                self.show_server_notice_popup("Character appearance data could not be loaded.");
                return;
            }
        };
        self.character_creation = Some(creation);
        self.reset_login_caret();
        self.refresh_character_creation_scene();
    }

    pub(super) fn refresh_character_creation_scene(&mut self) {
        let Some(creation) = self.character_creation.as_ref() else {
            return;
        };
        let scene = load_character_customization_scene(
            &self.map_archive,
            &self.legacy_ui_archive,
            &self.character_archive,
            &self.string_archive,
            &mut self.item_name_cache,
            self.login_caret_visible,
            creation,
            &self.font,
            self.selected_world
                .and_then(|id| self.worlds.iter().find(|world| world.id == id))
                .map(|world| (world.name.as_str(), self.selected_channel)),
            &mut self.login_backdrops,
        );
        match scene.and_then(|scene| self.replace_scene(scene)) {
            Ok(()) => self.show_login_fields = false,
            Err(error) => eprintln!("OpenStory: could not display character creation: {error}"),
        }
    }

    pub(super) fn cancel_character_creation(&mut self) {
        if self
            .character_creation
            .as_ref()
            .is_some_and(|creation| creation.awaiting_name || creation.awaiting_create)
        {
            return;
        }
        self.character_creation = None;
        self.refresh_character_scene();
    }

    pub(super) fn focus_creation_name(&mut self) {
        if let Some(creation) = self.character_creation.as_mut() {
            if !creation.awaiting_name && !creation.awaiting_create {
                creation.name_focused = true;
                self.reset_login_caret();
            }
        }
        self.refresh_character_creation_scene();
    }

    pub(super) fn cycle_creation_option(&mut self, option: usize, direction: i8) {
        let Some(creation) = self.character_creation.as_mut() else {
            return;
        };
        if creation.awaiting_name || creation.awaiting_create || option >= creation.pools.len() {
            return;
        }
        let pool = &creation.pools[option];
        if pool.is_empty() {
            return;
        }
        let index = &mut creation.indices[option];
        *index = if direction < 0 {
            if *index == 0 {
                pool.len() - 1
            } else {
                *index - 1
            }
        } else {
            (*index + 1) % pool.len()
        };
        self.refresh_character_creation_scene();
    }

    pub(super) fn toggle_creation_gender(&mut self, female: bool) {
        let Some(job) = self
            .character_creation
            .as_ref()
            .filter(|creation| !creation.awaiting_name && !creation.awaiting_create)
            .map(|creation| creation.job)
        else {
            return;
        };
        match load_character_creation_options(&self.etc_archive, job, female) {
            Ok(options) => {
                if let Some(creation) = self.character_creation.as_mut() {
                    creation.female = female;
                    creation.pools = options;
                    creation.indices = [0; 8];
                }
                self.refresh_character_creation_scene();
            }
            Err(error) => {
                eprintln!("OpenStory: could not switch character gender: {error}");
                self.fail_character_creation("Could not load the selected appearance options.");
            }
        }
    }

    pub(super) fn check_creation_name(&mut self) {
        let Some(name) = self
            .character_creation
            .as_ref()
            .filter(|creation| !creation.awaiting_name && !creation.awaiting_create)
            .map(|creation| creation.name.trim().to_owned())
        else {
            return;
        };
        if let Some(creation) = self.character_creation.as_mut() {
            creation.name_available = false;
        }
        let name_length = name.chars().count();
        let validation_notice = if !(4..=12).contains(&name_length) || !name.is_ascii() {
            Some("Name must be 4–12 ASCII characters.")
        } else if creation_name_is_forbidden(&self.etc_archive, &name) {
            Some("That name is not allowed.")
        } else {
            None
        };
        if let Some(notice) = validation_notice {
            self.fail_character_creation(notice);
            return;
        }
        let packet = match openstory_protocol::request_character_name(&name) {
            Ok(packet) => packet,
            Err(error) => {
                eprintln!("OpenStory: could not encode name check: {error}");
                self.fail_character_creation("Could not check the name. Please try again.");
                return;
            }
        };
        let Some(session) = self.session.as_ref() else {
            self.fail_character_creation("Connect to a server before creating a character.");
            return;
        };
        match session.send_packet(packet) {
            Ok(()) => {
                if let Some(creation) = self.character_creation.as_mut() {
                    creation.awaiting_name = true;
                    creation.name_available = false;
                    creation.name_focused = false;
                }
            }
            Err(error) => {
                eprintln!("OpenStory: could not send name check: {error}");
                self.fail_character_creation("Could not check the name. Please try again.");
                return;
            }
        }
        self.refresh_character_creation_scene();
    }

    pub(super) fn handle_character_name_result(&mut self, packet: &[u8]) {
        let (name, used) = match openstory_protocol::parse_character_name_result(packet) {
            Ok(result) => result,
            Err(error) => {
                eprintln!("OpenStory: invalid character-name response: {error}");
                self.fail_character_creation("Invalid name-check response.");
                return;
            }
        };
        let Some(creation) = self.character_creation.as_ref() else {
            return;
        };
        if !creation.awaiting_name || !creation.name.trim().eq_ignore_ascii_case(&name) {
            eprintln!("OpenStory: ignored an unexpected character-name response");
            return;
        }
        if let Some(creation) = self.character_creation.as_mut() {
            creation.awaiting_name = false;
            creation.name_available = !used;
            creation.name_focused = true;
        }
        self.refresh_character_creation_scene();
        if used {
            self.show_server_notice_popup(CREATION_NAME_TAKEN);
        }
    }

    pub(super) fn submit_character_creation(&mut self) {
        if self.character_creation.as_ref().is_some_and(|creation| {
            !creation.name_available && !creation.awaiting_name && !creation.awaiting_create
        }) {
            self.fail_character_creation("Check that name before continuing.");
            return;
        }
        let (name, job, female, values) = {
            let Some(creation) = self.character_creation.as_ref() else {
                return;
            };
            if creation.awaiting_name || creation.awaiting_create {
                return;
            }
            let selected = |pool: usize| -> Option<i32> {
                let values = creation.pools.get(pool)?;
                values.get(*creation.indices.get(pool)?).copied()
            };
            (
                creation.name.trim().to_owned(),
                creation.job,
                creation.female,
                (
                    selected(0),
                    selected(1),
                    selected(2).and_then(|value| u8::try_from(value).ok()),
                    selected(3).and_then(|value| u8::try_from(value).ok()),
                    selected(4),
                    selected(5),
                    selected(6),
                    selected(7),
                ),
            )
        };
        let (
            Some(face),
            Some(hair),
            Some(hair_color),
            Some(skin),
            Some(top),
            Some(bottom),
            Some(shoes),
            Some(weapon),
        ) = values
        else {
            self.fail_character_creation("Selected appearance data is incomplete.");
            return;
        };
        let create_packet = openstory_protocol::create_character(
            &name, job, face, hair, hair_color, skin, top, bottom, shoes, weapon, female,
        );
        let Some(session) = self.session.as_ref() else {
            self.fail_character_creation("Server connection is unavailable.");
            return;
        };
        match create_packet {
            Err(error) => {
                eprintln!("OpenStory: could not encode character creation request: {error}");
                self.fail_character_creation("Could not prepare the character creation request.");
                return;
            }
            Ok(packet) => match session.send_packet(packet) {
                Ok(()) => {
                    if let Some(creation) = self.character_creation.as_mut() {
                        creation.awaiting_create = true;
                        creation.name_focused = false;
                    }
                }
                Err(error) => {
                    eprintln!("OpenStory: could not send character creation request: {error}");
                    self.fail_character_creation("Could not send the character creation request.");
                    return;
                }
            },
        }
        self.refresh_character_creation_scene();
    }

    pub(super) fn fail_character_creation(&mut self, message: &str) {
        let Some(creation) = self.character_creation.as_mut() else {
            return;
        };
        creation.awaiting_name = false;
        creation.awaiting_create = false;
        creation.name_focused = true;
        self.refresh_character_creation_scene();
        self.show_server_notice_popup(message);
    }

    pub(super) fn handle_created_character(&mut self, packet: &[u8]) {
        match openstory_protocol::parse_created_character(packet) {
            Ok(character) => {
                if let Some(list) = self.character_list.as_mut() {
                    if !list.characters.iter().any(|item| item.id == character.id) {
                        list.characters.push(character);
                    }
                    self.character_page =
                        list.characters.len().saturating_sub(1) / CHARACTER_PAGE_SIZE;
                    self.selected_character_index = list.characters.len().saturating_sub(1);
                    // Clear the action focus so Enter uses its default Start action.
                    self.character_action_focus = None;
                    self.character_creation = None;
                    self.refresh_character_scene();
                } else {
                    eprintln!(
                        "OpenStory: received a new character without an active character list"
                    );
                }
            }
            Err(error) => {
                eprintln!("OpenStory: invalid created-character response: {error}");
                if let Some(creation) = self.character_creation.as_mut() {
                    creation.name_available = false;
                }
                self.fail_character_creation("The server rejected character creation.");
            }
        }
    }

    pub(super) fn refresh_character_scene(&mut self) {
        let page_count = self
            .character_list
            .as_ref()
            .map(|characters| characters.characters.len().div_ceil(CHARACTER_PAGE_SIZE))
            .unwrap_or(0);
        self.character_page = if page_count == 0 {
            0
        } else {
            self.character_page.min(page_count - 1)
        };
        let Some(characters) = self.character_list.as_ref() else {
            return;
        };
        if characters.characters.is_empty() {
            self.selected_character_index = 0;
        } else {
            self.selected_character_index = self
                .selected_character_index
                .min(characters.characters.len() - 1);
            self.character_page = self.selected_character_index / CHARACTER_PAGE_SIZE;
        }
        let scene = load_character_selection_scene(
            &self.map_archive,
            &self.legacy_ui_archive,
            &self.character_archive,
            &self.item_archive,
            characters,
            self.character_page,
            self.selected_character_index,
            self.character_selection_status.as_deref(),
            &self.font,
            self.character_action_focus,
            &mut self.login_backdrops,
        );
        match scene.and_then(|scene| self.replace_scene(scene)) {
            Ok(()) => {}
            Err(error) => {
                eprintln!("OpenStory: could not display character selection: {error}")
            }
        }
    }

    pub(super) fn flush_ability_stats_ui_refresh(&mut self) {
        if !std::mem::take(&mut self.ability_stats_ui_dirty) {
            return;
        }
        self.refresh_map_hud();
        self.refresh_inventory_texture();
        self.refresh_npc_shop_texture();
        self.refresh_skill_book_entries();
        self.refresh_skill_book_texture();
        self.refresh_npc_quest_marks();
        self.refresh_status_texture();
    }

    pub(super) fn apply_character_stat_update(
        &mut self,
        update: openstory_protocol::CharacterStatUpdate,
    ) {
        const EXPERIENCE_SYNC_WINDOW: Duration = Duration::from_secs(2);

        let ability_only = ability_only_stat_changes(&update.changes);

        let previous_stats = self.active_character.as_ref().map(|character| {
            (
                character.id,
                character.stats.level,
                character.stats.experience,
            )
        });
        let hp_changed_to_zero = update
            .changes
            .iter()
            .any(|change| matches!(change, openstory_protocol::CharacterStatChange::Hp(0)));
        let reported_level = update.changes.iter().find_map(|change| match change {
            openstory_protocol::CharacterStatChange::Level(level) => Some(*level),
            _ => None,
        });
        let reported_experience = update.changes.iter().find_map(|change| match change {
            openstory_protocol::CharacterStatChange::Experience(experience) => Some(*experience),
            _ => None,
        });
        let mut inferred_level = None;
        if reported_level.is_some() {
            self.pending_experience_gain = None;
            self.pending_experience_update = None;
        } else if let (Some((character_id, level, experience)), Some(new_experience)) =
            (previous_stats, reported_experience)
        {
            self.pending_experience_update = Some((
                character_id,
                level,
                experience,
                new_experience,
                Instant::now(),
            ));
            if let Some((gain_character_id, gain, gain_at)) = self.pending_experience_gain
                && gain_character_id == character_id
                && Instant::now().saturating_duration_since(gain_at) <= EXPERIENCE_SYNC_WINDOW
            {
                inferred_level = v83_level_after_exp_gain(level, experience, gain, new_experience);
                self.pending_experience_gain = None;
                self.pending_experience_update = None;
            }
        }
        let level_up = previous_stats.is_some_and(|(_, old_level, _)| {
            reported_level.is_some_and(|level| level > old_level)
                || inferred_level.is_some_and(|level| level > old_level)
        });
        let hp_delta = self.active_character.as_ref().and_then(|character| {
            update.changes.iter().find_map(|change| match change {
                openstory_protocol::CharacterStatChange::Hp(value) => {
                    Some(i32::from(*value) - i32::from(character.stats.hp))
                }
                _ => None,
            })
        });
        if hp_delta.is_some_and(|delta| delta < 0)
            && self.gameplay_input.chakra.take().is_some()
            && let Some(scene) = self.map_scene.as_mut()
        {
            scene.cancel_charged_skill_effect(None, SKILL_CHAKRA);
            scene.attack_stance = None;
        }
        let now = Instant::now();
        let heal_feedback_pending = self
            .pending_zombify_heal_feedback_until
            .is_some_and(|until| until > now);
        let zombify_active = character_has_mob_skill_buff(
            &self.active_buffs,
            openstory_protocol::BuffMaskGroup::Second,
            STATUS_ZOMBIFY,
            MOB_SKILL_TYPE_UNDEAD,
        );
        let hp_healed = hp_delta.filter(|delta| *delta > 0);
        let zombify_heal_backlash = (heal_feedback_pending && zombify_active)
            .then(|| hp_delta.filter(|delta| *delta < 0).map(i32::abs))
            .flatten();
        if hp_delta.is_some() || !heal_feedback_pending {
            self.pending_zombify_heal_feedback_until = None;
        }
        let Some(character) = self.active_character.as_mut() else {
            return;
        };
        let previous_appearance = (
            character.look.skin,
            character.look.face_id,
            character.look.hair_id,
        );
        let mut meso_changed = false;
        for change in update.changes {
            use openstory_protocol::CharacterStatChange as Change;
            match change {
                Change::Skin(value) => character.look.skin = value,
                Change::Face(value) => character.look.face_id = value,
                Change::Hair(value) => character.look.hair_id = value,
                Change::Level(value) => character.stats.level = value,
                Change::Job(value) => character.stats.job = value,
                Change::Strength(value) => character.stats.strength = value,
                Change::Dexterity(value) => character.stats.dexterity = value,
                Change::Intelligence(value) => character.stats.intelligence = value,
                Change::Luck(value) => character.stats.luck = value,
                Change::Hp(value) => character.stats.hp = value,
                Change::MaxHp(value) => character.stats.max_hp = value,
                Change::Mp(value) => character.stats.mp = value,
                Change::MaxMp(value) => character.stats.max_mp = value,
                Change::AbilityPoints(value) => character.stats.ability_points = value,
                Change::SkillPoints(value) => character.stats.skill_points = value,
                Change::SkillPointTable(values) => {
                    character.stats.skill_points =
                        values.iter().map(|(_, points)| u16::from(*points)).sum();
                    character.stats.skill_points_by_job = values;
                }
                Change::Experience(value) => character.stats.experience = value,
                Change::Fame(value) => character.stats.fame = value,
                Change::Meso(value) => {
                    character.stats.meso = Some(value);
                    if let Some(inventory) = self.inventory.as_mut() {
                        meso_changed |= inventory.meso != i64::from(value);
                        inventory.meso = i64::from(value);
                    }
                }
                Change::Pet(_) | Change::GachaExperience(_) => {}
            }
        }
        let appearance_changed = previous_appearance
            != (
                character.look.skin,
                character.look.face_id,
                character.look.hair_id,
            );
        let face_changed = previous_appearance.1 != character.look.face_id;
        let updated_look = appearance_changed.then(|| character.look.clone());
        if let Some(look) = updated_look {
            if let Some(scene) = self.map_scene.as_mut() {
                if face_changed {
                    scene.local_face_expression = None;
                }
                if let Err(error) = self.refresh_local_avatar_appearance(&look) {
                    eprintln!("OpenStory: could not update character appearance: {error}");
                }
            }
            self.refresh_equipment_inventory_texture();
        }
        if let Some(level) = inferred_level
            && let Some(character) = self.active_character.as_mut()
        {
            character.stats.level = level;
        }
        if hp_delta.is_some_and(|delta| delta < 0)
            && let Some(scene) = self.map_scene.as_mut()
        {
            scene.passive_recovery.reset_hp();
            scene.regen_hit_lockout_remaining = Duration::from_secs(3);
        }
        if let Some(amount) = hp_healed
            && let Some(scene) = self.map_scene.as_mut()
        {
            scene.show_local_player_heal(amount);
        }
        if let Some(amount) = zombify_heal_backlash
            && let Some(scene) = self.map_scene.as_mut()
        {
            scene.show_local_heal_backlash(amount);
        }
        if meso_changed
            && self
                .inventory_drop_prompt
                .as_ref()
                .is_some_and(|prompt| prompt.action == InventoryQuantityAction::DropMesos)
        {
            self.refresh_inventory_drop_prompt_texture();
        }
        self.status_waiting_for_stats = false;
        self.ability_stats_ui_dirty = true;
        if !ability_only {
            self.flush_ability_stats_ui_refresh();
        }
        if hp_changed_to_zero {
            self.enter_death_state();
        } else if self.death_notice
            && self
                .active_character
                .as_ref()
                .is_some_and(|character| character.stats.hp > 0)
        {
            self.clear_death_state();
        }
        if level_up
            && let Some(character_id) = self.active_character.as_ref().map(|character| character.id)
        {
            self.present_local_level_up(character_id);
        }
    }

    pub(super) fn remember_experience_gain(&mut self, gain: i32, bonus: i64) {
        const EXPERIENCE_SYNC_WINDOW: Duration = Duration::from_secs(2);

        let Some(character_id) = self.active_character.as_ref().map(|character| character.id)
        else {
            return;
        };
        let total_gain = i64::from(gain) + bonus;
        if total_gain <= 0 {
            self.pending_experience_gain = None;
            self.pending_experience_update = None;
            return;
        }
        let now = Instant::now();
        self.pending_experience_gain = Some((character_id, total_gain, now));
        let Some((update_character_id, level, experience, new_experience, update_at)) =
            self.pending_experience_update
        else {
            return;
        };
        if update_character_id != character_id
            || now.saturating_duration_since(update_at) > EXPERIENCE_SYNC_WINDOW
        {
            self.pending_experience_update = None;
            return;
        }
        let Some(level) = v83_level_after_exp_gain(level, experience, total_gain, new_experience)
        else {
            self.pending_experience_gain = None;
            self.pending_experience_update = None;
            return;
        };
        let Some(character) = self.active_character.as_mut() else {
            return;
        };
        if character.id != character_id || level <= character.stats.level {
            self.pending_experience_gain = None;
            self.pending_experience_update = None;
            return;
        }
        character.stats.level = level;
        self.pending_experience_gain = None;
        self.pending_experience_update = None;
        self.refresh_map_hud();
        self.refresh_status_texture();
        self.present_local_level_up(character_id);
    }

    fn present_local_level_up(&mut self, character_id: i32) {
        self.audio
            .play_ui_sound(&self.sound_archive, "Game.img/LevelUp");
        self.show_foreign_character_effect(openstory_protocol::ForeignCharacterEffect {
            character_id,
            effect_type: 0,
            variant: 0,
            heal_amount: None,
            skill_id: None,
            level: 0,
            direction: -1,
        });
    }

    pub(super) fn apply_forced_stat_set(&mut self, update: openstory_protocol::ForcedStatSet) {
        let Some(character) = self.active_character.as_mut() else {
            eprintln!("OpenStoryRS: ignored forced stats without an active character");
            return;
        };
        if let Some(value) = update.strength {
            character.stats.strength = value;
        }
        if let Some(value) = update.dexterity {
            character.stats.dexterity = value;
        }
        if let Some(value) = update.intelligence {
            character.stats.intelligence = value;
        }
        if let Some(value) = update.luck {
            character.stats.luck = value;
        }

        let forced = &mut self.forced_equipment_stats;
        if let Some(value) = update.weapon_attack {
            forced.weapon_attack = Some(value.min(999));
        }
        if let Some(value) = update.weapon_defense {
            forced.weapon_defense = Some(value.min(999));
        }
        if let Some(value) = update.magic_attack {
            forced.magic_attack = Some(value.min(2000));
        }
        if let Some(value) = update.magic_defense {
            forced.magic_defense = Some(value.min(999));
        }
        if let Some(value) = update.accuracy {
            forced.accuracy = Some(value.min(999));
        }
        if let Some(value) = update.avoidability {
            forced.avoidability = Some(value.min(999));
        }
        if let Some(value) = update.speed {
            forced.speed = Some(value.min(140));
        }
        if let Some(value) = update.jump {
            forced.jump = Some(value.min(123));
        }
        self.refresh_map_hud();
        self.refresh_status_texture();
    }

    pub(super) fn recalculate_forced_stats(&mut self) {
        self.forced_equipment_stats = ForcedEquipmentStats::default();
        self.refresh_map_hud();
        self.refresh_status_texture();
    }
}
