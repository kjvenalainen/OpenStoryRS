fn render_chat_panel(
    ui_archive: &NxArchive,
    font: &fontdue::Font,
    lines: &VecDeque<ChatLine>,
    input: &str,
    caret: usize,
    open: bool,
    scroll: usize,
    input_focused: bool,
    target: ChatTarget,
    composer_label: Option<&str>,
) -> Vec<u8> {
    let width = CHAT_WIDTH as usize;
    let height = CHAT_HEIGHT as usize;
    let mut pixels = vec![0; width * height * 4];
    let history_height = CHAT_HISTORY_HEIGHT;
    let visible_rows = if open { CHAT_ROWS } else { 1 };
    let max_scroll = lines.len().saturating_sub(visible_rows);
    let first = if open {
        max_scroll.saturating_sub(scroll)
    } else {
        max_scroll
    };
    let panel_top = if open { 0 } else { history_height - 16 };
    let panel_opacity = if open { 220 } else { 165 };
    fill_dialogue_rect(
        &mut pixels,
        width,
        height,
        0,
        panel_top,
        width,
        history_height - panel_top,
        [0, 0, 0, panel_opacity],
    );
    if open {
        let fraction = if max_scroll == 0 {
            1.0
        } else {
            first as f32 / max_scroll as f32
        };
        ui_foundation::draw_scrollbar(
            &mut pixels,
            width,
            height,
            ui_archive,
            width as i32 - 16,
            0,
            history_height,
            fraction,
        );
    }
    let first_y = history_height - 2 - visible_rows.min(lines.len()) * 13;
    for (row, line) in lines.iter().skip(first).take(visible_rows).enumerate() {
        let text = ui_foundation::ellipsize(font, &line.text, 11.0, (width - 22) as f32);
        draw_dialogue_text(
            font,
            &mut pixels,
            width,
            height,
            &text,
            3,
            (first_y + row * 13) as i32,
            11.0,
            width - 14,
            13,
            line.color,
        );
    }
    let _ = composite_nx_ui_bitmap(
        &mut pixels,
        width,
        height,
        ui_archive,
        "StatusBar.img/base/iconBlue",
        CHAT_TOGGLE_X as i32,
        CHAT_TOGGLE_Y as i32,
    );
    fill_dialogue_rect(
        &mut pixels,
        width,
        height,
        CHAT_TOGGLE_X + 3,
        CHAT_TOGGLE_Y + 5,
        6,
        2,
        [255; 4],
    );
    if !open {
        fill_dialogue_rect(
            &mut pixels,
            width,
            height,
            CHAT_TOGGLE_X + 5,
            CHAT_TOGGLE_Y + 3,
            2,
            6,
            [255; 4],
        );
    }
    let _ = composite_nx_ui_bitmap(
        &mut pixels,
        width,
        height,
        ui_archive,
        "StatusBar.img/base/chatTarget",
        0,
        history_height as i32 + 6,
    );
    let prompt = composer_label.unwrap_or_else(|| target.label());
    draw_dialogue_text(
        font,
        &mut pixels,
        width,
        height,
        prompt,
        5,
        history_height as i32 + 8,
        10.0,
        70,
        14,
        [255, 255, 255],
    );
    let caret = text_input::clamp_cursor(input, caret);
    let start = text_input::visible_start(font, input, caret, 11.0, (CHAT_WIDTH - 110) as f32);
    let text = if input_focused {
        &input[start..]
    } else {
        "Press Enter to chat"
    };
    draw_dialogue_text(
        font,
        &mut pixels,
        width,
        height,
        text,
        88,
        history_height as i32 + 8,
        11.0,
        width - 110,
        15,
        [35, 35, 35],
    );
    if input_focused {
        let caret_x = 88 + dialogue_text_width(font, &input[start..caret], 11.0).ceil() as usize;
        if caret_x < width - 20 {
            fill_dialogue_rect(
                &mut pixels,
                width,
                height,
                caret_x,
                history_height + 9,
                1,
                12,
                [35, 35, 35, 255],
            );
        }
    }
    pixels
}

