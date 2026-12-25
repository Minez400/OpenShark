mod device_sync;
mod input;
pub mod state;

pub use state::{
    ActiveModal, ButtonPickerTab, InlineEdit, NavSection, OpenSharkApp, SyncScope, TextPromptKind,
};

use std::time::Instant;

use gpui::{
    AnyElement, Context, IntoElement, KeyDownEvent, KeyUpEvent, MouseButton, MouseMoveEvent,
    MouseUpEvent, ScrollHandle, Task, Window, div, prelude::*,
};

use crate::core::registry::DeviceRegistry;
use crate::drivers::pipewire_audio::PipeWireAudioState;
use crate::hid::HidConnectStatus;
use crate::hid::worker::{DirtyFlags, HidWorker};
use crate::model::history::UndoHistory;
use crate::model::i18n::{Language, tr};
use crate::model::x6_state::{
    AppStore, ChargingState, ConnectionMode, MacroDelayMode, default_x6_buttons,
};
use crate::protocol::keycodes::ButtonAction;
use crate::ui::components::slider::ActiveSliderDrag;
use crate::ui::components::toast::{ToastKind, ToastState, render_toast_overlay};
use crate::ui::panels::keyboard_view::KeyboardUiState;
use crate::ui::panels::macros::recorder::MacroRecorderState;
use crate::ui::theme::{BG_APP, TEXT_PRIMARY, c_rgb};

impl OpenSharkApp {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let store = AppStore::load_or_default();
        let registry = DeviceRegistry::load_shared();
        let active_spec = registry.default_spec();
        let app_focus = cx.focus_handle();
        let hid_worker = HidWorker::spawn(registry.clone());
        let synced_baseline = store.active_profile().clone();

        let mut app_state = Self {
            nav: NavSection::Dpi,
            store,
            registry,
            active_spec,
            kb_state: KeyboardUiState::default(),
            audio_state: PipeWireAudioState::default(),
            audio_vol_gen: 0,
            compx_status: None,
            hid_worker,
            hid_status: HidConnectStatus::Disconnected,
            connection_mode: ConnectionMode::Disconnected,
            battery_percent: None,
            charging_state: ChargingState::Unknown,
            hid_busy: false,
            dirty: DirtyFlags::default(),
            undo_history: UndoHistory::default(),
            synced_baseline,
            toast: None,
            next_toast_id: 1,
            active_slider_drag: None,
            inline_edit: InlineEdit::None,
            app_focus,
            dpi_scroll: ScrollHandle::new(),
            buttons_scroll: ScrollHandle::new(),
            lighting_scroll: ScrollHandle::new(),
            kb_scroll: ScrollHandle::new(),
            sys_left_scroll: ScrollHandle::new(),
            sys_right_scroll: ScrollHandle::new(),
            device_switcher_scroll: ScrollHandle::new(),
            diagnostics_scroll: ScrollHandle::new(),
            device_switcher_filter: None,
            show_dpi_color_picker: false,
            show_advanced_sensor: false,
            selected_button_slot: 0,
            hovered_button_slot: None,
            button_picker_tab: ButtonPickerTab::Mouse,
            shortcut_mods: 0,
            shortcut_key: 0,
            shortcut_search_query: String::new(),
            capture_shortcut: false,
            easy_aim_stage: 1,
            selected_macro_idx: 0,
            macro_target_button_slot: 6,
            macro_delay_mode: MacroDelayMode::RecordActual,
            macro_default_delay_ms: 50,
            macro_recorder: MacroRecorderState::default(),
            macro_selected_step: None,
            modal: ActiveModal::None,
            last_hid_connected_at: None,
            _poll_task: Task::ready(()),
        };

