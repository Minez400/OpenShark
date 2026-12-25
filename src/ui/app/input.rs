use gpui::{ClipboardItem, Context, KeyDownEvent, KeyUpEvent};

use crate::core::spec::DeviceKind;
use crate::model::i18n::tr;
use crate::protocol::keycodes::{MOD_ALT, MOD_CTRL, MOD_SHIFT, MOD_WIN, gpui_key_to_hid_usage};
use crate::ui::app::state::{ActiveModal, InlineEdit, NavSection, OpenSharkApp, SyncScope};
use crate::ui::components::toast::ToastKind;

impl OpenSharkApp {
    fn clipboard_text(cx: &Context<Self>) -> Option<String> {
        cx.read_from_clipboard()
            .and_then(|item| item.text().map(|s| s.to_string()))
    }

    pub(crate) fn commit_inline_edit(&mut self) {
        let edit = std::mem::replace(&mut self.inline_edit, InlineEdit::None);
        match edit {
            InlineEdit::None => {}
            InlineEdit::DpiValue { stage_idx, input } => {
                if let Ok(raw) = input.value.trim().parse::<u16>() {
                    let cap = &self.active_spec.capabilities;
                    let min_dpi = cap.dpi_min.max(50);
                    let max_dpi = cap.dpi_max.max(min_dpi);
                    let step = cap.dpi_step.max(50);
                    let clamped = raw.clamp(min_dpi, max_dpi);
                    let snapped = (((clamped + step / 2) / step) * step).clamp(min_dpi, max_dpi);
                    self.record_undo_snapshot();
                    if let Some(st) = self
                        .store
                        .active_profile_mut()
                        .dpi_stages
                        .get_mut(stage_idx)
                    {
                        st.dpi = snapped;
                    }
                    self.mark_dirty(SyncScope::DpiSensor, true);
                }
            }
            InlineEdit::MacroStepDelay {
                macro_idx,
                step_idx,
                input,
            } => {
                if let Ok(ms) = input.value.trim().parse::<u32>()
                    && let Some(m) = self.store.macros.get_mut(macro_idx)
                    && let Some(st) = m.steps.get_mut(step_idx)
                {
                    st.delay_ms = ms.clamp(10, 52_270);
                    self.save_store_quiet();
                }
            }
            InlineEdit::ShortcutSearch { input } => {
                self.shortcut_search_query = input.value;
            }
        }
    }

