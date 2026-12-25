pub mod worker;

use hidapi::{DeviceInfo, HidApi, HidError};
use std::cell::RefCell;
use std::io::ErrorKind;
use std::thread;
use std::time::{Duration, Instant};

use crate::core::io::{LinuxHidrawIo, RawHidIo};
use crate::core::registry::DeviceRegistry;
use crate::core::spec::{DeviceSpec, DriverFamily, UsbMatch};
use crate::model::x6_state::{ConnectionMode, MacroDef, X6Profile};
use crate::protocol::keycodes::ButtonAction;
use crate::protocol::macro_codec::encode_x6_macro_reports;
use crate::protocol::x6::{
    InputStatusEvent, LEN_REPORT_A0, REPORT_ID_DPI_SENSOR, REPORT_ID_KEYMAP, REPORT_ID_LIGHT_POWER,
    REPORT_ID_POLLING_RATE, REPORT_ID_PROFILE, REPORT_ID_STAGING, REPORT_ID_VERSION,
    build_dpi_sensor_report, build_keymap_report, build_light_power_report,
    build_polling_rate_report, build_set_profile_report, build_staging_read_cmd,
    descriptor_report_len, is_staging_ready, parse_dpi_sensor_report, parse_input_status_report,
    parse_keymap_report, parse_light_power_report, parse_polling_rate_report, parse_profile_report,
    parse_version_report,
};

#[derive(Debug, Clone)]
pub struct ConnectedDeviceInfo {
    pub spec: DeviceSpec,
    pub vid: u16,
    pub pid: u16,
    pub mode: ConnectionMode,
    pub product: String,
    pub path: String,
    pub interface_number: i32,
    pub usage_page: u16,
    pub firmware_version: Option<String>,
    pub hardware_device_id: Option<u8>,
}

#[derive(Debug, Clone)]
pub enum HidConnectStatus {
    Disconnected,
    PermissionDenied {
        mode: ConnectionMode,
        device_hint: String,
    },
    Connected(Box<ConnectedDeviceInfo>),
    Error(String),
}

/// Summary row returned by `openshark probe` for Clean Room device discovery on Linux.
#[derive(Debug, Clone)]
pub struct ProbedHidDevice {
    pub vid: u16,
    pub pid: u16,
    pub interface_number: i32,
    pub usage_page: u16,
    pub usage: u16,
    pub manufacturer: String,
    pub product: String,
    pub path: String,
    pub matched_spec_id: Option<String>,
}

pub struct HidTransport {
    io: Box<dyn RawHidIo>,
    pending_events: RefCell<Vec<InputStatusEvent>>,
    pub info: ConnectedDeviceInfo,
    #[cfg(test)]
    skip_pacing: bool,
}

fn is_permission_denied(err: &HidError) -> bool {
    match err {
        HidError::IoError { error } => error.kind() == ErrorKind::PermissionDenied,
        HidError::HidApiError { message } => {
            let lower = message.to_ascii_lowercase();
            lower.contains("permission denied") || lower.contains("eacces")
        }
        _ => false,
    }
}

fn candidate_priority(dev: &DeviceInfo, usb: &UsbMatch) -> Option<u8> {
    let pid_base = if usb.mode.is_wired() { 0u8 } else { 10u8 };
    let iface_bonus = if dev.usage_page() == usb.usage_page_comm {
        0u8
    } else if dev.interface_number() == 2 && dev.usage_page() == usb.usage_page_listener {
        2u8
    } else if dev.interface_number() == 2 {
        1u8
    } else if dev.usage_page() == usb.usage_page_listener {
        3u8
    } else {
        return None;
    };
    Some(pid_base + iface_bonus)
}

impl HidTransport {
    /// Lists all HID devices seen by `hidapi`, annotating any matches from `DeviceRegistry`.
    pub fn probe_all_hid() -> Result<Vec<ProbedHidDevice>, String> {
        let registry = DeviceRegistry::load();
        Self::probe_all_hid_with_registry(&registry)
    }

