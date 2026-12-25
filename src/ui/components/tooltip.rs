use std::time::Duration;

use gpui::{
    AnyView, App, Context, IntoElement, Render, SharedString, Stateful, Window, div, prelude::*, px,
};

use crate::ui::theme::{BG_OVERLAY, BORDER_SUBTLE, TEXT_PRIMARY, c_rgb};

struct TooltipView {
    text: SharedString,
}

impl Render for TooltipView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .max_w(px(260.))
            .px_2p5()
            .py_1p5()
            .rounded_lg()
            .bg(c_rgb(BG_OVERLAY))
            .border_1()
            .border_color(c_rgb(BORDER_SUBTLE))
            .shadow_md()
            .text_xs()
            .text_color(c_rgb(TEXT_PRIMARY))
            .child(self.text.clone())
    }
}

pub fn simple_tooltip(
    text: impl Into<SharedString>,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text = text.into();
    move |_window: &mut Window, cx: &mut App| {
        let t = text.clone();
        cx.new(move |_| TooltipView { text: t }).into()
    }
}

pub fn with_tooltip(el: Stateful<gpui::Div>, text: impl Into<SharedString>) -> Stateful<gpui::Div> {
    el.tooltip_show_delay(Duration::from_millis(320))
        .tooltip(simple_tooltip(text))
}
