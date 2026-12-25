use gpui::{AnyElement, Context, IntoElement, Window, div, prelude::*, px};

use crate::model::i18n::tr;
use crate::model::x6_state::physical_button_label;
use crate::protocol::keycodes::{
    ButtonAction, HID_KEY_TABLE, MOD_ALT, MOD_CTRL, MOD_SHIFT, MOD_WIN, format_shortcut,
    preset_shortcuts,
};
use crate::ui::app::{ButtonPickerTab, InlineEdit, NavSection, OpenSharkApp};
use crate::ui::components::button::{
    BtnTone, action_btn, action_btn_icon, hairline_divider, pill_btn, section_header, subtle_tag,
};
use crate::ui::components::icons::{Icon, icon};
use crate::ui::components::scrollbar::scroll_indicator;
use crate::ui::components::text_input::{InputFilter, TextInputState, render_text_input};
use crate::ui::components::toast::ToastKind;
use crate::ui::stage::{MouseStageMode, MouseStageProps, render_mouse_stage};
use crate::ui::theme::{
    ACCENT, ACCENT_HOVER, ACCENT_SOFT, BG_APP, BG_CONTROL, BG_HOVER, BG_PANEL, BORDER_SUBTLE,
    DIVIDER, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY, c_rgb,
};

const QUICK_SLOTS: [(usize, &str); 7] = [
    (0, "1"),
    (1, "2"),
    (2, "3"),
    (6, "4"),
    (7, "5"),
    (4, "6"),
    (5, "7"),
];

