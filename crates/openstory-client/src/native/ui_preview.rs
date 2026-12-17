//! Offline UI screenshot and geometry preview support.
//!
//! This module deliberately calls the same scene builders and decoded sprites as
//! the live client. It does not create a window or connect to a game server.

use super::*;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

mod artifacts;
use artifacts::{
    write_asset_catalog, write_keyboard_art_catalog, write_reference_artifacts,
    write_typography_preview,
};
mod scenes;
use scenes::{
    MonsterBookPreview, build_equipment_panel_scene, build_inventory_panel_scene,
    build_inventory_tabs_scene, build_item_tooltip_scene, build_map_name_tags_preview,
    build_merchant_panel_scene, build_minimap_scene, build_monster_book_scene,
    build_npc_shop_panel_scene, build_pet_item_filter_scene, build_quest_helper_panel_scene,
    build_quest_helper_with_quest_log_scene, build_quest_log_panel_scene, build_scene,
    build_storage_panel_scene, build_trade_panel_scene, equipment_preview_tab, gameplay_backdrop,
    preview_equipment_tabs_inventory, widescreen_login_preview_base, write_menu_comparison_preview,
    write_widescreen_cash_shop_preview, write_widescreen_layout_preview,
    write_widescreen_login_preview, write_widescreen_skill_tooltip_preview,
};
pub(super) use scenes::{fixture_named_id, preview_inventory};

const CANVAS_WIDTH: u32 = super::ui_foundation::LOGICAL_WIDTH as u32;
const CANVAS_HEIGHT: u32 = super::ui_foundation::LOGICAL_HEIGHT as u32;
const PREVIEW_SIZES: [(u32, u32); 2] = [(1024, 768), (1440, 900)];
const PREVIEW_DROP_STACK_COUNT: u16 = 37;
const PREVIEW_MESO_DROP_BALANCE: i64 = 3_750;

struct KeyboardPreviewFixture {
    bindings: Vec<openstory_protocol::KeyBinding>,
    actions: Vec<KeyConfigAction>,
    capture: Option<usize>,
    quickslot_capture: Option<usize>,
    first_row: usize,
}

fn keyboard_preview_fixture(name: &str) -> KeyboardPreviewFixture {
    let reference = keyboard_settings::reference_bindings();
    let empty = name.ends_with("-empty") || name.ends_with("-scroll");
    let bindings = if empty {
        vec![openstory_protocol::KeyBinding::default(); 90]
    } else {
        reference
    };
    let mut actions = static_key_config_actions()
        .into_iter()
        .filter(|action| {
            empty
                || bindings
                    .iter()
                    .any(|binding| binding.kind == action.kind && binding.action == action.action)
                || (action.kind == 5 && matches!(action.action, 51 | 52))
        })
        .collect::<Vec<_>>();
    if empty {
        actions.push(KeyConfigAction {
            label: "Skill: Three Snails".to_owned(),
            kind: 1,
            action: 1000,
            assignable: true,
        });
    }
    if !empty {
        actions.push(KeyConfigAction {
            label: "Messenger".to_owned(),
            kind: 4,
            action: 6,
            assignable: true,
        });
    }
    if name.ends_with("-large-values") {
        actions.push(KeyConfigAction {
            label: "Red Potion".to_owned(),
            kind: 2,
            action: 2_000_000,
            assignable: true,
        });
    }
    KeyboardPreviewFixture {
        bindings,
        actions,
        capture: name.ends_with("-capture").then_some(0),
        quickslot_capture: name.ends_with("-quickslots").then_some(2),
        first_row: if name.ends_with("-scroll") { 2 } else { 0 },
    }
}

fn keyboard_preview_regions(fixture: &KeyboardPreviewFixture) -> Vec<ui_foundation::UiRect> {
    let mut regions = keyboard_settings::buttons()
        .into_iter()
        .map(|(_, rect, _)| rect)
        .collect::<Vec<_>>();
    regions.extend(
        fixture
            .bindings
            .iter()
            .enumerate()
            .filter(|(_, binding)| binding.kind != 0)
            .filter_map(|(key, _)| keyboard_settings::key_rect(key as u8)),
    );
    if fixture.quickslot_capture.is_some() {
        regions.extend((0..8).map(keyboard_settings::quickslot_rect));
    } else {
        regions.extend(
            keyboard_settings::tray_entries(&fixture.actions, &fixture.bindings)
                .into_iter()
                .filter(|(_, cell)| {
                    *cell >= fixture.first_row * 18 && *cell < (fixture.first_row + 2) * 18
                })
                .map(|(_, cell)| keyboard_settings::TRAY.cell(cell - fixture.first_row * 18)),
        );
    }
    regions
}

