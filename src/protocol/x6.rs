use crate::model::x6_state::{
    ButtonSlot, ChargingState, DpiStage, LightMode, LightSettings, LodDistance, PollingRate,
    PowerSettings, SensorSettings, X6_DPI_STEP, X6_MAX_DPI, X6_MAX_DPI_STAGES, X6_MIN_DPI,
    X6Profile, snap_x6_dpi,
};
use crate::protocol::keycodes::{ActionWire, ButtonAction};

pub const REPORT_ID_INPUT_STATUS: u8 = 0x03;
pub const REPORT_ID_DPI_SENSOR: u8 = 0x04;
pub const REPORT_ID_LIGHT_POWER: u8 = 0x05;
pub const REPORT_ID_POLLING_RATE: u8 = 0x06;
pub const REPORT_ID_KEYMAP: u8 = 0x08;
pub const REPORT_ID_MACRO: u8 = 0x09;
pub const REPORT_ID_VERSION: u8 = 0x0B;
pub const REPORT_ID_PROFILE: u8 = 0x0C;
pub const REPORT_ID_STAGING: u8 = 0xA0;

/// Exact HID Feature Report buffer lengths declared by the X6 USB descriptor.
pub const LEN_REPORT_04: usize = 52;
pub const LEN_REPORT_05: usize = 13;
pub const LEN_REPORT_06: usize = 9;
pub const LEN_REPORT_08: usize = 59;
pub const LEN_REPORT_09: usize = 64;
pub const LEN_REPORT_0B: usize = 8;
pub const LEN_REPORT_0C: usize = 6;
pub const LEN_REPORT_A0: usize = 8;

/// Logical lengths sent in the `0xA0` read staging header (`docs/protocols/beken-hid-v1.md`).
pub fn staging_logical_len(report_id: u8) -> u16 {
    match report_id {
        REPORT_ID_DPI_SENSOR => 56,
        REPORT_ID_LIGHT_POWER => 15,
        REPORT_ID_POLLING_RATE => 9,
        REPORT_ID_KEYMAP => 59,
        REPORT_ID_VERSION => 8,
        REPORT_ID_PROFILE => 9,
        _ => 8,
    }
}

pub fn descriptor_report_len(report_id: u8) -> usize {
    match report_id {
        REPORT_ID_DPI_SENSOR => LEN_REPORT_04,
        REPORT_ID_LIGHT_POWER => LEN_REPORT_05,
        REPORT_ID_POLLING_RATE => LEN_REPORT_06,
        REPORT_ID_KEYMAP => LEN_REPORT_08,
        REPORT_ID_MACRO => LEN_REPORT_09,
        REPORT_ID_VERSION => LEN_REPORT_0B,
        REPORT_ID_PROFILE => LEN_REPORT_0C,
        REPORT_ID_STAGING => LEN_REPORT_A0,
        _ => 64,
    }
}

/// Builds the 8-byte Report `0xA0` staging request to prepare a config read on the device.
pub fn build_staging_read_cmd(report_id: u8, profile_id: u8) -> [u8; LEN_REPORT_A0] {
    let logical_len = staging_logical_len(report_id);
    let prof = if report_id == REPORT_ID_VERSION || report_id == REPORT_ID_PROFILE {
        if report_id == REPORT_ID_PROFILE { 1 } else { 0 }
    } else {
        profile_id.clamp(1, 5)
    };
    [
        REPORT_ID_STAGING,
        report_id,
        (logical_len & 0xFF) as u8,
        ((logical_len >> 8) & 0xFF) as u8,
        prof,
        0,
        0,
        0,
    ]
}

pub fn is_staging_ready(buf: &[u8]) -> bool {
    (buf.len() >= 2 && buf[0] == REPORT_ID_STAGING && buf[1] == 1)
        || (!buf.is_empty() && buf[0] == 1)
}

/// Parses Report `0x0B` version + hardware runtime device ID (`129` = X6).
pub fn parse_version_report(buf: &[u8]) -> Option<(String, u8)> {
    if buf.len() < 8 || buf[0] != REPORT_ID_VERSION {
        return None;
    }
    let version = format!("{}.{:02}", buf[2], buf[3]);
    let device_id = buf[4];
    Some((version, device_id))
}

