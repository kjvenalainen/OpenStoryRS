//! Shared single-line text editing and caret positioning.
use super::ui_foundation::measure_text;
use fontdue::Font;

// Cursor positions are UTF-8 byte offsets, always kept on character boundaries.
pub(super) fn clamp_cursor(input: &str, cursor: usize) -> usize {
    let mut cursor = cursor.min(input.len());
    while !input.is_char_boundary(cursor) {
        cursor -= 1;
    }
    cursor
}

pub(super) fn move_left(input: &str, cursor: usize) -> usize {
    let cursor = clamp_cursor(input, cursor);
    input[..cursor]
        .char_indices()
        .next_back()
        .map_or(0, |(index, _)| index)
}

pub(super) fn move_right(input: &str, cursor: usize) -> usize {
    let cursor = clamp_cursor(input, cursor);
    input[cursor..]
        .chars()
        .next()
        .map_or(cursor, |ch| cursor + ch.len_utf8())
}

pub(super) fn insert_text(input: &mut String, cursor: &mut usize, text: &str, max_chars: usize) {
    *cursor = clamp_cursor(input, *cursor);
    let remaining = max_chars.saturating_sub(input.chars().count());
    let inserted: String = text
        .chars()
        .filter(|ch| !ch.is_control())
        .take(remaining)
        .collect();
    input.insert_str(*cursor, &inserted);
    *cursor += inserted.len();
}

pub(super) fn backspace(input: &mut String, cursor: &mut usize) {
    *cursor = clamp_cursor(input, *cursor);
    let previous = move_left(input, *cursor);
    input.replace_range(previous..*cursor, "");
    *cursor = previous;
}

pub(super) fn visible_start(font: &Font, text: &str, caret: usize, size: f32, width: f32) -> usize {
    let caret = clamp_cursor(text, caret);
    let mut start = 0;
    while start < caret && measure_text(font, &text[start..caret], size) >= width {
        start = move_right(text, start);
    }
    start
}

pub(super) fn caret_at_x(font: &Font, text: &str, start: usize, x: f32, size: f32) -> usize {
    let start = clamp_cursor(text, start);
    let mut previous = start;
    let mut previous_width = 0.0;
    for (offset, ch) in text[start..].char_indices() {
        let next = start + offset + ch.len_utf8();
        let width = measure_text(font, &text[start..next], size);
        if x < (previous_width + width) / 2.0 {
            return previous;
        }
        previous = next;
        previous_width = width;
    }
    text.len()
}

pub(super) fn visible_end(font: &Font, text: &str, start: usize, size: f32, width: f32) -> usize {
    let start = clamp_cursor(text, start);
    let mut end = start;
    for (offset, ch) in text[start..].char_indices() {
        let next = start + offset + ch.len_utf8();
        if measure_text(font, &text[start..next], size) > width {
            break;
        }
        end = next;
    }
    end
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caret_hit_testing_and_scrolling_follow_character_widths() {
        let font = Font::from_bytes(
            include_bytes!("../../assets/fonts/Roboto-Regular.ttf").as_slice(),
            fontdue::FontSettings::default(),
        )
        .unwrap();
        let text = "Wide é🙂 text";
        let caret = "Wide é".len();
        let width = measure_text(&font, &text[..caret], 11.0);
        assert_eq!(caret_at_x(&font, text, 0, width, 11.0), caret);
        assert_eq!(caret_at_x(&font, text, 0, -10.0, 11.0), 0);
        let start = visible_start(&font, text, text.len(), 11.0, width);
        assert!(start > 0 && text.is_char_boundary(start));
        let end = visible_end(&font, text, start, 11.0, width);
        assert!(end <= text.len() && text.is_char_boundary(end));
        assert!(measure_text(&font, &text[start..end], 11.0) <= width);
    }
}