        app_state.request_connect(true);
        app_state.refresh_audio_state_async(cx);
        app_state._poll_task = app_state.spawn_event_loop(cx);
        app_state
    }

    pub fn is_connected(&self) -> bool {
        matches!(self.hid_status, HidConnectStatus::Connected(_))
    }

    pub fn lang(&self) -> Language {
        self.store.language
    }

    pub fn push_toast(&mut self, msg: impl Into<String>, kind: ToastKind) {
        self.next_toast_id = self.next_toast_id.wrapping_add(1);
        self.toast = Some(ToastState {
            id: self.next_toast_id,
            message: msg.into(),
            kind,
            created_at: Instant::now(),
        });
    }

    pub fn set_toast(&mut self, msg: impl Into<String>, is_err: bool) {
        self.push_toast(
            msg,
            if is_err {
                ToastKind::Error
            } else {
                ToastKind::Success
            },
        );
    }

    pub fn save_store_quiet(&mut self) {
        if let Err(e) = self.store.save() {
            self.push_toast(e, ToastKind::Error);
        }
    }

    pub fn record_undo_snapshot(&mut self) {
        let current = self.store.active_profile().clone();
        self.undo_history.record(current);
    }

    pub fn undo_profile_edit(&mut self) {
        let current = self.store.active_profile().clone();
        if let Some(prev) = self.undo_history.undo(current) {
            *self.store.active_profile_mut() = prev;
            self.mark_dirty(SyncScope::All, true);
            self.push_toast(
                tr(self.lang(), "Alteração desfeita.", "Edit undone."),
                ToastKind::Info,
            );
        }
    }

    pub fn redo_profile_edit(&mut self) {
        let current = self.store.active_profile().clone();
        if let Some(next) = self.undo_history.redo(current) {
            *self.store.active_profile_mut() = next;
            self.mark_dirty(SyncScope::All, true);
            self.push_toast(
                tr(self.lang(), "Alteração refeita.", "Edit redone."),
                ToastKind::Info,
            );
        }
    }

    pub fn discard_unsaved_changes(&mut self, _cx: &mut Context<Self>) {
        self.record_undo_snapshot();
        *self.store.active_profile_mut() = self.synced_baseline.clone();
        self.dirty.clear();
        self.save_store_quiet();
        self.push_toast(
            tr(
                self.lang(),
                "Alterações pendentes descartadas.",
                "Pending changes discarded.",
            ),
            ToastKind::Info,
        );
    }

    pub fn start_slider_drag(&mut self, drag: ActiveSliderDrag) {
        self.active_slider_drag = Some(drag);
    }

    pub fn switch_nav_section(&mut self, sec: NavSection) {
        if self.nav == sec {
            return;
        }
        self.stop_macro_recording();
        self.capture_shortcut = false;
        self.inline_edit = InlineEdit::None;
        self.hovered_button_slot = None;
        self.nav = sec;
    }

    pub fn stop_macro_recording(&mut self) {
        if !self.macro_recorder.active {
            return;
        }
        let idx = self.selected_macro_idx;
        let mode = self.macro_delay_mode;
        let def_ms = self.macro_default_delay_ms;
        if let Some(m) = self.store.macros.get_mut(idx) {
            self.macro_recorder.stop(m, mode, def_ms);
            self.save_store_quiet();
        } else {
            self.macro_recorder.active = false;
        }
    }

    pub fn mark_dirty(&mut self, scope: SyncScope, persist_now: bool) {
        match scope {
            SyncScope::DpiSensor => self.dirty.dpi_sensor = true,
            SyncScope::LightPower => self.dirty.light_power = true,
            SyncScope::PollingRate => self.dirty.polling_rate = true,
            SyncScope::Keymap => self.dirty.keymap = true,
            SyncScope::All => {
                self.dirty.profile_slot = true;
                self.dirty.polling_rate = true;
                self.dirty.dpi_sensor = true;
                self.dirty.light_power = true;
                self.dirty.keymap = true;
            }
        }
        if persist_now {
            self.save_store_quiet();
        }
    }

    pub fn select_button_slot(&mut self, slot_index: usize) {
        self.selected_button_slot = slot_index;
        self.capture_shortcut = false;
        let current = self.store.active_profile().button_action(slot_index);
        match current {
            ButtonAction::Shortcut {
                modifiers,
                key_usage,
            } => {
                self.button_picker_tab = ButtonPickerTab::Shortcut;
                self.shortcut_mods = modifiers;
                self.shortcut_key = key_usage;
            }
            ButtonAction::Macro { .. } => {
                self.button_picker_tab = ButtonPickerTab::Macros;
            }
            ButtonAction::EasyAim { stage } => {
                self.button_picker_tab = ButtonPickerTab::DpiDevice;
                self.easy_aim_stage = stage.clamp(1, 6);
            }
            ButtonAction::DpiCycle
            | ButtonAction::DpiUp
            | ButtonAction::DpiDown
            | ButtonAction::ProfileCycle
            | ButtonAction::ProfileUp
            | ButtonAction::ProfileDown
            | ButtonAction::PollingRateCycle
            | ButtonAction::LedLoop
            | ButtonAction::ModeKey => {
                self.button_picker_tab = ButtonPickerTab::DpiDevice;
            }
            ButtonAction::MediaPlayer
            | ButtonAction::PreviousTrack
            | ButtonAction::NextTrack
            | ButtonAction::PlayPause
            | ButtonAction::MediaStop
            | ButtonAction::Mute
            | ButtonAction::VolumeUp
            | ButtonAction::VolumeDown
            | ButtonAction::Calculator
            | ButtonAction::Email
            | ButtonAction::BrowserFavorites
            | ButtonAction::BrowserForward
            | ButtonAction::BrowserBackward
            | ButtonAction::BrowserStop
            | ButtonAction::MyComputer
            | ButtonAction::BrowserRefresh
            | ButtonAction::BrowserHome
            | ButtonAction::BrowserSearch => {
                self.button_picker_tab = ButtonPickerTab::MediaOs;
            }
            _ => {
                self.button_picker_tab = ButtonPickerTab::Mouse;
            }
        }
    }

    pub fn assign_button_action(&mut self, slot_index: usize, action: ButtonAction) {
        let mut candidate = self.store.active_profile().clone();
        candidate.set_button_action(slot_index, action.clone());
        if candidate.left_click_count() == 0 {
            self.push_toast(
                tr(
                    self.lang(),
                    "Segurança: ao menos um botão deve manter Clique Esquerdo.",
                    "Safety check: at least one button must remain Left Click.",
                ),
                ToastKind::Error,
            );
            return;
        }
        self.record_undo_snapshot();
        *self.store.active_profile_mut() = candidate;
        self.mark_dirty(SyncScope::Keymap, true);
        if matches!(action, ButtonAction::Macro { .. }) {
            self.dirty.mark_macro_slot(slot_index);
        }
    }

    pub fn reset_button_to_default(&mut self, slot_index: usize) {
        let default_action = default_x6_buttons()
            .into_iter()
            .find(|b| usize::from(b.slot_index) == slot_index)
            .map(|b| b.action)
            .unwrap_or(ButtonAction::Disabled);
        self.assign_button_action(slot_index, default_action);
    }

    pub fn delete_macro(&mut self, macro_idx: usize) {
        if self.store.macros.len() <= 1 || macro_idx >= self.store.macros.len() {
            self.push_toast(
                tr(
                    self.lang(),
                    "Mantenha ao menos 1 macro na biblioteca.",
                    "Keep at least 1 macro in the library.",
                ),
                ToastKind::Warning,
            );
            return;
        }
        let deleted_slot = (macro_idx + 1) as u8;
        self.store.macros.remove(macro_idx);
        self.selected_macro_idx = macro_idx.min(self.store.macros.len().saturating_sub(1));
        self.macro_selected_step = None;

        let defaults = default_x6_buttons();
        let mut active_keymap_changed = false;
        let active_idx = self.store.active_profile_idx;

        for (p_idx, profile) in self.store.profiles.iter_mut().enumerate() {
            for btn in &mut profile.buttons {
                if let ButtonAction::Macro { slot } = btn.action {
                    if slot == deleted_slot {
                        btn.action = defaults
                            .iter()
                            .find(|d| d.slot_index == btn.slot_index)
                            .map(|d| d.action.clone())
                            .unwrap_or(ButtonAction::Disabled);
                        if p_idx == active_idx {
                            active_keymap_changed = true;
                        }
                    } else if slot > deleted_slot {
                        btn.action = ButtonAction::Macro { slot: slot - 1 };
                        if p_idx == active_idx {
                            active_keymap_changed = true;
                        }
                    }
                }
            }
        }

        if active_keymap_changed {
            self.mark_dirty(SyncScope::Keymap, true);
        } else {
            self.save_store_quiet();
        }
    }
}

