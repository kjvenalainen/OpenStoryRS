use super::*;

// v83 encodes many timed self/party buffs in generic x/y/prop fields rather
// than named stat fields. Exclude summons, enemy debuffs and movement skills.
fn is_known_maintained_buff(skill_id: i32) -> bool {
    matches!(
        skill_id,
        1_001
            | 1_004
            | 1_005
            | 1_010
            | 1_011
            | 1_013
            | 1_014
            | 1_017
            | 1_018
            | 1_019
            | 1_031
            | 10_001_001
            | 10_001_005
            | 10_001_011
            | 20_001_001
            | 20_001_005
            | 20_001_011
            | 20_011_001
            | 20_011_005
            | 1_101_004
            | 1_101_005
            | 1_201_004
            | 1_201_005
            | 1_301_004
            | 1_301_005
            | 2_111_005
            | 2_211_005
            | 3_101_002
            | 3_201_002
            | 4_101_003
            | 4_201_002
            | 5_101_006
            | 5_001_005
            | 5_201_003
            | 11_101_001
            | 11_101_002
            | 13_101_002
            | 12_101_004
            | 13_101_001
            | 14_101_002
            | 15_101_002
            | 21_001_003
            | 22_141_002
            | 1_101_007
            | 1_201_007
            | 1_301_007
            | 1_111_002
            | 1_311_008
            | 1_211_003
            ..=1_211_008
                | 1_221_003
                | 1_221_004
                | 1_121_000
                | 1_221_000
                | 1_321_000
                | 1_121_002
                | 1_221_002
                | 1_321_002
                | 2_001_002
                | 2_301_003
                | 2_311_003
                | 2_121_000
                | 2_221_000
                | 2_321_000
                | 2_121_002
                | 2_221_002
                | 2_321_002
                | 2_121_004
                | 2_221_004
                | 2_321_004
                | 2_321_005
                | 3_101_004
                | 3_201_004
                | 3_121_000
                | 3_221_000
                | 3_121_002
                | 3_221_002
                | 3_121_007
                | 3_121_008
                | 4_001_003
                | 4_111_001
                | 4_111_002
                | 4_121_000
                | 4_121_006
                | 4_211_003
                | 4_211_005
                | 4_221_000
                | 5_111_005
                | 5_121_000
                | 5_121_003
                | 5_121_009
                | 5_221_000
                | 5_221_006
                | 5_221_010
                | 11_111_001
                | 11_111_007
                | 12_001_001
                | 12_101_005
                | 13_101_003
                | 13_101_006
                | 14_001_003
                | 14_111_000
                | 15_101_006
                | 15_111_002
                | 15_111_005
                | 15_111_006
                | 22_111_001
                | 22_121_001
                | 22_131_001
                | 22_151_003
                | 22_171_000
    )
}

fn skill_required_weapon(node: &openstory_assets::NxNode) -> Option<i32> {
    // Some v83 skill nodes use a trailing space in this property name.
    integer_property(node, "weapon")
        .or_else(|| integer_property(node, "weapon "))
        .and_then(|value| i32::try_from(value.saturating_add(100)).ok())
        .filter(|weapon_type| is_valid_weapon_type(*weapon_type))
}

pub(super) fn skill_weapon_requirement(
    skill_id: i32,
    node: &openstory_assets::NxNode,
) -> Option<i32> {
    skill_required_weapon(node).or(match skill_id {
        // The v83 booster descriptions require these weapons, but their NX
        // nodes omit the weapon property used by other pirate skills.
        5_101_006 => Some(148),
        5_201_003 => Some(149),
        // Several Explorer thief skills omit their described weapon in NX.
        4_001_334 | 4_201_002 | 4_201_005 | 4_211_002 | 4_221_001 | 4_221_007 => Some(133),
        4_001_344 | 4_101_003 | 4_101_005 | 4_111_005 | 4_121_007 => Some(147),
        _ => None,
    })
}

fn is_stat_buff_skill_stats(stats: &openstory_assets::NxNode) -> bool {
    if integer_property(stats, "time").is_none_or(|duration| duration <= 0) {
        return false;
    }
    let has_positive_stat = [
        "speed",
        "jump",
        "pad",
        "mad",
        "pdd",
        "mdd",
        "acc",
        "eva",
        "mhpR",
        "mmpR",
        "str",
        "dex",
        "int",
        "luk",
        "booster",
        "weaponSpeed",
        "stance",
        "drop",
        "exp",
        "elemBoost",
        "ignoreMobpdpR",
        "criticaldamageMin",
        "criticaldamageMax",
    ]
    .iter()
    .any(|key| integer_property(stats, key).is_some_and(|value| value > 0));
    has_positive_stat
}

pub(super) fn is_puppet_skill(skill_id: i32) -> bool {
    matches!(skill_id, 3_111_002 | 3_211_002 | 13_111_004)
}

pub(super) fn is_beginner_skill(skill_id: i32) -> bool {
    skill_id >= 0 && matches!(skill_id / 10_000, 0 | 900 | 1000 | 2000)
}

fn can_auto_recast_skill(skill_id: i32, stat_buff: bool) -> bool {
    stat_buff && !is_beginner_skill(skill_id)
}

fn skill_book_auto_recast(skill_id: i32, attack: bool, stat_buff: bool, has_summon: bool) -> bool {
    can_auto_recast_skill(
        skill_id,
        !attack
            && stat_buff
            && !has_summon
            && !openstory_core::combat::is_white_knight_charge_buff(skill_id),
    )
}

pub(super) fn is_dash_skill(skill_id: i32) -> bool {
    matches!(skill_id, 5_001_005 | 15_001_003)
}

fn is_toggleable_buff_skill(skill_id: i32, stats: &openstory_assets::NxNode) -> bool {
    !is_dash_skill(skill_id)
        && !is_puppet_skill(skill_id)
        && integer_property(stats, "time").is_some_and(|time| time > 0)
        && (is_known_maintained_buff(skill_id) || is_stat_buff_skill_stats(stats))
}

pub(super) fn held_skill_is_toggleable_buff(
    archive: &NxArchive,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
    skill_id: i32,
) -> bool {
    if openstory_core::combat::is_white_knight_charge_buff(skill_id) {
        return false;
    }
    let Some(stats) = learned_skill_level(archive, skills, skill_id) else {
        return false;
    };
    let skill_path = format!("{:03}.img/skill/{skill_id:07}", skill_id / 10_000);
    if archive
        .root()
        .resolve(&skill_path)
        .ok()
        .flatten()
        .is_some_and(|skill| skill.child("summon").ok().flatten().is_some())
    {
        return false;
    }
    let is_buff = is_toggleable_buff_skill(skill_id, &stats);
    if !is_buff {
        return false;
    }
    let path = format!("{:03}.img/skill/{skill_id:07}/hit", skill_id / 10_000);
    let has_hit = archive.root().resolve(&path).ok().flatten().is_some();
    !skill_has_attack_damage(
        skill_id,
        skill_damage_value(skill_id, &stats),
        integer_property(&stats, "mad").unwrap_or(0),
        integer_property(&stats, "fixdamage").unwrap_or(0),
        is_buff,
        has_hit,
    )
}

fn skill_damage_value(skill_id: i32, stats: &openstory_assets::NxNode) -> i64 {
    integer_property(stats, "damage")
        .or_else(|| {
            (skill_id == 3_101_005)
                .then(|| integer_property(stats, "x"))
                .flatten()
        })
        .unwrap_or(0)
}

fn skill_has_attack_damage(
    skill_id: i32,
    damage: i64,
    mad: i64,
    fixed: i64,
    stat_buff: bool,
    has_hit_effect: bool,
) -> bool {
    // Several v83 buffs carry `damage` or `mad` as buff parameters.
    if is_known_maintained_buff(skill_id) || is_puppet_skill(skill_id) {
        return false;
    }
    is_known_attack_skill(skill_id)
        || damage > 0
        || fixed > 0
        || (mad > 0 && (!stat_buff || has_hit_effect))
}

// Cosmic applies these monster statuses from the ordinary skill-use request.
// Shadow Web also has attack-side behavior and is handled separately.
fn is_server_monster_status_cast(skill_id: i32) -> bool {
    matches!(
        skill_id,
        1_201_006
            | 1_111_007
            | 1_211_009
            | 1_311_007
            | 2_101_003
            | 2_201_003
            | 2_111_004
            | 2_211_004
            | 2_311_001
            | 2_311_005
            | 4_121_004
            | 4_221_004
    )
}

fn skill_cast_is_attack(
    skill_id: i32,
    stats: &openstory_assets::NxNode,
    stat_buff: bool,
    has_hit_effect: bool,
    has_summon: bool,
    targeted_status: bool,
    money_attack: bool,
) -> bool {
    !has_summon
        && !is_puppet_skill(skill_id)
        && !is_server_monster_status_cast(skill_id)
        // Cosmic creates Poison Mist when it handles USE_SKILL, even though
        // the NX level has damage/status fields resembling an attack.
        && skill_id != 2_111_003
        && (skill_has_attack_damage(
            skill_id,
            skill_damage_value(skill_id, stats),
            integer_property(stats, "mad").unwrap_or(0),
            integer_property(stats, "fixdamage").unwrap_or(0),
            stat_buff,
            has_hit_effect,
        ) || targeted_status
            || money_attack)
}

fn skill_has_targeted_status_effect(
    stats: &openstory_assets::NxNode,
    damage: i64,
    mad: i64,
    fixed: i64,
    mob_count: u8,
    has_attack_range: bool,
) -> bool {
    damage <= 0
        && mad <= 0
        && fixed <= 0
        && integer_property(stats, "prop").is_some_and(|chance| chance > 0)
        && integer_property(stats, "time").is_some_and(|duration| duration > 0)
        && mob_count > 0
        && has_attack_range
}

fn skill_has_money_attack_effect(stats: &openstory_assets::NxNode) -> bool {
    integer_property(stats, "moneyCon").is_some_and(|cost| cost > 0)
        && stats.child("hit").ok().flatten().is_some()
}

fn skill_attack_count(skill_id: i32, stats: &openstory_assets::NxNode) -> u8 {
    integer_property(stats, "attackCount")
        .and_then(|value| u8::try_from(value).ok())
        .filter(|value| *value > 0)
        .unwrap_or(1)
        .min(if skill_id == 4_211_006 { 20 } else { 15 })
}

fn skill_attack_range_override(skill_id: i32) -> Option<[i16; 4]> {
    // These v83 attack areas are omitted or too broad in the supplied NX.
    match skill_id {
        4_201_005 => Some([-77, 0, -62, -6]),
        SKILL_ASSAULTER => Some([-118, 0, -120, 0]),
        _ => None,
    }
}

pub(super) fn skill_points_for_book(
    stats: &openstory_protocol::CharacterStats,
    tab: u8,
    skills: &std::collections::HashMap<i32, openstory_protocol::SkillEntry>,
) -> u16 {
    if tab == 0 {
        // The v83 server does not store or report SP for beginner jobs. Their
        // three novice skills share up to six points earned from levels 2–7.
        if matches!(stats.job, 0 | 1000 | 2000) {
            let skill_id_base = i32::from(stats.job / 1000) * 10_000_000;
            let spent = (0..3).fold(0_u16, |spent, index| {
                let level = skills
                    .get(&(skill_id_base + 1_000 + index))
                    .map_or(0, |skill| skill.level.max(0).min(6) as u16);
                spent.saturating_add(level)
            });
            return u16::from(stats.level.saturating_sub(1).min(6)).saturating_sub(spent);
        }

        // Once a character has advanced, the server's ordinary SP belongs to
        // their job skills and must not be offered on the beginner tab.
        return 0;
    }

    stats
        .skill_points_by_job
        .iter()
        .find(|(skill_tab, _)| *skill_tab == tab)
        .map_or(stats.skill_points, |(_, points)| u16::from(*points))
}

pub(super) fn can_spend_skill_point(
    skill: &SkillUiEntry,
    points: u16,
    skills: &HashMap<i32, openstory_protocol::SkillEntry>,
) -> bool {
    let cap = if skill.master_level > 0 {
        skill.max_level.min(skill.master_level)
    } else {
        skill.max_level
    };
    points > 0
        && skill.level < cap
        && skill
            .requirements
            .iter()
            .all(|(id, required)| skills.get(id).map_or(0, |learned| learned.level) >= *required)
}

