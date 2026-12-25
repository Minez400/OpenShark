use gpui::{Rgba, Svg, prelude::*, px, svg};

use crate::core::spec::{DeviceKind, DeviceSilhouette, DeviceSpec, TopDpiLayout};

/// Original Clean Room monochrome SVG miniature icons tailored to each catalog peripheral's
/// real top-down chassis geometry (cutouts, ergonomic contour, hump, button spine, or keyboard/audio).
pub fn device_svg_bytes(spec: &DeviceSpec) -> &'static [u8] {
    match spec.kind {
        DeviceKind::Keyboard => {
            if spec.capabilities.has_hall_effect {
                // Compact 65% Hall-Effect keyboard icon with subtle magnetic wave accent
                br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#FFFFFF" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="2.5" y="5" width="19" height="14" rx="2.5"/><line x1="6" y1="9" x2="6.05" y2="9"/><line x1="9.5" y1="9" x2="9.55" y2="9"/><line x1="13" y1="9" x2="13.05" y2="9"/><line x1="16.5" y1="9" x2="18" y2="9"/><path d="M5.5 13.5c1.2-1.4 2.3-1.4 3.5 0s2.3 1.4 3.5 0 2.3-1.4 3.5 0 1.8 1 2.5 0"/><line x1="8" y1="16.5" x2="16" y2="16.5"/></svg>"##
            } else {
                // Classic 75% / QMK VIA keyboard icon
                br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#FFFFFF" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="2.5" y="5" width="19" height="14" rx="2.5"/><line x1="6" y1="9" x2="6.05" y2="9"/><line x1="9.5" y1="9" x2="9.55" y2="9"/><line x1="13" y1="9" x2="13.05" y2="9"/><line x1="16.5" y1="9" x2="16.55" y2="9"/><line x1="6" y1="12.5" x2="6.05" y2="12.5"/><line x1="9.5" y1="12.5" x2="9.55" y2="12.5"/><line x1="13" y1="12.5" x2="13.05" y2="12.5"/><line x1="16.5" y1="12.5" x2="16.55" y2="12.5"/><line x1="8" y1="16" x2="16" y2="16"/></svg>"##
            }
        }
        DeviceKind::Headset => {
            br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#FFFFFF" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 13v-1a8 8 0 0 1 16 0v1"/><rect x="3" y="13" width="4" height="7" rx="1.8"/><rect x="17" y="13" width="4" height="7" rx="1.8"/></svg>"##
        }
        DeviceKind::Mouse => mouse_silhouette_svg_bytes(spec.silhouette, spec.top_dpi_layout),
    }
}

