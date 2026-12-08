use super::*;

pub(super) const WIDTH: u32 = 320;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct SkillTooltipKey {
    id: i32,
    level: i32,
    cap: i32,
}

impl SkillTooltipKey {
    fn from_entry(skill: &SkillUiEntry) -> Self {
        Self {
            id: skill.id,
            level: skill.level.max(0),
            cap: if skill.master_level > 0 {
                skill.max_level.min(skill.master_level)
            } else {
                skill.max_level
            }
            .max(0),
        }
    }

    fn next_level(self) -> Option<i32> {
        (self.level < self.cap).then(|| self.level + 1)
    }
}

// Skill strings contain literal line breaks and the legacy text color codes.
// Keep their wording, using the tooltip's readable light text palette.
fn plain_text(text: &str) -> String {
    let normalized = text
        .replace("\\r\\n", "\n")
        .replace("\\n", "\n")
        .replace("\\r", "\n")
        .replace('\r', "");
    let mut chars = normalized.chars().peekable();
    let mut result = String::new();
    while let Some(character) = chars.next() {
        if character == '#' {
            if chars
                .peek()
                .is_some_and(|code| matches!(code, 'b' | 'k' | 'r' | 'c' | 'd' | 'e' | 'n' | 'g'))
            {
                chars.next();
            }
        } else {
            result.push(character);
        }
    }
    result.trim().to_owned()
}

fn description(text: &str) -> String {
    let mut text = plain_text(text);
    // The header uses the server's mastery cap, which can be lower than NX's.
    if let Some(label_start) = text.find("Master Level")
        && let Some(end) = text[label_start..].find(']')
    {
        let start = if text[..label_start].ends_with('[') {
            label_start - 1
        } else {
            label_start
        };
        text.replace_range(start..label_start + end + 1, "");
    }
    text.trim().to_owned()
}

fn level_text(
    skill_archive: &NxArchive,
    string_archive: &NxArchive,
    id: i32,
    level: i32,
) -> String {
    let stats = skill_archive
        .root()
        .resolve(&format!(
            "{:03}.img/skill/{id:07}/level/{level}",
            id / 10_000
        ))
        .ok()
        .flatten();
    let text_key = stats
        .as_ref()
        .and_then(|node| string_property(node, "hs"))
        .unwrap_or_else(|| format!("h{level}"));
    let effects = nx_string_value(string_archive, &format!("Skill.img/{id:07}/{text_key}"))
        .or_else(|| nx_string_value(string_archive, &format!("Skill.img/{id:07}/h{level}")))
        .map(|text| plain_text(&text))
        .filter(|text| !text.is_empty());
    let mut lines = Vec::new();
    if let Some(stats) = stats {
        let mut costs = Vec::new();
        for (key, label) in [
            ("hpCon", "HP"),
            ("mpCon", "MP"),
            ("moneyCon", "mesos"),
            ("bulletConsume", "ammo"),
        ] {
            if let Some(value) = integer_property(&stats, key).filter(|value| *value > 0) {
                costs.push(format!("{value} {label}"));
            }
        }
        if let Some(item) = integer_property(&stats, "itemCon").filter(|value| *value > 0) {
            let count = integer_property(&stats, "itemConNo").unwrap_or(1).max(1);
            let name = i32::try_from(item)
                .ok()
                .map(|id| item_name(id, string_archive, &mut HashMap::new()))
                .unwrap_or_else(|| format!("Item {item}"));
            costs.push(format!("{count} {name}"));
        }
        if !costs.is_empty() {
            lines.push(format!("Cost: {}", costs.join(", ")));
        }
        if let Some(cooldown) = integer_property(&stats, "cooltime").filter(|value| *value > 0) {
            lines.push(format!("Cooldown: {cooldown} sec"));
        }
    }
    if let Some(effects) = effects {
        lines.push(effects);
    }
    if lines.is_empty() {
        "Details unavailable in local skill data.".to_owned()
    } else {
        lines.join("\n")
    }
}