pub(super) fn apply_cash_shop_preview_action(
    shop: &mut CashShopUi,
    action: i32,
    pressed: bool,
    repeat: bool,
) -> bool {
    let mut changed = false;
    if action == 202 {
        shop.preview_up_held = pressed;
    } else if action == 203 {
        shop.preview_down_held = pressed;
    }
    match action {
        200 | 201 => {
            let direction = if action == 200 { -1_i8 } else { 1_i8 };
            if pressed {
                if direction < 0 {
                    shop.preview_left_held = true;
                } else {
                    shop.preview_right_held = true;
                }
                shop.preview_move_direction = direction;
                let entering_walk = shop.preview_motion != AvatarMotion::Walk;
                shop.preview_on_ladder = false;
                if shop.preview_jump_elapsed.is_none() {
                    shop.preview_y = cash_shop_ui::PREVIEW_FLOOR_Y;
                    shop.preview_motion = AvatarMotion::Walk;
                }
                shop.preview_facing_right = direction > 0;
                if entering_walk {
                    shop.preview_frame_index = 0;
                    shop.preview_frame_elapsed = Duration::ZERO;
                }
                if !repeat {
                    changed = true;
                }
            } else {
                if direction < 0 {
                    shop.preview_left_held = false;
                } else {
                    shop.preview_right_held = false;
                }
                if shop.preview_move_direction == direction {
                    shop.preview_move_direction = if shop.preview_right_held {
                        1
                    } else if shop.preview_left_held {
                        -1
                    } else {
                        0
                    };
                }
                if shop.preview_move_direction != 0 {
                    shop.preview_facing_right = shop.preview_move_direction > 0;
                } else if shop.preview_motion == AvatarMotion::Walk {
                    shop.preview_motion = AvatarMotion::Stand;
                    shop.preview_frame_index = 0;
                    shop.preview_frame_elapsed = Duration::ZERO;
                }
                changed = true;
            }
        }
        202 if pressed
            && !shop.preview_on_ladder
            && !shop.preview_down_held
            && (shop.preview_x - cash_shop_ui::PREVIEW_LADDER_X).abs() <= 16.0 =>
        {
            shop.preview_on_ladder = true;
            shop.preview_x = cash_shop_ui::PREVIEW_LADDER_X;
            shop.preview_jump_elapsed = None;
            shop.preview_motion = AvatarMotion::Ladder;
            shop.preview_frame_index = 0;
            shop.preview_frame_elapsed = Duration::ZERO;
            changed = true;
        }
        203 if pressed
            && !shop.preview_on_ladder
            && shop.preview_motion != AvatarMotion::Crouch =>
        {
            shop.preview_motion = AvatarMotion::Crouch;
            shop.preview_frame_index = 0;
            shop.preview_frame_elapsed = Duration::ZERO;
            changed = true;
        }
        203 if !pressed && shop.preview_motion == AvatarMotion::Crouch => {
            shop.preview_motion = AvatarMotion::Stand;
            shop.preview_frame_index = 0;
            shop.preview_frame_elapsed = Duration::ZERO;
            changed = true;
        }
        53 if pressed && !repeat => {
            shop.preview_on_ladder = false;
            if shop.preview_jump_elapsed.is_some() {
                return false;
            }
            shop.preview_jump_elapsed = Some(Duration::ZERO);
            if shop.preview_motion != AvatarMotion::Jump {
                shop.preview_frame_elapsed = Duration::ZERO;
            }
            shop.preview_motion = AvatarMotion::Jump;
            shop.preview_frame_index = 0;
            changed = true;
        }
        _ => {}
    }
    changed
}

impl ClientApp {
    pub(super) fn open_skill_book(&mut self) {
        self.skill_book_tab = self
            .active_character
            .as_ref()
            .and_then(|character| {
                (0..5)
                    .rev()
                    .find(|tab| skill_subjob_for_tab(character.stats.job, *tab).is_some())
            })
            .unwrap_or(0);
        self.skill_book_scroll_row = 0;
        self.show_skill_book = true;
        self.refresh_skill_book_entries();
        self.refresh_skill_book_texture();
    }

    pub(super) fn refresh_cash_shop_texture(&mut self) {
        let Some(state) = self.cash_shop.as_ref() else {
            self.cash_shop_texture = None;
            self.cash_shop_hit_regions.clear();
            self.cash_shop_hovered_item = None;
            self.refresh_inventory_tooltip_texture();
            return;
        };
        let mut preview_character = self.active_character.clone();
        if let (Some(character), Some(scene)) =
            (preview_character.as_mut(), self.map_scene.as_ref())
        {
            let mut pet_ids = [0; 3];
            for (&(owner_id, slot), pet) in &scene.pets {
                let slot = usize::from(slot);
                if owner_id == character.id && slot < pet_ids.len() {
                    pet_ids[slot] = pet.item_id;
                }
            }
            if pet_ids.iter().any(|item_id| *item_id > 0) {
                character.look.pet_ids = pet_ids;
            }
        }
        let scene = match cash_shop_ui::render(
            &self.ui_archive,
            &self.font,
            state,
            &self.cash_products,
            &self.item_archive,
            &self.character_archive,
            &self.string_archive,
            preview_character.as_ref(),
            self.inventory.as_ref(),
            &mut self.inventory_icon_cache,
            &mut self.item_name_cache,
            &mut self.remote_art_cache,
        ) {
            Ok(scene) => scene,
            Err(error) => {
                eprintln!("OpenStoryRS: could not draw Cash Shop: {error}");
                return;
            }
        };
        let Some(renderer) = self.renderer.as_ref() else {
            return;
        };
        const WIDTH: u32 = 1024;
        const HEIGHT: u32 = 768;
        let result = if let Some(texture) = self.cash_shop_texture.as_ref() {
            renderer.update_bgra(texture, &scene.pixels).map(|()| None)
        } else {
            renderer.upload_bgra(WIDTH, HEIGHT, &scene.pixels).map(Some)
        };
        match result {
            Ok(Some(texture)) => {
                self.cash_shop_texture = Some(texture);
                self.cash_shop_hit_regions = scene.hit_regions;
            }
            Ok(None) => self.cash_shop_hit_regions = scene.hit_regions,
            Err(error) => eprintln!("OpenStoryRS: could not update Cash Shop: {error}"),
        }
        if self.cash_shop_texture.is_some() {
            let hover_changed = self.update_cash_shop_hover();
            if !hover_changed {
                self.refresh_cash_shop_tooltip_texture();
            }
        }
    }

    pub(super) fn handle_cash_shop_preview_key(
        &mut self,
        key: PhysicalKey,
        state: ElementState,
        repeat: bool,
    ) -> bool {
        let Some(shop) = self.cash_shop.as_ref() else {
            return false;
        };
        if (shop.confirmation || shop.coupon_open || shop.search_focused || shop.coupon_focused)
            && state == ElementState::Pressed
        {
            return false;
        }

        let binding = gameplay_key_binding(self.server_keymap.as_deref(), key);
        let action = match binding {
            Some(binding) if binding.kind == 5 => Some(binding.action),
            Some(binding) if binding.kind != 0 => None,
            _ => match key {
                PhysicalKey::Code(KeyCode::Space) => Some(53),
                PhysicalKey::Code(KeyCode::ArrowLeft) => Some(200),
                PhysicalKey::Code(KeyCode::ArrowRight) => Some(201),
                PhysicalKey::Code(KeyCode::ArrowUp) => Some(202),
                PhysicalKey::Code(KeyCode::ArrowDown) => Some(203),
                _ => None,
            },
        };
        let Some(action @ (53 | 200..=203)) = action else {
            return false;
        };

        let changed = self.cash_shop.as_mut().is_some_and(|shop| {
            apply_cash_shop_preview_action(shop, action, state == ElementState::Pressed, repeat)
        });
        if changed {
            self.refresh_cash_shop_texture();
        }
        true
    }

    pub(super) fn refresh_owl_texture(&mut self) {
        let Some(owl) = self.owl_search.as_ref() else {
            self.owl_texture = None;
            return;
        };
        let pixels = render_owl_panel(
            &self.font,
            &self.ui_archive,
            owl,
            &self.string_archive,
            &mut self.item_name_cache,
        );
        let Some(renderer) = self.renderer.as_ref() else {
            return;
        };
        let result = if let Some(texture) = self.owl_texture.as_ref() {
            renderer.update_bgra(texture, &pixels).map(|()| None)
        } else {
            renderer
                .upload_bgra(OWL_PANEL_WIDTH, OWL_PANEL_HEIGHT, &pixels)
                .map(Some)
        };
        match result {
            Ok(Some(texture)) => self.owl_texture = Some(texture),
            Ok(None) => {}
            Err(error) => eprintln!("OpenStoryRS: could not update Owl panel: {error}"),
        }
    }

    pub(super) fn open_owl_search(&mut self, slot: i16, item_id: i32) {
        let Some(session) = self.session.as_ref() else {
            return;
        };
        if let Err(error) = session.send_packet(openstory_protocol::owl_top_items_packet()) {
            eprintln!("OpenStoryRS: could not request Owl top items: {error}");
            self.channel_connected = false;
            return;
        }
        self.owl_search = Some(OwlSearchUi {
            slot,
            item_id,
            query: String::new(),
            top_item_ids: Vec::new(),
            top_items_loaded: false,
            results: Vec::new(),
            result_item_id: None,
            selected_result: None,
            result_offset: 0,
            notice: Some("Enter an item name or numeric item ID.".to_owned()),
        });
        self.gameplay_input = GameplayInput::default();
        self.refresh_owl_texture();
    }

    pub(super) fn submit_owl_search(&mut self) {
        let Some((query, slot, owl_item_id)) = self
            .owl_search
            .as_ref()
            .map(|owl| (owl.query.trim().to_owned(), owl.slot, owl.item_id))
        else {
            return;
        };
        if query.is_empty() {
            if let Some(owl) = self.owl_search.as_mut() {
                owl.notice = Some("Enter an item name or numeric item ID.".to_owned());
            }
            self.refresh_owl_texture();
            return;
        }
        let target = if let Ok(item_id) = query.parse::<i32>() {
            (item_id > 0).then_some(item_id)
        } else {
            if self.owl_name_index.is_none() {
                self.owl_name_index = Some(build_owl_item_name_index(&self.string_archive));
            }
            let needle = query.to_lowercase();
            let index = self.owl_name_index.as_deref().unwrap_or_default();
            index
                .iter()
                .find(|(name, _)| name == &needle)
                .or_else(|| index.iter().find(|(name, _)| name.contains(&needle)))
                .map(|(_, item_id)| *item_id)
        };
        let Some(target) = target else {
            if let Some(owl) = self.owl_search.as_mut() {
                owl.notice = Some(format!("No item matches {query:?}."));
            }
            self.refresh_owl_texture();
            return;
        };
        let Some(packet) = openstory_protocol::owl_search_packet(slot, owl_item_id, target) else {
            if let Some(owl) = self.owl_search.as_mut() {
                owl.notice = Some("The Owl item or search item is invalid.".to_owned());
            }
            self.refresh_owl_texture();
            return;
        };
        let Some(session) = self.session.as_ref() else {
            return;
        };
        match session.send_packet(packet) {
            Ok(()) => {
                if let Some(owl) = self.owl_search.as_mut() {
                    owl.results.clear();
                    owl.result_item_id = None;
                    owl.selected_result = None;
                    owl.result_offset = 0;
                    owl.notice = Some(format!("Searching for {query}…"));
                }
            }
            Err(error) => {
                eprintln!("OpenStoryRS: could not search with Owl: {error}");
                self.channel_connected = false;
                if let Some(owl) = self.owl_search.as_mut() {
                    owl.notice = Some("Search could not be sent.".to_owned());
                }
            }
        }
        self.refresh_owl_texture();
    }

    pub(super) fn warp_to_owl_result(&mut self) {
        let Some((owner_id, map_id)) = self
            .owl_search
            .as_ref()
            .and_then(|owl| owl.selected_result.and_then(|index| owl.results.get(index)))
            .map(|result| (result.owner_id, result.map_id))
        else {
            return;
        };
        let Some(packet) = openstory_protocol::owl_warp_packet(owner_id, map_id) else {
            if let Some(owl) = self.owl_search.as_mut() {
                owl.notice = Some("The selected shop has invalid location data.".to_owned());
            }
            self.refresh_owl_texture();
            return;
        };
        if let Some(session) = self.session.as_ref() {
            match session.send_packet(packet) {
                Ok(()) => {
                    self.owl_search = None;
                    self.owl_texture = None;
                }
                Err(error) => {
                    eprintln!("OpenStoryRS: could not warp to Owl shop: {error}");
                    self.channel_connected = false;
                }
            }
        }
    }