    pub(crate) fn handle_key_down(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        let key_lower = ev.keystroke.key.to_ascii_lowercase();
        let ctrl_or_cmd = ev.keystroke.modifiers.control || ev.keystroke.modifiers.platform;
        let paste = if ctrl_or_cmd && key_lower == "v" {
            Self::clipboard_text(cx)
        } else {
            None
        };

        // 1. Active modal has top priority
        match &mut self.modal {
            ActiveModal::TextPrompt { input, .. } => {
                if key_lower == "escape" {
                    self.modal = ActiveModal::None;
                    cx.notify();
                } else if key_lower == "enter" || key_lower == "return" {
                    self.submit_text_prompt();
                    cx.notify();
                } else if ctrl_or_cmd && key_lower == "c" {
                    cx.write_to_clipboard(ClipboardItem::new_string(input.value.clone()));
                } else if input.handle_key_event(ev, paste.as_deref()) {
                    cx.notify();
                }
                return;
            }
            ActiveModal::ConfirmFactoryReset
            | ActiveModal::ConfirmDeleteProfile
            | ActiveModal::ConfirmDeleteMacro(_)
            | ActiveModal::DeviceSwitcher
            | ActiveModal::UdevHelp { .. }
            | ActiveModal::Diagnostics { .. } => {
                if key_lower == "escape" {
                    self.modal = ActiveModal::None;
                    cx.notify();
                }
                return;
            }
            ActiveModal::None => {}
        }

        // 2. Active inline editor (DPI numeric input, macro step delay, shortcut key search)
        match &mut self.inline_edit {
            InlineEdit::DpiValue { input, .. } | InlineEdit::MacroStepDelay { input, .. } => {
                if key_lower == "escape" {
                    self.inline_edit = InlineEdit::None;
                    cx.notify();
                } else if key_lower == "enter" || key_lower == "return" {
                    self.commit_inline_edit();
                    cx.notify();
                } else if input.handle_key_event(ev, paste.as_deref()) {
                    cx.notify();
                }
                return;
            }
            InlineEdit::ShortcutSearch { input } => {
                if key_lower == "escape" {
                    self.shortcut_search_query.clear();
                    self.inline_edit = InlineEdit::None;
                    cx.notify();
                } else if key_lower == "enter" || key_lower == "return" {
                    self.shortcut_search_query = input.value.clone();
                    self.inline_edit = InlineEdit::None;
                    cx.notify();
                } else if input.handle_key_event(ev, paste.as_deref()) {
                    self.shortcut_search_query = input.value.clone();
                    cx.notify();
                }
                return;
            }
            InlineEdit::None => {}
        }

        // 3. Inline shortcut capture inside Buttons view
        if self.nav == NavSection::Buttons && self.capture_shortcut {
            if key_lower == "escape" {
                self.capture_shortcut = false;
                cx.notify();
                return;
            }
            let mut mods = 0u8;
            if ev.keystroke.modifiers.control {
                mods |= MOD_CTRL;
            }
            if ev.keystroke.modifiers.shift {
                mods |= MOD_SHIFT;
            }
            if ev.keystroke.modifiers.alt {
                mods |= MOD_ALT;
            }
            if ev.keystroke.modifiers.platform {
                mods |= MOD_WIN;
            }
            if let Some(usage) = gpui_key_to_hid_usage(&key_lower)
                && !(0xE0..=0xE7).contains(&usage)
            {
                self.shortcut_mods = mods;
                self.shortcut_key = usage;
                self.capture_shortcut = false;
                cx.notify();
            } else if mods != 0 {
                self.shortcut_mods = mods;
                cx.notify();
            }
            return;
        }

        // 4. Live Macro Recorder (`KeyDown` only; `KeyUp` captured in `handle_key_up` for true chords!)
        if self.nav == NavSection::Macros && self.macro_recorder.active {
            if key_lower == "escape" {
                self.stop_macro_recording();
                cx.notify();
                return;
            }
            if ev.is_held {
                return;
            }
            let Some(usage) = gpui_key_to_hid_usage(&key_lower) else {
                return;
            };
            let idx = self.selected_macro_idx;
            let delay_mode = self.macro_delay_mode;
            let default_ms = self.macro_default_delay_ms;
            if let Some(m) = self.store.macros.get_mut(idx) {
                match self
                    .macro_recorder
                    .on_key_down(usage, m, delay_mode, default_ms)
                {
                    Ok(true) => {
                        self.save_store_quiet();
                        cx.notify();
                    }
                    Ok(false) => {}
                    Err(()) => {
                        self.push_toast(
                            tr(
                                self.lang(),
                                "Limite de 50 ações atingido na macro.",
                                "Macro hardware limit of 50 actions reached.",
                            ),
                            ToastKind::Warning,
                        );
                        self.save_store_quiet();
                        cx.notify();
                    }
                }
            }
            return;
        }

        // 5. Global Productivity Shortcuts (Ctrl+S, Ctrl+R, Ctrl+Z, Ctrl+Shift+Z/Ctrl+Y, Ctrl+K, Ctrl+1..5)
        if ctrl_or_cmd {
            match key_lower.as_str() {
                "s" if self.active_spec.kind == DeviceKind::Mouse => {
                    self.request_apply(false, cx);
                    cx.notify();
                }
                "r" if self.active_spec.kind == DeviceKind::Mouse => {
                    self.request_sync_from_device(cx);
                    cx.notify();
                }
                "z" if self.active_spec.kind == DeviceKind::Mouse => {
                    if ev.keystroke.modifiers.shift {
                        self.redo_profile_edit();
                    } else {
                        self.undo_profile_edit();
                    }
                    cx.notify();
                }
                "y" if self.active_spec.kind == DeviceKind::Mouse => {
                    self.redo_profile_edit();
                    cx.notify();
                }
                "k" => {
                    self.refresh_audio_state_async(cx);
                    self.modal = ActiveModal::DeviceSwitcher;
                    cx.notify();
                }
                "1" if self.active_spec.kind == DeviceKind::Mouse => {
                    self.switch_nav_section(NavSection::Dpi);
                    cx.notify();
                }
                "2" if self.active_spec.kind == DeviceKind::Mouse => {
                    self.switch_nav_section(NavSection::Buttons);
                    cx.notify();
                }
                "3" if self.active_spec.kind == DeviceKind::Mouse
                    && self.active_spec.capabilities.has_lighting() =>
                {
                    self.switch_nav_section(NavSection::Lighting);
                    cx.notify();
                }
                "4" if self.active_spec.kind == DeviceKind::Mouse => {
                    self.switch_nav_section(NavSection::Macros);
                    cx.notify();
                }
                "5" if self.active_spec.kind == DeviceKind::Mouse => {
                    self.switch_nav_section(NavSection::System);
                    cx.notify();
                }
                _ => {}
            }
        }
    }

    pub(crate) fn handle_key_up(&mut self, ev: &KeyUpEvent, cx: &mut Context<Self>) {
        if self.nav != NavSection::Macros || !self.macro_recorder.active {
            return;
        }
        let key_lower = ev.keystroke.key.to_ascii_lowercase();
        let Some(usage) = gpui_key_to_hid_usage(&key_lower) else {
            return;
        };
        let idx = self.selected_macro_idx;
        let delay_mode = self.macro_delay_mode;
        let default_ms = self.macro_default_delay_ms;
        if let Some(m) = self.store.macros.get_mut(idx)
            && self
                .macro_recorder
                .on_key_up(usage, m, delay_mode, default_ms)
        {
            self.save_store_quiet();
            cx.notify();
        }
    }
}
