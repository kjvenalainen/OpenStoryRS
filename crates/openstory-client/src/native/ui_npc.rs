fn map_string_category(map_id: i32) -> &'static str {
    if map_id < 100_000_000 {
        "maple"
    } else if map_id < 200_000_000 {
        "victoria"
    } else if map_id < 300_000_000 {
        "ossyria"
    } else if map_id < 540_000_000 {
        "elin"
    } else if map_id < 600_000_000 {
        "singapore"
    } else if map_id < 670_000_000 {
        "MasteriaGL"
    } else if map_id < 682_000_000 {
        let prefix3 = (map_id / 1_000_000) * 1_000_000;
        let prefix4 = (map_id / 100_000) * 100_000;
        if prefix3 == 674_000_000 || prefix4 == 680_100_000 || prefix4 == 889_100_000 {
            "etc"
        } else if prefix3 == 677_000_000 {
            "Episode1GL"
        } else {
            "weddingGL"
        }
    } else if map_id < 683_000_000 {
        "HalloweenGL"
    } else if map_id < 800_000_000 {
        "event"
    } else if map_id < 900_000_000 {
        "jp"
    } else {
        "etc"
    }
}

fn map_string_name(archive: &NxArchive, map_id: i32) -> Option<String> {
    let category = map_string_category(map_id);
    nx_string_value(archive, &format!("Map.img/{category}/{map_id}/mapName"))
}

fn map_string_street_name(archive: &NxArchive, map_id: i32) -> Option<String> {
    let category = map_string_category(map_id);
    nx_string_value(archive, &format!("Map.img/{category}/{map_id}/streetName"))
}

fn dialogue_map_name(archive: &NxArchive, map_id: i32) -> Option<String> {
    map_string_name(archive, map_id).or_else(|| match map_id {
        // Icarus's Say.img/28272/0/yes/0 is missing the last zero. Its quest
        // description references Kerning City Construction Site as 103010000.
        10_301_000 => map_string_name(archive, 103_010_000),
        _ => None,
    })
}

fn format_npc_dialogue_text(
    text: &str,
    player_name: &str,
    string_archive: &NxArchive,
    item_name_cache: &mut HashMap<i32, Option<String>>,
    item_archive: &NxArchive,
    character_archive: &NxArchive,
    skill_archive: &NxArchive,
    ui_archive: &NxArchive,
    icon_cache: &mut HashMap<i32, Option<(u32, u32, Arc<[u8]>)>>,
) -> (String, NpcInlineIcons) {
    let normalized = text.replace("\\r\\n", "\n").replace("\\r", "\n");
    let characters = normalized.chars().collect::<Vec<_>>();
    let mut output = String::with_capacity(text.len());
    let mut item_macro_ids = Vec::new();
    let mut inline_icons = NpcInlineIcons::new();
    let mut icon_markers = HashMap::new();
    let mut index = 0;
    while index < characters.len() {
        let character = characters[index];
        if character == '\\' && characters.get(index + 1) == Some(&'n') {
            output.push('\n');
            index += 2;
            continue;
        }
        if character.is_control() && !matches!(character, '\n' | '\t') {
            index += 1;
            continue;
        }
        if character == 'M'
            && characters.get(index + 1) == Some(&'a')
            && characters.get(index + 2) == Some(&'p')
            && characters.get(index + 3) == Some(&' ')
        {
            let map_id_start = index + 4;
            let map_id_end = map_id_start
                + characters[map_id_start..]
                    .iter()
                    .take_while(|value| value.is_ascii_digit())
                    .count();
            let has_map_id = map_id_end > map_id_start;
            let has_token_boundary = match characters.get(map_id_end) {
                Some(next) => !next.is_ascii_alphanumeric() && *next != '_',
                None => true,
            };
            if has_map_id
                && has_token_boundary
                && let Ok(map_id) = characters[map_id_start..map_id_end]
                    .iter()
                    .collect::<String>()
                    .parse::<i32>()
                && let Some(map_name) = dialogue_map_name(string_archive, map_id)
            {
                output.push_str(&map_name);
                index = map_id_end;
                continue;
            }
        }
        if character != '#' {
            output.push(character);
            index += 1;
            continue;
        }
        let Some(code) = characters.get(index + 1).copied() else {
            output.push('#');
            break;
        };
        if let Some(style) = match code {
            'b' => Some('\u{f0000}'),
            'k' => Some('\u{f0001}'),
            'r' => Some('\u{f0002}'),
            'd' => Some('\u{f0003}'),
            'e' => Some('\u{f0004}'),
            'n' => Some('\u{f0005}'),
            'g' => Some('\u{f0006}'),
            _ => None,
        } {
            output.push(style);
            index += 2;
            continue;
        }
        if code == 'c' {
            index += 2;
            continue;
        }
        if code == 'h' {
            let mut end = index + 2;
            while characters.get(end).is_some_and(|c| *c == ' ' || c.is_ascii_digit()) {
                end += 1;
            }
            if characters.get(end) == Some(&'#') {
                output.push_str(player_name);
                index = end + 1;
                continue;
            }
        }
        if matches!(code, 'L' | 'l') {
            output.push('#');
            output.push(code);
            index += 2;
            continue;
        }
        if !code.is_ascii_alphabetic() {
            output.push('#');
            index += 1;
            continue;
        }
        let Some(end) = characters[index + 2..]
            .iter()
            .position(|value| *value == '#')
        else {
            output.push('#');
            index += 1;
            continue;
        };
        let end = index + 2 + end;
        let id = characters[index + 2..end].iter().collect::<String>();
        if !id.is_empty() && id.chars().all(|value| value.is_ascii_digit()) {
            if let Ok(id_number) = id.parse::<i32>() {
                match code {
                    'p' => output.push_str(
                        &nx_string_value(string_archive, &format!("Npc.img/{id}/name"))
                            .unwrap_or_else(|| format!("NPC {id}")),
                    ),
                    'm' => output.push_str(
                        &dialogue_map_name(string_archive, id_number)
                            .unwrap_or_else(|| format!("Map {id}")),
                    ),
                    'o' => output.push_str(
                        &nx_string_value(string_archive, &format!("Mob.img/{id}/name"))
                            .unwrap_or_else(|| format!("Mob {id}")),
                    ),
                    't' | 'z' => {
                        item_macro_ids.push(id);
                        output.push_str(&item_name(id_number, string_archive, item_name_cache));
                    }
                    'v' | 'i' | 'q' | 's' | 'f' => {
                        let icon_kind = if code == 'i' { 'v' } else { code };
                        if matches!(code, 'v' | 'i') {
                            item_macro_ids.push(id);
                        }
                        if let Some(marker) = icon_markers.get(&(icon_kind, id_number)).copied() {
                            output.push(marker);
                        } else if inline_icons.len() < 0x18ff
                            && let Some(icon) = npc_dialogue_icon(
                                icon_kind,
                                id_number,
                                item_archive,
                                character_archive,
                                skill_archive,
                                ui_archive,
                                icon_cache,
                            )
                            && let Some(marker) = char::from_u32(0xe000 + inline_icons.len() as u32)
                        {
                            inline_icons.insert(marker, icon);
                            icon_markers.insert((icon_kind, id_number), marker);
                            output.push(marker);
                        }
                    }
                    _ => {}
                }
                index = end + 1;
                continue;
            }
        }
        output.push('#');
        index += 1;
    }

    for id in item_macro_ids.into_iter().filter(|id| id.len() >= 4) {
        let mut search_from = 0;
        while let Some(relative) = output.get(search_from..).and_then(|tail| tail.find(&id)) {
            let start = search_from + relative;
            let end = start + id.len();
            let left_is_digit = start > 0
                && output[..start]
                    .chars()
                    .next_back()
                    .is_some_and(|value| value.is_ascii_digit());
            let right_is_digit = output[end..]
                .chars()
                .next()
                .is_some_and(|value| value.is_ascii_digit());
            if left_is_digit || right_is_digit {
                search_from = end;
                continue;
            }
            let mut remove_start = start;
            let mut remove_end = end;
            if output[..start].ends_with(' ') {
                remove_start -= 1;
            } else if output[end..].starts_with(' ') {
                remove_end += 1;
            }
            output.replace_range(remove_start..remove_end, "");
            search_from = remove_start;
        }
    }
    (output, inline_icons)
}