/// Parses Report `0x0C` active onboard profile (`1..=5`).
/// Real X6 hardware read replies use `[0x0C, 0x0B, 0x01, slot, !slot, 0x05]` (slot at index 3),
/// while write frames place `(slot, !slot)` at index 2.
pub fn parse_profile_report(buf: &[u8]) -> Option<u8> {
    if buf.len() < 5 || buf[0] != REPORT_ID_PROFILE {
        return None;
    }
    // Live hardware read layout: buf[3] = slot, buf[4] = !slot
    if (1..=5).contains(&buf[3]) && buf[4] == !buf[3] {
        return Some(buf[3]);
    }
    // Write / alternate layout: buf[2] = slot, buf[3] = !slot
    if (1..=5).contains(&buf[2]) && buf[3] == !buf[2] {
        return Some(buf[2]);
    }
    None
}

/// Builds Report `0x0C` to switch active onboard profile (`1..=5`).
pub fn build_set_profile_report(profile_id: u8) -> [u8; LEN_REPORT_0C] {
    let p = profile_id.clamp(1, 5);
    [REPORT_ID_PROFILE, 10, p, !p, 5, 250]
}

/// Encodes a single DPI value (`50..=26000`, step 50) using `(dpi / 50) - 1`.
pub fn encode_x6_dpi(dpi: u16) -> (u8, u8) {
    let snapped = snap_x6_dpi(dpi);
    let raw = (snapped / X6_DPI_STEP).saturating_sub(1);
    ((raw & 0xFF) as u8, ((raw >> 8) & 0xFF) as u8)
}

/// Decodes a DPI value from `(low_byte, high_byte)`.
pub fn decode_x6_dpi(lo: u8, hi: u8) -> u16 {
    let raw = u16::from(lo) | (u16::from(hi) << 8);
    let dpi = (raw.saturating_add(1)).saturating_mul(X6_DPI_STEP);
    dpi.clamp(X6_MIN_DPI, X6_MAX_DPI)
}

/// Builds Report `0x04` (52 bytes): DPI stages, active stage, stage colors, LOD, Ripple, Angle Snap, Motion Sync.
pub fn build_dpi_sensor_report(profile: &X6Profile) -> [u8; LEN_REPORT_04] {
    let mut buf = [0u8; LEN_REPORT_04];
    buf[0] = REPORT_ID_DPI_SENSOR;
    buf[1] = 56; // Firmware logical frame length
    buf[2] = profile.onboard_slot.clamp(1, 5);

    // Beken HID v1 sensor layout: LOD (`0` = 1mm, `1` = 2mm) + Ripple in byte 3,
    // AngleSnap + MotionSync in byte 4. `LodDistance::Mm07` maps safely to `0` on Beken v1.
    let lod_wire = u8::from(profile.sensor.lod == LodDistance::Mm2);
    buf[3] = ((lod_wire & 0x0F) << 4) | (u8::from(profile.sensor.ripple_control) & 0x0F);
    buf[4] = ((u8::from(profile.sensor.angle_snap) & 0x0F) << 4)
        | (u8::from(profile.sensor.motion_sync) & 0x0F);

    let count = usize::from(profile.dpi_count.clamp(1, X6_MAX_DPI_STAGES as u8));
    buf[5] = ((1u16 << count) - 1) as u8;
    buf[6] = 0;
    buf[7] = 0;

    for i in 0..X6_MAX_DPI_STAGES {
        let (lo, hi) = encode_x6_dpi(profile.dpi_stages[i].dpi);
        buf[8 + i] = lo;
        buf[16 + i] = hi;
    }

    let active_idx = profile
        .active_dpi_index
        .min((count.saturating_sub(1)) as u8);
    buf[24] = active_idx + 1;

    for i in 0..X6_MAX_DPI_STAGES {
        let [r, g, b] = profile.dpi_stages[i].color;
        let off = 25 + 3 * i;
        buf[off] = r;
        buf[off + 1] = g;
        buf[off + 2] = b;
    }

    buf[49] = match profile.light.dpi_indication_type {
        1..=3 => profile.light.dpi_indication_type,
        _ => 2,
    };

    let sum: u16 = buf[3..50].iter().map(|&b| u16::from(b)).sum();
    buf[50] = ((sum >> 8) & 0xFF) as u8;
    buf[51] = (sum & 0xFF) as u8;
    buf
}

