use std::sync::Arc;
use std::time::Instant;

use gpui::{FocusHandle, ScrollHandle, Task};

use crate::core::registry::DeviceRegistry;
use crate::core::spec::{DeviceKind, DeviceSpec};
use crate::drivers::pipewire_audio::PipeWireAudioState;
use crate::hid::HidConnectStatus;
use crate::hid::worker::{DirtyFlags, HidWorker};
use crate::model::history::UndoHistory;
use crate::model::x6_state::{AppStore, ChargingState, ConnectionMode, MacroDelayMode, X6Profile};
use crate::ui::components::slider::ActiveSliderDrag;
use crate::ui::components::text_input::TextInputState;
use crate::ui::components::toast::ToastState;
use crate::ui::panels::keyboard_view::KeyboardUiState;
use crate::ui::panels::macros::recorder::MacroRecorderState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavSection {
    Dpi,
    Buttons,
    Lighting,
    Macros,
    System,
    Keyboard,
    Audio,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonPickerTab {
    Mouse,
    DpiDevice,
    Shortcut,
    Macros,
    MediaOs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextPromptKind {
    NewProfile,
    RenameProfile,
    NewMacro,
    RenameMacro(usize),
}

#[derive(Debug, Clone)]
pub enum ActiveModal {
    None,
    TextPrompt {
        kind: TextPromptKind,
        input: TextInputState,
    },
    ConfirmFactoryReset,
    ConfirmDeleteProfile,
    ConfirmDeleteMacro(usize),
    DeviceSwitcher,
    UdevHelp {
        detail: String,
    },
    Diagnostics {
        report: String,
    },
}

#[derive(Debug, Clone)]
pub enum InlineEdit {
    None,
    DpiValue {
        stage_idx: usize,
        input: TextInputState,
    },
    MacroStepDelay {
        macro_idx: usize,
        step_idx: usize,
        input: TextInputState,
    },
    ShortcutSearch {
        input: TextInputState,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncScope {
    DpiSensor,
    LightPower,
    PollingRate,
    Keymap,
    All,
}

pub struct OpenSharkApp {
    pub nav: NavSection,
    pub store: AppStore,
    pub registry: Arc<DeviceRegistry>,
    pub active_spec: DeviceSpec,
    pub kb_state: KeyboardUiState,
    pub audio_state: PipeWireAudioState,
    pub(crate) audio_vol_gen: u64,
    pub compx_status: Option<String>,
    pub(crate) hid_worker: HidWorker,
    pub hid_status: HidConnectStatus,
    pub connection_mode: ConnectionMode,
    pub battery_percent: Option<u8>,
    pub charging_state: ChargingState,
    pub hid_busy: bool,
    pub dirty: DirtyFlags,

    // Undo/Redo & baseline snapshot for Discard Changes
    pub undo_history: UndoHistory<X6Profile>,
    pub synced_baseline: X6Profile,

    // Floating toast notification
    pub toast: Option<ToastState>,
    pub(crate) next_toast_id: u64,

    // Global window drag capture for sliders & inline text editors
    pub active_slider_drag: Option<ActiveSliderDrag>,
    pub inline_edit: InlineEdit,

    // Focus & scroll handles for visual scrollbars
    pub app_focus: FocusHandle,
    pub dpi_scroll: ScrollHandle,
    pub buttons_scroll: ScrollHandle,
    pub lighting_scroll: ScrollHandle,
    pub kb_scroll: ScrollHandle,
    pub sys_left_scroll: ScrollHandle,
    pub sys_right_scroll: ScrollHandle,
    pub device_switcher_scroll: ScrollHandle,
    pub diagnostics_scroll: ScrollHandle,
    pub device_switcher_filter: Option<DeviceKind>,
    pub show_dpi_color_picker: bool,
    pub show_advanced_sensor: bool,

    // Buttons view state
    pub selected_button_slot: usize,
    pub hovered_button_slot: Option<usize>,
    pub button_picker_tab: ButtonPickerTab,
    pub shortcut_mods: u8,
    pub shortcut_key: u8,
    pub shortcut_search_query: String,
    pub capture_shortcut: bool,
    pub easy_aim_stage: u8,

    // Macros studio state
    pub selected_macro_idx: usize,
    pub macro_target_button_slot: usize,
    pub macro_delay_mode: MacroDelayMode,
    pub macro_default_delay_ms: u32,
    pub macro_recorder: MacroRecorderState,
    pub macro_selected_step: Option<usize>,

    // Modal overlay & background HID event pump
    pub modal: ActiveModal,
    pub(crate) last_hid_connected_at: Option<Instant>,
    pub(crate) _poll_task: Task<()>,
}