fn npc_dialogue_icon(
    kind: char,
    id: i32,
    item_archive: &NxArchive,
    character_archive: &NxArchive,
    skill_archive: &NxArchive,
    ui_archive: &NxArchive,
    icon_cache: &mut HashMap<i32, Option<(u32, u32, Arc<[u8]>)>>,
) -> Option<(u32, u32, Arc<[u8]>)> {
    if kind == 'v' {
        return inventory_item_icon(id, item_archive, character_archive, icon_cache);
    }
    let (archive, path) = match kind {
        'q' => (ui_archive, format!("UIWindow.img/QuestIcon/{id}")),
        's' => (
            skill_archive,
            format!("{:03}.img/skill/{id:07}/icon", id / 10_000),
        ),
        'f' => (
            character_archive,
            format!("Face/000{id:05}.img/default/face"),
        ),
        _ => return None,
    };
    let node = resolve_ui_path(&archive.root(), &path).ok().flatten()?;
    let art = first_bitmap_node(&node).ok().flatten()?;
    let bitmap = art.bitmap().ok().flatten()?;
    let (width, height) = (u32::from(bitmap.width()), u32::from(bitmap.height()));
    if width == 0 || height == 0 || width > 512 || height > 512 {
        return None;
    }
    Some((width, height, bitmap.decode_bgra_shared().ok()?))
}

fn parse_npc_selections(text: &str) -> (String, Vec<(i32, String)>) {
    let mut plain = String::new();
    let mut selections = Vec::new();
    let mut cursor = 0;
    while let Some(relative_start) = text[cursor..].find("#L") {
        let start = cursor + relative_start;
        plain.push_str(&text[cursor..start]);
        let id_start = start + 2;
        let Some(id_end_relative) = text[id_start..].find('#') else {
            plain.push_str(&text[start..]);
            return (clean_npc_markup(&plain), selections);
        };
        let id_end = id_start + id_end_relative;
        let Ok(selection_id) = text[id_start..id_end].parse::<i32>() else {
            plain.push_str(&text[start..id_end + 1]);
            cursor = id_end + 1;
            continue;
        };
        let label_start = id_end + 1;
        // Several shipped island quiz pages omit #l, including Robin's last question.
        let rest = &text[label_start..];
        let terminator = rest.find("#l");
        let next_option = rest.find("#L");
        let label_length = [terminator, next_option]
            .into_iter()
            .flatten()
            .min()
            .unwrap_or(rest.len());
        let label_end = label_start + label_length;
        selections.push((
            selection_id,
            clean_npc_markup(&text[label_start..label_end])
                .trim()
                .to_owned(),
        ));
        cursor = label_end
            + if terminator == Some(label_length) {
                2
            } else {
                0
            };
    }
    plain.push_str(&text[cursor..]);
    (clean_npc_markup(&plain).trim().to_owned(), selections)
}

fn clean_npc_markup(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    // Quest and NPC NX strings commonly store escaped CR line endings. Convert
    // them before stripping markup so the quest-log excerpt renders like live dialogue.
    let normalized = text
        .replace("\\r\\n", "\n")
        .replace("\\n", "\n")
        .replace("\\r", "\n")
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    let mut chars = normalized.chars().peekable();
    while let Some(character) = chars.next() {
        if character == '\\' && chars.peek() == Some(&'n') {
            chars.next();
            output.push('\n');
        } else if character == '#' {
            if chars.peek() == Some(&'L') {
                chars.next();
                while chars.peek().is_some_and(char::is_ascii_digit) {
                    chars.next();
                }
                if chars.peek() == Some(&'#') {
                    chars.next();
                }
            } else if chars.peek() == Some(&'l') {
                chars.next();
            } else if let Some(next) = chars.next() {
                if next.is_ascii_alphabetic() {
                    if !matches!(next, 'b' | 'k' | 'r' | 'd' | 'g' | 'e' | 'n' | 'h') {
                        while chars.next().is_some_and(|value| value != '#') {}
                    }
                } else {
                    output.push(character);
                    output.push(next);
                }
            }
        } else {
            output.push(character);
        }
    }
    output
}

fn strip_npc_selection_markup(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    let mut cursor = 0;
    while cursor < text.len() {
        let remaining = &text[cursor..];
        if remaining.starts_with("#l") {
            // A plain text page does not render choices as separate rows. Preserve
            // their boundary so the body reflow does not join adjacent entries.
            if !output.ends_with('\n') {
                output.push('\n');
            }
            cursor += 2;
            continue;
        }
        if remaining.starts_with("#L") {
            let digits_start = cursor + 2;
            let digits_end = digits_start
                + text[digits_start..]
                    .bytes()
                    .take_while(u8::is_ascii_digit)
                    .count();
            if digits_end > digits_start && text[digits_end..].starts_with('#') {
                cursor = digits_end + 1;
                continue;
            }
        }
        let character = remaining.chars().next().expect("cursor is within text");
        output.push(character);
        cursor += character.len_utf8();
    }
    output
}

fn merchant_item_info(
    item_archive: &NxArchive,
    character_archive: &NxArchive,
    item_id: i32,
) -> Option<openstory_assets::NxNode> {
    let item_prefix = item_id / 10_000;
    let item_file = format!("0{item_id}.img");
    let item_node = format!("0{item_id}");
    let (archive, info_path) = match item_id / 1_000_000 {
        1 => {
            let category = match item_prefix {
                180..=183 => "PetEquip",
                190 | 191 => "TamingMob",
                _ => match item_prefix - 100 {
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
                    _ => return None,
                },
            };
            (character_archive, format!("{category}/{item_file}/info"))
        }
        2 => (
            item_archive,
            format!("Consume/0{item_prefix}.img/{item_node}/info"),
        ),
        3 => (
            item_archive,
            format!("Install/0{item_prefix}.img/{item_node}/info"),
        ),
        4 => (
            item_archive,
            format!("Etc/0{item_prefix}.img/{item_node}/info"),
        ),
        _ => return None,
    };
    resolve_ui_path(&archive.root(), &info_path).ok().flatten()
}

fn merchant_stock_block_reason(
    item: &openstory_protocol::InventoryItem,
    item_archive: &NxArchive,
    character_archive: &NxArchive,
) -> Option<&'static str> {
    if item.inventory_type == openstory_protocol::InventoryType::Cash || item.cash {
        return Some("Cash items cannot be listed in a player shop.");
    }
    let info = merchant_item_info(item_archive, character_archive, item.item_id)?;
    if item_flag_is_set(&info, "cash") {
        Some("Cash items cannot be listed in a player shop.")
    } else if item_flag_is_set(&info, "tradeBlock") {
        Some("This item cannot be traded or listed in a player shop.")
    } else {
        None
    }
}

fn item_flag_is_set(info: &openstory_assets::NxNode, name: &str) -> bool {
    integer_property(info, name).is_some_and(|value| value != 0)
}

fn format_meso_amount(amount: i64) -> String {
    let digits = amount.max(0).to_string();
    let mut reversed = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().rev().enumerate() {
        if index > 0 && index % 3 == 0 {
            reversed.push(',');
        }
        reversed.push(digit);
    }
    format!("{} Mesos", reversed.chars().rev().collect::<String>())
}

// All NPC dialogue coordinates are NX-local: bitmap anchors, text and hitboxes
// share one 529x260 panel coordinate space. The panel itself is centered in the
// 1024x768 logical canvas (render scaling is applied later by the UI renderer).
struct NpcDialogueLayout;

impl NpcDialogueLayout {
    const WIDTH: usize = 529;
    const HEIGHT: usize = 260;
    const BOTTOM_Y: usize = 202;
    const PANEL_X: f32 = (1024.0 - Self::WIDTH as f32) / 2.0;
    const PANEL_Y: f32 = (768.0 - Self::HEIGHT as f32) / 2.0;

    const NPC_BAR_X: i32 = 22;
    const NPC_BAR_Y: i32 = 141;
    const NPC_BAR_WIDTH: i32 = 121;
    const NPC_CENTER_X: i32 = Self::NPC_BAR_X + Self::NPC_BAR_WIDTH / 2;
    const PORTRAIT_LEFT_PADDING: usize = 64;
    const PORTRAIT_TOP_PADDING: usize = 256;
    const TEXT_X: i32 = 166;
    const TEXT_Y: i32 = 48;
    const TEXT_WIDTH: usize = 320;
    const SCROLL_X: usize = 490;
    const INPUT_X: i32 = Self::TEXT_X + 8;
    const INPUT_Y: i32 = 177;
    const INPUT_HEIGHT: usize = 20;
    const NUMBER_MINUS_X: i32 = Self::TEXT_X + 55;
    const NUMBER_VALUE_X: i32 = Self::TEXT_X + 105;
    const NUMBER_PLUS_X: i32 = Self::TEXT_X + 174;
    const NUMBER_MAX_X: i32 = Self::TEXT_X + 218;
    const SELECTION_HEIGHT: usize = 23;
    const SELECTION_ROW_GAP: i32 = 4;
    const SELECTION_TEXT_GAP: i32 = 4;
    const SELECTION_TEXT_INSET: i32 = 2;
    const CLOSE_X: i32 = 9;
    const YES_X: i32 = 400;
    const NO_X: i32 = 465;
    const PREV_X: i32 = 389;
    const NEXT_X: i32 = 471;
    const OK_X: i32 = 471;
    const SELECTION_BOTTOM_Y: i32 = Self::BOTTOM_Y as i32;
    const SELECTION_TEXT_VIEW_HEIGHT: usize = (Self::SELECTION_BOTTOM_Y
        - Self::TEXT_Y
        - 48) as usize;
    const BUTTON_Y: i32 = 236;