/// Parses Report `0x04` (52 bytes) into DPI stages, active index, indicator type, and sensor settings.
pub fn parse_dpi_sensor_report(
    buf: &[u8],
    dpi_stages: &mut [DpiStage; X6_MAX_DPI_STAGES],
    dpi_count: &mut u8,
    active_dpi_index: &mut u8,
    dpi_indication_type: &mut u8,
    sensor: &mut SensorSettings,
) -> bool {
    if buf.len() < LEN_REPORT_04 || buf[0] != REPORT_ID_DPI_SENSOR {
        return false;
    }

    sensor.lod = LodDistance::from_wire((buf[3] >> 4) & 0x0F);
    sensor.ripple_control = (buf[3] & 0x0F) != 0;
    sensor.angle_snap = ((buf[4] >> 4) & 0x0F) != 0;
    sensor.motion_sync = (buf[4] & 0x0F) != 0;

    let mask = buf[5];
    let mut enabled_count = 0u8;
    for bit in 0..X6_MAX_DPI_STAGES {
        if (mask & (1 << bit)) != 0 {
            enabled_count += 1;
        }
    }
    *dpi_count = enabled_count.clamp(1, X6_MAX_DPI_STAGES as u8);
    *active_dpi_index = buf[24].saturating_sub(1).min(*dpi_count - 1);

    for (i, stage) in dpi_stages.iter_mut().enumerate() {
        let lo = buf[8 + i];
        let hi = buf[16 + i];
        let color_off = 25 + 3 * i;
        stage.enabled = (mask & (1 << i)) != 0;
        // 50 DPI encodes as (0, 0), so decode whenever the stage is enabled or non-zero.
        if stage.enabled || lo != 0 || hi != 0 {
            stage.dpi = decode_x6_dpi(lo, hi);
        }
        if color_off + 2 < buf.len() {
            stage.color = [buf[color_off], buf[color_off + 1], buf[color_off + 2]];
        }
    }

    if (1..=3).contains(&buf[49]) {
        *dpi_indication_type = buf[49];
    }

    true
}

/// Builds Report `0x05` (13 bytes): Lighting mode/speed/brightness/color, L1 & L2 sleep timers, key response time.
/// Per `docs/protocols/beken-hid-v1.md`: speed is inverted (`9 - speed`) and non-static modes use brightness `8`.
pub fn build_light_power_report(profile: &X6Profile) -> [u8; LEN_REPORT_05] {
    let mut buf = [0u8; LEN_REPORT_05];
    buf[0] = REPORT_ID_LIGHT_POWER;
    buf[1] = 15; // Firmware logical frame length
    buf[2] = profile.onboard_slot.clamp(1, 5);

    let mode = profile.light.mode.wire_value();
    buf[3] = (mode << 4) & 0xF0;

    let sleep2 = profile.power.deep_sleep_minutes.clamp(1, 60);
    let wire_speed = (9u8)
        .saturating_sub(profile.light.speed.clamp(1, 8))
        .clamp(1, 8);
    let wire_brightness = if profile.light.mode == LightMode::Static {
        profile.light.brightness.clamp(1, 8)
    } else {
        8
    };

    buf[4] = (wire_speed & 0x0F) | (sleep2 & 0xF0);
    buf[5] = (wire_brightness & 0x0F) | ((sleep2 & 0x0F) << 4);
    buf[6] = profile.light.color[0];
    buf[7] = profile.light.color[1];
    buf[8] = profile.light.color[2];
    buf[9] = profile.power.light_off_minutes.clamp(1, 60);
    buf[10] = profile.sensor.key_response_ms.clamp(4, 50).div_ceil(2);

    let sum: u16 = buf[3..11].iter().map(|&b| u16::from(b)).sum();
    buf[11] = ((sum >> 8) & 0xFF) as u8;
    buf[12] = (sum & 0xFF) as u8;
    buf
}