impl Render for OpenSharkApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let workspace: AnyElement = match self.nav {
            NavSection::Dpi => self.render_dpi_view(window, cx).into_any_element(),
            NavSection::Buttons => self.render_buttons_view(window, cx).into_any_element(),
            NavSection::Lighting => self.render_lighting_view(window, cx).into_any_element(),
            NavSection::Macros => self.render_macros_view(window, cx).into_any_element(),
            NavSection::System => self.render_system_view(window, cx).into_any_element(),
            NavSection::Keyboard => self.render_keyboard_view(window, cx).into_any_element(),
            NavSection::Audio => self.render_audio_view(window, cx).into_any_element(),
        };

        let mut root = div()
            .id("openshark-root")
            .relative()
            .track_focus(&self.app_focus)
            .size_full()
            .flex()
            .flex_col()
            .bg(c_rgb(BG_APP))
            .text_color(c_rgb(TEXT_PRIMARY))
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _w, cx| {
                this.handle_key_down(ev, cx);
            }))
            .on_key_up(cx.listener(|this, ev: &KeyUpEvent, _w, cx| {
                this.handle_key_up(ev, cx);
            }))
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, w, cx| {
                if ev.pressed_button == Some(MouseButton::Left) {
                    if let Some(drag) = this.active_slider_drag.take() {
                        drag.update(ev.position.x, w, cx);
                        this.active_slider_drag = Some(drag);
                    }
                } else if let Some(drag) = this.active_slider_drag.take() {
                    drag.finish(w, cx);
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _: &MouseUpEvent, w, cx| {
                    if let Some(drag) = this.active_slider_drag.take() {
                        drag.finish(w, cx);
                    }
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _: &MouseUpEvent, w, cx| {
                    if let Some(drag) = this.active_slider_drag.take() {
                        drag.finish(w, cx);
                    }
                }),
            )
            .child(self.render_top_bar(window, cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .flex()
                    .child(self.render_nav_rail(window, cx))
                    .child(div().flex_1().min_w_0().h_full().child(workspace)),
            )
            .child(self.render_footer());

        if let Some(ref toast) = self.toast {
            root = root.child(render_toast_overlay(
                toast,
                cx.listener(|this, _, _, cx| {
                    this.toast = None;
                    cx.notify();
                }),
            ));
        }

        if let Some(modal_overlay) = self.render_active_modal(cx) {
            root = root.child(modal_overlay);
        }

        root
    }
}
