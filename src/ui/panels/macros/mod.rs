pub mod recorder;
mod timeline;

use gpui::{
    Context, IntoElement, MouseButton, MouseDownEvent, NavigationDirection, Window, div,
    prelude::*, px,
};

use crate::model::i18n::tr;
use crate::model::x6_state::{
    MacroActionKind, MacroDef, MacroDelayMode, MacroInputSource, MacroPlaybackMode, MacroStep,
    X6_MAX_MACRO_STEPS, X6_MAX_MACROS, physical_button_label,
};
use crate::protocol::keycodes::ButtonAction;
use crate::ui::app::{ActiveModal, OpenSharkApp, TextPromptKind};
use crate::ui::components::button::{
    BtnTone, action_btn, action_btn_icon, hairline_divider, icon_btn, pill_btn, section_header,
    subtle_tag,
};
use crate::ui::components::icons::Icon;
use crate::ui::components::toast::ToastKind;
use crate::ui::panels::macros::recorder::calc_macro_delay;
use crate::ui::panels::macros::timeline::{
    format_macro_duration, render_macro_timeline, total_macro_duration_ms,
};
use crate::ui::theme::{
    ACCENT, ACCENT_HOVER, ACCENT_SOFT, BG_APP, BG_CONTROL, BG_HOVER, BG_PANEL, BG_STAGE,
    BORDER_SUBTLE, DANGER_SOFT, DANGER_TEXT, DIVIDER, SHARK_RED, TEXT_MUTED, TEXT_PRIMARY,
    TEXT_SECONDARY, c_rgb,
};

fn mouse_btn_meta(btn: MouseButton) -> (u8, &'static str) {
    match btn {
        MouseButton::Left => (0, "Mouse Left"),
        MouseButton::Right => (1, "Mouse Right"),
        MouseButton::Middle => (2, "Mouse Middle"),
        MouseButton::Navigate(NavigationDirection::Back) => (3, "Mouse Back"),
        MouseButton::Navigate(NavigationDirection::Forward) => (4, "Mouse Forward"),
    }
}