/// Parses Report `0x05` (13 bytes) into LightSettings, PowerSettings, and key_response_ms.
pub fn parse_light_power_report(
    buf: &[u8],
    light: &mut LightSettings,
    power: &mut PowerSettings,
    key_response_ms: &mut u8,
) -> bool {
    if buf.len() < LEN_REPORT_05 || buf[0] != REPORT_ID_LIGHT_POWER {
        return false;
    }

    light.mode = LightMode::from_wire((buf[3] >> 4) & 0x0F);
    let wire_speed = (buf[4] & 0x0F).clamp(1, 8);
    light.speed = (9u8).saturating_sub(wire_speed).clamp(1, 8);
    light.brightness = (buf[5] & 0x0F).clamp(1, 8);
    light.color = [buf[6], buf[7], buf[8]];

    let sleep2 = (buf[4] & 0xF0) | ((buf[5] >> 4) & 0x0F);
    power.deep_sleep_minutes = sleep2.clamp(1, 60);
    power.light_off_minutes = buf[9].clamp(1, 60);

    let resp = buf[10].saturating_mul(2);
    *key_response_ms = resp.clamp(4, 50);
    true
}

/// Builds Report `0x06` (9 bytes): Polling Rate.
pub fn build_polling_rate_report(profile_id: u8, rate: PollingRate) -> [u8; LEN_REPORT_06] {
    let r = rate.wire_value();
    [
        REPORT_ID_POLLING_RATE,
        9,
        profile_id.clamp(1, 5),
        r,
        !r,
        0,
        0,
        0,
        0,
    ]
}

/// Parses Report `0x06` (9 bytes).
pub fn parse_polling_rate_report(buf: &[u8]) -> Option<PollingRate> {
    if buf.len() < 5 || buf[0] != REPORT_ID_POLLING_RATE {
        return None;
    }
    Some(PollingRate::from_wire(buf[3]))
}

/// Builds Report `0x08` (59 bytes): 18-slot button keymap.
pub fn build_keymap_report(profile_id: u8, buttons: &[ButtonSlot]) -> [u8; LEN_REPORT_08] {
    let mut buf = [0u8; LEN_REPORT_08];
    buf[0] = REPORT_ID_KEYMAP;
    buf[1] = 59;
    buf[2] = profile_id.clamp(1, 5);

    // Fill defaults first (`1 = Disabled`)
    for i in 0..18 {
        buf[3 + 3 * i] = 1;
    }

    for slot in buttons {
        let idx = usize::from(slot.slot_index);
        if idx < 18 {
            let off = 3 + 3 * idx;
            let mut wire = slot.action.to_wire();
            // Per `docs/protocols/beken-hid-v1.md`, Report 0x08 macro bindings set `code1 = 0, code2 = slot_index + 1`.
            if matches!(slot.action, ButtonAction::Macro { .. }) {
                wire.type_id = 18;
                wire.code1 = 0;
                wire.code2 = (idx + 1) as u8;
            }
            buf[off] = wire.type_id;
            buf[off + 1] = wire.code1;
            buf[off + 2] = wire.code2;
        }
    }

    let sum: u16 = buf[3..57].iter().map(|&b| u16::from(b)).sum();
    buf[57] = ((sum >> 8) & 0xFF) as u8;
    buf[58] = (sum & 0xFF) as u8;
    buf
}

