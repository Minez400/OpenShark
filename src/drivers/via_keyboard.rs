use hidapi::HidApi;

use crate::core::error::OpenSharkError;
use crate::core::io::{LinuxHidrawIo, RawHidIo};
use crate::core::spec::DeviceKind;

pub const VIA_USAGE_PAGE: u16 = 0xFF60;
pub const VIA_USAGE_ID: u16 = 0x0061;
pub const VIA_PACKET_LEN: usize = 32;

pub const CMD_GET_PROTOCOL_VERSION: u8 = 0x01;
pub const CMD_DYNAMIC_KEYMAP_GET_KEYCODE: u8 = 0x04;
pub const CMD_DYNAMIC_KEYMAP_SET_KEYCODE: u8 = 0x05;
pub const CMD_CUSTOM_SET_VALUE: u8 = 0x07;
pub const CMD_CUSTOM_GET_VALUE: u8 = 0x08;
pub const CMD_CUSTOM_SAVE: u8 = 0x09;
pub const CMD_DYNAMIC_KEYMAP_GET_LAYER_COUNT: u8 = 0x11;

pub const VIA_CH_QMK_RGB_MATRIX: u8 = 0x03;
pub const RGB_VAL_BRIGHTNESS: u8 = 0x01;
pub const RGB_VAL_EFFECT: u8 = 0x02;
pub const RGB_VAL_SPEED: u8 = 0x03;
pub const RGB_VAL_COLOR: u8 = 0x04;

#[derive(Debug, Clone)]
pub struct ViaDiscoveredDevice {
    pub vid: u16,
    pub pid: u16,
    pub manufacturer: String,
    pub product: String,
    pub path: String,
}

#[derive(Debug, Clone)]
pub struct ViaKeyboardInfo {
    pub vid: u16,
    pub pid: u16,
    pub product: String,
    pub path: String,
    pub protocol_version: u16,
    pub layer_count: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViaRgbState {
    pub brightness: u8,
    pub effect: u8,
    pub speed: u8,
    pub hue: u8,
    pub sat: u8,
}

impl Default for ViaRgbState {
    fn default() -> Self {
        Self {
            brightness: 200,
            effect: 1,
            speed: 128,
            hue: 140,
            sat: 230,
        }
    }
}

/// Clean-room QMK / VIA Raw HID keyboard driver (`docs/protocols/via-raw-hid.md`).
pub struct ViaKeyboardDriver {
    io: Box<dyn RawHidIo>,
}

impl ViaKeyboardDriver {
    #[cfg(test)]
    pub fn from_raw_io(io: Box<dyn RawHidIo>) -> Self {
        Self { io }
    }

    /// Auto-discovers any QMK/VIA-compatible keyboard connected via Linux `hidraw` (`0xFF60:0x0061`).
    pub fn discover_devices() -> Vec<ViaDiscoveredDevice> {
        let Ok(api) = HidApi::new() else {
            return Vec::new();
        };
        api.device_list()
            .filter(|d| d.usage_page() == VIA_USAGE_PAGE && d.usage() == VIA_USAGE_ID)
            .map(|d| ViaDiscoveredDevice {
                vid: d.vendor_id(),
                pid: d.product_id(),
                manufacturer: d.manufacturer_string().unwrap_or("").to_string(),
                product: d
                    .product_string()
                    .filter(|s| !s.is_empty())
                    .unwrap_or("QMK/VIA Keyboard")
                    .to_string(),
                path: d.path().to_string_lossy().into_owned(),
            })
            .collect()
    }

    pub fn connect_first() -> Result<(Self, ViaKeyboardInfo), OpenSharkError> {
        let api = HidApi::new().map_err(|e| OpenSharkError::HidInit(e.to_string()))?;
        let Some(dev) = api
            .device_list()
            .find(|d| d.usage_page() == VIA_USAGE_PAGE && d.usage() == VIA_USAGE_ID)
        else {
            return Err(OpenSharkError::DeviceNotFound(DeviceKind::Keyboard));
        };

        let product = dev
            .product_string()
            .filter(|s| !s.is_empty())
            .unwrap_or("QMK/VIA Keyboard")
            .to_string();
        let path = dev.path().to_string_lossy().into_owned();
        let vid = dev.vendor_id();
        let pid = dev.product_id();

        let handle = dev
            .open_device(&api)
            .map_err(|e| OpenSharkError::Io(format!("open VIA keyboard ({path}): {e}")))?;
        let driver = Self {
            io: Box::new(LinuxHidrawIo::new(handle, None)),
        };

        let protocol_version = driver.get_protocol_version().unwrap_or(0);
        let layer_count = driver.get_layer_count().unwrap_or(4).clamp(1, 16);

        Ok((
            driver,
            ViaKeyboardInfo {
                vid,
                pid,
                product,
                path,
                protocol_version,
                layer_count,
            },
        ))
    }