    fn selection_start_y(text_view_height: usize) -> i32 {
        Self::TEXT_Y + text_view_height as i32 + Self::SELECTION_TEXT_GAP
    }
}

fn append_npc_dialogue_input(input: &mut String, message_type: i8, text: &str) {
    let limit = match message_type {
        2 => 50,
        3 => 16,
        _ => return,
    };
    for character in text.chars() {
        if input.chars().count() >= limit {
            break;
        }
        let accepted = if message_type == 2 {
            !character.is_control()
        } else {
            character.is_ascii_digit() || (character == '-' && input.is_empty())
        };
        if accepted {
            input.push(character);
        }
    }
}

fn npc_dialogue_number(input: &str, bounds: Option<(i32, i32, i32)>) -> i32 {
    let value = input
        .parse::<i64>()
        .unwrap_or_else(|_| i64::from(bounds.map_or(0, |bounds| bounds.0)))
        .clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
    match bounds {
        Some((_, minimum, maximum)) if minimum <= maximum => value.clamp(minimum, maximum),
        _ => value,
    }
}

const MR_THUNDER_ORE_PER_REFINED_ITEM: u32 = 10;
const MR_THUNDER_REFINED_ORE_RECIPES: [(i32, i32); 17] = [
    (4_011_000, 4_010_000), // Bronze
    (4_011_001, 4_010_001), // Steel
    (4_011_002, 4_010_002), // Mithril
    (4_011_003, 4_010_003), // Adamantium
    (4_011_004, 4_010_004), // Silver
    (4_011_005, 4_010_005), // Orihalcon
    (4_011_006, 4_010_006), // Gold
    (4_011_008, 4_010_007), // Lidium
    (4_021_000, 4_020_000), // Garnet
    (4_021_001, 4_020_001), // Amethyst
    (4_021_002, 4_020_002), // AquaMarine
    (4_021_003, 4_020_003), // Emerald
    (4_021_004, 4_020_004), // Opal
    (4_021_005, 4_020_005), // Sapphire
    (4_021_006, 4_020_006), // Topaz
    (4_021_007, 4_020_007), // Diamond
    (4_021_008, 4_020_008), // Black Crystal
];

fn npc_dialogue_item_macro_ids(text: &str) -> impl Iterator<Item = i32> + '_ {
    text.match_indices("#")
        .filter_map(move |(start, _)| {
            let tail = text.get(start + 1..)?;
            let mut chars = tail.chars();
            matches!(chars.next()?, 't' | 'z').then_some(chars.as_str())
        })
        .filter_map(|tail| {
            let end = tail.find('#')?;
            tail[..end].parse::<i32>().ok()
        })
}

fn mr_thunder_ore_item_id(
    dialogue: &openstory_protocol::NpcDialogue,
    string_archive: &NxArchive,
) -> Option<i32> {
    if dialogue.message_type != 3
        || !nx_string_value(
            string_archive,
            &format!("Npc.img/{}/name", dialogue.npc_id),
        )
        .is_some_and(|name| name.eq_ignore_ascii_case("Mr. Thunder"))
    {
        return None;
    }

    if let Some(ore_item_id) = npc_dialogue_item_macro_ids(&dialogue.text).find_map(|item_id| {
        MR_THUNDER_REFINED_ORE_RECIPES
            .iter()
            .find_map(|(plate_id, ore_id)| {
                (*plate_id == item_id || *ore_id == item_id).then_some(*ore_id)
            })
    }) {
        return Some(ore_item_id);
    }

    let text = dialogue.text.to_lowercase();
    MR_THUNDER_REFINED_ORE_RECIPES
        .iter()
        .find_map(|(refined_id, ore_id)| {
            let refined_name = nx_string_value(
                string_archive,
                &format!("Etc.img/Etc/{refined_id}/name"),
            )?;
            text.contains(&refined_name.to_lowercase()).then_some(*ore_id)
        })
}

fn restrict_mr_thunder_quantity_to_inventory(
    dialogue: &mut openstory_protocol::NpcDialogue,
    string_archive: &NxArchive,
    inventory: &openstory_protocol::InventorySnapshot,
) {
    let Some(ore_item_id) = mr_thunder_ore_item_id(dialogue, string_archive) else {
        return;
    };
    let Some((default, minimum, maximum)) = dialogue.number_bounds else {
        return;
    };
    let ore_count = inventory.item_count(ore_item_id);
    let inventory_maximum = (ore_count / MR_THUNDER_ORE_PER_REFINED_ITEM).min(i32::MAX as u32) as i32;
    let maximum = maximum.max(0).min(inventory_maximum);
    let minimum = minimum.max(0).min(maximum);
    let default = default.clamp(minimum, maximum);
    dialogue.number_bounds = Some((default, minimum, maximum));
}

fn npc_dialogue_cancel_response(message_type: i8) -> i8 {
    match message_type {
        0 | 1 | 5 | 6 => -1,
        _ => 0,
    }
}

fn npc_dialogue_text_view_height(message_type: i8) -> usize {
    match message_type {
        2 | 3 => 112,
        4 => NpcDialogueLayout::SELECTION_TEXT_VIEW_HEIGHT,
        _ => NpcDialogueLayout::BOTTOM_Y - NpcDialogueLayout::TEXT_Y as usize,
    }
}

fn npc_dialogue_selection_row_height(
    font: &fontdue::Font,
    label: &str,
    size: f32,
    inline_icons: &NpcInlineIcons,
) -> i32 {
    let line_count = wrap_dialogue_text(
        font,
        label,
        size,
        NpcDialogueLayout::TEXT_WIDTH - 26,
        inline_icons,
    )
    .lines()
    .count()
    .max(1);
    let line_height = size.ceil() as i32 + 4;
    (line_count as i32 * line_height + NpcDialogueLayout::SELECTION_TEXT_INSET * 2)
        .max(NpcDialogueLayout::SELECTION_HEIGHT as i32)
}

fn npc_dialogue_selection_text_view_height(
    text_content_height: usize,
    selections: &[(i32, String)],
    first_visible_selection: usize,
    font: &fontdue::Font,
    size: f32,
    inline_icons: &NpcInlineIcons,
) -> usize {
    if text_content_height == 0 {
        return 0;
    }
    let reserved_rows = selections
        .iter()
        .skip(first_visible_selection)
        .take(2)
        .map(|(_, label)| {
            npc_dialogue_selection_row_height(font, label, size, inline_icons)
        })
        .sum::<i32>();
    let reserved_gaps = selections
        .iter()
        .skip(first_visible_selection)
        .take(2)
        .count()
        .saturating_sub(1) as i32
        * NpcDialogueLayout::SELECTION_ROW_GAP;
    let available_for_text = (NpcDialogueLayout::SELECTION_BOTTOM_Y
        - NpcDialogueLayout::TEXT_Y
        - NpcDialogueLayout::SELECTION_TEXT_GAP
        - reserved_rows
        - reserved_gaps)
        .max(0) as usize;
    text_content_height
        .min(available_for_text)
        .min(NpcDialogueLayout::SELECTION_TEXT_VIEW_HEIGHT)
}

fn npc_dialogue_selection_visible_rows(
    text_view_height: usize,
    selections: &[(i32, String)],
    first_visible_selection: usize,
    font: &fontdue::Font,
    size: f32,
    inline_icons: &NpcInlineIcons,
) -> usize {
    let first_row_y = NpcDialogueLayout::selection_start_y(text_view_height);
    let mut available_height = NpcDialogueLayout::SELECTION_BOTTOM_Y - first_row_y;
    let mut visible_rows = 0;
    for (_, label) in selections.iter().skip(first_visible_selection) {
        let row_height = npc_dialogue_selection_row_height(font, label, size, inline_icons);
        if row_height > available_height {
            break;
        }
        visible_rows += 1;
        available_height -= row_height + NpcDialogueLayout::SELECTION_ROW_GAP;
    }
    visible_rows
}

#[cfg(test)]
mod npc_dialogue_reference_tests {
    use super::*;

    #[test]
    #[ignore = "requires existing local NX assets"]
    fn style_names_keep_server_order_and_fall_back_for_unknown_ids() {
        let directory = AssetDirectory::resolve_and_validate(None).unwrap();
        let strings = NxArchive::open(directory.root().join("String.nx")).unwrap();
        assert_eq!(npc_style_selections(&[30030, 20000, 49999, 0], &strings), vec![
            (0, "Black Buzz".to_owned()),
            (1, "Male 1 (Black)".to_owned()),
            (2, "Style 3".to_owned()),
            (3, "Style 4".to_owned()),
        ]);
    }

