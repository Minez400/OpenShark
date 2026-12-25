use gpui::{AnyElement, App, ClickEvent, IntoElement, SharedString, Window, div, prelude::*, px};

use crate::ui::components::icons::{Icon, icon};
use crate::ui::theme::{
    ACCENT, ACCENT_HOVER, ACCENT_SOFT, BG_CONTROL, BG_HOVER, BG_PANEL, BORDER_SUBTLE, DANGER_HOVER,
    DANGER_SOFT, DANGER_TEXT, DIVIDER, TEXT_MUTED, TEXT_ON_ACCENT, TEXT_PRIMARY, TEXT_SECONDARY,
    c_rgb,
};

pub fn hairline_divider() -> gpui::Div {
    div().w_full().h(px(1.)).bg(c_rgb(DIVIDER))
}

pub fn status_dot(color_hex: u32) -> gpui::Div {
    div()
        .size(px(7.))
        .flex_shrink_0()
        .rounded_full()
        .bg(c_rgb(color_hex))
}

pub fn section_header(title: impl Into<SharedString>, right: Option<AnyElement>) -> gpui::Div {
    let mut row = div()
        .w_full()
        .min_w_0()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .child(
            div()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_xs()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(c_rgb(TEXT_SECONDARY))
                .child(title.into()),
        );
    if let Some(r) = right {
        row = row.child(div().flex_shrink_0().child(r));
    }
    row
}

pub fn subtle_tag(label: impl Into<SharedString>, fg_hex: u32) -> gpui::Div {
    div()
        .flex_shrink_0()
        .px_2()
        .py_0p5()
        .rounded_md()
        .bg(c_rgb(BG_CONTROL))
        .border_1()
        .border_color(c_rgb(DIVIDER))
        .text_xs()
        .font_weight(gpui::FontWeight::MEDIUM)
        .text_color(c_rgb(fg_hex))
        .whitespace_nowrap()
        .child(label.into())
}

pub fn nav_rail_btn<F>(
    id: impl Into<gpui::ElementId>,
    ic: Icon,
    label: impl Into<SharedString>,
    active: bool,
    on_click: F,
) -> impl IntoElement
where
    F: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
{
    let mut row = div()
        .id(id)
        .relative()
        .w_full()
        .px_3()
        .py_2()
        .rounded_lg()
        .border_1()
        .border_color(c_rgb(if active { BORDER_SUBTLE } else { BG_PANEL }))
        .flex()
        .items_center()
        .gap_2p5()
        .cursor_pointer()
        .bg(c_rgb(if active { BG_CONTROL } else { BG_PANEL }))
        .text_color(c_rgb(if active { TEXT_PRIMARY } else { TEXT_SECONDARY }))
        .hover(move |s| {
            s.bg(c_rgb(if active { BG_CONTROL } else { BG_HOVER }))
                .text_color(c_rgb(TEXT_PRIMARY))
        })
        .on_click(on_click);

    if active {
        row = row.child(
            div()
                .absolute()
                .left_0()
                .top(px(7.))
                .bottom(px(7.))
                .w(px(3.))
                .rounded_r_full()
                .bg(c_rgb(ACCENT)),
        );
    }

    row.child(icon(
        ic,
        15.0,
        c_rgb(if active { ACCENT_HOVER } else { TEXT_MUTED }),
    ))
    .child(
        div()
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .text_xs()
            .font_weight(if active {
                gpui::FontWeight::SEMIBOLD
            } else {
                gpui::FontWeight::MEDIUM
            })
            .child(label.into()),
    )
}

