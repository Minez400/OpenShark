use gpui::{
    AnyElement, App, ClickEvent, IntoElement, MouseButton, SharedString, Window, div, prelude::*,
    px,
};

use crate::ui::components::icons::{Icon, icon};
use crate::ui::theme::{
    BG_HOVER, BG_OVERLAY, BORDER_STRONG, DIVIDER, TEXT_PRIMARY, TEXT_SECONDARY, c_rgb, c_rgba,
};

/// Elevated modal shell with backdrop click-to-dismiss, close button, and bounded max-height
/// so modals can never clip off the top or bottom of the window.
pub fn modal_shell<F>(
    id: &'static str,
    title: impl Into<SharedString>,
    width_px: f32,
    content: AnyElement,
    on_close: F,
) -> impl IntoElement
where
    F: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
{
    let title_str = title.into();
    let on_close = std::rc::Rc::new(on_close);
    let close_btn_cb = on_close.clone();

    div()
        .id(id)
        .absolute()
        .inset_0()
        .bg(c_rgba(0x030508CC))
        .flex()
        .items_center()
        .justify_center()
        .p_6()
        .on_click(move |ev, w, cx| on_close(ev, w, cx))
        .child(
            div()
                .id((id, 1usize))
                .w(px(width_px))
                .max_w_full()
                .max_h(px(590.))
                .rounded_2xl()
                .bg(c_rgb(BG_OVERLAY))
                .border_1()
                .border_color(c_rgb(BORDER_STRONG))
                .shadow_2xl()
                .flex()
                .flex_col()
                .overflow_hidden()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(|_, _, cx| cx.stop_propagation())
                .child(
                    div()
                        .flex_shrink_0()
                        .px_5()
                        .py_3p5()
                        .border_b_1()
                        .border_color(c_rgb(DIVIDER))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            div()
                                .text_sm()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(c_rgb(TEXT_PRIMARY))
                                .child(title_str),
                        )
                        .child(
                            div()
                                .id((id, 2usize))
                                .size(px(24.))
                                .rounded_md()
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(|s| s.bg(c_rgb(BG_HOVER)))
                                .on_click(move |ev, w, cx| close_btn_cb(ev, w, cx))
                                .child(icon(Icon::Close, 13.5, c_rgb(TEXT_SECONDARY))),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .p_5()
                        .flex()
                        .flex_col()
                        .overflow_hidden()
                        .child(content),
                ),
        )
}