    #[test]
    #[ignore = "requires existing local NX assets"]
    fn character_name_macros_expand_without_consuming_other_text() {
        let directory = AssetDirectory::resolve_and_validate(None).unwrap();
        let strings = NxArchive::open(directory.root().join("String.nx")).unwrap();
        let formatted = format_npc_dialogue_text(
            "#h #, #h0#, #h#, #huh and #bblue#k.", "Mapler", &strings,
            &mut HashMap::new(), &strings, &strings, &strings, &strings, &mut HashMap::new(),
        ).0;
        assert_eq!(formatted, "Mapler, Mapler, Mapler, #huh and \u{f0000}blue\u{f0001}.");
    }

    #[test]
    #[ignore = "requires existing local NX assets"]
    fn icarus_dialogue_resolves_the_construction_site() {
        let directory = AssetDirectory::resolve_and_validate(None).unwrap();
        let quests = NxArchive::open(directory.root().join("Quest.nx")).unwrap();
        let strings = NxArchive::open(directory.root().join("String.nx")).unwrap();
        let text = nx_string_value(&quests, "Say.img/28272/0/yes/0").unwrap();
        let format = |text: &str| {
            format_npc_dialogue_text(
                text,
                "Tester",
                &strings,
                &mut HashMap::new(),
                &strings,
                &strings,
                &strings,
                &strings,
                &mut HashMap::new(),
            )
            .0
        };
        let dialogue = format(&text);
        assert!(
            dialogue.contains("\u{f0000}Kerning City Construction Site\u{f0001},"),
            "{dialogue}"
        );
        assert_eq!(
            format("Map 10301000, #m103000000#, #m10301001#"),
            "Kerning City Construction Site, Kerning City, Map 10301001"
        );
    }
}

#[cfg(test)]
mod npc_dialogue_viewport_tests {
    use super::*;

    #[test]
    fn dialogue_body_reflows_single_breaks_and_keeps_paragraphs() {
        assert_eq!(
            reflow_npc_dialogue_body("Hello\nthere.\n\nNext\nline."),
            "Hello there.\n\nNext line."
        );
        assert_eq!(reflow_npc_dialogue_body("Hello\n  world"), "Hello world");
        assert_eq!(reflow_npc_dialogue_body("Hello\n"), "Hello");
    }

    #[test]
    fn long_dialogue_and_scrolled_text_stay_above_the_footer() {
        let font = fontdue::Font::from_bytes(include_bytes!("../../assets/fonts/Roboto-Regular.ttf").as_slice(), fontdue::FontSettings::default()).unwrap();
        let text = "A long line of dialogue that must remain inside the text viewport. ".repeat(30);
        let icons = NpcInlineIcons::new();
        let view_height = npc_dialogue_text_view_height(0);
        let size = ui_foundation::UiTextRole::Body.style().size;
        let content_height = dialogue_text_content_height(&font, &text, size, NpcDialogueLayout::TEXT_WIDTH, &icons);
        assert!(content_height > view_height);
        for offset in [0, content_height - view_height] {
            let mut pixels = vec![0; NpcDialogueLayout::WIDTH * NpcDialogueLayout::HEIGHT * 4];
            draw_dialogue_text_with_icons_scrolled(&font, &mut pixels, NpcDialogueLayout::WIDTH, NpcDialogueLayout::HEIGHT, &text, NpcDialogueLayout::TEXT_X, NpcDialogueLayout::TEXT_Y, size, NpcDialogueLayout::TEXT_WIDTH, view_height, [0, 0, 0], &icons, offset);
            assert!(pixels.iter().any(|&pixel| pixel != 0));
            assert!(pixels[NpcDialogueLayout::BOTTOM_Y * NpcDialogueLayout::WIDTH * 4..].iter().all(|&pixel| pixel == 0));
        }
    }
}

fn reflow_npc_dialogue_body(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    let mut pending_breaks = 0;
    for line in text.split('\n') {
        let line = line.trim();
        if line.is_empty() {
            pending_breaks += 1;
            continue;
        }
        if !output.is_empty() {
            if pending_breaks > 0 {
                output.push_str("\n\n");
            } else {
                output.push(' ');
            }
        }
        output.push_str(line);
        pending_breaks = 0;
    }
    output
}

fn dialogue_text_content_height(
    font: &fontdue::Font,
    text: &str,
    size: f32,
    max_width: usize,
    inline_icons: &NpcInlineIcons,
) -> usize {
    let line_height = size.ceil() as usize + 4;
    let mut line_y = 0_usize;
    let mut pen_x = 0.0_f32;
    let mut previous = None;
    let mut bold = false;
    let mut has_content = false;
    let wrapped = wrap_dialogue_text(font, text, size, max_width, inline_icons);
    for character in wrapped.chars() {
        if character == '\u{f0004}' {
            bold = true;
            previous = None;
            continue;
        }
        if character == '\u{f0005}' {
            bold = false;
            previous = None;
            continue;
        }
        if (0xf0000..=0xf0007).contains(&(character as u32)) {
            continue;
        }
        let font = if bold {
            ui_foundation::bold_font().unwrap_or(font)
        } else {
            font
        };
        has_content = true;
        if character == '\n' {
            line_y = line_y.saturating_add(line_height);
            pen_x = 0.0;
            previous = None;
            continue;
        }
        if inline_icons.contains_key(&character) {
            let icon_size = (size.ceil() as usize + 4).clamp(16, 32);
            if pen_x + icon_size as f32 > max_width as f32 {
                line_y = line_y.saturating_add(line_height);
                pen_x = 0.0;
            }
            pen_x += icon_size as f32;
            previous = None;
            continue;
        }
        if let Some(previous) = previous {
            pen_x += font
                .horizontal_kern(previous, character, size)
                .unwrap_or(0.0);
        }
        let advance_width = font.metrics(character, size).advance_width;
        if pen_x + advance_width > max_width as f32 {
            line_y = line_y.saturating_add(line_height);
            pen_x = 0.0;
        }
        pen_x += advance_width;
        previous = Some(character);
    }
    if has_content {
        line_y.saturating_add(line_height)
    } else {
        0
    }
}