pub(super) fn run(
    screen: &str,
    output_dir: &Path,
    include_hitboxes: bool,
    map: &NxArchive,
    legacy_ui: &NxArchive,
    ui: &NxArchive,
    characters: &NxArchive,
    npcs: &NxArchive,
    skills: &NxArchive,
    etc: &NxArchive,
    items: &NxArchive,
    mobs: &NxArchive,
    quests: &NxArchive,
    strings: &NxArchive,
    font: &fontdue::Font,
) -> Result<(), String> {
    fs::create_dir_all(output_dir)
        .map_err(|error| format!("could not create {}: {error}", output_dir.display()))?;

    if screen == "all" || screen.starts_with("panel-keyboard-settings") {
        write_keyboard_art_catalog(ui, skills, items, characters, font, output_dir)?;
    }
    write_asset_catalog(ui, output_dir)?;
    write_typography_preview(font, output_dir)?;

    let screens: &[&str] = if screen == "all" {
        super::ui_catalog::CASES
    } else if super::ui_catalog::CASES.contains(&screen) {
        std::slice::from_ref(&screen)
    } else {
        return Err(format!(
            "unknown UI preview {screen:?}; use --help to list preview names"
        ));
    };

    for name in screens {
        if *name == "hud-active-skill-tooltip-widescreen" {
            write_widescreen_skill_tooltip_preview(
                output_dir, map, characters, skills, strings, font,
            )?;
            continue;
        }
        if *name == "hud-widescreen-layout" {
            write_widescreen_layout_preview(output_dir, map, legacy_ui, characters, font)?;
            continue;
        }
        if *name == "panel-menu-comparison" {
            write_menu_comparison_preview(
                output_dir, map, legacy_ui, ui, characters, npcs, skills, etc, items, mobs, quests,
                strings, font,
            )?;
            continue;
        }
        if *name == "page-cash-shop-widescreen" {
            write_widescreen_cash_shop_preview(
                output_dir, ui, etc, items, characters, strings, font,
            )?;
            continue;
        }
        if let Some(base_screen) = widescreen_login_preview_base(name) {
            let scene = build_scene(
                base_screen,
                map,
                legacy_ui,
                ui,
                characters,
                items,
                skills,
                etc,
                strings,
                font,
            )?;
            write_widescreen_login_preview(output_dir, name, scene)?;
            continue;
        }
        if name.starts_with("page-cash-shop") {
            let variant = match *name {
                "page-cash-shop" => "catalog",
                "page-cash-shop-search" => "search",
                "page-cash-shop-equip" => "equip",
                "page-cash-shop-equip-all" => "equip-all",
                "page-cash-shop-etc" => "etc",
                "page-cash-shop-pet-misc" => "pet-misc",
                "page-cash-shop-packages" => "packages",
                "page-cash-shop-equip-face" => "equip-face",
                "page-cash-shop-equip-notice" => "equip-notice",
                "page-cash-shop-long-names" => "long-names",
                "page-cash-shop-use-exp" => "use-exp",
                "page-cash-shop-use-gachapon" => "use-gachapon",
                "page-cash-shop-background-2" => "background-2",
                "page-cash-shop-background-3" => "background-3",
                "page-cash-shop-climbing" => "climbing",
                "page-cash-shop-pet-gear" => "pet-gear",
                "page-cash-shop-remove-all" => "remove-all",
                "page-cash-shop-tooltip" => "catalog-tooltip",
                "page-cash-shop-locker" => "locker",
                "page-cash-shop-coupon" => "coupon",
                "page-cash-shop-coupon-pending" => "coupon-pending",
                "page-cash-shop-coupon-error" => "coupon-error",
                "page-cash-shop-confirmation" => "confirmation",
                _ => unreachable!("cash shop screen name was validated above"),
            };
            let scene = super::cash_shop_ui::render_preview(
                variant, ui, font, etc, items, characters, strings,
            )?;
            let base = scene.pixels;
            write_reference_artifacts(output_dir, name, &base, None)?;
            let annotated = include_hitboxes.then(|| {
                let mut image = base.clone();
                for (index, region) in scene.hit_regions.iter().enumerate() {
                    draw_rect_outline(
                        &mut image,
                        CANVAS_WIDTH,
                        CANVAS_HEIGHT,
                        SpriteRect {
                            x: region.bounds.x,
                            y: region.bounds.y,
                            width: region.bounds.width,
                            height: region.bounds.height,
                            blend_mode: BlendMode::Alpha,
                        },
                        hitbox_color(index),
                    );
                }
                image
            });
            let report = format!(
                "Screen: {name}\nCanvas: {CANVAS_WIDTH}x{CANVAS_HEIGHT}\nRenderer: live Cash Shop {variant} renderer\nInteractive regions: {}\n",
                scene.hit_regions.len()
            );
            let preview_name = preview_stem(name);
            let report_path = output_dir.join(format!("{preview_name}-layout.txt"));
            fs::write(&report_path, report.as_bytes())
                .map_err(|error| format!("could not write {}: {error}", report_path.display()))?;
            print!("{report}");

            for (width, height) in PREVIEW_SIZES {
                let resized = scale_to_viewport(&base, width, height);
                let path = preview_path(output_dir, name, width, height);
                write_png(&path, width, height, &resized)
                    .map_err(|error| format!("could not write {}: {error}", path.display()))?;
            }
            if let Some(annotated) = annotated.as_ref() {
                let path = output_dir.join(format!("{preview_name}-hitboxes-1024x768.png"));
                write_png(&path, CANVAS_WIDTH, CANVAS_HEIGHT, annotated)
                    .map_err(|error| format!("could not write {}: {error}", path.display()))?;
            }
            continue;
        }
        use MonsterBookPreview::{Cards, Category, Detail, Search, Sets};
        use monster_book::DetailTab::{Habitat, Loot, Overview};
        let monster_book_preview = match *name {
            "panel-monster-book" => Some(Cards(1)),
            "panel-monster-book-summary" => Some(Cards(0)),
            "panel-monster-book-category" => Some(Category),
            "panel-monster-book-search" => Some(Search),
            "panel-monster-book-sets" => Some(Sets),
            "panel-monster-book-detail" => Some(Detail(0, Overview)),
            "panel-monster-book-detail-move" => Some(Detail(1, Overview)),
            "panel-monster-book-detail-die" => Some(Detail(2, Overview)),
            "panel-monster-book-loot" => Some(Detail(0, Loot)),
            "panel-monster-book-habitat" => Some(Detail(0, Habitat)),
            _ => None,
        };
        let scene = if let Some(preview) = monster_book_preview {
            build_monster_book_scene(map, ui, items, characters, mobs, strings, font, preview)?
        } else if *name == "page-map-name-tags" {
            build_map_name_tags_preview(map, ui, characters, npcs, items, strings, font)?
        } else if *name == "panel-item-inventory-tabs" {
            build_inventory_tabs_scene(map, legacy_ui, characters, items, strings, font)?
        } else if name.starts_with("panel-item-inventory") {
            build_inventory_panel_scene(name, map, legacy_ui, characters, items, strings, font)?
        } else if let Some(tab) = equipment_preview_tab(name) {
            build_equipment_panel_scene(
                name,
                tab,
                match *name {
                    "panel-equipment-inventory-scroll-drop" => Some(2_043_000),
                    "panel-equipment-inventory-pet-scroll-drop" => Some(2_048_000),
                    _ => None,
                },
                map,
                legacy_ui,
                characters,
                items,
                strings,
                font,
            )?
        } else if *name == "panel-pet-item-filter" {
            build_pet_item_filter_scene(map, legacy_ui, characters, items, strings, font)?
        } else if name.starts_with("panel-merchant-") || *name == "panel-personal-shop" {
            build_merchant_panel_scene(name, map, legacy_ui, characters, items, strings, font)?
        } else if name.starts_with("panel-trade-room") {
            build_trade_panel_scene(name, map, legacy_ui, characters, items, strings, font)?
        } else if name.starts_with("panel-npc-shop") {
            build_npc_shop_panel_scene(
                name, map, legacy_ui, npcs, characters, items, strings, font,
            )?
        } else if *name == "panel-npc-storage" {
            build_storage_panel_scene(map, legacy_ui, npcs, characters, items, strings, font)?
        } else if name.starts_with("panel-item-tooltip") {
            build_item_tooltip_scene(name, map, characters, items, strings, font)?
        } else if *name == "panel-quest-helper" {
            build_quest_helper_panel_scene(map, legacy_ui, characters, font)?
        } else if *name == "panel-quest-helper-with-quest-log" {
            build_quest_helper_with_quest_log_scene(
                map, legacy_ui, quests, strings, characters, npcs, font,
            )?
        } else if matches!(
            *name,
            "panel-quests"
                | "panel-quests-storybook"
                | "panel-quests-available"
                | "panel-quests-collapsed"
                | "panel-quests-detail"
                | "panel-quests-detail-flow"
                | "panel-quests-detail-scrolled"
                | "panel-quests-forfeit-confirmation"
        ) {
            build_quest_log_panel_scene(
                name, map, legacy_ui, quests, strings, characters, npcs, font,
            )?
        } else if matches!(
            *name,
            "panel-npc-chat"
                | "panel-npc-chat-holy-stone"
                | "panel-npc-chat-inventory"
                | "panel-npc-chat-long"
                | "panel-npc-chat-long-scrolled"
                | "panel-npc-chat-tutorial"
                | "panel-npc-chat-icarus"
                | "panel-npc-chat-player-name"
                | "panel-npc-chat-menu"
                | "panel-npc-chat-quest-reward"
                | "panel-npc-chat-option"
                | "panel-npc-chat-multiline-options"
                | "panel-npc-chat-quiz"
                | "panel-npc-chat-feedback"
                | "panel-npc-chat-linked-text"
                | "panel-npc-chat-navigation"
                | "panel-npc-chat-text-input"
                | "panel-npc-chat-number-input"
                | "panel-npc-chat-style"
                | "panel-npc-chat-face-style"
        ) {
            let backdrop = if *name == "panel-npc-chat-icarus" {
                "page-kerning-city"
            } else {
                "page-first-map"
            };
            let mut scene = build_scene(
                backdrop, map, legacy_ui, ui, characters, items, skills, etc, strings, font,
            )?;
            let (pixels, (x, y, width, height)) = if *name != "panel-npc-chat" {
                let (npc_id, message_type, navigation, raw_text) = match *name {
                    "panel-npc-chat-long" | "panel-npc-chat-long-scrolled" => (2004, 0, None,
                        (1..=18).map(|index| format!("Line {index}: A longer dialogue\nshould remain inside the window.\n")).collect()),
                    "panel-npc-chat-holy-stone" => (2_030_006, 0, None,
                        "Bring me a Dark Crystal to proceed with the trial.".to_owned()),
                    "panel-npc-chat-menu" => {
                        let choices = vec![NpcQuestChoice { quest_id: 1038, side: 1, ready: true },
                            NpcQuestChoice { quest_id: 1040, side: 0, ready: true }];
                        let (text, _) = super::client_npc_interaction::npc_quest_menu(quests, 1, choices);
                        (12000, 4, None, text)
                    }
                    "panel-npc-chat-quest-reward" => {
                        let choice = NpcQuestChoice { quest_id: 3608, side: 1, ready: true };
                        let character = preview_character();
                        let rewards = quest_reward_choices(3608, quests, strings, &character, &mut HashMap::new());
                        let (text, _) = super::client_npc_interaction::npc_quest_reward_menu(choice, &rewards);
                        (2071001, 4, None, text)
                    }
                    "panel-npc-chat-option" => (fixture_named_id(strings, "Npc.img", "Robin", 2007), 4, None,
                        "That is correct! You can only start raising your HP and MP using your AP after making the first job advancement. You can't do that right now. Next question! You may be a beginner right now, but after you reach a certain level, you can make a job advancement. Normally, you have to be at Level 10 to choose a job. Which one do you want?\\n\\n#L0#Warrior#l\\n#L1#Magician#l\\n#L2#Bowman#l\\n#L3#Thief#l".to_owned()),
                    "panel-npc-chat-multiline-options" => (fixture_named_id(strings, "Npc.img", "Robin", 2007), 4, None,
                        "Choose a topic:\\n#L0#The Reason Behind the Mushroom\\nStudies#l\\n#L1#Talk#l".to_owned()),
                    "panel-npc-chat-quiz" => (2003, 4, None,
                        quest_dialogue_pages(quests, "Say.img/1036/1")[2].clone()),
                    "panel-npc-chat-feedback" => (12101, 0, None,
                        nx_string_value(quests, "Say.img/1009/1/stop/0/1").unwrap()),
                    "panel-npc-chat-linked-text" => (2004, 0, None,
                        r##"-
#L0# @help - Show available commands.#l
#L1# @commands - Show available commands.#l
#L2# @droplimit - Check drop limit of current map.#l
#L3# @time - Show current server time.#l
#L4# @town - List visited towns or teleport to one by name or map ID.#l
#L5# @towns - List visited towns or teleport to one by name or map ID.#l
#L6# @credits - Show credits. These people made the server possible.#l
#L7#"##.to_owned()),
                    "panel-npc-chat-player-name" => (2_012_006, 0, Some((false, true)),
                        "Ok #h #, I will send you to the platform for #bStation Tunnel <To Ariant>#k.".to_owned()),
                    "panel-npc-chat-icarus" => (1_052_106, 0, None,
                        nx_string_value(quests, "Say.img/28272/0/yes/0")
                            .ok_or("missing Icarus's Octopus quest dialogue")?),
                    "panel-npc-chat-style" | "panel-npc-chat-face-style" => (1012100, 7, None,
                        "I can totally change up your hairstyle and make it look so good. With your coupon, I will take care of the rest. Choose the style of your liking!".to_owned()),
                    "panel-npc-chat-text-input" => (2004, 2, None,
                        "What would you like to say?".to_owned()),
                    "panel-npc-chat-number-input" => (2004, 3, None,
                        "So, you want me to make some Adamantium Plates? In that case, how many do you want me to make?".to_owned()),
                    "panel-npc-chat-navigation" => (22000, 0, Some((true, true)),
                        "Take this ship to Victoria Island. Once you leave Maple Island, you cannot return.".to_owned()),
                    _ => (2004, 12, None,
                        quest_dialogue_pages(quests, "Say.img/1035/0").last().cloned()
                            .ok_or("missing Todd tutorial dialogue")?),
                };
                let (text, icons) = format_npc_dialogue_text(
                    &raw_text,
                    "Mapler",
                    strings,
                    &mut HashMap::new(),
                    items,
                    characters,
                    skills,
                    ui,
                    &mut HashMap::new(),
                );
                let styles: &[i32] = if *name == "panel-npc-chat-face-style" {
                    &[20000, 20001, 20002, 20003, 20004]
                } else {
                    &[30030, 30040, 30050, 30060, 30070]
                };
                let (plain, selections) = if message_type == 4 {
                    parse_npc_selections(&text)
                } else if message_type == 7 {
                    (
                        strip_npc_selection_markup(&text),
                        npc_style_selections(styles, strings),
                    )
                } else {
                    (strip_npc_selection_markup(&text), Vec::new())
                };
                let npc_id = if *name == "panel-npc-chat-number-input" {
                    fixture_named_id(strings, "Npc.img", "Mr. Thunder", 2004)
                } else {
                    npc_id
                };
                let number_bounds = (*name == "panel-npc-chat-number-input").then_some((1, 1, 7));
                let (mut pixels, panel, mut buttons, _, _) = render_npc_dialogue(
                    font,
                    legacy_ui,
                    npcs,
                    strings,
                    npc_id,
                    0,
                    message_type,
                    navigation,
                    number_bounds,
                    &plain,
                    if *name == "panel-npc-chat-long-scrolled" {
                        usize::MAX
                    } else {
                        0
                    },
                    &icons,
                    &selections,
                    0,
                    0,
                    None,
                    match *name {
                        "panel-npc-chat-text-input" => "Hello Maple World",
                        "panel-npc-chat-number-input" => "1",
                        _ => "",
                    },
                );
                if message_type == 7 {
                    render_npc_style_preview(
                        &mut pixels,
                        &mut buttons,
                        legacy_ui,
                        characters,
                        Some(&fixture_look()),
                        styles.first().copied(),
                    );
                }
                (pixels, (panel.x, panel.y, panel.width, panel.height))
            } else {
                super::render_npc_dialogue_preview(font, legacy_ui, npcs, strings)
            };
            scene.sprites.push(DecodedSprite {
                texture_key: "native-npc-dialogue-preview".to_owned(),
                rect: SpriteRect {
                    x,
                    y,
                    width,
                    height,
                    blend_mode: BlendMode::Alpha,
                },
                depth_order: 0,
                texture_width: width.round() as u32,
                texture_height: height.round() as u32,
                pixels: Arc::from(pixels),
            });
            if *name == "panel-npc-chat-inventory" {
                let inventory = preview_inventory();
                let pixels = super::render_inventory_panel(
                    font,
                    &inventory,
                    openstory_protocol::InventoryType::Use,
                    0,
                    None,
                    None,
                    None,
                    None,
                    &HashSet::new(),
                    legacy_ui,
                    items,
                    characters,
                    strings,
                    &mut HashMap::new(),
                    &mut HashMap::new(),
                );
                scene.sprites.push(DecodedSprite {
                    texture_key: "native-npc-chat-inventory-preview".to_owned(),
                    rect: SpriteRect {
                        x: super::INVENTORY_PANEL_X,
                        y: super::INVENTORY_PANEL_Y,
                        width: super::INVENTORY_PANEL_WIDTH as f32,
                        height: super::INVENTORY_PANEL_HEIGHT as f32,
                        blend_mode: BlendMode::Alpha,
                    },
                    depth_order: 1,
                    texture_width: super::INVENTORY_PANEL_WIDTH,
                    texture_height: super::INVENTORY_PANEL_HEIGHT,
                    pixels: Arc::from(pixels),
                });
            }
            scene
        } else if *name == "panel-revive-character" {
            let mut scene = build_scene(
                "page-first-map",
                map,
                legacy_ui,
                ui,
                characters,
                items,
                skills,
                etc,
                strings,
                font,
            )?;
            let pixels = super::render_death_notice(font, legacy_ui, false);
            scene.sprites.push(DecodedSprite {
                texture_key: "native-revive-preview".to_owned(),
                rect: SpriteRect {
                    x: 0.0,
                    y: 0.0,
                    width: CANVAS_WIDTH as f32,
                    height: CANVAS_HEIGHT as f32,
                    blend_mode: BlendMode::Alpha,
                },
                depth_order: 0,
                texture_width: CANVAS_WIDTH,
                texture_height: CANVAS_HEIGHT,
                pixels: Arc::from(pixels),
            });
            scene
        } else if *name == "hud-clock" || *name == "hud-clock-long" {
            let panel = super::ui_clock::render(
                ui,
                map,
                super::ui_clock::ClockState::Countdown {
                    remaining_seconds: if *name == "hud-clock-long" {
                        2 * 3600 + 3 * 60 + 7
                    } else {
                        83 * 60 + 7
                    },
                    elapsed: Duration::ZERO,
                },
            )?;
            let mut sprites = gameplay_backdrop(map, characters, font)?;
            sprites.push(DecodedSprite {
                texture_key: "native-clock-preview".to_owned(),
                rect: SpriteRect {
                    x: panel.x,
                    y: panel.y,
                    width: panel.width as f32,
                    height: panel.height as f32,
                    blend_mode: BlendMode::Alpha,
                },
                depth_order: 0,
                texture_width: panel.width,
                texture_height: panel.height,
                pixels: Arc::from(panel.pixels),
            });
            LoginSceneAssets {
                sprites,
                actions: Vec::new(),
                map_scene: None,
                animated_art: Vec::new(),
                login_buttons: Vec::new(),
                save_id_indicator_draws: None,
            }
        } else if *name == "panel-wedding" {
            let panel = build_wedding_panel(ui, font, 83)?;
            let mut sprites = gameplay_backdrop(map, characters, font)?;
            sprites.push(DecodedSprite {
                texture_key: "native-wedding-preview".to_owned(),
                rect: SpriteRect {
                    x: (CANVAS_WIDTH - WEDDING_INVITATION_WIDTH as u32) as f32 * 0.5,
                    y: (CANVAS_HEIGHT - WEDDING_PANEL_HEIGHT as u32) as f32 * 0.5,
                    width: WEDDING_PANEL_WIDTH as f32,
                    height: WEDDING_PANEL_HEIGHT as f32,
                    blend_mode: BlendMode::Alpha,
                },
                depth_order: 0,
                texture_width: WEDDING_PANEL_WIDTH as u32,
                texture_height: WEDDING_PANEL_HEIGHT as u32,
                pixels: Arc::from(panel.pixels),
            });
            LoginSceneAssets {
                sprites,
                actions: Vec::new(),
                map_scene: None,
                animated_art: Vec::new(),
                login_buttons: Vec::new(),
                save_id_indicator_draws: None,
            }
        } else if name.starts_with("panel-rps") {
            let mut game = RpsGameRuntime::new();
            game.phase = RpsGamePhase::Result;
            game.player_choice = Some(0);
            game.opponent_choice = Some(match *name {
                "panel-rps-lose" => 1,
                "panel-rps-draw" => 0,
                _ => 2,
            });
            game.result = Some(match *name {
                "panel-rps-lose" => 0,
                "panel-rps-draw" => 2,
                _ => 1,
            });
            if *name == "panel-rps-selecting" {
                game.phase = RpsGamePhase::Selecting;
            }
            game.wins = 1;
            if *name == "panel-rps-waiting" {
                game.phase = RpsGamePhase::Waiting;
                game.wins = 0;
            }
            game.hovered = Some(RpsGameButton::Retry);
            let pixels = render_rps_game_panel(ui, font, &game)?;
            let mut sprites = gameplay_backdrop(map, characters, font)?;
            sprites.push(DecodedSprite {
                texture_key: "native-rps-preview".to_owned(),
                rect: SpriteRect {
                    x: 0.0,
                    y: 0.0,
                    width: CANVAS_WIDTH as f32,
                    height: CANVAS_HEIGHT as f32,
                    blend_mode: BlendMode::Alpha,
                },
                depth_order: 0,
                texture_width: CANVAS_WIDTH,
                texture_height: CANVAS_HEIGHT,
                pixels: Arc::from(pixels),
            });
            LoginSceneAssets {
                sprites,
                actions: Vec::new(),
                map_scene: None,
                animated_art: Vec::new(),
                login_buttons: Vec::new(),
                save_id_indicator_draws: None,
            }
        } else if *name == "panel-event-list" {
            let events = vec![
                EventListEntry {
                    event: openstory_protocol::ServerEventInfo {
                        type_id: 0,
                        name: "Double EXP Weekend".to_owned(),
                        description: "Earn bonus experience while exploring Maple World."
                            .to_owned(),
                        seconds_remaining: 5_840,
                        multiplier: 200,
                        has_item_rewards: false,
                        rewards: Vec::new(),
                    },
                    peak_duration: 14_400,
                },
                EventListEntry {
                    event: openstory_protocol::ServerEventInfo {
                        type_id: 1,
                        name: "Mushroom Festival".to_owned(),
                        description: "Collect festival tokens and trade them for prizes."
                            .to_owned(),
                        seconds_remaining: 3_000,
                        multiplier: 100,
                        has_item_rewards: true,
                        rewards: vec![
                            openstory_protocol::EventReward {
                                item_id: 2_000_000,
                                quantity: 5,
                            },
                            openstory_protocol::EventReward {
                                item_id: 2_040_000,
                                quantity: 2,
                            },
                        ],
                    },
                    peak_duration: 7_200,
                },
                EventListEntry {
                    event: openstory_protocol::ServerEventInfo {
                        type_id: 2,
                        name: "Maple Story Anniversary".to_owned(),
                        description: "A celebration is coming soon to every town.".to_owned(),
                        seconds_remaining: -1,
                        multiplier: 100,
                        has_item_rewards: false,
                        rewards: Vec::new(),
                    },
                    peak_duration: 0,
                },
            ];
            let panel = build_event_list_panel(
                legacy_ui,
                font,
                strings,
                &mut HashMap::new(),
                &events,
                0,
                Some(0),
                true,
            )?;
            let mut sprites = gameplay_backdrop(map, characters, font)?;
            sprites.push(DecodedSprite {
                texture_key: "native-event-list-preview".to_owned(),
                rect: SpriteRect {
                    x: EVENT_LIST_PANEL_X,
                    y: EVENT_LIST_PANEL_Y,
                    width: EVENT_LIST_PANEL_WIDTH as f32,
                    height: EVENT_LIST_PANEL_HEIGHT as f32,
                    blend_mode: BlendMode::Alpha,
                },
                depth_order: 0,
                texture_width: EVENT_LIST_PANEL_WIDTH as u32,
                texture_height: EVENT_LIST_PANEL_HEIGHT as u32,
                pixels: Arc::from(panel.pixels),
            });
            LoginSceneAssets {
                sprites,
                actions: Vec::new(),
                map_scene: None,
                animated_art: Vec::new(),
                login_buttons: Vec::new(),
                save_id_indicator_draws: None,
            }
        } else if *name == "panel-dragon" {
            let mut dragon_sprites = Vec::new();
            let frames = append_dragon_animation(
                &mut dragon_sprites,
                mobs,
                2215,
                &mut MapArtCache::default(),
            )?;
            let range = frames
                .first()
                .map(|frame| frame.sprites.clone())
                .ok_or_else(|| "v83 Evan dragon has no drawable stand frame".to_owned())?;
            let mut sprites = gameplay_backdrop(map, characters, font)?;
            sprites.extend(
                dragon_sprites
                    .into_iter()
                    .skip(range.start)
                    .take(range.len()),
            );
            LoginSceneAssets {
                sprites,
                actions: Vec::new(),
                map_scene: None,
                animated_art: Vec::new(),
                login_buttons: Vec::new(),
                save_id_indicator_draws: None,
            }
        } else if matches!(
            *name,
            "panel-monster-carnival" | "panel-monster-carnival-side"
        ) {
            let mut state = super::monster_carnival::State::default();
            state.side_view = *name == "panel-monster-carnival-side";
            state.team = Some(0);
            state.my_cp = 32;
            state.my_total_cp = 50;
            state.enemy_cp = 27;
            state.enemy_total_cp = 50;
            state.summon_counts = [2, 1, 3, 0];
            let panel = super::monster_carnival::render_state(legacy_ui, font, &state)?;
            let mut sprites = gameplay_backdrop(map, characters, font)?;
            sprites.push(DecodedSprite {
                texture_key: "native-monster-carnival-preview".to_owned(),
                rect: SpriteRect {
                    x: state.x,
                    y: state.y,
                    width: panel.width as f32,
                    height: panel.height as f32,
                    blend_mode: BlendMode::Alpha,
                },
                depth_order: 0,
                texture_width: panel.width,
                texture_height: panel.height,
                pixels: Arc::from(panel.pixels),
            });
            LoginSceneAssets {
                sprites,
                actions: Vec::new(),
                map_scene: None,
                animated_art: Vec::new(),
                login_buttons: Vec::new(),
                save_id_indicator_draws: None,
            }
        } else if *name == "hud-avatar-megaphone" {
            let mut sprites = gameplay_backdrop(map, characters, font)?;
            let x = CANVAS_WIDTH as f32 - super::avatar_megaphone::PANEL_WIDTH as f32 + 4.0;
            let y = 4.0;
            super::append_sprite(
                &mut sprites,
                map,
                "MapHelper.img/AvatarMegaphone/Burning/0",
                x,
                y,
                1.0,
            )?;
            let lines = vec![
                "Greetings from MapleStory!".to_owned(),
                "The first three rows appear".to_owned(),
                "in this v83 banner.".to_owned(),
                "This fourth line is dropped.".to_owned(),
            ];
            let text_pixels =
                super::avatar_megaphone::render_text(map, font, "PreviewHero", &lines)?;
            sprites.push(DecodedSprite {
                texture_key: "native-avatar-megaphone-preview:text".to_owned(),
                rect: SpriteRect {
                    x,
                    y,
                    width: super::avatar_megaphone::PANEL_WIDTH as f32,
                    height: super::avatar_megaphone::PANEL_HEIGHT as f32,
                    blend_mode: BlendMode::Alpha,
                },
                depth_order: 0,
                texture_width: super::avatar_megaphone::PANEL_WIDTH,
                texture_height: super::avatar_megaphone::PANEL_HEIGHT,
                pixels: Arc::from(text_pixels),
            });
            append_character_preview(
                &mut sprites,
                characters,
                &preview_character().look,
                x + 70.0,
                y + 92.0,
                1.0,
                false,
                &mut MapArtCache::default(),
            )?;
            if let Some((width, height, pixels)) =
                decode_nx_icon(skills, "100.img/skill/1001004/icon")
            {
                let pixels = super::render_buff_list_pixels(&[(
                    width,
                    height,
                    pixels,
                    Some(std::time::Duration::from_secs(83)),
                    180_000,
                    std::time::Duration::from_secs(97),
                )]);
                sprites.push(DecodedSprite {
                    texture_key: "buff-icon:banner-overlay-preview".to_owned(),
                    rect: SpriteRect {
                        x: 0.0,
                        y: BUFF_LIST_Y,
                        width: CANVAS_WIDTH as f32,
                        height: 32.0,
                        blend_mode: BlendMode::Alpha,
                    },
                    depth_order: 1,
                    texture_width: CANVAS_WIDTH,
                    texture_height: 32,
                    pixels: Arc::from(pixels),
                });
            }
            LoginSceneAssets {
                sprites,
                actions: Vec::new(),
                map_scene: None,
                animated_art: Vec::new(),
                login_buttons: Vec::new(),
                save_id_indicator_draws: None,
            }
        } else if *name == "panel-quit-confirmation" {
            let mut sprites = gameplay_backdrop(map, characters, font)?;
            let dim_pixels: Arc<[u8]> = Arc::from([0_u8, 0, 0, 140]);
            sprites.push(DecodedSprite {
                texture_key: "native-quit-confirmation-preview:dim".to_owned(),
                rect: SpriteRect {
                    x: 0.0,
                    y: 0.0,
                    width: CANVAS_WIDTH as f32,
                    height: CANVAS_HEIGHT as f32,
                    blend_mode: BlendMode::Alpha,
                },
                depth_order: 0,
                texture_width: 1,
                texture_height: 1,
                pixels: dim_pixels,
            });
            let (dialog, _) = build_quit_confirmation_sprites(legacy_ui, font)
                .or_else(|_| build_quit_confirmation_sprites(ui, font))?;
            sprites.extend(dialog);
            LoginSceneAssets {
                sprites,
                actions: Vec::new(),
                map_scene: None,
                animated_art: Vec::new(),
                login_buttons: Vec::new(),
                save_id_indicator_draws: None,
            }
        } else if matches!(
            *name,
            "panel-character-delete-confirmation" | "panel-character-delete-final-confirmation"
        ) {
            let character_list = openstory_protocol::CharacterList {
                channel_id: 0,
                characters: vec![openstory_protocol::CharacterInfo {
                    id: 1,
                    stats: openstory_protocol::CharacterStats {
                        name: "Ommlettes".to_owned(),
                        level: 12,
                        job: 400,
                        strength: 4,
                        dexterity: 25,
                        intelligence: 4,
                        luck: 47,
                        fame: 0,
                        rank: Some((1, 0)),
                        ..Default::default()
                    },
                    look: fixture_look(),
                }],
                pic_state: 2,
                slots: 6,
            };
            let mut scene = load_character_selection_scene(
                map,
                legacy_ui,
                characters,
                items,
                &character_list,
                0,
                0,
                None,
                font,
                None,
                &mut LoginBackdropCache::default(),
            )?;
            scene.sprites.push(DecodedSprite {
                texture_key: format!("native-character-delete-preview:{name}:dim"),
                rect: SpriteRect {
                    x: 0.0,
                    y: 0.0,
                    width: CANVAS_WIDTH as f32,
                    height: CANVAS_HEIGHT as f32,
                    blend_mode: BlendMode::Alpha,
                },
                depth_order: 0,
                texture_width: 1,
                texture_height: 1,
                pixels: Arc::from([0_u8, 0, 0, 140]),
            });
            let prompt = if *name == "panel-character-delete-confirmation" {
                "This will delete your character, do you want to continue?"
            } else {
                "Are you sure you want to delete your character?"
            };
            let (dialog, _) = build_character_delete_confirmation_sprites(legacy_ui, font, prompt)
                .or_else(|_| build_character_delete_confirmation_sprites(ui, font, prompt))?;
            scene.sprites.extend(dialog);
            scene
        } else if name.starts_with("panel-server-notice") || *name == "panel-tos-acceptance" {
            let mut sprites = gameplay_backdrop(map, characters, font)?;
            let dim_pixels: Arc<[u8]> = Arc::from([0_u8, 0, 0, 140]);
            sprites.push(DecodedSprite {
                texture_key: "native-server-notice-preview:dim".to_owned(),
                rect: SpriteRect {
                    x: 0.0,
                    y: 0.0,
                    width: CANVAS_WIDTH as f32,
                    height: CANVAS_HEIGHT as f32,
                    blend_mode: BlendMode::Alpha,
                },
                depth_order: 0,
                texture_width: 1,
                texture_height: 1,
                pixels: dim_pixels,
            });
            let message = if *name == "panel-tos-acceptance" {
                "Server Terms of Service required. Review them first. Click OK or Enter to accept; Escape cancels."
            } else if name.starts_with("panel-server-notice-long") {
                "The world will restart shortly for maintenance. Please finish your current activity and find a safe place. Characters will be disconnected during the restart. Your progress is saved by the server. Visit the announcements page for more information. Thank you for playing."
            } else {
                "The server will restart in five minutes. Please move to a safe place."
            };
            let page = usize::from(name.ends_with("-page2"));
            let (width, height, pixels, panel, _, _) =
                build_server_notice_art(legacy_ui, font, message, page)
                    .or_else(|_| build_server_notice_art(ui, font, message, page))?;
            sprites.push(DecodedSprite {
                texture_key: "native-server-notice-preview:dialog".to_owned(),
                rect: panel,
                depth_order: 0,
                texture_width: width,
                texture_height: height,
                pixels: Arc::from(pixels),
            });
            LoginSceneAssets {
                sprites,
                actions: Vec::new(),
                map_scene: None,
                animated_art: Vec::new(),
                login_buttons: Vec::new(),
                save_id_indicator_draws: None,
            }
        } else if name.starts_with("hud-minimap-") {
            build_minimap_scene(name, map, ui, strings, font)?
        } else {
            build_scene(
                name, map, legacy_ui, ui, characters, items, skills, etc, strings, font,
            )?
        };
        let base = compose_scene(&scene.sprites, CANVAS_WIDTH, CANVAS_HEIGHT);
        write_reference_artifacts(output_dir, name, &base, Some(&scene))?;
        let annotated = include_hitboxes.then(|| {
            let mut image = base.clone();
            for (index, action) in scene.actions.iter().enumerate() {
                draw_rect_outline(
                    &mut image,
                    CANVAS_WIDTH,
                    CANVAS_HEIGHT,
                    action.rect,
                    hitbox_color(index),
                );
            }
            for sprite in &scene.sprites {
                if sprite.texture_key.starts_with("nx-window:") {
                    draw_rect_outline(
                        &mut image,
                        CANVAS_WIDTH,
                        CANVAS_HEIGHT,
                        sprite.rect,
                        [240, 240, 240, 220],
                    );
                }
            }
            if *name == "panel-game-menu"
                && let Some(menu) = scene
                    .sprites
                    .iter()
                    .find(|sprite| sprite.texture_key == "rendered-window:game-menu")
            {
                let regions = (0..GAME_MENU_ROWS.len())
                    .map(game_menu_row)
                    .chain([GAME_MENU_CLOSE]);
                for (index, rect) in regions.enumerate() {
                    draw_rect_outline(
                        &mut image,
                        CANVAS_WIDTH,
                        CANVAS_HEIGHT,
                        SpriteRect {
                            x: menu.rect.x + rect.x,
                            y: menu.rect.y + rect.y,
                            width: rect.width,
                            height: rect.height,
                            blend_mode: BlendMode::Alpha,
                        },
                        hitbox_color(index),
                    );
                }
            }
            if name.starts_with("panel-keyboard-settings") {
                let fixture = keyboard_preview_fixture(name);
                for (index, rect) in keyboard_preview_regions(&fixture).into_iter().enumerate() {
                    draw_rect_outline(
                        &mut image,
                        CANVAS_WIDTH,
                        CANVAS_HEIGHT,
                        SpriteRect {
                            x: KEY_CONFIG_PANEL_X + rect.x,
                            y: KEY_CONFIG_PANEL_Y + rect.y,
                            width: rect.width,
                            height: rect.height,
                            blend_mode: BlendMode::Alpha,
                        },
                        hitbox_color(index),
                    );
                }
            }
            if name.starts_with("hud-quickslot")
                && let Some(sprite) = scene
                    .sprites
                    .iter()
                    .find(|sprite| sprite.texture_key == "quickslots:preview")
            {
                let panel = ui_foundation::UiRect::new(
                    sprite.rect.x,
                    sprite.rect.y,
                    sprite.rect.width,
                    sprite.rect.height,
                );
                let slots = (0..8).map(|slot| {
                    let cell = ui_foundation::QUICKSLOT_GRID.cell(slot);
                    ui_foundation::UiRect::new(
                        panel.x + cell.x,
                        panel.y + cell.y,
                        cell.width,
                        cell.height,
                    )
                });
                for (index, rect) in slots
                    .chain(ui_foundation::quickslot_drag_edges(panel))
                    .enumerate()
                {
                    draw_rect_outline(
                        &mut image,
                        CANVAS_WIDTH,
                        CANVAS_HEIGHT,
                        SpriteRect {
                            x: rect.x,
                            y: rect.y,
                            width: rect.width,
                            height: rect.height,
                            blend_mode: BlendMode::Alpha,
                        },
                        hitbox_color(index),
                    );
                }
            }
            if equipment_preview_tab(name).is_some()
                || matches!(
                    *name,
                    "panel-skill-inventory"
                        | "panel-skill-inventory-cooldown"
                        | "panel-skill-inventory-disabled"
                        | "panel-skill-inventory-beginner"
                        | "panel-skill-inventory-beginner-job"
                        | "panel-stats"
                        | "panel-stats-auto-assign"
                        | "panel-stats-detail"
                )
            {
                let (x, y, regions) = if *name == "panel-stats-auto-assign" {
                    let dialog = status_auto_assign_dialog_rect();
                    let [accept, cancel] = status_auto_assign_buttons();
                    (
                        dialog.x,
                        dialog.y,
                        vec![accept, cancel, STATUS_AUTO_ASSIGN_CLOSE],
                    )
                } else if matches!(
                    *name,
                    "panel-skill-inventory"
                        | "panel-skill-inventory-cooldown"
                        | "panel-skill-inventory-disabled"
                        | "panel-skill-inventory-beginner"
                        | "panel-skill-inventory-beginner-job"
                ) {
                    let mut regions = (0..3).map(ui_foundation::skill_tab).collect::<Vec<_>>();
                    regions
                        .extend((0..SKILL_BOOK_VISIBLE_ROWS).map(ui_foundation::skill_sp_button));
                    regions.extend(
                        (0..SKILL_BOOK_VISIBLE_ROWS).map(ui_foundation::skill_sp_max_button),
                    );
                    regions.push(ui_foundation::SKILL_MACRO_BUTTON);
                    regions.push(ui_foundation::SKILL_CLOSE_BUTTON);
                    (SKILL_BOOK_PANEL_X, SKILL_BOOK_PANEL_Y, regions)
                } else if let Some(tab) = equipment_preview_tab(name) {
                    (
                        EQUIPMENT_INVENTORY_PANEL_X,
                        EQUIPMENT_INVENTORY_PANEL_Y,
                        tab.hitboxes(&preview_equipment_tabs_inventory(name)),
                    )
                } else {
                    let mut regions = ui_foundation::status_ap_buttons()
                        .map(|(_, rect)| rect)
                        .to_vec();
                    regions.extend(ui_foundation::status_ap_max_buttons().map(|(_, rect)| rect));
                    regions.extend([
                        ui_foundation::STATUS_CLOSE_BUTTON,
                        ui_foundation::STATUS_AUTO_BUTTON,
                        ui_foundation::STATUS_DETAIL_BUTTON,
                    ]);
                    (STATUS_PANEL_X, STATUS_PANEL_Y, regions)
                };
                for (index, rect) in regions.into_iter().enumerate() {
                    draw_rect_outline(
                        &mut image,
                        CANVAS_WIDTH,
                        CANVAS_HEIGHT,
                        SpriteRect {
                            x: x + rect.x,
                            y: y + rect.y,
                            width: rect.width,
                            height: rect.height,
                            blend_mode: BlendMode::Alpha,
                        },
                        hitbox_color(index),
                    );
                }
            }
            if *name == "panel-pet-item-filter" {
                for (index, rect) in ui_pet_item_filter::hitboxes().into_iter().enumerate() {
                    draw_rect_outline(
                        &mut image,
                        CANVAS_WIDTH,
                        CANVAS_HEIGHT,
                        SpriteRect {
                            x: PET_ITEM_FILTER_PANEL_X + rect.x,
                            y: PET_ITEM_FILTER_PANEL_Y + rect.y,
                            width: rect.width,
                            height: rect.height,
                            blend_mode: BlendMode::Alpha,
                        },
                        hitbox_color(index),
                    );
                }
            }
            if *name == "panel-item-inventory" {
                let controls = [
                    ui_foundation::INVENTORY_GATHER_BUTTON,
                    ui_foundation::INVENTORY_SORT_BUTTON,
                    ui_foundation::INVENTORY_CLOSE_BUTTON,
                ];
                for (index, rect) in (0..5)
                    .map(ui_foundation::inventory_tab)
                    .chain(controls)
                    .enumerate()
                {
                    draw_rect_outline(
                        &mut image,
                        CANVAS_WIDTH,
                        CANVAS_HEIGHT,
                        SpriteRect {
                            x: super::INVENTORY_PANEL_X + rect.x,
                            y: super::INVENTORY_PANEL_Y + rect.y,
                            width: rect.width,
                            height: rect.height,
                            blend_mode: BlendMode::Alpha,
                        },
                        hitbox_color(index),
                    );
                }
                for row in 0..INVENTORY_SLOT_ROWS {
                    for column in 0..4 {
                        let index = 5 + row * 4 + column;
                        let cell = ui_foundation::INVENTORY_GRID.cell(row * 4 + column);
                        draw_rect_outline(
                            &mut image,
                            CANVAS_WIDTH,
                            CANVAS_HEIGHT,
                            SpriteRect {
                                x: super::INVENTORY_PANEL_X + cell.x,
                                y: super::INVENTORY_PANEL_Y + cell.y,
                                width: cell.width,
                                height: cell.height,
                                blend_mode: BlendMode::Alpha,
                            },
                            hitbox_color(index),
                        );
                    }
                }
                let meso = ui_foundation::INVENTORY_MESO_BUTTON;
                draw_rect_outline(
                    &mut image,
                    CANVAS_WIDTH,
                    CANVAS_HEIGHT,
                    SpriteRect {
                        x: super::INVENTORY_PANEL_X + meso.x,
                        y: super::INVENTORY_PANEL_Y + meso.y,
                        width: meso.width,
                        height: meso.height,
                        blend_mode: BlendMode::Alpha,
                    },
                    hitbox_color(29),
                );
            }
            if matches!(
                *name,
                "panel-quests"
                    | "panel-quests-available"
                    | "panel-quests-collapsed"
                    | "panel-quests-detail"
                    | "panel-quests-detail-flow"
                    | "panel-quests-detail-scrolled"
                    | "panel-quests-forfeit-confirmation"
            ) {
                let mut bounds = vec![ui_foundation::QUEST_LIST_CLOSE_BUTTON];
                bounds.extend((0..3).map(ui_foundation::quest_tab));
                if *name != "panel-quests-collapsed" {
                    bounds.extend([
                        ui_foundation::QUEST_DETAIL_CLOSE_BUTTON,
                        ui_foundation::QUEST_HELPER_BUTTON,
                    ]);
                    if *name == "panel-quests" {
                        bounds.push(ui_foundation::QUEST_FORFEIT_BUTTON);
                    }
                }
                for (index, bounds) in bounds.into_iter().enumerate() {
                    draw_rect_outline(
                        &mut image,
                        CANVAS_WIDTH,
                        CANVAS_HEIGHT,
                        SpriteRect {
                            x: super::QUEST_LOG_PANEL_X + bounds.x,
                            y: super::QUEST_LOG_PANEL_Y + bounds.y,
                            width: bounds.width,
                            height: bounds.height,
                            blend_mode: BlendMode::Alpha,
                        },
                        hitbox_color(3 + super::QUEST_LOG_VISIBLE_ROWS + index),
                    );
                }
                if *name == "panel-quests-forfeit-confirmation" {
                    let modal_bounds = [
                        super::quest_forfeit_close_button(),
                        super::quest_forfeit_action_buttons()[0],
                        super::quest_forfeit_action_buttons()[1],
                    ];
                    for (index, bounds) in modal_bounds.into_iter().enumerate() {
                        draw_rect_outline(
                            &mut image,
                            CANVAS_WIDTH,
                            CANVAS_HEIGHT,
                            SpriteRect {
                                x: super::QUEST_LOG_PANEL_X + bounds.x,
                                y: super::QUEST_LOG_PANEL_Y + bounds.y,
                                width: bounds.width,
                                height: bounds.height,
                                blend_mode: BlendMode::Alpha,
                            },
                            hitbox_color(index + 3),
                        );
                    }
                }
                for row in 0..super::QUEST_LOG_VISIBLE_ROWS {
                    let cell = ui_foundation::QUEST_GRID.cell(row);
                    draw_rect_outline(
                        &mut image,
                        CANVAS_WIDTH,
                        CANVAS_HEIGHT,
                        SpriteRect {
                            x: super::QUEST_LOG_PANEL_X + cell.x,
                            y: super::QUEST_LOG_PANEL_Y + cell.y,
                            width: cell.width,
                            height: cell.height,
                            blend_mode: BlendMode::Alpha,
                        },
                        hitbox_color(3 + row),
                    );
                }
            }
            image
        });

        let mut report = geometry_report(name, &scene, CANVAS_WIDTH, CANVAS_HEIGHT);
        if name.starts_with("panel-keyboard-settings") {
            let fixture = keyboard_preview_fixture(name);
            report.push_str(&format!(
                "Keyboard controls: {} (shared live geometry)\nNative panel: {}x{}\n",
                keyboard_preview_regions(&fixture).len(),
                KEY_CONFIG_PANEL_WIDTH,
                KEY_CONFIG_PANEL_HEIGHT
            ));
        }
        let preview_name = preview_stem(name);
        let report_path = output_dir.join(format!("{preview_name}-layout.txt"));
        fs::write(&report_path, report.as_bytes())
            .map_err(|error| format!("could not write {}: {error}", report_path.display()))?;
        print!("{report}");

        for (width, height) in PREVIEW_SIZES {
            let resized = scale_to_viewport(&base, width, height);
            let path = preview_path(output_dir, name, width, height);
            write_png(&path, width, height, &resized)
                .map_err(|error| format!("could not write {}: {error}", path.display()))?;
        }
        if let Some(annotated) = annotated.as_ref() {
            let path = output_dir.join(format!("{preview_name}-hitboxes-1024x768.png"));
            write_png(&path, CANVAS_WIDTH, CANVAS_HEIGHT, annotated)
                .map_err(|error| format!("could not write {}: {error}", path.display()))?;
        }
    }

    println!("UI previews saved in {}", output_dir.display());
    Ok(())
}

pub(super) fn preview_character() -> openstory_protocol::CharacterInfo {
    openstory_protocol::CharacterInfo {
        id: 1,
        stats: openstory_protocol::CharacterStats {
            name: "PreviewHero".to_owned(),
            level: 30,
            job: 0,
            strength: 35,
            dexterity: 28,
            intelligence: 10,
            luck: 12,
            hp: 850,
            max_hp: 1000,
            mp: 270,
            max_mp: 450,
            ability_points: 4,
            skill_points: 3,
            fame: 7,
            meso: Some(123_456),
            ..Default::default()
        },
        look: fixture_look(),
    }
}

fn preview_equipped_inventory() -> openstory_protocol::InventorySnapshot {
    openstory_protocol::InventorySnapshot {
        slot_maxima: [24; 5],
        equipped_slot_maximum: 59,
        items: [
            (1, 1_002_002),  // hat
            (5, 1_040_002),  // top
            (6, 1_060_002),  // bottom
            (7, 1_072_001),  // shoes
            (11, 1_302_000), // weapon
        ]
        .into_iter()
        .map(|(slot, item_id)| openstory_protocol::InventoryItem {
            inventory_type: openstory_protocol::InventoryType::Equipped,
            slot,
            item_id,
            count: 1,
            ..Default::default()
        })
        .collect(),
        ..Default::default()
    }
}

fn preview_skill_entry() -> SkillUiEntry {
    SkillUiEntry {
        id: 1_001_004,
        name: "Power Strike".to_owned(),
        level: 1,
        master_level: 0,
        max_level: 20,
        required_weapon: None,
        passive: false,
        attack: true,
        stat_buff: false,
        magic_damage: false,
        attack_count: 1,
        bullet_count: 0,
        mob_count: 1,
        damage_multiplier: 1.0,
        horizontal_range_multiplier: 1.0,
        attack_range: None,
        fixed_damage: None,
        mp_cost: 8,
        hp_cost: 0,
        bullet_cost: 0,
        item_requirement: None,
        requirements: Vec::new(),
    }
}

fn preview_skill_entries() -> Vec<SkillUiEntry> {
    [
        (1_001_004, "Power Strike", 1),
        (1_001_005, "Slash Blast", 5),
        (1_001_003, "Iron Body", 3),
        (1_000_003, "Improved MaxHP", 2),
        (1_000_002, "Improved Recovery", 1),
    ]
    .into_iter()
    .map(|(id, name, level)| {
        let mut entry = preview_skill_entry();
        entry.id = id;
        entry.name = name.to_owned();
        entry.level = level;
        entry
    })
    .collect()
}

fn fixture_look() -> openstory_protocol::CharacterLook {
    openstory_protocol::CharacterLook {
        skin: 0,
        face_id: 20_000,
        hair_id: 30_030,
        equips: vec![
            (-5, 1_040_002),
            (-6, 1_060_002),
            (-7, 1_072_001),
            (-11, 1_302_000),
        ],
        weapon_id: 1_302_000,
        ..Default::default()
    }
}

fn field_sprite(
    font: &fontdue::Font,
    text: &str,
    x: f32,
    y: f32,
    texture_key: &str,
    caret: Option<usize>,
) -> DecodedSprite {
    DecodedSprite {
        texture_key: texture_key.to_owned(),
        rect: SpriteRect {
            x,
            y,
            width: FIELD_WIDTH as f32,
            height: FIELD_HEIGHT as f32,
            blend_mode: BlendMode::Alpha,
        },
        depth_order: 0,
        texture_width: FIELD_WIDTH,
        texture_height: FIELD_HEIGHT,
        pixels: rasterize_field(font, text, caret).into(),
    }
}

fn compose_scene(sprites: &[DecodedSprite], width: u32, height: u32) -> Vec<u8> {
    let mut canvas = vec![0_u8; width as usize * height as usize * 4];
    for sprite in sprites {
        composite_sprite(&mut canvas, width, height, sprite);
    }
    canvas
}

fn composite_sprite(canvas: &mut [u8], width: u32, height: u32, sprite: &DecodedSprite) {
    let rect = sprite.rect;
    if !rect.x.is_finite()
        || !rect.y.is_finite()
        || !rect.width.is_finite()
        || !rect.height.is_finite()
        || rect.width <= 0.0
        || rect.height <= 0.0
        || sprite.texture_width == 0
        || sprite.texture_height == 0
    {
        return;
    }
    let expected = sprite.texture_width as usize * sprite.texture_height as usize * 4;
    if sprite.pixels.len() != expected {
        return;
    }
    // Pixel-center coverage keeps adjacent translucent tiles from drawing
    // over the same fractional boundary pixel.
    let left = (rect.x - 0.5).ceil().max(0.0) as u32;
    let top = (rect.y - 0.5).ceil().max(0.0) as u32;
    let right = (rect.x + rect.width - 0.5).ceil().clamp(0.0, width as f32) as u32;
    let bottom = (rect.y + rect.height - 0.5)
        .ceil()
        .clamp(0.0, height as f32) as u32;
    if left >= right || top >= bottom {
        return;
    }

    for y in top..bottom {
        let v = ((y as f32 + 0.5 - rect.y) / rect.height).clamp(0.0, 1.0);
        let source_y = (v * sprite.texture_height as f32) as u32;
        for x in left..right {
            let u = ((x as f32 + 0.5 - rect.x) / rect.width).clamp(0.0, 1.0);
            let source_x = (u * sprite.texture_width as f32) as u32;
            let source = (source_y.min(sprite.texture_height - 1) as usize
                * sprite.texture_width as usize
                + source_x.min(sprite.texture_width - 1) as usize)
                * 4;
            let destination = (y as usize * width as usize + x as usize) * 4;
            blend_pixel(
                &mut canvas[destination..destination + 4],
                &sprite.pixels[source..source + 4],
                sprite.rect.blend_mode,
            );
        }
    }
}

fn blend_pixel(destination: &mut [u8], source: &[u8], mode: BlendMode) {
    let alpha = u32::from(source[3]);
    if alpha == 0 {
        return;
    }
    match mode {
        BlendMode::Alpha => {
            let inverse = 255 - alpha;
            for channel in 0..3 {
                destination[channel] = ((u32::from(source[channel]) * alpha
                    + u32::from(destination[channel]) * inverse)
                    / 255) as u8;
            }
            destination[3] = (alpha + u32::from(destination[3]) * inverse / 255) as u8;
        }
        BlendMode::Additive => {
            for channel in 0..3 {
                let contribution = u32::from(source[channel]) * alpha / 255;
                destination[channel] =
                    (u32::from(destination[channel]) + contribution).min(255) as u8;
            }
            destination[3] = destination[3].max(source[3]);
        }
    }
}

fn draw_rect_outline(pixels: &mut [u8], width: u32, height: u32, rect: SpriteRect, color: [u8; 4]) {
    if !rect.x.is_finite() || !rect.y.is_finite() || rect.width <= 0.0 || rect.height <= 0.0 {
        return;
    }
    let left = rect.x.floor() as i32;
    let top = rect.y.floor() as i32;
    let right = (rect.x + rect.width).ceil() as i32 - 1;
    let bottom = (rect.y + rect.height).ceil() as i32 - 1;
    for x in left..=right {
        put_pixel(pixels, width, height, x, top, color);
        put_pixel(pixels, width, height, x, bottom, color);
    }
    for y in top..=bottom {
        put_pixel(pixels, width, height, left, y, color);
        put_pixel(pixels, width, height, right, y, color);
    }
}

fn put_pixel(pixels: &mut [u8], width: u32, height: u32, x: i32, y: i32, color: [u8; 4]) {
    if x < 0 || y < 0 || x >= width as i32 || y >= height as i32 {
        return;
    }
    let index = (y as usize * width as usize + x as usize) * 4;
    blend_pixel(&mut pixels[index..index + 4], &color, BlendMode::Alpha);
}

fn hitbox_color(index: usize) -> [u8; 4] {
    const COLORS: [[u8; 4]; 4] = [
        [32, 64, 255, 255],
        [32, 220, 48, 255],
        [255, 128, 24, 255],
        [220, 40, 220, 255],
    ];
    COLORS[index % COLORS.len()]
}

fn geometry_report(name: &str, scene: &LoginSceneAssets, width: u32, height: u32) -> String {
    let mut report = format!(
        "Screen: {name}\nCanvas: {width}x{height}\nSprites: {}\nInteractive regions: {}\n",
        scene.sprites.len(),
        scene.actions.len()
    );
    let native_window_preview = equipment_preview_tab(name).is_some()
        || name == "panel-pet-item-filter"
        || matches!(
            name,
            "panel-game-menu"
                | "panel-keyboard-settings"
                | "panel-keyboard-settings-cooldown"
                | "panel-keyboard-settings-skill-tooltip"
                | "panel-keyboard-settings-empty"
                | "panel-keyboard-settings-capture"
                | "panel-keyboard-settings-scroll"
                | "panel-keyboard-settings-quickslots"
                | "panel-keyboard-settings-large-values"
                | "panel-skill-macros"
                | "panel-item-inventory"
                | "panel-inventory-marked"
                | "panel-inventory-drop"
                | "panel-meso-drop"
                | "panel-skill-inventory"
                | "panel-skill-inventory-cooldown"
                | "panel-skill-inventory-disabled"
                | "panel-skill-inventory-beginner"
                | "panel-skill-inventory-beginner-job"
                | "panel-skill-tooltip"
                | "panel-skill-tooltip-mp-recovery"
                | "panel-skill-tooltip-unlearned"
                | "panel-skill-tooltip-max-level"
                | "panel-skill-tooltip-edge"
                | "page-cash-shop"
                | "page-cash-shop-tooltip"
                | "panel-monster-book"
                | "panel-stats"
                | "panel-stats-auto-assign"
                | "panel-stats-detail"
                | "panel-quest-helper"
                | "panel-quests"
                | "panel-quests-available"
                | "panel-quests-collapsed"
                | "panel-quests-detail"
                | "panel-quests-detail-flow"
                | "panel-quests-detail-scrolled"
                | "panel-quests-forfeit-confirmation"
                | "hud-chat"
                | "panel-owl"
                | "panel-owl-results"
                | "panel-party"
                | "panel-buddy"
                | "panel-guild"
                | "panel-alliance"
                | "panel-audio-settings"
        );
    if native_window_preview {
        let nx_sprite_count = scene
            .sprites
            .iter()
            .filter(|sprite| sprite.texture_key.starts_with("nx-window:"))
            .count();
        report.push_str(&format!("NX native window layers: {nx_sprite_count}\n"));
        let rendered_panel_count = scene
            .sprites
            .iter()
            .filter(|sprite| sprite.texture_key.starts_with("rendered-window:"))
            .count();
        if rendered_panel_count > 0 {
            report.push_str(&format!(
                "Live Rust-rendered panels: {rendered_panel_count}\n"
            ));
        }
    }
    let mut outside_count = 0;
    for (index, sprite) in scene.sprites.iter().enumerate() {
        let is_nx_ui_sprite = sprite.texture_key.starts_with("nx-window:");
        let is_rendered_ui_panel = sprite.texture_key.starts_with("rendered-window:");
        let is_audited_ui_sprite = is_nx_ui_sprite || is_rendered_ui_panel;
        if native_window_preview && !is_audited_ui_sprite {
            continue;
        }
        let Some(visible_rect) = visible_sprite_rect(sprite) else {
            continue;
        };
        if native_window_preview && is_nx_ui_sprite {
            report.push_str(&format!(
                "NX native layer {:?}: {:.1},{:.1} {:.1}x{:.1}\n",
                sprite.texture_key,
                visible_rect.x,
                visible_rect.y,
                visible_rect.width,
                visible_rect.height
            ));
        } else if native_window_preview && is_rendered_ui_panel {
            report.push_str(&format!(
                "Live Rust panel {:?}: {:.1},{:.1} {:.1}x{:.1}\n",
                sprite.texture_key,
                visible_rect.x,
                visible_rect.y,
                visible_rect.width,
                visible_rect.height
            ));
        }
        if !rect_inside(visible_rect, width, height) {
            outside_count += 1;
            report.push_str(&format!(
                "visible sprite pixels {index} {:?}: {:.1},{:.1} {:.1}x{:.1} outside canvas\n",
                sprite.texture_key,
                visible_rect.x,
                visible_rect.y,
                visible_rect.width,
                visible_rect.height
            ));
        }
    }
    for (index, action) in scene.actions.iter().enumerate() {
        if !rect_inside(action.rect, width, height) {
            report.push_str(&format!(
                "interactive region {index}: {:.1},{:.1} {:.1}x{:.1} outside canvas\n",
                action.rect.x, action.rect.y, action.rect.width, action.rect.height
            ));
        }
    }
    if outside_count == 0
        && scene
            .actions
            .iter()
            .all(|action| rect_inside(action.rect, width, height))
    {
        let subject = if native_window_preview {
            "NX native window bounds and interactive regions"
        } else {
            "All sprite bounds and interactive regions"
        };
        report.push_str(&format!("{subject} fit the logical canvas.\n"));
    }
    report.push('\n');
    report
}

fn visible_sprite_rect(sprite: &DecodedSprite) -> Option<SpriteRect> {
    let expected = sprite.texture_width as usize * sprite.texture_height as usize * 4;
    if sprite.pixels.len() != expected || sprite.texture_width == 0 || sprite.texture_height == 0 {
        return None;
    }
    let mut bounds = None::<(u32, u32, u32, u32)>;
    for y in 0..sprite.texture_height {
        for x in 0..sprite.texture_width {
            let alpha_index = (y as usize * sprite.texture_width as usize + x as usize) * 4 + 3;
            if sprite.pixels[alpha_index] == 0 {
                continue;
            }
            bounds = Some(match bounds {
                Some((left, top, right, bottom)) => {
                    (left.min(x), top.min(y), right.max(x), bottom.max(y))
                }
                None => (x, y, x, y),
            });
        }
    }
    let (left, top, right, bottom) = bounds?;
    Some(SpriteRect {
        x: sprite.rect.x + left as f32 / sprite.texture_width as f32 * sprite.rect.width,
        y: sprite.rect.y + top as f32 / sprite.texture_height as f32 * sprite.rect.height,
        width: (right - left + 1) as f32 / sprite.texture_width as f32 * sprite.rect.width,
        height: (bottom - top + 1) as f32 / sprite.texture_height as f32 * sprite.rect.height,
        blend_mode: sprite.rect.blend_mode,
    })
}

fn rect_inside(rect: SpriteRect, width: u32, height: u32) -> bool {
    rect.x.is_finite()
        && rect.y.is_finite()
        && rect.width.is_finite()
        && rect.height.is_finite()
        && rect.width >= 0.0
        && rect.height >= 0.0
        && rect.x >= 0.0
        && rect.y >= 0.0
        && rect.x + rect.width <= width as f32
        && rect.y + rect.height <= height as f32
}

fn scale_to_viewport(source: &[u8], width: u32, height: u32) -> Vec<u8> {
    let mut output = vec![0_u8; width as usize * height as usize * 4];
    let Some(viewport) =
        Viewport::fit(LogicalSize::LEGACY_1024X768, PhysicalSize { width, height })
    else {
        return output;
    };
    let left = viewport.x.floor().max(0.0) as u32;
    let top = viewport.y.floor().max(0.0) as u32;
    let right = (viewport.x + viewport.width).ceil().min(width as f32) as u32;
    let bottom = (viewport.y + viewport.height).ceil().min(height as f32) as u32;
    for y in top..bottom {
        let source_y = (((y as f32 + 0.5 - viewport.y) / viewport.scale).floor() as u32)
            .min(CANVAS_HEIGHT - 1);
        for x in left..right {
            let source_x = (((x as f32 + 0.5 - viewport.x) / viewport.scale).floor() as u32)
                .min(CANVAS_WIDTH - 1);
            let source_index = (source_y as usize * CANVAS_WIDTH as usize + source_x as usize) * 4;
            let destination_index = (y as usize * width as usize + x as usize) * 4;
            output[destination_index..destination_index + 4]
                .copy_from_slice(&source[source_index..source_index + 4]);
        }
    }
    output
}

fn preview_path(output_dir: &Path, screen: &str, width: u32, height: u32) -> PathBuf {
    output_dir.join(format!("{}-{width}x{height}.png", preview_stem(screen)))
}

fn preview_stem(screen: &str) -> String {
    screen.to_owned()
}

fn write_png(path: &Path, width: u32, height: u32, bgra: &[u8]) -> io::Result<()> {
    let expected = width as usize * height as usize * 4;
    if bgra.len() != expected {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "BGRA image dimensions do not match pixel data",
        ));
    }
    let mut rgba = Vec::with_capacity(expected);
    for pixel in bgra.chunks_exact(4) {
        rgba.extend_from_slice(&[pixel[2], pixel[1], pixel[0], pixel[3]]);
    }
    let file = fs::File::create(path)?;
    let mut encoder = png::Encoder::new(file, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    let mut writer = encoder
        .write_header()
        .map_err(|error| io::Error::other(error.to_string()))?;
    writer
        .write_image_data(&rgba)
        .map_err(|error| io::Error::other(error.to_string()))
}

