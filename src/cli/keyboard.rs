use crate::cli::args::KeyboardCommand;
use crate::cli::parsers::parse_hex_rgb;
use crate::drivers::via_keyboard::{ViaKeyboardDriver, qmk_keycode_label, rgb_to_qmk_hsv};

pub fn run_keyboard(action: KeyboardCommand) -> Result<(), String> {
    match action {
        KeyboardCommand::Status => {
            let discovered = ViaKeyboardDriver::discover_devices();
            if discovered.is_empty() {
                println!("No QMK/VIA keyboards (Usage Page 0xFF60) connected.");
                return Ok(());
            }
            let (drv, info) = ViaKeyboardDriver::connect_first()?;
            println!(
                "Connected VIA Keyboard: {} ({:04X}:{:04X}) at {}",
                info.product, info.vid, info.pid, info.path
            );
            println!("Protocol Version: v{}", info.protocol_version);
            println!("Dynamic Keymap Layers: {}", info.layer_count);
            if let Ok(rgb) = drv.read_rgb_matrix() {
                println!(
                    "RGB Matrix: effect={}, brightness={}, speed={}, hue={}, sat={}",
                    rgb.effect, rgb.brightness, rgb.speed, rgb.hue, rgb.sat
                );
            }
            Ok(())
        }
        KeyboardCommand::GetKey { layer, row, col } => {
            let (drv, _) = ViaKeyboardDriver::connect_first()?;
            let kc = drv.get_keycode(layer, row, col)?;
            println!(
                "L{layer} R{row} C{col} = {} (0x{kc:04X})",
                qmk_keycode_label(kc)
            );
            Ok(())
        }
        KeyboardCommand::SetKey {
            layer,
            row,
            col,
            keycode,
        } => {
            let trimmed = keycode.trim();
            let kc = if let Some(hex) = trimmed
                .strip_prefix("0x")
                .or_else(|| trimmed.strip_prefix("0X"))
            {
                u16::from_str_radix(hex, 16)
                    .map_err(|_| format!("Invalid hex keycode '{keycode}'"))?
            } else {
                trimmed
                    .parse::<u16>()
                    .map_err(|_| format!("Invalid keycode '{keycode}'"))?
            };
            let (drv, _) = ViaKeyboardDriver::connect_first()?;
            drv.set_keycode(layer, row, col, kc)?;
            println!(
                "Mapped L{layer} R{row} C{col} -> {} (0x{kc:04X})",
                qmk_keycode_label(kc)
            );
            Ok(())
        }
        KeyboardCommand::Rgb {
            brightness,
            effect,
            speed,
            color,
        } => {
            let (drv, _) = ViaKeyboardDriver::connect_first()?;
            let mut rgb = drv.read_rgb_matrix().unwrap_or_default();
            if let Some(b) = brightness {
                rgb.brightness = b;
            }
            if let Some(e) = effect {
                rgb.effect = e;
            }
            if let Some(s) = speed {
                rgb.speed = s;
            }
            if let Some(ref hex) = color {
                let (h, s) = rgb_to_qmk_hsv(parse_hex_rgb(hex)?);
                rgb.hue = h;
                rgb.sat = s;
            }
            drv.write_rgb_matrix(&rgb)?;
            println!(
                "Applied QMK RGB Matrix (effect={}, brightness={}, speed={}, hue={}, sat={}).",
                rgb.effect, rgb.brightness, rgb.speed, rgb.hue, rgb.sat
            );
            Ok(())
        }
    }
}
