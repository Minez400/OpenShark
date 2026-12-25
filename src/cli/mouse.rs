use crate::cli::args::{ProfileCommand, SetDpiArgs, SetLightArgs, SetSensorArgs, SetSleepArgs};
use crate::cli::parsers::{
    parse_button_action, parse_hex_rgb, parse_light_mode, resolve_button_slot,
};
use crate::hid::{HidConnectStatus, HidTransport};
use crate::model::i18n::Language;
use crate::model::x6_state::{
    AppStore, LodDistance, PollingRate, X6_MAX_DPI_STAGES, X6_PHYSICAL_BUTTON_SLOTS, X6Profile,
    export_json, import_json, snap_key_response_ms, snap_x6_dpi,
};
use crate::protocol::keycodes::ButtonAction;

fn require_connected() -> Result<HidTransport, String> {
    let (transport, status) = HidTransport::connect();
    match (transport, status) {
        (Some(dev), _) => Ok(dev),
        (None, HidConnectStatus::PermissionDenied { mode, device_hint }) => Err(format!(
            "Permission denied opening {device_hint} ({mode:?}).\n\
             Install the udev rule and replug the device/dongle:\n\n\
             openshark udev-rules | sudo tee /etc/udev/rules.d/99-openshark.rules >/dev/null\n\
             sudo udevadm control --reload-rules && sudo udevadm trigger"
        )),
        (None, HidConnectStatus::Disconnected) => Err(
            "No supported OpenShark device found (run `openshark list` or `openshark probe`)."
                .to_string(),
        ),
        (None, HidConnectStatus::Error(e)) => Err(e),
        (None, HidConnectStatus::Connected(_)) => unreachable!(),
    }
}

fn sync_and_mutate<F>(mutator: F) -> Result<(), String>
where
    F: FnOnce(&mut X6Profile, &HidTransport) -> Result<(), String>,
{
    let dev = require_connected()?;
    let mut store = AppStore::load_or_default();
    let profile = store.active_profile_mut();
    let _ = dev.read_all_from_device(profile);
    mutator(profile, &dev)?;
    store.save()?;
    Ok(())
}

fn print_profile_summary(p: &X6Profile) {
    println!(
        "Profile '{}' (Onboard Slot {}): {} Hz, LOD {}, Debounce {}ms",
        p.name,
        p.onboard_slot,
        p.polling_rate.hz(),
        p.sensor.lod.label(),
        p.sensor.key_response_ms,
    );
    println!(
        "Sensor flags: Ripple={}, AngleSnap={}, MotionSync={}",
        p.sensor.ripple_control, p.sensor.angle_snap, p.sensor.motion_sync
    );
    println!(
        "Light: {:?}, Brightness={}/8, Speed={}/8, Color=#{:02X}{:02X}{:02X}, DPI Indicator={}",
        p.light.mode,
        p.light.brightness,
        p.light.speed,
        p.light.color[0],
        p.light.color[1],
        p.light.color[2],
        p.light.dpi_indication_type
    );
    println!(
        "Power: LED Off={} min, Deep Sleep={} min",
        p.power.light_off_minutes, p.power.deep_sleep_minutes
    );
    println!(
        "DPI Stages ({} active, current stage #{}):",
        p.dpi_count,
        p.active_dpi_index + 1
    );
    for (idx, stage) in p.dpi_stages.iter().enumerate() {
        let marker = if idx as u8 == p.active_dpi_index {
            "*"
        } else {
            " "
        };
        let state = if (idx as u8) < p.dpi_count {
            "ON "
        } else {
            "OFF"
        };
        println!(
            "  {marker} Stage {} [{}]: {:>5} DPI  #{:02X}{:02X}{:02X}",
            idx + 1,
            state,
            stage.dpi,
            stage.color[0],
            stage.color[1],
            stage.color[2]
        );
    }
    println!("Buttons:");
    for (slot_idx, _, en_label) in X6_PHYSICAL_BUTTON_SLOTS {
        let act = p.button_action(slot_idx);
        println!("  [{slot_idx}] {en_label:<16}: {}", act.label(Language::En));
    }
}

