use gpui::{IntoElement, KeyDownEvent, SharedString, div, prelude::*, px};

use crate::ui::theme::{
    ACCENT, ACCENT_SOFT, BG_APP, BORDER_SUBTLE, TEXT_MUTED, TEXT_PRIMARY, c_rgb,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputFilter {
    Text,
    DigitsOnly,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextInputState {
    pub value: String,
    /// Caret position in Unicode scalar (`char`) indices, always in `0..=value.chars().count()`.
    pub cursor: usize,
    pub select_all: bool,
    pub max_chars: usize,
    pub filter: InputFilter,
}

impl TextInputState {
    pub fn new(initial: impl Into<String>, max_chars: usize, filter: InputFilter) -> Self {
        let value = initial.into();
        let cursor = value.chars().count();
        Self {
            value,
            cursor,
            select_all: false,
            max_chars: max_chars.max(1),
            filter,
        }
    }

    pub fn new_selected(initial: impl Into<String>, max_chars: usize, filter: InputFilter) -> Self {
        let mut s = Self::new(initial, max_chars, filter);
        s.select_all = !s.value.is_empty();
        s
    }

    pub fn char_len(&self) -> usize {
        self.value.chars().count()
    }

    fn byte_index_at_char(&self, char_idx: usize) -> usize {
        self.value
            .char_indices()
            .nth(char_idx)
            .map(|(b, _)| b)
            .unwrap_or(self.value.len())
    }

    fn accepts_char(&self, c: char) -> bool {
        if c.is_control() {
            return false;
        }
        match self.filter {
            InputFilter::Text => true,
            InputFilter::DigitsOnly => c.is_ascii_digit(),
        }
    }

    pub fn insert_str(&mut self, text: &str) {
        if self.select_all {
            self.value.clear();
            self.cursor = 0;
            self.select_all = false;
        }
        let filtered: String = text.chars().filter(|&c| self.accepts_char(c)).collect();
        if filtered.is_empty() {
            return;
        }
        let room = self.max_chars.saturating_sub(self.char_len());
        if room == 0 {
            return;
        }
        let to_insert: String = filtered.chars().take(room).collect();
        let added = to_insert.chars().count();
        let byte_idx = self.byte_index_at_char(self.cursor);
        self.value.insert_str(byte_idx, &to_insert);
        self.cursor += added;
    }

    pub fn backspace(&mut self, delete_word: bool) {
        if self.select_all {
            self.value.clear();
            self.cursor = 0;
            self.select_all = false;
            return;
        }
        if self.cursor == 0 {
            return;
        }
        if delete_word {
            let chars: Vec<char> = self.value.chars().collect();
            let mut target = self.cursor;
            while target > 0 && chars[target - 1].is_whitespace() {
                target -= 1;
            }
            while target > 0 && !chars[target - 1].is_whitespace() {
                target -= 1;
            }
            let start_b = self.byte_index_at_char(target);
            let end_b = self.byte_index_at_char(self.cursor);
            self.value.replace_range(start_b..end_b, "");
            self.cursor = target;
        } else {
            let start_b = self.byte_index_at_char(self.cursor - 1);
            let end_b = self.byte_index_at_char(self.cursor);
            self.value.replace_range(start_b..end_b, "");
            self.cursor -= 1;
        }
    }

    pub fn delete_forward(&mut self) {
        if self.select_all {
            self.value.clear();
            self.cursor = 0;
            self.select_all = false;
            return;
        }
        let len = self.char_len();
        if self.cursor >= len {
            return;
        }
        let start_b = self.byte_index_at_char(self.cursor);
        let end_b = self.byte_index_at_char(self.cursor + 1);
        self.value.replace_range(start_b..end_b, "");
    }

    pub fn move_left(&mut self) {
        if self.select_all {
            self.cursor = 0;
            self.select_all = false;
        } else if self.cursor > 0 {
            self.cursor -= 1;
        }
    }

    pub fn move_right(&mut self) {
        let len = self.char_len();
        if self.select_all {
            self.cursor = len;
            self.select_all = false;
        } else if self.cursor < len {
            self.cursor += 1;
        }
    }

    pub fn move_home(&mut self) {
        self.cursor = 0;
        self.select_all = false;
    }

    pub fn move_end(&mut self) {
        self.cursor = self.char_len();
        self.select_all = false;
    }

    pub fn select_all_text(&mut self) {
        self.cursor = self.char_len();
        self.select_all = !self.value.is_empty();
    }

    /// Processes a GPUI `KeyDownEvent`, returning `true` if handled/mutated.
    /// Clipboard paste text (`Option<String>`) is injected by the caller on `Ctrl+V`.
    pub fn handle_key_event(&mut self, ev: &KeyDownEvent, clipboard_paste: Option<&str>) -> bool {
        let key = ev.keystroke.key.to_ascii_lowercase();
        let ctrl_or_cmd = ev.keystroke.modifiers.control || ev.keystroke.modifiers.platform;

        if ctrl_or_cmd {
            match key.as_str() {
                "a" => {
                    self.select_all_text();
                    return true;
                }
                "v" => {
                    if let Some(text) = clipboard_paste {
                        self.insert_str(text);
                    }
                    return true;
                }
                "backspace" => {
                    self.backspace(true);
                    return true;
                }
                _ => return false,
            }
        }

        match key.as_str() {
            "left" => {
                self.move_left();
                true
            }
            "right" => {
                self.move_right();
                true
            }
            "home" => {
                self.move_home();
                true
            }
            "end" => {
                self.move_end();
                true
            }
            "backspace" => {
                self.backspace(false);
                true
            }
            "delete" => {
                self.delete_forward();
                true
            }
            _ => {
                if let Some(ref ch) = ev.keystroke.key_char
                    && !ev.keystroke.modifiers.alt
                {
                    let before = self.value.clone();
                    self.insert_str(ch);
                    return self.value != before;
                }
                false
            }
        }
    }

    pub fn split_at_cursor(&self) -> (String, String) {
        let b = self.byte_index_at_char(self.cursor);
        (self.value[..b].to_string(), self.value[b..].to_string())
    }
}

/// Renders a crisp focused text field with real selection highlight and accent caret (no fake `|`).
pub fn render_text_input(
    state: &TextInputState,
    placeholder: impl Into<SharedString>,
    focused: bool,
) -> impl IntoElement {
    let border = if focused { ACCENT } else { BORDER_SUBTLE };
    let mut inner = div()
        .w_full()
        .min_h(px(34.))
        .px_3()
        .py_1p5()
        .rounded_lg()
        .bg(c_rgb(BG_APP))
        .border_1()
        .border_color(c_rgb(border))
        .flex()
        .items_center()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_sm();

    if state.value.is_empty() {
        if focused {
            inner = inner.child(div().w(px(1.5)).h(px(16.)).bg(c_rgb(ACCENT)));
        }
        inner = inner.child(
            div()
                .ml_0p5()
                .text_color(c_rgb(TEXT_MUTED))
                .child(placeholder.into()),
        );
    } else if state.select_all && focused {
        inner = inner.child(
            div()
                .px_1()
                .rounded_sm()
                .bg(c_rgb(ACCENT_SOFT))
                .text_color(c_rgb(TEXT_PRIMARY))
                .child(state.value.clone()),
        );
    } else {
        let (left, right) = state.split_at_cursor();
        inner = inner.child(div().text_color(c_rgb(TEXT_PRIMARY)).child(left));
        if focused {
            inner = inner.child(div().w(px(1.5)).h(px(16.)).bg(c_rgb(ACCENT)));
        }
        if !right.is_empty() {
            inner = inner.child(div().text_color(c_rgb(TEXT_PRIMARY)).child(right));
        }
    }

    inner
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_input_handles_utf8_cursor_selection_and_word_backspace() {
        let mut inp = TextInputState::new("Ação Rápida", 32, InputFilter::Text);
        assert_eq!(inp.cursor, 11);
        inp.move_left();
        inp.move_left();
        inp.insert_str("!");
        assert_eq!(inp.value, "Ação Rápi!da");

        inp.move_end();
        inp.backspace(true);
        assert_eq!(inp.value, "Ação ");

        inp.select_all_text();
        assert!(inp.select_all);
        inp.insert_str("Perfil FPS");
        assert_eq!(inp.value, "Perfil FPS");
        assert!(!inp.select_all);

        inp.move_home();
        inp.delete_forward();
        assert_eq!(inp.value, "erfil FPS");
    }

    #[test]
    fn text_input_filters_digits_correctly() {
        let mut digits = TextInputState::new("", 5, InputFilter::DigitsOnly);
        digits.insert_str("16a00px");
        assert_eq!(digits.value, "1600");
    }
}
