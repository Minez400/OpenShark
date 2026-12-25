use gpui::{Bounds, PaintQuad, PathBuilder, Pixels, Point, Window, point, px, size};

use crate::core::spec::DeviceSilhouette;
use crate::ui::theme::{c_rgb, rgb_alpha_to_gpui};

#[derive(Clone, Copy)]
struct StageFrame {
    bounds: Bounds<Pixels>,
    cx: f32,
    top_y: f32,
    scale: f32,
}

impl StageFrame {
    fn pt(self, dx: f32, dy: f32) -> Point<Pixels> {
        point(
            self.bounds.origin.x + px((self.cx + dx) * self.scale),
            self.bounds.origin.y + px((self.top_y + dy) * self.scale),
        )
    }

    fn paint_polygon(self, pts: &[(f32, f32)], fill_hex: u32, rim_hex: u32, window: &mut Window) {
        if pts.len() < 3 {
            return;
        }
        let mut fill_pb = PathBuilder::fill();
        fill_pb.move_to(self.pt(pts[0].0, pts[0].1));
        for &(dx, dy) in &pts[1..] {
            fill_pb.line_to(self.pt(dx, dy));
        }
        fill_pb.close();
        if let Ok(path) = fill_pb.build() {
            window.paint_path(path, c_rgb(fill_hex));
        }

        let mut stroke_pb = PathBuilder::stroke(px(0.95 * self.scale));
        stroke_pb.move_to(self.pt(pts[0].0, pts[0].1));
        for &(dx, dy) in &pts[1..] {
            stroke_pb.line_to(self.pt(dx, dy));
        }
        stroke_pb.close();
        if let Ok(path) = stroke_pb.build() {
            window.paint_path(path, c_rgb(rim_hex));
        }
    }

    fn paint_diamond(self, center: (f32, f32), radius: (f32, f32), window: &mut Window) {
        let (dx, dy) = center;
        let (rx, ry) = radius;
        let pts = [(dx, dy - ry), (dx + rx, dy), (dx, dy + ry), (dx - rx, dy)];
        self.paint_polygon(&pts, 0x0B0E14, 0x414E66, window);
    }
}

/// Shell material finish palette tailored to plastic matte vs CNC magnesium alloy chassis.
pub struct ShellFinish {
    pub outer_hex: u32,
    pub crown_hex: u32,
    pub rim_hex: u32,
    pub seam_hex: u32,
}

pub fn shell_finish(silhouette: DeviceSilhouette) -> ShellFinish {
    match silhouette {
        DeviceSilhouette::MagnesiumDiamond => ShellFinish {
            outer_hex: 0x1B222F,
            crown_hex: 0x283244,
            rim_hex: 0x566682,
            seam_hex: 0x0C1017,
        },
        DeviceSilhouette::MagnesiumLattice => ShellFinish {
            outer_hex: 0x19202C,
            crown_hex: 0x252E3E,
            rim_hex: 0x4E5D77,
            seam_hex: 0x0B0F16,
        },
        _ => ShellFinish {
            outer_hex: 0x161B24,
            crown_hex: 0x1E2430,
            rim_hex: 0x364054,
            seam_hex: 0x0E121A,
        },
    }
}