    fn raw_exchange(
        &self,
        cmd: u8,
        payload: &[u8],
    ) -> Result<[u8; VIA_PACKET_LEN], OpenSharkError> {
        // HID output write requires a leading 0x00 Report ID byte for unnumbered reports.
        let mut out = [0u8; VIA_PACKET_LEN + 1];
        out[0] = 0x00;
        out[1] = cmd;
        let n = payload.len().min(VIA_PACKET_LEN - 1);
        out[2..2 + n].copy_from_slice(&payload[..n]);
        self.io.write_output(&out).map_err(OpenSharkError::Io)?;

        let mut resp = [0u8; VIA_PACKET_LEN];
        let read_n = self
            .io
            .read_input_timeout(&mut resp, 350)
            .map_err(OpenSharkError::Io)?;
        if read_n == 0 {
            return Err(OpenSharkError::Timeout {
                context: format!("VIA cmd 0x{cmd:02X}"),
            });
        }
        if resp[0] == 0xFF {
            return Err(OpenSharkError::UnsupportedCommand { opcode: cmd });
        }
        Ok(resp)
    }

    pub fn get_protocol_version(&self) -> Result<u16, OpenSharkError> {
        let r = self.raw_exchange(CMD_GET_PROTOCOL_VERSION, &[])?;
        Ok(u16::from_be_bytes([r[1], r[2]]))
    }

    pub fn get_layer_count(&self) -> Result<u8, OpenSharkError> {
        let r = self.raw_exchange(CMD_DYNAMIC_KEYMAP_GET_LAYER_COUNT, &[])?;
        Ok(r[1].clamp(1, 16))
    }

    pub fn get_keycode(&self, layer: u8, row: u8, col: u8) -> Result<u16, OpenSharkError> {
        let r = self.raw_exchange(CMD_DYNAMIC_KEYMAP_GET_KEYCODE, &[layer, row, col])?;
        Ok(u16::from_be_bytes([r[4], r[5]]))
    }

    pub fn set_keycode(
        &self,
        layer: u8,
        row: u8,
        col: u8,
        keycode: u16,
    ) -> Result<(), OpenSharkError> {
        let [hi, lo] = keycode.to_be_bytes();
        let _ = self.raw_exchange(CMD_DYNAMIC_KEYMAP_SET_KEYCODE, &[layer, row, col, hi, lo])?;
        Ok(())
    }

    pub fn read_rgb_matrix(&self) -> Result<ViaRgbState, OpenSharkError> {
        let b = self.raw_exchange(
            CMD_CUSTOM_GET_VALUE,
            &[VIA_CH_QMK_RGB_MATRIX, RGB_VAL_BRIGHTNESS],
        )?;
        let e = self.raw_exchange(
            CMD_CUSTOM_GET_VALUE,
            &[VIA_CH_QMK_RGB_MATRIX, RGB_VAL_EFFECT],
        )?;
        let s = self.raw_exchange(
            CMD_CUSTOM_GET_VALUE,
            &[VIA_CH_QMK_RGB_MATRIX, RGB_VAL_SPEED],
        )?;
        let c = self.raw_exchange(
            CMD_CUSTOM_GET_VALUE,
            &[VIA_CH_QMK_RGB_MATRIX, RGB_VAL_COLOR],
        )?;
        Ok(ViaRgbState {
            brightness: b[3],
            effect: e[3],
            speed: s[3],
            hue: c[3],
            sat: c[4],
        })
    }

