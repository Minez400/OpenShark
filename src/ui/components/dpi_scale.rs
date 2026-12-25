use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, Bounds, IntoElement, MouseButton, MouseDownEvent, PaintQuad, Pixels, Window, canvas, div,
    point, prelude::*, px, relative, size,
};

use crate::model::x6_state::DpiStage;
use crate::ui::components::slider::dpi_to_sqrt_ratio;
use crate::ui::theme::{
    BG_HOVER, BG_PANEL, BORDER_SUBTLE, TEXT_MUTED, c_rgb, rgb_alpha_to_gpui, rgb_to_gpui,
};

/// Computes non-overlapping, sensor-appropriate graduation ticks along the sqrt DPI axis.
pub fn dpi_scale_ticks(min_dpi: u16, max_dpi: u16) -> Vec<(u16, String, f32)> {
    let candidates: &[u16] = if max_dpi >= 36_000 {
        &[min_dpi, 800, 3_200, 12_000, max_dpi]
    } else if max_dpi >= 20_000 {
        &[min_dpi, 800, 3_200, 10_000, max_dpi]
    } else {
        &[min_dpi, 800, 3_200, 8_000, max_dpi]
    };

    let mut out = Vec::with_capacity(candidates.len());
    for &dpi in candidates {
        if dpi < min_dpi || dpi > max_dpi {
            continue;
        }
        if out.iter().any(|(d, _, _)| *d == dpi) {
            continue;
        }
        let ratio = dpi_to_sqrt_ratio(dpi, min_dpi, max_dpi);
        let label = format_dpi_tick(dpi);
        out.push((dpi, label, ratio));
    }
    out
}

fn format_dpi_tick(dpi: u16) -> String {
    if dpi >= 10_000 && dpi.is_multiple_of(1000) {
        format!("{}k", dpi / 1000)
    } else if dpi >= 1000 && dpi.is_multiple_of(100) {
        let whole = dpi / 1000;
        let tenth = (dpi % 1000) / 100;
        if tenth == 0 {
            format!("{whole}k")
        } else {
            format!("{whole}.{tenth}k")
        }
    } else {
        dpi.to_string()
    }
}