#[cfg(test)]
#[path = "combat_preview_tests.rs"]
mod combat_preview_tests;

#[test]
fn leash_return_plays_one_flash_at_the_pet_destination() {
    let mut scene = combat_preview_tests::scene_with_mob();
    scene.loot_search.requests = None;
    scene.pet_teleport_effect = Some(vec![ProjectileFrameRuntime {
        delay: Duration::from_millis(80),
        sprites: Vec::new(),
    }]);
    let mut pet = pet_pathing_tests::test_pet();
    pet.set_position(200.0, 0.0);
    scene.pets.insert((pet.owner_id, pet.slot), pet);

    scene.advance_pets(2, Some(1), None, &PetLootFilterSnapshot::default());
    assert_eq!(scene.character_effects.len(), 1);
    assert_eq!(scene.character_effects[0].point_position, Some((0.0, 0.0)));
    scene.advance_character_effects(10);
    assert!(scene.character_effects.is_empty());
}

#[test]
fn pet_revalidates_loot_and_reports_movement_before_pickup() {
    let mut scene = combat_preview_tests::scene_with_mob();
    scene.loot_search.requests = None;
    scene.footholds = Some(pet_pathing_tests::test_terrain().into());
    scene.player.on_ground = true;
    scene.player.foothold_id = 1;
    scene.spawn_drop(preview_pet_drop(10, 130, -160), Vec::new(), None, false);
    scene.pets.insert((1, 0), pet_pathing_tests::test_pet());
    let position = (130.0, -164.0);
    let target = PetLootTarget {
        object_id: 10,
        position,
        landing: PetLanding::for_drop(position, scene.footholds.as_deref().unwrap()),
    };
    let decision = |path_revision| PetLootDecision {
        slot: 0,
        unique_id: 1,
        path_revision,
        target,
    };
    let allow = PetLootFilterSnapshot::default();
    let ignore_mesos = PetLootFilterSnapshot {
        ignore_meso: true,
        ..allow.clone()
    };
    scene.loot_search.pet_result = Some(vec![decision(scene.pets[&(1, 0)].path_revision)]);
    assert!(
        scene
            .advance_pets(1, Some(1), None, &ignore_mesos)
            .is_empty()
    );
    assert!(scene.pets[&(1, 0)].loot_target().is_none());

    scene.loot_search.pet_result = Some(vec![decision(scene.pets[&(1, 0)].path_revision)]);
    let jump = scene.advance_pets(1, Some(1), None, &allow);
    assert_eq!(jump.len(), 1);
    assert!(scene.drops[&10].pet_pickup_attempt.is_none());

    // The target must still be eligible on arrival.
    scene.advance_pets(1, Some(1), None, &ignore_mesos);
    assert!(scene.pets[&(1, 0)].loot_target().is_none());
    scene.loot_search.pet_result = Some(vec![decision(scene.pets[&(1, 0)].path_revision)]);
    let packets = scene.advance_pets(30, Some(1), None, &allow);
    let opcodes = packets
        .iter()
        .map(|packet| u16::from_le_bytes([packet[0], packet[1]]))
        .collect::<Vec<_>>();
    assert!(opcodes.windows(2).any(|pair| pair == [167, 170]));
    assert_eq!(opcodes.iter().filter(|&&opcode| opcode == 170).count(), 1);
    assert!(scene.drops[&10].pet_pickup_attempt.is_some());

    scene.loot_search.pet_result = Some(vec![decision(scene.pets[&(1, 0)].path_revision)]);
    let packets = scene.advance_pets(1, Some(1), None, &allow);
    assert!(
        packets
            .iter()
            .all(|packet| !packet.starts_with(&170_u16.to_le_bytes()))
    );
    assert!(scene.pets[&(1, 0)].loot_target().is_none());
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews/pet-pathing.png"]
fn pet_pathing_preview() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").expect("set OPENSTORY_DATA_DIR");
    let archive = |name| NxArchive::open(Path::new(&data_dir).join(name)).unwrap();
    let items = archive("Item.nx");
    let characters = archive("Character.nx");
    let effects = archive("Effect.nx");
    let font = load_system_font().unwrap();
    let mut art = Vec::new();
    let mut cache = MapArtCache::default();
    let pet_art = append_pet_animations(&mut art, &items, 5_000_000, &mut cache).unwrap();
    let flash = append_pet_teleport_effect(&mut art, &effects, &mut cache).unwrap();
    assert!(!flash.is_empty());
    let drop_art = append_drop_icons(
        &mut art,
        &items,
        &characters,
        preview_pet_drop(1, 210, -25),
        &mut cache,
    )
    .unwrap();

    let tree = Arc::new(pet_pathing_tests::test_terrain());
    let mut scene = combat_preview_tests::scene_with_mob();
    scene.loot_search.requests = None;
    scene.footholds = Some(Arc::clone(&tree));
    scene.player.on_ground = true;
    scene.player.foothold_id = 1;
    scene.pet_teleport_effect = Some(vec![ProjectileFrameRuntime {
        delay: Duration::from_millis(80),
        sprites: Vec::new(),
    }]);
    scene.pets.insert((1, 0), pet_pathing_tests::test_pet());

    let assign = |scene: &mut MapSceneRuntime, object_id, x: i16, y: i16| {
        scene.spawn_drop(preview_pet_drop(object_id, x, y), Vec::new(), None, false);
        let position = (f64::from(x), f64::from(y) - 4.0);
        scene
            .pets
            .get_mut(&(1, 0))
            .unwrap()
            .start_loot(PetLootTarget {
                object_id,
                position,
                landing: PetLanding::for_drop(position, &tree),
            });
    };
    let advance = |scene: &mut MapSceneRuntime, ticks| {
        scene.advance_pets(ticks, Some(1), None, &PetLootFilterSnapshot::default())
    };
    let mut sprites = Vec::new();
    let mut draw_stage = |scene: &MapSceneRuntime, title, column: f32, row: f32, show_flash| {
        let origin = (column * 512.0 + 158.0, row * 384.0 + 291.0);
        let mut rect = |x, y, width, height, pixels: [u8; 4]| {
            sprites.push(DecodedSprite {
                texture_key: "pet-pathing-preview-rect".into(),
                rect: SpriteRect {
                    x,
                    y,
                    width,
                    height,
                    blend_mode: BlendMode::Alpha,
                },
                depth_order: 0,
                texture_width: 1,
                texture_height: 1,
                pixels: pixels.into(),
            });
        };
        rect(column * 512.0, row * 384.0, 512.0, 384.0, [42, 32, 23, 255]);
        rect(
            column * 512.0 + 12.0,
            row * 384.0 + 60.0,
            488.0,
            292.0,
            [60, 49, 34, 255],
        );
        for floor in tree.footholds() {
            for x in floor.left()..=floor.right() {
                let x = f64::from(x);
                rect(
                    origin.0 + x as f32,
                    origin.1 + floor.ground_y(x).unwrap() as f32,
                    1.0,
                    4.0,
                    [156, 184, 118, 255],
                );
            }
        }
        append_text_sprite(
            &mut sprites,
            &font,
            title,
            column * 512.0 + 24.0,
            row * 384.0 + 23.0,
            18.0,
        );
        let mut stamp = |indices: Range<usize>, x: f64, y: f64, flipped: bool| {
            for source in &art[indices] {
                let mut sprite = DecodedSprite {
                    texture_key: source.texture_key.clone(),
                    rect: source.rect,
                    depth_order: source.depth_order,
                    texture_width: source.texture_width,
                    texture_height: source.texture_height,
                    pixels: Arc::clone(&source.pixels),
                };
                let offset = sprite.rect.x - 512.0;
                sprite.rect.x = origin.0
                    + x as f32
                    + if flipped {
                        -offset - sprite.rect.width
                    } else {
                        offset
                    };
                sprite.rect.y += origin.1 + y as f32 - GAMEPLAY_CAMERA_CENTER_Y;
                if flipped {
                    let pixels = Arc::make_mut(&mut sprite.pixels);
                    for row in pixels.chunks_exact_mut(sprite.texture_width as usize * 4) {
                        for left in 0..sprite.texture_width as usize / 2 {
                            let right = sprite.texture_width as usize - 1 - left;
                            for channel in 0..4 {
                                row.swap(left * 4 + channel, right * 4 + channel);
                            }
                        }
                    }
                }
                sprites.push(sprite);
            }
        };
        if show_flash {
            let (x, y) = scene
                .character_effects
                .last()
                .unwrap()
                .point_position
                .unwrap();
            stamp(flash[0].sprites.clone(), x, y, false);
        }
        for drop in scene
            .drops
            .values()
            .filter(|drop| drop.pet_pickup_attempt.is_none())
        {
            let index = drop_art[0].sprite_index;
            stamp(index..index + 1, drop.x, drop.y, false);
        }
        let (_, pet) = scene.pets.iter().next().unwrap();
        let frame = &pet_art.get(&pet.state()).unwrap_or(&pet_art[&1])[0];
        stamp(frame.sprites.clone(), pet.x, pet.y, pet.stance & 1 != 0);
        append_character_avatar(
            &mut sprites,
            &characters,
            &preview_character().look,
            "stand1",
            0,
            origin.0,
            origin.1,
            &mut cache,
        )
        .unwrap();
    };

    assign(&mut scene, 1, 210, -25);
    advance(&mut scene, 40);
    assert!(scene.pets[&(1, 0)].x > 80.0);
    draw_stage(&scene, "Walk along connected slopes", 0.0, 0.0, false);

    scene.drops.remove(&1);
    assign(&mut scene, 2, 135, -160);
    advance(&mut scene, 1);
    assert_eq!(scene.pets[&(1, 0)].body.foothold_id, 4);
    draw_stage(&scene, "Teleport jump to an upper platform", 1.0, 0.0, true);

    advance(&mut scene, 28);
    assert!(scene.drops[&2].pet_pickup_attempt.is_some());
    assign(&mut scene, 3, 218, -160);
    advance(&mut scene, 16);
    draw_stage(
        &scene,
        "Walk to the next drop after landing",
        0.0,
        1.0,
        false,
    );

    advance(&mut scene, 75);
    assert!(scene.drops[&3].pet_pickup_attempt.is_some());
    assert_eq!(scene.pets[&(1, 0)].body.foothold_id, 1);
    draw_stage(&scene, "Jump back to the owner", 1.0, 1.0, true);

    let output = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews");
    fs::create_dir_all(&output).unwrap();
    write_png(
        &output.join("pet-pathing.png"),
        1024,
        768,
        &compose_scene(&sprites, 1024, 768),
    )
    .unwrap();
}