/// Parses Report `0x08` (59 bytes) into an 18-slot `Vec<ButtonSlot>`.
pub fn parse_keymap_report(buf: &[u8]) -> Option<Vec<ButtonSlot>> {
    if buf.len() < LEN_REPORT_08 || buf[0] != REPORT_ID_KEYMAP {
        return None;
    }
    let mut slots = Vec::with_capacity(18);
    for i in 0..18 {
        let off = 3 + 3 * i;
        let wire = ActionWire::new(buf[off], buf[off + 1], buf[off + 2]);
        slots.push(ButtonSlot {
            slot_index: i as u8,
            action: ButtonAction::from_wire(wire),
        });
    }
    Some(slots)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputStatusEvent {
    /// Physical DPI+/DPI-/Cycle button pressed on the mouse (`0x03 0x10 0x10 <stage_1based>`).
    DpiStageChanged {
        stage_index: u8,
    },
    /// Physical Polling Rate cycle pressed on the mouse (`0x03 0x10 0x20 <rate_wire>`).
    PollingRateChanged(PollingRate),
    /// Battery state + level report (`0x03 0x10 0x40/0x41 <state> <level>`).
    Battery {
        percent: u8,
        charging: ChargingState,
    },
    /// Battery level-only report (`0x03 0x10 0x60 <level_1..10>`).
    BatteryLevel {
        percent: u8,
    },
    /// Physical LED Loop button pressed on the mouse (`0x03 0x10 0x70 <mode << 4>`).
    LightModeChanged(LightMode),
    /// Physical Profile switch pressed on the mouse (`0x03 0x10 0x80 <slot_1..5>`).
    ProfileSlotChanged(u8),
    /// Firmware write ACK (`0x03 0x10 0x50 <status> <report_id>`).
    ConfigAck {
        report_id: u8,
        status: u8,
    },
    OnlineHeartbeat,
}

fn decode_battery_percent(raw: u8) -> u8 {
    if raw <= 10 {
        raw.saturating_mul(10).min(100)
    } else {
        raw.min(100)
    }
}

/// Parses an asynchronous input report received from the `0x0A`/`0x03` listener endpoint.
/// Implements the opcode table documented in `docs/protocols/beken-hid-v1.md`.
pub fn parse_input_status_report(buf: &[u8]) -> Option<InputStatusEvent> {
    if buf.is_empty() {
        return None;
    }
    // Strip leading report ID 0x03 if present.
    let slice = if buf[0] == REPORT_ID_INPUT_STATUS && buf.len() >= 4 {
        &buf[1..]
    } else {
        buf
    };

    if slice.len() < 3 {
        return None;
    }

    match slice[1] {
        // 0x10: Physical DPI change (1..=8) or idle online heartbeat (0)
        0x10 => {
            let stage = slice[2];
            if (1..=8).contains(&stage) {
                Some(InputStatusEvent::DpiStageChanged {
                    stage_index: stage - 1,
                })
            } else {
                Some(InputStatusEvent::OnlineHeartbeat)
            }
        }
        // 0x20: Physical Polling Rate change
        0x20 => {
            if matches!(slice[2], 1 | 2 | 4 | 8) {
                Some(InputStatusEvent::PollingRateChanged(
                    PollingRate::from_wire(slice[2]),
                ))
            } else {
                None
            }
        }
        // 0x40 / 0x41: Battery state + level
        0x40 | 0x41 if slice.len() >= 4 => {
            let state = match slice[2] {
                1 => ChargingState::Discharging,
                2 => ChargingState::Full,
                3 => ChargingState::Charging,
                _ => ChargingState::Unknown,
            };
            Some(InputStatusEvent::Battery {
                percent: decode_battery_percent(slice[3]),
                charging: state,
            })
        }
        // 0x50: Config write ACK
        0x50 => {
            let report_id = slice.get(3).copied().unwrap_or(0);
            Some(InputStatusEvent::ConfigAck {
                report_id,
                status: slice[2],
            })
        }
        // 0x60: Battery level-only update (1..=10)
        0x60 if (1..=10).contains(&slice[2]) => Some(InputStatusEvent::BatteryLevel {
            percent: decode_battery_percent(slice[2]),
        }),
        // 0x70: Physical LED mode change
        0x70 => Some(InputStatusEvent::LightModeChanged(LightMode::from_wire(
            (slice[2] >> 4) & 0x0F,
        ))),
        // 0x80: Physical Onboard Profile switch (1..=5)
        0x80 if (1..=5).contains(&slice[2]) => Some(InputStatusEvent::ProfileSlotChanged(slice[2])),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::x6_state::{
        MacroActionKind, MacroDef, MacroInputSource, MacroPlaybackMode, MacroStep,
    };
    use crate::protocol::macro_codec::{encode_x6_macro_payload, encode_x6_macro_reports};

    #[test]
    fn dpi_encode_decode_roundtrip() {
        for dpi in (50..=26000).step_by(50) {
            let (lo, hi) = encode_x6_dpi(dpi);
            assert_eq!(decode_x6_dpi(lo, hi), dpi);
        }
        // Specific known values: 800 -> 15 (0x0F, 0), 26000 -> 519 (0x07, 0x02)
        assert_eq!(encode_x6_dpi(800), (15, 0));
        assert_eq!(encode_x6_dpi(26000), (0x07, 0x02));
    }

    #[test]
    fn dpi_sensor_report_roundtrip_and_checksum() {
        let mut profile = X6Profile {
            onboard_slot: 2,
            dpi_count: 4,
            active_dpi_index: 2,
            ..Default::default()
        };
        profile.dpi_stages[0].dpi = 400;
        profile.dpi_stages[1].dpi = 800;
        profile.dpi_stages[2].dpi = 1600;
        profile.dpi_stages[3].dpi = 3200;
        profile.sensor.lod = LodDistance::Mm2;
        profile.sensor.ripple_control = true;
        profile.sensor.angle_snap = true;
        profile.sensor.motion_sync = true;

        let pkt = build_dpi_sensor_report(&profile);
        assert_eq!(pkt[0], 0x04);
        assert_eq!(pkt[1], 56);
        assert_eq!(pkt[2], 2);
        assert_eq!(pkt[3], 0x11);
        assert_eq!(pkt[4], 0x11);
        assert_eq!(pkt[5], 0x0F); // 4 active stages bitmask
        assert_eq!(pkt[24], 3); // 1-based stage 3

        let expected_sum: u16 = pkt[3..50].iter().map(|&b| u16::from(b)).sum();
        assert_eq!(pkt[50], (expected_sum >> 8) as u8);
        assert_eq!(pkt[51], (expected_sum & 0xFF) as u8);

        let mut stages = profile.dpi_stages.clone();
        let mut cnt = 0;
        let mut idx = 0;
        let mut ind = 0;
        let mut sensor = SensorSettings::default();
        assert!(parse_dpi_sensor_report(
            &pkt,
            &mut stages,
            &mut cnt,
            &mut idx,
            &mut ind,
            &mut sensor
        ));
        assert_eq!(cnt, 4);
        assert_eq!(idx, 2);
        assert_eq!(stages[0].dpi, 400);
        assert_eq!(stages[3].dpi, 3200);
        assert_eq!(sensor.lod, LodDistance::Mm2);
        assert!(sensor.ripple_control);
        assert!(sensor.angle_snap);
        assert!(sensor.motion_sync);
    }

    #[test]
    fn light_power_report_roundtrip() {
        let mut profile = X6Profile::default();
        profile.light.mode = LightMode::Static;
        profile.light.brightness = 7;
        profile.light.speed = 5;
        profile.light.color = [10, 20, 30];
        profile.power.light_off_minutes = 15;
        profile.power.deep_sleep_minutes = 45;
        profile.sensor.key_response_ms = 12;

        let pkt = build_light_power_report(&profile);
        assert_eq!(pkt[0], 0x05);
        assert_eq!(pkt[3], 1 << 4); // Static = 1
        assert_eq!(pkt[4] & 0x0F, 4); // wire speed = 9 - 5 = 4
        assert_eq!(pkt[5] & 0x0F, 7); // brightness = 7
        assert_eq!(pkt[6..9], [10, 20, 30]);
        assert_eq!(pkt[9], 15);
        assert_eq!(pkt[10], 6);

        let mut light = LightSettings::default();
        let mut power = PowerSettings::default();
        let mut resp = 0;
        assert!(parse_light_power_report(
            &pkt, &mut light, &mut power, &mut resp
        ));
        assert_eq!(light.mode, LightMode::Static);
        assert_eq!(light.brightness, 7);
        assert_eq!(light.speed, 5);
        assert_eq!(light.color, [10, 20, 30]);
        assert_eq!(power.light_off_minutes, 15);
        assert_eq!(power.deep_sleep_minutes, 45);
        assert_eq!(resp, 12);
    }

    #[test]
    fn polling_rate_and_profile_reports() {
        let pr = build_polling_rate_report(1, PollingRate::Hz500);
        assert_eq!(pr, [0x06, 9, 1, 2, 0xFD, 0, 0, 0, 0]);
        assert_eq!(parse_polling_rate_report(&pr), Some(PollingRate::Hz500));

        let sp = build_set_profile_report(3);
        assert_eq!(sp, [0x0C, 10, 3, 0xFC, 5, 250]);
        assert_eq!(parse_profile_report(&sp), Some(3));
        // Real 6-byte hardware read reply observed on Attack Shark X6 (`/dev/hidraw5`)
        assert_eq!(
            parse_profile_report(&[0x0C, 0x0B, 0x01, 0x01, 0xFE, 0x05]),
            Some(1)
        );
        assert_eq!(
            parse_profile_report(&[0x0C, 0x0B, 0x01, 0x04, 0xFB, 0x05]),
            Some(4)
        );
    }

    #[test]
    fn keymap_report_roundtrip() {
        let mut profile = X6Profile::default();
        profile.set_button_action(
            6,
            ButtonAction::Shortcut {
                modifiers: 0x01,
                key_usage: 6,
            },
        );
        profile.set_button_action(7, ButtonAction::Macro { slot: 2 });

        let pkt = build_keymap_report(1, &profile.buttons);
        assert_eq!(pkt[0], 0x08);
        assert_eq!(pkt[1], 59);
        let parsed = parse_keymap_report(&pkt).unwrap();
        assert_eq!(
            parsed[6].action,
            ButtonAction::Shortcut {
                modifiers: 0x01,
                key_usage: 6
            }
        );
        // Slot 7 encodes wire code2 = slot_index + 1 = 8 on Attack Shark X6 firmware
        assert_eq!(parsed[7].action, ButtonAction::Macro { slot: 8 });
    }

    #[test]
    fn macro_encoding_and_chunks() {
        let macro_def = MacroDef {
            id: "m1".into(),
            name: "JumpShot".into(),
            playback_mode: MacroPlaybackMode::RepeatCount,
            repeat_count: 2,
            steps: vec![
                MacroStep {
                    source: MacroInputSource::Keyboard,
                    kind: MacroActionKind::KeyDown,
                    code: 0x2C,
                    label: "Space".into(),
                    delay_ms: 20,
                },
                MacroStep {
                    source: MacroInputSource::Keyboard,
                    kind: MacroActionKind::KeyUp,
                    code: 0x2C,
                    label: "Space".into(),
                    delay_ms: 20,
                },
            ],
        };
        let payload = encode_x6_macro_payload(&macro_def);
        assert_eq!(payload[0], 0);
        assert_eq!(payload[4], 2);
        assert_eq!(payload[25], 2);
        assert_eq!(payload[26], 2);
        assert_eq!(payload[27], 0x2C);
        assert_eq!(payload[28], 0x82);
        assert_eq!(payload[29], 0x2C);

        let chunks = encode_x6_macro_reports(1, &macro_def);
        assert_eq!(chunks[0][0..4], [0x09, 64, 1, 0]);
        assert_eq!(chunks[1][0..4], [0x09, 64, 1, 1]);
        assert_eq!(chunks[2][0..4], [0x09, 12, 1, 2]);
    }

    #[test]
    fn x6_defaults_and_special_keycodes_match_firmware() {
        use crate::model::x6_state::default_x6_buttons;
        use crate::protocol::keycodes::{MOD_CTRL, MOD_SHIFT};

        let buttons = default_x6_buttons();
        assert_eq!(buttons[6].action, ButtonAction::Forward);
        assert_eq!(buttons[7].action, ButtonAction::Backward);
        assert_eq!(buttons[16].action, ButtonAction::ScrollDown);
        assert_eq!(buttons[17].action, ButtonAction::ScrollUp);

        assert_eq!(
            ButtonAction::PollingRateCycle.to_wire(),
            ActionWire::simple(43)
        );
        assert_eq!(
            ButtonAction::BrowserFavorites.to_wire(),
            ActionWire::new(17, MOD_CTRL | MOD_SHIFT, 18)
        );

        let mut p = X6Profile::default();
        p.light.mode = LightMode::StaticDpi;
        p.light.brightness = 3; // Non-static modes force wire brightness = 8
        p.light.speed = 6; // Wire speed = 9 - 6 = 3
        let pkt = build_light_power_report(&p);
        assert_eq!(pkt[3], 5 << 4);
        assert_eq!(pkt[4] & 0x0F, 3);
        assert_eq!(pkt[5] & 0x0F, 8);
    }

    #[test]
    fn legacy_config_serde_aliases_deserialize() {
        let m1: LightMode = serde_json::from_str("\"SingleColorCycle\"").unwrap();
        assert_eq!(m1, LightMode::Neon);
        let m2: LightMode = serde_json::from_str("\"RainbowCycle\"").unwrap();
        assert_eq!(m2, LightMode::ColorBreathing);
        let p: PowerSettings = serde_json::from_str(
            r#"{"light_off_minutes":2,"deep_sleep_minutes":15,"move_wake":true}"#,
        )
        .unwrap();
        assert_eq!(p.light_off_minutes, 2);
        assert_eq!(p.deep_sleep_minutes, 15);
    }

    #[test]
    fn min_50_dpi_and_disabled_stages_roundtrip() {
        let mut profile = X6Profile {
            dpi_count: 3,
            active_dpi_index: 0,
            ..Default::default()
        };
        profile.dpi_stages[0].dpi = 50; // Encodes as (0, 0)
        profile.dpi_stages[5].dpi = 12800; // Disabled stage should still persist

        let pkt = build_dpi_sensor_report(&profile);
        assert_eq!(pkt[8], 0);
        assert_eq!(pkt[16], 0);

        let mut stages = X6Profile::default().dpi_stages;
        stages[0].dpi = 1600; // Ensure stale 1600 gets overwritten by 50
        let mut cnt = 0;
        let mut idx = 0;
        let mut ind = 0;
        let mut sensor = SensorSettings::default();
        assert!(parse_dpi_sensor_report(
            &pkt,
            &mut stages,
            &mut cnt,
            &mut idx,
            &mut ind,
            &mut sensor
        ));
        assert_eq!(cnt, 3);
        assert_eq!(stages[0].dpi, 50);
        assert!(stages[0].enabled);
        assert_eq!(stages[5].dpi, 12800);
        assert!(!stages[5].enabled);
    }

    #[test]
    fn input_status_hardware_events_parse() {
        assert_eq!(
            parse_input_status_report(&[0x03, 0x10, 0x10, 0x03, 0x00]),
            Some(InputStatusEvent::DpiStageChanged { stage_index: 2 })
        );
        assert_eq!(
            parse_input_status_report(&[0x03, 0x10, 0x10, 0x00, 0x00]),
            Some(InputStatusEvent::OnlineHeartbeat)
        );
        assert_eq!(
            parse_input_status_report(&[0x03, 0x10, 0x20, 0x02, 0x00]),
            Some(InputStatusEvent::PollingRateChanged(PollingRate::Hz500))
        );
        assert_eq!(
            parse_input_status_report(&[0x03, 0x10, 0x40, 0x01, 0x09]),
            Some(InputStatusEvent::Battery {
                percent: 90,
                charging: ChargingState::Discharging
            })
        );
        assert_eq!(
            parse_input_status_report(&[0x03, 0x10, 0x50, 0x00, 0x04]),
            Some(InputStatusEvent::ConfigAck {
                report_id: 0x04,
                status: 0
            })
        );
        assert_eq!(
            parse_input_status_report(&[0x03, 0x10, 0x60, 0x08, 0x00]),
            Some(InputStatusEvent::BatteryLevel { percent: 80 })
        );
        assert_eq!(
            parse_input_status_report(&[0x03, 0x10, 0x70, 0x50, 0x00]),
            Some(InputStatusEvent::LightModeChanged(LightMode::StaticDpi))
        );
        assert_eq!(
            parse_input_status_report(&[0x03, 0x10, 0x80, 0x02, 0x00]),
            Some(InputStatusEvent::ProfileSlotChanged(2))
        );
    }

    #[test]
    fn beken_v1_clamps_paw3950_lod_07mm_and_sanitizes_corrupt_profiles() {
        let mut p = X6Profile {
            name: "  ".into(),
            onboard_slot: 9,
            dpi_count: 0,
            active_dpi_index: 99,
            buttons: Vec::new(),
            ..Default::default()
        };
        p.sensor.lod = LodDistance::Mm07;
        p.sanitize();

        assert_eq!(p.onboard_slot, 5);
        assert_eq!(p.dpi_count, 1);
        assert_eq!(p.active_dpi_index, 0);
        assert!(p.left_click_count() >= 1);

        let pkt = build_dpi_sensor_report(&p);
        // Must encode 0 (1 mm), never 2, for Beken HID v1 firmware safety.
        assert_eq!((pkt[3] >> 4) & 0x0F, 0);
    }
}
