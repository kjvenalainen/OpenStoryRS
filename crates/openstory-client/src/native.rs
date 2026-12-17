mod audio;
mod avatar_megaphone;
mod cash_shop_ui;
mod channel_switch;
mod chat_history;
mod hardware_info;
mod item_megaphone;
mod item_tooltip;
mod keyboard_settings;
mod map_scene_runtime;
mod messenger;
mod minimap;
mod monster_book;
mod monster_carnival;
mod party_search;
mod settings;
mod skill_macros;
mod skill_tooltip;
mod text_input;
mod ui_catalog;
mod ui_clock;
mod ui_dialog;
mod ui_equipment;
mod ui_foundation;
mod ui_pet_item_filter;
mod ui_preview;
mod weather;
#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;
mod world_map;

use super::session;
use ui_dialog::NxDialog;
use ui_equipment::EquipmentTab;

use openstory_core::buffs::{BuffGroup, BuffKey, CharacterBuffs};
use openstory_core::combat::{
    AttackDamageOutcome, MobDefenseInput, PlayerAttackDamageInput, SkillUseBlockReason,
    SkillUseRules, area_attack_range_parameters, attack_horizontal_bounds, attack_shows_projectile,
    attack_speed_with_booster, combo_finisher_multiplier, elemental_resistance_index,
    evaluate_skill_use, fallback_weapon_attack_class, final_attack_can_follow,
    final_attack_skill_candidates, is_combo_finisher, is_exploding_archer_arrow, is_ninja_storm,
    is_power_knockback, is_release_charged_skill, is_status_projectile_skill, is_taunt_skill,
    is_two_handed_weapon, physical_attack_attributes, regular_attack_stance,
    replace_white_knight_charge_buffs, requires_full_energy, soul_arrow_projectile_skill,
    targeting_skill_range, v83_skill_mastery, v83_spell_damage_range, weapon_damage_multiplier,
    weapon_mastery_skills,
};
#[cfg(test)]
use openstory_core::combat::{
    elemental_effectiveness, is_final_attack_skill, magic_hit_chance, player_physical_hit_chance,
};
use openstory_core::physics::player_movement_forces as resolve_player_movement_forces;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::fs;
use std::ops::Range;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

const INVENTORY_MOVE_PREVIEW_TIMEOUT: Duration = Duration::from_secs(2);
const INITIAL_NPC_LOADING_QUIET_WINDOW: Duration = Duration::from_millis(500);
const BUFFSTAT_SPEED: u64 = 0x0000_0080_0000_0000;

use settings::{
    AudioSettings, DisplaySettings, GameplaySettings, InputSettings, LoginPreferences,
    SocialSettings, WindowPlacement, apply_mouse_speed, load_quickslot_keys, save as save_settings,
    save_quickslot_keys,
};

fn character_buff_key(group: openstory_protocol::BuffMaskGroup, flag: u64) -> BuffKey {
    let group = match group {
        openstory_protocol::BuffMaskGroup::First => BuffGroup::First,
        openstory_protocol::BuffMaskGroup::Second => BuffGroup::Second,
    };
    BuffKey { group, flag }
}

include!("native/config.rs");
include!("native/run.rs");
include!("native/client_state.rs");
include!("native/model.rs");
include!("native/pet_pathing.rs");
mod debug;
use debug::debug_ui_stage;

// Feature-focused inherent impls share native state through this parent module.
mod client_avatar_megaphone;
mod client_cash_skills;
mod client_core;
mod client_events;
mod client_family_guild;
mod client_gameplay;
mod client_guide;
mod client_inventory_storage;
mod client_login;
mod client_map_entities;
mod client_monster_carnival;
mod client_network;
mod client_npc_interaction;
mod client_packets;
mod client_pet_item_filter;
mod client_quests_inventory;
mod client_selection;
mod client_settings_chat;
mod client_social;
mod client_startup;
mod client_window_drag;
mod client_world_overlays;
mod event_loop;

// Shared private UI and scene helpers stay in native scope for existing call sites.
include!("native/ui_bootstrap.rs");
include!("native/ui_quests_status.rs");
include!("native/ui_controls.rs");
include!("native/ui_social.rs");
include!("native/ui_family_guild.rs");
include!("native/ui_chat_inventory.rs");
include!("native/ui_quantity.rs");
include!("native/ui_cash_storage.rs");
include!("native/ui_trade_merchant.rs");
include!("native/ui_inventory_data.rs");
include!("native/ui_npc.rs");
include!("native/ui_npc_shop.rs");
include!("native/ui_status_bar.rs");
include!("native/ui_wedding.rs");
include!("native/ui_event_list.rs");
include!("native/ui_rps_game.rs");
include!("native/map_effect_draw.rs");
include!("native/map_name_tags.rs");
include!("native/map_entity_draw.rs");
include!("native/map_damage_draw.rs");
include!("native/login_scenes.rs");
include!("native/map_scene.rs");
include!("native/character_preview.rs");
include!("native/combat_rules.rs");
include!("native/summon_combat.rs");
include!("native/mob_combat.rs");
include!("native/avatar_render.rs");
include!("native/map_animations.rs");
include!("native/map_assets.rs");
include!("native/icon_assets.rs");
include!("native/ui_sprite_helpers.rs");