#[cfg(test)]
fn preview_pet_drop(object_id: i32, x: i16, y: i16) -> openstory_protocol::MapDropSpawn {
    openstory_protocol::MapDropSpawn {
        object_id,
        item_id: 100,
        meso: true,
        owner_id: 1,
        pickup_type: 0,
        destination_x: x,
        destination_y: y,
        source_x: x,
        source_y: y,
        mode: 2,
        player_drop: false,
    }
}

#[cfg(test)]
#[path = "mob_combat_tests.rs"]
mod mob_combat_tests;

#[cfg(test)]
#[path = "boss_preview_tests.rs"]
mod boss_preview_tests;

#[cfg(test)]
#[path = "portal_preview_tests.rs"]
mod portal_preview_tests;

#[cfg(test)]
#[path = "menu_preview_tests.rs"]
mod menu_preview_tests;

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews/henesys-maple-tv.png"]
fn render_henesys_maple_tv_preview() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").expect("set OPENSTORY_DATA_DIR");
    let archive = |name| NxArchive::open(Path::new(&data_dir).join(name)).unwrap();
    let maps = archive("Map.nx");
    let npcs = archive("Npc.nx");
    let ui = archive("UI.nx");
    let characters = archive("Character.nx");
    let font = load_system_font().unwrap();

    let info = npcs.root().resolve("9250042.img/info").unwrap().unwrap();
    let anchors = maple_tv_screen_anchors(&info).unwrap();
    assert_eq!((anchors.message_x, anchors.message_y), (-271, -373));
    let board = maps
        .root()
        .resolve("Map/Map1/100000000.img/life/20")
        .unwrap()
        .unwrap();
    assert_eq!(integer_property(&board, "id"), Some(9_250_042));
    let board_x = integer_property(&board, "x").unwrap() as f32;
    let board_y = integer_property(&board, "cy").unwrap() as f32;
    let assets = load_map_scene(&maps, None, 100_000_000, 0, None, &font, 1024.0).unwrap();
    let mut draws = assets
        .sprites
        .iter()
        .enumerate()
        .map(|(index, sprite)| (index, sprite.rect))
        .collect::<Vec<_>>();
    let mut scene = MapSceneRuntime::new(assets.map_scene.unwrap(), &mut draws);
    let camera = scene.camera_bounds.unwrap().offset_for(
        f64::from(board_x - 150.0),
        f64::from(board_y),
        1024.0,
    );
    let dx = camera.0 - scene.camera_offset.0;
    let dy = camera.1 - scene.camera_offset.1;
    scene.advance_background_positions(dx, dy, 0, &mut draws);
    for &index in &scene.world_draw_indices {
        draws[index].1.x += dx;
        draws[index].1.y += dy;
    }
    let layer = map_entity_foothold_layer(
        &scene,
        integer_property(&board, "fh").unwrap() as u16,
        f64::from(board_x),
        f64::from(board_y),
    );
    let mut sprites = portal_preview_tests::map_preview_sprites(assets.sprites, draws, &scene);
    let insert_at = sprites
        .partition_point(|(index, _)| *index < scene.layer_insert_indices[usize::from(layer)]);
    let mut board_sprites = Vec::new();
    let (x, y) = (board_x + camera.0, board_y + camera.1);
    append_sprite(&mut board_sprites, &npcs, "9250042.img/stand/0", x, y, 1.0).unwrap();
    let (message_x, message_y) = (
        x + f32::from(anchors.message_x),
        y + f32::from(anchors.message_y),
    );
    for (path, x, y) in [
        ("MapleTV.img/TVchat/0", message_x, message_y),
        (
            "MapleTV.img/TVmedia/0/0",
            x + f32::from(anchors.ad_x),
            y + f32::from(anchors.ad_y),
        ),
    ] {
        append_sprite(&mut board_sprites, &ui, path, x, y, 1.0).unwrap();
        let rect = &mut board_sprites.last_mut().unwrap().rect;
        rect.x = x;
        rect.y = y;
    }
    let broadcast = openstory_protocol::MapleTvBroadcast {
        has_partner: false,
        type_id: 0,
        sender_look: fixture_look(),
        partner_look: None,
        lines: [
            "Hello, Henesys!",
            "This is Maple TV.",
            "A message from the server",
            "can use five lines.",
            "See you around!",
        ]
        .map(str::to_owned)
        .into(),
        remaining_ms: 15_000,
    };
    let avatars = maple_tv_avatar_sprites(&characters, &broadcast);
    assert!(!avatars.is_empty());
    board_sprites.extend(avatars.into_iter().map(|mut sprite| {
        sprite.rect.x += message_x;
        sprite.rect.y += message_y;
        sprite
    }));
    let pixels = rasterize_maple_tv_text(&font, &broadcast);
    assert!(pixels.chunks_exact(4).any(|pixel| pixel[3] > 0));
    board_sprites.push(DecodedSprite {
        texture_key: "maple-tv-message".to_owned(),
        rect: SpriteRect {
            x: message_x,
            y: message_y,
            width: 240.0,
            height: 90.0,
            blend_mode: BlendMode::Alpha,
        },
        depth_order: 0,
        texture_width: 240,
        texture_height: 90,
        pixels: pixels.into(),
    });
    sprites.splice(
        insert_at..insert_at,
        board_sprites.into_iter().map(|sprite| (0, sprite)),
    );
    let sprites = sprites
        .into_iter()
        .map(|(_, sprite)| sprite)
        .filter(|sprite| sprite.texture_key != "label:15:Map 100000000")
        .collect::<Vec<_>>();
    let output = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews");
    fs::create_dir_all(&output).unwrap();
    write_png(
        &output.join("henesys-maple-tv.png"),
        CANVAS_WIDTH,
        CANVAS_HEIGHT,
        &compose_scene(&sprites, CANVAS_WIDTH, CANVAS_HEIGHT),
    )
    .unwrap();
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews ladder screenshot"]
fn aquarium_zoo_ladder_alignment_preview() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").expect("set OPENSTORY_DATA_DIR");
    let archive = |name| NxArchive::open(Path::new(&data_dir).join(name)).unwrap();
    let maps = archive("Map.nx");
    let characters = archive("Character.nx");
    let font = load_system_font().unwrap();
    let mut assets = load_map_scene(&maps, None, 230_000_003, 0, None, &font, 1024.0).unwrap();
    let map = assets.map_scene.take().unwrap();
    let ladder = map.ladders.iter().max_by_key(|ladder| ladder.y2).unwrap();
    let (x, y) = (f64::from(ladder.x), f64::from(ladder.y1) + 44.0);
    let camera = map.camera_bounds.unwrap().offset_for(x, y, 1024.0);
    let mut visible = vec![false; assets.sprites.len()];
    for &index in &map.world_draw_indices {
        visible[index] = true;
    }
    for background in &map.map_backgrounds {
        visible[background.sprites.clone()].fill(true);
    }
    for animation in &map.map_art_animations {
        for frame in animation.frames.iter().skip(1) {
            visible[frame.sprites.clone()].fill(false);
        }
    }
    let mut sprites = assets
        .sprites
        .into_iter()
        .zip(visible)
        .filter(|(_, visible)| *visible)
        .map(|(mut sprite, _)| {
            sprite.rect.x += camera.0 - map.camera_offset.0;
            sprite.rect.y += camera.1 - map.camera_offset.1;
            sprite
        })
        .collect::<Vec<_>>();
    let first_avatar = sprites.len();
    append_character_avatar(
        &mut sprites,
        &characters,
        &preview_character().look,
        "ladder",
        0,
        x as f32 + camera.0,
        y as f32 + camera.1,
        &mut MapArtCache::default(),
    )
    .unwrap();
    assert!(sprites.len() > first_avatar);

    let output = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews");
    fs::create_dir_all(&output).unwrap();
    write_png(
        &output.join("aquarium-zoo-ladder.png"),
        1024,
        768,
        &compose_scene(&sprites, 1024, 768),
    )
    .unwrap();

    let path = "Obj/connect.img/ladder/36/0";
    let art = maps.root().resolve(path).unwrap().unwrap();
    let bitmap = first_bitmap_node(&art)
        .unwrap()
        .unwrap()
        .bitmap()
        .unwrap()
        .unwrap();
    let key = map_bitmap_texture_key(path, bitmap.cache_key(), 255, true);
    let top = sprites
        .iter()
        .find(|sprite| sprite.texture_key == key && sprite.rect.y == camera.1 + 12.0)
        .unwrap();
    assert_eq!(top.rect.x - camera.0, -342.0);
}