    pub(super) fn click_owl_panel(&mut self, cursor: Point) -> bool {
        if self.owl_search.is_none() {
            return false;
        }
        let local_x = cursor.x - OWL_PANEL_X;
        let local_y = cursor.y - OWL_PANEL_Y;
        if local_x < 0.0
            || local_y < 0.0
            || local_x >= OWL_PANEL_WIDTH as f32
            || local_y >= OWL_PANEL_HEIGHT as f32
        {
            return true;
        }
        if local_y < 24.0
            && ((230.0..252.0).contains(&local_x) || local_x >= OWL_PANEL_WIDTH as f32 - 36.0)
        {
            self.owl_search = None;
            self.owl_texture = None;
            return true;
        }
        let results_mode = self
            .owl_search
            .as_ref()
            .is_some_and(|owl| owl.result_item_id.is_some());
        if results_mode {
            if (403.0..428.0).contains(&local_y) {
                if (150.0..230.0).contains(&local_x) {
                    if let Some(owl) = self.owl_search.as_mut() {
                        owl.result_item_id = None;
                        owl.results.clear();
                        owl.selected_result = None;
                        owl.notice = None;
                    }
                    self.refresh_owl_texture();
                } else if (230.0..300.0).contains(&local_x) {
                    self.warp_to_owl_result();
                } else if (300.0..380.0).contains(&local_x) {
                    self.owl_search = None;
                    self.owl_texture = None;
                }
            } else if (18.0..44.0).contains(&local_y) && (414.0..448.0).contains(&local_x) {
                if local_x < 430.0 {
                    if let Some(owl) = self.owl_search.as_mut() {
                        owl.result_offset = owl.result_offset.saturating_sub(8);
                        owl.selected_result = Some(owl.result_offset);
                    }
                    self.refresh_owl_texture();
                } else {
                    if let Some(owl) = self.owl_search.as_mut() {
                        let maximum = owl.results.len().saturating_sub(8);
                        owl.result_offset = owl.result_offset.saturating_add(8).min(maximum);
                        owl.selected_result = Some(owl.result_offset);
                    }
                    self.refresh_owl_texture();
                }
            } else if (174.0..358.0).contains(&local_y) {
                let row = ((local_y - 174.0) / 23.0) as usize
                    + self
                        .owl_search
                        .as_ref()
                        .map_or(0, |state| state.result_offset);
                if self.owl_search.as_ref().is_some_and(|state| {
                    row < state.results.len() && row < state.result_offset.saturating_add(8)
                }) {
                    if let Some(owl) = self.owl_search.as_mut() {
                        owl.selected_result = Some(row);
                        owl.notice = None;
                    }
                    self.refresh_owl_texture();
                }
            }
        } else if (76.0..98.0).contains(&local_y) && (178.0..224.0).contains(&local_x) {
            self.submit_owl_search();
        } else if (248.0..266.0).contains(&local_y) && (381.0..440.0).contains(&local_x) {
            self.submit_owl_search();
        } else if (218.0..236.0).contains(&local_y) && (196.0..239.0).contains(&local_x) {
            let first_top_item = self
                .owl_search
                .as_ref()
                .and_then(|owl| owl.top_item_ids.first().copied());
            if let Some(item_id) = first_top_item {
                let name = item_name(item_id, &self.string_archive, &mut self.item_name_cache);
                if let Some(owl) = self.owl_search.as_mut() {
                    owl.query = name;
                    owl.notice = None;
                }
                self.submit_owl_search();
            }
        } else if (38.0..198.0).contains(&local_y)
            && (248.0..OWL_PANEL_WIDTH as f32).contains(&local_x)
        {
            let row = ((local_y - 38.0) / 16.0) as usize;
            let selected_id = self
                .owl_search
                .as_ref()
                .and_then(|state| state.top_item_ids.get(row).copied());
            if let Some(item_id) = selected_id {
                let name = item_name(item_id, &self.string_archive, &mut self.item_name_cache);
                if let Some(owl) = self.owl_search.as_mut() {
                    owl.query = name;
                    owl.notice = None;
                }
                self.refresh_owl_texture();
            }
        }
        true
    }

    pub(super) fn handle_owl_key(&mut self, key: PhysicalKey) {
        match key {
            PhysicalKey::Code(KeyCode::Escape) => {
                self.owl_search = None;
                self.owl_texture = None;
            }
            PhysicalKey::Code(KeyCode::Enter | KeyCode::NumpadEnter) => {
                if self
                    .owl_search
                    .as_ref()
                    .is_some_and(|owl| owl.result_item_id.is_some())
                {
                    self.warp_to_owl_result();
                } else {
                    self.submit_owl_search();
                }
            }
            PhysicalKey::Code(KeyCode::Backspace) => {
                if let Some(owl) = self.owl_search.as_mut()
                    && owl.result_item_id.is_none()
                {
                    owl.query.pop();
                    owl.notice = None;
                }
                self.refresh_owl_texture();
            }
            PhysicalKey::Code(KeyCode::ArrowUp | KeyCode::ArrowDown) => {
                if let Some(owl) = self.owl_search.as_mut()
                    && owl.result_item_id.is_some()
                    && !owl.results.is_empty()
                {
                    let max = owl.results.len() - 1;
                    let current = owl.selected_result.unwrap_or(0).min(max);
                    let selected = match key {
                        PhysicalKey::Code(KeyCode::ArrowUp) => current.saturating_sub(1),
                        _ => (current + 1).min(max),
                    };
                    owl.selected_result = Some(selected);
                    if selected < owl.result_offset {
                        owl.result_offset = selected;
                    } else if selected >= owl.result_offset.saturating_add(8) {
                        owl.result_offset = selected.saturating_sub(7);
                    }
                }
                self.refresh_owl_texture();
            }
            _ => {}
        }
    }

    pub(super) fn handle_owl_search_packet(&mut self, packet: &[u8]) {
        match openstory_protocol::parse_owl_search_event(packet) {
            Ok(Some(openstory_protocol::OwlSearchEvent::TopItems(item_ids))) => {
                if let Some(owl) = self.owl_search.as_mut() {
                    owl.top_item_ids = item_ids;
                    owl.top_items_loaded = true;
                    owl.notice = None;
                }
                self.refresh_owl_texture();
            }
            Ok(Some(openstory_protocol::OwlSearchEvent::Results { item_id, shops })) => {
                if let Some(owl) = self.owl_search.as_mut() {
                    owl.result_item_id = Some(item_id);
                    owl.results = shops;
                    owl.selected_result = (!owl.results.is_empty()).then_some(0);
                    owl.result_offset = 0;
                    owl.notice = None;
                }
                self.refresh_owl_texture();
            }
            Ok(None) => {}
            Err(error) => eprintln!("OpenStoryRS: invalid Owl result packet: {error}"),
        }
    }

    pub(super) fn handle_owl_link_packet(&mut self, packet: &[u8]) {
        match openstory_protocol::parse_owl_link_result(packet) {
            Ok(Some(code)) => {
                let message = match code {
                    1 => "That shop was closed.".to_owned(),
                    2 => "The shop is at full capacity.".to_owned(),
                    3 => "You cannot go to that shop right now.".to_owned(),
                    17 => "You may not enter that store.".to_owned(),
                    18 => "That store is closed or under maintenance.".to_owned(),
                    _ => format!("Unable to visit that shop right now ({code})."),
                };
                if let Some(owl) = self.owl_search.as_mut() {
                    owl.notice = Some(message.clone());
                    self.refresh_owl_texture();
                }
                self.push_chat_line(format!("[Owl] {message}"), [255, 105, 105]);
            }
            Ok(None) => {}
            Err(error) => eprintln!("OpenStoryRS: invalid Owl link packet: {error}"),
        }
    }

    pub(super) fn handle_hired_merchant_check_packet(&mut self, packet: &[u8]) {
        match openstory_protocol::parse_hired_merchant_check_result(packet) {
            Ok(7) => {
                let Some((slot, item_id)) = self.pending_merchant_permit.take() else {
                    return;
                };
                let still_owned = self.inventory.as_ref().is_some_and(|inventory| {
                    inventory.items.iter().any(|item| {
                        item.inventory_type == openstory_protocol::InventoryType::Cash
                            && item.slot == slot as u16
                            && item.item_id == item_id
                    })
                });
                if still_owned {
                    self.open_cash_item_composer(slot, item_id, CashItemComposeKind::HiredMerchant);
                } else {
                    self.push_chat_line(
                        "[Merchant] The selected permit is no longer in that Cash slot.".to_owned(),
                        [255, 222, 112],
                    );
                }
            }
            Ok(9) => {
                self.pending_merchant_permit = None;
                self.push_chat_line(
                    "[Merchant] Retrieve your stored items from Fredrick before opening a new store."
                        .to_owned(),
                    [255, 105, 105],
                );
            }
            Ok(code) => {
                self.pending_merchant_permit = None;
                if code != 0 {
                    self.push_chat_line(
                        format!("[Merchant] The permit check failed ({code})."),
                        [255, 105, 105],
                    );
                }
            }
            Err(error) => {
                self.pending_merchant_permit = None;
                eprintln!("OpenStoryRS: invalid hired-merchant check response: {error}");
            }
        }
    }