fn render_npc_dialogue(
    font: &fontdue::Font,
    ui_archive: &NxArchive,
    npc_archive: &NxArchive,
    string_archive: &NxArchive,
    npc_id: i32,
    speaker: i8,
    message_type: i8,
    navigation: Option<(bool, bool)>,
    number_bounds: Option<(i32, i32, i32)>,
    text: &str,
    text_scroll: usize,
    inline_icons: &NpcInlineIcons,
    selections: &[(i32, String)],
    selected_selection: usize,
    first_visible_selection: usize,
    hovered_selection: Option<usize>,
    input: &str,
) -> (Vec<u8>, SpriteRect, Vec<NpcDialogueButton>, usize, usize) {
    let (width, height) = (NpcDialogueLayout::WIDTH, NpcDialogueLayout::HEIGHT);
    let (panel_x, panel_y) = (NpcDialogueLayout::PANEL_X, NpcDialogueLayout::PANEL_Y);
    let mut pixels = vec![0_u8; width * height * 4];
    let mut portrait = None;
    let _ = composite_npc_dialogue_frame(&mut pixels, width, height, ui_archive);
    if speaker == 0 {
        let mut npc_path = format!("{:07}.img", npc_id.max(0));
        for _ in 0..8 {
            let link = npc_archive
                .root()
                .resolve(&format!("{npc_path}/info/link"))
                .ok()
                .flatten()
                .and_then(|node| match node.value().ok()? {
                    NodeValue::String(link) => Some(link),
                    _ => None,
                });
            let Some(link) = link else {
                break;
            };
            npc_path = format!("{link}.img");
        }
        let npc_path = format!("{npc_path}/stand/0");
        let name = string_archive
            .root()
            .resolve(&format!("Npc.img/{npc_id}/name"))
            .ok()
            .flatten()
            .and_then(|node| match node.value().ok()? {
                NodeValue::String(name) if !name.trim().is_empty() => Some(name),
                _ => None,
            })
            .unwrap_or_else(|| format!("NPC {npc_id}"));
        if let Some(npc) = npc_archive.root().resolve(&npc_path).ok().flatten() {
            portrait = Some(npc.clone());
            let _ = composite_nx_node_bitmap(
                &mut pixels,
                width,
                height,
                &npc,
                NpcDialogueLayout::NPC_CENTER_X,
                NpcDialogueLayout::NPC_BAR_Y,
            );
        }
        let _ = composite_nx_ui_bitmap(
            &mut pixels,
            width,
            height,
            ui_archive,
            "UIWindow.img/UtilDlgEx/bar",
            NpcDialogueLayout::NPC_BAR_X,
            NpcDialogueLayout::NPC_BAR_Y,
        );
        let name_style = ui_foundation::UiTextRole::Label.style();
        let name = ui_foundation::ellipsize(
            font, &name, name_style.size, (NpcDialogueLayout::NPC_BAR_WIDTH - 8) as f32,
        );
        let name_width = (dialogue_text_width(font, &name, name_style.size).ceil() as i32) + 1;
        ui_foundation::draw_text_role(
            font,
            &mut pixels,
            width,
            height,
            &name,
            NpcDialogueLayout::NPC_BAR_X + (NpcDialogueLayout::NPC_BAR_WIDTH - name_width) / 2,
            NpcDialogueLayout::NPC_BAR_Y + 2,
            ui_foundation::UiTextRole::Label,
            NpcDialogueLayout::NPC_BAR_WIDTH as usize,
            17,
            Some([255, 255, 255]),
        );
    }
    let text = reflow_npc_dialogue_body(text);
    let text = text.as_str();
    let body_style = ui_foundation::UiTextRole::Body.style();
    let text_content_height = if text.trim().is_empty() {
        0
    } else {
        dialogue_text_content_height(
            font,
            text,
            body_style.size,
            NpcDialogueLayout::TEXT_WIDTH,
            inline_icons,
        )
    };
    let text_view_height = if matches!(message_type, 4 | 7) {
        let height = npc_dialogue_selection_text_view_height(
            text_content_height,
            selections,
            first_visible_selection,
            font,
            body_style.size,
            inline_icons,
        );
        if message_type == 7 { height.min(60) } else { height }
    } else {
        npc_dialogue_text_view_height(message_type)
    };
    let text_max_scroll = text_content_height.saturating_sub(text_view_height);
    let text_scroll = text_scroll.min(text_max_scroll);
    draw_dialogue_text_with_icons_scrolled(
        font,
        &mut pixels,
        width,
        height,
        text,
        NpcDialogueLayout::TEXT_X,
        NpcDialogueLayout::TEXT_Y,
        body_style.size,
        NpcDialogueLayout::TEXT_WIDTH,
        text_view_height,
        [46, 46, 46],
        inline_icons,
        text_scroll,
    );
    if text_max_scroll > 0 {
        ui_foundation::draw_scrollbar(
            &mut pixels,
            width,
            height,
            ui_archive,
            NpcDialogueLayout::SCROLL_X as i32,
            NpcDialogueLayout::TEXT_Y,
            text_view_height,
            ui_foundation::scroll_fraction(text_scroll, text_content_height, text_view_height),
        );
    }

    let mut buttons = Vec::new();
    if matches!(message_type, 4 | 7) {
        let visible_rows = npc_dialogue_selection_visible_rows(
            text_view_height,
            selections,
            first_visible_selection,
            font,
            body_style.size,
            inline_icons,
        );
        let selection_start_y = NpcDialogueLayout::selection_start_y(text_view_height);
        if visible_rows > 0 && selections.len() > visible_rows {
            let selection_scroll_height = (NpcDialogueLayout::SELECTION_BOTTOM_Y
                - selection_start_y)
                .max(51) as usize;
            let selection_scroll_y =
                NpcDialogueLayout::SELECTION_BOTTOM_Y - selection_scroll_height as i32;
            ui_foundation::draw_scrollbar_for_items(
                &mut pixels,
                width,
                height,
                ui_archive,
                NpcDialogueLayout::SCROLL_X as i32,
                selection_scroll_y,
                selection_scroll_height,
                first_visible_selection,
                selections.len(),
                visible_rows,
            );
        }
        let mut row_offset = 0;
        for (index, (selection, label)) in selections
            .iter()
            .enumerate()
            .skip(first_visible_selection)
            .take(visible_rows)
        {
            let local_y = selection_start_y + row_offset;
            let row_height = npc_dialogue_selection_row_height(
                font,
                label,
                body_style.size,
                inline_icons,
            );
            let body_size = body_style.size;
            let label_width = dialogue_text_width(font, label, body_size)
                .ceil()
                .clamp(12.0, (NpcDialogueLayout::TEXT_WIDTH - 24) as f32);
            let label_x = NpcDialogueLayout::TEXT_X + 24;
            let rect = SpriteRect {
                x: panel_x + (label_x - 14) as f32,
                y: panel_y + local_y as f32,
                width: (label_width + 20.0).min(NpcDialogueLayout::TEXT_WIDTH as f32 - 8.0),
                height: row_height as f32,
                blend_mode: BlendMode::Alpha,
            };
            let hovered = hovered_selection == Some(index);
            let selected = index == selected_selection;
            let marker = if selected || hovered { "dot1" } else { "dot0" };
            let _ = composite_nx_ui_bitmap(
                &mut pixels,
                width,
                height,
                ui_archive,
                &format!("UIWindow.img/UtilDlgEx/{marker}"),
                NpcDialogueLayout::TEXT_X + 10,
                local_y + 7,
            );
            let link_color = if hovered {
                [132, 71, 168]
            } else {
                [108, 61, 145]
            };
            draw_dialogue_text_with_icons(
                font,
                &mut pixels,
                width,
                height,
                label,
                label_x,
                local_y + NpcDialogueLayout::SELECTION_TEXT_INSET,
                body_size,
                NpcDialogueLayout::TEXT_WIDTH - 26,
                row_height as usize,
                link_color,
                inline_icons,
            );
            let underline_width = label_width.ceil() as usize;
            let label_lines = wrap_dialogue_text(
                font,
                label,
                body_size,
                NpcDialogueLayout::TEXT_WIDTH - 26,
                inline_icons,
            )
            .lines()
            .count()
            .max(1);
            let line_height = body_size.ceil() as i32 + 4;
            let _ = composite_nx_ui_bitmap_scaled_to(
                &mut pixels,
                width,
                height,
                ui_archive,
                "UIWindow.img/UtilDlgEx/line",
                label_x.max(0) as usize,
                (local_y
                    + NpcDialogueLayout::SELECTION_TEXT_INSET
                    + label_lines as i32 * line_height
                    - 1)
                    .max(0) as usize,
                underline_width,
                if hovered { 2 } else { 1 },
            );
            buttons.push(NpcDialogueButton {
                rect,
                action: NpcDialogueAction::Select(*selection),
            });
            row_offset += row_height + NpcDialogueLayout::SELECTION_ROW_GAP;
        }
        push_nx_dialogue_button(
            &mut pixels,
            &mut buttons,
            ui_archive,
            width,
            height,
            "UIWindow.img/UtilDlgEx/BtClose/normal/0",
            NpcDialogueLayout::CLOSE_X,
            NpcDialogueLayout::BUTTON_Y,
            NpcDialogueAction::More(0),
        );
    } else {
        if message_type == 2 {
            let mut visible = input;
            while dialogue_text_width(font, visible, 16.0) > 287.0 {
                let Some((index, _)) = visible.char_indices().nth(1) else {
                    break;
                };
                visible = &visible[index..];
            }
            let visible_with_caret = format!("{visible}|");
            draw_dialogue_text(
                font,
                &mut pixels,
                width,
                height,
                &visible_with_caret,
                NpcDialogueLayout::INPUT_X,
                NpcDialogueLayout::INPUT_Y,
                16.0,
                NpcDialogueLayout::TEXT_WIDTH - 16,
                NpcDialogueLayout::INPUT_HEIGHT,
                [46, 46, 46],
            );
        }
        push_nx_dialogue_button(
            &mut pixels,
            &mut buttons,
            ui_archive,
            width,
            height,
            "UIWindow.img/UtilDlgEx/BtClose/normal/0",
            NpcDialogueLayout::CLOSE_X,
            NpcDialogueLayout::BUTTON_Y,
            NpcDialogueAction::More(npc_dialogue_cancel_response(message_type)),
        );
        match message_type {
            1 => {
                push_nx_yes_no_buttons(&mut pixels, &mut buttons, ui_archive, width, height);
            }
            2 => push_nx_dialogue_button(
                &mut pixels,
                &mut buttons,
                ui_archive,
                width,
                height,
                "UIWindow.img/UtilDlgEx/BtOK/normal/0",
                NpcDialogueLayout::OK_X,
                NpcDialogueLayout::BUTTON_Y,
                NpcDialogueAction::SubmitText,
            ),
            3 => {
                let mut visible = input;
                while dialogue_text_width(font, visible, 16.0) > 74.0 {
                    let Some((index, _)) = visible.char_indices().nth(1) else {
                        break;
                    };
                    visible = &visible[index..];
                }
                let maximum = number_bounds.map(|(_, _, maximum)| maximum.max(0));
                draw_dialogue_text(
                    font,
                    &mut pixels,
                    width,
                    height,
                    &format!("{visible}|"),
                    NpcDialogueLayout::NUMBER_VALUE_X,
                    NpcDialogueLayout::INPUT_Y,
                    16.0,
                    76,
                    NpcDialogueLayout::INPUT_HEIGHT,
                    [46, 46, 46],
                );
                draw_dialogue_text(
                    font,
                    &mut pixels,
                    width,
                    height,
                    &maximum.map_or_else(|| "Max".to_owned(), |maximum| format!("Max {maximum}")),
                    NpcDialogueLayout::NUMBER_MAX_X,
                    NpcDialogueLayout::INPUT_Y + 2,
                    13.0,
                    NpcDialogueLayout::TEXT_WIDTH.saturating_sub(
                        (NpcDialogueLayout::NUMBER_MAX_X - NpcDialogueLayout::TEXT_X) as usize,
                    ),
                    NpcDialogueLayout::INPUT_HEIGHT,
                    [92, 92, 92],
                );
                for (x, path, delta) in [
                    (
                        NpcDialogueLayout::NUMBER_MINUS_X,
                        "Basic.img/BtMin/normal/0",
                        -1,
                    ),
                    (
                        NpcDialogueLayout::NUMBER_PLUS_X,
                        "Basic.img/BtMax/normal/0",
                        1,
                    ),
                ] {
                    push_nx_dialogue_button(
                        &mut pixels,
                        &mut buttons,
                        ui_archive,
                        width,
                        height,
                        path,
                        x,
                        NpcDialogueLayout::INPUT_Y + 6,
                        NpcDialogueAction::AdjustNumber(delta),
                    );
                }
                push_nx_dialogue_button(
                    &mut pixels,
                    &mut buttons,
                    ui_archive,
                    width,
                    height,
                    "UIWindow.img/UtilDlgEx/BtOK/normal/0",
                    NpcDialogueLayout::OK_X,
                    NpcDialogueLayout::BUTTON_Y,
                    NpcDialogueAction::SubmitNumber,
                );
            }
            5 => push_nx_dialogue_button(
                &mut pixels,
                &mut buttons,
                ui_archive,
                width,
                height,
                "UIWindow.img/UtilDlgEx/BtNext/normal/0",
                NpcDialogueLayout::NEXT_X,
                NpcDialogueLayout::BUTTON_Y,
                NpcDialogueAction::More(1),
            ),
            6 => {
                push_nx_dialogue_button(
                    &mut pixels,
                    &mut buttons,
                    ui_archive,
                    width,
                    height,
                    "UIWindow.img/UtilDlgEx/BtPrev/normal/0",
                    NpcDialogueLayout::PREV_X,
                    NpcDialogueLayout::BUTTON_Y,
                    NpcDialogueAction::More(0),
                );
                push_nx_dialogue_button(
                    &mut pixels,
                    &mut buttons,
                    ui_archive,
                    width,
                    height,
                    "UIWindow.img/UtilDlgEx/BtNext/normal/0",
                    NpcDialogueLayout::NEXT_X,
                    NpcDialogueLayout::BUTTON_Y,
                    NpcDialogueAction::More(1),
                );
            }
            12 => {
                for (path, x, response) in [
                    (
                        "UIWindow.img/UtilDlgEx/BtQYes/normal/0",
                        NpcDialogueLayout::YES_X,
                        1,
                    ),
                    (
                        "UIWindow.img/UtilDlgEx/BtQNo/normal/0",
                        NpcDialogueLayout::NO_X,
                        0,
                    ),
                ] {
                    push_nx_dialogue_button(
                        &mut pixels,
                        &mut buttons,
                        ui_archive,
                        width,
                        height,
                        path,
                        x,
                        NpcDialogueLayout::BUTTON_Y,
                        NpcDialogueAction::More(response),
                    );
                }
            }
            0 if navigation.is_some_and(|(previous, next)| previous || next) => {
                let (previous, next) = navigation.unwrap_or_default();
                for (visible, path, x, response) in [
                    (
                        previous,
                        "UIWindow.img/UtilDlgEx/BtPrev/normal/0",
                        NpcDialogueLayout::PREV_X,
                        0,
                    ),
                    (
                        next,
                        "UIWindow.img/UtilDlgEx/BtNext/normal/0",
                        NpcDialogueLayout::NEXT_X,
                        1,
                    ),
                ] {
                    if visible {
                        push_nx_dialogue_button(
                            &mut pixels,
                            &mut buttons,
                            ui_archive,
                            width,
                            height,
                            path,
                            x,
                            NpcDialogueLayout::BUTTON_Y,
                            NpcDialogueAction::More(response),
                        );
                    }
                }
            }
            _ => push_nx_dialogue_button(
                &mut pixels,
                &mut buttons,
                ui_archive,
                width,
                height,
                "UIWindow.img/UtilDlgEx/BtOK/normal/0",
                NpcDialogueLayout::OK_X,
                NpcDialogueLayout::BUTTON_Y,
                NpcDialogueAction::More(1),
            ),
        }
    }
    let left = NpcDialogueLayout::PORTRAIT_LEFT_PADDING;
    let top = NpcDialogueLayout::PORTRAIT_TOP_PADDING;
    let expanded_width = width + left;
    let expanded_height = height + top;
    let mut expanded = vec![0; expanded_width * expanded_height * 4];
    if let Some(npc) = portrait {
        let _ = composite_nx_node_bitmap(&mut expanded, expanded_width, expanded_height, &npc,
            NpcDialogueLayout::NPC_CENTER_X + left as i32,
            NpcDialogueLayout::NPC_BAR_Y + top as i32);
    }
    for row in 0..height {
        let destination = ((row + top) * expanded_width + left) * 4;
        expanded[destination..destination + width * 4]
            .copy_from_slice(&pixels[row * width * 4..(row + 1) * width * 4]);
    }
    (
        expanded,
        SpriteRect {
            x: panel_x - left as f32,
            y: panel_y - top as f32,
            width: expanded_width as f32,
            height: expanded_height as f32,
            blend_mode: BlendMode::Alpha,
        },
        buttons,
        text_max_scroll,
        text_view_height,
    )
}

