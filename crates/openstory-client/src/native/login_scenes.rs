fn prepare_login_buttons(
    buttons: Vec<LoginButtonAsset>,
) -> (Vec<LoginButtonAsset>, HashSet<usize>, HashSet<usize>) {
    let mut all_draw_indices = HashSet::new();
    let mut active_draw_indices = HashSet::new();
    for button in &buttons {
        // These actions are available before the network handshake, so
        // their idle art should not look disabled while the server connects.
        let initial_draw = if matches!(button.action, Some(LoginAction::Login | LoginAction::Guest))
        {
            button.mouse_over_draw.unwrap_or(button.normal_draw)
        } else {
            button.normal_draw
        };
        active_draw_indices.insert(initial_draw);
        all_draw_indices.insert(button.normal_draw);
        for draw_index in [
            button.mouse_over_draw,
            button.pressed_draw,
            button.disabled_draw,
            button.key_focused_draw,
        ]
        .into_iter()
        .flatten()
        {
            all_draw_indices.insert(draw_index);
        }
    }
    (buttons, all_draw_indices, active_draw_indices)
}

#[derive(Clone, Copy)]
enum LoginAction {
    Login,
    Guest,
    Quit,
    ReturnToLogin,
    ToggleSaveId,
    SelectWorld(u8),
    SelectChannel(u8),
    EnterWorld,
    HighlightCharacter(usize),
    SelectCharacter(usize),
    DeleteCharacter(usize),
    ReturnToWorld,
    PreviousCharacterPage,
    NextCharacterPage,
    BeginCharacterCreation,
    CycleCreationOption(usize, i8),
    ToggleCreationGender(bool),
    CheckCreationName,
    FocusCreationName,
    SubmitCharacterCreation,
    CancelCharacterCreation,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LoginDoubleClickTarget {
    Channel(u8),
    Character(usize),
}

const CREATION_NAME_TAKEN: &str = "That name is already in use. Choose another name.";

struct CharacterCreationState {
    job: u16,
    female: bool,
    name: String,
    name_available: bool,
    name_focused: bool,
    pools: Vec<Vec<i32>>,
    indices: [usize; 8],
    awaiting_name: bool,
    awaiting_create: bool,
}

impl CharacterCreationState {
    fn customize(job: u16, pools: Vec<Vec<i32>>) -> Self {
        Self {
            job,
            female: false,
            name: String::new(),
            name_available: false,
            name_focused: true,
            pools,
            indices: [0; 8],
            awaiting_name: false,
            awaiting_create: false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PicEntryStep {
    Register,
    ConfirmRegistration,
    Verify,
    Notice,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CharacterDeleteConfirmationStep {
    Initial,
    Final,
}

impl CharacterDeleteConfirmationStep {
    fn index(self) -> usize {
        match self {
            Self::Initial => 0,
            Self::Final => 1,
        }
    }
}

#[derive(Clone, Copy)]
struct CharacterDeleteConfirmation {
    character_id: i32,
    pic_state: u8,
    step: CharacterDeleteConfirmationStep,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PicPurpose {
    SelectCharacter,
    DeleteCharacter,
}

struct PicEntry {
    character_id: i32,
    step: PicEntryStep,
    purpose: PicPurpose,
    input: String,
    first_input: String,
    notice: Option<String>,
}

type LoginBackdropCache = HashMap<String, Arc<[u8]>>;

fn soften_login_art(sprites: &mut [DecodedSprite], cache: &mut LoginBackdropCache) {
    for sprite in sprites {
        let pixels = cache.entry(sprite.texture_key.clone()).or_insert_with(|| {
            openstory_render::soften_dither_bgra(
                sprite.texture_width,
                sprite.texture_height,
                &sprite.pixels,
            )
        });
        sprite.pixels = Arc::clone(pixels);
    }
}

fn load_login_scene(
    map: &NxArchive,
    legacy_ui: &NxArchive,
    backdrops: &mut LoginBackdropCache,
) -> Result<LoginSceneAssets, String> {
    let mut sprites = Vec::with_capacity(24);
    let mut actions = Vec::with_capacity(4);
    let mut login_buttons = Vec::with_capacity(8);
    let mut animated_art = Vec::with_capacity(6);
    let mut cache = MapArtCache::default();

    append_sprite(
        &mut sprites,
        map,
        "Back/login.img/back/11",
        512.0,
        384.0,
        1.28,
    )?;
    soften_login_art(&mut sprites, backdrops);
    append_sprite(
        &mut sprites,
        map,
        "Obj/login.img/Title/logo/0/0",
        521.0,
        228.0,
        1.0,
    )?;
    let signboard = sprites.len();
    append_sprite(
        &mut sprites,
        map,
        "Obj/login.img/Title/signboard/0/0",
        622.0,
        414.0,
        1.0,
    )?;
    soften_login_art(&mut sprites[signboard..], backdrops);

    for effect in 0..6 {
        let path = format!("Login.img/Title/effect/{effect}");
        let source = legacy_ui
            .root()
            .resolve(&path)
            .map_err(|error| error.to_string())?
            .ok_or_else(|| format!("login animation {path:?} is missing"))?;
        let first_sprite = sprites.len();
        if let Some(animation) = append_map_art_animation(
            &mut sprites,
            &source,
            &path,
            847.0,
            74.0,
            255,
            false,
            &mut cache,
            true,
        )? {
            animated_art.push(animation);
        }
        for sprite in &mut sprites[first_sprite..] {
            sprite.rect.blend_mode = BlendMode::Additive;
        }
    }
    append_login_frame(&mut sprites, legacy_ui, backdrops, 1.28)?;

    append_login_button(
        &mut sprites,
        &mut actions,
        &mut login_buttons,
        legacy_ui,
        "BtLogin",
        707.0,
        309.0,
        Some(LoginAction::Login),
    )?;
    append_login_button(
        &mut sprites,
        &mut actions,
        &mut login_buttons,
        legacy_ui,
        "BtGuestLogin",
        707.0,
        352.0,
        Some(LoginAction::Guest),
    )?;
    append_login_button(
        &mut sprites,
        &mut actions,
        &mut login_buttons,
        legacy_ui,
        "BtLoginIDSave",
        522.0,
        389.0,
        Some(LoginAction::ToggleSaveId),
    )?;
    append_login_button(
        &mut sprites,
        &mut actions,
        &mut login_buttons,
        legacy_ui,
        "BtLoginIDLost",
        602.0,
        389.0,
        None,
    )?;
    append_login_button(
        &mut sprites,
        &mut actions,
        &mut login_buttons,
        legacy_ui,
        "BtPasswdLost",
        692.0,
        389.0,
        None,
    )?;
    append_login_button(
        &mut sprites,
        &mut actions,
        &mut login_buttons,
        legacy_ui,
        "BtNew",
        502.0,
        434.0,
        None,
    )?;
    append_login_button(
        &mut sprites,
        &mut actions,
        &mut login_buttons,
        legacy_ui,
        "BtHomePage",
        602.0,
        434.0,
        None,
    )?;
    append_login_button(
        &mut sprites,
        &mut actions,
        &mut login_buttons,
        legacy_ui,
        "BtQuit",
        702.0,
        434.0,
        Some(LoginAction::Quit),
    )?;
    let unchecked_index = sprites.len();
    append_sprite(
        &mut sprites,
        &legacy_ui,
        "Login.img/Title/check/0",
        502.0,
        389.0,
        1.0,
    )?;
    let unchecked_rect = sprites[unchecked_index].rect;
    let checked_index = sprites.len();
    append_sprite(
        &mut sprites,
        &legacy_ui,
        "Login.img/Title/check/1",
        502.0,
        389.0,
        1.0,
    )?;
    let checked_rect = sprites[checked_index].rect;

    Ok(LoginSceneAssets {
        sprites,
        actions,
        map_scene: None,
        animated_art,
        login_buttons,
        save_id_indicator_draws: Some((
            unchecked_index,
            unchecked_rect,
            checked_index,
            checked_rect,
        )),
    })
}

fn load_world_selection_scene(
    map: &NxArchive,
    legacy_ui: &NxArchive,
    worlds: &[openstory_protocol::WorldInfo],
    selected_world: Option<u8>,
    selected_channel: u8,
    backdrops: &mut LoginBackdropCache,
) -> Result<LoginSceneAssets, String> {
    const UI_SCALE: f32 = 1.28;
    let design_point = |x: f32, y: f32| (x * UI_SCALE, y * UI_SCALE);
    let mut sprites = Vec::with_capacity(32);
    let mut actions = Vec::with_capacity(24);
    let mut animated_art = Vec::with_capacity(1);

    let backdrop = map
        .root()
        .resolve("Obj/login.img/WorldSelect/neoCity/0/0")
        .map_err(|error| error.to_string())?
        .ok_or_else(|| "world selection backdrop was not found in Map.nx".to_owned())?;
    let backdrop_bitmap = backdrop
        .bitmap()
        .map_err(|error| error.to_string())?
        .ok_or_else(|| "world selection backdrop is not a bitmap".to_owned())?;
    let backdrop_scale = (1024.0 / f32::from(backdrop_bitmap.width()))
        .max(768.0 / f32::from(backdrop_bitmap.height()));
    append_sprite(
        &mut sprites,
        map,
        "Obj/login.img/WorldSelect/neoCity/0/0",
        512.0,
        384.0,
        backdrop_scale,
    )?;
    soften_login_art(&mut sprites, backdrops);
    append_login_frame(&mut sprites, legacy_ui, backdrops, UI_SCALE)?;

    if let Some(world_id) = selected_world {
        let (scroll_x, scroll_y) = design_point(143.0, 100.0);
        append_sprite(
            &mut sprites,
            legacy_ui,
            "Login.img/WorldSelect/scroll/0/3",
            scroll_x,
            scroll_y,
            UI_SCALE,
        )?;
        let (divider_x, divider_y) = design_point(143.0 + 37.0, 100.0 + 136.0);
        append_optional_sprite_at_top_left(
            &mut sprites,
            legacy_ui,
            "Login.img/WorldSelect/chBackgrn",
            divider_x,
            divider_y,
            UI_SCALE,
        )?;

        let title_path = format!("Login.img/WorldSelect/world/{world_id}");
        if let Some(title) = legacy_ui
            .root()
            .resolve(&title_path)
            .map_err(|error| error.to_string())?
        {
            let title_width = title
                .bitmap()
                .map_err(|error| error.to_string())?
                .map(|bitmap| f32::from(bitmap.width()))
                .unwrap_or(0.0);
            let title_design_x = 143.0 + 37.0 + (449.0 - title_width) / 2.0;
            let (title_x, title_y) = design_point(title_design_x, 100.0 + 135.0);
            append_node_sprite(
                &mut sprites,
                &title,
                &title_path,
                title_x,
                title_y,
                UI_SCALE,
            )?;
        }
    }

    // The hanging rod and world planks render over the scroll in the
    // legacy client, so keep them above the open parchment here too.
    let (hanger_x, hanger_y) = design_point(400.0, 80.0);
    append_optional_sprite(
        &mut sprites,
        map,
        "Obj/login.img/WorldSelect/signboard/0/0",
        hanger_x,
        hanger_y,
        UI_SCALE,
    )?;

    let mut world_index = 0;
    for world in worlds
        .iter()
        .filter(|world| !world.channels.is_empty())
        .take(20)
    {
        let path = format!("Login.img/WorldSelect/BtWorld/{}/normal/0", world.id);
        let (anchor_x, anchor_y) = design_point(182.0 + world_index as f32 * 27.0, 158.0);
        if let Some(rect) =
            append_optional_sprite(&mut sprites, legacy_ui, &path, anchor_x, anchor_y, UI_SCALE)?
        {
            actions.push(LoginActionRegion {
                rect,
                action: LoginAction::SelectWorld(world.id),
            });
            world_index += 1;
        }
    }

    if let Some(world_id) = selected_world {
        if let Some(world) = worlds.iter().find(|world| world.id == world_id) {
            for (channel_index, _channel) in world.channels.iter().take(20).enumerate() {
                let channel_index = channel_index as u8;
                let column = i16::from(channel_index % 4);
                let row = i16::from(channel_index / 4);
                let (anchor_x, anchor_y) = design_point(
                    143.0 + 55.0 + f32::from(column * 106),
                    100.0 + 205.0 + f32::from(row * 35),
                );
                let path = format!("Login.img/WorldSelect/channel/{channel_index}/normal");
                if let Some(rect) = append_optional_sprite(
                    &mut sprites,
                    legacy_ui,
                    &path,
                    anchor_x,
                    anchor_y,
                    UI_SCALE,
                )? {
                    actions.push(LoginActionRegion {
                        rect,
                        action: LoginAction::SelectChannel(channel_index),
                    });
                }
                if channel_index == selected_channel {
                    let (highlight_x, highlight_y) = design_point(
                        143.0 + 55.0 + f32::from(column * 106) + 46.0,
                        100.0 + 205.0 + f32::from(row * 35) + 15.0,
                    );
                    if let Some(mut animation) = append_scaled_ui_animation(
                        &mut sprites,
                        legacy_ui,
                        "Login.img/WorldSelect/channel/chSelect",
                        highlight_x,
                        highlight_y,
                        UI_SCALE,
                    )? {
                        // The native channel highlight animates once on
                        // selection, then holds its final red swirl frame.
                        animation.hold_last = true;
                        animated_art.push(animation);
                    }
                }
            }
        }
        let (enter_x, enter_y) = design_point(143.0 + 361.0, 100.0 + 344.0);
        if let Some(rect) = append_optional_sprite(
            &mut sprites,
            legacy_ui,
            "Login.img/WorldSelect/BtGoworld/normal/0",
            enter_x,
            enter_y,
            UI_SCALE,
        )? {
            actions.push(LoginActionRegion {
                rect,
                action: LoginAction::EnterWorld,
            });
        }
    }

    if let Some(rect) = append_optional_sprite(
        &mut sprites,
        legacy_ui,
        "Login.img/Common/BtStart/normal/0",
        CHARACTER_BACK_X,
        CHARACTER_BACK_Y,
        UI_SCALE,
    )? {
        actions.push(LoginActionRegion {
            rect,
            action: LoginAction::ReturnToLogin,
        });
    }
    Ok(LoginSceneAssets {
        sprites,
        actions,
        map_scene: None,
        animated_art,
        login_buttons: Vec::new(),
        save_id_indicator_draws: None,
    })
}

const CHARACTER_BACK_X: f32 = -6.0 * 1.28;
const CHARACTER_BACK_Y: f32 = 515.0 * 1.28;

fn load_character_selection_scene(
    map: &NxArchive,
    legacy_ui: &NxArchive,
    character_archive: &NxArchive,
    item_archive: &NxArchive,
    characters: &openstory_protocol::CharacterList,
    page: usize,
    selected_character: usize,
    status: Option<&str>,
    font: &fontdue::Font,
    action_focus: Option<usize>,
    backdrops: &mut LoginBackdropCache,
) -> Result<LoginSceneAssets, String> {
    const UI_SCALE: f32 = 1.28;
    // Align the bridge and its controls with the right edge of the book opening.
    const SCENE_SHIFT_X: f32 = 37.0 * UI_SCALE;
    let scene_x = |x: f32| x * UI_SCALE + SCENE_SHIFT_X;
    let mut sprites = Vec::with_capacity(24);
    let mut actions = Vec::with_capacity(CHARACTER_PAGE_SIZE + 7);
    let mut animated_art = Vec::with_capacity(2);

    append_login_sky(&mut sprites, map, "Back/login.img/back/1")?;
    let backdrop_start = sprites.len();
    append_optional_sprite(
        &mut sprites,
        map,
        "Back/login.img/back/10",
        scene_x(77.0),
        32.0 * UI_SCALE,
        UI_SCALE,
    )?;
    append_optional_sprite(
        &mut sprites,
        map,
        "Back/login.img/back/15",
        scene_x(143.0),
        81.0 * UI_SCALE,
        UI_SCALE,
    )?;
    append_optional_sprite(
        &mut sprites,
        map,
        "Back/login.img/back/13",
        scene_x(141.0),
        695.0 * UI_SCALE,
        UI_SCALE,
    )?;
    append_optional_sprite(
        &mut sprites,
        map,
        "Obj/login.img/CharSelect/signboard/0/0",
        scene_x(571.0),
        257.0 * UI_SCALE,
        UI_SCALE,
    )?;
    append_optional_sprite(
        &mut sprites,
        map,
        "Back/login.img/back/14",
        scene_x(315.0),
        393.0 * UI_SCALE,
        UI_SCALE,
    )?;
    soften_login_art(&mut sprites[backdrop_start..], backdrops);
    append_login_frame(&mut sprites, legacy_ui, backdrops, UI_SCALE)?;

    if let Some(status) = status {
        append_text_sprite(&mut sprites, font, status, 300.0, 140.0, 12.0);
    }

    let mut avatar_cache = MapArtCache::default();
    let slots = usize::try_from(characters.slots.max(0))
        .unwrap_or(0)
        .max(characters.characters.len());
    let start = page.saturating_mul(CHARACTER_PAGE_SIZE);
    for visible_index in 0..CHARACTER_PAGE_SIZE {
        let index = start + visible_index;
        if index >= slots {
            continue;
        }
        let feet_x = scene_x(278.0 + visible_index as f32 * 72.0);
        let feet_y = 374.0 * UI_SCALE;
        if let Some(character) = characters.characters.get(index) {
            let selected = index == selected_character;
            if selected {
                if let Some(animation) = append_scaled_ui_animation(
                    &mut sprites,
                    legacy_ui,
                    "Login.img/CharSelect/effect/1",
                    feet_x,
                    feet_y - 385.0 * UI_SCALE,
                    UI_SCALE,
                )? {
                    animated_art.push(animation);
                }

                let tall = character.stats.job >= 1000;
                let scroll_path = if tall {
                    "Login.img/CharSelect/scroll/2/3"
                } else {
                    "Login.img/CharSelect/scroll/0/3"
                };
                let sheet_path = if tall {
                    "Login.img/CharSelect/charInfo1"
                } else {
                    "Login.img/CharSelect/charInfo"
                };
                let scroll_x = feet_x - 108.0 * UI_SCALE;
                let scroll_y = 125.0 * UI_SCALE;
                let scroll_index = sprites.len();
                append_optional_sprite(
                    &mut sprites,
                    legacy_ui,
                    scroll_path,
                    scroll_x,
                    scroll_y,
                    UI_SCALE,
                )?;
                let sheet_x = scroll_x + 17.0 * UI_SCALE;
                let sheet_y = (125.0 + 27.0) * UI_SCALE;
                let sheet = append_optional_sprite_at_top_left(
                    &mut sprites,
                    legacy_ui,
                    sheet_path,
                    sheet_x,
                    sheet_y,
                    UI_SCALE,
                )?;
                soften_login_art(&mut sprites[scroll_index..], backdrops);
                if let Some(sheet) = sheet {
                    append_character_scroll_values(
                        &mut sprites,
                        font,
                        &character.stats,
                        sheet,
                        UI_SCALE,
                    );
                }
            }

            append_character_preview(
                &mut sprites,
                character_archive,
                &character.look,
                feet_x,
                feet_y,
                UI_SCALE,
                true,
                &mut avatar_cache,
            )?;
            append_character_selection_pets(
                &mut sprites,
                item_archive,
                &character.look,
                feet_x,
                feet_y,
                UI_SCALE,
            )?;
            append_character_selection_name_tag(
                &mut sprites,
                legacy_ui,
                font,
                &character.stats.name,
                feet_x,
                feet_y,
                UI_SCALE,
                selected,
            )?;
            if selected {
                if let Some(animation) = append_scaled_ui_animation(
                    &mut sprites,
                    legacy_ui,
                    "Login.img/CharSelect/effect/0",
                    feet_x,
                    feet_y - 385.0 * UI_SCALE,
                    UI_SCALE,
                )? {
                    animated_art.push(animation);
                }
            }

            let slot_width = 70.0 * UI_SCALE;
            actions.push(LoginActionRegion {
                rect: SpriteRect {
                    // Expand the legacy slot hitbox upward to cover the
                    // full character preview without overlapping neighbors.
                    x: feet_x - slot_width * 0.5,
                    y: feet_y - 150.0,
                    width: slot_width,
                    height: 192.0,
                    blend_mode: BlendMode::Alpha,
                },
                action: LoginAction::HighlightCharacter(index),
            });
        } else {
            append_optional_sprite(
                &mut sprites,
                legacy_ui,
                "Login.img/CharSelect/character/1/0",
                feet_x,
                feet_y,
                UI_SCALE,
            )?;
        }
    }

    let page_count = slots.max(1).div_ceil(CHARACTER_PAGE_SIZE);
    // The native arrows frame the three slots even when there is only one
    // page. They become interactive only when additional slots exist.
    let previous = append_optional_sprite(
        &mut sprites,
        legacy_ui,
        "Login.img/CharSelect/pageL/0/0",
        scene_x(188.0),
        337.0 * UI_SCALE,
        UI_SCALE,
    )?;
    let next = append_optional_sprite(
        &mut sprites,
        legacy_ui,
        "Login.img/CharSelect/pageR/0/0",
        scene_x(499.0),
        337.0 * UI_SCALE,
        UI_SCALE,
    )?;
    if page_count > 1 {
        if let Some(rect) = previous {
            actions.push(LoginActionRegion {
                rect,
                action: LoginAction::PreviousCharacterPage,
            });
        }
        if let Some(rect) = next {
            actions.push(LoginActionRegion {
                rect,
                action: LoginAction::NextCharacterPage,
            });
        }
    }

    if let Some(rect) = append_optional_sprite(
        &mut sprites,
        legacy_ui,
        "Login.img/Common/BtStart/normal/0",
        CHARACTER_BACK_X,
        CHARACTER_BACK_Y,
        UI_SCALE,
    )? {
        actions.push(LoginActionRegion {
            rect,
            action: LoginAction::ReturnToWorld,
        });
    }
    let can_create = characters.characters.len()
        < usize::try_from(characters.slots.max(0)).unwrap_or(0)
        && characters.characters.len() < 64;
    if can_create {
        if let Some(rect) = append_optional_sprite(
            &mut sprites,
            legacy_ui,
            "Login.img/CharSelect/BtNew/normal/0",
            scene_x(521.0),
            192.0 * UI_SCALE,
            UI_SCALE,
        )? {
            if action_focus == Some(1) {
                append_ui_outline_rect(
                    &mut sprites,
                    "character-action-focus:new",
                    rect,
                    3.0,
                    [255, 220, 132, 255],
                );
            }
            actions.push(LoginActionRegion {
                rect: padded_hit_rect(rect, 16.0, 12.0),
                action: LoginAction::BeginCharacterCreation,
            });
        }
    } else {
        append_optional_sprite(
            &mut sprites,
            legacy_ui,
            "Login.img/CharSelect/BtNew/disabled/0",
            scene_x(521.0),
            192.0 * UI_SCALE,
            UI_SCALE,
        )?;
    }
    if let Some(index) = characters
        .characters
        .get(selected_character)
        .map(|_| selected_character)
    {
        let select_rect = append_optional_sprite(
            &mut sprites,
            legacy_ui,
            "Login.img/CharSelect/BtSelect/normal/0",
            scene_x(521.0),
            154.0 * UI_SCALE,
            UI_SCALE,
        )?;
        // Derive the target from the decoded sprite: NX origins can place
        // the painted sign well above its anchor, so a separately
        // hard-coded rectangle can miss the visible button after scaling.
        // A small margin makes the full wooden sign easy to click.
        let select_hit_rect = select_rect.map_or(
            SpriteRect {
                x: 632.0 + SCENE_SHIFT_X,
                y: 169.0,
                width: 224.0,
                height: 82.0,
                blend_mode: BlendMode::Alpha,
            },
            |rect| SpriteRect {
                x: rect.x - 16.0,
                y: rect.y - 12.0,
                width: rect.width + 32.0,
                height: rect.height + 24.0,
                blend_mode: BlendMode::Alpha,
            },
        );
        if action_focus == Some(0) {
            append_ui_outline_rect(
                &mut sprites,
                "character-action-focus:select",
                select_rect.unwrap_or(select_hit_rect),
                3.0,
                [255, 220, 132, 255],
            );
        }
        actions.push(LoginActionRegion {
            rect: select_hit_rect,
            action: LoginAction::SelectCharacter(index),
        });
        if let Some(rect) = append_optional_sprite(
            &mut sprites,
            legacy_ui,
            "Login.img/CharSelect/BtDelete/normal/0",
            scene_x(521.0),
            240.0 * UI_SCALE,
            UI_SCALE,
        )? {
            if action_focus == Some(2) {
                append_ui_outline_rect(
                    &mut sprites,
                    "character-action-focus:delete",
                    rect,
                    3.0,
                    [255, 220, 132, 255],
                );
            }
            actions.push(LoginActionRegion {
                rect: padded_hit_rect(rect, 16.0, 12.0),
                action: LoginAction::DeleteCharacter(index),
            });
        }
    } else {
        append_optional_sprite(
            &mut sprites,
            legacy_ui,
            "Login.img/CharSelect/BtSelect/disabled/0",
            scene_x(521.0),
            154.0 * UI_SCALE,
            UI_SCALE,
        )?;
        append_optional_sprite(
            &mut sprites,
            legacy_ui,
            "Login.img/CharSelect/BtDelete/disabled/0",
            scene_x(521.0),
            240.0 * UI_SCALE,
            UI_SCALE,
        )?;
    }
    Ok(LoginSceneAssets {
        sprites,
        actions,
        map_scene: None,
        animated_art,
        login_buttons: Vec::new(),
        save_id_indicator_draws: None,
    })
}

fn append_character_scroll_values(
    sprites: &mut Vec<DecodedSprite>,
    font: &fontdue::Font,
    stats: &openstory_protocol::CharacterStats,
    sheet: SpriteRect,
    scale: f32,
) {
    const VALUE_X_OFFSET: f32 = -3.0;
    const VALUE_Y_OFFSET: f32 = 1.0;
    let width = sheet.width.round() as usize;
    let height = sheet.height.round() as usize;
    let mut pixels = vec![0; width * height * 4];
    let size = 12.0 * scale;
    // Coordinates are within the NX stat sheet, including its ranking bands.
    let mut draw_value = |text: &str, left: f32, right: f32, midpoint_y: f32, centered: bool| {
        let right = ((right + VALUE_X_OFFSET) * scale).round() as i32;
        let left = ((left + VALUE_X_OFFSET) * scale).round() as i32;
        let text = ui_foundation::ellipsize(font, text, size, (right - left) as f32);
        let text_width = measured_text_width(font, &text, size).ceil() as i32;
        let x = if centered {
            (left + right - text_width) / 2
        } else {
            right - text_width
        };
        let mut glyphs = text
            .chars()
            .map(|character| font.metrics(character, size))
            .filter(|glyph| glyph.height > 0);
        let Some(first) = glyphs.next() else {
            return;
        };
        let (bottom, top) = glyphs.fold(
            (first.ymin, first.ymin + first.height as i32),
            |(bottom, top), glyph| {
                (
                    bottom.min(glyph.ymin),
                    top.max(glyph.ymin + glyph.height as i32),
                )
            },
        );
        // Place the visible glyphs at the cell midpoint. The text renderer
        // positions glyphs relative to a baseline below its y argument.
        let baseline = ((midpoint_y + VALUE_Y_OFFSET) * scale + (top + bottom) as f32 * 0.5)
            .round() as i32;
        let baseline = baseline.max(top + 1);
        let y = baseline - size.ceil() as i32 - 1;
        draw_dialogue_text(
            font,
            &mut pixels,
            width,
            height,
            &text,
            x,
            y,
            size,
            (right - x) as usize,
            (size.ceil() as usize) + 4,
            [55, 79, 112],
        );
    };
    draw_value(&character_job_name(stats.job), 49.0, 175.0, 9.0, false);
    for (left_stat, right_stat, midpoint_y) in [
        (i32::from(stats.level), i32::from(stats.fame), 27.0),
        (i32::from(stats.strength), i32::from(stats.intelligence), 45.0),
        (i32::from(stats.dexterity), i32::from(stats.luck), 63.0),
    ] {
        draw_value(&left_stat.to_string(), 49.0, 87.0, midpoint_y, false);
        draw_value(&right_stat.to_string(), 125.0, 175.0, midpoint_y, false);
    }
    let rank_value = |rank: Option<(i32, i8)>| {
        rank.filter(|(rank, _)| *rank > 0)
            .map(|(rank, _)| rank.to_string())
            .unwrap_or_else(|| "--".to_owned())
    };
    draw_value(&rank_value(stats.rank), 6.0, 177.0, 104.0, true);
    if stats.job >= 1000 {
        draw_value(&rank_value(stats.job_rank), 6.0, 177.0, 140.0, true);
    }
    sprites.push(DecodedSprite {
        texture_key: "character-select:scroll-values".to_owned(),
        rect: sheet,
        depth_order: 0,
        texture_width: width as u32,
        texture_height: height as u32,
        pixels: pixels.into(),
    });
}

fn append_character_selection_pets(
    sprites: &mut Vec<DecodedSprite>,
    item_archive: &NxArchive,
    look: &openstory_protocol::CharacterLook,
    feet_x: f32,
    feet_y: f32,
    scale: f32,
) -> Result<(), String> {
    let pets = look
        .pet_ids
        .iter()
        .copied()
        .filter(|item_id| *item_id > 0)
        .collect::<Vec<_>>();
    let first_x = 18.0 * scale;
    let pet_scale = scale * 0.8;
    let mut cache = MapArtCache::default();
    for (index, item_id) in pets.into_iter().enumerate() {
        let anchor_x = feet_x + first_x + index as f32 * 14.0 * scale;
        for stance in ["stand0", "stand1"] {
            let path = format!("Pet/{item_id}.img/{stance}/0");
            let Some(frame) = item_archive
                .root()
                .resolve(&path)
                .map_err(|error| error.to_string())?
            else {
                continue;
            };
            let first_sprite = sprites.len();
            append_map_art_sprite(
                sprites,
                &frame,
                &format!("character:pet:{item_id}/{stance}/0"),
                anchor_x,
                feet_y,
                255,
                false,
                &mut cache,
            )?;
            if sprites.len() > first_sprite {
                for sprite in &mut sprites[first_sprite..] {
                    sprite.rect.x = anchor_x + (sprite.rect.x - anchor_x) * pet_scale;
                    sprite.rect.y = feet_y + (sprite.rect.y - feet_y) * pet_scale;
                    sprite.rect.width *= pet_scale;
                    sprite.rect.height *= pet_scale;
                    sprite.depth_order = 0;
                }
                break;
            }
        }
    }
    Ok(())
}

fn load_character_customization_scene(
    map: &NxArchive,
    legacy_ui: &NxArchive,
    character_archive: &NxArchive,
    string_archive: &NxArchive,
    item_name_cache: &mut HashMap<i32, Option<String>>,
    caret_visible: bool,
    creation: &CharacterCreationState,
    font: &fontdue::Font,
    selected_world: Option<(&str, u8)>,
    backdrops: &mut LoginBackdropCache,
) -> Result<LoginSceneAssets, String> {
    let job = creation.job;
    let customize_asset = match job {
        1 => "NewChar",
        _ => return Err(format!("unsupported character-creation job {job}")),
    };
    let custom_path = format!("Login.img/{customize_asset}");
    let mut sprites = Vec::with_capacity(48);
    let mut actions = Vec::with_capacity(24);
    append_login_sky(&mut sprites, map, "Back/login.img/back/2")?;
    for cloud_x in [200.0_f32, 1000.0] {
        let cloud_sprite = sprites.len();
        append_sprite(
            &mut sprites,
            map,
            "Back/login.img/back/27",
            cloud_x * 1.28,
            300.0 * 1.28,
            1.28,
        )?;
        soften_login_art(&mut sprites[cloud_sprite..], backdrops);
        blend_horizontal_tile_seam(&mut sprites[cloud_sprite]);
        clip_last_login_sprite(&mut sprites);
    }
    for (path, x, y) in [
        ("15", 153.0_f32, 685.0_f32),
        ("16", 200.0, 400.0),
        ("17", 160.0, 263.0),
        ("18", 349.0, 1220.0),
    ] {
        let (x, y) = (x + 30.0, y - 9.0);
        let first_sprite = sprites.len();
        append_sprite(
            &mut sprites,
            map,
            &format!("Back/login.img/back/{path}"),
            x * 1.28,
            y * 1.28,
            1.28,
        )?;
        soften_login_art(&mut sprites[first_sprite..], backdrops);
        clip_last_login_sprite(&mut sprites);
    }
    append_login_frame(&mut sprites, legacy_ui, backdrops, 1.28)?;
    let pending = creation.awaiting_name || creation.awaiting_create;
    append_sprite(
        &mut sprites,
        legacy_ui,
        "Login.img/Common/step/3",
        0.0,
        40.0,
        1.28,
    )?;
    append_character_creation_option_text(
        &mut sprites,
        font,
        "Ver. 0.83",
        779.0,
        10.0,
        14.0,
        [26, 22, 18],
    );
    if let Some((world, channel)) = selected_world {
        append_sprite(
            &mut sprites,
            legacy_ui,
            "Login.img/Common/selectWorld",
            0.0,
            122.0,
            1.28,
        )?;
        for (label, y) in [
            (world.to_owned(), 136.0),
            (format!("CH.{}", u16::from(channel) + 1), 157.0),
        ] {
            let label = ui_foundation::ellipsize(font, &label, 12.0, 87.0);
            let x = 130.0 - ui_foundation::measure_text(font, &label, 12.0) / 2.0;
            append_text_sprite(&mut sprites, font, &label, x, y, 12.0);
        }
    }
    if let Some(rect) = append_optional_sprite(
        &mut sprites,
        legacy_ui,
        "Login.img/Common/BtStart/normal/0",
        CHARACTER_BACK_X,
        CHARACTER_BACK_Y,
        1.28,
    )? && !pending
    {
        actions.push(LoginActionRegion {
            rect,
            action: LoginAction::ReturnToWorld,
        });
    }
    append_optional_sprite(
        &mut sprites,
        legacy_ui,
        &format!("{custom_path}/scroll/0/3"),
        161.0,
        233.0,
        1.24,
    )?;
    const NAME_BOARD_X: f32 = 613.0;
    const NAME_BOARD_Y: f32 = 131.0;
    const NAME_BOARD_SCALE: f32 = 1.20;
    append_optional_sprite(
        &mut sprites,
        legacy_ui,
        &format!("{custom_path}/charName"),
        NAME_BOARD_X,
        NAME_BOARD_Y,
        NAME_BOARD_SCALE,
    )?;
    let selected = |pool: usize| -> Option<i32> {
        creation
            .pools
            .get(pool)?
            .get(*creation.indices.get(pool)?)
            .copied()
    };
    if let (
        Some(face),
        Some(hair),
        Some(color),
        Some(skin),
        Some(top),
        Some(bottom),
        Some(shoes),
        Some(weapon),
    ) = (
        selected(0),
        selected(1),
        selected(2),
        selected(3),
        selected(4),
        selected(5),
        selected(6),
        selected(7),
    ) {
        let hair_id = hair.saturating_add(color);
        let look = openstory_protocol::CharacterLook {
            female: creation.female,
            skin: u8::try_from(skin).unwrap_or(0),
            face_id: face,
            hair_id,
            equips: vec![(-5, top), (-6, bottom), (-7, shoes), (-11, weapon)],
            weapon_id: weapon,
            ..Default::default()
        };
        let mut avatar_cache = MapArtCache::default();
        append_character_preview(
            &mut sprites,
            character_archive,
            &look,
            396.0 * 1.28,
            343.0 * 1.28,
            1.28,
            true,
            &mut avatar_cache,
        )?;
    }

    for index in 0..8 {
        let y = (273.0 + index as f32 * 21.08).round();
        append_optional_sprite_at_top_left(
            &mut sprites,
            legacy_ui,
            &format!("{custom_path}/avatarSel/{index}/normal"),
            190.0,
            y,
            1.24,
        )?;
        let value = selected(index).unwrap_or_default();
        let value_name =
            character_creation_option_name(index, value, string_archive, item_name_cache);
        let value_text = ui_foundation::ellipsize(font, &value_name, 13.0, 132.0);
        let value_x = 357.0 - ui_foundation::measure_text(font, &value_text, 13.0) / 2.0;
        append_character_creation_option_text(
            &mut sprites,
            font,
            &value_text,
            value_x.round(),
            y + 1.0,
            13.0,
            [54, 39, 26],
        );
        for (direction, asset, x) in [(-1_i8, "BtLeft", 279.0), (1_i8, "BtRight", 426.0)] {
            let path = format!("{custom_path}/{asset}/normal/0");
            if let Some(rect) = append_optional_sprite_at_top_left(
                &mut sprites,
                legacy_ui,
                &path,
                x,
                y + 3.0,
                0.85,
            )? {
                if !pending {
                    actions.push(LoginActionRegion {
                        rect: padded_hit_rect(rect, 3.0, 3.0),
                        action: LoginAction::CycleCreationOption(index, direction),
                    });
                }
            }
        }
    }
    let gender_y = 448.0;
    for (female, label, x) in [(false, "Male", 204.0), (true, "Female", 319.0)] {
        let checkbox = if creation.female == female {
            "Basic.img/CheckBox/1"
        } else {
            "Basic.img/CheckBox/0"
        };
        append_optional_sprite_at_top_left(
            &mut sprites,
            legacy_ui,
            checkbox,
            x,
            gender_y + 5.0,
            1.0,
        )?;
        append_character_creation_option_text(
            &mut sprites,
            font,
            label,
            x + 17.0,
            gender_y,
            13.0,
            [54, 39, 26],
        );
        if !pending {
            actions.push(LoginActionRegion {
                rect: SpriteRect {
                    x,
                    y: gender_y,
                    width: 90.0,
                    height: 24.0,
                    blend_mode: BlendMode::Alpha,
                },
                action: LoginAction::ToggleCreationGender(female),
            });
        }
    }

    const NAME_X: f32 = NAME_BOARD_X + 32.0;
    const NAME_Y: f32 = NAME_BOARD_Y + 114.0;
    const NAME_SIZE: f32 = 14.0;
    if creation.name_available {
        append_sprite(
            &mut sprites,
            legacy_ui,
            "Basic.img/CheckBox/1",
            NAME_X + 159.0,
            NAME_Y + 16.0,
            1.0,
        )?;
    }
    if !creation.name.is_empty() {
        append_character_creation_option_text(
            &mut sprites,
            font,
            &creation.name,
            NAME_X + 8.0,
            NAME_Y + 12.0,
            NAME_SIZE,
            [191, 229, 255],
        );
    }
    if creation.name_focused && !pending && caret_visible {
        let text_width = ui_foundation::measure_text(font, &creation.name, NAME_SIZE);
        append_ui_solid_rect(
            &mut sprites,
            "character-create-caret",
            NAME_X + 9.0 + text_width.round(),
            NAME_Y + 16.0,
            1,
            13,
            [191, 229, 255, 255],
        );
    }
    // The button includes wood grain that lines up with the name board at this offset.
    let check_state = if pending { "disabled" } else { "normal" };
    if let Some(rect) = append_optional_sprite_at_top_left(
        &mut sprites,
        legacy_ui,
        &format!("{custom_path}/BtCheck/{check_state}/0"),
        NAME_BOARD_X + 131.0 * NAME_BOARD_SCALE,
        NAME_BOARD_Y + 66.0 * NAME_BOARD_SCALE,
        NAME_BOARD_SCALE,
    )? && !pending
    {
        actions.push(LoginActionRegion {
            rect,
            action: LoginAction::CheckCreationName,
        });
    }
    if !pending {
        actions.push(LoginActionRegion {
            rect: SpriteRect {
                x: NAME_X,
                y: NAME_Y + 8.0,
                width: 177.0,
                height: 29.0,
                blend_mode: BlendMode::Alpha,
            },
            action: LoginAction::FocusCreationName,
        });
    }
    let yes_state = if pending { "disabled" } else { "normal" };
    let no_state = if pending { "disabled" } else { "normal" };
    let button_y = NAME_BOARD_Y + 211.0;
    let yes_rect = append_optional_sprite(
        &mut sprites,
        legacy_ui,
        &format!("{custom_path}/BtYes/{yes_state}/0"),
        NAME_BOARD_X + 21.0,
        button_y,
        NAME_BOARD_SCALE,
    )?;
    if !pending && let Some(rect) = yes_rect {
        actions.push(LoginActionRegion {
            rect,
            action: LoginAction::SubmitCharacterCreation,
        });
    }
    // The Cancel sprite includes the right trim of the hanging name board.
    let no_rect = append_optional_sprite(
        &mut sprites,
        legacy_ui,
        &format!("{custom_path}/BtNo/{no_state}/0"),
        NAME_BOARD_X + 129.0,
        button_y,
        NAME_BOARD_SCALE,
    )?;
    if !pending && let Some(rect) = no_rect {
        actions.push(LoginActionRegion {
            rect,
            action: LoginAction::CancelCharacterCreation,
        });
    }
    if pending {
        let notice = if creation.awaiting_name {
            "Checking name…"
        } else {
            "Creating character…"
        };
        let width = ui_foundation::measure_text(font, notice, 12.0).ceil() as u32 + 16;
        let x = (NAME_BOARD_X + 117.0 - width as f32 / 2.0).round();
        let y = NAME_BOARD_Y + 284.0;
        append_ui_solid_rect(
            &mut sprites,
            &format!("character-create-notice:{width}"),
            x,
            y,
            width,
            23,
            [199, 226, 246, 255],
        );
        append_character_creation_option_text(
            &mut sprites,
            font,
            notice,
            x + 8.0,
            y + 3.0,
            12.0,
            [54, 39, 26],
        );
    }

    Ok(LoginSceneAssets {
        sprites,
        actions,
        map_scene: None,
        animated_art: Vec::new(),
        login_buttons: Vec::new(),
        save_id_indicator_draws: None,
    })
}

fn clip_last_login_sprite(sprites: &mut [DecodedSprite]) {
    let Some(sprite) = sprites.last_mut() else {
        return;
    };
    let rect = sprite.rect;
    let source_width = sprite.texture_width as usize;
    let source_height = sprite.texture_height as usize;
    if rect.x >= 0.0
        && rect.y >= 0.0
        && rect.x + rect.width <= 1024.0
        && rect.y + rect.height <= 768.0
        || rect.width <= 0.0
        || rect.height <= 0.0
        || source_width == 0
        || source_height == 0
    {
        return;
    }
    let left = rect.x.max(0.0);
    let top = rect.y.max(0.0);
    let right = (rect.x + rect.width).min(1024.0);
    let bottom = (rect.y + rect.height).min(768.0);
    if right <= left || bottom <= top {
        return;
    }
    let source_left =
        (((left - rect.x) / rect.width * source_width as f32).floor() as usize).min(source_width);
    let source_top =
        (((top - rect.y) / rect.height * source_height as f32).floor() as usize).min(source_height);
    let source_right =
        (((right - rect.x) / rect.width * source_width as f32).ceil() as usize).min(source_width);
    let source_bottom = (((bottom - rect.y) / rect.height * source_height as f32).ceil() as usize)
        .min(source_height);
    let crop_width = source_right.saturating_sub(source_left);
    let crop_height = source_bottom.saturating_sub(source_top);
    if crop_width == 0 || crop_height == 0 {
        return;
    }
    let mut cropped = Vec::with_capacity(crop_width * crop_height * 4);
    for row in source_top..source_bottom {
        let start = (row * source_width + source_left) * 4;
        cropped.extend_from_slice(&sprite.pixels[start..start + crop_width * 4]);
    }
    sprite.texture_key = format!(
        "{}:canvas-clip:{source_left}:{source_top}:{source_right}:{source_bottom}",
        sprite.texture_key
    );
    sprite.texture_width = crop_width as u32;
    sprite.texture_height = crop_height as u32;
    sprite.pixels = Arc::from(cropped);
    sprite.rect.x = left;
    sprite.rect.y = top;
    sprite.rect.width = right - left;
    sprite.rect.height = bottom - top;
}

fn append_login_frame(
    sprites: &mut Vec<DecodedSprite>,
    archive: &NxArchive,
    backdrops: &mut LoginBackdropCache,
    scale: f32,
) -> Result<(), String> {
    let first_sprite = sprites.len();
    append_sprite(
        sprites,
        archive,
        "Login.img/Common/frame",
        512.0,
        384.0,
        scale,
    )?;
    soften_login_art(&mut sprites[first_sprite..], backdrops);
    Ok(())
}

fn append_login_sky(sprites: &mut Vec<DecodedSprite>, map: &NxArchive, path: &str) -> Result<(), String> {
    const ROW_RADIUS: usize = 4;
    let index = sprites.len();
    append_sprite(sprites, map, path, 10.0, 300.0, 1.0)?;
    let sprite = &mut sprites[index];
    sprite.rect = SpriteRect {
        x: 0.0,
        y: 0.0,
        width: 1024.0,
        height: 768.0,
        blend_mode: BlendMode::Alpha,
    };
    // The narrow sky strips encode a vertical gradient. Average across the
    // strip and a few nearby rows to remove the repeating quantization pattern.
    let width = sprite.texture_width as usize;
    let height = sprite.texture_height as usize;
    if width <= 1 || height == 0 {
        return Ok(());
    }

    let source = sprite.pixels.as_ref();
    let mut pixels = vec![0; height * 4];
    for y in 0..height {
        let first = y.saturating_sub(ROW_RADIUS) * width * 4;
        let end = (y + ROW_RADIUS + 1).min(height) * width * 4;
        let samples = ((end - first) / 4) as u32;
        for channel in 0..4 {
            let sum = source[first + channel..end]
                .iter()
                .step_by(4)
                .map(|value| u32::from(*value))
                .sum::<u32>();
            pixels[y * 4 + channel] = ((sum + samples / 2) / samples) as u8;
        }
    }
    sprite.texture_width = 1;
    sprite.pixels = Arc::from(pixels);
    Ok(())
}

// The drifting cloud is repeated edge-to-edge, so blend its narrow side edges
// to prevent alpha differences between the first and last columns showing.
fn blend_horizontal_tile_seam(sprite: &mut DecodedSprite) {
    const BLEND_WIDTH: usize = 4;

    let width = sprite.texture_width as usize;
    let height = sprite.texture_height as usize;
    if width <= BLEND_WIDTH * 2 || height == 0 {
        return;
    }

    let source = sprite.pixels.as_ref();
    let mut pixels = source.to_vec();
    for y in 0..height {
        let row = y * width * 4;
        let left_edge = row;
        let right_edge = row + (width - 1) * 4;
        let left_alpha = f32::from(source[left_edge + 3]) / 255.0;
        let right_alpha = f32::from(source[right_edge + 3]) / 255.0;
        let seam_alpha = (left_alpha + right_alpha) * 0.5;
        let mut seam_premultiplied = [0.0; 3];
        for (channel, value) in seam_premultiplied.iter_mut().enumerate() {
            *value = (f32::from(source[left_edge + channel]) * left_alpha
                + f32::from(source[right_edge + channel]) * right_alpha)
                * 0.5;
        }

        for depth in 0..BLEND_WIDTH {
            let toward_source = depth as f32 / (BLEND_WIDTH - 1) as f32;
            for x in [depth, width - 1 - depth] {
                let pixel = row + x * 4;
                let alpha = f32::from(source[pixel + 3]) / 255.0;
                let blended_alpha =
                    seam_alpha * (1.0 - toward_source) + alpha * toward_source;
                for (channel, seam_value) in seam_premultiplied.iter().enumerate() {
                    let premultiplied = seam_value * (1.0 - toward_source)
                        + f32::from(source[pixel + channel]) * alpha * toward_source;
                    pixels[pixel + channel] = if blended_alpha > 0.0 {
                        (premultiplied / blended_alpha).round().clamp(0.0, 255.0) as u8
                    } else {
                        0
                    };
                }
                pixels[pixel + 3] = (blended_alpha * 255.0).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    sprite.pixels = Arc::from(pixels);
}

fn append_character_creation_option_text(
    sprites: &mut Vec<DecodedSprite>,
    font: &fontdue::Font,
    text: &str,
    x: f32,
    y: f32,
    font_size: f32,
    color: [u8; 3],
) {
    const WIDTH: u32 = 360;
    const HEIGHT: u32 = 28;
    let mut pixels = rasterize_label(font, text, font_size, WIDTH, HEIGHT);
    for pixel in pixels.chunks_exact_mut(4) {
        if pixel[3] > 0 {
            pixel[..3].copy_from_slice(&color);
        }
    }
    sprites.push(DecodedSprite {
        texture_key: format!(
            "character-create-label:{font_size}:{text}:{:02x}{:02x}{:02x}",
            color[0], color[1], color[2]
        ),
        rect: SpriteRect {
            x,
            y,
            width: WIDTH as f32,
            height: HEIGHT as f32,
            blend_mode: BlendMode::Alpha,
        },
        depth_order: 0,
        texture_width: WIDTH,
        texture_height: HEIGHT,
        pixels: pixels.into(),
    });
}

fn append_character_selection_name_tag(
    sprites: &mut Vec<DecodedSprite>,
    legacy_ui: &NxArchive,
    font: &fontdue::Font,
    name: &str,
    feet_x: f32,
    feet_y: f32,
    ui_scale: f32,
    selected: bool,
) -> Result<(), String> {
    let tag_path = if selected {
        "Login.img/CharSelect/nameTag/1"
    } else {
        "Login.img/CharSelect/nameTag/0"
    };
    let text_size = 12.0 * ui_scale;
    let text_width = measured_text_width(font, name, text_size);
    let tag_center_x = feet_x + 2.0 * ui_scale;
    let tag_x = tag_center_x - (6.0 * ui_scale + text_width * 0.5);
    let tag_y = feet_y + 2.0 * ui_scale;

    append_optional_sprite_at_top_left(
        sprites,
        legacy_ui,
        &format!("{tag_path}/0"),
        tag_x,
        tag_y,
        ui_scale,
    )?;
    let mut offset = 0.0;
    while offset < text_width {
        append_optional_sprite_at_top_left(
            sprites,
            legacy_ui,
            &format!("{tag_path}/1"),
            tag_x + 6.0 * ui_scale + offset,
            tag_y,
            ui_scale,
        )?;
        offset += 9.0 * ui_scale;
    }
    append_optional_sprite_at_top_left(
        sprites,
        legacy_ui,
        &format!("{tag_path}/2"),
        tag_x + 6.0 * ui_scale + text_width,
        tag_y,
        ui_scale,
    )?;

    let text_x = tag_center_x - text_width * 0.5;
    let shadow_color = if selected { [65, 49, 40] } else { [42, 35, 29] };
    let text_color = if selected {
        [255, 255, 255]
    } else {
        [194, 183, 156]
    };
    append_character_creation_option_text(
        sprites,
        font,
        name,
        text_x + 0.7,
        tag_y + 0.7,
        text_size,
        shadow_color,
    );
    append_character_creation_option_text(
        sprites, font, name, text_x, tag_y, text_size, text_color,
    );
    Ok(())
}

fn character_creation_option_name(
    option: usize,
    item_id: i32,
    string_archive: &NxArchive,
    item_name_cache: &mut HashMap<i32, Option<String>>,
) -> String {
    fn lookup_name(archive: &NxArchive, path: &str) -> Option<String> {
        let node = archive.root().resolve(path).ok().flatten()?;
        match node.value().ok()? {
            NodeValue::String(value) if !value.trim().is_empty() => Some(value),
            _ => None,
        }
    }

    match option {
        0 => lookup_name(string_archive, &format!("Eqp.img/Eqp/Face/{item_id}/name"))
            .unwrap_or_else(|| format!("Face {item_id}")),
        1 => lookup_name(string_archive, &format!("Eqp.img/Eqp/Hair/{item_id}/name"))
            .unwrap_or_else(|| format!("Hair {item_id}")),
        2 => [
            "Black", "Red", "Orange", "Blonde", "Green", "Blue", "Violet", "Brown",
        ]
        .get(usize::try_from(item_id).unwrap_or(usize::MAX))
        .copied()
        .unwrap_or("Unknown color")
        .to_owned(),
        3 => [
            "Light",
            "Tan",
            "Dark",
            "Pale",
            "Blue",
            "Green",
            "Unknown skin",
            "Unknown skin",
            "Unknown skin",
            "Grey",
            "Pink",
            "Red",
        ]
        .get(usize::try_from(item_id).unwrap_or(usize::MAX))
        .copied()
        .unwrap_or("Unknown skin")
        .to_owned(),
        4..=7 => item_name(item_id, string_archive, item_name_cache),
        _ => format!("Appearance {item_id}"),
    }
}

fn append_ui_solid_rect(
    sprites: &mut Vec<DecodedSprite>,
    texture_key: &str,
    x: f32,
    y: f32,
    width: u32,
    height: u32,
    color: [u8; 4],
) {
    let mut pixels = vec![0; width as usize * height as usize * 4];
    for pixel in pixels.chunks_exact_mut(4) {
        pixel.copy_from_slice(&color);
    }
    sprites.push(DecodedSprite {
        texture_key: texture_key.to_owned(),
        rect: SpriteRect {
            x,
            y,
            width: width as f32,
            height: height as f32,
            blend_mode: BlendMode::Alpha,
        },
        depth_order: 0,
        texture_width: width,
        texture_height: height,
        pixels: pixels.into(),
    });
}

fn padded_hit_rect(rect: SpriteRect, horizontal: f32, vertical: f32) -> SpriteRect {
    SpriteRect {
        x: rect.x - horizontal,
        y: rect.y - vertical,
        width: rect.width + horizontal * 2.0,
        height: rect.height + vertical * 2.0,
        blend_mode: rect.blend_mode,
    }
}

fn append_ui_outline_rect(
    sprites: &mut Vec<DecodedSprite>,
    texture_key: &str,
    rect: SpriteRect,
    thickness: f32,
    color: [u8; 4],
) {
    let thickness = thickness.ceil().max(1.0) as u32;
    let width = rect.width.ceil().max(1.0) as u32;
    let height = rect.height.ceil().max(1.0) as u32;
    let vertical = height.saturating_sub(thickness * 2);
    append_ui_solid_rect(
        sprites,
        &format!("{texture_key}:top"),
        rect.x,
        rect.y,
        width,
        thickness,
        color,
    );
    append_ui_solid_rect(
        sprites,
        &format!("{texture_key}:bottom"),
        rect.x,
        rect.y + height as f32 - thickness as f32,
        width,
        thickness,
        color,
    );
    append_ui_solid_rect(
        sprites,
        &format!("{texture_key}:left"),
        rect.x,
        rect.y + thickness as f32,
        thickness,
        vertical,
        color,
    );
    append_ui_solid_rect(
        sprites,
        &format!("{texture_key}:right"),
        rect.x + width as f32 - thickness as f32,
        rect.y + thickness as f32,
        thickness,
        vertical,
        color,
    );
}

fn load_character_creation_options(
    archive: &NxArchive,
    job: u16,
    female: bool,
) -> Result<Vec<Vec<i32>>, String> {
    let base = match job {
        1 => "MakeCharInfo.img/Info/Char",
        _ => return Err(format!("unsupported character-creation job {job}")),
    };
    let gender = if female { "Female" } else { "Male" };
    let root = archive
        .root()
        .resolve(&format!("{base}{gender}"))
        .map_err(|error| error.to_string())?
        .ok_or_else(|| format!("character option node {base}{gender} is missing"))?;
    let mut pools = vec![Vec::new(); 8];
    for category in root.children().map_err(|error| error.to_string())? {
        let category_id = category
            .name()
            .map_err(|error| error.to_string())?
            .parse::<usize>()
            .map_err(|_| "character option category is not numeric".to_owned())?;
        if category_id >= pools.len() {
            continue;
        }
        for value in category.children().map_err(|error| error.to_string())? {
            if let NodeValue::Integer(value) = value.value().map_err(|error| error.to_string())? {
                if let Ok(value) = i32::try_from(value) {
                    pools[category_id].push(value);
                }
            }
        }
    }
    if pools.iter().any(Vec::is_empty) {
        return Err("one or more character appearance pools are empty".to_owned());
    }
    Ok(pools)
}

fn creation_name_is_forbidden(archive: &NxArchive, name: &str) -> bool {
    let Ok(Some(root)) = archive.root().resolve("ForbiddenName.img") else {
        return false;
    };
    let folded_name = name.to_lowercase();
    root.children().ok().into_iter().flatten().any(|entry| {
        let value = match entry.value() {
            Ok(NodeValue::String(value)) => value,
            _ => entry.name().unwrap_or_default(),
        };
        !value.is_empty() && folded_name.contains(&value.to_lowercase())
    })
}