#[cfg(test)]
#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews avatar screenshot"]
fn buddy_tina_climbing_preview() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").expect("set OPENSTORY_DATA_DIR");
    let archive = NxArchive::open(Path::new(&data_dir).join("Character.nx")).unwrap();
    let mut look = preview_character().look;
    look.weapon_sticker_id = 1_702_169;
    let mut sprites = Vec::new();
    let mut cache = MapArtCache::default();
    for (stance, x) in [("stand1", 200.0), ("rope", 400.0), ("ladder", 600.0)] {
        let start = sprites.len();
        append_character_avatar(
            &mut sprites,
            &archive,
            &look,
            stance,
            0,
            x,
            200.0,
            &mut cache,
        )
        .unwrap();
        let mut without_tina = look.clone();
        without_tina.weapon_sticker_id = 0;
        without_tina.weapon_id = 0;
        without_tina
            .equips
            .retain(|(_, id)| !(130..=170).contains(&(id / 10_000)));
        without_tina
            .masked_equips
            .retain(|(_, id)| !(130..=170).contains(&(id / 10_000)));
        let mut baseline = Vec::new();
        append_character_avatar(
            &mut baseline,
            &archive,
            &without_tina,
            stance,
            0,
            x,
            200.0,
            &mut cache,
        )
        .unwrap();
        assert_eq!(
            sprites.len() - start > baseline.len(),
            stance == "stand1",
            "{stance}"
        );
    }
    let output = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews");
    fs::create_dir_all(&output).unwrap();
    write_png(
        &output.join("buddy-tina-climbing.png"),
        800,
        300,
        &compose_scene(&sprites, 800, 300),
    )
    .unwrap();
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews cash weapon screenshots"]
fn cash_weapon_climbing_frames_preview() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").expect("set OPENSTORY_DATA_DIR");
    let archive = NxArchive::open(Path::new(&data_dir).join("Character.nx")).unwrap();
    let mut sprites = Vec::new();
    let mut cache = MapArtCache::default();
    for (row, (id, rope, ladder)) in [
        (1_702_169, false, false),
        (1_702_008, true, true),
        (1_702_017, true, true),
        (1_702_028, false, true),
        (1_702_115, true, true),
    ]
    .into_iter()
    .enumerate()
    {
        let mut look = preview_character().look;
        look.weapon_sticker_id = id;
        for (column, (stance, expected)) in
            [("rope", rope), ("ladder", ladder)].into_iter().enumerate()
        {
            for frame in 0..=1 {
                let resolved = resolve_equipment_frame(
                    &archive,
                    &format!("Weapon/0{id}.img"),
                    stance,
                    frame,
                    170,
                )
                .unwrap();
                assert_eq!(resolved.is_some(), expected, "{id} {stance} {frame}");
                if let Some((path, _)) = resolved {
                    assert!(path.contains(&format!("/{stance}/")), "{path}");
                }
                append_character_avatar(
                    &mut sprites,
                    &archive,
                    &look,
                    stance,
                    frame,
                    100.0 + column as f32 * 300.0 + frame as f32 * 100.0,
                    100.0 + row as f32 * 110.0,
                    &mut cache,
                )
                .unwrap();
            }
        }
    }
    let output = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews");
    fs::create_dir_all(&output).unwrap();
    write_png(
        &output.join("cash-weapons-climbing.png"),
        600,
        600,
        &compose_scene(&sprites, 600, 600),
    )
    .unwrap();
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews expression screenshot"]
fn facial_expression_avatar_preview() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").expect("set OPENSTORY_DATA_DIR");
    let archive = NxArchive::open(Path::new(&data_dir).join("Character.nx")).unwrap();
    let mut cache = MapArtCache::default();
    let mut sprites = Vec::new();
    let (_, face_index, face_offset, _) = append_character_avatar(
        &mut sprites,
        &archive,
        &fixture_look(),
        "stand1",
        0,
        100.0,
        100.0,
        &mut cache,
    )
    .unwrap();
    let face_index = face_index.expect("avatar must identify its face after sorting");
    assert_eq!(face_expression_index(100), Some(2));
    assert_eq!(face_expression_index(101), Some(3));
    let face = archive
        .root()
        .resolve("Face/00020000.img/smile/0/face")
        .unwrap()
        .unwrap();
    let brow = vector_path(&face, "map/brow").unwrap();
    let mut expression = Vec::new();
    append_map_art_sprite(
        &mut expression,
        &face,
        "expression-preview",
        100.0 + face_offset.0 - brow.0,
        100.0 + face_offset.1 - brow.1,
        255,
        false,
        &mut cache,
    )
    .unwrap();
    sprites[face_index] = expression.pop().unwrap();
    let output = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews");
    fs::create_dir_all(&output).unwrap();
    write_png(
        &output.join("facial-expression-avatar.png"),
        200,
        150,
        &compose_scene(&sprites, 200, 150),
    )
    .unwrap();
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR"]
fn face_accessories_render_on_avatar() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").expect("set OPENSTORY_DATA_DIR");
    let archive = NxArchive::open(Path::new(&data_dir).join("Character.nx")).unwrap();
    let mut cache = MapArtCache::default();
    for item_id in [1_012_000, 1_012_001] {
        let mut look = fixture_look();
        look.equips.push((2, item_id));
        let mut sprites = Vec::new();
        let (_, _, face_offset, _) = append_character_avatar(
            &mut sprites,
            &archive,
            &look,
            "stand1",
            0,
            100.0,
            100.0,
            &mut cache,
        )
        .unwrap();
        let path = format!("Accessory/0{item_id}.img/default/default");
        let part = archive.root().resolve(&path).unwrap().unwrap();
        let bitmap = part.bitmap().unwrap().unwrap();
        let key = map_bitmap_texture_key(&path, bitmap.cache_key(), 255, false);
        let sprite = sprites
            .iter()
            .find(|sprite| sprite.texture_key == key)
            .unwrap();
        let brow = vector_path(&part, "map/brow").unwrap();
        let origin = vector_path(&part, "origin").unwrap();
        assert_eq!(sprite.rect.x, 100.0 + face_offset.0 - brow.0 - origin.0);
        assert_eq!(sprite.rect.y, 100.0 + face_offset.1 - brow.1 - origin.1);
        assert_eq!(sprite.depth_order, 20);
    }
}