pub const fn mouse_silhouette_svg_bytes(
    silhouette: DeviceSilhouette,
    top_dpi: TopDpiLayout,
) -> &'static [u8] {
    match silhouette {
        // Attack Shark R2: CNC magnesium exoskeleton with sharp diamond/triangle palm cutouts
        DeviceSilhouette::MagnesiumDiamond => {
            br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#FFFFFF" stroke-width="1.65" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2.2C15.8 2.2 17.8 4.6 17.8 8.6C17.8 11.4 17.2 12.6 17.7 15.6C18.1 18.8 15.8 21.8 12 21.8C8.2 21.8 5.9 18.8 6.3 15.6C6.8 12.6 6.2 11.4 6.2 8.6C6.2 4.6 8.2 2.2 12 2.2Z"/><line x1="12" y1="2.2" x2="12" y2="9.5"/><line x1="6.4" y1="9.5" x2="17.6" y2="9.5"/><rect x="11.1" y="4.5" width="1.8" height="3.2" rx="0.9" fill="#FFFFFF" stroke="none"/><polygon points="12,11.6 14.3,14.1 12,16.6 9.7,14.1"/><polygon points="12,17.4 13.7,19.1 12,20.3 10.3,19.1"/></svg>"##
        }
        // Attack Shark R3: CNC magnesium exoskeleton with geometric grid / honeycomb slots
        DeviceSilhouette::MagnesiumLattice => {
            br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#FFFFFF" stroke-width="1.65" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2.2C15.9 2.2 18 4.7 18 8.8V15.2C18 19.1 15.6 21.8 12 21.8C8.4 21.8 6 19.1 6 15.2V8.8C6 4.7 8.1 2.2 12 2.2Z"/><line x1="12" y1="2.2" x2="12" y2="9.4"/><line x1="6.2" y1="9.4" x2="17.8" y2="9.4"/><rect x="11.1" y="4.5" width="1.8" height="3.2" rx="0.9" fill="#FFFFFF" stroke="none"/><circle cx="9.6" cy="13" r="1.05" fill="#FFFFFF" stroke="none"/><circle cx="14.4" cy="13" r="1.05" fill="#FFFFFF" stroke="none"/><circle cx="12" cy="15.3" r="1.05" fill="#FFFFFF" stroke="none"/><circle cx="9.6" cy="17.6" r="1.05" fill="#FFFFFF" stroke="none"/><circle cx="14.4" cy="17.6" r="1.05" fill="#FFFFFF" stroke="none"/></svg>"##
        }
        // Attack Shark R1: Classic right-handed asymmetric ergonomic silhouette (thumb scoop + top DPI)
        DeviceSilhouette::ErgonomicRight => {
            br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#FFFFFF" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M11.6 2.2C15.9 2.2 18.6 4.9 18.7 9.4C18.8 13.4 18.3 16.8 17.1 19.4C15.9 21.2 14.1 21.8 11.7 21.8C8.5 21.8 6.2 19.5 6.4 16.0C6.5 13.7 7.1 12.2 6.6 9.5C6.2 5.4 7.9 2.2 11.6 2.2Z"/><line x1="11.8" y1="2.2" x2="11.8" y2="9.8"/><path d="M6.8 9.8H18.5"/><rect x="10.9" y="4.5" width="1.8" height="3.2" rx="0.9" fill="#FFFFFF" stroke="none"/><rect x="10.9" y="11.2" width="1.8" height="2.2" rx="0.7" fill="#FFFFFF" stroke="none"/></svg>"##
        }
        // Attack Shark X11: Longer 128mm contoured ergonomic body with clean uninterrupted top
        DeviceSilhouette::ErgonomicLong => {
            br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#FFFFFF" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M11.8 1.8C15.7 1.8 18.1 4.5 18.2 8.8C18.3 13.2 18.0 17.0 16.9 19.8C15.8 21.5 14.0 22.2 11.8 22.2C8.7 22.2 6.5 19.8 6.6 16.2C6.7 13.5 7.1 11.9 6.6 8.8C6.3 4.8 8.0 1.8 11.8 1.8Z"/><line x1="12" y1="1.8" x2="12" y2="9.4"/><path d="M6.8 9.4H18.0"/><rect x="11.1" y="4.2" width="1.8" height="3.3" rx="0.9" fill="#FFFFFF" stroke="none"/><circle cx="12" cy="11.8" r="1.0" fill="#FFFFFF" stroke="none"/></svg>"##
        }
        // Ajazz AJ159 Pro: Symmetrical claw-grip silhouette with pronounced rear hump & tapered front
        DeviceSilhouette::SymmetricalHump => {
            br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#FFFFFF" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2.2C15.3 2.2 17.3 4.6 17.3 8.4C17.3 11.2 18.6 13.8 18.4 16.8C18.2 19.9 15.6 21.8 12 21.8C8.4 21.8 5.8 19.9 5.6 16.8C5.4 13.8 6.7 11.2 6.7 8.4C6.7 4.6 8.7 2.2 12 2.2Z"/><line x1="12" y1="2.2" x2="12" y2="9.2"/><line x1="6.8" y1="9.2" x2="17.2" y2="9.2"/><rect x="11.1" y="4.5" width="1.8" height="3.2" rx="0.9" fill="#FFFFFF" stroke="none"/><path d="M8.8 16.4C9.7 17.6 10.8 18.2 12 18.2C13.2 18.2 14.3 17.6 15.2 16.4" stroke-width="1.3"/></svg>"##
        }
        // VXE R1 Pro: Low-profile symmetrical with wide rear flare & sculpted trigger comfort grooves
        DeviceSilhouette::SymmetricalFlat => {
            br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#FFFFFF" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2.4C15.6 2.4 17.6 4.7 17.6 8.4C17.6 11.3 18.4 14.2 18.1 17.0C17.8 20.0 15.4 21.6 12 21.6C8.6 21.6 6.2 20.0 5.9 17.0C5.6 14.2 6.4 11.3 6.4 8.4C6.4 4.7 8.4 2.4 12 2.4Z"/><line x1="12" y1="2.4" x2="12" y2="9.4"/><line x1="6.6" y1="9.4" x2="17.4" y2="9.4"/><rect x="11.1" y="4.6" width="1.8" height="3.1" rx="0.9" fill="#FFFFFF" stroke="none"/><line x1="8.7" y1="5.0" x2="8.7" y2="7.5" stroke-width="1.2"/><line x1="15.3" y1="5.0" x2="15.3" y2="7.5" stroke-width="1.2"/></svg>"##
        }
        // Attack Shark X8: Medium-large smooth symmetrical with single top DPI button
        DeviceSilhouette::SymmetricalMid => {
            br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#FFFFFF" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><rect x="5.6" y="2.2" width="12.8" height="19.6" rx="6.4"/><line x1="12" y1="2.2" x2="12" y2="9.6"/><line x1="5.8" y1="9.6" x2="18.2" y2="9.6"/><rect x="11.1" y="4.5" width="1.8" height="3.2" rx="0.9" fill="#FFFFFF" stroke="none"/><rect x="11.1" y="11.1" width="1.8" height="2.3" rx="0.7" fill="#FFFFFF" stroke="none"/></svg>"##
        }
        // Attack Shark X6 (dual top DPI buttons) vs X3 / X3 Pro (clean top shell)
        DeviceSilhouette::SymmetricalCompact | DeviceSilhouette::GenericMouse => match top_dpi {
            TopDpiLayout::DualTop => {
                br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#FFFFFF" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><rect x="6.1" y="2.4" width="11.8" height="19.2" rx="5.9"/><line x1="12" y1="2.4" x2="12" y2="9.4"/><line x1="6.3" y1="9.4" x2="17.7" y2="9.4"/><rect x="11.1" y="4.5" width="1.8" height="3.1" rx="0.9" fill="#FFFFFF" stroke="none"/><rect x="11.1" y="10.8" width="1.8" height="1.8" rx="0.6" fill="#FFFFFF" stroke="none"/><rect x="11.1" y="13.4" width="1.8" height="1.8" rx="0.6" fill="#FFFFFF" stroke="none"/></svg>"##
            }
            TopDpiLayout::SingleTop => {
                br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#FFFFFF" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><rect x="6.1" y="2.4" width="11.8" height="19.2" rx="5.9"/><line x1="12" y1="2.4" x2="12" y2="9.4"/><line x1="6.3" y1="9.4" x2="17.7" y2="9.4"/><rect x="11.1" y="4.5" width="1.8" height="3.1" rx="0.9" fill="#FFFFFF" stroke="none"/><rect x="11.1" y="11.0" width="1.8" height="2.2" rx="0.7" fill="#FFFFFF" stroke="none"/></svg>"##
            }
            TopDpiLayout::BottomOnly => {
                br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#FFFFFF" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><rect x="6.1" y="2.4" width="11.8" height="19.2" rx="5.9"/><line x1="12" y1="2.4" x2="12" y2="9.4"/><line x1="6.3" y1="9.4" x2="17.7" y2="9.4"/><rect x="11.1" y="4.5" width="1.8" height="3.1" rx="0.9" fill="#FFFFFF" stroke="none"/></svg>"##
            }
        },
    }
}

/// Renders a crisp monochrome SVG silhouette icon representing the given peripheral model.
pub fn device_silhouette_icon(spec: &DeviceSpec, size_px: f32, color: Rgba) -> Svg {
    svg()
        .data(device_svg_bytes(spec))
        .size(px(size_px))
        .flex_shrink_0()
        .text_color(color)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::registry::DeviceRegistry;

    #[test]
    fn every_catalog_device_produces_valid_svg_icon() {
        let reg = DeviceRegistry::load();
        assert!(!reg.all_specs().is_empty());
        for spec in reg.all_specs() {
            let bytes = device_svg_bytes(spec);
            let txt = std::str::from_utf8(bytes).expect("SVG must be valid UTF-8");
            assert!(txt.starts_with("<svg ") && txt.ends_with("</svg>"));
        }
    }
}