    pub fn write_rgb_matrix(&self, rgb: &ViaRgbState) -> Result<(), OpenSharkError> {
        let _ = self.raw_exchange(
            CMD_CUSTOM_SET_VALUE,
            &[VIA_CH_QMK_RGB_MATRIX, RGB_VAL_BRIGHTNESS, rgb.brightness],
        )?;
        let _ = self.raw_exchange(
            CMD_CUSTOM_SET_VALUE,
            &[VIA_CH_QMK_RGB_MATRIX, RGB_VAL_EFFECT, rgb.effect],
        )?;
        let _ = self.raw_exchange(
            CMD_CUSTOM_SET_VALUE,
            &[VIA_CH_QMK_RGB_MATRIX, RGB_VAL_SPEED, rgb.speed],
        )?;
        let _ = self.raw_exchange(
            CMD_CUSTOM_SET_VALUE,
            &[VIA_CH_QMK_RGB_MATRIX, RGB_VAL_COLOR, rgb.hue, rgb.sat],
        )?;
        let _ = self.raw_exchange(CMD_CUSTOM_SAVE, &[VIA_CH_QMK_RGB_MATRIX])?;
        Ok(())
    }
}

/// Curated QMK keycode catalog for clean keyboard remapping UI and CLI parsing.
pub const QMK_QUICK_KEYCODES: &[(u16, &str)] = &[
    (0x0000, "NO"),
    (0x0001, "TRNS"),
    (0x0029, "Esc"),
    (0x002B, "Tab"),
    (0x0039, "Caps"),
    (0x0028, "Enter"),
    (0x002A, "Bksp"),
    (0x002C, "Space"),
    (0x004C, "Del"),
    (0x004A, "Home"),
    (0x004D, "End"),
    (0x004B, "PgUp"),
    (0x004E, "PgDn"),
    (0x0052, "Up"),
    (0x0051, "Down"),
    (0x0050, "Left"),
    (0x004F, "Right"),
    (0x00E0, "LCtrl"),
    (0x00E1, "LShift"),
    (0x00E2, "LAlt"),
    (0x00E3, "LSuper"),
    (0x00E4, "RCtrl"),
    (0x00E5, "RShift"),
    (0x00E6, "RAlt"),
    (0x00A8, "Mute"),
    (0x00A9, "Vol+"),
    (0x00AA, "Vol-"),
    (0x00AE, "Play"),
    (0x00AB, "Next"),
    (0x00AC, "Prev"),
    (0x5221, "MO(1)"),
    (0x5222, "MO(2)"),
    (0x5223, "MO(3)"),
    (0x5261, "TG(1)"),
    (0x5262, "TG(2)"),
];

/// Converts a 16-bit QMK keycode into a compact human-readable keycap label.
pub fn qmk_keycode_label(kc: u16) -> String {
    if let Some((_, lbl)) = QMK_QUICK_KEYCODES.iter().find(|(code, _)| *code == kc) {
        return (*lbl).to_string();
    }
    match kc {
        0x0004..=0x001D => ((b'A' + (kc - 0x0004) as u8) as char).to_string(),
        0x001E..=0x0026 => ((b'1' + (kc - 0x001E) as u8) as char).to_string(),
        0x0027 => "0".to_string(),
        0x003A..=0x0045 => format!("F{}", kc - 0x003A + 1),
        0x002D => "-".to_string(),
        0x002E => "=".to_string(),
        0x002F => "[".to_string(),
        0x0030 => "]".to_string(),
        0x0031 => "\\".to_string(),
        0x0033 => ";".to_string(),
        0x0034 => "'".to_string(),
        0x0035 => "`".to_string(),
        0x0036 => ",".to_string(),
        0x0037 => ".".to_string(),
        0x0038 => "/".to_string(),
        0x5220..=0x523F => format!("MO({})", kc - 0x5220),
        0x5260..=0x527F => format!("TG({})", kc - 0x5260),
        other => format!("0x{other:04X}"),
    }
}

/// Converts `[R, G, B]` into QMK 8-bit `(hue, saturation)` (`0..=255`).
pub fn rgb_to_qmk_hsv(rgb: [u8; 3]) -> (u8, u8) {
    let r = f32::from(rgb[0]) / 255.0;
    let g = f32::from(rgb[1]) / 255.0;
    let b = f32::from(rgb[2]) / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;

    let h = if d <= f32::EPSILON {
        0.0
    } else if (max - r).abs() <= f32::EPSILON {
        ((g - b) / d).rem_euclid(6.0) / 6.0
    } else if (max - g).abs() <= f32::EPSILON {
        (((b - r) / d) + 2.0) / 6.0
    } else {
        (((r - g) / d) + 4.0) / 6.0
    };
    let s = if max <= f32::EPSILON { 0.0 } else { d / max };
    ((h * 255.0).round() as u8, (s * 255.0).round() as u8)
}

/// Converts QMK 8-bit `(hue, sat, val)` into `[R, G, B]`.
pub fn qmk_hsv_to_rgb(hue: u8, sat: u8, val: u8) -> [u8; 3] {
    let h = (f32::from(hue) / 255.0) * 6.0;
    let s = f32::from(sat) / 255.0;
    let v = f32::from(val) / 255.0;
    let c = v * s;
    let x = c * (1.0 - ((h % 2.0) - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match h.floor() as u8 % 6 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    [
        ((r + m) * 255.0).round() as u8,
        ((g + m) * 255.0).round() as u8,
        ((b + m) * 255.0).round() as u8,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::io::mock::MockHidIo;

    fn padded(bytes: &[u8]) -> Vec<u8> {
        let mut out = vec![0u8; VIA_PACKET_LEN];
        out[..bytes.len()].copy_from_slice(bytes);
        out
    }

    #[test]
    fn via_mock_protocol_keymap_and_rgb_roundtrip() {
        let mock = MockHidIo::default();
        // Queue deterministic firmware replies in command order:
        mock.push_input(padded(&[CMD_GET_PROTOCOL_VERSION, 0x00, 0x0C])); // v12
        mock.push_input(padded(&[CMD_DYNAMIC_KEYMAP_GET_LAYER_COUNT, 4]));
        mock.push_input(padded(&[
            CMD_DYNAMIC_KEYMAP_GET_KEYCODE,
            0,
            1,
            2,
            0x00,
            0x04,
        ])); // KC_A
        mock.push_input(padded(&[
            CMD_DYNAMIC_KEYMAP_SET_KEYCODE,
            0,
            1,
            2,
            0x00,
            0x05,
        ])); // KC_B
        mock.push_input(padded(&[
            CMD_CUSTOM_GET_VALUE,
            VIA_CH_QMK_RGB_MATRIX,
            1,
            180,
        ]));
        mock.push_input(padded(&[CMD_CUSTOM_GET_VALUE, VIA_CH_QMK_RGB_MATRIX, 2, 6]));
        mock.push_input(padded(&[
            CMD_CUSTOM_GET_VALUE,
            VIA_CH_QMK_RGB_MATRIX,
            3,
            120,
        ]));
        mock.push_input(padded(&[
            CMD_CUSTOM_GET_VALUE,
            VIA_CH_QMK_RGB_MATRIX,
            4,
            90,
            240,
        ]));
        // 5 acks for write_rgb_matrix (4 sets + 1 save)
        for _ in 0..5 {
            mock.push_input(padded(&[CMD_CUSTOM_SET_VALUE]));
        }

        let driver = ViaKeyboardDriver::from_raw_io(Box::new(mock));
        assert_eq!(driver.get_protocol_version().unwrap(), 12);
        assert_eq!(driver.get_layer_count().unwrap(), 4);
        assert_eq!(driver.get_keycode(0, 1, 2).unwrap(), 0x0004);
        assert_eq!(qmk_keycode_label(0x0004), "A");
        driver.set_keycode(0, 1, 2, 0x0005).unwrap();

        let rgb = driver.read_rgb_matrix().unwrap();
        assert_eq!(rgb.brightness, 180);
        assert_eq!(rgb.effect, 6);
        assert_eq!(rgb.speed, 120);
        assert_eq!((rgb.hue, rgb.sat), (90, 240));
        driver.write_rgb_matrix(&rgb).unwrap();

        let (h, s) = rgb_to_qmk_hsv([0, 255, 0]);
        let back = qmk_hsv_to_rgb(h, s, 255);
        assert!(back[1] >= 250 && back[0] < 10 && back[2] < 10);

        // Unhandled command (0xFF) must return an error instead of garbage zeros.
        let mock_err = MockHidIo::default();
        mock_err.push_input(padded(&[0xFF]));
        let drv_err = ViaKeyboardDriver::from_raw_io(Box::new(mock_err));
        assert!(drv_err.read_rgb_matrix().is_err());
    }
}
