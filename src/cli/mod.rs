pub mod args;
mod audio;
mod compx;
mod keyboard;
mod mouse;
pub mod parsers;

pub use args::{Cli, Command};

use crate::core::registry::DeviceRegistry;
use crate::core::spec::{DeviceKind, DriverFamily};
use crate::drivers::pipewire_audio::query_pipewire_audio;
use crate::drivers::via_keyboard::ViaKeyboardDriver;
use crate::hid::HidTransport;

pub fn generated_udev_rules() -> String {
    DeviceRegistry::load().generate_udev_rules()
}

pub enum CliRunOutcome {
    LaunchGui,
    Handled(Result<(), String>),
}

pub fn dispatch(cli: Cli) -> CliRunOutcome {
    let Some(cmd) = cli.command else {
        return CliRunOutcome::LaunchGui;
    };
    if matches!(cmd, Command::Gui) {
        return CliRunOutcome::LaunchGui;
    }
    CliRunOutcome::Handled(execute_command(cmd))
}

fn run_list() -> Result<(), String> {
    let registry = DeviceRegistry::load();
    let probed = HidTransport::probe_all_hid_with_registry(&registry).unwrap_or_default();
    let connected_beken_id = match HidTransport::connect_with_registry(&registry) {
        (Some(dev), _) => Some(dev.info.spec.id),
        _ => None,
    };
    let via_kbs = ViaKeyboardDriver::discover_devices();
    let audio = query_pipewire_audio();
    println!("Registered peripherals ({}):", registry.all_specs().len());
    for spec in registry.all_specs() {
        let connected = match spec.kind {
            DeviceKind::Headset => audio.available && !audio.sinks.is_empty(),
            DeviceKind::Keyboard => {
                if spec.id == "qmk-via-generic" {
                    !via_kbs.is_empty()
                } else {
                    via_kbs
                        .iter()
                        .any(|kb| spec.usb.iter().any(|u| u.vid == kb.vid && u.pid == kb.pid))
                        || probed
                            .iter()
                            .any(|p| p.matched_spec_id.as_deref() == Some(spec.id.as_str()))
                }
            }
            DeviceKind::Mouse
                if matches!(
                    spec.driver,
                    DriverFamily::BekenHidV1 | DriverFamily::BekenHidV2
                ) && connected_beken_id.is_some() =>
            {
                connected_beken_id.as_deref() == Some(spec.id.as_str())
            }
            _ => probed
                .iter()
                .any(|p| p.matched_spec_id.as_deref() == Some(spec.id.as_str())),
        };
        let marker = if connected { "*" } else { " " };
        let usb_ids: Vec<String> = if spec.usb.is_empty() {
            vec!["auto-discover".to_string()]
        } else {
            spec.usb
                .iter()
                .map(|u| format!("{:04X}:{:04X} ({:?})", u.vid, u.pid, u.mode))
                .collect()
        };
        println!(
            " {marker} {:<22} {:<24} [{:?} · {:?}]  {}",
            spec.id,
            spec.display_name(),
            spec.kind,
            spec.driver,
            usb_ids.join(", ")
        );
    }
    if !via_kbs.is_empty() {
        println!("\nConnected QMK/VIA Keyboards ({}):", via_kbs.len());
        for kb in &via_kbs {
            println!(
                " * {:04X}:{:04X}  {} {} ({})",
                kb.vid, kb.pid, kb.manufacturer, kb.product, kb.path
            );
        }
    }
    if audio.available && (!audio.sinks.is_empty() || !audio.sources.is_empty()) {
        println!(
            "\nPipeWire Audio ({} outputs, {} inputs):",
            audio.sinks.len(),
            audio.sources.len()
        );
        for s in &audio.sinks {
            let def = if s.is_default { "*" } else { " " };
            let mute = if s.muted { " [MUTED]" } else { "" };
            println!(
                " {def} [Sink #{:<3}] {:<38} {:>3}%{mute}",
                s.id, s.name, s.volume_pct
            );
        }
        for m in &audio.sources {
            let def = if m.is_default { "*" } else { " " };
            let mute = if m.muted { " [MUTED]" } else { "" };
            println!(
                " {def} [Mic  #{:<3}] {:<38} {:>3}%{mute}",
                m.id, m.name, m.volume_pct
            );
        }
    }
    if let Some(dir) = DeviceRegistry::user_devices_dir() {
        println!("\nUser descriptors directory: {}", dir.display());
    }
    Ok(())
}

fn run_probe(all: bool) -> Result<(), String> {
    let devices = HidTransport::probe_all_hid()?;
    let filtered: Vec<_> = devices
        .iter()
        .filter(|d| {
            all || d.matched_spec_id.is_some()
                || d.usage_page >= 0xFF00
                || matches!(d.usage_page, 0x000A | 0x000B)
        })
        .collect();

    println!(
        "{:<10} {:<4} {:<11} {:<8} {:<18} {:<26} PATH",
        "VID:PID", "IF", "USAGE_PAGE", "USAGE", "MATCH", "PRODUCT"
    );
    for d in &filtered {
        let match_col = d.matched_spec_id.as_deref().unwrap_or("-");
        let prod = if d.product.is_empty() {
            if d.manufacturer.is_empty() {
                "(unnamed)".to_string()
            } else {
                d.manufacturer.clone()
            }
        } else {
            d.product.clone()
        };
        println!(
            "{:04X}:{:04X}  {:<4} 0x{:04X}      0x{:04X}   {:<18} {:<26} {}",
            d.vid, d.pid, d.interface_number, d.usage_page, d.usage, match_col, prod, d.path
        );
    }
    if !all && filtered.len() < devices.len() {
        println!(
            "\nShowing {} vendor/matched interfaces out of {} total HID nodes (pass --all to list everything).",
            filtered.len(),
            devices.len()
        );
    }
    Ok(())
}

fn execute_command(cmd: Command) -> Result<(), String> {
    match cmd {
        Command::Gui => Ok(()),
        Command::UdevRules => {
            print!("{}", generated_udev_rules());
            Ok(())
        }
        Command::List => run_list(),
        Command::Probe { all } => run_probe(all),
        Command::Status => mouse::run_status(),
        Command::Read { json } => mouse::run_read(json),
        Command::SetDpi(args) => mouse::run_set_dpi(args),
        Command::SetRate { hz } => mouse::run_set_rate(hz),
        Command::SetSensor(args) => mouse::run_set_sensor(args),
        Command::SetLight(args) => mouse::run_set_light(args),
        Command::SetSleep(args) => mouse::run_set_sleep(args),
        Command::SetButton { button, action } => mouse::run_set_button(button, action),
        Command::Profile { action } => mouse::run_profile(action),
        Command::Compx { action } => compx::run_compx(action),
        Command::Keyboard { action } => keyboard::run_keyboard(action),
        Command::Audio { action } => audio::run_audio(action),
    }
}
