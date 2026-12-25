use gpui::{Rgba, rgb, rgba};

/// Industrial Precision Hardware Studio palette — 5 explicit surface elevation levels.
pub const BG_STAGE: u32 = 0x080A0E;
pub const BG_APP: u32 = 0x0D1016;
pub const BG_PANEL: u32 = 0x12161F;
pub const BG_CONTROL: u32 = 0x1A202D;
pub const BG_HOVER: u32 = 0x222938;
pub const BG_OVERLAY: u32 = 0x161B26;

pub const DIVIDER: u32 = 0x1F2633;
pub const BORDER_SUBTLE: u32 = 0x2A3244;
pub const BORDER_STRONG: u32 = 0x3A455C;

/// Primary precision accent (electric cyan) paired with restrained crimson red.
pub const ACCENT: u32 = 0x00B8FC;
pub const ACCENT_HOVER: u32 = 0x38CCFF;
pub const ACCENT_SOFT: u32 = 0x0D2838;
pub const TEXT_ON_ACCENT: u32 = 0x04121B;

pub const SHARK_RED: u32 = 0xE2211C;
pub const DANGER_SOFT: u32 = 0x2E1519;
pub const DANGER_HOVER: u32 = 0x421C22;
pub const DANGER_TEXT: u32 = 0xFCA5A5;

pub const TEXT_PRIMARY: u32 = 0xF3F5F8;
pub const TEXT_SECONDARY: u32 = 0xA1ABB9;
pub const TEXT_MUTED: u32 = 0x677285;

pub const SUCCESS: u32 = 0x22C55E;
pub const SUCCESS_SOFT: u32 = 0x0F291E;
pub const WARNING: u32 = 0xF59E0B;
pub const WARNING_SOFT: u32 = 0x2E220D;
pub const ERROR: u32 = 0xEF4444;
pub const ERROR_SOFT: u32 = 0x2F1418;

/// Balanced 12-color curated palette rendered as a clean 6x2 grid.
pub const PRESET_COLORS: [[u8; 3]; 12] = [
    [0, 184, 252],   // Electric Cyan
    [59, 130, 246],  // Cobalt Blue
    [99, 102, 241],  // Indigo
    [168, 85, 247],  // Violet
    [236, 72, 153],  // Magenta
    [226, 33, 28],   // Crimson Red
    [249, 115, 22],  // Orange
    [250, 204, 21],  // Amber
    [34, 197, 94],   // Emerald
    [20, 184, 166],  // Teal
    [255, 255, 255], // Pure White
    [148, 163, 184], // Cool Silver
];

pub fn c_rgb(hex: u32) -> Rgba {
    rgb(hex)
}

pub fn c_rgba(hex_with_alpha: u32) -> Rgba {
    rgba(hex_with_alpha)
}

pub fn rgb_to_gpui(c: [u8; 3]) -> Rgba {
    let hex = (u32::from(c[0]) << 16) | (u32::from(c[1]) << 8) | u32::from(c[2]);
    rgb(hex)
}

pub fn rgb_alpha_to_gpui(c: [u8; 3], alpha: u8) -> Rgba {
    let hex = (u32::from(c[0]) << 24)
        | (u32::from(c[1]) << 16)
        | (u32::from(c[2]) << 8)
        | u32::from(alpha);
    rgba(hex)
}

pub fn format_rgb_hex(c: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2])
}

pub fn scale_rgb(c: [u8; 3], factor: f32) -> [u8; 3] {
    let f = factor.clamp(0.0, 1.0);
    [
        (f32::from(c[0]) * f).round().clamp(0.0, 255.0) as u8,
        (f32::from(c[1]) * f).round().clamp(0.0, 255.0) as u8,
        (f32::from(c[2]) * f).round().clamp(0.0, 255.0) as u8,
    ]
}

/// Converts normalized HSV (`h: 0..1`, `s: 0..1`, `v: 0..1`) into `[R, G, B]`.
pub fn hsv_norm_to_rgb(h: f32, s: f32, v: f32) -> [u8; 3] {
    let h6 = h.rem_euclid(1.0) * 6.0;
    let c = v.clamp(0.0, 1.0) * s.clamp(0.0, 1.0);
    let x = c * (1.0 - ((h6 % 2.0) - 1.0).abs());
    let m = v.clamp(0.0, 1.0) - c;
    let (r, g, b) = match h6.floor() as u8 % 6 {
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