    pub(super) fn handle_hired_merchant_room_packet(&mut self, packet: &[u8]) {
        let active_room_type = self
            .hired_merchant_room
            .as_ref()
            .map(|room| room.state.room_type)
            .or_else(|| self.trade_room.as_ref().map(|_| 3));
        match openstory_protocol::parse_player_interaction_room_reply(packet, active_room_type) {
            Ok(
                openstory_protocol::PlayerInteractionRoomReply::HiredMerchant(room)
                | openstory_protocol::PlayerInteractionRoomReply::PersonalShop(room),
            ) => {
                self.show_inventory = false;
                self.close_skill_book();
                self.show_quest_log = false;
                self.npc_dialogue = None;
                self.storage = None;
                self.storage_texture = None;
                self.trade_room = None;
                self.trade_texture = None;
                self.hired_merchant_room = Some(HiredMerchantRoomUi {
                    state: room,
                    selected_item: None,
                    item_scroll: 0,
                    chat_input: String::new(),
                    chat_focused: false,
                    stock_source: None,
                    stock_price: String::new(),
                    notice: None,
                });
                self.hired_merchant_texture = None;
                self.refresh_hired_merchant_room_texture();
            }
            Ok(openstory_protocol::PlayerInteractionRoomReply::TradeInvite {
                inviter,
                room_id,
            }) => {
                if !self.social_settings.allow_trade_request {
                    return;
                }
                self.pending_trade_invite = Some(PendingTradeInvite {
                    inviter: inviter.clone(),
                    room_id,
                });
                self.push_chat_line(
                    format!("[Trade] {inviter} invited you. Use /trade accept or /trade decline."),
                    [230, 210, 160],
                );
            }
            Ok(openstory_protocol::PlayerInteractionRoomReply::TradeRoom(setup)) => {
                self.trade_request_pending = false;
                self.pending_trade_invite = None;
                self.show_inventory = false;
                self.close_skill_book();
                self.show_quest_log = false;
                self.npc_dialogue = None;
                self.storage = None;
                self.storage_texture = None;
                self.hired_merchant_room = None;
                self.hired_merchant_texture = None;
                self.trade_room = Some(TradeRoomUi {
                    self_slot: setup.self_slot,
                    partner: setup.partner,
                    own_items: vec![None; 9],
                    partner_items: vec![None; 9],
                    own_meso: 0,
                    partner_meso: 0,
                    own_confirmed: false,
                    partner_confirmed: false,
                    chat_lines: VecDeque::with_capacity(32),
                    chat_input: String::new(),
                    chat_focused: false,
                    meso_input: String::new(),
                    meso_focused: false,
                    pending_item: None,
                    quantity_input: String::new(),
                    notice: None,
                });
                self.trade_texture = None;
                self.refresh_trade_texture();
            }
            Ok(openstory_protocol::PlayerInteractionRoomReply::TradePartnerJoined(partner)) => {
                if let Some(room) = self.trade_room.as_mut() {
                    room.partner = Some(partner);
                    room.own_confirmed = false;
                    room.partner_confirmed = false;
                    room.notice = Some("The other player joined the trade".to_owned());
                }
                self.refresh_trade_texture();
            }
            Ok(openstory_protocol::PlayerInteractionRoomReply::TradeItem(update)) => {
                if let Some(room) = self.trade_room.as_mut() {
                    let items = if update.player == room.self_slot {
                        &mut room.own_items
                    } else {
                        &mut room.partner_items
                    };
                    if let Some(slot) = items.get_mut(usize::from(update.slot)) {
                        *slot = (update.item_id > 0).then_some(TradeRoomItem {
                            item_id: update.item_id,
                            quantity: update.quantity,
                        });
                    }
                    room.own_confirmed = false;
                    room.partner_confirmed = false;
                    room.notice = Some("Trade items updated".to_owned());
                }
                self.refresh_trade_texture();
            }
            Ok(openstory_protocol::PlayerInteractionRoomReply::TradeMeso { player, meso }) => {
                if let Some(room) = self.trade_room.as_mut() {
                    if player == room.self_slot {
                        room.own_meso = meso;
                    } else {
                        room.partner_meso = meso;
                    }
                    room.own_confirmed = false;
                    room.partner_confirmed = false;
                    room.notice = Some("Trade meso offers updated".to_owned());
                }
                self.refresh_trade_texture();
            }
            Ok(openstory_protocol::PlayerInteractionRoomReply::TradeConfirmed) => {
                if let Some(room) = self.trade_room.as_mut() {
                    room.partner_confirmed = true;
                    room.notice = Some("The other player confirmed".to_owned());
                }
                self.refresh_trade_texture();
            }
            Ok(openstory_protocol::PlayerInteractionRoomReply::TradeEnded {
                player: _,
                result,
            }) => {
                let partner = self
                    .trade_room
                    .as_ref()
                    .and_then(|room| room.partner.as_ref())
                    .map(|partner| partner.name.as_str());
                let message = match result {
                    1 => "The trade was cancelled because the other player did not respond."
                        .to_owned(),
                    2 => partner.map_or_else(
                        || "The other player declined or cancelled the trade.".to_owned(),
                        |name| format!("{name} declined or cancelled the trade."),
                    ),
                    7 => "Trade completed successfully.".to_owned(),
                    8 => "The trade could not be completed.".to_owned(),
                    9 => "Trade failed because an item limit would be exceeded.".to_owned(),
                    12 => "Trade failed because a player changed maps.".to_owned(),
                    13 => "Trade failed because of a data error.".to_owned(),
                    _ => format!("The trade ended ({result})."),
                };
                self.push_chat_line(format!("[Trade] {message}"), [230, 210, 160]);
                self.trade_request_pending = false;
                self.trade_room = None;
                self.trade_texture = None;
                self.show_inventory = false;
            }
            Ok(openstory_protocol::PlayerInteractionRoomReply::Error(code)) => {
                let trade_context = self.trade_room.is_some()
                    || self.trade_request_pending
                    || self.pending_trade_invite.is_some();
                let merchant_context =
                    self.hired_merchant_room.is_some() || self.pending_merchant_permit.is_some();
                let message = match code {
                    1 => "That room is already closed.",
                    2 => "The room is full.",
                    4 => "You can't do that while dead.",
                    17 => "You may not enter this room.",
                    6 if merchant_context => "You need a store permit to do that.",
                    10 if merchant_context => "You can't open a store this close to a portal.",
                    13 if merchant_context => "You can't set up a store right here.",
                    15 if merchant_context => "Stores can only be opened in the Free Market.",
                    18 if merchant_context => "The owner is doing store maintenance.",
                    22 if merchant_context => "Incorrect password.",
                    _ => "The room request was rejected by the server.",
                };
                let label = if trade_context {
                    "Trade"
                } else if merchant_context {
                    "Shop"
                } else {
                    "Interaction"
                };
                self.push_chat_line(
                    format!("[{label}] {message} (code {code})"),
                    [255, 150, 130],
                );
                if trade_context {
                    self.trade_request_pending = false;
                }
                if merchant_context {
                    self.hired_merchant_room = None;
                    self.hired_merchant_texture = None;
                }
            }
            Ok(openstory_protocol::PlayerInteractionRoomReply::VisitorJoined(visitor)) => {
                if let Some(room) = self.hired_merchant_room.as_mut() {
                    room.state
                        .visitors
                        .retain(|entry| entry.slot != visitor.slot);
                    room.state.visitors.push(visitor.clone());
                    room.state
                        .messages
                        .push(openstory_protocol::MerchantChatMessage {
                            text: format!("{} entered the shop.", visitor.name),
                            speaker: 0,
                        });
                    if room.state.visitors.len() > 3 {
                        room.state.visitors.remove(0);
                    }
                }
                self.refresh_hired_merchant_room_texture();
            }
            Ok(openstory_protocol::PlayerInteractionRoomReply::VisitorLeft(slot)) => {
                if let Some(room) = self.hired_merchant_room.as_mut() {
                    room.state.visitors.retain(|visitor| visitor.slot != slot);
                }
                self.refresh_hired_merchant_room_texture();
            }
            Ok(openstory_protocol::PlayerInteractionRoomReply::Exited) => {
                self.hired_merchant_room = None;
                self.hired_merchant_texture = None;
            }
            Ok(openstory_protocol::PlayerInteractionRoomReply::Chat(message)) => {
                if let Some(room) = self.trade_room.as_mut() {
                    room.chat_lines.push_back(message.text);
                    while room.chat_lines.len() > 32 {
                        room.chat_lines.pop_front();
                    }
                } else if let Some(room) = self.hired_merchant_room.as_mut() {
                    room.state.messages.push(message);
                    if room.state.messages.len() > 60 {
                        room.state.messages.remove(0);
                    }
                }
                if self.trade_room.is_some() {
                    self.refresh_trade_texture();
                } else {
                    self.refresh_hired_merchant_room_texture();
                }
            }
            Ok(openstory_protocol::PlayerInteractionRoomReply::ItemsUpdated { meso, items }) => {
                if let Some(room) = self.hired_merchant_room.as_mut() {
                    if let Some(meso) = meso {
                        room.state.meso = meso;
                    }
                    room.state.items = items;
                    room.selected_item = None;
                    room.item_scroll = 0;
                    room.notice = Some(if room.state.room_type == 4 {
                        "Shop listings updated".to_owned()
                    } else {
                        "Merchant stock updated".to_owned()
                    });
                }
                self.refresh_hired_merchant_room_texture();
            }
            Ok(openstory_protocol::PlayerInteractionRoomReply::ItemSold {
                slot,
                quantity: _,
                buyer,
            }) => {
                if let Some(room) = self.hired_merchant_room.as_mut() {
                    if let Ok(index) = usize::try_from(slot) {
                        if let Some(item) = room.state.items.get_mut(index) {
                            item.sold_out = true;
                        }
                    }
                    room.state
                        .messages
                        .push(openstory_protocol::MerchantChatMessage {
                            text: format!("{buyer} bought a listing."),
                            speaker: 3,
                        });
                    if room.state.messages.len() > 60 {
                        room.state.messages.remove(0);
                    }
                }
                self.refresh_hired_merchant_room_texture();
            }
            Ok(
                openstory_protocol::PlayerInteractionRoomReply::OtherRoom(_)
                | openstory_protocol::PlayerInteractionRoomReply::OtherAction(_),
            ) => {}
            Err(error) => {
                eprintln!("OpenStoryRS: invalid hired-merchant room packet: {error}");
            }
        }
    }

    pub(super) fn refresh_skill_book_entries(&mut self) {
        self.quickslot_tooltip_skill_id = None;
        let Some(character) = self.active_character.as_ref() else {
            self.skill_book_entries.clear();
            return;
        };
        let job = character.stats.job;
        if skill_subjob_for_tab(job, self.skill_book_tab).is_none() {
            self.skill_book_tab = (0..self.skill_book_tab)
                .rev()
                .find(|tab| skill_subjob_for_tab(job, *tab).is_some())
                .unwrap_or(0);
            self.skill_book_scroll_row = 0;
        }
        let Some(subjob) = skill_subjob_for_tab(job, self.skill_book_tab) else {
            self.skill_book_entries.clear();
            return;
        };
        let mut entries = BTreeMap::new();
        let mut prefixes = vec![subjob];
        if self.skill_book_tab == 0 && subjob != 0 {
            prefixes.push(0);
        }
        for prefix in prefixes {
            let path = format!("{prefix:03}.img/skill");
            let Ok(Some(tree)) = self.skill_archive.root().resolve(&path) else {
                continue;
            };
            let Ok(children) = tree.children() else {
                continue;
            };
            for node in children {
                let Ok(name) = node.name() else { continue };
                let Ok(id) = name.parse::<i32>() else {
                    continue;
                };
                // v83 skill IDs start at 1000; small values in the learned
                // skill packet are not book entries (and otherwise appear as
                // fabricated rows such as "Skill 12").
                if id < 1_000 || id / 10_000 != i32::from(prefix) {
                    continue;
                }
                let level = self.skills.get(&id).map_or(0, |skill| skill.level);
                let invisible = integer_property(&node, "invisible").unwrap_or(0) != 0;
                if invisible && level == 0 {
                    continue;
                }
                let Ok(Some(levels)) = node.child("level") else {
                    continue;
                };
                let Ok(level_nodes) = levels.children() else {
                    continue;
                };
                if level_nodes.is_empty() {
                    continue;
                }
                let max_level = level_nodes.len() as i32;
                let string_path = format!("Skill.img/{id:07}");
                let skill_string = self
                    .string_archive
                    .root()
                    .resolve(&string_path)
                    .ok()
                    .flatten();
                let skill_name = skill_string
                    .as_ref()
                    .and_then(|node| string_property(node, "name"))
                    .filter(|name| !name.trim().is_empty())
                    .unwrap_or_else(|| format!("Skill {id}"));
                let learned = self.skills.get(&id).copied().unwrap_or_default();
                let skill_level = learned.level.max(0);
                let required_weapon = skill_weapon_requirement(id, &node);
                let level_node_name = skill_level.max(1).to_string();
                let stats = levels
                    .child(&level_node_name)
                    .ok()
                    .flatten()
                    .or_else(|| level_nodes.first().cloned());
                let stat_buff = stats
                    .as_ref()
                    .is_some_and(|stats| is_toggleable_buff_skill(id, stats));
                let has_hit_effect = node.child("hit").ok().flatten().is_some();
                let has_summon = node.child("summon").ok().flatten().is_some();
                let (
                    attack,
                    magic_damage,
                    attack_count,
                    bullet_count,
                    mob_count,
                    damage_multiplier,
                    horizontal_range_multiplier,
                    attack_range,
                    fixed_damage,
                    mp_cost,
                    hp_cost,
                    bullet_cost,
                    item_requirement,
                ) = stats.map_or(
                    (false, false, 1, 1, 1, 0.0, 1.0, None, None, 0, 0, 0, None),
                    |stats| {
                        let damage = skill_damage_value(id, &stats);
                        let mad = integer_property(&stats, "mad").unwrap_or(0);
                        let fixed = integer_property(&stats, "fixdamage").unwrap_or(0);
                        let bounded_count = |key, limit| {
                            integer_property(&stats, key)
                                .and_then(|value| u8::try_from(value).ok())
                                .filter(|value| *value > 0)
                                .unwrap_or(1)
                                .min(limit)
                        };
                        // Meso Explosion carries its meso count separately from
                        // the four-bit ordinary attack hit count.
                        let attack_count = skill_attack_count(id, &stats);
                        let bullet_count = bounded_count("bulletCount", 15);
                        let mob_count = bounded_count("mobCount", 15);
                        let read_point = |name: &str| {
                            let node = stats.child(name).ok().flatten()?;
                            match node.value().ok()? {
                                NodeValue::Vector { x, y } => Some((x, y)),
                                _ => None,
                            }
                        };
                        let attack_range = skill_attack_range_override(id).or_else(|| {
                            read_point("lt")
                                .zip(read_point("rb"))
                                .filter(|((left, top), (right, bottom))| {
                                    *left != 0 || *top != 0 || *right != 0 || *bottom != 0
                                })
                                .map(|((left, top), (right, bottom))| {
                                    [left, right, top, bottom].map(|value| {
                                        value.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16
                                    })
                                })
                        });
                        let targeted_status = id == 4_001_002
                            || is_status_projectile_skill(id)
                            || skill_has_targeted_status_effect(
                                &stats,
                                damage,
                                mad,
                                fixed,
                                mob_count,
                                attack_range.is_some(),
                            );
                        let money_attack = skill_has_money_attack_effect(&stats);
                        let attack = skill_cast_is_attack(
                            id,
                            &stats,
                            stat_buff,
                            has_hit_effect,
                            has_summon,
                            targeted_status,
                            money_attack,
                        );
                        let horizontal_range_multiplier = if attack {
                            number_property(&stats, "range")
                                .filter(|range| range.is_finite())
                                .map_or(1.0, |range| (f64::from(range) / 100.0).clamp(0.0, 10.0))
                        } else {
                            1.0
                        };
                        let mp_cost = integer_property(&stats, "mpCon")
                            .map(|value| value.clamp(0, i64::from(u16::MAX)) as u16)
                            .unwrap_or(0);
                        let hp_cost = integer_property(&stats, "hpCon")
                            .map(|value| value.clamp(0, i64::from(u16::MAX)) as u16)
                            .unwrap_or(0);
                        let bullet_cost = if (targeted_status && id != 5_221_009)
                            || money_attack
                            || is_ninja_storm(id)
                        {
                            0
                        } else {
                            integer_property(&stats, "bulletConsume")
                                .map(|value| value.clamp(0, i64::from(u16::MAX)) as u16)
                                .unwrap_or_else(|| u16::from(bullet_count))
                        };
                        let item_requirement = integer_property(&stats, "itemCon")
                            .or_else(|| {
                                matches!(id, 5_211_004 | 5_211_005)
                                    .then(|| integer_property(&stats, "itemConsume"))
                                    .flatten()
                            })
                            .and_then(|item_id| i32::try_from(item_id).ok())
                            .filter(|item_id| *item_id > 0)
                            .map(|item_id| {
                                let count = integer_property(&stats, "itemConNo")
                                    .unwrap_or(1)
                                    .clamp(1, i64::from(u16::MAX))
                                    as u16;
                                (item_id, count)
                            });
                        (
                            attack || fixed > 0,
                            mad > 0,
                            attack_count,
                            bullet_count,
                            mob_count,
                            damage as f64 / 100.0,
                            horizontal_range_multiplier,
                            attack_range,
                            if targeted_status {
                                Some(0)
                            } else if money_attack {
                                integer_property(&stats, "moneyCon")
                                    .and_then(|cost| i32::try_from(cost.saturating_mul(10)).ok())
                            } else {
                                (fixed > 0).then(|| i32::try_from(fixed).unwrap_or(i32::MAX))
                            },
                            mp_cost,
                            hp_cost,
                            bullet_cost,
                            item_requirement,
                        )
                    },
                );
                let passive = (id % 10_000) / 1_000 == 0;
                let requirements = node
                    .child("req")
                    .ok()
                    .flatten()
                    .and_then(|req| req.children().ok())
                    .unwrap_or_default()
                    .into_iter()
                    .filter_map(|requirement| {
                        let skill_id = requirement.name().ok()?.parse().ok()?;
                        let level = match requirement.value().ok()? {
                            NodeValue::Integer(value) => i32::try_from(value).ok()?,
                            _ => return None,
                        };
                        Some((skill_id, level))
                    })
                    .collect();
                entries.insert(
                    id,
                    SkillUiEntry {
                        id,
                        name: skill_name,
                        level: skill_level,
                        master_level: learned.master_level,
                        max_level,
                        required_weapon,
                        passive,
                        attack,
                        stat_buff: skill_book_auto_recast(id, attack, stat_buff, has_summon),
                        magic_damage,
                        attack_count,
                        bullet_count,
                        mob_count,
                        damage_multiplier,
                        horizontal_range_multiplier,
                        attack_range,
                        fixed_damage,
                        mp_cost,
                        hp_cost,
                        bullet_cost,
                        item_requirement,
                        requirements,
                    },
                );
            }
        }
        // The server can grant skills that are not present in the local NX
        // archive. Keep those visible and usable as generic active skills.
        for skill in self.skills.values() {
            if skill.id < 1_000
                || (skill.id / 10_000 != i32::from(subjob)
                    && !(self.skill_book_tab == 0 && skill.id / 10_000 == 0))
            {
                continue;
            }
            entries.entry(skill.id).or_insert_with(|| SkillUiEntry {
                id: skill.id,
                name: format!("Skill {}", skill.id),
                level: skill.level.max(0),
                master_level: skill.master_level,
                max_level: skill.master_level.max(skill.level).max(1),
                required_weapon: None,
                passive: (skill.id % 10_000) / 1_000 == 0,
                attack: false,
                stat_buff: false,
                magic_damage: false,
                attack_count: 1,
                bullet_count: 1,
                mob_count: 1,
                damage_multiplier: 0.0,
                horizontal_range_multiplier: 1.0,
                attack_range: None,
                fixed_damage: None,
                mp_cost: 0,
                hp_cost: 0,
                bullet_cost: 0,
                item_requirement: None,
                requirements: Vec::new(),
            });
        }
        self.skill_book_entries = entries.into_values().collect();
        self.skill_book_scroll_row = self.skill_book_scroll_row.min(
            self.skill_book_entries
                .len()
                .saturating_sub(SKILL_BOOK_VISIBLE_ROWS),
        );
    }