    pub fn probe_all_hid_with_registry(
        registry: &DeviceRegistry,
    ) -> Result<Vec<ProbedHidDevice>, String> {
        let api = HidApi::new().map_err(|e| format!("hidapi init: {e}"))?;
        let mut out = Vec::new();
        for d in api.device_list() {
            let mut usb_matches = registry.match_usb(d.vendor_id(), d.product_id());
            usb_matches.sort_by_key(|(_, usb)| usize::from(usb.runtime_device_id.is_none()));
            let matched_spec_id = usb_matches
                .first()
                .map(|(spec, _)| spec.id.clone())
                .or_else(|| {
                    if d.usage_page() == 0xFF60 && d.usage() == 0x0061 {
                        Some("qmk-via-generic".to_string())
                    } else {
                        None
                    }
                });
            out.push(ProbedHidDevice {
                vid: d.vendor_id(),
                pid: d.product_id(),
                interface_number: d.interface_number(),
                usage_page: d.usage_page(),
                usage: d.usage(),
                manufacturer: d.manufacturer_string().unwrap_or("").to_string(),
                product: d.product_string().unwrap_or("").to_string(),
                path: d.path().to_string_lossy().into_owned(),
                matched_spec_id,
            });
        }
        Ok(out)
    }

    /// Quick probe to detect if a wired USB interface for any registered device is plugged in.
    pub fn has_wired_x6_available_with_registry(registry: &DeviceRegistry) -> bool {
        let Ok(api) = HidApi::new() else {
            return false;
        };
        api.device_list().any(|d| {
            registry
                .match_usb(d.vendor_id(), d.product_id())
                .into_iter()
                .filter(|(spec, _)| {
                    matches!(
                        spec.driver,
                        DriverFamily::BekenHidV1 | DriverFamily::BekenHidV2
                    )
                })
                .any(|(_, usb)| usb.mode.is_wired() && candidate_priority(d, usb).is_some())
        })
    }

    /// Scans USB/hidraw devices using `DeviceRegistry` and connects to the highest-priority Beken match.
    pub fn connect() -> (Option<Self>, HidConnectStatus) {
        let registry = DeviceRegistry::load();
        Self::connect_with_registry(&registry)
    }

    pub fn connect_with_registry(registry: &DeviceRegistry) -> (Option<Self>, HidConnectStatus) {
        let api = match HidApi::new() {
            Ok(a) => a,
            Err(e) => return (None, HidConnectStatus::Error(format!("hidapi init: {e}"))),
        };

        let mut candidates: Vec<(u8, &DeviceInfo, &DeviceSpec, &UsbMatch)> = Vec::new();
        for d in api.device_list() {
            let mut matched: Vec<_> = registry
                .match_usb(d.vendor_id(), d.product_id())
                .into_iter()
                .filter(|(spec, _)| {
                    matches!(
                        spec.driver,
                        DriverFamily::BekenHidV1 | DriverFamily::BekenHidV2
                    )
                })
                .collect();
            // Prefer descriptors with a known runtime_device_id first (e.g., X6) as initial guess.
            matched.sort_by_key(|(_, usb)| usize::from(usb.runtime_device_id.is_none()));
            for (spec, usb) in matched {
                if let Some(prio) = candidate_priority(d, usb) {
                    candidates.push((prio, d, spec, usb));
                    break;
                }
            }
        }

        if candidates.is_empty() {
            return (None, HidConnectStatus::Disconnected);
        }

        candidates.sort_by_key(|(prio, _, _, _)| *prio);

        let mut first_perm_denied: Option<(ConnectionMode, String)> = None;
        let mut last_err: Option<String> = None;

        for (_, dev_info, initial_spec, usb) in &candidates {
            let mode = usb.mode.to_connection_mode();
            let path = dev_info.path().to_string_lossy().into_owned();
            let product = dev_info
                .product_string()
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string())
                .unwrap_or_else(|| initial_spec.display_name());

            match dev_info.open_device(&api) {
                Ok(comm) => {
                    let listener = candidates
                        .iter()
                        .find(|(_, other, _, other_usb)| {
                            other.vendor_id() == dev_info.vendor_id()
                                && other.product_id() == dev_info.product_id()
                                && other.usage_page() == other_usb.usage_page_listener
                                && other.path() != dev_info.path()
                        })
                        .and_then(|(_, other, _, _)| other.open_device(&api).ok());

                    let info = ConnectedDeviceInfo {
                        spec: (*initial_spec).clone(),
                        vid: dev_info.vendor_id(),
                        pid: dev_info.product_id(),
                        mode,
                        product,
                        path,
                        interface_number: dev_info.interface_number(),
                        usage_page: dev_info.usage_page(),
                        firmware_version: None,
                        hardware_device_id: None,
                    };

                    let mut transport = Self {
                        io: Box::new(LinuxHidrawIo::new(comm, listener)),
                        pending_events: RefCell::new(Vec::new()),
                        info,
                        #[cfg(test)]
                        skip_pacing: false,
                    };

                    if let Ok((ver, dev_id)) = transport.read_version() {
                        transport.info.firmware_version = Some(ver);
                        transport.info.hardware_device_id = Some(dev_id);
                        if let Some(resolved) =
                            registry.resolve_runtime(transport.info.vid, transport.info.pid, dev_id)
                        {
                            transport.info.spec = resolved.clone();
                        }
                        if transport.is_wireless() {
                            thread::sleep(Duration::from_millis(20));
                        }
                    }

                    let status = HidConnectStatus::Connected(Box::new(transport.info.clone()));
                    return (Some(transport), status);
                }
                Err(e) if is_permission_denied(&e) => {
                    if first_perm_denied.is_none() {
                        first_perm_denied = Some((mode, format!("{path} ({product})")));
                    }
                }
                Err(e) => {
                    last_err = Some(format!("{path}: {e}"));
                }
            }
        }

