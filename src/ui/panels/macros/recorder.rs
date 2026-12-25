use std::collections::HashSet;
use std::time::Instant;

use crate::model::x6_state::{
    MacroActionKind, MacroDef, MacroDelayMode, MacroInputSource, MacroStep, X6_MAX_MACRO_STEPS,
};
use crate::protocol::keycodes::hid_usage_label;

/// Stateful live macro recorder tracking real `KeyDown` and `KeyUp` events independently
/// so chords (e.g. `Ctrl↓ C↓ C↑ Ctrl↑`) and real hold durations are captured faithfully.
#[derive(Debug, Default)]
pub struct MacroRecorderState {
    pub active: bool,
    pub last_event_at: Option<Instant>,
    /// Tracks currently pressed keyboard HID usages so `stop()` can release any stuck keys safely.
    pressed_keys: Vec<u8>,
    pressed_set: HashSet<u8>,
}

impl MacroRecorderState {
    pub fn start(&mut self) {
        self.active = true;
        self.last_event_at = Some(Instant::now());
        self.pressed_keys.clear();
        self.pressed_set.clear();
    }

    /// Stops recording and emits synthetic `KeyUp` steps for any still-held keys so firmware never
    /// receives an unmatched `KeyDown` that could leave a modifier stuck in the OS.
    pub fn stop(&mut self, macro_def: &mut MacroDef, delay_mode: MacroDelayMode, default_ms: u32) {
        if !self.active {
            return;
        }
        self.active = false;
        let held: Vec<u8> = self.pressed_keys.drain(..).rev().collect();
        self.pressed_set.clear();
        for usage in held {
            if macro_def.steps.len() >= X6_MAX_MACRO_STEPS {
                break;
            }
            let delay = calc_macro_delay(delay_mode, default_ms, &mut self.last_event_at);
            macro_def.steps.push(MacroStep {
                source: MacroInputSource::Keyboard,
                kind: MacroActionKind::KeyUp,
                code: usage,
                label: hid_usage_label(usage).to_string(),
                delay_ms: delay,
            });
        }
    }

    /// Records a keyboard `KeyDown` event. Returns `Err(())` if hardware step limit (50) is reached.
    pub fn on_key_down(
        &mut self,
        usage: u8,
        macro_def: &mut MacroDef,
        delay_mode: MacroDelayMode,
        default_ms: u32,
    ) -> Result<bool, ()> {
        if !self.active || self.pressed_set.contains(&usage) {
            return Ok(false);
        }
        // Reserve at least 1 slot for the matching KeyUp of every currently pressed key + this one.
        let reserved_releases = self.pressed_keys.len() + 1;
        if macro_def.steps.len() + reserved_releases + 1 > X6_MAX_MACRO_STEPS {
            self.stop(macro_def, delay_mode, default_ms);
            return Err(());
        }

        let delay = calc_macro_delay(delay_mode, default_ms, &mut self.last_event_at);
        macro_def.steps.push(MacroStep {
            source: MacroInputSource::Keyboard,
            kind: MacroActionKind::KeyDown,
            code: usage,
            label: hid_usage_label(usage).to_string(),
            delay_ms: delay,
        });
        self.pressed_keys.push(usage);
        self.pressed_set.insert(usage);
        Ok(true)
    }

    /// Records a keyboard `KeyUp` event matching a previously pressed key.
    pub fn on_key_up(
        &mut self,
        usage: u8,
        macro_def: &mut MacroDef,
        delay_mode: MacroDelayMode,
        default_ms: u32,
    ) -> bool {
        if !self.active || !self.pressed_set.remove(&usage) {
            return false;
        }
        self.pressed_keys.retain(|&k| k != usage);
        if macro_def.steps.len() >= X6_MAX_MACRO_STEPS {
            return false;
        }
        let delay = calc_macro_delay(delay_mode, default_ms, &mut self.last_event_at);
        macro_def.steps.push(MacroStep {
            source: MacroInputSource::Keyboard,
            kind: MacroActionKind::KeyUp,
            code: usage,
            label: hid_usage_label(usage).to_string(),
            delay_ms: delay,
        });
        true
    }
}

pub fn calc_macro_delay(
    mode: MacroDelayMode,
    default_delay_ms: u32,
    last_event_at: &mut Option<Instant>,
) -> u32 {
    let now = Instant::now();
    let elapsed = last_event_at
        .map(|prev| now.saturating_duration_since(prev).as_millis() as u32)
        .unwrap_or(50);
    *last_event_at = Some(now);
    match mode {
        MacroDelayMode::RecordActual => elapsed.clamp(10, 52_270),
        MacroDelayMode::DefaultFixed => default_delay_ms.clamp(10, 52_270),
        MacroDelayMode::MinDelay => 10,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_real_ctrl_c_chord_order_instead_of_serial_taps() {
        let mut rec = MacroRecorderState::default();
        let mut m = MacroDef::default();
        rec.start();

        // Hold Left Ctrl (0xE0), tap C (0x06), release Ctrl
        assert_eq!(
            rec.on_key_down(0xE0, &mut m, MacroDelayMode::DefaultFixed, 30),
            Ok(true)
        );
        assert_eq!(
            rec.on_key_down(0x06, &mut m, MacroDelayMode::DefaultFixed, 30),
            Ok(true)
        );
        assert!(rec.on_key_up(0x06, &mut m, MacroDelayMode::DefaultFixed, 30));
        assert!(rec.on_key_up(0xE0, &mut m, MacroDelayMode::DefaultFixed, 30));
        rec.stop(&mut m, MacroDelayMode::DefaultFixed, 30);

        assert_eq!(m.steps.len(), 4);
        assert_eq!(
            (m.steps[0].code, m.steps[0].kind),
            (0xE0, MacroActionKind::KeyDown)
        );
        assert_eq!(
            (m.steps[1].code, m.steps[1].kind),
            (0x06, MacroActionKind::KeyDown)
        );
        assert_eq!(
            (m.steps[2].code, m.steps[2].kind),
            (0x06, MacroActionKind::KeyUp)
        );
        assert_eq!(
            (m.steps[3].code, m.steps[3].kind),
            (0xE0, MacroActionKind::KeyUp)
        );
    }

    #[test]
    fn stop_emits_safety_key_up_for_still_held_keys() {
        let mut rec = MacroRecorderState::default();
        let mut m = MacroDef::default();
        rec.start();

        assert_eq!(
            rec.on_key_down(0xE0, &mut m, MacroDelayMode::MinDelay, 10),
            Ok(true)
        );
        assert_eq!(
            rec.on_key_down(0xE1, &mut m, MacroDelayMode::MinDelay, 10),
            Ok(true)
        );
        // User hits Escape while holding Ctrl+Shift
        rec.stop(&mut m, MacroDelayMode::MinDelay, 10);

        assert!(!rec.active);
        assert_eq!(m.steps.len(), 4);
        assert_eq!(
            (m.steps[2].code, m.steps[2].kind),
            (0xE1, MacroActionKind::KeyUp)
        );
        assert_eq!(
            (m.steps[3].code, m.steps[3].kind),
            (0xE0, MacroActionKind::KeyUp)
        );
    }
}
