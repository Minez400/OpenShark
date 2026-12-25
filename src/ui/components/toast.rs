use std::time::{Duration, Instant};

use gpui::{
    Animation, AnimationExt, App, ClickEvent, IntoElement, Window, div, ease_out_quint, prelude::*,
    px,
};

use crate::ui::components::icons::{Icon, icon};
use crate::ui::theme::{
    ACCENT, ACCENT_SOFT, BG_OVERLAY, BORDER_SUBTLE, ERROR, ERROR_SOFT, SUCCESS, SUCCESS_SOFT,
    TEXT_PRIMARY, TEXT_SECONDARY, WARNING, WARNING_SOFT, c_rgb,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Debug, Clone)]
pub struct ToastState {
    pub id: u64,
    pub message: String,
    pub kind: ToastKind,
    pub created_at: Instant,
}

impl ToastState {
    pub fn should_auto_dismiss(&self) -> bool {
        match self.kind {
            ToastKind::Error => false,
            ToastKind::Warning => self.created_at.elapsed() >= Duration::from_millis(6000),
            ToastKind::Info | ToastKind::Success => {
                self.created_at.elapsed() >= Duration::from_millis(4000)
            }
        }
    }
}

/// Floating corner toast pill with entrance animation, semantic icon, and dismiss button.
pub fn render_toast_overlay<F>(toast: &ToastState, on_dismiss: F) -> impl IntoElement
where
    F: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
{
    let (ic, accent_hex, bg_hex) = match toast.kind {
        ToastKind::Success => (Icon::Check, SUCCESS, SUCCESS_SOFT),
        ToastKind::Warning => (Icon::AlertTriangle, WARNING, WARNING_SOFT),
        ToastKind::Error => (Icon::AlertTriangle, ERROR, ERROR_SOFT),
        ToastKind::Info => (Icon::Info, ACCENT, ACCENT_SOFT),
    };

    let card = div()
        .max_w(px(420.))
        .px_3p5()
        .py_2p5()
        .rounded_xl()
        .bg(c_rgb(BG_OVERLAY))
        .border_1()
        .border_color(c_rgb(accent_hex))
        .shadow_lg()
        .flex()
        .items_center()
        .gap_2p5()
        .child(
            div()
                .size(px(22.))
                .flex_shrink_0()
                .rounded_md()
                .bg(c_rgb(bg_hex))
                .flex()
                .items_center()
                .justify_center()
                .child(icon(ic, 13.5, c_rgb(accent_hex))),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_xs()
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(c_rgb(TEXT_PRIMARY))
                .child(toast.message.clone()),
        )
        .child(
            div()
                .id("toast-dismiss-btn")
                .size(px(22.))
                .flex_shrink_0()
                .rounded_md()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|s| s.bg(c_rgb(BORDER_SUBTLE)))
                .on_click(on_dismiss)
                .child(icon(Icon::Close, 12.0, c_rgb(TEXT_SECONDARY))),
        )
        .with_animation(
            ("toast-enter", toast.id),
            Animation::new(Duration::from_millis(220)).with_easing(ease_out_quint()),
            |el, delta| el.opacity(delta).mb(px((1.0 - delta) * 8.0)),
        );

    div().absolute().right_4().bottom(px(36.)).child(card)
}