/// Paints model-specific surface details on top of the mouse crown:
/// - Attack Shark R2: sharp CNC magnesium diamond & triangular cutouts + side ribs
/// - Attack Shark R3: staggered CNC magnesium hexagonal/grid lattice + side slots
/// - Ajazz AJ159 Pro: elevated rear claw-hump highlight
/// - VXE R1 Pro: sculpted trigger finger comfort grooves
/// - Attack Shark R1 / X11: ergonomic palm slope & thumb-scoop highlight
pub fn paint_silhouette_details(
    bounds: Bounds<Pixels>,
    cx: f32,
    top_y: f32,
    s: f32,
    silhouette: DeviceSilhouette,
    window: &mut Window,
) {
    let frame = StageFrame {
        bounds,
        cx,
        top_y,
        scale: s,
    };

    match silhouette {
        DeviceSilhouette::MagnesiumDiamond => {
            window.paint_quad(
                PaintQuad::new(Bounds::centered_at(
                    frame.pt(0.0, 228.0),
                    size(px(96.0 * s), px(124.0 * s)),
                ))
                .background(rgb_alpha_to_gpui([8, 12, 18], 0x35))
                .corner_radii(px(44.0 * s)),
            );

            // Central diamond spine cutouts (R2 signature geometric CNC exoskeleton)
            frame.paint_diamond((0.0, 166.0), (14.0, 18.0), window);
            frame.paint_diamond((0.0, 212.0), (17.5, 22.0), window);
            frame.paint_diamond((0.0, 258.0), (15.0, 19.0), window);
            frame.paint_diamond((0.0, 298.0), (10.5, 13.5), window);

            // Symmetrical lateral angled triangular cutouts flanking the center rib
            for sign in [-1.0f32, 1.0f32] {
                let tri_upper = [
                    (19.0 * sign, 160.0),
                    (52.0 * sign, 174.0),
                    (23.0 * sign, 200.0),
                ];
                frame.paint_polygon(&tri_upper, 0x0B0E14, 0x414E66, window);

                let tri_mid = [
                    (24.0 * sign, 208.0),
                    (59.0 * sign, 218.0),
                    (24.0 * sign, 248.0),
                ];
                frame.paint_polygon(&tri_mid, 0x0B0E14, 0x414E66, window);

                let tri_lower = [
                    (21.0 * sign, 256.0),
                    (54.0 * sign, 266.0),
                    (17.0 * sign, 294.0),
                ];
                frame.paint_polygon(&tri_lower, 0x0B0E14, 0x414E66, window);

                for &(y_slot, w_slot) in &[(192.0f32, 8.0f32), (228.0, 9.0), (262.0, 8.0)] {
                    window.paint_quad(
                        PaintQuad::new(Bounds::centered_at(
                            frame.pt(67.0 * sign, y_slot),
                            size(px(w_slot * s), px(20.0 * s)),
                        ))
                        .background(c_rgb(0x0B0E14))
                        .corner_radii(px(3.5 * s))
                        .border_widths(px(0.85))
                        .border_color(c_rgb(0x414E66)),
                    );
                }
            }
        }
        DeviceSilhouette::MagnesiumLattice => {
            let rows: &[(f32, &[f32])] = &[
                (164.0, &[-28.0, 0.0, 28.0]),
                (190.0, &[-44.0, -15.0, 15.0, 44.0]),
                (216.0, &[-54.0, -27.0, 0.0, 27.0, 54.0]),
                (242.0, &[-46.0, -16.0, 16.0, 46.0]),
                (268.0, &[-34.0, 0.0, 34.0]),
                (292.0, &[-18.0, 18.0]),
            ];
            for &(row_y, xs) in rows {
                for &dx in xs {
                    let rx = 9.0;
                    let ry = 10.2;
                    let hex = [
                        (dx, row_y - ry),
                        (dx + rx, row_y - ry * 0.45),
                        (dx + rx, row_y + ry * 0.45),
                        (dx, row_y + ry),
                        (dx - rx, row_y + ry * 0.45),
                        (dx - rx, row_y - ry * 0.45),
                    ];
                    frame.paint_polygon(&hex, 0x0A0D13, 0x3D4960, window);
                }
            }
            for sign in [-1.0f32, 1.0f32] {
                for &y_slot in &[196.0f32, 232.0, 266.0] {
                    window.paint_quad(
                        PaintQuad::new(Bounds::centered_at(
                            frame.pt(70.0 * sign, y_slot),
                            size(px(7.5 * s), px(18.0 * s)),
                        ))
                        .background(c_rgb(0x0A0D13))
                        .corner_radii(px(3.0 * s))
                        .border_widths(px(0.8))
                        .border_color(c_rgb(0x3D4960)),
                    );
                }
            }
        }
        DeviceSilhouette::SymmetricalHump => {
            window.paint_quad(
                PaintQuad::new(Bounds::centered_at(
                    frame.pt(0.0, 260.0),
                    size(px(126.0 * s), px(108.0 * s)),
                ))
                .background(rgb_alpha_to_gpui([255, 255, 255], 0x0A))
                .corner_radii(px(54.0 * s)),
            );
            let mut arch = PathBuilder::stroke(px(1.1 * s));
            arch.move_to(frame.pt(-44.0, 258.0));
            arch.cubic_bezier_to(
                frame.pt(44.0, 258.0),
                frame.pt(-22.0, 290.0),
                frame.pt(22.0, 290.0),
            );
            if let Ok(path) = arch.build() {
                window.paint_path(path, rgb_alpha_to_gpui([255, 255, 255], 0x16));
            }
        }
        DeviceSilhouette::SymmetricalFlat => {
            for sign in [-1.0f32, 1.0f32] {
                window.paint_quad(
                    PaintQuad::new(Bounds::centered_at(
                        frame.pt(44.0 * sign, 68.0),
                        size(px(28.0 * s), px(80.0 * s)),
                    ))
                    .background(rgb_alpha_to_gpui([6, 9, 14], 0x22))
                    .corner_radii(px(14.0 * s)),
                );
            }
            window.paint_quad(
                PaintQuad::new(Bounds::centered_at(
                    frame.pt(0.0, 248.0),
                    size(px(134.0 * s), px(112.0 * s)),
                ))
                .background(rgb_alpha_to_gpui([255, 255, 255], 0x07))
                .corner_radii(px(56.0 * s)),
            );
        }
        DeviceSilhouette::ErgonomicRight | DeviceSilhouette::ErgonomicLong => {
            window.paint_quad(
                PaintQuad::new(Bounds::centered_at(
                    frame.pt(7.0, 232.0),
                    size(px(120.0 * s), px(136.0 * s)),
                ))
                .background(rgb_alpha_to_gpui([255, 255, 255], 0x08))
                .corner_radii(px(60.0 * s)),
            );
            let mut scoop = PathBuilder::stroke(px(1.2 * s));
            scoop.move_to(frame.pt(-70.0, 112.0));
            scoop.cubic_bezier_to(
                frame.pt(-68.0, 232.0),
                frame.pt(-58.0, 150.0),
                frame.pt(-58.0, 196.0),
            );
            if let Ok(path) = scoop.build() {
                window.paint_path(path, rgb_alpha_to_gpui([255, 255, 255], 0x12));
            }
        }
        DeviceSilhouette::SymmetricalCompact
        | DeviceSilhouette::SymmetricalMid
        | DeviceSilhouette::GenericMouse => {
            window.paint_quad(
                PaintQuad::new(Bounds::centered_at(
                    frame.pt(0.0, 244.0),
                    size(px(124.0 * s), px(124.0 * s)),
                ))
                .background(rgb_alpha_to_gpui([255, 255, 255], 0x07))
                .corner_radii(px(62.0 * s)),
            );
        }
    }
}