fn npc_style_selections(styles: &[i32], strings: &NxArchive) -> Vec<(i32, String)> {
    styles
        .iter()
        .enumerate()
        .map(|(index, &style)| {
            let category = match style {
                20_000..=29_999 => Some("Face"),
                30_000..=49_999 => Some("Hair"),
                _ => None,
            };
            let name = category
                .and_then(|category| {
                    nx_string_value(strings, &format!("Eqp.img/Eqp/{category}/{style}/name"))
                })
                .filter(|name| !name.trim().is_empty())
                .unwrap_or_else(|| format!("Style {}", index + 1));
            (index as i32, name)
        })
        .collect()
}

fn render_npc_style_preview(
    pixels: &mut [u8],
    buttons: &mut Vec<NpcDialogueButton>,
    ui_archive: &NxArchive,
    character_archive: &NxArchive,
    look: Option<&openstory_protocol::CharacterLook>,
    style: Option<i32>,
) {
    let width = NpcDialogueLayout::WIDTH + NpcDialogueLayout::PORTRAIT_LEFT_PADDING;
    let height = NpcDialogueLayout::HEIGHT + NpcDialogueLayout::PORTRAIT_TOP_PADDING;
    let left = NpcDialogueLayout::PORTRAIT_LEFT_PADDING;
    let top = NpcDialogueLayout::PORTRAIT_TOP_PADDING;
    let mut portrait = vec![0; 80 * 90 * 4];
    fill_dialogue_rect(&mut portrait, 80, 90, 0, 0, 80, 90, [245, 245, 245, 255]);
    if let (Some(look), Some(style)) = (look, style) {
        let mut look = look.clone();
        match style {
            0..=9 => look.skin = style as u8,
            20_000..=29_999 => look.face_id = style,
            30_000..=49_999 => look.hair_id = style,
            _ => {}
        }
        // Headwear would hide the very appearance the player is choosing.
        look.equips.retain(|(slot, _)| slot.unsigned_abs() != 1);
        look.masked_equips
            .retain(|(slot, _)| slot.unsigned_abs() != 1);
        let mut sprites = Vec::new();
        if append_character_preview(
            &mut sprites,
            character_archive,
            &look,
            40.0,
            78.0,
            1.0,
            false,
            &mut MapArtCache::default(),
        )
        .is_ok()
        {
            for sprite in sprites {
                composite_bgra_pixels(
                    &mut portrait,
                    80,
                    90,
                    &sprite.pixels,
                    sprite.texture_width as usize,
                    sprite.texture_height as usize,
                    sprite.rect.x.round() as i32,
                    sprite.rect.y.round() as i32,
                );
            }
        }
    }
    composite_bgra_pixels(
        pixels,
        width,
        height,
        &portrait,
        80,
        90,
        (left + 400) as i32,
        (top + 112) as i32,
    );
    let mut overlay = vec![0; NpcDialogueLayout::WIDTH * NpcDialogueLayout::HEIGHT * 4];
    push_nx_dialogue_button(
        &mut overlay,
        buttons,
        ui_archive,
        NpcDialogueLayout::WIDTH,
        NpcDialogueLayout::HEIGHT,
        "UIWindow.img/UtilDlgEx/BtOK/normal/0",
        NpcDialogueLayout::OK_X,
        NpcDialogueLayout::BUTTON_Y,
        NpcDialogueAction::SubmitStyle,
    );
    composite_bgra_pixels(
        pixels,
        width,
        height,
        &overlay,
        NpcDialogueLayout::WIDTH,
        NpcDialogueLayout::HEIGHT,
        left as i32,
        top as i32,
    );
}