pub(super) fn render_item_buff(
    font: &fontdue::Font,
    item_id: i32,
    item_archive: &NxArchive,
    character_archive: &NxArchive,
    string_archive: &NxArchive,
    remaining: &str,
) -> (u32, Vec<u8>) {
    let name = item_name(item_id, string_archive, &mut HashMap::new());
    let description = item_string_property(item_id, string_archive, "desc")
        .map(|text| {
            // Some v83 Monster Book strings store line breaks as bare `n`.
            let text = if (2_380_000..2_390_000).contains(&item_id) {
                let mut chars = text.chars().peekable();
                let mut normalized = String::new();
                while let Some(ch) = chars.next() {
                    if ch == 'n'
                        && chars
                            .peek()
                            .is_some_and(|next| *next == '#' || next.is_ascii_uppercase())
                    {
                        normalized.push('\n');
                    } else {
                        normalized.push(ch);
                    }
                }
                normalized
            } else {
                text
            };
            plain_text(&text)
        })
        .filter(|text| !text.is_empty())
        .unwrap_or_else(|| "Description unavailable in local item data.".to_owned());
    let text = format!("Time remaining: {remaining}\n\n{description}");
    let width = WIDTH as usize;
    let text_height =
        dialogue_text_content_height(font, &text, 11.0, width - 98, &EMPTY_NPC_INLINE_ICONS);
    let height = (51 + text_height.max(66) + 12).min(748);
    let mut pixels = vec![0; width * height * 4];
    fill_dialogue_rect(
        &mut pixels,
        width,
        height,
        0,
        0,
        width,
        height,
        [82, 54, 51, 218],
    );
    for (x, y, w, h) in [
        (0, 0, width, 1),
        (0, 0, 1, height),
        (width - 1, 0, 1, height),
        (0, height - 1, width, 1),
    ] {
        fill_dialogue_rect(&mut pixels, width, height, x, y, w, h, [230, 225, 228, 255]);
    }
    let name = ui_foundation::ellipsize(font, &name, 13.0, (width - 24) as f32);
    ui_foundation::draw_text_role(
        font,
        &mut pixels,
        width,
        height,
        &name,
        12,
        9,
        ui_foundation::UiTextRole::Title,
        width - 24,
        19,
        Some([255, 255, 255]),
    );
    fill_dialogue_rect(
        &mut pixels,
        width,
        height,
        12,
        52,
        66,
        66,
        [150, 150, 150, 255],
    );
    if let Some((w, h, icon)) = inventory_item_icon(
        item_id,
        item_archive,
        character_archive,
        &mut HashMap::new(),
    ) {
        composite_inventory_icon(
            &mut pixels,
            width,
            height,
            &icon,
            w as usize,
            h as usize,
            13,
            53,
            64,
        );
    }
    draw_dialogue_text(
        font,
        &mut pixels,
        width,
        height,
        &text,
        86,
        51,
        11.0,
        width - 98,
        text_height,
        [255, 255, 255],
    );
    (height as u32, pixels)
}

pub(super) fn render(
    font: &fontdue::Font,
    skill: &SkillUiEntry,
    skill_archive: &NxArchive,
    string_archive: &NxArchive,
) -> (u32, Vec<u8>) {
    render_with_remaining(font, skill, skill_archive, string_archive, None)
}