    pub(super) fn refresh_skill_book_texture(&mut self) {
        if !self.show_skill_book {
            return;
        }
        let Some(character) = self.active_character.as_ref() else {
            self.skill_book_texture = None;
            return;
        };
        let skill_points =
            skill_points_for_book(&character.stats, self.skill_book_tab, &self.skills);
        let book_job = skill_subjob_for_tab(character.stats.job, self.skill_book_tab);
        let book_title = book_job
            .and_then(|job| {
                self.string_archive
                    .root()
                    .resolve(&format!("Skill.img/{job:03}"))
                    .ok()
                    .flatten()
                    .and_then(|node| string_property(&node, "bookName"))
            })
            .unwrap_or_else(|| "Skill Book".to_owned());
        let book_icon = book_job.and_then(|job| {
            decode_nx_icon(&self.skill_archive, &format!("{job:03}.img/info/icon"))
        });
        let visible_tabs = (0..5)
            .take_while(|tab| skill_subjob_for_tab(character.stats.job, *tab).is_some())
            .count() as u8;
        let pixels = render_skill_book_panel(
            &self.font,
            &self.ui_archive,
            &self.skill_archive,
            &self.skill_book_entries,
            &book_title,
            book_icon,
            skill_points,
            &self.skills,
            &self.auto_buff_skills,
            &self.skill_cooldowns,
            Instant::now(),
            self.skill_book_tab,
            visible_tabs,
            self.skill_book_scroll_row,
            self.skill_macro_opened_at.is_some(),
        );
        let Some(renderer) = self.renderer.as_ref() else {
            return;
        };
        const WIDTH: u32 = SKILL_BOOK_PANEL_WIDTH;
        const HEIGHT: u32 = SKILL_BOOK_PANEL_HEIGHT;
        let result = if let Some(texture) = self.skill_book_texture.as_ref() {
            renderer.update_bgra(texture, &pixels).map(|()| None)
        } else {
            renderer.upload_bgra(WIDTH, HEIGHT, &pixels).map(Some)
        };
        match result {
            Ok(Some(texture)) => self.skill_book_texture = Some(texture),
            Ok(None) => {}
            Err(error) => eprintln!("OpenStory: could not update skill book: {error}"),
        }
    }

    pub(super) fn refresh_quest_log_texture(&mut self) {
        if !self.show_quest_log {
            return;
        }
        self.available_quests = available_quest_entries(
            &self.quest_log,
            &self.quest_archive,
            &self.quest_start_npc_index,
            self.active_character.as_ref(),
            self.inventory.as_ref(),
        );
        let quest_ids = quest_ids_for_tab(
            &self.quest_log,
            &self.available_quests,
            self.quest_log_tab,
            &self.quest_archive,
            &self.font,
        );
        if quest_ids.is_empty() {
            self.quest_log_selected = 0;
            self.quest_log_scroll = 0;
        } else {
            self.quest_log_selected = self.quest_log_selected.min(quest_ids.len() - 1);
            self.quest_log_scroll = self
                .quest_log_scroll
                .min(quest_ids.len().saturating_sub(QUEST_LOG_VISIBLE_ROWS));
            if self.quest_log_selected < self.quest_log_scroll
                || self.quest_log_selected
                    >= self.quest_log_scroll.saturating_add(QUEST_LOG_VISIBLE_ROWS)
            {
                self.quest_log_scroll = self
                    .quest_log_selected
                    .min(quest_ids.len() - QUEST_LOG_VISIBLE_ROWS);
            }
        }
        if self.quest_log_tab == QuestLogTab::Active {
            let selected_quest_id = quest_ids.get(self.quest_log_selected).copied();
            let choice_count = selected_quest_id
                .and_then(|id| self.quest_log.started.iter().find(|quest| quest.id == id))
                .zip(self.active_character.as_ref())
                .map(|(quest, character)| {
                    quest_reward_choices(
                        quest.id,
                        &self.quest_archive,
                        &self.string_archive,
                        character,
                        &mut self.item_name_cache,
                    )
                    .len()
                })
                .unwrap_or(0);
            self.quest_reward_selected = self
                .quest_reward_selected
                .min(choice_count.saturating_sub(1));
        } else {
            self.quest_reward_selected = 0;
        }
        let forfeit_still_active = self.quest_forfeit_confirmation.is_some_and(|quest_id| {
            self.quest_log
                .started
                .iter()
                .any(|quest| quest.id == quest_id)
        });
        if !forfeit_still_active {
            self.quest_forfeit_confirmation = None;
        }
        let (pixels, detail_scroll_max) = render_quest_log_panel(
            &self.font,
            &self.quest_log,
            &self.available_quests,
            &self.quest_archive,
            &self.string_archive,
            self.inventory.as_ref(),
            &mut self.item_name_cache,
            self.quest_log_tab,
            self.quest_log_selected,
            self.quest_log_detail_open,
            self.quest_log_scroll,
            self.quest_detail_scroll,
            self.quest_reward_selected,
            self.active_character.as_ref(),
            self.quest_forfeit_confirmation,
            &self.legacy_ui_archive,
            &self.npc_archive,
        );
        self.quest_detail_scroll_max = detail_scroll_max;
        self.quest_detail_scroll = self.quest_detail_scroll.min(detail_scroll_max);
        let Some(renderer) = self.renderer.as_ref() else {
            return;
        };
        const WIDTH: u32 = QUEST_LOG_PANEL_WIDTH;
        const HEIGHT: u32 = QUEST_LOG_PANEL_HEIGHT;
        let result = if let Some(texture) = self.quest_log_texture.as_ref() {
            renderer.update_bgra(texture, &pixels).map(|()| None)
        } else {
            renderer.upload_bgra(WIDTH, HEIGHT, &pixels).map(Some)
        };
        match result {
            Ok(Some(texture)) => self.quest_log_texture = Some(texture),
            Ok(None) => {}
            Err(error) => eprintln!("OpenStory: could not update quest log: {error}"),
        }
    }

    pub(super) fn refresh_quest_helper_texture(&mut self) {
        let previous_order = self.quest_helper_order.clone();
        sync_quest_helper_order(
            &self.quest_log,
            &self.quest_archive,
            self.inventory.as_ref(),
            &mut self.quest_helper_order,
            &mut self.quest_helper_progress,
            &mut self.quest_helper_tracking_initialized,
        );
        if self.quest_helper_order != previous_order
            && let Some(character_id) = self.quest_order_character_id
            && let Err(error) =
                settings::save_quest_helper_order(character_id, &self.quest_helper_order)
        {
            eprintln!("OpenStoryRS: could not save quest helper order: {error}");
        }
        let entries = quest_helper_entries(
            &self.quest_log,
            &self.quest_helper_order,
            &self.quest_archive,
            &self.string_archive,
            &self.font,
            self.inventory.as_ref(),
            &mut self.item_name_cache,
        );
        let (width, height, pixels) =
            render_quest_helper_panel(&self.font, &entries, &self.legacy_ui_archive);
        let Some(renderer) = self.renderer.as_ref() else {
            return;
        };
        let dimensions = (width, height);
        let result = if self.quest_helper_texture_size == Some(dimensions) {
            self.quest_helper_texture
                .as_ref()
                .map(|texture| renderer.update_bgra(texture, &pixels).map(|()| None))
                .unwrap_or_else(|| renderer.upload_bgra(width, height, &pixels).map(Some))
        } else {
            renderer.upload_bgra(width, height, &pixels).map(Some)
        };
        match result {
            Ok(Some(texture)) => {
                self.quest_helper_texture = Some(texture);
                self.quest_helper_texture_size = Some(dimensions);
            }
            Ok(None) => {}
            Err(error) => eprintln!("OpenStory: could not update quest helper: {error}"),
        }
    }
}

#[cfg(test)]
mod cash_shop_preview_input_tests {
    use super::*;

    #[test]
    fn releasing_walk_keys_stops_or_keeps_the_other_direction() {
        let mut shop = CashShopUi::new();
        apply_cash_shop_preview_action(&mut shop, 200, true, false);
        assert_eq!(shop.preview_move_direction, -1);
        apply_cash_shop_preview_action(&mut shop, 201, true, false);
        apply_cash_shop_preview_action(&mut shop, 201, false, false);
        assert_eq!(shop.preview_move_direction, -1);
        apply_cash_shop_preview_action(&mut shop, 200, false, false);
        assert_eq!(shop.preview_move_direction, 0);
        assert_eq!(shop.preview_motion, AvatarMotion::Stand);
    }

