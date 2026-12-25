use std::collections::{BTreeMap, BTreeSet};

use crate::drivers::via_keyboard::{ViaKeyboardInfo, ViaRgbState};

#[derive(Debug, Clone)]
pub struct KeyboardUiState {
    pub connected: Option<ViaKeyboardInfo>,
    pub layer: u8,
    pub selected_key: (u8, u8),
    pub keymap: BTreeMap<(u8, u8, u8), u16>,
    pub dirty_keys: BTreeSet<(u8, u8, u8)>,
    pub dirty_rgb: bool,
    pub rgb: ViaRgbState,
    pub busy: bool,
    // Hall-Effect / Rapid Trigger preview controls (when capabilities.has_hall_effect == true)
    pub actuation_tenths_mm: u8,
    pub rapid_trigger: bool,
    pub rt_sensitivity_tenths_mm: u8,
    pub socd_snap_tap: bool,
}

impl KeyboardUiState {
    pub fn has_dirty(&self) -> bool {
        !self.dirty_keys.is_empty() || self.dirty_rgb
    }

    pub fn clear_dirty(&mut self) {
        self.dirty_keys.clear();
        self.dirty_rgb = false;
    }
}

impl Default for KeyboardUiState {
    fn default() -> Self {
        let mut keymap = BTreeMap::new();
        for (r_idx, row) in ANSI_75_ROWS.iter().enumerate() {
            for (c_idx, &(_, _, kc)) in row.iter().enumerate() {
                keymap.insert((0, r_idx as u8, c_idx as u8), kc);
            }
        }
        Self {
            connected: None,
            layer: 0,
            selected_key: (2, 2), // W key selected by default
            keymap,
            dirty_keys: BTreeSet::new(),
            dirty_rgb: false,
            rgb: ViaRgbState::default(),
            busy: false,
            actuation_tenths_mm: 12,
            rapid_trigger: true,
            rt_sensitivity_tenths_mm: 2,
            socd_snap_tap: false,
        }
    }
}

/// Compact ANSI 75% key matrix definition: `(display_default, width_units_x4, qmk_keycode)`.
pub const ANSI_75_ROWS: &[&[(&str, u16, u16)]] = &[
    // Row 0: Function row (hidden automatically on 65% layouts)
    &[
        ("Esc", 4, 0x0029),
        ("F1", 4, 0x003A),
        ("F2", 4, 0x003B),
        ("F3", 4, 0x003C),
        ("F4", 4, 0x003D),
        ("F5", 4, 0x003E),
        ("F6", 4, 0x003F),
        ("F7", 4, 0x0040),
        ("F8", 4, 0x0041),
        ("F9", 4, 0x0042),
        ("F10", 4, 0x0043),
        ("F11", 4, 0x0044),
        ("F12", 4, 0x0045),
        ("Del", 4, 0x004C),
    ],
    // Row 1: Numbers (64 quarter-units, 15 keys)
    &[
        ("`", 4, 0x0035),
        ("1", 4, 0x001E),
        ("2", 4, 0x001F),
        ("3", 4, 0x0020),
        ("4", 4, 0x0021),
        ("5", 4, 0x0022),
        ("6", 4, 0x0023),
        ("7", 4, 0x0024),
        ("8", 4, 0x0025),
        ("9", 4, 0x0026),
        ("0", 4, 0x0027),
        ("-", 4, 0x002D),
        ("=", 4, 0x002E),
        ("Bksp", 8, 0x002A),
        ("Home", 4, 0x004A),
    ],
    // Row 2: QWERTY (64 quarter-units, 15 keys)
    &[
        ("Tab", 6, 0x002B),
        ("Q", 4, 0x0014),
        ("W", 4, 0x001A),
        ("E", 4, 0x0008),
        ("R", 4, 0x0015),
        ("T", 4, 0x0017),
        ("Y", 4, 0x001C),
        ("U", 4, 0x0018),
        ("I", 4, 0x000C),
        ("O", 4, 0x0012),
        ("P", 4, 0x0013),
        ("[", 4, 0x002F),
        ("]", 4, 0x0030),
        ("\\", 6, 0x0031),
        ("PgUp", 4, 0x004B),
    ],
    // Row 3: Home row (64 quarter-units, 14 keys)
    &[
        ("Caps", 7, 0x0039),
        ("A", 4, 0x0004),
        ("S", 4, 0x0016),
        ("D", 4, 0x0007),
        ("F", 4, 0x0009),
        ("G", 4, 0x000A),
        ("H", 4, 0x000B),
        ("J", 4, 0x000D),
        ("K", 4, 0x000E),
        ("L", 4, 0x000F),
        (";", 4, 0x0033),
        ("'", 4, 0x0034),
        ("Enter", 9, 0x0028),
        ("PgDn", 4, 0x004E),
    ],
    // Row 4: Shift row (64 quarter-units, 14 keys)
    &[
        ("LShift", 9, 0x00E1),
        ("Z", 4, 0x001D),
        ("X", 4, 0x001B),
        ("C", 4, 0x0006),
        ("V", 4, 0x0019),
        ("B", 4, 0x0005),
        ("N", 4, 0x0011),
        ("M", 4, 0x0010),
        (",", 4, 0x0036),
        (".", 4, 0x0037),
        ("/", 4, 0x0038),
        ("RShift", 7, 0x00E5),
        ("↑", 4, 0x0052),
        ("End", 4, 0x004D),
    ],
    // Row 5: Modifiers & Space (60 quarter-units, 9 keys)
    &[
        ("Ctrl", 5, 0x00E0),
        ("Super", 5, 0x00E3),
        ("Alt", 5, 0x00E2),
        ("Space", 25, 0x002C),
        ("RAlt", 4, 0x00E6),
        ("Fn", 4, 0x5221),
        ("←", 4, 0x0050),
        ("↓", 4, 0x0051),
        ("→", 4, 0x004F),
    ],
];