pub(super) fn render_with_remaining(
    font: &fontdue::Font,
    skill: &SkillUiEntry,
    skill_archive: &NxArchive,
    string_archive: &NxArchive,
    remaining: Option<&str>,
) -> (u32, Vec<u8>) {
    let key = SkillTooltipKey::from_entry(skill);
    let mut description = match skill.id {
        2_311_002 => "Creates a portal that leads to the nearest town. All members of the party can use it multiple times until the portal disappears. Press Up arrow key to move.".to_owned(),
        5_101_005 => "Recovers MP by using HP".to_owned(),
        _ => nx_string_value(string_archive, &format!("Skill.img/{:07}/desc", skill.id))
            .map(|text| description(&text))
            .filter(|text| !text.is_empty())
            .unwrap_or_else(|| "Description unavailable in local skill data.".to_owned()),
    };
    if let Some(remaining) = remaining {
        description = format!("Time remaining: {remaining}\n\n{description}");
    }
    let mut sections = Vec::new();
    if key.level > 0 {
        sections.push((
            format!("Current Level: {}", key.level),
            level_text(skill_archive, string_archive, key.id, key.level),
        ));
    }
    if let Some(level) = key.next_level() {
        sections.push((
            format!("Next Level: {level}"),
            level_text(skill_archive, string_archive, key.id, level),
        ));
    }
    let width = WIDTH as usize;
    let text_height = |text: &str, width: usize| {
        dialogue_text_content_height(font, text, 11.0, width, &EMPTY_NPC_INLINE_ICONS)
    };
    let description_height = text_height(&description, width - 98);
    let divider_y = 51 + description_height.max(62) + 10;
    let section_heights = sections
        .iter()
        .map(|(_, text)| text_height(text, width - 24))
        .collect::<Vec<_>>();
    let height = (divider_y
        + 12
        + section_heights
            .iter()
            .map(|height| height + 27)
            .sum::<usize>())
    .min(748);
    let mut pixels = vec![0; width * height * 4];
    fill_dialogue_rect(
        &mut pixels,
        width,
        height,
        0,
        0,
        width,
        height,
        [82, 54, 51, 218],
    );
    for (x, y, w, h) in [
        (0, 0, width, 1),
        (0, 0, 1, height),
        (width - 1, 0, 1, height),
        (0, height - 1, width, 1),
    ] {
        fill_dialogue_rect(&mut pixels, width, height, x, y, w, h, [230, 225, 228, 255]);
    }
    let name = ui_foundation::ellipsize(font, &skill.name, 13.0, (width - 24) as f32);
    ui_foundation::draw_text_role(
        font,
        &mut pixels,
        width,
        height,
        &name,
        12,
        9,
        ui_foundation::UiTextRole::Title,
        width - 24,
        19,
        Some([255, 255, 255]),
    );
    draw_dialogue_text(
        font,
        &mut pixels,
        width,
        height,
        &format!(
            "Level {} / {}{}",
            key.level,
            key.cap,
            if skill.passive { "  (Passive)" } else { "" }
        ),
        12,
        30,
        11.0,
        width - 24,
        16,
        [255, 175, 72],
    );
    fill_dialogue_rect(
        &mut pixels,
        width,
        height,
        12,
        52,
        66,
        66,
        [150, 150, 150, 255],
    );
    if let Some((w, h, icon)) = decode_nx_icon(
        skill_archive,
        &format!("{:03}.img/skill/{:07}/icon", skill.id / 10_000, skill.id),
    ) {
        composite_inventory_icon(
            &mut pixels,
            width,
            height,
            &icon,
            w as usize,
            h as usize,
            13,
            53,
            64,
        );
    }
    draw_dialogue_text(
        font,
        &mut pixels,
        width,
        height,
        &description,
        86,
        51,
        11.0,
        width - 98,
        description_height,
        [255, 255, 255],
    );
    fill_dialogue_rect(
        &mut pixels,
        width,
        height,
        10,
        divider_y,
        width - 20,
        1,
        [220, 220, 220, 255],
    );
    let mut y = divider_y + 9;
    for ((title, text), text_height) in sections.iter().zip(section_heights) {
        draw_dialogue_text(
            font,
            &mut pixels,
            width,
            height,
            title,
            12,
            y as i32,
            11.0,
            width - 24,
            16,
            [255, 175, 72],
        );
        y += 18;
        draw_dialogue_text(
            font,
            &mut pixels,
            width,
            height,
            text,
            12,
            y as i32,
            11.0,
            width - 24,
            text_height,
            [255, 255, 255],
        );
        y += text_height + 9;
    }
    (height as u32, pixels)
}

pub(super) fn position(cursor: Point, height: u32, logical_width: f32) -> Point {
    let width = WIDTH as f32;
    let height = height as f32;
    Point {
        x: if cursor.x + 18.0 + width > logical_width {
            cursor.x - width - 18.0
        } else {
            cursor.x + 18.0
        }
        .clamp(0.0, (logical_width - width).max(0.0)),
        y: if cursor.y + 18.0 + height > ui_foundation::LOGICAL_HEIGHT {
            cursor.y - height - 18.0
        } else {
            cursor.y + 18.0
        }
        .clamp(0.0, ui_foundation::LOGICAL_HEIGHT - height),
    }
}

#[cfg(test)]
mod position_tests {
    use super::*;