fn readable_chat_panel_color(color: [u8; 3]) -> [u8; 3] {
    let luminance =
        (u16::from(color[0]) * 54 + u16::from(color[1]) * 183 + u16::from(color[2]) * 19) / 256;
    if luminance > 145 {
        color.map(|channel| ((u16::from(channel) * 2) / 5) as u8)
    } else {
        color
    }
}

fn render_whisper_panel(
    ui_archive: &NxArchive,
    font: &fontdue::Font,
    conversation: &WhisperConversation,
    _input_focused: bool,
    _target_focused: bool,
) -> Vec<u8> {
    let width = WHISPER_PANEL_WIDTH as usize;
    let height = WHISPER_PANEL_HEIGHT as usize;
    let mut pixels = vec![0; width * height * 4];
    let mut dialog = NxDialog::new(&mut pixels, width, height, ui_archive);
    let _ = dialog.authored_window(&[("UIWindow.img/Messenger/backgrnd", 0, 0)], WHISPER_CLOSE);
    dialog.replace_title(
        font,
        "Whisper",
        ui_foundation::UiRect::new(7.0, 5.0, 203.0, 12.0),
    );
    let state = if whisper_can_send(conversation) {
        ui_dialog::ButtonState::Normal
    } else {
        ui_dialog::ButtonState::Disabled
    };
    let _ = dialog.button(
        WHISPER_SEND,
        ui_dialog::NxButton::new("UIWindow.img/Messenger/BtEnter", state),
    );
    let recipient = if conversation.target.is_empty() {
        "To: enter a character name".to_owned()
    } else {
        format!("To: {}", conversation.target)
    };
    draw_dialogue_text(
        font,
        &mut pixels,
        width,
        height,
        &recipient,
        16,
        34,
        12.0,
        width - 32,
        18,
        [56, 48, 39],
    );

    let visible_lines = 9;
    let first = conversation.lines.len().saturating_sub(visible_lines);
    let visible_messages = conversation.lines.iter().skip(first).collect::<Vec<_>>();
    let row_start = 154;
    for (row, line) in visible_messages.into_iter().enumerate() {
        let wrapped = wrap_speech_text(font, &line.text, 12.0, width - 24, 1);
        if let Some(text) = wrapped.first() {
            draw_dialogue_text(
                font,
                &mut pixels,
                width,
                height,
                text,
                12,
                row_start + row as i32 * 14,
                12.0,
                width - 24,
                16,
                readable_chat_panel_color(line.color),
            );
        }
    }
    let input = conversation.input.trim_end();
    let input_width = 176;
    let mut visible_input = input.to_owned();
    let full_input_width = dialogue_text_width(font, &format!("> {input}"), 12.0);
    if full_input_width > input_width as f32 {
        while !visible_input.is_empty()
            && dialogue_text_width(font, &format!("…{visible_input}"), 12.0) > input_width as f32
        {
            visible_input.remove(0);
        }
        visible_input.insert(0, '…');
    }
    if !visible_input.is_empty() {
        draw_dialogue_text(
            font,
            &mut pixels,
            width,
            height,
            &visible_input,
            20,
            319,
            12.0,
            input_width,
            18,
            [60, 49, 39],
        );
    }
    pixels
}

fn whisper_can_send(conversation: &WhisperConversation) -> bool {
    !conversation.target.trim().is_empty() && !conversation.input.trim().is_empty()
}