pub fn pill_btn<F>(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    active: bool,
    on_click: F,
) -> impl IntoElement
where
    F: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
{
    let bg = if active { ACCENT_SOFT } else { BG_CONTROL };
    let border = if active { ACCENT } else { DIVIDER };
    let fg = if active { ACCENT_HOVER } else { TEXT_SECONDARY };
    div()
        .id(id)
        .px_2p5()
        .py_1()
        .rounded_lg()
        .border_1()
        .border_color(c_rgb(border))
        .bg(c_rgb(bg))
        .text_xs()
        .font_weight(if active {
            gpui::FontWeight::SEMIBOLD
        } else {
            gpui::FontWeight::MEDIUM
        })
        .text_color(c_rgb(fg))
        .whitespace_nowrap()
        .cursor_pointer()
        .hover(move |s| {
            s.bg(c_rgb(if active { ACCENT_SOFT } else { BG_HOVER }))
                .border_color(c_rgb(if active { ACCENT_HOVER } else { BORDER_SUBTLE }))
                .text_color(c_rgb(if active { ACCENT_HOVER } else { TEXT_PRIMARY }))
        })
        .on_click(on_click)
        .child(label.into())
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BtnTone {
    Ghost,
    Neutral,
    Primary,
    Danger,
}

pub fn action_btn<F>(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    tone: BtnTone,
    on_click: F,
) -> impl IntoElement
where
    F: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
{
    action_btn_ex(id, label, None, tone, false, on_click)
}

pub fn action_btn_icon<F>(
    id: impl Into<gpui::ElementId>,
    ic: Icon,
    label: impl Into<SharedString>,
    tone: BtnTone,
    disabled: bool,
    on_click: F,
) -> impl IntoElement
where
    F: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
{
    action_btn_ex(id, label, Some(ic), tone, disabled, on_click)
}

pub fn action_btn_ex<F>(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    ic: Option<Icon>,
    tone: BtnTone,
    disabled: bool,
    on_click: F,
) -> impl IntoElement
where
    F: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
{
    let (bg, hover_bg, border, fg) = match tone {
        BtnTone::Primary => (ACCENT, ACCENT_HOVER, ACCENT, TEXT_ON_ACCENT),
        BtnTone::Danger => (DANGER_SOFT, DANGER_HOVER, 0x5C232B, DANGER_TEXT),
        BtnTone::Neutral => (BG_CONTROL, BG_HOVER, BORDER_SUBTLE, TEXT_PRIMARY),
        BtnTone::Ghost => (BG_PANEL, BG_CONTROL, DIVIDER, TEXT_SECONDARY),
    };

    let mut el = div()
        .id(id)
        .flex_shrink_0()
        .px_2p5()
        .py_1p5()
        .rounded_lg()
        .border_1()
        .border_color(c_rgb(if tone == BtnTone::Ghost {
            BG_PANEL
        } else {
            border
        }))
        .bg(c_rgb(bg))
        .flex()
        .items_center()
        .justify_center()
        .gap_1p5()
        .text_xs()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(c_rgb(fg))
        .whitespace_nowrap();

    if let Some(ic_kind) = ic {
        el = el.child(icon(ic_kind, 13.5, c_rgb(fg)));
    }
    el = el.child(label.into());

    if disabled {
        el.opacity(0.45)
    } else {
        el.cursor_pointer()
            .hover(move |s| {
                s.bg(c_rgb(hover_bg))
                    .border_color(c_rgb(if tone == BtnTone::Ghost {
                        DIVIDER
                    } else {
                        border
                    }))
                    .text_color(c_rgb(if matches!(tone, BtnTone::Ghost) {
                        TEXT_PRIMARY
                    } else {
                        fg
                    }))
            })
            .on_click(on_click)
    }
}

pub fn icon_btn<F>(
    id: impl Into<gpui::ElementId>,
    ic: Icon,
    tone: BtnTone,
    disabled: bool,
    on_click: F,
) -> impl IntoElement
where
    F: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
{
    let (bg, hover_bg, border, fg) = match tone {
        BtnTone::Primary => (ACCENT, ACCENT_HOVER, ACCENT, TEXT_ON_ACCENT),
        BtnTone::Danger => (DANGER_SOFT, DANGER_HOVER, 0x5C232B, DANGER_TEXT),
        BtnTone::Neutral => (BG_CONTROL, BG_HOVER, BORDER_SUBTLE, TEXT_SECONDARY),
        BtnTone::Ghost => (BG_PANEL, BG_CONTROL, BG_PANEL, TEXT_SECONDARY),
    };

    let el = div()
        .id(id)
        .flex_shrink_0()
        .size(px(26.))
        .rounded_lg()
        .border_1()
        .border_color(c_rgb(border))
        .bg(c_rgb(bg))
        .flex()
        .items_center()
        .justify_center()
        .child(icon(ic, 13.5, c_rgb(fg)));

    if disabled {
        el.opacity(0.4)
    } else {
        el.cursor_pointer()
            .hover(move |s| s.bg(c_rgb(hover_bg)).border_color(c_rgb(BORDER_SUBTLE)))
            .on_click(on_click)
    }
}