impl OpenSharkApp {
    pub(crate) fn render_buttons_view(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let lang = self.lang();
        let vp_w = f32::from(window.viewport_size().width);
        let compact = vp_w < 1040.0;
        let rail_w = if compact { 148.0 } else { 164.0 };
        let inspector_w = if compact { 318.0 } else { 346.0 };
        let stage_w = (vp_w - rail_w - inspector_w).max(320.0);

        let profile = self.store.active_profile().clone();
        let sel_slot = self.selected_button_slot;
        let hovered_slot = self.hovered_button_slot;
        let cur_action = profile.button_action(sel_slot);
        let tab = self.button_picker_tab;
        let view = cx.entity().clone();

        let allowed_slots = &self.active_spec.capabilities.physical_button_slots;
        let visible_slots: Vec<(usize, &'static str)> = QUICK_SLOTS
            .into_iter()
            .filter(|(slot, _)| allowed_slots.is_empty() || allowed_slots.contains(slot))
            .collect();

        let slot_strip =
            div()
                .flex()
                .gap_1()
                .children(visible_slots.into_iter().map(|(slot, tag)| {
                    let active = sel_slot == slot;
                    let is_hov = hovered_slot == Some(slot);
                    div()
                        .id(("asgn-q", slot))
                        .flex_1()
                        .py_1()
                        .rounded_lg()
                        .bg(c_rgb(if active {
                            ACCENT_SOFT
                        } else if is_hov {
                            BG_HOVER
                        } else {
                            BG_CONTROL
                        }))
                        .border_1()
                        .border_color(c_rgb(if active {
                            ACCENT
                        } else if is_hov {
                            ACCENT_HOVER
                        } else {
                            DIVIDER
                        }))
                        .flex()
                        .justify_center()
                        .text_xs()
                        .font_weight(if active {
                            gpui::FontWeight::BOLD
                        } else {
                            gpui::FontWeight::MEDIUM
                        })
                        .text_color(c_rgb(if active { ACCENT_HOVER } else { TEXT_SECONDARY }))
                        .cursor_pointer()
                        .hover(move |s| {
                            s.bg(c_rgb(if active { ACCENT_SOFT } else { BG_HOVER }))
                                .text_color(c_rgb(if active { ACCENT_HOVER } else { TEXT_PRIMARY }))
                        })
                        .on_hover(cx.listener(move |this, entered: &bool, _, cx| {
                            this.hovered_button_slot = (*entered).then_some(slot);
                            cx.notify();
                        }))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.select_button_slot(slot);
                            cx.notify();
                        }))
                        .child(tag)
                }));

        let tabs = [
            (ButtonPickerTab::Mouse, tr(lang, "Mouse", "Mouse")),
            (ButtonPickerTab::DpiDevice, "DPI"),
            (ButtonPickerTab::Shortcut, tr(lang, "Tecla", "Key")),
            (ButtonPickerTab::Macros, "Macros"),
            (ButtonPickerTab::MediaOs, tr(lang, "Sistema", "System")),
        ];

        let tab_bar = div()
            .flex()
            .flex_wrap()
            .gap_1()
            .children(tabs.into_iter().enumerate().map(|(i, (t, lbl))| {
                pill_btn(
                    ("asgn-tab", i),
                    lbl,
                    tab == t,
                    cx.listener(move |this, _, _, cx| {
                        this.button_picker_tab = t;
                        this.capture_shortcut = false;
                        this.inline_edit = InlineEdit::None;
                        cx.notify();
                    }),
                )
            }));

        let make_tile = |id: (&'static str, usize), label: String, act: ButtonAction| {
            let active = cur_action == act;
            let v = view.clone();
            pill_btn(id, label, active, move |_, _, cx| {
                v.update(cx, |this, cx| {
                    this.assign_button_action(sel_slot, act.clone());
                    cx.notify();
                });
            })
        };

        let picker_body: AnyElement = match tab {
            ButtonPickerTab::Mouse => {
                let items = [
                    ButtonAction::LeftClick,
                    ButtonAction::RightClick,
                    ButtonAction::MiddleClick,
                    ButtonAction::Forward,
                    ButtonAction::Backward,
                    ButtonAction::DoubleClick,
                    ButtonAction::FireButton,
                    ButtonAction::ScrollUp,
                    ButtonAction::ScrollDown,
                    ButtonAction::TiltLeft,
                    ButtonAction::TiltRight,
                    ButtonAction::Disabled,
                ];
                div()
                    .flex()
                    .flex_wrap()
                    .gap_1p5()
                    .children(items.into_iter().enumerate().map(|(i, act)| {
                        let lbl = act.label(lang);
                        make_tile(("asgn-m", i), lbl, act)
                    }))
                    .into_any_element()
            }
            ButtonPickerTab::DpiDevice => {
                let items = [
                    ButtonAction::DpiCycle,
                    ButtonAction::DpiUp,
                    ButtonAction::DpiDown,
                    ButtonAction::ProfileCycle,
                    ButtonAction::ProfileUp,
                    ButtonAction::ProfileDown,
                    ButtonAction::PollingRateCycle,
                    ButtonAction::LedLoop,
                    ButtonAction::ModeKey,
                ];
                let easy_stage = self.easy_aim_stage;
                let ea_pills = (1u8..=6).map(|st| {
                    let v = view.clone();
                    pill_btn(
                        ("asgn-ea", usize::from(st)),
                        format!("D{st}"),
                        easy_stage == st,
                        move |_, _, cx| {
                            v.update(cx, |this, cx| {
                                this.easy_aim_stage = st;
                                cx.notify();
                            });
                        },
                    )
                });
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(div().flex().flex_wrap().gap_1p5().children(
                        items.into_iter().enumerate().map(|(i, act)| {
                            let lbl = act.label(lang);
                            make_tile(("asgn-dev", i), lbl, act)
                        }),
                    ))
                    .child(
                        div()
                            .p_3()
                            .rounded_xl()
                            .bg(c_rgb(BG_APP))
                            .border_1()
                            .border_color(c_rgb(DIVIDER))
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .child(div().text_xs().text_color(c_rgb(TEXT_SECONDARY)).child(
                                        tr(lang, "Mira Rápida (DPI Shift)", "Easy Aim (DPI Shift)"),
                                    ))
                                    .child(action_btn(
                                        "asgn-ea-apply",
                                        tr(lang, "Atribuir", "Assign"),
                                        BtnTone::Primary,
                                        cx.listener(move |this, _, _, cx| {
                                            this.assign_button_action(
                                                sel_slot,
                                                ButtonAction::EasyAim { stage: easy_stage },
                                            );
                                            cx.notify();
                                        }),
                                    )),
                            )
                            .child(div().flex().gap_1().children(ea_pills)),
                    )
                    .into_any_element()
            }
            ButtonPickerTab::Shortcut => {
                let mods = self.shortcut_mods;
                let key = self.shortcut_key;
                let capturing = self.capture_shortcut;
                let preview = format_shortcut(mods, key);
                let mod_defs = [
                    (MOD_CTRL, "Ctrl"),
                    (MOD_SHIFT, "Shift"),
                    (MOD_ALT, "Alt"),
                    (MOD_WIN, "Super"),
                ];
                let query_lower = self.shortcut_search_query.trim().to_ascii_lowercase();
                let search_focused = matches!(self.inline_edit, InlineEdit::ShortcutSearch { .. });
                let search_box = if let InlineEdit::ShortcutSearch { ref input } = self.inline_edit
                {
                    render_text_input(
                        input,
                        tr(
                            lang,
                            "Buscar tecla (ex: F12, Space)…",
                            "Filter key (e.g. F12, Space)…",
                        ),
                        true,
                    )
                    .into_any_element()
                } else {
                    let cur_q = self.shortcut_search_query.clone();
                    div()
                        .id("asgn-key-search-btn")
                        .w_full()
                        .px_2p5()
                        .py_1p5()
                        .rounded_lg()
                        .bg(c_rgb(BG_APP))
                        .border_1()
                        .border_color(c_rgb(if search_focused { ACCENT } else { DIVIDER }))
                        .flex()
                        .items_center()
                        .gap_2()
                        .cursor_pointer()
                        .hover(|s| s.border_color(c_rgb(BORDER_SUBTLE)))
                        .on_click(cx.listener(move |this, _, w, cx| {
                            this.capture_shortcut = false;
                            this.inline_edit = InlineEdit::ShortcutSearch {
                                input: TextInputState::new(cur_q.clone(), 24, InputFilter::Text),
                            };
                            w.focus(&this.app_focus, cx);
                            cx.notify();
                        }))
                        .child(icon(Icon::Search, 13.0, c_rgb(TEXT_MUTED)))
                        .child(
                            div()
                                .text_xs()
                                .text_color(c_rgb(if self.shortcut_search_query.is_empty() {
                                    TEXT_MUTED
                                } else {
                                    TEXT_PRIMARY
                                }))
                                .child(if self.shortcut_search_query.is_empty() {
                                    tr(
                                        lang,
                                        "Filtrar tecla (ex: F12, Enter)…",
                                        "Filter key (e.g. F12, Enter)…",
                                    )
                                    .to_string()
                                } else {
                                    self.shortcut_search_query.clone()
                                }),
                        )
                        .into_any_element()
                };

                let filtered_keys: Vec<(usize, u8, &'static str)> = HID_KEY_TABLE
                    .iter()
                    .enumerate()
                    .filter(|&(_, &(_, lbl))| {
                        query_lower.is_empty() || lbl.to_ascii_lowercase().contains(&query_lower)
                    })
                    .map(|(i, &(u, lbl))| (i, u, lbl))
                    .collect();

                div()
                    .flex()
                    .flex_col()
                    .gap_2p5()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(subtle_tag(preview, TEXT_PRIMARY))
                            .child(
                                div()
                                    .flex()
                                    .gap_1p5()
                                    .child(action_btn(
                                        "asgn-cap-btn",
                                        if capturing {
                                            tr(lang, "Digite…", "Press key…")
                                        } else {
                                            tr(lang, "Capturar", "Capture")
                                        },
                                        if capturing {
                                            BtnTone::Danger
                                        } else {
                                            BtnTone::Neutral
                                        },
                                        cx.listener(|this, _, w, cx| {
                                            this.inline_edit = InlineEdit::None;
                                            this.capture_shortcut = !this.capture_shortcut;
                                            w.focus(&this.app_focus, cx);
                                            cx.notify();
                                        }),
                                    ))
                                    .child(action_btn(
                                        "asgn-sc-apply",
                                        tr(lang, "Atribuir", "Assign"),
                                        BtnTone::Primary,
                                        cx.listener(move |this, _, _, cx| {
                                            if mods == 0 && key == 0 {
                                                this.push_toast(
                                                    tr(
                                                        this.lang(),
                                                        "Selecione uma tecla primeiro.",
                                                        "Pick a key first.",
                                                    ),
                                                    ToastKind::Warning,
                                                );
                                                return;
                                            }
                                            this.assign_button_action(
                                                sel_slot,
                                                ButtonAction::Shortcut {
                                                    modifiers: mods,
                                                    key_usage: key,
                                                },
                                            );
                                            cx.notify();
                                        }),
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_1()
                            .children(mod_defs.into_iter().enumerate().map(|(i, (bit, lbl))| {
                                pill_btn(
                                    ("asgn-mod", i),
                                    lbl,
                                    (mods & bit) != 0,
                                    cx.listener(move |this, _, _, cx| {
                                        this.shortcut_mods ^= bit;
                                        cx.notify();
                                    }),
                                )
                            })),
                    )
                    .child(search_box)
                    .child(
                        div()
                            .id("asgn-key-grid")
                            .h(px(230.))
                            .overflow_y_scroll()
                            .p_2()
                            .rounded_xl()
                            .bg(c_rgb(BG_APP))
                            .border_1()
                            .border_color(c_rgb(DIVIDER))
                            .flex()
                            .flex_wrap()
                            .content_start()
                            .gap_1()
                            .children(filtered_keys.into_iter().map(|(i, u, lbl)| {
                                pill_btn(
                                    ("asgn-hk", i),
                                    lbl,
                                    key == u,
                                    cx.listener(move |this, _, _, cx| {
                                        this.shortcut_key = u;
                                        this.capture_shortcut = false;
                                        cx.notify();
                                    }),
                                )
                            })),
                    )
                    .into_any_element()
            }
            ButtonPickerTab::Macros => {
                let macro_rows = self.store.macros.iter().enumerate().map(|(i, m)| {
                    let slot = (i + 1) as u8;
                    let active = cur_action == ButtonAction::Macro { slot };
                    div()
                        .id(("asgn-mac", i))
                        .px_3()
                        .py_2()
                        .rounded_lg()
                        .bg(c_rgb(if active { ACCENT_SOFT } else { BG_APP }))
                        .border_1()
                        .border_color(c_rgb(if active { ACCENT } else { DIVIDER }))
                        .flex()
                        .items_center()
                        .justify_between()
                        .cursor_pointer()
                        .hover(move |s| s.bg(c_rgb(if active { ACCENT_SOFT } else { BG_HOVER })))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.assign_button_action(sel_slot, ButtonAction::Macro { slot });
                            cx.notify();
                        }))
                        .child(
                            div()
                                .text_xs()
                                .text_color(c_rgb(if active { ACCENT_HOVER } else { TEXT_PRIMARY }))
                                .child(format!("#{slot}  {}", m.name)),
                        )
                        .child(div().text_xs().text_color(c_rgb(TEXT_MUTED)).child(format!(
                            "{} {}",
                            m.steps.len(),
                            tr(lang, "ações", "steps")
                        )))
                });
                div()
                    .flex()
                    .flex_col()
                    .gap_2p5()
                    .child(
                        div()
                            .id("asgn-mac-list")
                            .max_h(px(280.))
                            .overflow_y_scroll()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .children(macro_rows),
                    )
                    .child(action_btn_icon(
                        "asgn-go-macros",
                        Icon::Command,
                        tr(lang, "Abrir Editor de Macros", "Open Macro Editor"),
                        BtnTone::Neutral,
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.switch_nav_section(NavSection::Macros);
                            cx.notify();
                        }),
                    ))
                    .into_any_element()
            }
            ButtonPickerTab::MediaOs => {
                let media_items = [
                    ButtonAction::PlayPause,
                    ButtonAction::PreviousTrack,
                    ButtonAction::NextTrack,
                    ButtonAction::MediaStop,
                    ButtonAction::Mute,
                    ButtonAction::VolumeUp,
                    ButtonAction::VolumeDown,
                    ButtonAction::MediaPlayer,
                    ButtonAction::Calculator,
                    ButtonAction::Email,
                    ButtonAction::BrowserFavorites,
                    ButtonAction::BrowserForward,
                    ButtonAction::BrowserBackward,
                    ButtonAction::BrowserStop,
                    ButtonAction::BrowserRefresh,
                    ButtonAction::BrowserHome,
                    ButtonAction::BrowserSearch,
                    ButtonAction::MyComputer,
                ];
                let presets = preset_shortcuts(lang);

                div()
                    .id("asgn-media-scroll")
                    .max_h(px(340.))
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(div().flex().flex_wrap().gap_1p5().children(
                        media_items.into_iter().enumerate().map(|(i, act)| {
                            let lbl = act.label(lang);
                            make_tile(("asgn-med", i), lbl, act)
                        }),
                    ))
                    .child(hairline_divider())
                    .child(
                        div().flex().flex_wrap().gap_1p5().children(
                            presets
                                .into_iter()
                                .enumerate()
                                .map(|(i, (lbl, mods, key))| {
                                    make_tile(
                                        ("asgn-pre", i),
                                        lbl.to_string(),
                                        ButtonAction::Shortcut {
                                            modifiers: mods,
                                            key_usage: key,
                                        },
                                    )
                                }),
                        ),
                    )
                    .into_any_element()
            }
        };

        let inspector = div()
            .relative()
            .w(px(inspector_w))
            .flex_shrink_0()
            .h_full()
            .bg(c_rgb(BG_PANEL))
            .border_r_1()
            .border_color(c_rgb(DIVIDER))
            .child(
                div()
                    .id("btn-inspector-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.buttons_scroll)
                    .p_5()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2p5()
                            .child(section_header(
                                tr(lang, "BOTÃO SELECIONADO", "SELECTED BUTTON"),
                                Some(
                                    action_btn(
                                        "asgn-reset-one",
                                        tr(lang, "Padrão", "Default"),
                                        BtnTone::Ghost,
                                        cx.listener(move |this, _, _, cx| {
                                            this.reset_button_to_default(sel_slot);
                                            cx.notify();
                                        }),
                                    )
                                    .into_any_element(),
                                ),
                            ))
                            .child(slot_strip)
                            .child(
                                div()
                                    .px_3()
                                    .py_2p5()
                                    .rounded_xl()
                                    .bg(c_rgb(BG_APP))
                                    .border_1()
                                    .border_color(c_rgb(DIVIDER))
                                    .flex()
                                    .flex_col()
                                    .gap_0p5()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                            .text_color(c_rgb(TEXT_PRIMARY))
                                            .child(physical_button_label(sel_slot, lang)),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(c_rgb(ACCENT_HOVER))
                                            .child(cur_action.label(lang)),
                                    ),
                            ),
                    )
                    .child(hairline_divider())
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(tab_bar)
                            .child(picker_body),
                    ),
            )
            .child(scroll_indicator(&self.buttons_scroll));

        let view_select = view.clone();
        let view_hover = view;
        let stage = render_mouse_stage(
            MouseStageProps {
                profile: &profile,
                spec: &self.active_spec,
                lang,
                mode: MouseStageMode::ButtonMap,
                selected_slot: Some(sel_slot),
                hovered_slot,
                available_width: stage_w,
                headline_override: None,
                subtitle_override: None,
                animate_rgb: false,
            },
            move |slot, _, cx| {
                view_select.update(cx, |this, cx| {
                    this.select_button_slot(slot);
                    cx.notify();
                });
            },
            move |hov, _, cx| {
                view_hover.update(cx, |this, cx| {
                    if this.hovered_button_slot != hov {
                        this.hovered_button_slot = hov;
                        cx.notify();
                    }
                });
            },
        );

        div()
            .size_full()
            .flex()
            .child(inspector)
            .child(div().flex_1().min_w_0().h_full().child(stage))
    }
}
