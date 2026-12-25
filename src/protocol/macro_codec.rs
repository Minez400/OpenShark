use crate::model::x6_state::{MacroActionKind, MacroDef, MacroInputSource, X6_MAX_MACRO_STEPS};

/// Maps mouse button index (0=Left, 1=Right, 2=Middle, 3=Back, 4=Forward)
/// to the Beken HID v1 macro byte code (`241..=245`; see `docs/protocols/beken-hid-v1.md`).
fn mouse_button_macro_code(code: u8) -> u8 {
    match code {
        0 => 241,
        1 => 243,
        2 => 242,
        3 => 244,
        4 => 245,
        _ => 241,
    }
}

/// Encodes a macro definition into the 128-byte Beken HID v1 macro payload.
pub fn encode_x6_macro_payload(macro_def: &MacroDef) -> [u8; 128] {
    let mut buf = [0u8; 128];
    buf[0] = macro_def.playback_mode as u8;
    // Macro indicator color (default 0xFF0000 / 0x000000)
    buf[1] = 0xFF;
    buf[2] = 0x00;
    buf[3] = 0x00;
    buf[4] = macro_def.repeat_count.max(1);

    let mut pos = 26usize;
    let mut action_count = 0u16;

    for step in &macro_def.steps {
        if pos >= buf.len().saturating_sub(4) || usize::from(action_count) >= X6_MAX_MACRO_STEPS {
            break;
        }
        let code = match step.source {
            MacroInputSource::Keyboard => step.code,
            MacroInputSource::MouseButton => mouse_button_macro_code(step.code),
        };
        let delay = step.delay_ms.max(10);
        let mut long_blocks = 0u8;
        let mut rem_delay = delay;
        if delay > 1270 {
            let clamped = delay.min(52_270);
            long_blocks = ((clamped / 200).min(255)) as u8;
            rem_delay = clamped.saturating_sub(200 * u32::from(long_blocks)).max(1);
        }
        let ticks = ((rem_delay as f64 / 10.0).round() as u8).clamp(1, 127);
        let first_byte = match step.kind {
            MacroActionKind::KeyDown => ticks & 0x7F,
            MacroActionKind::KeyUp => 0x80 | (ticks & 0x7F),
        };
        buf[pos] = first_byte;
        buf[pos + 1] = code;
        pos += 2;
        action_count += 1;

        if delay > 1270
            && long_blocks > 0
            && pos < buf.len().saturating_sub(2)
            && usize::from(action_count) < X6_MAX_MACRO_STEPS
        {
            buf[pos] = long_blocks;
            buf[pos + 1] = 3;
            pos += 2;
            action_count += 1;
        }
    }

    buf[24] = ((action_count >> 8) & 0xFF) as u8;
    buf[25] = (action_count & 0xFF) as u8;

    let sum: u16 = buf[..126].iter().map(|&b| u16::from(b)).sum();
    buf[126] = ((sum >> 8) & 0xFF) as u8;
    buf[127] = (sum & 0xFF) as u8;

    buf
}

/// Splits a 128-byte macro payload into the 3 64-byte Report `0x09` Feature packets.
pub fn encode_x6_macro_reports(slot_1based: u8, macro_def: &MacroDef) -> [[u8; 64]; 3] {
    let payload = encode_x6_macro_payload(macro_def);
    let slot = slot_1based.clamp(1, 32);
    let mut chunks = [[0u8; 64]; 3];

    for (chunk_idx, packet) in chunks.iter_mut().enumerate() {
        let data_len = if chunk_idx < 2 { 60 } else { 8 };
        packet[0] = 0x09;
        packet[1] = (4 + data_len) as u8;
        packet[2] = slot;
        packet[3] = chunk_idx as u8;
        let offset = chunk_idx * 60;
        packet[4..4 + data_len].copy_from_slice(&payload[offset..offset + data_len]);
    }

    chunks
}