fn render_party_panel(
    font: &fontdue::Font,
    ui_archive: &NxArchive,
    legacy_ui_archive: &NxArchive,
    party: Option<&openstory_protocol::PartySnapshot>,
    invite: Option<&(i32, String)>,
    local_id: Option<i32>,
) -> Vec<u8> {
    let width = PARTY_PANEL_WIDTH as usize;
    let height = PARTY_PANEL_HEIGHT as usize;
    let mut pixels = vec![0; width * height * 4];
    render_social_chrome(&mut pixels, width, height, ui_archive, font, 1);
    let members = party.map(|party| party.members.as_slice()).unwrap_or(&[]);
    let online = members.iter().filter(|member| member.channel >= 0).count();
    let mut y = 53_usize;
    for (is_online, count) in [(true, online), (false, members.len() - online)] {
        let entries: Vec<_> = members
            .iter()
            .take(6)
            .filter(|member| (member.channel >= 0) == is_online)
            .collect();
        let _ = composite_nx_ui_bitmap(
            &mut pixels,
            width,
            height,
            ui_archive,
            if is_online {
                "UIWindow.img/UserList/Friend/friend0"
            } else {
                "UIWindow.img/UserList/Friend/friend4"
            },
            15,
            y as i32,
        );
        draw_dialogue_text(
            font,
            &mut pixels,
            width,
            height,
            &format!("{count}/{}", members.len()),
            253,
            y as i32 + 5,
            9.0,
            40,
            14,
            [240, 245, 255],
        );
        y += 27;
        fill_dialogue_rect(
            &mut pixels,
            width,
            height,
            10,
            y,
            width - 20,
            17,
            [226, 215, 203, 255],
        );
        for (x, label, size) in [
            (15, "• NAME", 105),
            (125, "• LV", 35),
            (163, "• CHANNEL", 65),
            (234, "• HP", 60),
        ] {
            draw_dialogue_text(
                font,
                &mut pixels,
                width,
                height,
                label,
                x,
                y as i32 + 3,
                9.0,
                size,
                12,
                [89, 87, 79],
            );
        }
        y += 17;
        let rows = entries.len().max(1);
        fill_dialogue_rect(
            &mut pixels,
            width,
            height,
            10,
            y,
            width - 20,
            rows * 24,
            [247, 247, 245, 255],
        );
        for x in [119, 157, 228] {
            fill_dialogue_rect(
                &mut pixels,
                width,
                height,
                x,
                y - 17,
                1,
                17 + rows * 24,
                [220, 220, 216, 255],
            );
        }
        if entries.is_empty() {
            let message = if party.is_some_and(|party| party.members.is_empty()) && is_online {
                "Waiting for member details"
            } else if party.is_none() && is_online {
                "You are not in a party"
            } else {
                "None"
            };
            draw_dialogue_text(
                font,
                &mut pixels,
                width,
                height,
                message,
                20,
                y as i32 + 5,
                10.0,
                width - 40,
                15,
                [105, 105, 105],
            );
            y += 24;
        } else {
            for member in entries {
                let color = if is_online {
                    [45, 45, 45]
                } else {
                    [120, 120, 120]
                };
                let marker = if party.is_some_and(|party| member.character_id == party.leader_id) {
                    " (L)"
                } else if local_id == Some(member.character_id) {
                    " (You)"
                } else {
                    ""
                };
                let name = format!("{}{marker}", member.name);
                let level = member.level.to_string();
                let channel = if is_online {
                    format!("Ch {}", member.channel.saturating_add(1))
                } else {
                    "Offline".to_owned()
                };
                for (x, value, size) in [
                    (20, name.as_str(), 98),
                    (125, level.as_str(), 30),
                    (163, channel.as_str(), 63),
                ] {
                    draw_dialogue_text(
                        font,
                        &mut pixels,
                        width,
                        height,
                        value,
                        x,
                        y as i32 + 5,
                        10.0,
                        size,
                        15,
                        color,
                    );
                }
                if let Some((hp, max_hp)) = member.hp.filter(|(_, max_hp)| *max_hp > 0) {
                    let _ = draw_compact_status_hp_gauge(
                        &mut pixels,
                        width,
                        height,
                        legacy_ui_archive,
                        234,
                        y + 4,
                        hp.clamp(0, max_hp) as f32 / max_hp as f32,
                    );
                } else {
                    draw_dialogue_text(
                        font,
                        &mut pixels,
                        width,
                        height,
                        "—",
                        234,
                        y as i32 + 5,
                        10.0,
                        60,
                        15,
                        [120, 120, 120],
                    );
                }
                y += 24;
            }
        }
        y += 8;
    }
    if let Some((party_id, inviter)) = invite {
        let display_name = inviter.strip_prefix("PS: ").unwrap_or(inviter);
        draw_dialogue_text(
            font,
            &mut pixels,
            width,
            height,
            &format!("Invite from {display_name} (#{party_id})"),
            15,
            330,
            10.0,
            width - 30,
            14,
            [80, 60, 45],
        );
        draw_dialogue_text(
            font,
            &mut pixels,
            width,
            height,
            "/party accept  ·  /party deny",
            15,
            346,
            10.0,
            width - 30,
            14,
            [90, 90, 90],
        );
    } else if let Some(party) = party {
        draw_dialogue_text(
            font,
            &mut pixels,
            width,
            height,
            &format!("Party {} · (L) Leader", party.party_id),
            15,
            330,
            9.0,
            width - 30,
            14,
            [90, 90, 90],
        );
    }
    draw_dialogue_text(
        font,
        &mut pixels,
        width,
        height,
        "/party create/invite/leave · /party controls",
        15,
        height as i32 - 23,
        9.0,
        width - 30,
        13,
        [70, 70, 70],
    );
    pixels
}

