use gpui::{Bounds, PaintQuad, PathBuilder, Pixels, Point, Window, point, px, size};

use crate::core::spec::{DeviceSilhouette, TopDpiLayout};
use crate::ui::stage::callouts::{CALLOUTS, silhouette_side_x};
use crate::ui::stage::exoskeleton::{paint_silhouette_details, shell_finish};
use crate::ui::stage::lighting_fx::ResolvedLedVisual;
use crate::ui::theme::{
    ACCENT, ACCENT_HOVER, BORDER_SUBTLE, TEXT_MUTED, c_rgb, rgb_alpha_to_gpui, rgb_to_gpui,
};

pub struct MousePaintConfig {
    pub cx: f32,
    pub top_y: f32,
    pub scale: f32,
    pub silhouette: DeviceSilhouette,
    pub top_dpi_layout: TopDpiLayout,
    pub has_dpi_down: bool,
    pub has_dpi_indicator: bool,
    pub has_rgb_modes: bool,
    pub led: ResolvedLedVisual,
    pub selected_slot: Option<usize>,
    pub hovered_slot: Option<usize>,
    pub draw_callouts: bool,
}

fn spt(bounds: Bounds<Pixels>, x: f32, y: f32, scale: f32) -> Point<Pixels> {
    point(
        bounds.origin.x + px(x * scale),
        bounds.origin.y + px(y * scale),
    )
}