    #[test]
    fn releasing_ladder_and_crouch_keys_stops_their_motion() {
        let mut shop = CashShopUi::new();
        shop.preview_x = cash_shop_ui::PREVIEW_LADDER_X;
        apply_cash_shop_preview_action(&mut shop, 202, true, false);
        apply_cash_shop_preview_action(&mut shop, 202, true, true);
        assert_eq!(shop.preview_motion, AvatarMotion::Ladder);
        assert_eq!(shop.preview_y, cash_shop_ui::PREVIEW_FLOOR_Y);
        shop.preview_frame_elapsed = Duration::from_millis(80);
        apply_cash_shop_preview_action(&mut shop, 202, false, false);
        assert!(!shop.preview_up_held);
        assert_eq!(shop.preview_frame_elapsed, Duration::from_millis(80));
        apply_cash_shop_preview_action(&mut shop, 203, true, false);
        assert!(shop.preview_down_held);
        assert_eq!(shop.preview_motion, AvatarMotion::Ladder);
        apply_cash_shop_preview_action(&mut shop, 203, false, false);
        assert!(!shop.preview_down_held);
        shop.preview_on_ladder = false;
        apply_cash_shop_preview_action(&mut shop, 203, true, false);
        assert_eq!(shop.preview_motion, AvatarMotion::Crouch);
        apply_cash_shop_preview_action(&mut shop, 203, false, false);
        assert_eq!(shop.preview_motion, AvatarMotion::Stand);
    }
}

#[cfg(test)]
mod stat_buff_classification_tests {
    use super::{is_known_maintained_buff, is_puppet_skill, skill_has_attack_damage};

    #[test]
    fn beginner_skills_cannot_auto_recast() {
        for id in [1_004, 9_001_004, 10_001_005, 20_001_005] {
            assert!(super::is_beginner_skill(id));
            assert!(!super::can_auto_recast_skill(id, true));
        }
        assert!(super::can_auto_recast_skill(1_101_004, true));
        assert!(!super::can_auto_recast_skill(1_101_004, false));
    }

    #[test]
    fn bowman_status_buffs_are_not_attacks() {
        for id in [3_121_007, 3_121_008] {
            assert!(is_known_maintained_buff(id));
            assert!(!skill_has_attack_damage(id, 100, 0, 0, false, true));
        }
    }

    #[test]
    fn snipe_is_an_attack_without_an_nx_damage_field() {
        assert!(skill_has_attack_damage(3_221_007, 0, 0, 0, false, true));
    }

    #[test]
    #[ignore = "requires OPENSTORY_DATA_DIR; checks Blind's v83 cast metadata"]
    fn blind_uses_a_skill_cast_without_auto_recast() {
        use super::*;
        let directory = std::env::var("OPENSTORY_DATA_DIR").unwrap();
        let archive = NxArchive::open(std::path::Path::new(&directory).join("Skill.nx")).unwrap();
        let stats = archive
            .root()
            .resolve("322.img/skill/3221006/level/1")
            .unwrap()
            .unwrap();
        assert!(!is_toggleable_buff_skill(3_221_006, &stats));
        assert!(!skill_cast_is_attack(
            3_221_006, &stats, false, false, false, false, false
        ));
    }

    #[test]
    fn puppet_skills_are_summons_not_attacks() {
        for id in [3_111_002, 3_211_002, 13_111_004] {
            assert!(is_puppet_skill(id));
            assert!(!skill_has_attack_damage(id, 100, 0, 0, false, false));
        }
        assert!(!is_puppet_skill(3_101_002));
    }

    #[test]
    #[ignore = "requires OPENSTORY_DATA_DIR; checks mage and bowman freeze skill routing"]
    fn freeze_attacks_use_attack_packets() {
        use super::*;
        let directory = std::env::var("OPENSTORY_DATA_DIR").unwrap();
        let archive = NxArchive::open(std::path::Path::new(&directory).join("Skill.nx")).unwrap();
        for id in [
            2_201_004, // Cold Beam
            2_211_002, // Ice Strike
            2_211_006, // Element Composition
            2_221_007, // Blizzard
            2_221_003, // Ice Demon
            2_121_003, // Fire Demon
            2_121_006, // Paralyze
            3_211_003, // Blizzard
        ] {
            let skill = archive
                .root()
                .resolve(&format!("{:03}.img/skill/{id:07}", id / 10_000))
                .unwrap()
                .unwrap();
            let stats = skill.resolve("level/1").unwrap().unwrap();
            let has_hit = skill.child("hit").unwrap().is_some();
            let buff = is_toggleable_buff_skill(id, &stats);
            assert!(
                skill_cast_is_attack(id, &stats, buff, has_hit, false, false, false),
                "skill {id} must send an attack"
            );
        }
    }

    #[test]
    #[ignore = "requires OPENSTORY_DATA_DIR; checks Poison Mist routing"]
    fn poison_mist_uses_skill_cast_packet() {
        use super::*;
        let directory = std::env::var("OPENSTORY_DATA_DIR").unwrap();
        let archive = NxArchive::open(std::path::Path::new(&directory).join("Skill.nx")).unwrap();
        let id = 2_111_003;
        let skill = archive
            .root()
            .resolve("211.img/skill/2111003")
            .unwrap()
            .unwrap();
        let stats = skill.resolve("level/1").unwrap().unwrap();
        assert_eq!(integer_property(&stats, "fixdamage").unwrap_or(0), 0);
        let buff = is_toggleable_buff_skill(id, &stats);
        let has_hit = skill.child("hit").unwrap().is_some();
        let has_summon = skill.child("summon").unwrap().is_some();
        let targeted = skill_has_targeted_status_effect(
            &stats,
            skill_damage_value(id, &stats),
            integer_property(&stats, "mad").unwrap_or(0),
            integer_property(&stats, "fixdamage").unwrap_or(0),
            integer_property(&stats, "mobCount").unwrap_or(1) as u8,
            stats.child("lt").unwrap().is_some() && stats.child("rb").unwrap().is_some(),
        );
        assert!(!skill_cast_is_attack(
            id, &stats, buff, has_hit, has_summon, targeted, false
        ));
    }

    #[test]
    #[ignore = "requires OPENSTORY_DATA_DIR"]
    fn cold_beam_and_meditation_use_their_asset_metadata() {
        use super::*;
        let directory = std::env::var("OPENSTORY_DATA_DIR").unwrap();
        let archive = NxArchive::open(std::path::Path::new(&directory).join("Skill.nx")).unwrap();
        for (id, expected_attack) in [(2_201_004, true), (2_201_001, false), (15_101_006, false)] {
            let skill = archive
                .root()
                .resolve(&format!("{:03}.img/skill/{id:07}", id / 10_000))
                .unwrap()
                .unwrap();
            let stats = skill.resolve("level/1").unwrap().unwrap();
            let is_buff = is_stat_buff_skill_stats(&stats);
            let attack = skill_has_attack_damage(
                id,
                integer_property(&stats, "damage").unwrap_or(0),
                integer_property(&stats, "mad").unwrap_or(0),
                integer_property(&stats, "fixdamage").unwrap_or(0),
                is_buff,
                skill.child("hit").unwrap().is_some(),
            );
            assert_eq!(attack, expected_attack, "skill {id}");
        }
    }

    #[test]
    #[ignore = "requires OPENSTORY_DATA_DIR; checks v83 timed buff metadata"]
    fn v83_buffs_across_classes_are_toggleable_without_misclassifying_attacks() {
        use super::*;
        let directory = std::env::var("OPENSTORY_DATA_DIR").unwrap();
        let archive = NxArchive::open(std::path::Path::new(&directory).join("Skill.nx")).unwrap();
        let held = [
            2_101_001, 3_101_002, 3_201_002, 3_101_004, 2_201_003, 4_001_344,
        ]
        .into_iter()
        .map(|id| {
            (
                id,
                openstory_protocol::SkillEntry {
                    id,
                    level: 1,
                    ..Default::default()
                },
            )
        })
        .collect::<HashMap<_, _>>();
        assert!(held_skill_is_toggleable_buff(&archive, &held, 2_101_001));
        assert!(held_skill_is_toggleable_buff(&archive, &held, 3_101_002));
        assert!(held_skill_is_toggleable_buff(&archive, &held, 3_201_002));
        assert!(held_skill_is_toggleable_buff(&archive, &held, 3_101_004));
        assert!(!held_skill_is_toggleable_buff(&archive, &held, 2_201_003));
        assert!(!held_skill_is_toggleable_buff(&archive, &held, 4_001_344));
        for id in [
            1_101_007, 1_111_002, 1_301_007, 1_121_000, 1_121_002, 2_001_002, 2_101_001, 2_311_003,
            2_121_004, 3_101_002, 3_201_002, 3_101_004, 3_121_002, 3_121_007, 3_121_008, 4_001_003,
            4_111_002, 4_211_005, 5_101_006, 5_111_005, 5_121_009, 5_201_003, 11_111_001,
            12_001_001, 13_101_003, 14_111_000, 11_101_002, 13_101_002, 1_004, 1_010, 1_013, 1_014,
            1_017, 1_018, 1_019, 1_031, 5_221_006,
        ] {
            let path = format!("{:03}.img/skill/{id:07}", id / 10_000);
            let skill = archive
                .root()
                .resolve(&path)
                .unwrap()
                .unwrap_or_else(|| panic!("missing {id}"));
            let level = skill.resolve("level/1").unwrap().unwrap();
            let buff = is_toggleable_buff_skill(id, &level);
            assert!(buff, "buff {id} should be toggleable");
            assert!(
                !skill_has_attack_damage(
                    id,
                    integer_property(&level, "damage").unwrap_or(0),
                    integer_property(&level, "mad").unwrap_or(0),
                    integer_property(&level, "fixdamage").unwrap_or(0),
                    buff,
                    skill.child("hit").unwrap().is_some()
                ),
                "buff {id} is classified as attack"
            );
            let held = HashMap::from([(
                id,
                openstory_protocol::SkillEntry {
                    id,
                    level: 1,
                    ..Default::default()
                },
            )]);
            assert!(
                held_skill_is_toggleable_buff(&archive, &held, id),
                "buff {id}"
            );
        }
        for id in [
            2_101_003, 2_201_003, 12_101_001, 4_001_002, 14_001_002, 1_201_006,
        ] {
            let skill = archive
                .root()
                .resolve(&format!("{:03}.img/skill/{id:07}", id / 10_000))
                .unwrap()
                .unwrap();
            let level = skill.resolve("level/1").unwrap().unwrap();
            assert!(
                !is_toggleable_buff_skill(id, &level),
                "enemy debuff {id} is a toggle"
            );
        }
        let arrow = archive
            .root()
            .resolve("310.img/skill/3101005/level/1")
            .unwrap()
            .unwrap();
        assert_eq!(skill_damage_value(3_101_005, &arrow), 72);
        for id in [2_201_004, 2_201_005, 3_101_005, 4_001_344, 5_001_002] {
            let skill = archive
                .root()
                .resolve(&format!("{:03}.img/skill/{id:07}", id / 10_000))
                .unwrap()
                .unwrap();
            let level = skill.resolve("level/1").unwrap().unwrap();
            let buff = is_toggleable_buff_skill(id, &level);
            let attack = skill_has_attack_damage(
                id,
                integer_property(&level, "damage").unwrap_or(0),
                integer_property(&level, "mad").unwrap_or(0),
                integer_property(&level, "fixdamage").unwrap_or(0),
                buff,
                skill.child("hit").unwrap().is_some(),
            );
            assert!(attack, "attack {id} misclassified as buff");
        }
    }

    #[test]
    fn magic_attack_buff_is_not_classified_as_an_attack() {
        assert!(!skill_has_attack_damage(
            15_101_006, 101, 11, 0, true, false
        ));
        assert!(!skill_has_attack_damage(2_101_001, 0, 20, 0, true, false));
        assert!(skill_has_attack_damage(2_101_001, 0, 20, 0, false, false));
        assert!(skill_has_attack_damage(2_101_001, 100, 20, 0, true, false));
        assert!(skill_has_attack_damage(2_201_004, 0, 13, 0, true, true));
    }

    #[test]
    #[ignore = "requires OPENSTORY_DATA_DIR; checks charge skill routing"]
    fn weapon_charges_are_single_cast_buffs() {
        use super::*;
        let directory = std::env::var("OPENSTORY_DATA_DIR").unwrap();
        let archive = NxArchive::open(std::path::Path::new(&directory).join("Skill.nx")).unwrap();
        for id in (1_211_003..=1_211_008).chain([1_221_003, 1_221_004, 11_111_007, 15_101_006]) {
            let skill = archive
                .root()
                .resolve(&format!("{:03}.img/skill/{id:07}", id / 10_000))
                .unwrap()
                .unwrap();
            let stats = skill.resolve("level/1").unwrap().unwrap();
            let learned = HashMap::from([(
                id,
                openstory_protocol::SkillEntry {
                    id,
                    level: 1,
                    ..Default::default()
                },
            )]);
            assert!(
                is_toggleable_buff_skill(id, &stats),
                "{id} must be classified as a buff"
            );
            assert!(
                !held_skill_is_toggleable_buff(&archive, &learned, id),
                "{id} must not auto-recast"
            );
            assert!(!skill_cast_is_attack(
                id,
                &stats,
                true,
                skill.child("hit").unwrap().is_some(),
                false,
                false,
                false
            ));
        }
    }

