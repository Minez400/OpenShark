use serde::Deserialize;

use crate::model::x6_state::{ConnectionMode, LightMode, PollingRate};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceKind {
    Mouse,
    Keyboard,
    Headset,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum DeviceSilhouette {
    #[default]
    SymmetricalCompact,
    SymmetricalMid,
    SymmetricalHump,
    SymmetricalFlat,
    ErgonomicRight,
    ErgonomicLong,
    MagnesiumDiamond,
    MagnesiumLattice,
    GenericMouse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum TopDpiLayout {
    #[default]
    DualTop,
    SingleTop,
    BottomOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum DriverFamily {
    #[serde(rename = "beken-hid-v1")]
    BekenHidV1,
    #[serde(rename = "beken-hid-v2")]
    BekenHidV2,
    #[serde(rename = "compx-hid")]
    CompXHid,
    #[serde(rename = "controlhub-8k")]
    ControlHub8k,
    #[serde(rename = "nordic-qmk-mouse")]
    NordicQmkMouse,
    #[serde(rename = "xvalley-8k")]
    XValley8k,
    #[serde(rename = "via-keyboard")]
    ViaKeyboard,
    #[serde(rename = "hall-effect-keyboard")]
    HallEffectKeyboard,
    #[serde(rename = "pipewire-audio")]
    PipeWireAudio,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum KeyboardLayout {
    #[serde(rename = "ansi-60")]
    Ansi60,
    #[serde(rename = "ansi-65")]
    Ansi65,
    #[serde(rename = "ansi-75")]
    Ansi75,
    #[serde(rename = "tkl-80")]
    Tkl80,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum UsbMode {
    #[serde(rename = "wired_usb")]
    WiredUsb,
    #[serde(rename = "wireless_24g")]
    Wireless24g,
    #[serde(rename = "dongle_8k")]
    Dongle8k,
}

impl UsbMode {
    pub fn to_connection_mode(self) -> ConnectionMode {
        match self {
            UsbMode::WiredUsb => ConnectionMode::WiredUsb,
            UsbMode::Wireless24g | UsbMode::Dongle8k => ConnectionMode::Wireless24G,
        }
    }

    pub fn is_wired(self) -> bool {
        matches!(self, UsbMode::WiredUsb)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct UsbMatch {
    pub vid: u16,
    pub pid: u16,
    pub mode: UsbMode,
    pub runtime_device_id: Option<u8>,
    #[serde(default = "default_usage_page_comm")]
    pub usage_page_comm: u16,
    #[serde(default = "default_usage_page_listener")]
    pub usage_page_listener: u16,
}

fn default_usage_page_comm() -> u16 {
    0x000B
}

fn default_usage_page_listener() -> u16 {
    0x000A
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct DeviceCapabilities {
    #[serde(default = "default_dpi_min")]
    pub dpi_min: u16,
    #[serde(default = "default_dpi_max")]
    pub dpi_max: u16,
    #[serde(default = "default_dpi_step")]
    pub dpi_step: u16,
    #[serde(default = "default_dpi_stages")]
    pub dpi_stages: u8,
    #[serde(default = "default_polling_rates")]
    pub polling_rates: Vec<u16>,
    #[serde(default = "default_onboard_profiles")]
    pub onboard_profiles: u8,
    #[serde(default = "default_lod_mm")]
    pub lod_mm: Vec<u8>,
    #[serde(default = "default_debounce_min")]
    pub debounce_min_ms: u8,
    #[serde(default = "default_debounce_max")]
    pub debounce_max_ms: u8,
    #[serde(default = "default_debounce_step")]
    pub debounce_step_ms: u8,
    #[serde(default = "default_true")]
    pub has_ripple_control: bool,
    #[serde(default = "default_true")]
    pub has_angle_snap: bool,
    #[serde(default = "default_true")]
    pub has_motion_sync: bool,
    #[serde(default)]
    pub has_competitive_mode: bool,
    #[serde(default = "default_true")]
    pub has_dpi_indicator: bool,
    #[serde(default)]
    pub light_modes: Vec<String>,
    #[serde(default)]
    pub physical_button_slots: Vec<usize>,
    #[serde(default)]
    pub keyboard_layout: Option<KeyboardLayout>,
    #[serde(default = "default_keyboard_layers")]
    pub keyboard_layers: u8,
    #[serde(default)]
    pub has_hall_effect: bool,
    #[serde(default)]
    pub has_pipewire_audio: bool,
}

fn default_dpi_min() -> u16 {
    50
}
fn default_dpi_max() -> u16 {
    26_000
}
fn default_dpi_step() -> u16 {
    50
}
fn default_dpi_stages() -> u8 {
    6
}
fn default_polling_rates() -> Vec<u16> {
    vec![125, 250, 500, 1000]
}
fn default_onboard_profiles() -> u8 {
    5
}
fn default_lod_mm() -> Vec<u8> {
    vec![1, 2]
}
fn default_debounce_min() -> u8 {
    4
}
fn default_debounce_max() -> u8 {
    50
}
fn default_debounce_step() -> u8 {
    2
}
fn default_true() -> bool {
    true
}
fn default_keyboard_layers() -> u8 {
    4
}

impl DeviceCapabilities {
    pub fn supported_polling_rates(&self) -> Vec<PollingRate> {
        let mut rates: Vec<PollingRate> = self
            .polling_rates
            .iter()
            .filter_map(|&hz| match hz {
                125 => Some(PollingRate::Hz125),
                250 => Some(PollingRate::Hz250),
                500 => Some(PollingRate::Hz500),
                1000 => Some(PollingRate::Hz1000),
                2000 => Some(PollingRate::Hz2000),
                4000 => Some(PollingRate::Hz4000),
                8000 => Some(PollingRate::Hz8000),
                _ => None,
            })
            .collect();
        if rates.is_empty() {
            rates = PollingRate::ALL.to_vec();
        }
        rates
    }

    pub fn supported_light_modes(&self) -> Vec<LightMode> {
        self.light_modes
            .iter()
            .filter_map(|name| match name.as_str() {
                "off" => Some(LightMode::Off),
                "static" => Some(LightMode::Static),
                "breathing" => Some(LightMode::Breathing),
                "neon" => Some(LightMode::Neon),
                "color_breathing" => Some(LightMode::ColorBreathing),
                "static_dpi" => Some(LightMode::StaticDpi),
                "breathing_dpi" => Some(LightMode::BreathingDpi),
                _ => None,
            })
            .collect()
    }

    pub fn has_lighting(&self) -> bool {
        !self.supported_light_modes().is_empty() || self.has_dpi_indicator
    }

    pub fn supports_lod_mm(&self, mm: u8) -> bool {
        self.lod_mm.contains(&mm)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct DeviceSpec {
    pub id: String,
    pub vendor: String,
    pub model: String,
    pub kind: DeviceKind,
    pub driver: DriverFamily,
    #[serde(default)]
    pub silhouette: DeviceSilhouette,
    #[serde(default)]
    pub top_dpi_layout: TopDpiLayout,
    pub usb: Vec<UsbMatch>,
    pub capabilities: DeviceCapabilities,
}

impl DeviceSpec {
    pub fn display_name(&self) -> String {
        format!("{} {}", self.vendor, self.model)
    }
}
