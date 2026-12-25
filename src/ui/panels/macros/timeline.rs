use gpui::{AnyElement, Context, MouseButton, div, prelude::*, px};

use crate::model::i18n::{Language, tr};
use crate::model::x6_state::{MacroActionKind, MacroDef, MacroInputSource};
use crate::ui::app::{InlineEdit, OpenSharkApp};
use crate::ui::components::button::subtle_tag;
use crate::ui::components::icons::{Icon, icon};
use crate::ui::components::text_input::{InputFilter, TextInputState, render_text_input};
use crate::ui::theme::{
    ACCENT, ACCENT_HOVER, ACCENT_SOFT, BG_CONTROL, BG_HOVER, BG_PANEL, BORDER_SUBTLE, DIVIDER,
    TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY, c_rgb,
};

/// Formats total macro execution duration cleanly (`320 ms` or `1.42 s`).
pub fn format_macro_duration(total_ms: u64) -> String {
    if total_ms >= 1000 {
        format!("{:.2} s", total_ms as f64 / 1000.0)
    } else {
        format!("{total_ms} ms")
    }
}

pub fn total_macro_duration_ms(macro_def: &MacroDef) -> u64 {
    macro_def.steps.iter().map(|s| u64::from(s.delay_ms)).sum()
}

pub fn render_macro_timeline(
    app: &OpenSharkApp,
    macro_idx: usize,
    cur_macro: &MacroDef,
    selected_step: Option<usize>,
    lang: Language,
    cx: &mut Context<OpenSharkApp>,
) -> AnyElement {
    if cur_macro.steps.is_empty() {
        return div()
            .flex_1()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2p5()
            .p_6()
            .child(
                div()
                    .size(px(40.))
                    .rounded_xl()
                    .bg(c_rgb(BG_PANEL))
                    .border_1()
                    .border_color(c_rgb(DIVIDER))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon(Icon::Command, 18.0, c_rgb(TEXT_MUTED))),
            )
            .child(
                div()
                    .text_xs()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(c_rgb(TEXT_SECONDARY))
                    .child(tr(
                        lang,
                        "Nenhuma ação gravada ainda",
                        "No actions recorded yet",
                    )),
            )
            .child(div().text_xs().text_color(c_rgb(TEXT_MUTED)).child(tr(
                lang,
                "Clique em Gravar acima e pressione teclas ou botões do mouse (ESC para parar)",
                "Click Record above and press keys or mouse buttons (ESC to stop)",
            )))
            .into_any_element();
    }

    let max_delay = cur_macro
        .steps
        .iter()
        .map(|s| s.delay_ms)
        .max()
        .unwrap_or(100)
        .max(100);

    let steps_list = cur_macro.steps.iter().enumerate().map(|(i, st)| {
        let active = selected_step == Some(i);
        let dir_icon = match st.kind {
            MacroActionKind::KeyDown => Icon::ArrowDown,
            MacroActionKind::KeyUp => Icon::ArrowUp,
        };
        let dir_color = match st.kind {
            MacroActionKind::KeyDown => ACCENT_HOVER,
            MacroActionKind::KeyUp => TEXT_MUTED,
        };
        let src_tag = match st.source {
            MacroInputSource::Keyboard => "KEY",
            MacroInputSource::MouseButton => "BTN",
        };
        let src_color = match st.source {
            MacroInputSource::Keyboard => ACCENT_HOVER,
            MacroInputSource::MouseButton => TEXT_SECONDARY,
        };

        let bar_ratio = (f32::from(st.delay_ms.min(max_delay) as u16)
            / f32::from(max_delay.min(u16::MAX as u32) as u16))
        .clamp(0.05, 1.0);
        let bar_w = (bar_ratio * 64.0).clamp(4.0, 64.0);

        let editing_this_delay = match &app.inline_edit {
            InlineEdit::MacroStepDelay {
                macro_idx: em,
                step_idx: es,
                input,
            } if *em == macro_idx && *es == i => Some(input.clone()),
            _ => None,
        };

        let cur_delay = st.delay_ms;
        let delay_cell = if let Some(input_state) = editing_this_delay {
            div()
                .id(("mac-step-delay-edit", i))
                .w(px(74.))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(|_, _, cx| cx.stop_propagation())
                .child(render_text_input(&input_state, "ms", true))
                .into_any_element()
        } else {
            div()
                .id(("mac-step-delay", i))
                .px_2()
                .py_0p5()
                .rounded_md()
                .bg(c_rgb(BG_CONTROL))
                .border_1()
                .border_color(c_rgb(DIVIDER))
                .text_xs()
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(c_rgb(TEXT_SECONDARY))
                .whitespace_nowrap()
                .cursor_pointer()
                .hover(|s| {
                    s.border_color(c_rgb(ACCENT))
                        .text_color(c_rgb(TEXT_PRIMARY))
                })
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, _, w, cx| {
                    cx.stop_propagation();
                    this.macro_selected_step = Some(i);
                    this.inline_edit = InlineEdit::MacroStepDelay {
                        macro_idx,
                        step_idx: i,
                        input: TextInputState::new_selected(
                            cur_delay.to_string(),
                            5,
                            InputFilter::DigitsOnly,
                        ),
                    };
                    w.focus(&this.app_focus, cx);
                    cx.notify();
                }))
                .child(format!("{cur_delay} ms"))
                .into_any_element()
        };

        div()
            .id(("mac-step", i))
            .px_3()
            .py_1p5()
            .rounded_lg()
            .bg(c_rgb(if active { ACCENT_SOFT } else { BG_PANEL }))
            .border_1()
            .border_color(c_rgb(if active { ACCENT } else { DIVIDER }))
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .cursor_pointer()
            .hover(move |s| {
                s.bg(c_rgb(if active { ACCENT_SOFT } else { BG_HOVER }))
                    .border_color(c_rgb(if active { ACCENT_HOVER } else { BORDER_SUBTLE }))
            })
            .on_click(cx.listener(move |this, _, _, cx| {
                this.macro_selected_step = if active { None } else { Some(i) };
                cx.notify();
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2p5()
                    .min_w_0()
                    .child(
                        div()
                            .w(px(20.))
                            .text_xs()
                            .text_color(c_rgb(TEXT_MUTED))
                            .child(format!("{:02}", i + 1)),
                    )
                    .child(subtle_tag(src_tag, src_color))
                    .child(icon(dir_icon, 12.5, c_rgb(dir_color)))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(c_rgb(TEXT_PRIMARY))
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .child(st.label.clone()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2p5()
                    .flex_shrink_0()
                    .child(
                        div()
                            .w(px(64.))
                            .h(px(4.))
                            .rounded_full()
                            .bg(c_rgb(BG_CONTROL))
                            .overflow_hidden()
                            .child(
                                div()
                                    .w(px(bar_w))
                                    .h_full()
                                    .rounded_full()
                                    .bg(c_rgb(if active { ACCENT_HOVER } else { ACCENT })),
                            ),
                    )
                    .child(delay_cell),
            )
    });

    div()
        .flex()
        .flex_col()
        .gap_1()
        .children(steps_list)
        .into_any_element()
}
