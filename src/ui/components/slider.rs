use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, Bounds, IntoElement, MouseButton, MouseDownEvent, PaintQuad, Pixels, Rgba, Window, canvas,
    div, point, prelude::*, px, size,
};

use crate::ui::theme::{BG_HOVER, BORDER_SUBTLE, c_rgb, rgb_alpha_to_gpui};

pub const SLIDER_PAD_PX: f32 = 8.0;

pub type SliderMoveFn = Box<dyn Fn(Pixels, Bounds<Pixels>, &mut Window, &mut App)>;
pub type SliderCommitFn = Box<dyn Fn(&mut Window, &mut App)>;

#[derive(Debug, Clone, Copy)]
pub struct SliderRange {
    pub value: f32,
    pub min: f32,
    pub max: f32,
    pub step: f32,
}

impl SliderRange {
    pub const fn new(value: f32, min: f32, max: f32, step: f32) -> Self {
        Self {
            value,
            min,
            max,
            step,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct DpiSliderRange {
    pub dpi: u16,
    pub min_dpi: u16,
    pub max_dpi: u16,
    pub step: u16,
}

impl DpiSliderRange {
    pub const fn new(dpi: u16, min_dpi: u16, max_dpi: u16, step: u16) -> Self {
        Self {
            dpi,
            min_dpi,
            max_dpi,
            step,
        }
    }
}

/// Active window-level drag capture so dragging never drops when the cursor leaves a thin 22 px slider.
pub struct ActiveSliderDrag {
    pub bounds: Bounds<Pixels>,
    pub on_move: SliderMoveFn,
    pub on_commit: SliderCommitFn,
}

impl ActiveSliderDrag {
    pub fn update(&self, x: Pixels, window: &mut Window, cx: &mut App) {
        (self.on_move)(x, self.bounds, window, cx);
    }

    pub fn finish(&self, window: &mut Window, cx: &mut App) {
        (self.on_commit)(window, cx);
    }
}

pub fn snap_slider_value(
    x: Pixels,
    bounds: Bounds<Pixels>,
    min: f32,
    max: f32,
    step: f32,
) -> Option<f32> {
    let w = f32::from(bounds.size.width) - SLIDER_PAD_PX * 2.0;
    if w <= 1.0 || max <= min {
        return None;
    }
    let ratio = ((f32::from(x - bounds.origin.x) - SLIDER_PAD_PX) / w).clamp(0.0, 1.0);
    let raw = min + ratio * (max - min);
    let stepped = if step > 0.0 {
        min + ((raw - min) / step).round() * step
    } else {
        raw
    };
    Some(stepped.clamp(min, max))
}

pub fn dpi_to_sqrt_ratio(dpi: u16, min_dpi: u16, max_dpi: u16) -> f32 {
    let min_s = f32::from(min_dpi).sqrt();
    let max_s = f32::from(max_dpi.max(min_dpi + 50)).sqrt();
    ((f32::from(dpi.clamp(min_dpi, max_dpi)).sqrt() - min_s) / (max_s - min_s)).clamp(0.0, 1.0)
}

pub fn sqrt_ratio_to_dpi(ratio: f32, min_dpi: u16, max_dpi: u16, step: u16) -> u16 {
    let min_s = f32::from(min_dpi).sqrt();
    let max_s = f32::from(max_dpi.max(min_dpi + 50)).sqrt();
    let s = min_s + ratio.clamp(0.0, 1.0) * (max_s - min_s);
    let raw = (s * s)
        .round()
        .clamp(f32::from(min_dpi), f32::from(max_dpi)) as u16;
    let step = step.max(1);
    (((raw + step / 2) / step) * step).clamp(min_dpi, max_dpi)
}

fn paint_slider_canvas(
    bounds: Bounds<Pixels>,
    ratio: f32,
    accent: Rgba,
    dragging: bool,
    window: &mut Window,
) {
    let pad = px(SLIDER_PAD_PX);
    let usable_w = (bounds.size.width - pad * 2.0).max(px(1.0));
    let cy = bounds.origin.y + bounds.size.height * 0.5;
    let track_h = px(4.);
    let track_bounds = Bounds::new(
        point(bounds.origin.x + pad, cy - track_h * 0.5),
        size(usable_w, track_h),
    );
    window.paint_quad(
        PaintQuad::new(track_bounds)
            .background(c_rgb(BG_HOVER))
            .border_widths(px(0.5))
            .border_color(c_rgb(BORDER_SUBTLE))
            .corner_radii(px(2.0)),
    );

    let fill_w = usable_w * ratio.clamp(0.0, 1.0);
    if fill_w > px(1.) {
        window.paint_quad(
            PaintQuad::new(Bounds::new(track_bounds.origin, size(fill_w, track_h)))
                .background(accent)
                .corner_radii(px(2.0)),
        );
    }

    let thumb_x = track_bounds.origin.x + fill_w;
    if dragging {
        let halo_r = px(10.5);
        let halo_rgb = [
            (accent.color.red * 255.0).round() as u8,
            (accent.color.green * 255.0).round() as u8,
            (accent.color.blue * 255.0).round() as u8,
        ];
        window.paint_quad(
            PaintQuad::new(Bounds::centered_at(
                point(thumb_x, cy),
                size(halo_r * 2., halo_r * 2.),
            ))
            .background(rgb_alpha_to_gpui(halo_rgb, 0x38))
            .corner_radii(halo_r),
        );
    }

    let thumb_r = if dragging { px(6.5) } else { px(5.8) };
    window.paint_quad(
        PaintQuad::new(Bounds::centered_at(
            point(thumb_x, cy),
            size(thumb_r * 2., thumb_r * 2.),
        ))
        .background(c_rgb(0xFFFFFF))
        .corner_radii(thumb_r)
        .border_widths(px(1.8))
        .border_color(accent),
    );
}

/// Precision horizontal slider with click + root-captured drag + commit-on-release.
pub fn slider_track<F, C, S>(
    id: impl Into<gpui::ElementId>,
    range: SliderRange,
    accent: Rgba,
    on_change: F,
    on_commit: C,
    on_start_drag: S,
) -> impl IntoElement
where
    F: Fn(f32, &mut Window, &mut App) + 'static,
    C: Fn(&mut Window, &mut App) + 'static,
    S: Fn(ActiveSliderDrag, &mut Window, &mut App) + 'static,
{
    let SliderRange {
        value,
        min,
        max,
        step,
    } = range;
    let ratio = if max > min {
        ((value - min) / (max - min)).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let bounds_cell: Rc<Cell<Option<Bounds<Pixels>>>> = Rc::new(Cell::new(None));
    let on_change = Rc::new(on_change);
    let on_commit = Rc::new(on_commit);

    let bounds_prepaint = bounds_cell.clone();
    let bounds_down = bounds_cell;

    div()
        .id(id)
        .h(px(24.))
        .flex_1()
        .flex()
        .items_center()
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, move |ev: &MouseDownEvent, window, cx| {
            if let Some(bounds) = bounds_down.get() {
                if let Some(next) = snap_slider_value(ev.position.x, bounds, min, max, step) {
                    on_change(next, window, cx);
                }
                let cb_move = on_change.clone();
                let cb_commit = on_commit.clone();
                let drag = ActiveSliderDrag {
                    bounds,
                    on_move: Box::new(move |x, b, w, cx| {
                        if let Some(next) = snap_slider_value(x, b, min, max, step) {
                            cb_move(next, w, cx);
                        }
                    }),
                    on_commit: Box::new(move |w, cx| cb_commit(w, cx)),
                };
                on_start_drag(drag, window, cx);
            }
        })
        .child(
            canvas(
                move |bounds, _w, _cx| bounds_prepaint.set(Some(bounds)),
                move |bounds, _, window, _| {
                    paint_slider_canvas(bounds, ratio, accent, false, window);
                },
            )
            .size_full(),
        )
}

/// Non-linear (sqrt) DPI slider matching `dpi_scale_graph`, with global drag capture.
pub fn dpi_slider_track<F, C, S>(
    id: impl Into<gpui::ElementId>,
    range: DpiSliderRange,
    accent: Rgba,
    on_change: F,
    on_commit: C,
    on_start_drag: S,
) -> impl IntoElement
where
    F: Fn(u16, &mut Window, &mut App) + 'static,
    C: Fn(&mut Window, &mut App) + 'static,
    S: Fn(ActiveSliderDrag, &mut Window, &mut App) + 'static,
{
    let DpiSliderRange {
        dpi,
        min_dpi,
        max_dpi,
        step,
    } = range;
    let ratio = dpi_to_sqrt_ratio(dpi, min_dpi, max_dpi);
    let bounds_cell: Rc<Cell<Option<Bounds<Pixels>>>> = Rc::new(Cell::new(None));
    let on_change = Rc::new(on_change);
    let on_commit = Rc::new(on_commit);

    let bounds_prepaint = bounds_cell.clone();
    let bounds_down = bounds_cell;

    let snap_dpi = move |x: Pixels, bounds: Bounds<Pixels>| -> Option<u16> {
        let w = f32::from(bounds.size.width) - SLIDER_PAD_PX * 2.0;
        if w <= 1.0 {
            return None;
        }
        let r = ((f32::from(x - bounds.origin.x) - SLIDER_PAD_PX) / w).clamp(0.0, 1.0);
        Some(sqrt_ratio_to_dpi(r, min_dpi, max_dpi, step))
    };

    div()
        .id(id)
        .h(px(24.))
        .w_full()
        .flex()
        .items_center()
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, move |ev: &MouseDownEvent, window, cx| {
            if let Some(bounds) = bounds_down.get() {
                if let Some(next) = snap_dpi(ev.position.x, bounds) {
                    on_change(next, window, cx);
                }
                let cb_move = on_change.clone();
                let cb_commit = on_commit.clone();
                let drag = ActiveSliderDrag {
                    bounds,
                    on_move: Box::new(move |x, b, w, cx| {
                        if let Some(next) = snap_dpi(x, b) {
                            cb_move(next, w, cx);
                        }
                    }),
                    on_commit: Box::new(move |w, cx| cb_commit(w, cx)),
                };
                on_start_drag(drag, window, cx);
            }
        })
        .child(
            canvas(
                move |bounds, _w, _cx| bounds_prepaint.set(Some(bounds)),
                move |bounds, _, window, _| {
                    paint_slider_canvas(bounds, ratio, accent, false, window);
                },
            )
            .size_full(),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slider_clamps_out_of_bounds_drag_coordinates() {
        let bounds = Bounds::new(point(px(100.), px(10.)), size(px(216.), px(24.)));
        assert_eq!(snap_slider_value(px(0.), bounds, 1.0, 60.0, 1.0), Some(1.0));
        assert_eq!(
            snap_slider_value(px(500.), bounds, 1.0, 60.0, 1.0),
            Some(60.0)
        );
        assert_eq!(
            snap_slider_value(px(208.), bounds, 0.0, 100.0, 5.0),
            Some(50.0)
        );
    }

    #[test]
    fn sqrt_dpi_slider_roundtrip_is_accurate() {
        for dpi in [50u16, 400, 800, 1600, 3200, 6400, 16000, 26000] {
            let r = dpi_to_sqrt_ratio(dpi, 50, 26_000);
            let back = sqrt_ratio_to_dpi(r, 50, 26_000, 50);
            assert_eq!(back, dpi);
        }
    }
}