fn build_mouse_shell(
    mut pb: PathBuilder,
    bounds: Bounds<Pixels>,
    cfg: &MousePaintConfig,
    inset: f32,
    dy: f32,
) -> Option<gpui::Path<Pixels>> {
    let cx = cfg.cx;
    let top_y = cfg.top_y;
    let scale = cfg.scale;

    let (w_mul, h_mul, shape_kind) = match cfg.silhouette {
        DeviceSilhouette::SymmetricalCompact => (1.00, 1.00, 0),
        DeviceSilhouette::SymmetricalMid => (1.06, 1.03, 0),
        DeviceSilhouette::SymmetricalHump => (1.01, 1.02, 2),
        DeviceSilhouette::SymmetricalFlat => (1.03, 1.00, 3),
        DeviceSilhouette::ErgonomicRight => (1.06, 1.02, 1),
        DeviceSilhouette::ErgonomicLong => (1.04, 1.05, 1),
        DeviceSilhouette::MagnesiumDiamond => (0.99, 0.99, 4),
        DeviceSilhouette::MagnesiumLattice => (1.00, 1.01, 0),
        DeviceSilhouette::GenericMouse => (1.03, 1.00, 0),
    };
    let sx = ((88.0 - inset) / 88.0) * w_mul;
    let sy = ((340.0 - inset * 2.0) / 340.0) * h_mul;
    let p = |nx: f32, ny: f32| spt(bounds, cx + nx * sx, top_y + inset + dy + ny * sy, scale);

    match shape_kind {
        // Right-handed asymmetric ergonomic (R1 / X11)
        1 => {
            pb.move_to(p(-4.0, 0.0));
            pb.cubic_bezier_to(p(88.0, 48.0), p(40.0, 0.0), p(82.0, 14.0));
            pb.cubic_bezier_to(p(92.0, 152.0), p(94.0, 82.0), p(94.0, 122.0));
            pb.cubic_bezier_to(p(88.0, 254.0), p(92.0, 186.0), p(93.0, 222.0));
            pb.cubic_bezier_to(p(-2.0, 340.0), p(80.0, 312.0), p(44.0, 340.0));
            pb.cubic_bezier_to(p(-84.0, 246.0), p(-48.0, 340.0), p(-82.0, 304.0));
            pb.cubic_bezier_to(p(-76.0, 148.0), p(-84.0, 206.0), p(-74.0, 178.0));
            pb.cubic_bezier_to(p(-82.0, 40.0), p(-82.0, 114.0), p(-84.0, 72.0));
            pb.cubic_bezier_to(p(-4.0, 0.0), p(-76.0, 10.0), p(-40.0, 0.0));
        }
        // Symmetrical high rear hump / tapered front (Ajazz AJ159 Pro)
        2 => {
            pb.move_to(p(0.0, 0.0));
            pb.cubic_bezier_to(p(79.0, 44.0), p(35.0, 0.0), p(73.0, 12.0));
            pb.cubic_bezier_to(p(81.0, 148.0), p(82.0, 78.0), p(79.0, 118.0));
            pb.cubic_bezier_to(p(93.0, 250.0), p(86.0, 182.0), p(96.0, 214.0));
            pb.cubic_bezier_to(p(0.0, 340.0), p(88.0, 314.0), p(50.0, 340.0));
            pb.cubic_bezier_to(p(-93.0, 250.0), p(-50.0, 340.0), p(-88.0, 314.0));
            pb.cubic_bezier_to(p(-81.0, 148.0), p(-96.0, 214.0), p(-86.0, 182.0));
            pb.cubic_bezier_to(p(-79.0, 44.0), p(-79.0, 118.0), p(-82.0, 78.0));
            pb.cubic_bezier_to(p(0.0, 0.0), p(-73.0, 12.0), p(-35.0, 0.0));
        }
        // Symmetrical flat profile with wider rear flare (VXE R1 Pro)
        3 => {
            pb.move_to(p(0.0, 0.0));
            pb.cubic_bezier_to(p(83.0, 40.0), p(38.0, 0.0), p(78.0, 10.0));
            pb.cubic_bezier_to(p(84.0, 146.0), p(86.0, 74.0), p(84.0, 116.0));
            pb.cubic_bezier_to(p(92.0, 246.0), p(86.0, 178.0), p(95.0, 212.0));
            pb.cubic_bezier_to(p(0.0, 340.0), p(86.0, 312.0), p(48.0, 340.0));
            pb.cubic_bezier_to(p(-92.0, 246.0), p(-48.0, 340.0), p(-86.0, 312.0));
            pb.cubic_bezier_to(p(-84.0, 146.0), p(-95.0, 212.0), p(-86.0, 178.0));
            pb.cubic_bezier_to(p(-83.0, 40.0), p(-84.0, 116.0), p(-86.0, 74.0));
            pb.cubic_bezier_to(p(0.0, 0.0), p(-78.0, 10.0), p(-38.0, 0.0));
        }
        // Magnesium pinched waist (Attack Shark R2)
        4 => {
            pb.move_to(p(0.0, 0.0));
            pb.cubic_bezier_to(p(83.0, 42.0), p(38.0, 0.0), p(77.0, 11.0));
            pb.cubic_bezier_to(p(79.0, 150.0), p(85.0, 76.0), p(78.0, 118.0));
            pb.cubic_bezier_to(p(88.0, 248.0), p(80.0, 182.0), p(91.0, 214.0));
            pb.cubic_bezier_to(p(0.0, 340.0), p(82.0, 310.0), p(46.0, 340.0));
            pb.cubic_bezier_to(p(-88.0, 248.0), p(-46.0, 340.0), p(-82.0, 310.0));
            pb.cubic_bezier_to(p(-79.0, 150.0), p(-91.0, 214.0), p(-80.0, 182.0));
            pb.cubic_bezier_to(p(-83.0, 42.0), p(-78.0, 118.0), p(-85.0, 76.0));
            pb.cubic_bezier_to(p(0.0, 0.0), p(-77.0, 11.0), p(-38.0, 0.0));
        }
        // Standard symmetrical compact/mid/lattice (X6, X3, X3 Pro, X8, R3)
        _ => {
            pb.move_to(p(0.0, 0.0));
            pb.cubic_bezier_to(p(84.0, 42.0), p(38.0, 0.0), p(78.0, 11.0));
            pb.cubic_bezier_to(p(85.0, 146.0), p(87.0, 74.0), p(87.0, 116.0));
            pb.cubic_bezier_to(p(87.0, 248.0), p(83.0, 178.0), p(90.0, 212.0));
            pb.cubic_bezier_to(p(0.0, 340.0), p(82.0, 308.0), p(46.0, 340.0));
            pb.cubic_bezier_to(p(-87.0, 248.0), p(-46.0, 340.0), p(-82.0, 308.0));
            pb.cubic_bezier_to(p(-85.0, 146.0), p(-90.0, 212.0), p(-83.0, 178.0));
            pb.cubic_bezier_to(p(-84.0, 42.0), p(-87.0, 116.0), p(-87.0, 74.0));
            pb.cubic_bezier_to(p(0.0, 0.0), p(-78.0, 11.0), p(-38.0, 0.0));
        }
    }
    pb.close();
    pb.build().ok()
}