    #[test]
    fn positions_tooltips_next_to_the_pointer_at_both_canvas_widths() {
        for logical_width in [1024.0, 1365.0] {
            let cursor = Point {
                x: logical_width - 15.0,
                y: 40.0,
            };
            let position = position(cursor, 200, logical_width);
            assert_eq!(position.x, cursor.x - WIDTH as f32 - 18.0);
            assert_eq!(position.y, 58.0);
            assert!(position.x + WIDTH as f32 <= logical_width);
        }
        let position = position(Point { x: 1100.0, y: 40.0 }, 200, 1365.0);
        assert_eq!(position.x, 1100.0 - WIDTH as f32 - 18.0);
    }
}

impl ClientApp {
    // Re-evaluate before drawing so scrolling, server level updates, dialog
    // stacking, dragging, and resizing also work with a stationary pointer.
    pub(super) fn refresh_skill_tooltip(&mut self) {
        let key_config_cursor = self.cursor.filter(|cursor| {
            self.show_key_config
                && self.topmost_dialog_window_at(*cursor) == Some(DialogWindow::KeyConfig)
        });
        let key_config_skill_id = key_config_cursor
            .filter(|_| {
                self.current_field.is_some()
                    && self.cash_shop.is_none()
                    && self.npc_shop.is_none()
                    && self.dialog_window_drag.is_none()
                    && self.skill_book_drag.is_none()
                    && self.inventory_drag_source.is_none()
                    && self.key_config_capture.is_none()
                    && self.key_config_pointer_start.is_none()
                    && self.inventory_drop_prompt.is_none()
                    && !self.quit_confirmation
                    && !self.wedding_panel_open
                    && self.server_notice_popup.is_none()
                    && self.rps_game.is_none()
            })
            .and_then(|cursor| {
                let (offset_x, offset_y) = self.dialog_window_offset(DialogWindow::KeyConfig);
                let fallback = default_keymap_bindings();
                let bindings = self
                    .key_config_draft
                    .as_deref()
                    .or(self.server_keymap.as_deref())
                    .unwrap_or(&fallback);
                keyboard_settings::skill_at(
                    cursor.x - KEY_CONFIG_PANEL_X - offset_x,
                    cursor.y - KEY_CONFIG_PANEL_Y - offset_y,
                    self.key_config_scroll_row,
                    &self.key_config_actions,
                    bindings,
                    self.quickslot_key_capture.is_some(),
                )
            });
        let key_config_skill = key_config_skill_id.and_then(|id| self.skill_ui_entry_by_id(id));
        let buff_hover = self
            .cursor
            .filter(|cursor| {
                key_config_cursor.is_none()
                    && self.current_field.is_some()
                    && self.cash_shop.is_none()
                    && self.npc_shop.is_none()
                    && self.dialog_window_drag.is_none()
                    && self.skill_book_drag.is_none()
                    && self.inventory_drag_source.is_none()
                    && self.inventory_drop_prompt.is_none()
                    && !self.quit_confirmation
                    && !self.wedding_panel_open
                    && self.server_notice_popup.is_none()
                    && self.rps_game.is_none()
                    && (BUFF_LIST_Y..BUFF_LIST_Y + 32.0).contains(&cursor.y)
            })
            .and_then(|cursor| {
                self.buff_list_skill_ids
                    .iter()
                    .enumerate()
                    .find(|(index, _)| {
                        let x = self.logical_width() - 35.0 - 32.0 * *index as f32;
                        (x..x + 32.0).contains(&cursor.x)
                    })
                    .map(|(_, skill_id)| *skill_id)
            });
        let quickslot_skill_id = self
            .quickslot_hover_slot
            .filter(|_| {
                key_config_cursor.is_none()
                    && self.current_field.is_some()
                    && self.show_quickslots
                    && self.cash_shop.is_none()
                    && self.npc_shop.is_none()
                    && self.dialog_window_drag.is_none()
                    && self.skill_book_drag.is_none()
                    && self.inventory_drag_source.is_none()
                    && self.inventory_drop_prompt.is_none()
                    && !self.quit_confirmation
                    && !self.wedding_panel_open
                    && self.server_notice_popup.is_none()
                    && self.rps_game.is_none()
            })
            .and_then(|slot| self.current_quickslot_binding(slot))
            .filter(|binding| binding.kind == 1)
            .map(|binding| binding.action);
        self.quickslot_tooltip_skill_id = quickslot_skill_id;
        let now = Instant::now();
        let buff_remaining = buff_hover.and_then(|skill_id| {
            let buff = self
                .active_buffs
                .values()
                .copied()
                .find(|buff| buff.skill_id == skill_id && buff.is_active_at(now))?;
            Some(match buff.expires_at {
                Some(expires_at) => format_remaining(expires_at.saturating_duration_since(now)),
                None => "Unlimited".to_owned(),
            })
        });
        let buff_skill = buff_hover
            .filter(|_| buff_remaining.is_some())
            .and_then(|id| self.skill_ui_entry_by_id(id));
        let quickslot_skill = quickslot_skill_id.and_then(|id| self.skill_ui_entry_by_id(id));
        let skillbook_hover =
            if key_config_cursor.is_none() && buff_skill.is_none() && quickslot_skill.is_none() {
                self.cursor
                    .filter(|cursor| {
                        self.current_field.is_some()
                            && self.show_skill_book
                            && self.cash_shop.is_none()
                            && self.dialog_window_drag.is_none()
                            && self.skill_book_drag.is_none()
                            && self.inventory_drag_source.is_none()
                            && self.inventory_drop_prompt.is_none()
                            && !self.quit_confirmation
                            && !self.wedding_panel_open
                            && self.server_notice_popup.is_none()
                            && self.rps_game.is_none()
                            && self.dialog_window_hit_test(DialogWindow::SkillBook, *cursor)
                    })
                    .and_then(|cursor| {
                        let (x, y) = self.dialog_window_offset(DialogWindow::SkillBook);
                        (0..SKILL_BOOK_VISIBLE_ROWS).find(|row| {
                            ui_foundation::skill_row(*row).contains(
                                cursor.x - x - SKILL_BOOK_PANEL_X,
                                cursor.y - y - SKILL_BOOK_PANEL_Y,
                            )
                        })
                    })
                    .and_then(|row| {
                        self.skill_book_entries
                            .get(self.skill_book_scroll_row.saturating_add(row))
                            .cloned()
                    })
            } else {
                None
            };
        let item_buff = buff_hover
            .filter(|id| *id < 0 && buff_remaining.is_some())
            .and_then(i32::checked_abs);
        let has_buff_tooltip = buff_skill.is_some() || item_buff.is_some();
        let hovered = key_config_skill
            .or(buff_skill)
            .or(quickslot_skill)
            .or(skillbook_hover);
        let remaining = if has_buff_tooltip {
            buff_remaining
        } else {
            None
        };
        let key = item_buff
            .map(|id| SkillTooltipKey {
                id: -id,
                level: 0,
                cap: 0,
            })
            .or_else(|| hovered.as_ref().map(SkillTooltipKey::from_entry));
        if key == self.skill_tooltip_key && remaining == self.skill_tooltip_remaining {
            return;
        }
        self.skill_tooltip_key = key;
        self.skill_tooltip_remaining = remaining.clone();
        self.skill_tooltip_texture = None;
        let Some(renderer) = self.renderer.as_ref() else {
            return;
        };
        let (height, pixels) = if let Some(item_id) = item_buff {
            render_item_buff(
                &self.font,
                item_id,
                &self.item_archive,
                &self.character_archive,
                &self.string_archive,
                remaining.as_deref().unwrap_or("Unlimited"),
            )
        } else if let Some(skill) = hovered.as_ref() {
            render_with_remaining(
                &self.font,
                skill,
                &self.skill_archive,
                &self.string_archive,
                remaining.as_deref(),
            )
        } else {
            return;
        };
        match renderer.upload_bgra(WIDTH, height, &pixels) {
            Ok(texture) => {
                self.skill_tooltip_texture = Some(texture);
                self.skill_tooltip_height = height;
            }
            Err(error) => eprintln!("OpenStoryRS: could not update skill tooltip: {error}"),
        }
    }
}

fn format_remaining(remaining: Duration) -> String {
    let total_seconds = remaining
        .as_secs()
        .saturating_add(u64::from(remaining.subsec_nanos() > 0));
    let hours = total_seconds / 3_600;
    let minutes = (total_seconds / 60) % 60;
    let seconds = total_seconds % 60;
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{}:{seconds:02}", total_seconds / 60)
    }
}