pub fn run_status() -> Result<(), String> {
    let (transport, status) = HidTransport::connect();
    match (transport, status) {
        (Some(dev), _) => {
            println!("Status: Connected ({:?})", dev.info.mode);
            println!(
                "Device: {} [{}]",
                dev.info.spec.display_name(),
                dev.info.spec.id
            );
            println!("USB ID: {:04X}:{:04X}", dev.info.vid, dev.info.pid);
            println!("Product: {}", dev.info.product);
            println!("Path: {}", dev.info.path);
            println!(
                "Interface: {} (Usage Page: 0x{:04X})",
                dev.info.interface_number, dev.info.usage_page
            );
            if let Some(ref fw) = dev.info.firmware_version {
                println!("Firmware: v{fw}");
            }
            if let Some(id) = dev.info.hardware_device_id {
                println!(
                    "Hardware Device ID: {id} ({})",
                    dev.info.spec.display_name()
                );
            }
            if let Ok(slot) = dev.read_active_profile() {
                println!("Active Onboard Slot: {slot}");
            }
            Ok(())
        }
        (None, HidConnectStatus::PermissionDenied { mode, device_hint }) => Err(format!(
            "PermissionDenied ({mode:?}): {device_hint}. Run `openshark udev-rules` for setup instructions."
        )),
        (None, HidConnectStatus::Disconnected) => {
            println!("Status: Disconnected (no supported OpenShark peripheral detected)");
            Ok(())
        }
        (None, HidConnectStatus::Error(e)) => Err(e),
        (None, HidConnectStatus::Connected(_)) => unreachable!(),
    }
}

pub fn run_read(json: bool) -> Result<(), String> {
    let dev = require_connected()?;
    let mut store = AppStore::load_or_default();
    let profile = store.active_profile_mut();
    dev.read_all_from_device(profile)?;
    if json {
        let text =
            serde_json::to_string_pretty(profile).map_err(|e| format!("serialize profile: {e}"))?;
        println!("{text}");
    } else {
        print_profile_summary(profile);
    }
    Ok(())
}

pub fn run_set_dpi(args: SetDpiArgs) -> Result<(), String> {
    sync_and_mutate(|profile, dev| {
        let target_idx = args
            .stage
            .map(|s| usize::from(s - 1))
            .unwrap_or_else(|| usize::from(profile.active_dpi_index))
            .min(X6_MAX_DPI_STAGES - 1);

        if let Some(dpi) = args.dpi {
            profile.dpi_stages[target_idx].dpi = snap_x6_dpi(dpi);
        }
        if let Some(ref hex) = args.color {
            profile.dpi_stages[target_idx].color = parse_hex_rgb(hex)?;
        }
        if let Some(count) = args.count {
            profile.dpi_count = count.clamp(1, X6_MAX_DPI_STAGES as u8);
            for (i, st) in profile.dpi_stages.iter_mut().enumerate() {
                st.enabled = (i as u8) < profile.dpi_count;
            }
            if profile.active_dpi_index >= profile.dpi_count {
                profile.active_dpi_index = profile.dpi_count.saturating_sub(1);
            }
        }
        if let Some(active) = args.active {
            profile.active_dpi_index = (active - 1).min(profile.dpi_count.saturating_sub(1));
        }
        dev.apply_dpi_sensor(profile)?;
        println!(
            "Updated DPI stage {} -> {} DPI (active stage #{}, total {} stages).",
            target_idx + 1,
            profile.dpi_stages[target_idx].dpi,
            profile.active_dpi_index + 1,
            profile.dpi_count
        );
        Ok(())
    })
}

pub fn run_set_rate(hz: u16) -> Result<(), String> {
    let rate = match hz {
        125 => PollingRate::Hz125,
        250 => PollingRate::Hz250,
        500 => PollingRate::Hz500,
        1000 => PollingRate::Hz1000,
        other => {
            return Err(format!(
                "Unsupported polling rate {other} Hz (valid: 125, 250, 500, 1000)"
            ));
        }
    };
    sync_and_mutate(|profile, dev| {
        profile.polling_rate = rate;
        dev.apply_polling_rate(profile)?;
        println!("Polling rate set to {} Hz.", rate.hz());
        Ok(())
    })
}

pub fn run_set_sensor(args: SetSensorArgs) -> Result<(), String> {
    sync_and_mutate(|profile, dev| {
        if let Some(lod) = args.lod {
            profile.sensor.lod = if lod == 2 {
                LodDistance::Mm2
            } else {
                LodDistance::Mm1
            };
        }
        if let Some(ms) = args.debounce {
            profile.sensor.key_response_ms = snap_key_response_ms(ms);
        }
        if let Some(v) = args.ripple {
            profile.sensor.ripple_control = v;
        }
        if let Some(v) = args.angle_snap {
            profile.sensor.angle_snap = v;
        }
        if let Some(v) = args.motion_sync {
            profile.sensor.motion_sync = v;
        }
        dev.apply_dpi_sensor(profile)?;
        dev.apply_light_power(profile)?;
        println!("Updated sensor and key response settings.");
        Ok(())
    })
}