fn build_primary_paddle(
    bounds: Bounds<Pixels>,
    cx: f32,
    top_y: f32,
    scale: f32,
    sign: f32,
) -> Option<gpui::Path<Pixels>> {
    let mut pb = PathBuilder::fill();
    let p = |nx: f32, ny: f32| spt(bounds, cx + nx * sign, top_y + ny, scale);

    pb.move_to(p(2.0, 3.0));
    pb.cubic_bezier_to(p(76.0, 38.0), p(36.0, 3.0), p(71.0, 13.0));
    pb.line_to(p(78.0, 141.0));
    pb.line_to(p(15.0, 138.0));
    pb.line_to(p(15.0, 34.0));
    pb.line_to(p(2.0, 34.0));
    pb.close();
    pb.build().ok()
}

/// Paints the top-down Clean Room vector mouse body, studio spotlight, live RGB glow,
/// model-accurate magnesium/ergonomic details, interactive slot highlights, and CAD callout lines.
pub fn paint_mouse_body(bounds: Bounds<Pixels>, cfg: &MousePaintConfig, window: &mut Window) {
    let s = cfg.scale;
    let cx = cfg.cx;
    let top_y = cfg.top_y;
    let silhouette = cfg.silhouette;
    let finish = shell_finish(silhouette);

    // 0. Subtle studio overhead radial spotlight anchored behind the silhouette
    let spot_color = if cfg.has_rgb_modes {
        cfg.led.ambient_halo.unwrap_or([36, 54, 78])
    } else {
        [36, 54, 78]
    };
    let spot_alpha = if cfg.has_rgb_modes && cfg.led.ambient_halo.is_some() {
        (18.0 * cfg.led.glow_intensity).round().max(8.0) as u8
    } else {
        11
    };
    window.paint_quad(
        PaintQuad::new(Bounds::centered_at(
            spt(bounds, cx, top_y + 170.0, s),
            size(px(270.0 * s), px(390.0 * s)),
        ))
        .background(rgb_alpha_to_gpui(spot_color, spot_alpha))
        .corner_radii(px(135.0 * s)),
    );

    // 1. Live ambient backlight halo (only for models with RGB lighting support)
    if cfg.has_rgb_modes
        && let Some(halo_color) = cfg.led.ambient_halo
    {
        let strength = (cfg.led.glow_intensity * 36.0).round() as u8;
        if let Some(halo) = build_mouse_shell(PathBuilder::fill(), bounds, cfg, -11.0, 2.0) {
            window.paint_path(halo, rgb_alpha_to_gpui(halo_color, (strength / 2).max(10)));
        }
        if let Some(halo_inner) = build_mouse_shell(PathBuilder::fill(), bounds, cfg, -4.5, 0.0) {
            window.paint_path(halo_inner, rgb_alpha_to_gpui(halo_color, strength.max(16)));
        }
    }

    // 2. Layered drop shadow shaped to silhouette
    if let Some(shadow_far) = build_mouse_shell(PathBuilder::fill(), bounds, cfg, -5.0, 13.0) {
        window.paint_path(shadow_far, rgb_alpha_to_gpui([2, 3, 5], 0x58));
    }
    if let Some(shadow_near) = build_mouse_shell(PathBuilder::fill(), bounds, cfg, -1.0, 6.0) {
        window.paint_path(shadow_near, rgb_alpha_to_gpui([2, 3, 5], 0xA0));
    }

    // 3. Flush curved left-side thumb buttons (slot 6 = Forward, slot 7 = Backward)
    let side_x = silhouette_side_x(silhouette);
    for (slot, y_off, dx) in [(6usize, 126.0f32, 0.0f32), (7usize, 178.0f32, 1.0f32)] {
        let is_sel = cfg.selected_slot == Some(slot);
        let is_hov = cfg.hovered_slot == Some(slot);
        let fill = if is_sel {
            ACCENT
        } else if is_hov {
            0x36445C
        } else {
            0x2B3242
        };
        let border = if is_sel {
            0xFFFFFF
        } else if is_hov {
            ACCENT_HOVER
        } else {
            0x424B5E
        };
        window.paint_quad(
            PaintQuad::new(Bounds::centered_at(
                spt(bounds, cx - side_x + dx, top_y + y_off, s),
                size(px(7.5 * s), px(42.0 * s)),
            ))
            .background(c_rgb(fill))
            .corner_radii(px(3.5 * s))
            .border_widths(px(1.0))
            .border_color(c_rgb(border)),
        );
    }

    // 4. Sculpted outer & crown shell with model-specific finish (matte obsidian vs CNC magnesium)
    if let Some(outer) = build_mouse_shell(PathBuilder::fill(), bounds, cfg, 0.0, 0.0) {
        window.paint_path(outer, c_rgb(finish.outer_hex));
    }
    if let Some(inner) = build_mouse_shell(PathBuilder::fill(), bounds, cfg, 3.5, -1.0) {
        window.paint_path(inner, c_rgb(finish.crown_hex));
    }

    // Model-specific surface details (magnesium cutouts, rear hump, trigger grooves, thumb scoop)
    paint_silhouette_details(bounds, cx, top_y, s, silhouette, window);

    // Subtle overhead studio trigger reflections
    for sign in [-1.0f32, 1.0f32] {
        window.paint_quad(
            PaintQuad::new(Bounds::centered_at(
                spt(bounds, cx + 44.0 * sign, top_y + 72.0, s),
                size(px(50.0 * s), px(88.0 * s)),
            ))
            .background(rgb_alpha_to_gpui([255, 255, 255], 0x05))
            .corner_radii(px(24.0 * s)),
        );
    }

    // Primary paddle illumination (selected OR hovered)
    for (slot, sign) in [(0usize, -1.0f32), (1usize, 1.0f32)] {
        let alpha = if cfg.selected_slot == Some(slot) {
            0x2C
        } else if cfg.hovered_slot == Some(slot) {
            0x18
        } else {
            0
        };
        if alpha > 0
            && let Some(pad) = build_primary_paddle(bounds, cx, top_y, s, sign)
        {
            window.paint_path(pad, rgb_alpha_to_gpui([0, 184, 252], alpha));
        }
    }

    // Outer rim stroke
    if let Some(rim) = build_mouse_shell(PathBuilder::stroke(px(1.4 * s)), bounds, cfg, 0.0, 0.0) {
        window.paint_path(rim, c_rgb(finish.rim_hex));
    }

    // 5. Crisp panel seams & bevel highlight
    let mut seams = PathBuilder::stroke(px(1.6 * s));
    seams.move_to(spt(bounds, cx, top_y + 1.0, s));
    seams.line_to(spt(bounds, cx, top_y + 35.0, s));
    seams.move_to(spt(bounds, cx - 78.0, top_y + 34.0, s));
    seams.line_to(spt(bounds, cx - 79.0, top_y + 143.0, s));
    seams.line_to(spt(bounds, cx - 14.0, top_y + 140.0, s));
    seams.move_to(spt(bounds, cx + 78.0, top_y + 34.0, s));
    seams.line_to(spt(bounds, cx + 79.0, top_y + 143.0, s));
    seams.line_to(spt(bounds, cx + 14.0, top_y + 140.0, s));
    if let Ok(path) = seams.build() {
        window.paint_path(path, c_rgb(finish.seam_hex));
    }

    // 6. Center recessed spine channel (sized dynamically to real TopDpiLayout!)
    let (island_top, island_h) = match cfg.top_dpi_layout {
        TopDpiLayout::DualTop => (32.0f32, 162.0f32),
        TopDpiLayout::SingleTop => (32.0, 134.0),
        TopDpiLayout::BottomOnly => (32.0, 68.0),
    };
    window.paint_quad(
        PaintQuad::new(Bounds::new(
            spt(bounds, cx - 14.0, top_y + island_top, s),
            size(px(28.0 * s), px(island_h * s)),
        ))
        .background(c_rgb(0x11151C))
        .corner_radii(px(13.0 * s))
        .border_widths(px(0.8))
        .border_color(c_rgb(0x2C3445)),
    );

    // Scroll well & metallic side rails
    window.paint_quad(
        PaintQuad::new(Bounds::centered_at(
            spt(bounds, cx, top_y + 64.0, s),
            size(px(23.0 * s), px(54.0 * s)),
        ))
        .background(c_rgb(0x090B0E))
        .corner_radii(px(7.0 * s)),
    );
    for side in [-9.0f32, 9.0f32] {
        window.paint_quad(
            PaintQuad::new(Bounds::centered_at(
                spt(bounds, cx + side, top_y + 64.0, s),
                size(px(2.0 * s), px(44.0 * s)),
            ))
            .background(c_rgb(0x4A5468))
            .corner_radii(px(1.0 * s)),
        );
    }

    // Ribbed scroll wheel (slot 2)
    let scroll_sel = cfg.selected_slot == Some(2);
    let scroll_hov = cfg.hovered_slot == Some(2);
    window.paint_quad(
        PaintQuad::new(Bounds::centered_at(
            spt(bounds, cx, top_y + 64.0, s),
            size(px(15.5 * s), px(48.0 * s)),
        ))
        .background(c_rgb(if scroll_sel {
            ACCENT
        } else if scroll_hov {
            0x273346
        } else {
            0x1A1E27
        }))
        .corner_radii(px(4.5 * s))
        .border_widths(px(1.0))
        .border_color(c_rgb(if scroll_sel {
            0xFFFFFF
        } else if scroll_hov {
            ACCENT_HOVER
        } else {
            0x31394A
        })),
    );
    for step in -4i32..=4i32 {
        let dy = step as f32 * 4.5;
        window.paint_quad(
            PaintQuad::new(Bounds::centered_at(
                spt(bounds, cx, top_y + 64.0 + dy, s),
                size(px(12.5 * s), px(1.4 * s)),
            ))
            .background(c_rgb(if scroll_sel { 0x0B4B69 } else { 0x0B0D12 })),
        );
    }

    // Top DPI buttons — only drawn on models that physically have them on top!
    let dpi_buttons: Vec<(usize, f32)> = match cfg.top_dpi_layout {
        TopDpiLayout::DualTop => {
            if cfg.has_dpi_down {
                vec![(4, 126.0), (5, 152.0)]
            } else {
                vec![(4, 126.0)]
            }
        }
        TopDpiLayout::SingleTop => vec![(4, 126.0)],
        TopDpiLayout::BottomOnly => Vec::new(),
    };
    for (slot, y_off) in dpi_buttons {
        let is_sel = cfg.selected_slot == Some(slot);
        let is_hov = cfg.hovered_slot == Some(slot);
        window.paint_quad(
            PaintQuad::new(Bounds::centered_at(
                spt(bounds, cx, top_y + y_off, s),
                size(px(15.0 * s), px(22.0 * s)),
            ))
            .background(c_rgb(if is_sel {
                ACCENT
            } else if is_hov {
                0x36445C
            } else {
                0x252B38
            }))
            .corner_radii(px(4.5 * s))
            .border_widths(px(1.2))
            .border_color(c_rgb(if is_sel {
                0xFFFFFF
            } else if is_hov {
                ACCENT_HOVER
            } else {
                0x0B0D12
            })),
        );
    }

    // Top DPI / RGB LED indicator (only painted if hardware actually has an indicator or RGB LED)
    if cfg.has_dpi_indicator || cfg.has_rgb_modes {
        let (led_y, is_pinhole) = match cfg.top_dpi_layout {
            TopDpiLayout::DualTop => (
                if cfg.has_dpi_down {
                    top_y + 177.0
                } else {
                    top_y + 156.0
                },
                false,
            ),
            TopDpiLayout::SingleTop => (top_y + 152.0, !cfg.has_rgb_modes),
            TopDpiLayout::BottomOnly => (top_y + 114.0, !cfg.has_rgb_modes),
        };
        let outer_a = (54.0 * cfg.led.glow_intensity).round().max(16.0) as u8;
        let inner_a = (118.0 * cfg.led.glow_intensity).round().max(38.0) as u8;
        let scale_led = if is_pinhole { 0.62 } else { 1.0 };

        window.paint_quad(
            PaintQuad::new(Bounds::centered_at(
                spt(bounds, cx, led_y, s),
                size(px(24.0 * scale_led * s), px(24.0 * scale_led * s)),
            ))
            .background(rgb_alpha_to_gpui(cfg.led.top_led, outer_a))
            .corner_radii(px(12.0 * scale_led * s)),
        );
        window.paint_quad(
            PaintQuad::new(Bounds::centered_at(
                spt(bounds, cx, led_y, s),
                size(px(13.0 * scale_led * s), px(13.0 * scale_led * s)),
            ))
            .background(rgb_alpha_to_gpui(cfg.led.top_led, inner_a))
            .corner_radii(px(6.5 * scale_led * s)),
        );
        window.paint_quad(
            PaintQuad::new(Bounds::centered_at(
                spt(bounds, cx, led_y, s),
                size(px(6.5 * scale_led * s), px(6.5 * scale_led * s)),
            ))
            .background(rgb_to_gpui(cfg.led.top_led))
            .corner_radii(px(3.25 * scale_led * s)),
        );
    }

    // 7. CAD-style elbow leader lines & anchor pins in ButtonMap mode
    if cfg.draw_callouts {
        for hs in &CALLOUTS {
            if !cfg.has_dpi_down && hs.slot_index == 5 {
                continue;
            }
            let is_sel = cfg.selected_slot == Some(hs.slot_index);
            let is_hov = cfg.hovered_slot == Some(hs.slot_index);
            let active = is_sel || is_hov;
            let is_left = hs.left < cx;
            let pill_x = if is_left { hs.left + hs.width } else { hs.left };
            let elbow_x = if is_left {
                pill_x + 12.0
            } else {
                pill_x - 12.0
            };
            let pill_y = hs.top + 16.0;
            let (anchor_x, anchor_y) = hs.adjusted_anchor(silhouette, cfg.top_dpi_layout);

            let mut line = PathBuilder::stroke(px(if is_sel {
                1.6
            } else if is_hov {
                1.3
            } else {
                1.0
            }));
            line.move_to(spt(bounds, pill_x, pill_y, s));
            line.line_to(spt(bounds, elbow_x, pill_y, s));
            line.line_to(spt(bounds, anchor_x, anchor_y, s));
            if let Ok(path) = line.build() {
                window.paint_path(
                    path,
                    c_rgb(if is_sel {
                        ACCENT
                    } else if is_hov {
                        ACCENT_HOVER
                    } else {
                        BORDER_SUBTLE
                    }),
                );
            }

            if active {
                window.paint_quad(
                    PaintQuad::new(Bounds::centered_at(
                        spt(bounds, anchor_x, anchor_y, s),
                        size(px(13.0 * s), px(13.0 * s)),
                    ))
                    .background(rgb_alpha_to_gpui(
                        [0, 184, 252],
                        if is_sel { 0x3D } else { 0x24 },
                    ))
                    .corner_radii(px(6.5 * s)),
                );
            }
            window.paint_quad(
                PaintQuad::new(Bounds::centered_at(
                    spt(bounds, anchor_x, anchor_y, s),
                    size(
                        px((if active { 7.0 } else { 5.0 }) * s),
                        px((if active { 7.0 } else { 5.0 }) * s),
                    ),
                ))
                .background(c_rgb(if active { ACCENT_HOVER } else { TEXT_MUTED }))
                .corner_radii(px(3.5 * s)),
            );
        }
    }
}