    #[test]
    #[ignore = "requires OPENSTORY_DATA_DIR; compares Explorer buff routing with server skillType"]
    fn explorer_server_buff_skill_types_are_held_as_buffs() {
        use super::*;
        let directory = std::env::var("OPENSTORY_DATA_DIR").unwrap();
        let archive = NxArchive::open(std::path::Path::new(&directory).join("Skill.nx")).unwrap();
        let explorer_jobs = [
            0, 100, 110, 111, 112, 120, 121, 122, 130, 131, 132, 200, 210, 211, 212, 220, 221, 222,
            230, 231, 232, 300, 310, 311, 312, 320, 321, 322, 400, 410, 411, 412, 420, 421, 422,
            430, 431, 432, 433, 434, 500, 510, 511, 512, 520, 521, 522,
        ];
        let mut checked = 0;
        for job in explorer_jobs {
            let Some(tree) = archive
                .root()
                .resolve(&format!("{job:03}.img/skill"))
                .unwrap()
            else {
                continue;
            };
            for skill in tree.children().unwrap() {
                let Ok(skill_id) = skill.name().unwrap().parse::<i32>() else {
                    continue;
                };
                if skill_id / 10_000 != job
                    || is_beginner_skill(skill_id)
                    || integer_property(&skill, "skillType") != Some(2)
                {
                    continue;
                }
                let Some(level) = skill.resolve("level/1").unwrap() else {
                    continue;
                };
                if integer_property(&level, "time").is_none_or(|time| time <= 0)
                    || skill.child("summon").unwrap().is_some()
                    || is_puppet_skill(skill_id)
                    || is_dash_skill(skill_id)
                    || openstory_core::combat::is_white_knight_charge_buff(skill_id)
                {
                    continue;
                }
                let learned = HashMap::from([(
                    skill_id,
                    openstory_protocol::SkillEntry {
                        id: skill_id,
                        level: 1,
                        ..Default::default()
                    },
                )]);
                assert!(
                    held_skill_is_toggleable_buff(&archive, &learned, skill_id),
                    "server classifies skill {skill_id} as a timed buff, but the client does not"
                );
                checked += 1;
            }
        }
        assert!(
            checked > 0,
            "NX should expose server-classified Explorer buffs"
        );
    }
}

#[cfg(test)]
mod summon_cast_tests {
    use super::*;
    use std::path::Path;

    #[test]
    #[ignore = "requires OPENSTORY_DATA_DIR; checks real summon and spell metadata"]
    fn summon_skills_cast_as_summons_even_when_they_have_magic_damage() {
        let data = std::env::var("OPENSTORY_DATA_DIR").unwrap();
        let archive = NxArchive::open(Path::new(&data).join("Skill.nx")).unwrap();
        for id in [
            2_121_005, 2_221_005, 2_311_006, 2_321_003, 3_111_005, 3_121_006, 3_211_005, 3_221_005,
            5_211_001, 5_211_002, 5_220_002,
        ] {
            let skill = archive
                .root()
                .resolve(&format!("{:03}.img/skill/{id:07}", id / 10_000))
                .unwrap()
                .unwrap();
            let stats = skill.resolve("level/1").unwrap().unwrap();
            let has_summon = skill.child("summon").unwrap().is_some();
            let has_hit = skill.child("hit").unwrap().is_some();
            assert!(has_summon, "{id}");
            assert!(
                !skill_cast_is_attack(
                    id,
                    &stats,
                    is_toggleable_buff_skill(id, &stats),
                    has_hit,
                    has_summon,
                    false,
                    false
                ),
                "{id}"
            );
            let skills = HashMap::from([(
                id,
                openstory_protocol::SkillEntry {
                    id,
                    level: 1,
                    ..Default::default()
                },
            )]);
            assert!(
                !held_skill_is_toggleable_buff(&archive, &skills, id),
                "{id}"
            );
        }
        let id = 2_001_004;
        let skill = archive
            .root()
            .resolve(&format!("200.img/skill/{id:07}"))
            .unwrap()
            .unwrap();
        let stats = skill.resolve("level/1").unwrap().unwrap();
        assert!(skill_cast_is_attack(
            id,
            &stats,
            false,
            skill.child("hit").unwrap().is_some(),
            false,
            false,
            false
        ));
    }
}

#[cfg(test)]
mod magician_cast_tests {
    use super::*;

    #[test]
    #[ignore = "requires OPENSTORY_DATA_DIR; checks Cosmic demon weakness duration"]
    fn demon_weakness_uses_authored_duration_and_cosmic_units() {
        let directory = std::env::var("OPENSTORY_DATA_DIR").unwrap();
        let archive = NxArchive::open(std::path::Path::new(&directory).join("Skill.nx")).unwrap();
        for id in [2_121_003, 2_221_003] {
            let path = format!("{:03}.img/skill/{id:07}/level/1", id / 10_000);
            let level = archive.root().resolve(&path).unwrap().unwrap();
            let time = integer_property(&level, "time").unwrap() as u64;
            assert!(time > 0);
            assert_eq!(
                demon_weakness_duration(&archive, id, 1),
                Some(Duration::from_secs(time * 1000))
            );
        }
        assert_eq!(demon_weakness_duration(&archive, 2_001_004, 1), None);
    }

    #[test]
    #[ignore = "requires OPENSTORY_DATA_DIR; checks Explorer magician cast routing"]
    fn magician_active_skills_use_expected_cast_paths() {
        let directory = std::env::var("OPENSTORY_DATA_DIR").unwrap();
        let archive = NxArchive::open(std::path::Path::new(&directory).join("Skill.nx")).unwrap();
        let attacks = [
            2_001_004, 2_001_005, 2_101_004, 2_101_005, 2_201_004, 2_201_005, 2_301_005, 2_111_002,
            2_111_006, 2_211_002, 2_211_003, 2_211_006, 2_311_004, 2_121_001, 2_121_003, 2_121_006,
            2_121_007, 2_221_001, 2_221_003, 2_221_006, 2_221_007, 2_321_001, 2_321_007, 2_321_008,
        ];
        let casts = [
            2_001_002, 2_001_003, 2_101_001, 2_101_002, 2_101_003, 2_201_001, 2_201_002, 2_201_003,
            2_301_001, 2_301_002, 2_301_003, 2_301_004, 2_111_003, 2_111_004, 2_111_005, 2_211_004,
            2_211_005, 2_311_001, 2_311_002, 2_311_003, 2_311_005, 2_311_006, 2_121_000, 2_121_002,
            2_121_004, 2_121_005, 2_121_008, 2_221_000, 2_221_002, 2_221_004, 2_221_005, 2_221_008,
            2_321_000, 2_321_002, 2_321_003, 2_321_004, 2_321_005, 2_321_006, 2_321_009,
        ];
        for (id, expected) in attacks
            .into_iter()
            .map(|id| (id, true))
            .chain(casts.into_iter().map(|id| (id, false)))
        {
            let path = format!("{:03}.img/skill/{id:07}", id / 10_000);
            let skill = archive.root().resolve(&path).unwrap().unwrap();
            for stats in skill.child("level").unwrap().unwrap().children().unwrap() {
                let level_name = stats.name().unwrap();
                let damage = skill_damage_value(id, &stats);
                let mad = integer_property(&stats, "mad").unwrap_or(0);
                let fixed = integer_property(&stats, "fixdamage").unwrap_or(0);
                let count = integer_property(&stats, "mobCount")
                    .unwrap_or(1)
                    .clamp(1, 15) as u8;
                let range =
                    stats.child("lt").unwrap().is_some() && stats.child("rb").unwrap().is_some();
                let targeted =
                    skill_has_targeted_status_effect(&stats, damage, mad, fixed, count, range);
                let actual = skill_cast_is_attack(
                    id,
                    &stats,
                    is_toggleable_buff_skill(id, &stats),
                    skill.child("hit").unwrap().is_some(),
                    skill.child("summon").unwrap().is_some(),
                    targeted,
                    skill_has_money_attack_effect(&stats),
                ) || fixed > 0;
                assert_eq!(
                    actual, expected,
                    "wrong cast path for {id} level {level_name}"
                );
            }
        }
    }
}

#[cfg(test)]
mod warrior_cast_tests {
    use super::*;

    #[test]
    #[ignore = "requires OPENSTORY_DATA_DIR; checks warrior skill routing against v83 assets"]
    fn warrior_active_skills_use_the_expected_cast_path() {
        let directory = std::env::var("OPENSTORY_DATA_DIR").unwrap();
        let archive = NxArchive::open(std::path::Path::new(&directory).join("Skill.nx")).unwrap();
        let attacks = [
            1_001_004, 1_001_005, 1_111_003, 1_111_004, 1_111_005, 1_111_006, 1_111_008, 1_121_006,
            1_121_008, 1_211_002, 1_221_007, 1_221_009, 1_221_011, 1_311_001, 1_311_002, 1_311_003,
            1_311_004, 1_311_005, 1_311_006, 1_321_003,
        ];
        let casts = [
            1_001_003, 1_101_004, 1_101_005, 1_101_006, 1_101_007, 1_111_002, 1_111_007, 1_121_000,
            1_121_001, 1_121_002, 1_121_010, 1_121_011, 1_201_004, 1_201_005, 1_201_006, 1_201_007,
            1_211_003, 1_211_004, 1_211_005, 1_211_006, 1_211_007, 1_211_008, 1_211_009, 1_221_000,
            1_221_001, 1_221_002, 1_221_003, 1_221_004, 1_221_012, 1_301_004, 1_301_005, 1_301_006,
            1_301_007, 1_311_007, 1_311_008, 1_321_000, 1_321_001, 1_321_002, 1_321_007, 1_321_010,
        ];
        for (id, expected_attack) in attacks
            .into_iter()
            .map(|id| (id, true))
            .chain(casts.into_iter().map(|id| (id, false)))
        {
            let path = format!("{:03}.img/skill/{id:07}", id / 10_000);
            let skill = archive.root().resolve(&path).unwrap().unwrap();
            let stats = skill.resolve("level/1").unwrap().unwrap();
            let damage = skill_damage_value(id, &stats);
            let mad = integer_property(&stats, "mad").unwrap_or(0);
            let fixed = integer_property(&stats, "fixdamage").unwrap_or(0);
            let mob_count = integer_property(&stats, "mobCount")
                .unwrap_or(1)
                .clamp(1, 15) as u8;
            let has_range =
                stats.child("lt").unwrap().is_some() && stats.child("rb").unwrap().is_some();
            let targeted_status =
                skill_has_targeted_status_effect(&stats, damage, mad, fixed, mob_count, has_range);
            let actual = skill_cast_is_attack(
                id,
                &stats,
                is_toggleable_buff_skill(id, &stats),
                skill.child("hit").unwrap().is_some(),
                skill.child("summon").unwrap().is_some(),
                targeted_status,
                skill_has_money_attack_effect(&stats),
            );
            assert_eq!(actual, expected_attack, "wrong cast path for {id}");
        }
    }
}

#[cfg(test)]
mod thief_cast_tests {
    use super::*;

    #[test]
    #[ignore = "requires OPENSTORY_DATA_DIR; checks thief weapon restrictions"]
    fn thief_weapon_restrictions_match_skill_descriptions() {
        let directory = std::env::var("OPENSTORY_DATA_DIR").unwrap();
        let archive = NxArchive::open(std::path::Path::new(&directory).join("Skill.nx")).unwrap();
        for (id, expected) in [
            (4_001_334, 133),
            (4_001_344, 147),
            (4_101_003, 147),
            (4_101_005, 147),
            (4_111_005, 147),
            (4_121_007, 147),
            (4_201_002, 133),
            (4_201_005, 133),
            (4_211_002, 133),
            (4_221_001, 133),
            (4_221_007, 133),
        ] {
            let skill = archive
                .root()
                .resolve(&format!("{:03}.img/skill/{id:07}", id / 10_000))
                .unwrap()
                .unwrap();
            assert_eq!(
                skill_weapon_requirement(id, &skill),
                Some(expected),
                "skill {id}"
            );
        }
    }

    #[test]
    #[ignore = "requires OPENSTORY_DATA_DIR; checks Meso Explosion's v83 level data"]
    fn meso_explosion_keeps_its_authored_meso_limit() {
        let directory = std::env::var("OPENSTORY_DATA_DIR").unwrap();
        let archive = NxArchive::open(std::path::Path::new(&directory).join("Skill.nx")).unwrap();
        for (level, expected) in [(1, 10), (20, 16), (30, 20)] {
            let stats = archive
                .root()
                .resolve(&format!("421.img/skill/4211006/level/{level}"))
                .unwrap()
                .unwrap();
            assert_eq!(skill_attack_count(4_211_006, &stats), expected);
            assert_eq!(skill_attack_count(0, &stats), expected.min(15));
        }
    }