fn push_nx_yes_no_buttons(
    pixels: &mut [u8],
    buttons: &mut Vec<NpcDialogueButton>,
    archive: &NxArchive,
    width: usize,
    height: usize,
) {
    push_nx_dialogue_button(
        pixels,
        buttons,
        archive,
        width,
        height,
        "UIWindow.img/UtilDlgEx/BtYes/normal/0",
        NpcDialogueLayout::YES_X,
        NpcDialogueLayout::BUTTON_Y,
        NpcDialogueAction::More(1),
    );
    push_nx_dialogue_button(
        pixels,
        buttons,
        archive,
        width,
        height,
        "UIWindow.img/UtilDlgEx/BtNo/normal/0",
        NpcDialogueLayout::NO_X,
        NpcDialogueLayout::BUTTON_Y,
        NpcDialogueAction::More(0),
    );
}

fn push_nx_dialogue_button(
    pixels: &mut [u8],
    buttons: &mut Vec<NpcDialogueButton>,
    archive: &NxArchive,
    width: usize,
    height: usize,
    path: &str,
    x: i32,
    y: i32,
    action: NpcDialogueAction,
) {
    let bounds = NxDialog::new(pixels, width, height, archive)
        .anchored_button(path, x, y)
        .unwrap_or(ui_foundation::UiRect::new(x as f32, y as f32, 46.0, 18.0));
    let rect = SpriteRect {
        x: NpcDialogueLayout::PANEL_X + bounds.x,
        y: NpcDialogueLayout::PANEL_Y + bounds.y,
        width: bounds.width,
        height: bounds.height,
        blend_mode: BlendMode::Alpha,
    };
    buttons.push(NpcDialogueButton { rect, action });
}

fn composite_npc_dialogue_frame(
    pixels: &mut [u8],
    width: usize,
    height: usize,
    ui_archive: &NxArchive,
) -> bool {
    NxDialog::new(pixels, width, height, ui_archive)
        .vertical_frame(
            [
                "UIWindow.img/UtilDlgEx/t",
                "UIWindow.img/UtilDlgEx/c",
                "UIWindow.img/UtilDlgEx/s",
            ],
            NpcDialogueLayout::BOTTOM_Y as i32,
        )
        .is_ok()
}

pub(super) fn render_npc_dialogue_preview(
    font: &fontdue::Font,
    ui_archive: &NxArchive,
    npc_archive: &NxArchive,
    string_archive: &NxArchive,
) -> (Vec<u8>, (f32, f32, f32, f32)) {
    let (pixels, panel, _, _, _) = render_npc_dialogue(
        font,
        ui_archive,
        npc_archive,
        string_archive,
        ui_preview::fixture_named_id(string_archive, "Npc.img", "Robin", 2007),
        0,
        0,
        None,
        None,
        "\u{f0004}Ascension Powers\u{f0005}\n\n\u{f0000}Upon reaching level 200, you have unlocked new command:\n\u{f0002}@ascension <option>\u{f0001}\n\n\u{f0004}Available Options:\u{f0005}\n0 - View your active ascensions\n1 - Hoarder Ascension: Gain 5x EXP and drop rates for all characters\n2 - Resilient Ascension: Characters become immune to debuffs\n\n\u{f0004}Please Note:\u{f0005} \u{f0002}Ascending will send your current character to level 1.",
        0,
        &NpcInlineIcons::new(),
        &[],
        0,
        0,
        None,
        "",
    );
    (pixels, (panel.x, panel.y, panel.width, panel.height))
}

fn dialogue_text_width(font: &fontdue::Font, text: &str, size: f32) -> f32 {
    ui_foundation::measure_text(font, text, size)
}

fn rasterize_maple_tv_text(
    font: &fontdue::Font,
    broadcast: &openstory_protocol::MapleTvBroadcast,
) -> Vec<u8> {
    const WIDTH: usize = 240;
    const HEIGHT: usize = 90;
    const FONT_SIZE: f32 = 11.0;
    const LINE_HEIGHT: i32 = 16;
    let start_x = if broadcast.partner_look.is_some() {
        106
    } else {
        66
    };
    let mut pixels = vec![0; WIDTH * HEIGHT * 4];
    let right = WIDTH as f32 - 5.0;
    let mut y = 8_i32;

    for line in broadcast.lines.iter().take(5) {
        let mut x = start_x as f32;
        let mut previous = None;
        for character in line.chars() {
            if y + LINE_HEIGHT > HEIGHT as i32 {
                break;
            }
            if character == '\r' {
                continue;
            }
            if character == '\n' {
                x = start_x as f32;
                y += LINE_HEIGHT;
                previous = None;
                continue;
            }
            let kern = previous.map_or(0.0, |previous| {
                font.horizontal_kern(previous, character, FONT_SIZE)
                    .unwrap_or(0.0)
            });
            let (metrics, coverage) = rasterize_ui_glyph(font, character, FONT_SIZE);
            let mut glyph_kern = kern;
            if x + glyph_kern + metrics.advance_width > right {
                x = start_x as f32;
                y += LINE_HEIGHT;
                glyph_kern = 0.0;
            }
            if y + LINE_HEIGHT > HEIGHT as i32 {
                break;
            }
            x += glyph_kern;
            let left = x.round() as i32 + metrics.xmin;
            let baseline = y + FONT_SIZE.ceil() as i32 + 1;
            let top = baseline - metrics.ymin - metrics.height as i32;
            for row in 0..metrics.height {
                for column in 0..metrics.width {
                    let px = left + column as i32;
                    let py = top + row as i32;
                    if px < start_x || px >= WIDTH as i32 || py < 0 || py >= HEIGHT as i32 {
                        continue;
                    }
                    let alpha = coverage[row * metrics.width + column];
                    if alpha == 0 {
                        continue;
                    }
                    let index = (py as usize * WIDTH + px as usize) * 4;
                    pixels[index..index + 4].copy_from_slice(&[255, 255, 255, alpha]);
                }
            }
            x += metrics.advance_width;
            previous = Some(character);
        }
        y += LINE_HEIGHT;
    }
    pixels
}

const DIALOGUE_HIGHLIGHT_COLOR: [u8; 3] = [255, 206, 128];

fn draw_dialogue_text(
    font: &fontdue::Font,
    pixels: &mut [u8],
    width: usize,
    height: usize,
    text: &str,
    x: i32,
    y: i32,
    size: f32,
    max_width: usize,
    max_height: usize,
    color: [u8; 3],
) {
    let x = ui_foundation::snap(x as f32) as i32;
    let y = ui_foundation::snap(y as f32) as i32;
    draw_dialogue_text_with_icons(
        font,
        pixels,
        width,
        height,
        text,
        x,
        y,
        size,
        max_width,
        max_height,
        color,
        &EMPTY_NPC_INLINE_ICONS,
    );
}

fn draw_dialogue_text_with_icons(
    font: &fontdue::Font,
    pixels: &mut [u8],
    width: usize,
    height: usize,
    text: &str,
    x: i32,
    y: i32,
    size: f32,
    max_width: usize,
    max_height: usize,
    color: [u8; 3],
    inline_icons: &NpcInlineIcons,
) {
    draw_dialogue_text_with_icons_scrolled(
        font,
        pixels,
        width,
        height,
        text,
        x,
        y,
        size,
        max_width,
        max_height,
        color,
        inline_icons,
        0,
    );
}

fn draw_dialogue_text_with_icons_scrolled(
    font: &fontdue::Font,
    pixels: &mut [u8],
    width: usize,
    height: usize,
    text: &str,
    x: i32,
    y: i32,
    size: f32,
    max_width: usize,
    max_height: usize,
    color: [u8; 3],
    inline_icons: &NpcInlineIcons,
    vertical_offset: usize,
) {
    draw_dialogue_text_with_icons_scrolled_in_viewport(
        font,
        pixels,
        width,
        height,
        text,
        x,
        y,
        y,
        size,
        max_width,
        max_height,
        color,
        inline_icons,
        vertical_offset,
    );
}