fn render_owl_panel(
    font: &fontdue::Font,
    ui_archive: &NxArchive,
    owl: &OwlSearchUi,
    string_archive: &NxArchive,
    name_cache: &mut HashMap<i32, Option<String>>,
) -> Vec<u8> {
    let width = OWL_PANEL_WIDTH as usize;
    let height = OWL_PANEL_HEIGHT as usize;
    let mut pixels = vec![0; width * height * 4];
    if owl.result_item_id.is_none() {
        let _ = NxDialog::new(&mut pixels, width, height, ui_archive).frame(
            "UIWindow.img/itemSearch/backgrnd",
            0,
            0,
        );
        if !owl.top_item_ids.is_empty() || owl.top_items_loaded {
            let _ = NxDialog::new(&mut pixels, width, height, ui_archive).frame(
                "UIWindow.img/itemSearch/searchback",
                248,
                0,
            );
            let _ = composite_nx_ui_bitmap(
                &mut pixels,
                width,
                height,
                ui_archive,
                "Basic.img/BtHide/normal/0",
                430,
                6,
            );
            for (path, x) in [
                ("UIWindow.img/itemSearch/BtLeft/normal/0", 414),
                ("UIWindow.img/itemSearch/BtRight/normal/0", 430),
                ("UIWindow.img/itemSearch/BtSearch2/normal/0", 381),
                ("UIWindow.img/itemSearch/BtGo/normal/0", 196),
            ] {
                let y = if x == 196 {
                    218
                } else if x == 381 {
                    248
                } else {
                    24
                };
                let _ = composite_nx_ui_bitmap(&mut pixels, width, height, ui_archive, path, x, y);
            }
        }
        let _ = NxDialog::new(&mut pixels, width, height, ui_archive).anchored_button(
            "Basic.img/BtClose3/normal/0",
            230,
            5,
        );
        let _ = composite_nx_ui_bitmap(
            &mut pixels,
            width,
            height,
            ui_archive,
            "UIWindow.img/itemSearch/BtSearch/normal/0",
            178,
            77,
        );
        draw_dialogue_text(
            font,
            &mut pixels,
            width,
            height,
            if owl.query.is_empty() {
                "Type an item name or ID…"
            } else {
                &owl.query
            },
            22,
            73,
            11.0,
            146,
            16,
            [35, 35, 35],
        );
        draw_dialogue_text(
            font,
            &mut pixels,
            width,
            height,
            "Most searched items",
            260,
            14,
            11.0,
            width - 270,
            16,
            [35, 35, 35],
        );
        for (index, item_id) in owl.top_item_ids.iter().take(10).enumerate() {
            let y = 38 + index as i32 * 16;
            let name = item_name(*item_id, string_archive, name_cache);
            draw_dialogue_text(
                font,
                &mut pixels,
                width,
                height,
                &format!("{}. {name}", index + 1),
                262,
                y,
                11.0,
                width - 274,
                15,
                [35, 35, 35],
            );
        }
        if owl.top_item_ids.is_empty() {
            draw_dialogue_text(
                font,
                &mut pixels,
                width,
                height,
                if owl.top_items_loaded {
                    "No popular searches are available."
                } else {
                    "Loading popular searches…"
                },
                262,
                38,
                11.0,
                width - 274,
                16,
                [60, 60, 60],
            );
        }
    } else {
        let _ = NxDialog::new(&mut pixels, width, height, ui_archive).frame(
            "UIWindow.img/itemSearch/resultback",
            0,
            0,
        );
        for (path, x) in [
            ("Basic.img/BtClose3/normal/0", 230),
            ("UIWindow.img/itemSearch/BtRetry/normal/0", 160),
            ("UIWindow.img/itemSearch/BtLink/normal/0", 232),
            ("UIWindow.img/itemSearch/BtCancel/normal/0", 300),
        ] {
            let y = if x == 230 { 5 } else { 403 };
            let _ = composite_nx_ui_bitmap(&mut pixels, width, height, ui_archive, path, x, y);
        }
        let searched_name = item_name(
            owl.result_item_id.unwrap_or_default(),
            string_archive,
            name_cache,
        );
        let start = if owl.results.is_empty() {
            0
        } else {
            owl.result_offset.min(owl.results.len() - 1) + 1
        };
        let end = (owl.result_offset + 8).min(owl.results.len());
        draw_dialogue_text(
            font,
            &mut pixels,
            width,
            height,
            &format!(
                "Listings for {searched_name} · {start}–{end} / {}",
                owl.results.len()
            ),
            26,
            66,
            12.0,
            width - 52,
            17,
            [35, 35, 35],
        );
        if owl.results.is_empty() {
            draw_dialogue_text(
                font,
                &mut pixels,
                width,
                height,
                "No open shops were found for this item.",
                26,
                100,
                12.0,
                width - 40,
                20,
                [35, 35, 35],
            );
        }
        for (visible_index, result) in owl
            .results
            .iter()
            .enumerate()
            .skip(owl.result_offset)
            .take(8)
        {
            let y = 174 + (visible_index - owl.result_offset) as i32 * 23;
            let units = i64::from(result.bundles).saturating_mul(i64::from(result.per_bundle));
            draw_dialogue_text(
                font,
                &mut pixels,
                width,
                height,
                &format!(
                    "{} · Ch {} · {} each · {} units",
                    result.owner,
                    i16::from(result.channel).saturating_add(1),
                    result.price.max(0),
                    units.max(0)
                ),
                16,
                y,
                10.0,
                width - 32,
                13,
                [35, 35, 35],
            );
            draw_dialogue_text(
                font,
                &mut pixels,
                width,
                height,
                &format!("{} · Map {}", result.description, result.map_id),
                16,
                y + 13,
                9.0,
                width - 32,
                12,
                [80, 80, 80],
            );
        }
    }
    if let Some(notice) = owl.notice.as_deref() {
        draw_dialogue_text(
            font,
            &mut pixels,
            width,
            height,
            notice,
            16,
            height as i32 - 19,
            10.5,
            width - 32,
            18,
            [248, 185, 130],
        );
    }
    pixels
}

