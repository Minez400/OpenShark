use hidapi::HidApi;

use crate::core::error::OpenSharkError;
use crate::core::io::{LinuxHidrawIo, RawHidIo};
use crate::core::registry::DeviceRegistry;
use crate::core::spec::{DeviceKind, DeviceSpec, DriverFamily};
use crate::model::x6_state::{LodDistance, PollingRate};

pub const COMPX_REPORT_ID: u8 = 0x08;
pub const COMPX_FRAME_LEN: usize = 17;
pub const COMPX_CHECKSUM_BASE: u8 = 0x55;

pub const OP_BATTERY_STATUS: u8 = 0x04;
pub const OP_WRITE_REGISTER: u8 = 0x07;
pub const OP_READ_REGISTER: u8 = 0x08;

pub const REG_POLLING_RATE: u16 = 0x0000;
pub const REG_DPI_COUNT: u16 = 0x0002;
pub const REG_ACTIVE_DPI: u16 = 0x0004;
pub const REG_LOD: u16 = 0x000A;
pub const REG_DEBOUNCE_MS: u16 = 0x00A9;
pub const REG_MOTION_SYNC: u16 = 0x00AB;
pub const REG_ANGLE_SNAP: u16 = 0x00AF;
pub const REG_RIPPLE_CONTROL: u16 = 0x00B1;

/// Computes the CompX 17-byte frame checksum: `(0x55 - sum(bytes[0..16])) & 0xFF`.
pub fn compx_checksum(prefix: &[u8]) -> u8 {
    let sum = prefix
        .iter()
        .take(COMPX_FRAME_LEN - 1)
        .fold(0u8, |acc, &b| acc.wrapping_add(b));
    COMPX_CHECKSUM_BASE.wrapping_sub(sum)
}

/// Builds a 17-byte CompX HID command frame (`docs/protocols/compx-hid.md`).
pub fn build_compx_frame(opcode: u8, addr: u16, payload: &[u8]) -> [u8; COMPX_FRAME_LEN] {
    let mut buf = [0u8; COMPX_FRAME_LEN];
    buf[0] = COMPX_REPORT_ID;
    buf[1] = opcode;
    buf[2] = 0x00;
    buf[3] = (addr >> 8) as u8;
    buf[4] = (addr & 0xFF) as u8;
    let len = payload.len().min(10);
    buf[5] = len as u8;
    buf[6..6 + len].copy_from_slice(&payload[..len]);
    buf[16] = compx_checksum(&buf[..16]);
    buf
}

/// Validates a received 17-byte CompX response frame's report ID and checksum.
pub fn verify_compx_frame(frame: &[u8]) -> bool {
    frame.len() >= COMPX_FRAME_LEN
        && frame[0] == COMPX_REPORT_ID
        && frame[16] == compx_checksum(&frame[..16])
}

/// Encodes a single setting byte as a CompX `(value, 0x55 - value)` inverse pair.
pub fn encode_value_pair(val: u8) -> [u8; 2] {
    [val, COMPX_CHECKSUM_BASE.wrapping_sub(val)]
}

#[derive(Debug, Clone)]
pub struct CompXBattery {
    pub percent: u8,
    pub charging: bool,
    pub voltage_mv: Option<u16>,
}

/// Clean-room driver for CompX (`CX52850`/`BK3633`) 1K/4K/8K wireless gaming mice.
pub struct CompXDriver {
    io: Box<dyn RawHidIo>,
    pub spec: DeviceSpec,
}

impl CompXDriver {
    #[cfg(test)]
    pub fn from_raw_io(io: Box<dyn RawHidIo>, spec: DeviceSpec) -> Self {
        Self { io, spec }
    }

    /// Discovers and opens the first connected CompX mouse registered in `DeviceRegistry`.
    pub fn connect_first() -> Result<Self, OpenSharkError> {
        let registry = DeviceRegistry::load();
        Self::connect_first_with_registry(&registry)
    }

    pub fn connect_first_with_registry(registry: &DeviceRegistry) -> Result<Self, OpenSharkError> {
        let api = HidApi::new().map_err(|e| OpenSharkError::HidInit(e.to_string()))?;

        for dev in api.device_list() {
            for (spec, usb) in registry.match_usb(dev.vendor_id(), dev.product_id()) {
                if spec.driver != DriverFamily::CompXHid {
                    continue;
                }
                let is_vendor_ch = dev.usage_page() == usb.usage_page_comm
                    && (dev.usage() == 0x0002 || dev.usage() == 0);
                if is_vendor_ch || dev.interface_number() == 1 {
                    let handle = dev
                        .open_device(&api)
                        .map_err(|e| OpenSharkError::Io(format!("open CompX HID device: {e}")))?;
                    return Ok(Self {
                        io: Box::new(LinuxHidrawIo::new(handle, None)),
                        spec: spec.clone(),
                    });
                }
            }
        }
        Err(OpenSharkError::DeviceNotFound(DeviceKind::Mouse))
    }