fn draw_dialogue_text_with_icons_scrolled_in_viewport(
    font: &fontdue::Font,
    pixels: &mut [u8],
    width: usize,
    height: usize,
    text: &str,
    x: i32,
    y: i32,
    viewport_y: i32,
    size: f32,
    max_width: usize,
    max_height: usize,
    color: [u8; 3],
    inline_icons: &NpcInlineIcons,
    vertical_offset: usize,
) {
    let line_height = size.ceil() as i32 + 4;
    let mut pen_x = x as f32;
    let mut line_y = y;
    let mut previous = None;
    let mut text_color = color;
    let mut bold = false;
    let wrapped_text = wrap_dialogue_text(font, text, size, max_width, inline_icons);
    for character in wrapped_text.chars() {
        match character {
            '\u{f0000}' => {
                text_color = [108, 61, 145];
                previous = None;
                continue;
            }
            '\u{f0001}' => {
                text_color = color;
                previous = None;
                continue;
            }
            '\u{f0002}' => {
                text_color = [225, 45, 36];
                previous = None;
                continue;
            }
            '\u{f0003}' => {
                text_color = [80, 80, 80];
                previous = None;
                continue;
            }
            '\u{f0004}' => {
                bold = true;
                previous = None;
                continue;
            }
            '\u{f0005}' => {
                bold = false;
                previous = None;
                continue;
            }
            '\u{f0006}' => {
                text_color = [35, 130, 45];
                previous = None;
                continue;
            }
            '\u{f0007}' => {
                text_color = DIALOGUE_HIGHLIGHT_COLOR;
                previous = None;
                continue;
            }
            _ => {}
        }
        let font = if bold {
            ui_foundation::bold_font().unwrap_or(font)
        } else {
            font
        };
        if character == '\n' {
            pen_x = x as f32;
            line_y += line_height;
            previous = None;
            continue;
        }
        if let Some((icon_width, icon_height, icon_pixels)) = inline_icons.get(&character) {
            let icon_size = (size.ceil() as usize + 4).clamp(16, 32);
            if pen_x + icon_size as f32 > x as f32 + max_width as f32 {
                pen_x = x as f32;
                line_y += line_height;
            }
            let icon_y = line_y - vertical_offset as i32;
            if icon_y >= viewport_y && icon_y + icon_size as i32 <= viewport_y + max_height as i32 {
                composite_inventory_icon(
                    pixels,
                    width,
                    height,
                    icon_pixels,
                    *icon_width as usize,
                    *icon_height as usize,
                    pen_x.round().max(0.0) as usize,
                    icon_y.max(0) as usize,
                    icon_size,
                );
            }
            pen_x += icon_size as f32;
            previous = None;
            continue;
        }
        if let Some(previous) = previous {
            pen_x += font
                .horizontal_kern(previous, character, size)
                .unwrap_or(0.0);
        }
        let (metrics, coverage) = rasterize_ui_glyph(font, character, size);
        if pen_x + metrics.advance_width > x as f32 + max_width as f32 {
            pen_x = x as f32;
            line_y += line_height;
        }
        let display_line_y = line_y - vertical_offset as i32;
        let left = pen_x.round() as i32 + metrics.xmin;
        let baseline = display_line_y + size.ceil() as i32 + 1;
        let top = baseline - metrics.ymin - metrics.height as i32;
        for row in 0..metrics.height {
            for column in 0..metrics.width {
                let px = left + column as i32;
                let py = top + row as i32;
                if px < x.max(0)
                    || px >= x.saturating_add(max_width.min(i32::MAX as usize) as i32)
                    || py < viewport_y.max(0)
                    || px >= width as i32
                    || py >= (viewport_y + max_height as i32).min(height as i32)
                {
                    continue;
                }
                let alpha = u32::from(coverage[row * metrics.width + column]);
                if alpha == 0 {
                    continue;
                }
                // Small unhinted glyphs have many partially covered pixels. Give
                // those pixels more contrast before the panel is scaled, while
                // retaining antialiasing and fully covered glyph interiors.
                let source_alpha = alpha + alpha * (255 - alpha) / 510;
                let index = (py as usize * width + px as usize) * 4;
                let destination_alpha = u32::from(pixels[index + 3]);
                let inverse = 255 - source_alpha;
                let output_alpha = source_alpha + destination_alpha * inverse / 255;
                if output_alpha == 0 {
                    continue;
                }
                for (channel, foreground) in [text_color[2], text_color[1], text_color[0]]
                    .into_iter()
                    .enumerate()
                {
                    let destination = u32::from(pixels[index + channel]);
                    let premultiplied = u32::from(foreground) * source_alpha
                        + destination * destination_alpha * inverse / 255;
                    pixels[index + channel] = (premultiplied / output_alpha) as u8;
                }
                pixels[index + 3] = output_alpha as u8;
            }
        }
        pen_x += metrics.advance_width;
        previous = Some(character);
    }
}

fn wrap_dialogue_text(
    font: &fontdue::Font,
    text: &str,
    size: f32,
    max_width: usize,
    inline_icons: &NpcInlineIcons,
) -> String {
    let mut output = String::new();
    for (paragraph_index, paragraph) in text.split('\n').enumerate() {
        if paragraph_index > 0 {
            output.push('\n');
        }
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let candidate = if line.is_empty() {
                word.to_owned()
            } else {
                format!("{line} {word}")
            };
            let mut width = 0.0_f32;
            let mut previous = None;
            for character in candidate.chars() {
                if (0xf0000..=0xf0007).contains(&(character as u32)) {
                    continue;
                }
                if inline_icons.contains_key(&character) {
                    width += (size.ceil() as usize + 4).clamp(16, 32) as f32;
                    previous = None;
                } else {
                    if let Some(previous) = previous {
                        width += font
                            .horizontal_kern(previous, character, size)
                            .unwrap_or(0.0);
                    }
                    width += font.metrics(character, size).advance_width;
                    previous = Some(character);
                }
            }
            if !line.is_empty() && width > max_width as f32 {
                if !output.is_empty() && !output.ends_with('\n') {
                    output.push('\n');
                }
                output.push_str(&line);
                line.clear();
                line.push_str(word);
            } else {
                line = candidate;
            }
        }
        if !line.is_empty() {
            if !output.is_empty() && !output.ends_with('\n') {
                output.push('\n');
            }
            output.push_str(&line);
        }
    }
    output
}

fn fill_dialogue_rect(
    pixels: &mut [u8],
    canvas_width: usize,
    canvas_height: usize,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    color: [u8; 4],
) {
    let right = x.saturating_add(width).min(canvas_width);
    let bottom = y.saturating_add(height).min(canvas_height);
    for row in y.min(canvas_height)..bottom {
        for column in x.min(canvas_width)..right {
            let index = (row * canvas_width + column) * 4;
            pixels[index..index + 4].copy_from_slice(&color);
        }
    }
}

fn composite_nx_ui_bitmap(
    pixels: &mut [u8],
    canvas_width: usize,
    canvas_height: usize,
    archive: &NxArchive,
    path: &str,
    anchor_x: i32,
    anchor_y: i32,
) -> Result<(), String> {
    let node = resolve_ui_path(&archive.root(), path)?
        .ok_or_else(|| format!("missing v83 UI asset {path:?}"))?;
    composite_nx_node_bitmap(
        pixels,
        canvas_width,
        canvas_height,
        &node,
        anchor_x,
        anchor_y,
    )
}

fn composite_nx_node_bitmap(
    pixels: &mut [u8],
    canvas_width: usize,
    canvas_height: usize,
    node: &openstory_assets::NxNode,
    anchor_x: i32,
    anchor_y: i32,
) -> Result<(), String> {
    let bitmap = node
        .bitmap()
        .map_err(|error| error.to_string())?
        .ok_or_else(|| "NX sprite node is not a bitmap".to_owned())?;
    let source = bitmap
        .decode_bgra_shared()
        .map_err(|error| error.to_string())?;
    let origin = node
        .child("origin")
        .map_err(|error| error.to_string())?
        .map(|origin| origin.value())
        .transpose()
        .map_err(|error| error.to_string())?;
    let (origin_x, origin_y) = match origin {
        Some(NodeValue::Vector { x, y }) => (x, y),
        Some(_) => return Err("NX sprite has a malformed origin".to_owned()),
        None => (0, 0),
    };
    let left = anchor_x - origin_x;
    let top = anchor_y - origin_y;
    let source_width = usize::from(bitmap.width());
    let source_height = usize::from(bitmap.height());
    for source_y in 0..source_height {
        let destination_y = top + source_y as i32;
        if !(0..canvas_height as i32).contains(&destination_y) {
            continue;
        }
        for source_x in 0..source_width {
            let destination_x = left + source_x as i32;
            if !(0..canvas_width as i32).contains(&destination_x) {
                continue;
            }
            let source_index = (source_y * source_width + source_x) * 4;
            let destination_index =
                (destination_y as usize * canvas_width + destination_x as usize) * 4;
            let source_alpha = u32::from(source[source_index + 3]);
            if source_alpha == 0 {
                continue;
            }
            let destination_alpha = u32::from(pixels[destination_index + 3]);
            let inverse = 255 - source_alpha;
            let output_alpha = source_alpha + destination_alpha * inverse / 255;
            for channel in 0..3 {
                let foreground = u32::from(source[source_index + channel]);
                let background = u32::from(pixels[destination_index + channel]);
                let premultiplied =
                    foreground * source_alpha + background * destination_alpha * inverse / 255;
                pixels[destination_index + channel] = (premultiplied / output_alpha.max(1)) as u8;
            }
            pixels[destination_index + 3] = output_alpha as u8;
        }
    }
    Ok(())
}
