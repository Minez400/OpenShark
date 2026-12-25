use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::core::paths::config_file_path;
use crate::model::i18n::Language;
use crate::protocol::keycodes::{ActionWire, ButtonAction};

pub const X6_MIN_DPI: u16 = 50;
pub const X6_MAX_DPI: u16 = 26_000;
pub const X6_DPI_STEP: u16 = 50;
pub const X6_MAX_DPI_STAGES: usize = 6;
pub const X6_MIN_DEBOUNCE_MS: u8 = 4;
pub const X6_MAX_DEBOUNCE_MS: u8 = 50;
pub const X6_MAX_MACRO_STEPS: usize = 50;
pub const X6_MAX_MACROS: usize = 32;

/// Factory default DPI stages and LED colors for Beken HID v1 mice (Attack Shark X6).
pub const X6_FACTORY_DPI_STAGES: [(u16, [u8; 3]); X6_MAX_DPI_STAGES] = [
    (800, [255, 0, 0]),
    (1200, [0, 255, 0]),
    (1600, [0, 0, 255]),
    (3200, [255, 255, 0]),
    (5600, [0, 255, 255]),
    (26000, [255, 0, 255]),
];

/// Snaps any DPI value to the valid Attack Shark X6 range (`50..=26000`, step `50`).
pub fn snap_x6_dpi(dpi: u16) -> u16 {
    let clamped = dpi.clamp(X6_MIN_DPI, X6_MAX_DPI);
    let snapped = ((clamped + X6_DPI_STEP / 2) / X6_DPI_STEP) * X6_DPI_STEP;
    snapped.clamp(X6_MIN_DPI, X6_MAX_DPI)
}

/// Snaps key debounce time to valid Beken firmware range (`4..=50 ms`, step `2 ms`).
pub fn snap_key_response_ms(ms: u8) -> u8 {
    snap_debounce_ms(ms, X6_MIN_DEBOUNCE_MS, X6_MAX_DEBOUNCE_MS, 2)
}

/// Snaps switch debounce time to any peripheral's declared `(min..=max, step)` capability range.
pub fn snap_debounce_ms(ms: u8, min: u8, max: u8, step: u8) -> u8 {
    let max = max.max(min);
    let step = step.max(1);
    let clamped = ms.clamp(min, max);
    let offset = clamped.saturating_sub(min);
    let snapped = min.saturating_add(((offset + step / 2) / step) * step);
    snapped.clamp(min, max)
}

pub fn default_x6_dpi_stages() -> [DpiStage; X6_MAX_DPI_STAGES] {
    X6_FACTORY_DPI_STAGES.map(|(dpi, color)| DpiStage {
        dpi,
        color,
        enabled: true,
    })
}

/// Physical buttons exposed on the Attack Shark X6.
/// Slot indices correspond to the 18-slot keymap array in HID Report 0x08.
pub const X6_PHYSICAL_BUTTON_SLOTS: [(usize, &str, &str); 7] = [
    (0, "Botão Esquerdo", "Left Click"),
    (1, "Botão Direito", "Right Click"),
    (2, "Botão do Meio", "Middle Click"),
    (6, "Avançar (Lateral)", "Forward (Side)"),
    (7, "Voltar (Lateral)", "Backward (Side)"),
    (4, "DPI +", "DPI +"),
    (5, "DPI -", "DPI -"),
];