        if let Some((mode, device_hint)) = first_perm_denied {
            return (
                None,
                HidConnectStatus::PermissionDenied { mode, device_hint },
            );
        }

        match last_err {
            Some(msg) => (None, HidConnectStatus::Error(msg)),
            None => (None, HidConnectStatus::Disconnected),
        }
    }

    #[cfg(test)]
    pub fn from_raw_io(io: Box<dyn RawHidIo>, info: ConnectedDeviceInfo) -> Self {
        Self {
            io,
            pending_events: RefCell::new(Vec::new()),
            info,
            skip_pacing: true,
        }
    }

    fn is_wireless(&self) -> bool {
        self.info.mode == ConnectionMode::Wireless24G
    }

    fn sleep_ms(&self, ms: u64) {
        #[cfg(test)]
        if self.skip_pacing {
            return;
        }
        if ms > 0 {
            thread::sleep(Duration::from_millis(ms));
        }
    }

    fn stash_async_event(&self, ev: InputStatusEvent) {
        if !matches!(
            ev,
            InputStatusEvent::ConfigAck { .. } | InputStatusEvent::OnlineHeartbeat
        ) {
            self.pending_events.borrow_mut().push(ev);
        }
    }

    fn drain_input_events(&self) {
        let mut buf = [0u8; 64];
        for _ in 0..8 {
            match self.io.read_input_timeout(&mut buf, 0) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    if let Some(ev) = parse_input_status_report(&buf[..n]) {
                        self.stash_async_event(ev);
                    }
                }
            }
        }
    }

    fn send_feature(&self, packet: &[u8]) -> Result<(), String> {
        let mut attempt = 0;
        loop {
            match self.io.send_feature_report(packet) {
                Ok(()) => return Ok(()),
                Err(e) => {
                    attempt += 1;
                    if attempt >= 2 {
                        return Err(format!(
                            "HID SET_FEATURE (0x{:02X}, len={}): {e}",
                            packet.first().copied().unwrap_or(0),
                            packet.len()
                        ));
                    }
                    self.sleep_ms(30);
                }
            }
        }
    }

    /// Sends a feature report and waits for firmware ACK / flash commit pacing.
    /// Prevents packet drops over 2.4GHz and USB flash writes (see `docs/protocols/beken-hid-v1.md`).
    fn send_feature_paced(
        &self,
        packet: &[u8],
        min_settle_ms: u64,
        ack_timeout_ms: u64,
        post_ack_ms: u64,
    ) -> Result<(), String> {
        let target_rid = packet.first().copied().unwrap_or(0);
        self.drain_input_events();
        self.send_feature(packet)?;

        let start = Instant::now();
        let mut buf = [0u8; 64];
        let mut ack_seen = false;

        while start.elapsed() < Duration::from_millis(ack_timeout_ms) {
            match self.io.read_input_timeout(&mut buf, 15) {
                Ok(0) =>
                {
                    #[cfg(test)]
                    if self.skip_pacing {
                        break;
                    }
                }
                Ok(n) => {
                    if let Some(ev) = parse_input_status_report(&buf[..n]) {
                        match ev {
                            InputStatusEvent::ConfigAck { report_id, .. }
                                if report_id == 0 || report_id == target_rid =>
                            {
                                ack_seen = true;
                                break;
                            }
                            other => self.stash_async_event(other),
                        }
                    } else if n >= 3 && buf[0] == 0x03 && buf[1] == 0x10 && buf[2] == 0x01 {
                        ack_seen = true;
                        break;
                    }
                }
                Err(_) => break,
            }
        }

        if ack_seen && post_ack_ms > 0 {
            self.sleep_ms(post_ack_ms);
        }
        if let Some(rem) = Duration::from_millis(min_settle_ms).checked_sub(start.elapsed()) {
            self.sleep_ms(rem.as_millis() as u64);
        }
        Ok(())
    }

    /// Runs the Beken `0xA0` staging read handshake and returns the requested Feature report.
    pub fn staged_read_report(&self, report_id: u8, profile_id: u8) -> Result<Vec<u8>, String> {
        let max_attempts = if self.is_wireless() { 3 } else { 2 };
        for attempt in 0..max_attempts {
            let cmd = build_staging_read_cmd(report_id, profile_id);
            self.send_feature(&cmd)?;
            self.sleep_ms(if self.is_wireless() { 12 } else { 6 });

            let mut ready = false;
            let mut ack = [0u8; LEN_REPORT_A0];
            let max_polls = if self.is_wireless() { 26 } else { 18 };
            for _ in 0..max_polls {
                ack.fill(0);
                ack[0] = REPORT_ID_STAGING;
                if let Ok(n) = self.io.get_feature_report(&mut ack)
                    && n >= 2
                    && is_staging_ready(&ack[..n])
                {
                    ready = true;
                    break;
                }
                self.sleep_ms(10);
            }

            if !ready {
                if attempt + 1 < max_attempts {
                    self.sleep_ms(60);
                    continue;
                }
                return Err(format!(
                    "Timeout awaiting staging readiness for report 0x{report_id:02X} (is wireless mouse awake?)"
                ));
            }

            let expected_len = descriptor_report_len(report_id);
            let mut buf = vec![0u8; expected_len];
            buf[0] = report_id;
            let n = self.io.get_feature_report(&mut buf).map_err(|e| {
                format!("HID GET_FEATURE (0x{report_id:02X}, len={expected_len}): {e}")
            })?;
            if n == 0 {
                return Err(format!("Empty feature report 0x{report_id:02X}"));
            }
            return Ok(buf);
        }
        Err(format!("Failed staged read for report 0x{report_id:02X}"))
    }

    pub fn read_version(&self) -> Result<(String, u8), String> {
        let buf = self.staged_read_report(REPORT_ID_VERSION, 0)?;
        parse_version_report(&buf).ok_or_else(|| format!("Invalid version report 0x0B: {buf:02X?}"))
    }

    pub fn read_active_profile(&self) -> Result<u8, String> {
        let buf = self.staged_read_report(REPORT_ID_PROFILE, 1)?;
        parse_profile_report(&buf)
            .ok_or_else(|| format!("Invalid active profile report 0x0C: {buf:02X?}"))
    }

    /// Reads all configuration sections from the mouse into `profile`.
    pub fn read_all_from_device(&self, profile: &mut X6Profile) -> Result<(), String> {
        let gap_ms = if self.is_wireless() { 22 } else { 12 };
        if let Ok(slot) = self.read_active_profile() {
            profile.onboard_slot = slot;
        }
        self.sleep_ms(gap_ms);

        let slot = profile.onboard_slot.clamp(1, 5);

        let dpi_buf = self.staged_read_report(REPORT_ID_DPI_SENSOR, slot)?;
        if !parse_dpi_sensor_report(
            &dpi_buf,
            &mut profile.dpi_stages,
            &mut profile.dpi_count,
            &mut profile.active_dpi_index,
            &mut profile.light.dpi_indication_type,
            &mut profile.sensor,
        ) {
            return Err("Failed parsing DPI/Sensor report 0x04".to_string());
        }
        self.sleep_ms(gap_ms);

        let lp_buf = self.staged_read_report(REPORT_ID_LIGHT_POWER, slot)?;
        if !parse_light_power_report(
            &lp_buf,
            &mut profile.light,
            &mut profile.power,
            &mut profile.sensor.key_response_ms,
        ) {
            return Err("Failed parsing Light/Power report 0x05".to_string());
        }
        self.sleep_ms(gap_ms);

        let rate_buf = self.staged_read_report(REPORT_ID_POLLING_RATE, slot)?;
        profile.polling_rate = parse_polling_rate_report(&rate_buf)
            .ok_or_else(|| "Failed parsing Polling Rate report 0x06".to_string())?;
        self.sleep_ms(gap_ms);

        let km_buf = self.staged_read_report(REPORT_ID_KEYMAP, slot)?;
        let mut buttons = parse_keymap_report(&km_buf)
            .ok_or_else(|| "Failed parsing Keymap report 0x08".to_string())?;
        // Hardware Report 0x08 only records `code2 = button_slot + 1` for Macro bindings.
        // Preserve the user's local library macro slot association when already bound locally.
        for b in &mut buttons {
            if matches!(b.action, ButtonAction::Macro { .. })
                && let ButtonAction::Macro { slot: local_slot } =
                    profile.button_action(usize::from(b.slot_index))
            {
                b.action = ButtonAction::Macro { slot: local_slot };
            }
        }
        profile.buttons = buttons;

        Ok(())
    }

    fn send_config_report(&self, packet: &[u8]) -> Result<(), String> {
        let (min_ms, timeout_ms, post_ms) = if self.is_wireless() {
            (180, 420, 100)
        } else {
            (60, 180, 40)
        };
        self.send_feature_paced(packet, min_ms, timeout_ms, post_ms)
    }

    pub fn switch_onboard_profile(&self, slot: u8) -> Result<(), String> {
        let pkt = build_set_profile_report(slot);
        let (min_ms, timeout_ms, post_ms) = if self.is_wireless() {
            (220, 420, 140)
        } else {
            (80, 200, 60)
        };
        self.send_feature_paced(&pkt, min_ms, timeout_ms, post_ms)
    }

    pub fn apply_dpi_sensor(&self, profile: &X6Profile) -> Result<(), String> {
        let pkt = build_dpi_sensor_report(profile);
        self.send_config_report(&pkt)
    }

    pub fn apply_light_power(&self, profile: &X6Profile) -> Result<(), String> {
        let pkt = build_light_power_report(profile);
        self.send_config_report(&pkt)
    }

    pub fn apply_polling_rate(&self, profile: &X6Profile) -> Result<(), String> {
        let pkt = build_polling_rate_report(profile.onboard_slot, profile.polling_rate);
        self.send_config_report(&pkt)
    }

    pub fn apply_keymap(&self, profile: &X6Profile) -> Result<(), String> {
        let pkt = build_keymap_report(profile.onboard_slot, &profile.buttons);
        self.send_config_report(&pkt)
    }

    /// Uploads a macro payload (`Report 0x09`, 3 chunks) directly to the hardware macro slot
    /// corresponding to physical `button_slot_index` (`0..17`, sent as 1-based `button_slot_index + 1`).
    pub fn apply_macro(
        &self,
        button_slot_index: usize,
        macro_def: &MacroDef,
    ) -> Result<(), String> {
        let hw_slot_1based = (button_slot_index.min(17) + 1) as u8;
        let packets = encode_x6_macro_reports(hw_slot_1based, macro_def);
        let (min_ms, timeout_ms, post_ms) = if self.is_wireless() {
            (650, 900, 120)
        } else {
            (220, 380, 60)
        };
        for pkt in &packets {
            self.send_feature_paced(pkt, min_ms, timeout_ms, post_ms)?;
        }
        Ok(())
    }

    /// Writes onboard profile selection, polling rate, DPI/sensor, lighting/power, keymap,
    /// and uploads macro payloads for every button bound to a macro (`0x08` before `0x09`).
    pub fn apply_all(&self, profile: &X6Profile, macros: &[MacroDef]) -> Result<(), String> {
        self.switch_onboard_profile(profile.onboard_slot)?;
        self.apply_polling_rate(profile)?;
        self.apply_dpi_sensor(profile)?;
        self.apply_light_power(profile)?;
        self.apply_keymap(profile)?;

        for slot in &profile.buttons {
            if let ButtonAction::Macro { slot: lib_slot } = slot.action
                && let Some(m) = macros.get(usize::from(lib_slot.saturating_sub(1)))
            {
                self.apply_macro(usize::from(slot.slot_index), m)?;
            }
        }
        Ok(())
    }

    /// Writes factory default settings for the given onboard slot (`1..=5`).
    pub fn restore_factory_defaults(&self, onboard_slot: u8) -> Result<X6Profile, String> {
        let mut defaults = X6Profile {
            onboard_slot: onboard_slot.clamp(1, 5),
            ..Default::default()
        };
        defaults.name = format!("Perfil {}", defaults.onboard_slot);
        self.apply_all(&defaults, &[])?;
        Ok(defaults)
    }

    /// Non-blocking poll for hardware DPI/LED/rate/profile/battery notifications (`Report 0x03`).
    pub fn poll_status_events(&self) -> Result<Vec<InputStatusEvent>, String> {
        let mut events = std::mem::take(&mut *self.pending_events.borrow_mut());
        let mut buf = [0u8; 64];

        for _ in 0..16 {
            match self.io.read_input_timeout(&mut buf, 0) {
                Ok(0) => break,
                Ok(n) => {
                    if let Some(ev) = parse_input_status_report(&buf[..n]) {
                        events.push(ev);
                    }
                }
                Err(e) => return Err(format!("HID status read error: {e}")),
            }
        }
        Ok(events)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::io::mock::MockHidIo;
    use crate::model::x6_state::{LightMode, LodDistance, PollingRate};

    fn dummy_info() -> ConnectedDeviceInfo {
        ConnectedDeviceInfo {
            spec: DeviceRegistry::load().default_spec(),
            vid: 0x1D57,
            pid: 0xFA60,
            mode: ConnectionMode::Wireless24G,
            product: "Mock Attack Shark X6".into(),
            path: "/dev/mock-hidraw0".into(),
            interface_number: 2,
            usage_page: 0x000B,
            firmware_version: Some("16.80".into()),
            hardware_device_id: Some(131),
        }
    }

    #[test]
    fn mock_transport_reads_all_and_preserves_async_dpi_events() {
        let mut expected = X6Profile {
            onboard_slot: 2,
            dpi_count: 3,
            active_dpi_index: 1,
            polling_rate: PollingRate::Hz500,
            ..Default::default()
        };
        expected.dpi_stages[0].dpi = 50;
        expected.dpi_stages[1].dpi = 1600;
        expected.sensor.lod = LodDistance::Mm2;
        expected.sensor.motion_sync = true;
        expected.light.mode = LightMode::Static;
        expected.light.brightness = 5;

        let mock = MockHidIo::default()
            .with_feature(0x0B, vec![0x0B, 0x0A, 16, 80, 131, 1, 5, 0])
            .with_feature(0x0C, vec![0x0C, 0x0B, 0x01, 2, !2u8, 5])
            .with_feature(0x04, build_dpi_sensor_report(&expected).to_vec())
            .with_feature(0x05, build_light_power_report(&expected).to_vec())
            .with_feature(
                0x06,
                build_polling_rate_report(2, PollingRate::Hz500).to_vec(),
            )
            .with_feature(0x08, build_keymap_report(2, &expected.buttons).to_vec());

        // Queue a physical DPI+ button press before writing a config report to ensure it isn't lost.
        mock.push_input(vec![0x03, 0x10, 0x10, 0x03, 0x00]);

        let transport = HidTransport::from_raw_io(Box::new(mock), dummy_info());
        assert_eq!(transport.read_version().unwrap(), ("16.80".into(), 131));

        let mut loaded = X6Profile::default();
        transport.read_all_from_device(&mut loaded).unwrap();
        assert_eq!(loaded.onboard_slot, 2);
        assert_eq!(loaded.dpi_count, 3);
        assert_eq!(loaded.dpi_stages[0].dpi, 50);
        assert_eq!(loaded.polling_rate, PollingRate::Hz500);
        assert_eq!(loaded.light.mode, LightMode::Static);
        assert_eq!(loaded.light.brightness, 5);
        assert!(loaded.sensor.motion_sync);

        transport.apply_dpi_sensor(&loaded).unwrap();
        let events = transport.poll_status_events().unwrap();
        assert!(events.contains(&InputStatusEvent::DpiStageChanged { stage_index: 2 }));
    }
}