#[test]
#[ignore = "requires OPENSTORY_DATA_DIR; writes target/ui-previews climbing equipment screenshot"]
fn climbing_equipment_layers_preview() {
    let data_dir = std::env::var("OPENSTORY_DATA_DIR").expect("set OPENSTORY_DATA_DIR");
    let archive = NxArchive::open(Path::new(&data_dir).join("Character.nx")).unwrap();
    let mut look = fixture_look();
    look.hair_id = 30_060;
    look.equips.push((9, 1_102_002));
    let mut sprites = Vec::new();
    let mut cache = MapArtCache::default();
    for (with_back_gear, y) in [(false, 78.0), (true, 170.0)] {
        if with_back_gear {
            look.equips.retain(|(_, id)| *id != look.weapon_id);
            look.weapon_id = 1_302_071;
            look.equips.push((10, 1_092_000));
        }
        for (stance, x) in [("stand1", 60.0), ("ladder", 180.0), ("rope", 300.0)] {
            let start = sprites.len();
            append_character_avatar(&mut sprites, &archive, &look, stance, 0, x, y, &mut cache)
                .unwrap();
            let draw_index = |item: &str, part: &str| {
                let path = format!("{item}/{stance}/0/{part}");
                let bitmap = archive
                    .root()
                    .resolve(&path)
                    .unwrap()
                    .unwrap()
                    .bitmap()
                    .unwrap()
                    .unwrap();
                let key = map_bitmap_texture_key(&path, bitmap.cache_key(), 255, false);
                sprites[start..]
                    .iter()
                    .position(|sprite| sprite.texture_key == key)
                    .unwrap_or_else(|| panic!("missing avatar sprite for {path}"))
            };
            let body = draw_index("00002000.img", "body");
            let coat = draw_index("Coat/01040002.img", "mail");
            let cape = draw_index("Cape/01102002.img", "cape");
            if stance == "stand1" {
                assert!(cape < body && body < coat, "{stance}");
            } else {
                let hair = draw_index("Hair/00030060.img", "backHairOverCape");
                assert!(body < coat && coat < cape && cape < hair, "{stance}");
                if with_back_gear {
                    let shield = draw_index("Shield/01092000.img", "shield");
                    let weapon = draw_index("Weapon/01302071.img", "weapon");
                    assert!(cape < shield && shield < weapon, "{stance}");
                }
            }
        }
    }
    let output = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-previews");
    fs::create_dir_all(&output).unwrap();
    write_png(
        &output.join("climbing-equipment-layers.png"),
        360,
        188,
        &compose_scene(&sprites, 360, 188),
    )
    .unwrap();
}
