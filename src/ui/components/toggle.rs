use gpui::{App, ClickEvent, IntoElement, SharedString, Window, div, prelude::*, px};

use crate::ui::theme::{
    ACCENT, BG_CONTROL, BG_HOVER, BORDER_SUBTLE, TEXT_MUTED, TEXT_PRIMARY, c_rgb,
};

pub fn toggle_row<F>(
    id: impl Into<gpui::ElementId>,
    title: impl Into<SharedString>,
    subtitle: Option<SharedString>,
    checked: bool,
    on_toggle: F,
) -> impl IntoElement
where
    F: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
{
    let mut left = div().min_w_0().flex().flex_col().gap_0p5().child(
        div()
            .text_xs()
            .font_weight(gpui::FontWeight::MEDIUM)
            .text_color(c_rgb(TEXT_PRIMARY))
            .child(title.into()),
    );
    if let Some(sub) = subtitle {
        left = left.child(div().text_xs().text_color(c_rgb(TEXT_MUTED)).child(sub));
    }

    let track_bg = if checked { ACCENT } else { BG_HOVER };
    let track_border = if checked { ACCENT } else { BORDER_SUBTLE };
    let knob_offset = if checked { px(18.) } else { px(2.5) };

    div()
        .id(id)
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .px_2p5()
        .py_2()
        .rounded_lg()
        .cursor_pointer()
        .hover(|s| s.bg(c_rgb(BG_CONTROL)))
        .on_click(on_toggle)
        .child(left)
        .child(
            div()
                .relative()
                .flex_shrink_0()
                .w(px(36.))
                .h(px(20.))
                .rounded_full()
                .bg(c_rgb(track_bg))
                .border_1()
                .border_color(c_rgb(track_border))
                .child(
                    div()
                        .absolute()
                        .top(px(2.5))
                        .left(knob_offset)
                        .size(px(13.))
                        .rounded_full()
                        .bg(c_rgb(0xFFFFFF))
                        .shadow_sm(),
                ),
        )
}