pub const VIA_RGB_EFFECTS: &[(u8, &str, &str)] = &[
    (0, "Desligado", "Off"),
    (1, "Estático", "Solid"),
    (2, "Respiração", "Breathing"),
    (6, "Ciclo", "Cycle"),
    (13, "Onda", "Wave"),
    (25, "Reativo", "Reactive"),
];

#[derive(Debug, Clone, Copy)]
pub struct KeyboardMetrics {
    pub inspector_w: f32,
    pub quarter_unit_px: f32,
    pub key_h: f32,
    pub key_gap_px: f32,
    pub board_pad_px: f32,
    pub compact_font: bool,
}

/// Computes responsive keyboard dimensions so all 15 columns (64 quarter-units) always fit
/// cleanly inside the right stage at 980px, 1120px, and 1440px+ viewports without horizontal overflow.
pub fn compute_keyboard_metrics(viewport_w: f32) -> KeyboardMetrics {
    let vp_w = viewport_w.max(960.0);
    let nav_w = if vp_w < 1040.0 { 148.0 } else { 164.0 };
    let inspector_w = if vp_w < 1040.0 {
        292.0
    } else if vp_w < 1220.0 {
        324.0
    } else {
        352.0
    };
    let stage_pad_total = if vp_w < 1060.0 { 32.0 } else { 44.0 };
    let avail_stage_w = (vp_w - nav_w - inspector_w - stage_pad_total).max(380.0);
    let key_gap_px = if vp_w < 1080.0 { 3.0 } else { 4.0 };
    let board_pad_px = if vp_w < 1080.0 { 10.0 } else { 14.0 };
    let max_cols_gaps = 14.0 * key_gap_px;
    let usable_keys_w = (avail_stage_w - board_pad_px * 2.0 - 4.0 - max_cols_gaps).max(300.0);
    let quarter_unit_px = (usable_keys_w / 64.0).clamp(5.0, 10.5);
    let key_h = (quarter_unit_px * 4.35).clamp(28.0, 42.0);
    KeyboardMetrics {
        inspector_w,
        quarter_unit_px,
        key_h,
        key_gap_px,
        board_pad_px,
        compact_font: quarter_unit_px < 7.5,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyboard_metrics_fit_all_15_columns_across_viewports() {
        for vp in [980.0_f32, 1120.0, 1280.0, 1440.0] {
            let m = compute_keyboard_metrics(vp);
            let nav_w = if vp < 1040.0 { 148.0 } else { 164.0 };
            let stage_pad = if vp < 1060.0 { 32.0 } else { 44.0 };
            let stage_inner = vp - nav_w - m.inspector_w - stage_pad;
            let widest_row =
                64.0 * m.quarter_unit_px + 14.0 * m.key_gap_px + m.board_pad_px * 2.0 + 2.0;
            assert!(
                widest_row <= stage_inner + 0.5,
                "viewport {vp}: board {widest_row:.1}px exceeded stage {stage_inner:.1}px"
            );
        }
    }
}