pub fn physical_button_label(slot_index: usize, lang: Language) -> &'static str {
    X6_PHYSICAL_BUTTON_SLOTS
        .iter()
        .find(|(idx, _, _)| *idx == slot_index)
        .map(|(_, pt, en)| match lang {
            Language::PtBr => *pt,
            Language::En => *en,
        })
        .unwrap_or("Button")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConnectionMode {
    Disconnected,
    WiredUsb,
    Wireless24G,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChargingState {
    Unknown,
    Discharging,
    Charging,
    Full,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PollingRate {
    Hz125 = 8,
    Hz250 = 4,
    Hz500 = 2,
    Hz1000 = 1,
    Hz2000 = 0x10,
    Hz4000 = 0x20,
    Hz8000 = 0x40,
}

impl PollingRate {
    pub const ALL: [PollingRate; 4] = [
        PollingRate::Hz125,
        PollingRate::Hz250,
        PollingRate::Hz500,
        PollingRate::Hz1000,
    ];

    pub fn hz(self) -> u16 {
        match self {
            PollingRate::Hz125 => 125,
            PollingRate::Hz250 => 250,
            PollingRate::Hz500 => 500,
            PollingRate::Hz1000 => 1000,
            PollingRate::Hz2000 => 2000,
            PollingRate::Hz4000 => 4000,
            PollingRate::Hz8000 => 8000,
        }
    }

    pub fn wire_value(self) -> u8 {
        match self {
            PollingRate::Hz125 => 8,
            PollingRate::Hz250 => 4,
            PollingRate::Hz500 => 2,
            PollingRate::Hz1000
            | PollingRate::Hz2000
            | PollingRate::Hz4000
            | PollingRate::Hz8000 => 1,
        }
    }

    pub fn compx_wire_value(self) -> u8 {
        self as u8
    }

    pub fn from_wire(v: u8) -> Self {
        match v {
            8 => PollingRate::Hz125,
            4 => PollingRate::Hz250,
            2 => PollingRate::Hz500,
            0x10 => PollingRate::Hz2000,
            0x20 => PollingRate::Hz4000,
            0x40 => PollingRate::Hz8000,
            _ => PollingRate::Hz1000,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LodDistance {
    Mm07 = 2,
    Mm1 = 0,
    Mm2 = 1,
}

impl LodDistance {
    pub fn from_wire(v: u8) -> Self {
        match v {
            1 => LodDistance::Mm2,
            2 => LodDistance::Mm07,
            _ => LodDistance::Mm1,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            LodDistance::Mm07 => "0.7 mm",
            LodDistance::Mm1 => "1 mm",
            LodDistance::Mm2 => "2 mm",
        }
    }
}

/// Beken HID v1 lighting modes (Report `0x05`, `buf[3] >> 4`; see `docs/protocols/beken-hid-v1.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LightMode {
    Off = 0,
    Static = 1,
    Breathing = 2,
    #[serde(alias = "SingleColorCycle")]
    Neon = 3,
    #[serde(
        alias = "RainbowCycle",
        alias = "ColorFlow",
        alias = "Marquee",
        alias = "Apm"
    )]
    ColorBreathing = 4,
    StaticDpi = 5,
    BreathingDpi = 6,
}

impl LightMode {
    pub fn wire_value(self) -> u8 {
        self as u8
    }

    pub fn from_wire(v: u8) -> Self {
        match v {
            0 => LightMode::Off,
            1 => LightMode::Static,
            2 => LightMode::Breathing,
            3 => LightMode::Neon,
            4 => LightMode::ColorBreathing,
            5 => LightMode::StaticDpi,
            6 => LightMode::BreathingDpi,
            _ => LightMode::Off,
        }
    }

    pub fn supports_color(self) -> bool {
        matches!(self, LightMode::Static | LightMode::Breathing)
    }

    pub fn supports_speed(self) -> bool {
        matches!(
            self,
            LightMode::Breathing
                | LightMode::Neon
                | LightMode::ColorBreathing
                | LightMode::BreathingDpi
        )
    }

    pub fn supports_brightness(self) -> bool {
        matches!(self, LightMode::Static)
    }

    pub fn label(self, lang: Language) -> &'static str {
        match (self, lang) {
            (LightMode::Off, Language::PtBr) => "Desligado",
            (LightMode::Off, Language::En) => "LED Off",
            (LightMode::Static, Language::PtBr) => "Estático",
            (LightMode::Static, Language::En) => "Static",
            (LightMode::Breathing, Language::PtBr) => "Respiração",
            (LightMode::Breathing, Language::En) => "Breathing",
            (LightMode::Neon, Language::PtBr) => "Neon",
            (LightMode::Neon, Language::En) => "Neon",
            (LightMode::ColorBreathing, Language::PtBr) => "Respiração Colorida",
            (LightMode::ColorBreathing, Language::En) => "Color Breathing",
            (LightMode::StaticDpi, Language::PtBr) => "DPI Estático",
            (LightMode::StaticDpi, Language::En) => "Static DPI",
            (LightMode::BreathingDpi, Language::PtBr) => "DPI Respiração",
            (LightMode::BreathingDpi, Language::En) => "Breathing DPI",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DpiStage {
    pub dpi: u16,
    pub color: [u8; 3],
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SensorSettings {
    pub lod: LodDistance,
    pub ripple_control: bool,
    pub angle_snap: bool,
    pub motion_sync: bool,
    /// Key response / debounce time in ms (4..=50, step 2).
    pub key_response_ms: u8,
}

impl Default for SensorSettings {
    fn default() -> Self {
        Self {
            lod: LodDistance::Mm1,
            ripple_control: false,
            angle_snap: false,
            motion_sync: false,
            key_response_ms: 8,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LightSettings {
    pub mode: LightMode,
    /// 1..=8
    pub brightness: u8,
    /// 1..=8
    pub speed: u8,
    pub color: [u8; 3],
    /// 1=Normal, 2=Breath/Custom, 3=Always
    pub dpi_indication_type: u8,
}

impl Default for LightSettings {
    fn default() -> Self {
        Self {
            mode: LightMode::StaticDpi,
            brightness: 8,
            speed: 6,
            color: [0x00, 0xFF, 0x00],
            dpi_indication_type: 2,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PowerSettings {
    /// Level 1 sleep (LED off / idle) in minutes (1..=60).
    pub light_off_minutes: u8,
    /// Deep sleep timer in minutes (1..=60).
    pub deep_sleep_minutes: u8,
}

impl Default for PowerSettings {
    fn default() -> Self {
        Self {
            light_off_minutes: 1,
            deep_sleep_minutes: 10,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ButtonSlot {
    pub slot_index: u8,
    pub action: ButtonAction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MacroPlaybackMode {
    RepeatCount = 0,
    StopOnAnyKey = 1,
    HoldToPlay = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MacroDelayMode {
    RecordActual,
    DefaultFixed,
    MinDelay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MacroInputSource {
    Keyboard,
    MouseButton,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MacroActionKind {
    KeyDown,
    KeyUp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacroStep {
    pub source: MacroInputSource,
    pub kind: MacroActionKind,
    /// For Keyboard: USB HID Usage ID (0x04..=0xE7). For MouseButton: 0=Left,1=Right,2=Middle,3=Back,4=Forward.
    pub code: u8,
    pub label: String,
    /// Delay after/before step in milliseconds (10..=52270).
    pub delay_ms: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacroDef {
    pub id: String,
    pub name: String,
    pub playback_mode: MacroPlaybackMode,
    pub repeat_count: u8,
    pub steps: Vec<MacroStep>,
}

impl Default for MacroDef {
    fn default() -> Self {
        Self {
            id: "macro-1".to_string(),
            name: "Macro 1".to_string(),
            playback_mode: MacroPlaybackMode::RepeatCount,
            repeat_count: 1,
            steps: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct X6Profile {
    pub name: String,
    pub onboard_slot: u8,
    pub dpi_stages: [DpiStage; X6_MAX_DPI_STAGES],
    pub dpi_count: u8,
    pub active_dpi_index: u8,
    pub polling_rate: PollingRate,
    pub sensor: SensorSettings,
    pub light: LightSettings,
    pub power: PowerSettings,
    pub buttons: Vec<ButtonSlot>,
}

impl Default for X6Profile {
    fn default() -> Self {
        Self {
            name: "Perfil 1".to_string(),
            onboard_slot: 1,
            dpi_stages: default_x6_dpi_stages(),
            dpi_count: X6_MAX_DPI_STAGES as u8,
            active_dpi_index: 1,
            polling_rate: PollingRate::Hz1000,
            sensor: SensorSettings::default(),
            light: LightSettings::default(),
            power: PowerSettings::default(),
            buttons: default_x6_buttons(),
        }
    }
}

impl X6Profile {
    pub fn button_action(&self, slot_index: usize) -> ButtonAction {
        self.buttons
            .iter()
            .find(|b| b.slot_index as usize == slot_index)
            .map(|b| b.action.clone())
            .unwrap_or(ButtonAction::Disabled)
    }

    pub fn set_button_action(&mut self, slot_index: usize, action: ButtonAction) {
        if let Some(slot) = self
            .buttons
            .iter_mut()
            .find(|b| b.slot_index as usize == slot_index)
        {
            slot.action = action;
        } else {
            self.buttons.push(ButtonSlot {
                slot_index: slot_index as u8,
                action,
            });
        }
    }

    pub fn left_click_count(&self) -> usize {
        X6_PHYSICAL_BUTTON_SLOTS
            .iter()
            .filter(|(idx, _, _)| matches!(self.button_action(*idx), ButtonAction::LeftClick))
            .count()
    }

    /// Repairs out-of-range or missing fields after loading/importing JSON profiles.
    pub fn sanitize(&mut self) {
        if self.name.trim().is_empty() {
            self.name = "Perfil 1".to_string();
        }
        self.onboard_slot = self.onboard_slot.clamp(1, 5);
        self.dpi_count = self.dpi_count.clamp(1, X6_MAX_DPI_STAGES as u8);
        self.active_dpi_index = self.active_dpi_index.min(self.dpi_count.saturating_sub(1));
        for (i, st) in self.dpi_stages.iter_mut().enumerate() {
            st.dpi = st.dpi.clamp(50, 42_000);
            st.enabled = (i as u8) < self.dpi_count;
        }
        self.light.brightness = self.light.brightness.clamp(1, 8);
        self.light.speed = self.light.speed.clamp(1, 8);
        self.light.dpi_indication_type = self.light.dpi_indication_type.clamp(1, 3);
        self.power.light_off_minutes = self.power.light_off_minutes.clamp(1, 60);
        self.power.deep_sleep_minutes = self.power.deep_sleep_minutes.clamp(1, 60);
        self.sensor.key_response_ms = self.sensor.key_response_ms.min(50);

        if self.buttons.len() < 18 {
            let defaults = default_x6_buttons();
            for def in defaults {
                if !self.buttons.iter().any(|b| b.slot_index == def.slot_index) {
                    self.buttons.push(def);
                }
            }
            self.buttons.sort_by_key(|b| b.slot_index);
        }
        if self.left_click_count() == 0 {
            self.set_button_action(0, ButtonAction::LeftClick);
        }
    }
}

pub fn default_x6_buttons() -> Vec<ButtonSlot> {
    // Default 18-slot keymap layout per `docs/protocols/beken-hid-v1.md` (Report 0x08)
    let default_wires: [(u8, ActionWire); 18] = [
        (0, ActionWire::simple(2)),  // Left Click
        (1, ActionWire::simple(3)),  // Right Click
        (2, ActionWire::simple(4)),  // Middle Click
        (3, ActionWire::simple(13)), // DPI Cycle
        (4, ActionWire::simple(14)), // DPI +
        (5, ActionWire::simple(15)), // DPI -
        (6, ActionWire::simple(6)),  // Forward (Side Upper)
        (7, ActionWire::simple(5)),  // Backward (Side Lower)
        (8, ActionWire::simple(60)), // Mode Key
        (9, ActionWire::simple(1)),
        (10, ActionWire::simple(1)),
        (11, ActionWire::simple(1)),
        (12, ActionWire::simple(1)),
        (13, ActionWire::simple(1)),
        (14, ActionWire::simple(1)),
        (15, ActionWire::simple(1)),
        (16, ActionWire::simple(10)), // Scroll Down
        (17, ActionWire::simple(9)),  // Scroll Up
    ];
    default_wires
        .into_iter()
        .map(|(slot_index, wire)| ButtonSlot {
            slot_index,
            action: ButtonAction::from_wire(wire),
        })
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceProfileBucket {
    pub active_profile_idx: usize,
    pub profiles: Vec<X6Profile>,
}

impl Default for DeviceProfileBucket {
    fn default() -> Self {
        Self {
            active_profile_idx: 0,
            profiles: vec![X6Profile::default()],
        }
    }
}

fn default_active_device_id() -> String {
    "attack-shark-x6".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppStore {
    pub language: Language,
    pub active_profile_idx: usize,
    pub profiles: Vec<X6Profile>,
    pub macros: Vec<MacroDef>,
    /// v2 schema: per-device profile isolation (backward-compatible with v1 configs).
    #[serde(default = "default_active_device_id")]
    pub active_device_id: String,
    #[serde(default)]
    pub device_profiles: BTreeMap<String, DeviceProfileBucket>,
}

impl Default for AppStore {
    fn default() -> Self {
        Self {
            language: Language::PtBr,
            active_profile_idx: 0,
            profiles: vec![X6Profile::default()],
            macros: vec![MacroDef::default()],
            active_device_id: default_active_device_id(),
            device_profiles: BTreeMap::new(),
        }
    }
}

impl AppStore {
    pub fn config_path() -> PathBuf {
        config_file_path()
    }

    pub fn from_json_str(raw: &str) -> Result<Self, String> {
        let mut store =
            serde_json::from_str::<AppStore>(raw).map_err(|e| format!("parse config: {e}"))?;
        store.normalize();
        Ok(store)
    }

    fn normalize(&mut self) {
        if self.active_device_id.trim().is_empty() {
            self.active_device_id = default_active_device_id();
        }
        if self.profiles.is_empty() {
            self.profiles.push(X6Profile::default());
        }
        for p in &mut self.profiles {
            p.sanitize();
        }
        for bucket in self.device_profiles.values_mut() {
            if bucket.profiles.is_empty() {
                bucket.profiles.push(X6Profile::default());
            }
            for p in &mut bucket.profiles {
                p.sanitize();
            }
            if bucket.active_profile_idx >= bucket.profiles.len() {
                bucket.active_profile_idx = 0;
            }
        }
        if self.macros.is_empty() {
            self.macros.push(MacroDef::default());
        }
        if self.active_profile_idx >= self.profiles.len() {
            self.active_profile_idx = 0;
        }
        // Ensure active device bucket is synchronized with top-level `profiles`.
        self.device_profiles
            .entry(self.active_device_id.clone())
            .or_insert_with(|| DeviceProfileBucket {
                active_profile_idx: self.active_profile_idx,
                profiles: self.profiles.clone(),
            });
    }

    /// Switches active device profile bucket, preserving the previous device's profiles in `device_profiles`.
    pub fn switch_active_device(&mut self, next_device_id: &str) {
        if next_device_id.is_empty() || self.active_device_id == next_device_id {
            return;
        }
        // Snapshot current device profiles before switching.
        self.device_profiles.insert(
            self.active_device_id.clone(),
            DeviceProfileBucket {
                active_profile_idx: self
                    .active_profile_idx
                    .min(self.profiles.len().saturating_sub(1)),
                profiles: self.profiles.clone(),
            },
        );
        self.active_device_id = next_device_id.to_string();
        let bucket = self
            .device_profiles
            .entry(self.active_device_id.clone())
            .or_default();
        if bucket.profiles.is_empty() {
            bucket.profiles.push(X6Profile::default());
        }
        self.profiles = bucket.profiles.clone();
        self.active_profile_idx = bucket
            .active_profile_idx
            .min(self.profiles.len().saturating_sub(1));
    }

    pub fn load_or_default() -> Self {
        let path = Self::config_path();
        if let Ok(raw) = fs::read_to_string(&path)
            && let Ok(store) = Self::from_json_str(&raw)
        {
            return store;
        }
        Self::default()
    }

    pub fn save(&self) -> Result<(), String> {
        let mut to_save = self.clone();
        to_save.device_profiles.insert(
            to_save.active_device_id.clone(),
            DeviceProfileBucket {
                active_profile_idx: to_save
                    .active_profile_idx
                    .min(to_save.profiles.len().saturating_sub(1)),
                profiles: to_save.profiles.clone(),
            },
        );

        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("create config dir: {e}"))?;
        }
        let json =
            serde_json::to_string_pretty(&to_save).map_err(|e| format!("serialize config: {e}"))?;
        // Atomic write via temporary sibling file to avoid truncated/zeroed configs on power loss.
        let tmp_path = path.with_extension("json.tmp");
        fs::write(&tmp_path, json).map_err(|e| format!("write temp config: {e}"))?;
        fs::rename(&tmp_path, &path).map_err(|e| format!("commit config: {e}"))
    }

    pub fn active_profile(&self) -> &X6Profile {
        &self.profiles[self.active_profile_idx.min(self.profiles.len() - 1)]
    }

    pub fn active_profile_mut(&mut self) -> &mut X6Profile {
        let idx = self.active_profile_idx.min(self.profiles.len() - 1);
        &mut self.profiles[idx]
    }
}

pub fn export_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let json = serde_json::to_string_pretty(value).map_err(|e| format!("serialize: {e}"))?;
    fs::write(path, json).map_err(|e| format!("write {}: {e}", path.display()))
}

pub fn import_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, String> {
    let raw = fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    serde_json::from_str(&raw).map_err(|e| format!("parse {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_v1_config_and_isolates_per_device_profiles() {
        let v1 = AppStore::default();
        // Simulate legacy v1 JSON lacking `active_device_id` and `device_profiles`
        let v1_json = serde_json::json!({
            "language": "En",
            "active_profile_idx": 0,
            "profiles": [v1.profiles[0]],
            "macros": v1.macros,
        })
        .to_string();

        let mut store = AppStore::from_json_str(&v1_json).unwrap();
        assert_eq!(store.language, Language::En);
        assert_eq!(store.active_device_id, "attack-shark-x6");
        store.active_profile_mut().name = "X6 FPS".into();
        store.active_profile_mut().dpi_stages[0].dpi = 400;

        // Switch to Attack Shark R2: should get its own isolated profile list
        store.switch_active_device("attack-shark-r2");
        assert_eq!(store.active_device_id, "attack-shark-r2");
        assert_ne!(store.active_profile().name, "X6 FPS");
        store.active_profile_mut().name = "R2 8K".into();
        store.active_profile_mut().polling_rate = PollingRate::Hz8000;

        // Switch back to X6: original profile intact
        store.switch_active_device("attack-shark-x6");
        assert_eq!(store.active_profile().name, "X6 FPS");
        assert_eq!(store.active_profile().dpi_stages[0].dpi, 400);

        // Switch back to R2: R2 profile intact
        store.switch_active_device("attack-shark-r2");
        assert_eq!(store.active_profile().name, "R2 8K");
        assert_eq!(store.active_profile().polling_rate, PollingRate::Hz8000);
    }
}