impl OpenSharkApp {
    pub(crate) fn render_macros_view(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let lang = self.lang();
        if self.store.macros.is_empty() {
            self.store.macros.push(MacroDef::default());
        }
        let macro_idx = self.selected_macro_idx.min(self.store.macros.len() - 1);
        let cur_macro = self.store.macros[macro_idx].clone();
        let lib_slot = (macro_idx + 1) as u8;
        let bound_buttons: Vec<String> = self
            .store
            .active_profile()
            .buttons
            .iter()
            .filter(|b| b.action == ButtonAction::Macro { slot: lib_slot })
            .map(|b| physical_button_label(usize::from(b.slot_index), lang).to_string())
            .collect();

        let vp_w = f32::from(window.viewport_size().width).max(960.0);
        let lib_w = if vp_w < 1060.0 { 224.0 } else { 248.0 };

        let target_btn_slot = self.macro_target_button_slot;
        let recording = self.macro_recorder.active;
        let delay_mode = self.macro_delay_mode;
        let default_delay = self.macro_default_delay_ms;
        let selected_step = self
            .macro_selected_step
            .filter(|&i| i < cur_macro.steps.len());
        let total_ms = total_macro_duration_ms(&cur_macro);

        let macro_list = self.store.macros.iter().enumerate().map(|(i, m)| {
            let active = i == macro_idx;
            div()
                .id(("mac-item", i))
                .px_2p5()
                .py_2()
                .rounded_lg()
                .bg(c_rgb(if active { ACCENT_SOFT } else { BG_CONTROL }))
                .border_1()
                .border_color(c_rgb(if active { ACCENT } else { DIVIDER }))
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .cursor_pointer()
                .hover(move |s| {
                    s.bg(c_rgb(if active { ACCENT_SOFT } else { BG_HOVER }))
                        .border_color(c_rgb(if active { ACCENT_HOVER } else { BORDER_SUBTLE }))
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.stop_macro_recording();
                    this.selected_macro_idx = i;
                    this.macro_selected_step = None;
                    cx.notify();
                }))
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
                        .text_color(c_rgb(if active { ACCENT_HOVER } else { TEXT_PRIMARY }))
                        .child(format!("#{}  {}", i + 1, m.name)),
                )
                .child(subtle_tag(format!("{}", m.steps.len()), TEXT_MUTED))
        });

        let mut playback_col = div()
            .flex()
            .flex_col()
            .gap_1p5()
            .child(section_header(tr(lang, "DISPARO", "PLAYBACK"), None))
            .children(
                [
                    (
                        MacroPlaybackMode::RepeatCount,
                        tr(lang, "Repetir N vezes", "Repeat Count"),
                    ),
                    (
                        MacroPlaybackMode::HoldToPlay,
                        tr(lang, "Enquanto segura", "Hold to Play"),
                    ),
                    (
                        MacroPlaybackMode::StopOnAnyKey,
                        tr(lang, "Parar em qualquer tecla", "Stop on Any Key"),
                    ),
                ]
                .into_iter()
                .enumerate()
                .map(|(i, (mode, lbl))| {
                    pill_btn(
                        ("mac-pb", i),
                        lbl,
                        cur_macro.playback_mode == mode,
                        cx.listener(move |this, _, _, cx| {
                            if let Some(m) = this.store.macros.get_mut(macro_idx) {
                                m.playback_mode = mode;
                                this.save_store_quiet();
                            }
                            cx.notify();
                        }),
                    )
                }),
            );

        if cur_macro.playback_mode == MacroPlaybackMode::RepeatCount {
            playback_col = playback_col.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pt_1()
                    .child(div().text_xs().text_color(c_rgb(TEXT_SECONDARY)).child(tr(
                        lang,
                        "Repetições",
                        "Cycles",
                    )))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(icon_btn(
                                "mac-rep-dec",
                                Icon::Minus,
                                BtnTone::Neutral,
                                cur_macro.repeat_count <= 1,
                                cx.listener(move |this, _, _, cx| {
                                    if let Some(m) = this.store.macros.get_mut(macro_idx) {
                                        m.repeat_count = m.repeat_count.saturating_sub(1).max(1);
                                        this.save_store_quiet();
                                    }
                                    cx.notify();
                                }),
                            ))
                            .child(subtle_tag(
                                format!("{}x", cur_macro.repeat_count),
                                TEXT_PRIMARY,
                            ))
                            .child(icon_btn(
                                "mac-rep-inc",
                                Icon::Plus,
                                BtnTone::Neutral,
                                false,
                                cx.listener(move |this, _, _, cx| {
                                    if let Some(m) = this.store.macros.get_mut(macro_idx) {
                                        m.repeat_count = m.repeat_count.saturating_add(1);
                                        this.save_store_quiet();
                                    }
                                    cx.notify();
                                }),
                            )),
                    ),
            );
        }

        let left_col = div()
            .w(px(lib_w))
            .flex_shrink_0()
            .h_full()
            .p_5()
            .bg(c_rgb(BG_PANEL))
            .border_r_1()
            .border_color(c_rgb(DIVIDER))
            .flex()
            .flex_col()
            .gap_3p5()
            .child(section_header(
                "MACROS",
                Some(
                    action_btn_icon(
                        "mac-new",
                        Icon::Plus,
                        tr(lang, "Nova", "New"),
                        BtnTone::Neutral,
                        self.store.macros.len() >= X6_MAX_MACROS,
                        cx.listener(|this, _, w, cx| {
                            let next = format!("Macro {}", this.store.macros.len() + 1);
                            this.open_text_prompt(TextPromptKind::NewMacro, next, w, cx);
                        }),
                    )
                    .into_any_element(),
                ),
            ))
            .child(
                div()
                    .id("mac-lib-scroll")
                    .flex_1()
                    .min_h(px(110.))
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .children(macro_list),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_1()
                            .child(action_btn_icon(
                                "mac-ren",
                                Icon::Edit,
                                tr(lang, "Renomear", "Rename"),
                                BtnTone::Neutral,
                                false,
                                cx.listener(move |this, _, w, cx| {
                                    let cur = this
                                        .store
                                        .macros
                                        .get(macro_idx)
                                        .map(|m| m.name.clone())
                                        .unwrap_or_default();
                                    this.open_text_prompt(
                                        TextPromptKind::RenameMacro(macro_idx),
                                        cur,
                                        w,
                                        cx,
                                    );
                                }),
                            ))
                            .child(action_btn_icon(
                                "mac-dup",
                                Icon::Duplicate,
                                tr(lang, "Duplicar", "Clone"),
                                BtnTone::Neutral,
                                self.store.macros.len() >= X6_MAX_MACROS,
                                cx.listener(move |this, _, _, cx| {
                                    if this.store.macros.len() >= X6_MAX_MACROS {
                                        this.push_toast(
                                            tr(
                                                this.lang(),
                                                "Limite de 32 macros atingido.",
                                                "Maximum of 32 macros reached.",
                                            ),
                                            ToastKind::Warning,
                                        );
                                    } else if let Some(orig) =
                                        this.store.macros.get(macro_idx).cloned()
                                    {
                                        let next_num = this.store.macros.len() + 1;
                                        let suffix = tr(this.lang(), " (Cópia)", " (Copy)");
                                        let mut cloned = orig;
                                        cloned.id = format!("macro-{next_num}");
                                        cloned.name = format!("{}{suffix}", cloned.name);
                                        this.store.macros.push(cloned);
                                        this.selected_macro_idx = this.store.macros.len() - 1;
                                        this.macro_selected_step = None;
                                        this.save_store_quiet();
                                    }
                                    cx.notify();
                                }),
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_1()
                            .child(action_btn_icon(
                                "mac-imp",
                                Icon::Download,
                                tr(lang, "Importar", "Import"),
                                BtnTone::Neutral,
                                false,
                                cx.listener(|this, _, _, cx| {
                                    this.prompt_import_macro(cx);
                                }),
                            ))
                            .child(action_btn_icon(
                                "mac-exp",
                                Icon::Upload,
                                tr(lang, "Exportar", "Export"),
                                BtnTone::Neutral,
                                false,
                                cx.listener(move |this, _, _, cx| {
                                    this.prompt_export_macro(macro_idx, cx);
                                }),
                            ))
                            .child(icon_btn(
                                "mac-del",
                                Icon::Trash,
                                BtnTone::Danger,
                                self.store.macros.len() <= 1,
                                cx.listener(move |this, _, w, cx| {
                                    if this.store.macros.len() > 1 {
                                        this.stop_macro_recording();
                                        this.modal = ActiveModal::ConfirmDeleteMacro(macro_idx);
                                        w.focus(&this.app_focus, cx);
                                        cx.notify();
                                    }
                                }),
                            )),
                    ),
            )
            .child(hairline_divider())
            .child(playback_col);

        let mouse_inserts = [
            (0u8, "LMB"),
            (1, "RMB"),
            (2, "MMB"),
            (3, "Back"),
            (4, "Fwd"),
        ];

        let mut delay_row = div()
            .flex()
            .items_center()
            .gap_1()
            .child(pill_btn(
                "mac-dm-real",
                tr(lang, "Delay Real", "Real Delay"),
                delay_mode == MacroDelayMode::RecordActual,
                cx.listener(|this, _, _, cx| {
                    this.macro_delay_mode = MacroDelayMode::RecordActual;
                    cx.notify();
                }),
            ))
            .child(pill_btn(
                "mac-dm-fix",
                format!("{} {}ms", tr(lang, "Fixo", "Fixed"), default_delay),
                delay_mode == MacroDelayMode::DefaultFixed,
                cx.listener(|this, _, _, cx| {
                    this.macro_delay_mode = MacroDelayMode::DefaultFixed;
                    cx.notify();
                }),
            ));

        if delay_mode == MacroDelayMode::DefaultFixed {
            delay_row = delay_row
                .child(action_btn(
                    "mac-fix-dec",
                    "−10",
                    BtnTone::Neutral,
                    cx.listener(|this, _, _, cx| {
                        this.macro_default_delay_ms =
                            this.macro_default_delay_ms.saturating_sub(10).max(10);
                        cx.notify();
                    }),
                ))
                .child(action_btn(
                    "mac-fix-inc",
                    "+10",
                    BtnTone::Neutral,
                    cx.listener(|this, _, _, cx| {
                        this.macro_default_delay_ms = (this.macro_default_delay_ms + 10).min(1000);
                        cx.notify();
                    }),
                ));
        }

        delay_row = delay_row.child(pill_btn(
            "mac-dm-min",
            "10ms",
            delay_mode == MacroDelayMode::MinDelay,
            cx.listener(|this, _, _, cx| {
                this.macro_delay_mode = MacroDelayMode::MinDelay;
                cx.notify();
            }),
        ));

        let timeline_body =
            render_macro_timeline(self, macro_idx, &cur_macro, selected_step, lang, cx);

        let mut step_actions = div().flex().items_center().gap_1();
        if let Some(idx) = selected_step {
            step_actions = step_actions
                .child(action_btn(
                    "mac-st-dec",
                    "−10ms",
                    BtnTone::Neutral,
                    cx.listener(move |this, _, _, cx| {
                        if let Some(m) = this.store.macros.get_mut(macro_idx)
                            && let Some(st) = m.steps.get_mut(idx)
                        {
                            st.delay_ms = st.delay_ms.saturating_sub(10).max(10);
                            this.save_store_quiet();
                        }
                        cx.notify();
                    }),
                ))
                .child(action_btn(
                    "mac-st-inc",
                    "+10ms",
                    BtnTone::Neutral,
                    cx.listener(move |this, _, _, cx| {
                        if let Some(m) = this.store.macros.get_mut(macro_idx)
                            && let Some(st) = m.steps.get_mut(idx)
                        {
                            st.delay_ms = (st.delay_ms + 10).min(52_270);
                            this.save_store_quiet();
                        }
                        cx.notify();
                    }),
                ))
                .child(icon_btn(
                    "mac-st-up",
                    Icon::ArrowUp,
                    BtnTone::Neutral,
                    idx == 0,
                    cx.listener(move |this, _, _, cx| {
                        if idx > 0
                            && let Some(m) = this.store.macros.get_mut(macro_idx)
                            && idx < m.steps.len()
                        {
                            m.steps.swap(idx, idx - 1);
                            this.macro_selected_step = Some(idx - 1);
                            this.save_store_quiet();
                        }
                        cx.notify();
                    }),
                ))
                .child(icon_btn(
                    "mac-st-dn",
                    Icon::ArrowDown,
                    BtnTone::Neutral,
                    idx + 1 >= cur_macro.steps.len(),
                    cx.listener(move |this, _, _, cx| {
                        if let Some(m) = this.store.macros.get_mut(macro_idx)
                            && idx + 1 < m.steps.len()
                        {
                            m.steps.swap(idx, idx + 1);
                            this.macro_selected_step = Some(idx + 1);
                            this.save_store_quiet();
                        }
                        cx.notify();
                    }),
                ))
                .child(action_btn_icon(
                    "mac-st-del",
                    Icon::Trash,
                    tr(lang, "Remover", "Delete"),
                    BtnTone::Danger,
                    false,
                    cx.listener(move |this, _, _, cx| {
                        if let Some(m) = this.store.macros.get_mut(macro_idx)
                            && idx < m.steps.len()
                        {
                            m.steps.remove(idx);
                            this.macro_selected_step = if m.steps.is_empty() {
                                None
                            } else {
                                Some(idx.min(m.steps.len() - 1))
                            };
                            this.save_store_quiet();
                        }
                        cx.notify();
                    }),
                ));
        }
        if !cur_macro.steps.is_empty() {
            step_actions = step_actions.child(action_btn_icon(
                "mac-st-clr",
                Icon::RotateCcw,
                tr(lang, "Limpar", "Clear"),
                BtnTone::Ghost,
                false,
                cx.listener(move |this, _, _, cx| {
                    if let Some(m) = this.store.macros.get_mut(macro_idx) {
                        m.steps.clear();
                        this.macro_selected_step = None;
                        this.save_store_quiet();
                    }
                    cx.notify();
                }),
            ));
        }

        let right_studio = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .p_5()
            .bg(c_rgb(BG_STAGE))
            .flex()
            .flex_col()
            .gap_3p5()
            // Recording Pad
            .child(
                div()
                    .id("mac-rec-pad")
                    .p_4()
                    .rounded_xl()
                    .bg(c_rgb(if recording { DANGER_SOFT } else { BG_PANEL }))
                    .border_1()
                    .border_color(c_rgb(if recording { SHARK_RED } else { DIVIDER }))
                    .on_any_mouse_down(cx.listener(move |this, ev: &MouseDownEvent, w, cx| {
                        w.focus(&this.app_focus, cx);
                        if !this.macro_recorder.active {
                            return;
                        }
                        if this
                            .store
                            .macros
                            .get(macro_idx)
                            .is_some_and(|m| m.steps.len() + 2 > X6_MAX_MACRO_STEPS)
                        {
                            this.stop_macro_recording();
                            this.push_toast(
                                tr(
                                    this.lang(),
                                    "Limite de 50 ações atingido na macro.",
                                    "Macro hardware limit of 50 actions reached.",
                                ),
                                ToastKind::Warning,
                            );
                            cx.notify();
                            return;
                        }
                        let (code, label) = mouse_btn_meta(ev.button);
                        let delay = calc_macro_delay(
                            this.macro_delay_mode,
                            this.macro_default_delay_ms,
                            &mut this.macro_recorder.last_event_at,
                        );
                        let release_delay = match this.macro_delay_mode {
                            MacroDelayMode::RecordActual | MacroDelayMode::MinDelay => 10,
                            MacroDelayMode::DefaultFixed => this.macro_default_delay_ms,
                        };
                        if let Some(m) = this.store.macros.get_mut(macro_idx) {
                            m.steps.push(MacroStep {
                                source: MacroInputSource::MouseButton,
                                kind: MacroActionKind::KeyDown,
                                code,
                                label: label.to_string(),
                                delay_ms: delay,
                            });
                            m.steps.push(MacroStep {
                                source: MacroInputSource::MouseButton,
                                kind: MacroActionKind::KeyUp,
                                code,
                                label: label.to_string(),
                                delay_ms: release_delay,
                            });
                            this.save_store_quiet();
                        }
                        cx.notify();
                    }))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .child(
                        div()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(c_rgb(if recording {
                                        DANGER_TEXT
                                    } else {
                                        TEXT_PRIMARY
                                    }))
                                    .child(if recording {
                                        tr(
                                            lang,
                                            "Gravando… pressione teclas (chords suportados) ou clique aqui",
                                            "Recording… press keys (chords supported) or click inside",
                                        )
                                        .to_string()
                                    } else {
                                        cur_macro.name.clone()
                                    }),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(subtle_tag(
                                        format!(
                                            "{} / {} {}",
                                            cur_macro.steps.len(),
                                            X6_MAX_MACRO_STEPS,
                                            tr(lang, "ações", "steps")
                                        ),
                                        TEXT_SECONDARY,
                                    ))
                                    .child(subtle_tag(
                                        format!(
                                            "{}: {}",
                                            tr(lang, "Duração", "Total"),
                                            format_macro_duration(total_ms)
                                        ),
                                        ACCENT_HOVER,
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .child(action_btn_icon(
                                "mac-rec-btn",
                                if recording { Icon::Stop } else { Icon::Play },
                                if recording {
                                    tr(lang, "Parar", "Stop")
                                } else {
                                    tr(lang, "Gravar", "Record")
                                },
                                if recording {
                                    BtnTone::Danger
                                } else {
                                    BtnTone::Primary
                                },
                                false,
                                cx.listener(|this, _, w, cx| {
                                    if this.macro_recorder.active {
                                        this.stop_macro_recording();
                                    } else {
                                        this.macro_recorder.start();
                                    }
                                    w.focus(&this.app_focus, cx);
                                    cx.notify();
                                }),
                            )),
                    ),
            )
            // Delay & quick mouse-click insert bar
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(delay_row)
                    .child(div().flex().flex_wrap().gap_1().children(
                        mouse_inserts.into_iter().enumerate().map(|(i, (code, lbl))| {
                            action_btn(
                                ("mac-ins", i),
                                format!("+{lbl}"),
                                BtnTone::Neutral,
                                cx.listener(move |this, _, _, cx| {
                                    if this
                                        .store
                                        .macros
                                        .get(macro_idx)
                                        .is_some_and(|m| m.steps.len() + 2 > X6_MAX_MACRO_STEPS)
                                    {
                                        this.push_toast(
                                            tr(
                                                this.lang(),
                                                "Limite de 50 ações atingido na macro.",
                                                "Macro hardware limit of 50 actions reached.",
                                            ),
                                            ToastKind::Warning,
                                        );
                                        cx.notify();
                                        return;
                                    }
                                    if let Some(m) = this.store.macros.get_mut(macro_idx) {
                                        m.steps.push(MacroStep {
                                            source: MacroInputSource::MouseButton,
                                            kind: MacroActionKind::KeyDown,
                                            code,
                                            label: lbl.to_string(),
                                            delay_ms: default_delay,
                                        });
                                        m.steps.push(MacroStep {
                                            source: MacroInputSource::MouseButton,
                                            kind: MacroActionKind::KeyUp,
                                            code,
                                            label: lbl.to_string(),
                                            delay_ms: 10,
                                        });
                                        this.save_store_quiet();
                                    }
                                    cx.notify();
                                }),
                            )
                        }),
                    )),
            )
            // Timeline steps list
            .child(
                div()
                    .id("mac-steps-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p_2p5()
                    .rounded_xl()
                    .bg(c_rgb(BG_APP))
                    .border_1()
                    .border_color(c_rgb(DIVIDER))
                    .flex()
                    .flex_col()
                    .child(timeline_body),
            )
            // Contextual step actions + Target button bind & upload
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(step_actions)
                    .child({
                        let bind_info = if !bound_buttons.is_empty() {
                            div()
                                .flex()
                                .items_center()
                                .gap_1p5()
                                .child(subtle_tag(
                                    format!(
                                        "{}: {}",
                                        tr(lang, "Vinculada", "Bound"),
                                        bound_buttons.join(", ")
                                    ),
                                    ACCENT_HOVER,
                                ))
                        } else {
                            let target_choices: [(usize, &str); 5] = [
                                (6, tr(lang, "Avançar", "Fwd")),
                                (7, tr(lang, "Voltar", "Back")),
                                (2, tr(lang, "Meio", "Mid")),
                                (4, "DPI+"),
                                (5, "DPI-"),
                            ];
                            div()
                                .flex()
                                .items_center()
                                .gap_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(c_rgb(TEXT_MUTED))
                                        .child(tr(lang, "Botão:", "Button:")),
                                )
                                .children(target_choices.into_iter().map(|(slot_idx, lbl)| {
                                    pill_btn(
                                        ("mac-tgt", slot_idx),
                                        lbl,
                                        target_btn_slot == slot_idx,
                                        cx.listener(move |this, _, _, cx| {
                                            this.macro_target_button_slot = slot_idx;
                                            cx.notify();
                                        }),
                                    )
                                }))
                        };

                        let upload_label = if self.hid_busy {
                            tr(lang, "Gravando…", "Uploading…")
                        } else if !bound_buttons.is_empty() {
                            tr(lang, "Atualizar no Mouse", "Sync to Mouse")
                        } else {
                            tr(lang, "Gravar no Mouse", "Bind & Upload")
                        };

                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .child(bind_info)
                            .child(action_btn_icon(
                                "mac-upload",
                                Icon::Upload,
                                upload_label,
                                BtnTone::Primary,
                                self.hid_busy,
                                cx.listener(move |this, _, _, cx| {
                                    this.stop_macro_recording();
                                    this.upload_macro_to_mouse(macro_idx);
                                    cx.notify();
                                }),
                            ))
                    }),
            );

        div().size_full().flex().child(left_col).child(right_studio)
    }
}
