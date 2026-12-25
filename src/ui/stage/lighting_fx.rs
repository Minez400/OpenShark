use std::f32::consts::TAU;
use std::time::Duration;

use crate::model::x6_state::{LightMode, X6Profile};
use crate::ui::theme::{hsv_norm_to_rgb, scale_rgb};

/// Returns `true` when the active lighting mode animates continuously in hardware.
pub fn is_animated_mode(mode: LightMode) -> bool {
    matches!(
        mode,
        LightMode::Breathing
            | LightMode::Neon
            | LightMode::ColorBreathing
            | LightMode::BreathingDpi
    )
}

/// Animation period scaled cleanly by firmware speed (`1..=8`, higher = faster).
pub fn animation_period(mode: LightMode, speed: u8) -> Duration {
    let sp = f32::from(speed.clamp(1, 8));
    let base_secs = match mode {
        LightMode::Neon | LightMode::ColorBreathing => 8.0 - (sp - 1.0) * 0.75,
        _ => 4.2 - (sp - 1.0) * 0.36,
    };
    Duration::from_secs_f32(base_secs.clamp(1.2, 8.5))
}

#[derive(Debug, Clone, Copy)]
pub struct ResolvedLedVisual {
    pub top_led: [u8; 3],
    pub ambient_halo: Option<[u8; 3]>,
    pub glow_intensity: f32,
}

/// Computes live LED & ambient halo colors for a given normalized animation phase (`0.0..=1.0`).
pub fn resolve_led_visual(profile: &X6Profile, phase: f32) -> ResolvedLedVisual {
    let active_idx =
        usize::from(profile.active_dpi_index).min(profile.dpi_stages.len().saturating_sub(1));
    let dpi_color = profile.dpi_stages[active_idx].color;
    let breath = 0.28 + 0.72 * (0.5 - 0.5 * (phase * TAU).cos());
    let static_bright = f32::from(profile.light.brightness.clamp(1, 8)) / 8.0;

    match profile.light.mode {
        LightMode::Off => ResolvedLedVisual {
            top_led: dpi_color,
            ambient_halo: None,
            glow_intensity: 0.72,
        },
        LightMode::Static => ResolvedLedVisual {
            top_led: profile.light.color,
            ambient_halo: Some(profile.light.color),
            glow_intensity: static_bright.max(0.25),
        },
        LightMode::Breathing => {
            let c = scale_rgb(profile.light.color, breath);
            ResolvedLedVisual {
                top_led: c,
                ambient_halo: Some(c),
                glow_intensity: breath,
            }
        }
        LightMode::Neon => {
            let c = hsv_norm_to_rgb(phase, 0.92, 1.0);
            ResolvedLedVisual {
                top_led: c,
                ambient_halo: Some(c),
                glow_intensity: 0.95,
            }
        }
        LightMode::ColorBreathing => {
            // Smooth multi-hue cycle with breathing intensity envelope
            let hue = (phase * 0.5).rem_euclid(1.0);
            let env = 0.25 + 0.75 * (0.5 - 0.5 * (phase * TAU * 2.0).cos());
            let c = hsv_norm_to_rgb(hue, 0.90, env);
            ResolvedLedVisual {
                top_led: c,
                ambient_halo: Some(c),
                glow_intensity: env,
            }
        }
        LightMode::StaticDpi => ResolvedLedVisual {
            top_led: dpi_color,
            ambient_halo: Some(dpi_color),
            glow_intensity: 0.90,
        },
        LightMode::BreathingDpi => {
            let c = scale_rgb(dpi_color, breath);
            ResolvedLedVisual {
                top_led: c,
                ambient_halo: Some(c),
                glow_intensity: breath,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breathing_and_neon_modulate_colors_across_phase() {
        let mut p = X6Profile::default();
        p.light.mode = LightMode::Neon;
        let a = resolve_led_visual(&p, 0.0);
        let b = resolve_led_visual(&p, 0.35);
        assert_ne!(a.top_led, b.top_led);
        assert!(is_animated_mode(LightMode::Neon));
        assert!(!is_animated_mode(LightMode::Static));

        p.light.mode = LightMode::Breathing;
        p.light.color = [0, 184, 252];
        let low = resolve_led_visual(&p, 0.0);
        let peak = resolve_led_visual(&p, 0.5);
        assert!(peak.glow_intensity > low.glow_intensity);
    }
}