    fn exchange(
        &self,
        frame: &[u8; COMPX_FRAME_LEN],
    ) -> Result<[u8; COMPX_FRAME_LEN], OpenSharkError> {
        self.io
            .send_feature_report(frame)
            .map_err(OpenSharkError::Io)?;
        let mut resp = [0u8; COMPX_FRAME_LEN];
        resp[0] = COMPX_REPORT_ID;
        let n = self
            .io
            .get_feature_report(&mut resp)
            .map_err(OpenSharkError::Io)?;
        if n < COMPX_FRAME_LEN {
            return Err(OpenSharkError::Io(format!(
                "Short CompX response ({n} bytes)"
            )));
        }
        if !verify_compx_frame(&resp) {
            return Err(OpenSharkError::ProtocolChecksum { device: "CompX" });
        }
        Ok(resp)
    }

    pub fn read_battery(&self) -> Result<CompXBattery, OpenSharkError> {
        let req = build_compx_frame(OP_BATTERY_STATUS, 0x0000, &[]);
        let resp = self.exchange(&req)?;
        let percent = resp[6].min(100);
        let charging = resp[7] != 0;
        let mv = u16::from_be_bytes([resp[8], resp[9]]);
        Ok(CompXBattery {
            percent,
            charging,
            voltage_mv: (mv > 2500).then_some(mv),
        })
    }

    pub fn read_register_pair(&self, addr: u16) -> Result<u8, OpenSharkError> {
        let req = build_compx_frame(OP_READ_REGISTER, addr, &[0x02]);
        let resp = self.exchange(&req)?;
        Ok(resp[6])
    }

    pub fn write_register_pair(&self, addr: u16, value: u8) -> Result<(), OpenSharkError> {
        let pair = encode_value_pair(value);
        let req = build_compx_frame(OP_WRITE_REGISTER, addr, &pair);
        let _ = self.exchange(&req)?;
        Ok(())
    }

    pub fn set_polling_rate(&self, rate: PollingRate) -> Result<(), OpenSharkError> {
        self.write_register_pair(REG_POLLING_RATE, rate.compx_wire_value())
    }

    pub fn set_dpi_stage_count(&self, count: u8) -> Result<(), OpenSharkError> {
        let max = self.spec.capabilities.dpi_stages.clamp(1, 6);
        self.write_register_pair(REG_DPI_COUNT, count.clamp(1, max))
    }

    pub fn set_active_dpi_index(&self, index: u8, stage_count: u8) -> Result<(), OpenSharkError> {
        let clamped = index.min(stage_count.clamp(1, 6).saturating_sub(1));
        self.write_register_pair(REG_ACTIVE_DPI, clamped)
    }

    pub fn set_lod(&self, lod: LodDistance) -> Result<(), OpenSharkError> {
        let code = match lod {
            LodDistance::Mm07 => 0,
            LodDistance::Mm1 => 1,
            LodDistance::Mm2 => 2,
        };
        self.write_register_pair(REG_LOD, code)
    }

    pub fn set_debounce_ms(&self, ms: u8) -> Result<(), OpenSharkError> {
        let min = self.spec.capabilities.debounce_min_ms;
        let max = self.spec.capabilities.debounce_max_ms.max(min);
        self.write_register_pair(REG_DEBOUNCE_MS, ms.clamp(min, max))
    }

    pub fn set_sensor_flags(
        &self,
        motion_sync: bool,
        angle_snap: bool,
        ripple: bool,
    ) -> Result<(), OpenSharkError> {
        self.write_register_pair(REG_MOTION_SYNC, u8::from(motion_sync))?;
        self.write_register_pair(REG_ANGLE_SNAP, u8::from(angle_snap))?;
        self.write_register_pair(REG_RIPPLE_CONTROL, u8::from(ripple))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::io::mock::MockHidIo;

    #[test]
    fn compx_frame_checksum_and_roundtrip() {
        let frame = build_compx_frame(
            OP_WRITE_REGISTER,
            REG_POLLING_RATE,
            &encode_value_pair(0x40),
        );
        assert_eq!(frame[0], COMPX_REPORT_ID);
        assert_eq!(frame[1], OP_WRITE_REGISTER);
        assert_eq!(frame[5], 2);
        assert_eq!(frame[6], 0x40);
        assert_eq!(frame[7], 0x15); // 0x55 - 0x40
        assert!(verify_compx_frame(&frame));
    }

    #[test]
    fn compx_mock_battery_and_8k_polling_rate() {
        let reg = DeviceRegistry::load();
        let r2 = reg
            .all_specs()
            .iter()
            .find(|s| s.id == "attack-shark-r2")
            .unwrap()
            .clone();

        let bat_resp = build_compx_frame(OP_BATTERY_STATUS, 0, &[84, 1, 0x10, 0x36]);
        let mock = MockHidIo::default().with_feature(COMPX_REPORT_ID, bat_resp.to_vec());
        let driver = CompXDriver::from_raw_io(Box::new(mock), r2);

        let bat = driver.read_battery().unwrap();
        assert_eq!(bat.percent, 84);
        assert!(bat.charging);
        assert_eq!(bat.voltage_mv, Some(0x1036));

        driver.set_polling_rate(PollingRate::Hz8000).unwrap();
        driver.set_lod(LodDistance::Mm07).unwrap();
        driver.set_debounce_ms(2).unwrap();
        driver.set_sensor_flags(true, false, true).unwrap();
        assert_eq!(driver.read_register_pair(REG_POLLING_RATE).unwrap(), 84);
    }
}