fn buddy_row_at(
    buddies: &[openstory_protocol::BuddyEntry],
    scroll: usize,
    invited: bool,
    x: f32,
    y: f32,
) -> Option<i32> {
    if !(10.0..302.0).contains(&x) {
        return None;
    }
    let visible: Vec<_> = buddies
        .iter()
        .skip(scroll)
        .take(if invited { 5 } else { 7 })
        .collect();
    let mut top = 53.0;
    for online in [true, false] {
        let entries: Vec<_> = visible
            .iter()
            .filter(|buddy| (buddy.channel >= 0) == online)
            .collect();
        top += 44.0;
        for buddy in &entries {
            if (top..top + 20.0).contains(&y) {
                return Some(buddy.character_id);
            }
            top += 20.0;
        }
        if entries.is_empty() {
            top += 20.0;
        }
        top += 8.0;
    }
    None
}

#[cfg(test)]
mod buddy_row_tests {
    use super::*;

    #[test]
    fn clicks_follow_visible_rows_across_sections_and_scroll() {
        let entries: Vec<_> = [(1, 0), (2, 1), (3, -1)]
            .into_iter()
            .map(|(character_id, channel)| openstory_protocol::BuddyEntry {
                character_id,
                name: String::new(),
                status: 0,
                channel,
                group: String::new(),
            })
            .collect();
        assert_eq!(buddy_row_at(&entries, 0, false, 20.0, 98.0), Some(1));
        assert_eq!(buddy_row_at(&entries, 0, false, 20.0, 118.0), Some(2));
        assert_eq!(buddy_row_at(&entries, 0, false, 20.0, 190.0), Some(3));
        assert_eq!(buddy_row_at(&entries, 1, false, 20.0, 98.0), Some(2));
        assert_eq!(buddy_row_at(&entries, 0, false, 20.0, 75.0), None);
    }
}