pub fn run_set_light(args: SetLightArgs) -> Result<(), String> {
    sync_and_mutate(|profile, dev| {
        if let Some(ref mode) = args.mode {
            profile.light.mode = parse_light_mode(mode)?;
        }
        if let Some(b) = args.brightness {
            profile.light.brightness = b.clamp(1, 8);
        }
        if let Some(s) = args.speed {
            profile.light.speed = s.clamp(1, 8);
        }
        if let Some(ref hex) = args.color {
            profile.light.color = parse_hex_rgb(hex)?;
        }
        if let Some(ind) = args.dpi_indicator {
            profile.light.dpi_indication_type = ind.clamp(1, 3);
        }
        dev.apply_light_power(profile)?;
        dev.apply_dpi_sensor(profile)?;
        println!("Updated lighting settings.");
        Ok(())
    })
}

pub fn run_set_sleep(args: SetSleepArgs) -> Result<(), String> {
    sync_and_mutate(|profile, dev| {
        if let Some(l1) = args.light_off {
            profile.power.light_off_minutes = l1.clamp(1, 60);
        }
        if let Some(l2) = args.deep_sleep {
            profile.power.deep_sleep_minutes = l2.clamp(1, 60);
        }
        dev.apply_light_power(profile)?;
        println!(
            "Sleep timers set: LED off {} min, Deep sleep {} min.",
            profile.power.light_off_minutes, profile.power.deep_sleep_minutes
        );
        Ok(())
    })
}

pub fn run_set_button(button: String, action: String) -> Result<(), String> {
    let slot = resolve_button_slot(&button)?;
    let parsed_action = parse_button_action(&action)?;
    let dev = require_connected()?;
    let mut store = AppStore::load_or_default();
    let macros = store.macros.clone();
    let profile = store.active_profile_mut();
    let _ = dev.read_all_from_device(profile);
    let mut candidate = profile.clone();
    candidate.set_button_action(slot, parsed_action.clone());
    if candidate.left_click_count() == 0 {
        return Err(
            "Safety check: at least one physical button must remain mapped to Left Click."
                .to_string(),
        );
    }
    *profile = candidate;
    dev.apply_keymap(profile)?;
    if let ButtonAction::Macro { slot: lib_slot } = parsed_action
        && let Some(m) = macros.get(usize::from(lib_slot.saturating_sub(1)))
    {
        dev.apply_macro(slot, m)?;
    }
    store.save()?;
    println!(
        "Mapped slot {slot} -> {}",
        parsed_action.label(Language::En)
    );
    Ok(())
}

pub fn run_profile(action: ProfileCommand) -> Result<(), String> {
    match action {
        ProfileCommand::Switch { slot } => {
            let dev = require_connected()?;
            let mut store = AppStore::load_or_default();
            dev.switch_onboard_profile(slot)?;
            store.active_profile_mut().onboard_slot = slot;
            let _ = dev.read_all_from_device(store.active_profile_mut());
            store.save()?;
            println!("Switched active onboard slot to {slot}.");
            Ok(())
        }
        ProfileCommand::Export { path } => {
            let store = AppStore::load_or_default();
            export_json(&path, store.active_profile())?;
            println!("Exported profile to {}.", path.display());
            Ok(())
        }
        ProfileCommand::Import { path } => {
            let mut imported: X6Profile = import_json(&path)?;
            imported.sanitize();
            let mut store = AppStore::load_or_default();
            *store.active_profile_mut() = imported.clone();
            store.save()?;
            if let (Some(dev), _) = HidTransport::connect() {
                dev.apply_all(&imported, &store.macros)?;
                println!(
                    "Imported profile '{}' and applied to connected mouse.",
                    imported.name
                );
            } else {
                println!(
                    "Imported profile '{}' and saved locally (mouse offline).",
                    imported.name
                );
            }
            Ok(())
        }
        ProfileCommand::Reset { slot } => {
            let dev = require_connected()?;
            let mut store = AppStore::load_or_default();
            let target_slot = slot.unwrap_or(store.active_profile().onboard_slot);
            let defaults = dev.restore_factory_defaults(target_slot)?;
            *store.active_profile_mut() = defaults;
            store.save()?;
            println!("Restored factory defaults for onboard slot {target_slot}.");
            Ok(())
        }
    }
}
