use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
    name = "openshark",
    version,
    about = "OpenShark — Clean-room driver & configurator for gaming peripherals"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Launch the GPUI desktop configurator (default when no subcommand is passed)
    Gui,
    /// List supported peripherals from the registry and highlight connected hardware
    List,
    /// Probe HID interfaces (VID:PID, interface, usage page) for Clean Room discovery
    Probe {
        /// Show every HID interface (default filters vendor/config & registered devices)
        #[arg(long)]
        all: bool,
    },
    /// Show connected peripheral hardware status
    Status,
    /// Read current configuration from the mouse
    Read {
        /// Output profile as pretty JSON
        #[arg(long)]
        json: bool,
    },
    /// Configure DPI stages, active stage, stage count, or stage LED color
    SetDpi(SetDpiArgs),
    /// Set USB/2.4G polling rate (125, 250, 500, or 1000 Hz)
    SetRate {
        /// Polling rate in Hz (125, 250, 500, 1000)
        hz: u16,
    },
    /// Configure sensor tuning (LOD, debounce, Ripple, Angle Snap, Motion Sync)
    SetSensor(SetSensorArgs),
    /// Configure lighting effect, brightness, speed, and color
    SetLight(SetLightArgs),
    /// Configure wireless sleep timers (in minutes)
    SetSleep(SetSleepArgs),
    /// Remap a physical button slot (`left`, `right`, `middle`, `forward`, `backward`, `dpi+`, `dpi-`, or slot 0..17)
    SetButton { button: String, action: String },
    /// Manage onboard profiles and JSON import/export
    Profile {
        #[command(subcommand)]
        action: ProfileCommand,
    },
    /// Control CompX 4K/8K gaming mice (Attack Shark X3 Pro, R2, R3, VXE R1 Pro, Ajazz AJ159 Pro)
    Compx {
        #[command(subcommand)]
        action: CompXCommand,
    },
    /// Control open QMK/VIA keyboards (Usage Page 0xFF60)
    Keyboard {
        #[command(subcommand)]
        action: KeyboardCommand,
    },
    /// Control Linux PipeWire headsets, outputs, and microphones
    Audio {
        #[command(subcommand)]
        action: AudioCommand,
    },
    /// Print Linux udev rules and installation instructions
    UdevRules,
}

#[derive(Args, Debug)]
pub struct SetDpiArgs {
    #[arg(long, value_parser = clap::value_parser!(u8).range(1..=6))]
    pub stage: Option<u8>,
    #[arg(long, value_parser = clap::value_parser!(u16).range(50..=26000))]
    pub dpi: Option<u16>,
    #[arg(long)]
    pub color: Option<String>,
    #[arg(long, value_parser = clap::value_parser!(u8).range(1..=6))]
    pub active: Option<u8>,
    #[arg(long, value_parser = clap::value_parser!(u8).range(1..=6))]
    pub count: Option<u8>,
}

#[derive(Args, Debug)]
pub struct SetSensorArgs {
    #[arg(long, value_parser = clap::value_parser!(u8).range(1..=2))]
    pub lod: Option<u8>,
    #[arg(long, value_parser = clap::value_parser!(u8).range(4..=50))]
    pub debounce: Option<u8>,
    #[arg(long)]
    pub ripple: Option<bool>,
    #[arg(long)]
    pub angle_snap: Option<bool>,
    #[arg(long)]
    pub motion_sync: Option<bool>,
}

#[derive(Args, Debug)]
pub struct SetLightArgs {
    #[arg(long)]
    pub mode: Option<String>,
    #[arg(long, value_parser = clap::value_parser!(u8).range(1..=8))]
    pub brightness: Option<u8>,
    #[arg(long, value_parser = clap::value_parser!(u8).range(1..=8))]
    pub speed: Option<u8>,
    #[arg(long)]
    pub color: Option<String>,
    #[arg(long, value_parser = clap::value_parser!(u8).range(1..=3))]
    pub dpi_indicator: Option<u8>,
}

#[derive(Args, Debug)]
pub struct SetSleepArgs {
    #[arg(long, value_parser = clap::value_parser!(u8).range(1..=60))]
    pub light_off: Option<u8>,
    #[arg(long, value_parser = clap::value_parser!(u8).range(1..=60))]
    pub deep_sleep: Option<u8>,
}

#[derive(Subcommand, Debug)]
pub enum ProfileCommand {
    Switch {
        #[arg(value_parser = clap::value_parser!(u8).range(1..=5))]
        slot: u8,
    },
    Export {
        path: PathBuf,
    },
    Import {
        path: PathBuf,
    },
    Reset {
        #[arg(value_parser = clap::value_parser!(u8).range(1..=5))]
        slot: Option<u8>,
    },
}

#[derive(Subcommand, Debug)]
pub enum CompXCommand {
    Status,
    SetRate {
        hz: u16,
    },
    SetLod {
        #[arg(value_parser = clap::value_parser!(u8).range(0..=2))]
        code: u8,
    },
    SetDebounce {
        #[arg(value_parser = clap::value_parser!(u8).range(0..=30))]
        ms: u8,
    },
    SetSensor {
        #[arg(long, default_value_t = false)]
        motion_sync: bool,
        #[arg(long, default_value_t = false)]
        angle_snap: bool,
        #[arg(long, default_value_t = false)]
        ripple: bool,
    },
}

#[derive(Subcommand, Debug)]
pub enum KeyboardCommand {
    Status,
    GetKey {
        layer: u8,
        row: u8,
        col: u8,
    },
    SetKey {
        layer: u8,
        row: u8,
        col: u8,
        keycode: String,
    },
    Rgb {
        #[arg(long)]
        brightness: Option<u8>,
        #[arg(long)]
        effect: Option<u8>,
        #[arg(long)]
        speed: Option<u8>,
        #[arg(long)]
        color: Option<String>,
    },
}

#[derive(Subcommand, Debug)]
pub enum AudioCommand {
    Status,
    Volume { id: u32, percent: u16 },
    Mute { id: u32 },
    Default { id: u32 },
}