fn render_social_chrome(
    pixels: &mut [u8],
    width: usize,
    height: usize,
    ui_archive: &NxArchive,
    font: &fontdue::Font,
    active_tab: usize,
) {
    let mut dialog = NxDialog::new(pixels, width, height, ui_archive);
    let _ = dialog.inventory_window(
        ui_foundation::UiRect::new(0.0, 0.0, width as f32, height as f32),
        font,
        "Buddy List",
        ui_foundation::BUDDY_CLOSE_BUTTON,
    );
    for (index, label) in ["Buddy", "Party", "Guild", "Alliance"]
        .into_iter()
        .enumerate()
    {
        let _ = dialog.labeled_tab(
            ui_foundation::buddy_tab(index),
            index == active_tab,
            font,
            label,
        );
    }
}

fn render_buddy_panel(
    font: &fontdue::Font,
    ui_archive: &NxArchive,
    buddies: &[openstory_protocol::BuddyEntry],
    capacity: u8,
    total_buddies: usize,
    group_filter: Option<&str>,
    invite: Option<&(i32, String)>,
    scroll: usize,
) -> Vec<u8> {
    let width = BUDDY_PANEL_WIDTH as usize;
    let height = BUDDY_PANEL_HEIGHT as usize;
    let mut pixels = vec![0; width * height * 4];
    render_social_chrome(&mut pixels, width, height, ui_archive, font, 0);

    let online = buddies.iter().filter(|buddy| buddy.channel >= 0).count();
    let row_limit = if invite.is_some() { 5 } else { 7 };
    let visible: Vec<_> = buddies.iter().skip(scroll).take(row_limit).collect();
    let mut y = 53_usize;
    for (is_online, count) in [(true, online), (false, buddies.len() - online)] {
        let entries: Vec<_> = visible
            .iter()
            .filter(|buddy| (buddy.channel >= 0) == is_online)
            .collect();
        // The section header and column strip match the original social window's
        // blue list treatment while the outer chrome remains shared with other panels.
        let _ = composite_nx_ui_bitmap(
            &mut pixels,
            width,
            height,
            ui_archive,
            if is_online {
                "UIWindow.img/UserList/Friend/friend0"
            } else {
                "UIWindow.img/UserList/Friend/friend4"
            },
            15,
            y as i32,
        );
        draw_dialogue_text(
            font,
            &mut pixels,
            width,
            height,
            &format!("{count}/{}", buddies.len()),
            253,
            y as i32 + 5,
            9.0,
            40,
            14,
            [240, 245, 255],
        );
        y += 27;
        fill_dialogue_rect(
            &mut pixels,
            width,
            height,
            10,
            y,
            width - 20,
            17,
            [226, 215, 203, 255],
        );
        for (x, label, size) in [
            (15, "• NAME", 105),
            (125, "• GROUP", 91),
            (220, "• CHANNEL", 75),
        ] {
            draw_dialogue_text(
                font,
                &mut pixels,
                width,
                height,
                label,
                x,
                y as i32 + 3,
                9.0,
                size,
                12,
                [89, 87, 79],
            );
        }
        y += 17;
        let section_rows = entries.len().max(1);
        fill_dialogue_rect(
            &mut pixels,
            width,
            height,
            10,
            y,
            width - 20,
            section_rows * 20,
            [247, 247, 245, 255],
        );
        for x in [119, 214] {
            fill_dialogue_rect(
                &mut pixels,
                width,
                height,
                x,
                y - 17,
                1,
                17 + section_rows * 20,
                [220, 220, 216, 255],
            );
        }
        if entries.is_empty() {
            draw_dialogue_text(
                font,
                &mut pixels,
                width,
                height,
                if count == 0 { "None" } else { "Scroll to view" },
                20,
                y as i32 + 3,
                10.0,
                95,
                15,
                [105, 105, 105],
            );
        }
        for buddy in entries {
            let color = if is_online {
                [45, 45, 45]
            } else {
                [120, 120, 120]
            };
            let channel = if is_online {
                format!("Ch {}", buddy.channel.saturating_add(1))
            } else {
                "Offline".to_owned()
            };
            for (x, value, size) in [
                (20, buddy.name.as_str(), 95),
                (125, buddy.group.as_str(), 86),
                (220, channel.as_str(), 75),
            ] {
                draw_dialogue_text(
                    font,
                    &mut pixels,
                    width,
                    height,
                    value,
                    x,
                    y as i32 + 3,
                    10.0,
                    size,
                    15,
                    color,
                );
            }
            y += 20;
        }
        if section_rows == 1
            && visible
                .iter()
                .all(|buddy| (buddy.channel >= 0) != is_online)
        {
            y += 20;
        }
        y += 8;
    }
    let summary = match group_filter {
        Some(group) => format!("{group} · Capacity {total_buddies}/{capacity}"),
        None => format!("Capacity {total_buddies}/{capacity}"),
    };
    draw_dialogue_text(
        font,
        &mut pixels,
        width,
        height,
        &summary,
        15,
        325,
        9.0,
        width - 30,
        14,
        [90, 90, 90],
    );
    if let Some((character_id, name)) = invite {
        draw_dialogue_text(
            font,
            &mut pixels,
            width,
            height,
            &format!("{name} invited you (#{character_id})"),
            15,
            275,
            10.0,
            width - 30,
            14,
            [80, 60, 45],
        );
        draw_dialogue_text(
            font,
            &mut pixels,
            width,
            height,
            "/buddy accept  ·  /buddy dismiss",
            15,
            292,
            10.0,
            width - 30,
            14,
            [90, 90, 90],
        );
    }
    draw_dialogue_text(
        font,
        &mut pixels,
        width,
        height,
        "/buddy add/group · /buddy filter all|group",
        15,
        height as i32 - 23,
        9.0,
        width - 30,
        13,
        [70, 70, 70],
    );
    pixels
}