/// Visual DPI scale plotting all active stages on a sqrt track with exact tick-aligned labels.
pub fn dpi_scale_graph<F>(
    stages: &[DpiStage; 6],
    dpi_count: u8,
    active_idx: u8,
    min_dpi: u16,
    max_dpi: u16,
    on_select: F,
) -> impl IntoElement
where
    F: Fn(usize, &mut Window, &mut App) + 'static,
{
    let count = usize::from(dpi_count.clamp(1, 6));
    let active = usize::from(active_idx).min(count - 1);
    let points: Vec<(usize, u16, [u8; 3])> = stages
        .iter()
        .take(count)
        .enumerate()
        .map(|(i, s)| (i, s.dpi, s.color))
        .collect();
    let ticks = dpi_scale_ticks(min_dpi, max_dpi);
    let tick_ratios: Vec<f32> = ticks.iter().map(|(_, _, r)| *r).collect();

    let bounds_cell: Rc<Cell<Option<Bounds<Pixels>>>> = Rc::new(Cell::new(None));
    let bounds_prepaint = bounds_cell.clone();
    let bounds_click = bounds_cell;
    let points_paint = points.clone();
    let points_click = points;

    // Position each label directly underneath its sqrt tick using relative percentage positioning.
    let tick_count = ticks.len();
    let label_els = ticks.into_iter().enumerate().map(|(i, (_, label, ratio))| {
        let is_first = i == 0;
        let is_last = i + 1 == tick_count;
        if is_first {
            div()
                .absolute()
                .left(px(4.))
                .top_0()
                .text_xs()
                .text_color(c_rgb(TEXT_MUTED))
                .child(label)
        } else if is_last {
            div()
                .absolute()
                .right(px(4.))
                .top_0()
                .text_xs()
                .text_color(c_rgb(TEXT_MUTED))
                .child(label)
        } else {
            // Center-aligned around the exact tick ratio on the track
            let clamped_ratio = ratio.clamp(0.10, 0.90);
            div()
                .absolute()
                .left(relative(clamped_ratio))
                .ml(px(-18.))
                .w(px(36.))
                .top_0()
                .flex()
                .justify_center()
                .text_xs()
                .text_color(c_rgb(TEXT_MUTED))
                .child(label)
        }
    });

    div()
        .flex()
        .flex_col()
        .gap_0p5()
        .child(
            div()
                .id("dpi-scale-bar")
                .h(px(34.))
                .w_full()
                .cursor_pointer()
                .on_mouse_down(MouseButton::Left, move |ev: &MouseDownEvent, window, cx| {
                    if let Some(bounds) = bounds_click.get() {
                        let pad = 10.0f32;
                        let usable = (f32::from(bounds.size.width) - pad * 2.0).max(1.0);
                        let click_x = f32::from(ev.position.x - bounds.origin.x) - pad;
                        let mut best_idx = 0usize;
                        let mut best_dist = f32::MAX;
                        for &(idx, dpi, _) in &points_click {
                            let mx = dpi_to_sqrt_ratio(dpi, min_dpi, max_dpi) * usable;
                            let d = (mx - click_x).abs();
                            if d < best_dist {
                                best_dist = d;
                                best_idx = idx;
                            }
                        }
                        on_select(best_idx, window, cx);
                    }
                })
                .child(
                    canvas(
                        move |bounds, _, _| bounds_prepaint.set(Some(bounds)),
                        move |bounds, _, window, _| {
                            let pad = px(10.);
                            let usable_w = (bounds.size.width - pad * 2.).max(px(1.));
                            let cy = bounds.origin.y + bounds.size.height * 0.45;

                            window.paint_quad(
                                PaintQuad::new(Bounds::new(
                                    point(bounds.origin.x + pad, cy - px(2.)),
                                    size(usable_w, px(4.)),
                                ))
                                .background(c_rgb(BG_HOVER))
                                .corner_radii(px(2.)),
                            );

                            for &r in &tick_ratios {
                                let tx = bounds.origin.x + pad + usable_w * r;
                                window.paint_quad(
                                    PaintQuad::new(Bounds::centered_at(
                                        point(tx, cy + px(10.)),
                                        size(px(1.), px(5.)),
                                    ))
                                    .background(c_rgb(BORDER_SUBTLE)),
                                );
                            }

                            for &(idx, dpi, color) in &points_paint {
                                if idx == active {
                                    continue;
                                }
                                let mx = bounds.origin.x
                                    + pad
                                    + usable_w * dpi_to_sqrt_ratio(dpi, min_dpi, max_dpi);
                                window.paint_quad(
                                    PaintQuad::new(Bounds::centered_at(
                                        point(mx, cy),
                                        size(px(10.), px(10.)),
                                    ))
                                    .background(rgb_to_gpui(color))
                                    .corner_radii(px(5.))
                                    .border_widths(px(1.5))
                                    .border_color(c_rgb(BG_PANEL)),
                                );
                            }

                            if let Some(&(_, dpi, color)) = points_paint.get(active) {
                                let mx = bounds.origin.x
                                    + pad
                                    + usable_w * dpi_to_sqrt_ratio(dpi, min_dpi, max_dpi);
                                window.paint_quad(
                                    PaintQuad::new(Bounds::centered_at(
                                        point(mx, cy),
                                        size(px(22.), px(22.)),
                                    ))
                                    .background(rgb_alpha_to_gpui(color, 0x3A))
                                    .corner_radii(px(11.)),
                                );
                                window.paint_quad(
                                    PaintQuad::new(Bounds::centered_at(
                                        point(mx, cy),
                                        size(px(13.), px(13.)),
                                    ))
                                    .background(rgb_to_gpui(color))
                                    .corner_radii(px(6.5))
                                    .border_widths(px(2.))
                                    .border_color(c_rgb(0xFFFFFF)),
                                );
                            }
                        },
                    )
                    .size_full(),
                ),
        )
        .child(div().relative().w_full().h(px(16.)).children(label_els))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dpi_ticks_are_strictly_increasing_for_18k_26k_and_42k_sensors() {
        for max_dpi in [18_000u16, 26_000, 42_000] {
            let ticks = dpi_scale_ticks(50, max_dpi);
            assert!(ticks.len() >= 4);
            assert_eq!(ticks.first().unwrap().0, 50);
            assert_eq!(ticks.last().unwrap().0, max_dpi);
            assert!((ticks.first().unwrap().2 - 0.0).abs() < 1e-4);
            assert!((ticks.last().unwrap().2 - 1.0).abs() < 1e-4);
            for w in ticks.windows(2) {
                assert!(w[0].2 < w[1].2);
            }
        }
    }
}