    #[test]
    #[ignore = "requires OPENSTORY_DATA_DIR; checks thief skill routing against v83 assets"]
    fn thief_active_skills_use_expected_cast_paths() {
        let directory = std::env::var("OPENSTORY_DATA_DIR").unwrap();
        let archive = NxArchive::open(std::path::Path::new(&directory).join("Skill.nx")).unwrap();
        let attacks = [
            4_001_002, 4_001_334, 4_001_344, 4_101_005, 4_111_003, 4_111_004, 4_111_005, 4_121_003,
            4_121_007, 4_121_008, 4_201_004, 4_201_005, 4_211_002, 4_211_004, 4_211_006, 4_221_001,
            4_221_003, 4_221_007,
        ];
        let casts = [
            4_001_003, 4_101_003, 4_101_004, 4_111_001, 4_111_002, 4_111_006, 4_121_000, 4_121_004,
            4_121_006, 4_121_009, 4_201_002, 4_201_003, 4_211_001, 4_211_003, 4_211_005, 4_221_000,
            4_221_004, 4_221_006, 4_221_008,
        ];
        for (id, expected) in attacks
            .into_iter()
            .map(|id| (id, true))
            .chain(casts.into_iter().map(|id| (id, false)))
        {
            let path = format!("{:03}.img/skill/{id:07}", id / 10_000);
            let skill = archive.root().resolve(&path).unwrap().unwrap();
            for stats in skill.child("level").unwrap().unwrap().children().unwrap() {
                let damage = skill_damage_value(id, &stats);
                let mad = integer_property(&stats, "mad").unwrap_or(0);
                let fixed = integer_property(&stats, "fixdamage").unwrap_or(0);
                let count = integer_property(&stats, "mobCount")
                    .unwrap_or(1)
                    .clamp(1, 15) as u8;
                let range = skill_attack_range_override(id).is_some()
                    || (stats.child("lt").unwrap().is_some()
                        && stats.child("rb").unwrap().is_some());
                let targeted = id == 4_001_002
                    || is_status_projectile_skill(id)
                    || skill_has_targeted_status_effect(&stats, damage, mad, fixed, count, range);
                let actual = skill_cast_is_attack(
                    id,
                    &stats,
                    is_toggleable_buff_skill(id, &stats),
                    skill.child("hit").unwrap().is_some(),
                    skill.child("summon").unwrap().is_some(),
                    targeted,
                    skill_has_money_attack_effect(&stats),
                );
                assert_eq!(
                    actual,
                    expected,
                    "wrong cast path for {id} level {}",
                    stats.name().unwrap()
                );
            }
        }
    }
}

#[cfg(test)]
mod taunt_cast_tests {
    use super::*;
    use std::path::Path;

    #[test]
    #[ignore = "requires OPENSTORY_DATA_DIR; checks Taunt classification"]
    fn taunt_is_a_status_attack_despite_missing_damage_and_chance() {
        let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
        let archive = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
        for id in [4_121_003, 4_221_003] {
            let skill = archive
                .root()
                .resolve(&format!("{:03}.img/skill/{id:07}", id / 10_000))
                .unwrap()
                .unwrap();
            let level = skill.resolve("level/1").unwrap().unwrap();
            assert_eq!(integer_property(&level, "damage"), None);
            assert_eq!(integer_property(&level, "prop"), None);
            assert!(skill_cast_is_attack(
                id,
                &level,
                false,
                true,
                false,
                is_taunt_skill(id),
                false
            ));
        }
    }
}

#[cfg(test)]
mod monster_status_cast_tests {
    use super::*;
    use std::path::Path;

    #[test]
    #[ignore = "requires OPENSTORY_DATA_DIR; checks Explorer monster status cast routing"]
    fn server_area_debuffs_use_skill_casts() {
        let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
        let archive = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
        for id in [
            1_201_006, 1_111_007, 1_211_009, 1_311_007, 2_101_003, 2_201_003, 2_111_004, 2_211_004,
            2_311_001, 2_311_005, 4_121_004, 4_221_004,
        ] {
            let path = format!("{:03}.img/skill/{id:07}/level/1", id / 10_000);
            let level = archive.root().resolve(&path).unwrap().unwrap();
            assert!(is_server_monster_status_cast(id));
            assert!(
                !skill_cast_is_attack(id, &level, false, true, false, true, false),
                "{id}"
            );
        }
        assert!(!is_server_monster_status_cast(4_111_003));
        assert!(!is_server_monster_status_cast(4_121_003));
    }
}

#[cfg(test)]
mod dash_skill_tests {
    use super::*;

    #[test]
    #[ignore = "requires OPENSTORY_DATA_DIR"]
    fn dash_is_not_a_toggle_or_an_attack() {
        let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
        let archive = NxArchive::open(std::path::Path::new(&dir).join("Skill.nx")).unwrap();
        for id in [5_001_005, 15_001_003] {
            let path = format!("{:03}.img/skill/{id:07}/level/1", id / 10_000);
            let stats = archive.root().resolve(&path).unwrap().unwrap();
            assert!(!is_toggleable_buff_skill(id, &stats));
            assert!(!skill_cast_is_attack(
                id, &stats, false, false, false, false, false
            ));
        }
    }
}

#[cfg(test)]
mod first_job_pirate_tests {
    use super::*;

    #[test]
    #[ignore = "requires OPENSTORY_DATA_DIR"]
    fn level_one_attacks_and_gun_requirement_follow_nx() {
        let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
        let archive = NxArchive::open(std::path::Path::new(&dir).join("Skill.nx")).unwrap();
        for id in [5_001_001, 5_001_002, 5_001_003] {
            let node = archive
                .root()
                .resolve(&format!("500.img/skill/{id:07}"))
                .unwrap()
                .unwrap();
            let level = node.resolve("level/1").unwrap().unwrap();
            assert!(
                skill_cast_is_attack(id, &level, false, true, false, false, false),
                "skill {id}"
            );
            assert_eq!(
                skill_required_weapon(&node),
                if id == 5_001_003 { Some(149) } else { None }
            );
        }
    }
}

#[cfg(test)]
mod grenade_skill_tests {
    use super::*;

    #[test]
    #[ignore = "requires OPENSTORY_DATA_DIR"]
    fn grenade_is_a_chargeable_attack_in_the_real_skill_data() {
        let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
        let archive = NxArchive::open(std::path::Path::new(&dir).join("Skill.nx")).unwrap();
        let skill = archive
            .root()
            .resolve("520.img/skill/5201002")
            .unwrap()
            .unwrap();
        let level = skill.resolve("level/1").unwrap().unwrap();
        assert!(is_release_charged_skill(5_201_002));
        assert!(skill_cast_is_attack(
            5_201_002, &level, false, true, false, false, false
        ));
        assert!(!is_toggleable_buff_skill(5_201_002, &level));
        assert_eq!(integer_property(&level, "mpCon"), Some(15));
    }
}

#[cfg(test)]
mod first_job_pirate_metadata_tests {
    use super::*;
    use std::path::Path;

    #[test]
    #[ignore = "requires OPENSTORY_DATA_DIR; checks first-job Pirate skill values"]
    fn skill_levels_match_their_cast_roles_and_description_values() {
        let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
        let archive = NxArchive::open(Path::new(&dir).join("Skill.nx")).unwrap();
        for (id, level, expected) in [
            (5_000_000, 10, vec![("x", 10), ("y", 10)]),
            (
                5_001_001,
                10,
                vec![("damage", 210), ("mpCon", 9), ("mobCount", 1)],
            ),
            (
                5_001_002,
                10,
                vec![("damage", 150), ("mpCon", 11), ("mobCount", 4)],
            ),
            (
                5_001_003,
                10,
                vec![("damage", 70), ("mpCon", 5), ("bulletCount", 2)],
            ),
            (
                5_001_005,
                10,
                vec![("mpCon", 5), ("time", 20), ("x", 30), ("y", 10)],
            ),
        ] {
            let node = archive
                .root()
                .resolve(&format!("500.img/skill/{id:07}/level/{level}"))
                .unwrap()
                .unwrap();
            for (property, value) in expected {
                assert_eq!(
                    integer_property(&node, property),
                    Some(value),
                    "skill {id} {property}"
                );
            }
        }
    }
}

#[cfg(test)]
mod second_job_pirate_tests {
    use super::*;

    #[test]
    #[ignore = "requires OPENSTORY_DATA_DIR; checks second-job Pirate cast metadata"]
    fn second_job_cast_roles_and_weapon_requirements_follow_nx() {
        let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
        let archive = NxArchive::open(std::path::Path::new(&dir).join("Skill.nx")).unwrap();
        for (id, attack, buff, weapon) in [
            (5_101_002, true, false, None),
            (5_101_003, true, false, None),
            (5_101_004, true, false, None),
            (5_101_005, false, false, None),
            (5_101_006, false, true, Some(148)),
            (5_101_007, false, false, None),
            (5_201_001, true, false, Some(149)),
            (5_201_002, true, false, None),
            (5_201_003, false, true, Some(149)),
            (5_201_004, true, false, Some(149)),
            (5_201_005, false, false, None),
            (5_201_006, true, false, Some(149)),
        ] {
            let node = archive
                .root()
                .resolve(&format!("{:03}.img/skill/{id:07}", id / 10_000))
                .unwrap()
                .unwrap();
            let stats = node.resolve("level/1").unwrap().unwrap();
            let is_buff = is_toggleable_buff_skill(id, &stats);
            assert_eq!(is_buff, buff, "skill {id}");
            assert_eq!(
                skill_cast_is_attack(
                    id,
                    &stats,
                    is_buff,
                    node.child("hit").unwrap().is_some(),
                    false,
                    false,
                    false
                ),
                attack,
                "skill {id}"
            );
            assert_eq!(skill_weapon_requirement(id, &node), weapon, "skill {id}");
        }
        let uppercut = archive
            .root()
            .resolve("510.img/skill/5101003/level/1")
            .unwrap()
            .unwrap();
        assert_eq!(integer_property(&uppercut, "attackCount"), Some(2));
    }
}

#[cfg(test)]
mod third_job_pirate_tests {
    use super::*;

    #[test]
    #[ignore = "requires OPENSTORY_DATA_DIR; checks third-job Pirate cast roles"]
    fn third_job_skill_metadata_selects_expected_cast_paths() {
        let dir = std::env::var("OPENSTORY_DATA_DIR").unwrap();
        let archive = NxArchive::open(std::path::Path::new(&dir).join("Skill.nx")).unwrap();
        for (id, attack, buff, summon) in [
            (5_111_002, true, false, false),
            (5_111_004, true, false, false),
            (5_111_005, false, true, false),
            (5_111_006, true, false, false),
            (5_211_001, false, false, true),
            (5_211_002, false, false, true),
            (5_211_004, true, false, false),
            (5_211_005, true, false, false),
            (5_211_006, true, false, false),
        ] {
            let node = archive
                .root()
                .resolve(&format!("{:03}.img/skill/{id:07}", id / 10_000))
                .unwrap()
                .unwrap();
            let stats = node.resolve("level/1").unwrap().unwrap();
            let is_buff = is_toggleable_buff_skill(id, &stats);
            let has_summon = node.child("summon").unwrap().is_some();
            if !summon {
                assert_eq!(is_buff, buff, "buff role {id}");
            }
            assert_eq!(has_summon, summon, "summon role {id}");
            if summon {
                assert!(
                    !skill_book_auto_recast(id, attack, is_buff, has_summon),
                    "summon {id} must cast normally"
                );
            }
            assert_eq!(
                skill_cast_is_attack(
                    id,
                    &stats,
                    is_buff,
                    node.child("hit").unwrap().is_some(),
                    has_summon,
                    false,
                    false
                ),
                attack,
                "attack role {id}"
            );
        }
        let burst = archive
            .root()
            .resolve("521.img/skill/5210000/level/1")
            .unwrap()
            .unwrap();
        assert_eq!(integer_property(&burst, "bulletCount"), Some(3));
        assert_eq!(integer_property(&burst, "damage"), Some(115));
        for (id, capsule) in [(5_211_004, 2_331_000), (5_211_005, 2_331_001)] {
            let stats = archive
                .root()
                .resolve(&format!("521.img/skill/{id:07}/level/1"))
                .unwrap()
                .unwrap();
            assert_eq!(integer_property(&stats, "itemConsume"), Some(capsule));
        }
    }
}