fn load_guild_mark_catalog(
    archive: &NxArchive,
) -> Result<(Vec<GuildMarkChoice>, Vec<GuildMarkChoice>), String> {
    fn child_colors(node: &NxNode) -> Result<Vec<i8>, String> {
        let mut colors = Vec::new();
        for child in node.children().map_err(|error| error.to_string())? {
            let Ok(color) = child
                .name()
                .map_err(|error| error.to_string())?
                .parse::<i8>()
            else {
                continue;
            };
            if child.bitmap().map_err(|error| error.to_string())?.is_some() {
                colors.push(color);
            }
        }
        colors.sort_unstable();
        colors.dedup();
        Ok(colors)
    }

    fn display_name(node: &NxNode, fallback: String) -> Result<String, String> {
        let Some(name) = node.child("name").map_err(|error| error.to_string())? else {
            return Ok(fallback);
        };
        match name.value().map_err(|error| error.to_string())? {
            NodeValue::String(value) if !value.is_empty() => Ok(value),
            _ => Ok(fallback),
        }
    }

    let root = archive.root();
    let backgrounds_root = root
        .resolve("GuildMark.img/BackGround")
        .map_err(|error| error.to_string())?
        .ok_or_else(|| "GuildMark.img/BackGround was not found".to_owned())?;
    let marks_root = root
        .resolve("GuildMark.img/Mark")
        .map_err(|error| error.to_string())?
        .ok_or_else(|| "GuildMark.img/Mark was not found".to_owned())?;

    let mut backgrounds = vec![GuildMarkChoice {
        id: 0,
        category: "BackGround".to_owned(),
        label: "None".to_owned(),
        colors: vec![0],
    }];
    for node in backgrounds_root
        .children()
        .map_err(|error| error.to_string())?
    {
        let name = node.name().map_err(|error| error.to_string())?;
        let Ok(id) = name.parse::<i16>() else {
            continue;
        };
        let colors = child_colors(&node)?;
        if colors.is_empty() {
            continue;
        }
        backgrounds.push(GuildMarkChoice {
            id,
            category: "BackGround".to_owned(),
            label: display_name(&node, format!("Background {id}"))
                .unwrap_or_else(|_| format!("Background {id}")),
            colors,
        });
    }

    let mut marks = vec![GuildMarkChoice {
        id: 0,
        category: "".to_owned(),
        label: "None".to_owned(),
        colors: vec![0],
    }];
    for category_name in ["Animal", "Etc", "Letter", "Pattern", "Plant"] {
        let Some(category) = marks_root
            .child(category_name)
            .map_err(|error| error.to_string())?
        else {
            continue;
        };
        for node in category.children().map_err(|error| error.to_string())? {
            let name = node.name().map_err(|error| error.to_string())?;
            let Ok(id) = name.parse::<i16>() else {
                continue;
            };
            let colors = child_colors(&node)?;
            if colors.is_empty() {
                continue;
            }
            marks.push(GuildMarkChoice {
                id,
                category: category_name.to_owned(),
                label: display_name(&node, format!("{category_name} {id}"))
                    .unwrap_or_else(|_| format!("{category_name} {id}")),
                colors,
            });
        }
    }
    if backgrounds.len() <= 1 || marks.len() <= 1 {
        return Err("GuildMark.img did not contain usable background and mark choices".into());
    }
    Ok((backgrounds, marks))
}

