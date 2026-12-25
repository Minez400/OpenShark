use crate::model::x6_state::LightMode;
use crate::protocol::keycodes::{
    ButtonAction, MOD_ALT, MOD_CTRL, MOD_SHIFT, MOD_WIN, gpui_key_to_hid_usage,
};

pub fn parse_hex_rgb(input: &str) -> Result<[u8; 3], String> {
    let clean = input.trim().trim_start_matches('#');
    if clean.len() != 6 {
        return Err(format!("Expected 6-digit hex color RRGGBB, got '{input}'"));
    }
    let r = u8::from_str_radix(&clean[0..2], 16).map_err(|_| format!("Invalid hex '{input}'"))?;
    let g = u8::from_str_radix(&clean[2..4], 16).map_err(|_| format!("Invalid hex '{input}'"))?;
    let b = u8::from_str_radix(&clean[4..6], 16).map_err(|_| format!("Invalid hex '{input}'"))?;
    Ok([r, g, b])
}

pub fn parse_light_mode(s: &str) -> Result<LightMode, String> {
    match s.trim().to_ascii_lowercase().as_str() {
        "off" => Ok(LightMode::Off),
        "static" => Ok(LightMode::Static),
        "breathing" | "breath" => Ok(LightMode::Breathing),
        "neon" => Ok(LightMode::Neon),
        "color-breathing" | "colorbreathing" | "rainbow" => Ok(LightMode::ColorBreathing),
        "static-dpi" | "dpi" | "staticdpi" => Ok(LightMode::StaticDpi),
        "breathing-dpi" | "breathingdpi" => Ok(LightMode::BreathingDpi),
        other => Err(format!(
            "Unknown light mode '{other}'. Valid: off, static, breathing, neon, color-breathing, static-dpi, breathing-dpi"
        )),
    }
}

pub fn resolve_button_slot(input: &str) -> Result<usize, String> {
    if let Ok(slot) = input.parse::<usize>()
        && slot < 18
    {
        return Ok(slot);
    }
    match input.trim().to_ascii_lowercase().as_str() {
        "left" | "lmb" | "1" => Ok(0),
        "right" | "rmb" | "2" => Ok(1),
        "middle" | "mmb" | "3" => Ok(2),
        "forward" | "fwd" | "4" => Ok(6),
        "backward" | "back" | "5" => Ok(7),
        "dpi+" | "dpi-up" | "6" => Ok(4),
        "dpi-" | "dpi-down" | "7" => Ok(5),
        other => Err(format!(
            "Unknown button '{other}'. Valid: left, right, middle, forward, backward, dpi+, dpi-, 1..7, or slot 0..17"
        )),
    }
}

pub fn parse_shortcut_spec(spec: &str) -> Result<ButtonAction, String> {
    let mut modifiers = 0u8;
    let mut key_usage = 0u8;
    for part in spec.split('+') {
        let token = part.trim().to_ascii_lowercase();
        match token.as_str() {
            "ctrl" | "lctrl" | "control" => modifiers |= MOD_CTRL,
            "shift" | "lshift" => modifiers |= MOD_SHIFT,
            "alt" | "lalt" => modifiers |= MOD_ALT,
            "super" | "win" | "meta" | "gui" => modifiers |= MOD_WIN,
            "" => {}
            _ => {
                if let Some(hex) = token.strip_prefix("0x") {
                    key_usage = u8::from_str_radix(hex, 16)
                        .map_err(|_| format!("Invalid HID hex '{token}'"))?;
                } else if let Some(u) = gpui_key_to_hid_usage(&token) {
                    key_usage = u;
                } else {
                    return Err(format!("Unsupported shortcut key '{token}'"));
                }
            }
        }
    }
    if modifiers == 0 && key_usage == 0 {
        return Err("Empty shortcut specification".to_string());
    }
    Ok(ButtonAction::Shortcut {
        modifiers,
        key_usage,
    })
}

pub fn parse_button_action(spec: &str) -> Result<ButtonAction, String> {
    let norm = spec.trim().to_ascii_lowercase();
    if let Some(rest) = norm.strip_prefix("shortcut:") {
        return parse_shortcut_spec(rest);
    }
    if let Some(rest) = norm.strip_prefix("macro:") {
        let slot: u8 = rest
            .parse()
            .map_err(|_| format!("Invalid macro slot '{rest}' (expected 1..32)"))?;
        if !(1..=32).contains(&slot) {
            return Err("Macro slot must be between 1 and 32".to_string());
        }
        return Ok(ButtonAction::Macro { slot });
    }
    if let Some(rest) = norm.strip_prefix("easy-aim:") {
        let stage: u8 = rest
            .parse()
            .map_err(|_| format!("Invalid DPI stage '{rest}' (expected 1..6)"))?;
        return Ok(ButtonAction::EasyAim {
            stage: stage.clamp(1, 6),
        });
    }

    match norm.as_str() {
        "disabled" | "off" => Ok(ButtonAction::Disabled),
        "left" | "left-click" => Ok(ButtonAction::LeftClick),
        "right" | "right-click" => Ok(ButtonAction::RightClick),
        "middle" | "middle-click" => Ok(ButtonAction::MiddleClick),
        "backward" | "back" => Ok(ButtonAction::Backward),
        "forward" | "fwd" => Ok(ButtonAction::Forward),
        "double-click" | "double" => Ok(ButtonAction::DoubleClick),
        "fire" | "fire-button" => Ok(ButtonAction::FireButton),
        "scroll-up" => Ok(ButtonAction::ScrollUp),
        "scroll-down" => Ok(ButtonAction::ScrollDown),
        "dpi-cycle" => Ok(ButtonAction::DpiCycle),
        "dpi+" | "dpi-up" => Ok(ButtonAction::DpiUp),
        "dpi-" | "dpi-down" => Ok(ButtonAction::DpiDown),
        "media" | "media-player" => Ok(ButtonAction::MediaPlayer),
        "prev" | "previous-track" => Ok(ButtonAction::PreviousTrack),
        "next" | "next-track" => Ok(ButtonAction::NextTrack),
        "play-pause" | "play" => Ok(ButtonAction::PlayPause),
        "stop" | "media-stop" => Ok(ButtonAction::MediaStop),
        "mute" => Ok(ButtonAction::Mute),
        "vol+" | "volume-up" => Ok(ButtonAction::VolumeUp),
        "vol-" | "volume-down" => Ok(ButtonAction::VolumeDown),
        "calc" | "calculator" => Ok(ButtonAction::Calculator),
        "email" => Ok(ButtonAction::Email),
        "profile-cycle" => Ok(ButtonAction::ProfileCycle),
        other => Err(format!("Unsupported button action '{other}'")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hex_colors_and_shortcuts() {
        assert_eq!(parse_hex_rgb("#00B8FC").unwrap(), [0, 184, 252]);
        assert_eq!(parse_hex_rgb("E2211C").unwrap(), [226, 33, 28]);
        assert!(parse_hex_rgb("#FFF").is_err());

        assert_eq!(
            parse_button_action("shortcut:ctrl+shift+c").unwrap(),
            ButtonAction::Shortcut {
                modifiers: MOD_CTRL | MOD_SHIFT,
                key_usage: 0x06,
            }
        );
        assert_eq!(resolve_button_slot("forward").unwrap(), 6);
        assert_eq!(
            parse_light_mode("static-dpi").unwrap(),
            LightMode::StaticDpi
        );
    }
}