fn step_guild_mark_id(choices: &[GuildMarkChoice], current: i16, delta: i16) -> i16 {
    let Some(last) = choices.len().checked_sub(1) else {
        return current;
    };
    let Some(index) = choices.iter().position(|choice| choice.id == current) else {
        return if delta < 0 {
            choices[last].id
        } else {
            choices[0].id
        };
    };
    choices[index.saturating_add_signed(delta as isize).min(last)].id
}

fn nearest_guild_mark_color(choices: &[GuildMarkChoice], id: i16, current: i8) -> i8 {
    choices
        .iter()
        .find(|choice| choice.id == id)
        .and_then(|choice| {
            choice
                .colors
                .iter()
                .copied()
                .find(|color| *color == current)
                .or_else(|| choice.colors.first().copied())
        })
        .unwrap_or(current)
}

fn step_guild_mark_color(choices: &[GuildMarkChoice], id: i16, current: i8, delta: i16) -> i8 {
    let Some(choice) = choices.iter().find(|choice| choice.id == id) else {
        return current;
    };
    let Some(last) = choice.colors.len().checked_sub(1) else {
        return current;
    };
    let Some(index) = choice.colors.iter().position(|color| *color == current) else {
        return if delta < 0 {
            choice.colors[last]
        } else {
            choice.colors[0]
        };
    };
    choice.colors[index.saturating_add_signed(delta as isize).min(last)]
}
