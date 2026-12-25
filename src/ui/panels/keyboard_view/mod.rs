mod layout;

pub use layout::KeyboardUiState;

use gpui::{Context, IntoElement, SharedString, Window, div, prelude::*, px};

use crate::core::spec::KeyboardLayout;
use crate::drivers::via_keyboard::{
    QMK_QUICK_KEYCODES, qmk_hsv_to_rgb, qmk_keycode_label, rgb_to_qmk_hsv,
};
use crate::model::i18n::tr;
use crate::ui::app::OpenSharkApp;
use crate::ui::components::button::{
    BtnTone, action_btn_icon, hairline_divider, pill_btn, section_header, status_dot, subtle_tag,
};
use crate::ui::components::color_picker::rgb_picker_panel;
use crate::ui::components::icons::{Icon, icon};
use crate::ui::components::scrollbar::scroll_indicator;
use crate::ui::components::slider::{SliderRange, slider_track};
use crate::ui::components::toggle::toggle_row;
use crate::ui::panels::keyboard_view::layout::{
    ANSI_75_ROWS, VIA_RGB_EFFECTS, compute_keyboard_metrics,
};
use crate::ui::theme::{
    ACCENT, ACCENT_HOVER, ACCENT_SOFT, BG_APP, BG_CONTROL, BG_HOVER, BG_PANEL, BG_STAGE,
    BORDER_SUBTLE, DIVIDER, SUCCESS, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY, WARNING,
    WARNING_SOFT, c_rgb, rgb_to_gpui,
};

impl OpenSharkApp {
    pub(crate) fn render_keyboard_view(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let lang = self.lang();
        let cap = self.active_spec.capabilities.clone();
        let kb = self.kb_state.clone();
        let view = cx.entity().clone();
        let metrics = compute_keyboard_metrics(f32::from(window.viewport_size().width));

        let max_layers = kb
            .connected
            .as_ref()
            .map(|c| c.layer_count)
            .unwrap_or(cap.keyboard_layers)
            .clamp(1, 8);
        let cur_layer = kb.layer.min(max_layers - 1);
        let (sel_r, sel_c) = kb.selected_key;
        let current_kc = kb
            .keymap
            .get(&(cur_layer, sel_r, sel_c))
            .copied()
            .unwrap_or(0x0001);
        let current_lbl = qmk_keycode_label(current_kc);

        let layer_pills = (0u8..max_layers.min(4)).map(|l| {
            pill_btn(
                ("kb-layer", usize::from(l)),
                format!("L{l}"),
                cur_layer == l,
                cx.listener(move |this, _, _, cx| {
                    this.kb_state.layer = l;
                    cx.notify();
                }),
            )
        });

        let keycode_tiles = QMK_QUICK_KEYCODES
            .iter()
            .enumerate()
            .map(|(i, &(kc, lbl))| {
                pill_btn(
                    ("kb-kc", i),
                    lbl,
                    current_kc == kc,
                    cx.listener(move |this, _, _, cx| {
                        let l = this.kb_state.layer;
                        let (r, c) = this.kb_state.selected_key;
                        this.kb_state.keymap.insert((l, r, c), kc);
                        this.kb_state.dirty_keys.insert((l, r, c));
                        cx.notify();
                    }),
                )
            });

        let rgb_color = qmk_hsv_to_rgb(kb.rgb.hue, kb.rgb.sat, 255);
        let v_br = view.clone();
        let v_br_drag = view.clone();
        let v_sp = view.clone();
        let v_sp_drag = view.clone();
        let v_col = view.clone();
        let v_col_drag = view.clone();

        let mut inspector_inner = div()
            .id("kb-inspector-scroll")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.kb_scroll)
            .p_5()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(section_header(
                        tr(lang, "CAMADA & TECLA", "LAYER & KEY"),
                        Some(
                            subtle_tag(format!("R{sel_r} C{sel_c} · {current_lbl}"), ACCENT_HOVER)
                                .into_any_element(),
                        ),
                    ))
                    .child(div().flex().gap_1p5().children(layer_pills)),
            )
            .child(div().flex().flex_wrap().gap_1().children(keycode_tiles));

        if cap.has_hall_effect {
            let v_act = view.clone();
            let v_act_drag = view.clone();
            let v_rt = view.clone();
            let v_rt_drag = view.clone();
            let act_mm = f32::from(kb.actuation_tenths_mm) / 10.0;
            let rt_mm = f32::from(kb.rt_sensitivity_tenths_mm) / 10.0;

            inspector_inner = inspector_inner.child(hairline_divider()).child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2p5()
                    .child(section_header(
                        "HALL-EFFECT · RT",
                        Some(
                            subtle_tag(format!("{act_mm:.1} mm"), ACCENT_HOVER).into_any_element(),
                        ),
                    ))
                    .child(
                        div()
                            .px_2p5()
                            .py_1p5()
                            .rounded_lg()
                            .bg(c_rgb(WARNING_SOFT))
                            .border_1()
                            .border_color(c_rgb(0x4D3915))
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .child(icon(Icon::Info, 12.5, c_rgb(WARNING)))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_xs()
                                    .text_color(c_rgb(WARNING))
                                    .child(tr(
                                        lang,
                                        "Preview local · protocolo HE pendente",
                                        "Local preview · HE protocol pending",
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .child(
                                        div()
                                            .min_w_0()
                                            .text_xs()
                                            .text_color(c_rgb(TEXT_PRIMARY))
                                            .child(tr(lang, "Ponto de Atuação", "Actuation Point")),
                                    )
                                    .child(subtle_tag(format!("{act_mm:.1} mm"), TEXT_PRIMARY)),
                            )
                            .child(slider_track(
                                "kb-he-actuation",
                                SliderRange::new(f32::from(kb.actuation_tenths_mm), 1.0, 40.0, 1.0),
                                c_rgb(ACCENT),
                                move |next, _, cx| {
                                    v_act.update(cx, |this, cx| {
                                        this.kb_state.actuation_tenths_mm =
                                            next.round().clamp(1.0, 40.0) as u8;
                                        cx.notify();
                                    });
                                },
                                |_, _| {},
                                move |drag, _, cx| {
                                    v_act_drag.update(cx, |this, _| this.start_slider_drag(drag));
                                },
                            )),
                    )
                    .child(toggle_row(
                        "kb-he-rt-toggle",
                        "Rapid Trigger",
                        Some(SharedString::from(tr(
                            lang,
                            "Disparo e reset dinâmicos por curso",
                            "Dynamic press/release travel trigger",
                        ))),
                        kb.rapid_trigger,
                        cx.listener(|this, _, _, cx| {
                            this.kb_state.rapid_trigger = !this.kb_state.rapid_trigger;
                            cx.notify();
                        }),
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .child(
                                        div()
                                            .min_w_0()
                                            .text_xs()
                                            .text_color(c_rgb(TEXT_SECONDARY))
                                            .child(tr(lang, "Sensibilidade RT", "RT Sensitivity")),
                                    )
                                    .child(subtle_tag(format!("{rt_mm:.1} mm"), TEXT_PRIMARY)),
                            )
                            .child(slider_track(
                                "kb-he-rt-sens",
                                SliderRange::new(
                                    f32::from(kb.rt_sensitivity_tenths_mm),
                                    1.0,
                                    20.0,
                                    1.0,
                                ),
                                c_rgb(ACCENT),
                                move |next, _, cx| {
                                    v_rt.update(cx, |this, cx| {
                                        this.kb_state.rt_sensitivity_tenths_mm =
                                            next.round().clamp(1.0, 20.0) as u8;
                                        cx.notify();
                                    });
                                },
                                |_, _| {},
                                move |drag, _, cx| {
                                    v_rt_drag.update(cx, |this, _| this.start_slider_drag(drag));
                                },
                            )),
                    )
                    .child(toggle_row(
                        "kb-he-socd",
                        "SOCD / Snap Tap",
                        Some(SharedString::from(tr(
                            lang,
                            "Prioriza a última tecla direcional (A/D)",
                            "Last-input priority for opposing strafe keys",
                        ))),
                        kb.socd_snap_tap,
                        cx.listener(|this, _, _, cx| {
                            this.kb_state.socd_snap_tap = !this.kb_state.socd_snap_tap;
                            cx.notify();
                        }),
                    )),
            );
        }

        inspector_inner = inspector_inner.child(hairline_divider()).child(
            div()
                .flex()
                .flex_col()
                .gap_2p5()
                .child(section_header(
                    tr(lang, "ILUMINAÇÃO RGB", "RGB LIGHTING"),
                    None,
                ))
                .child(
                    div().flex().flex_wrap().gap_1().children(
                        VIA_RGB_EFFECTS
                            .iter()
                            .enumerate()
                            .map(|(i, &(eff, pt, en))| {
                                pill_btn(
                                    ("kb-rgb-eff", i),
                                    tr(lang, pt, en),
                                    kb.rgb.effect == eff,
                                    cx.listener(move |this, _, _, cx| {
                                        this.kb_state.rgb.effect = eff;
                                        this.kb_state.dirty_rgb = true;
                                        cx.notify();
                                    }),
                                )
                            }),
                    ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(div().text_xs().text_color(c_rgb(TEXT_PRIMARY)).child(tr(
                                    lang,
                                    "Brilho",
                                    "Brightness",
                                )))
                                .child(subtle_tag(
                                    format!("{}%", (u16::from(kb.rgb.brightness) * 100) / 255),
                                    TEXT_PRIMARY,
                                )),
                        )
                        .child(slider_track(
                            "kb-rgb-bright",
                            SliderRange::new(f32::from(kb.rgb.brightness), 0.0, 255.0, 5.0),
                            rgb_to_gpui(rgb_color),
                            move |next, _, cx| {
                                v_br.update(cx, |this, cx| {
                                    this.kb_state.rgb.brightness =
                                        next.round().clamp(0.0, 255.0) as u8;
                                    this.kb_state.dirty_rgb = true;
                                    cx.notify();
                                });
                            },
                            |_, _| {},
                            move |drag, _, cx| {
                                v_br_drag.update(cx, |this, _| this.start_slider_drag(drag));
                            },
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(div().text_xs().text_color(c_rgb(TEXT_PRIMARY)).child(tr(
                                    lang,
                                    "Velocidade",
                                    "Speed",
                                )))
                                .child(subtle_tag(
                                    format!("{}%", (u16::from(kb.rgb.speed) * 100) / 255),
                                    TEXT_PRIMARY,
                                )),
                        )
                        .child(slider_track(
                            "kb-rgb-speed",
                            SliderRange::new(f32::from(kb.rgb.speed), 0.0, 255.0, 5.0),
                            c_rgb(ACCENT),
                            move |next, _, cx| {
                                v_sp.update(cx, |this, cx| {
                                    this.kb_state.rgb.speed = next.round().clamp(0.0, 255.0) as u8;
                                    this.kb_state.dirty_rgb = true;
                                    cx.notify();
                                });
                            },
                            |_, _| {},
                            move |drag, _, cx| {
                                v_sp_drag.update(cx, |this, _| this.start_slider_drag(drag));
                            },
                        )),
                )
                .child(rgb_picker_panel(
                    "kb-rgb-color",
                    rgb_color,
                    move |rgb, _, cx| {
                        let (h, s) = rgb_to_qmk_hsv(rgb);
                        v_col.update(cx, |this, cx| {
                            this.kb_state.rgb.hue = h;
                            this.kb_state.rgb.sat = s;
                            this.kb_state.dirty_rgb = true;
                            cx.notify();
                        });
                    },
                    |_, _| {},
                    move |drag, _, cx| {
                        v_col_drag.update(cx, |this, _| this.start_slider_drag(drag));
                    },
                )),
        );

        let inspector = div()
            .relative()
            .w(px(metrics.inspector_w))
            .flex_shrink_0()
            .h_full()
            .bg(c_rgb(BG_PANEL))
            .border_r_1()
            .border_color(c_rgb(DIVIDER))
            .child(inspector_inner)
            .child(scroll_indicator(&self.kb_scroll));

        let show_fn_row = !matches!(
            cap.keyboard_layout,
            Some(KeyboardLayout::Ansi60 | KeyboardLayout::Ansi65)
        );
        let start_row = if show_fn_row { 0usize } else { 1usize };

        let mut kb_rows = div()
            .p(px(metrics.board_pad_px))
            .rounded_2xl()
            .bg(c_rgb(BG_PANEL))
            .border_1()
            .border_color(if kb.rgb.effect > 0 && kb.rgb.brightness > 10 {
                rgb_to_gpui(rgb_color)
            } else {
                c_rgb(BORDER_SUBTLE)
            })
            .shadow_md()
            .flex()
            .flex_col()
            .gap(px(metrics.key_gap_px + 1.0));

        for (r_idx, row_keys) in ANSI_75_ROWS.iter().enumerate().skip(start_row) {
            let mut row_el = div().flex().items_center().gap(px(metrics.key_gap_px));
            for (c_idx, &(fallback_lbl, width_q, _)) in row_keys.iter().enumerate() {
                let r = r_idx as u8;
                let c = c_idx as u8;
                let is_sel = (r, c) == (sel_r, sel_c);
                let is_dirty = kb.dirty_keys.contains(&(cur_layer, r, c));
                let label = kb
                    .keymap
                    .get(&(cur_layer, r, c))
                    .map(|&kc| qmk_keycode_label(kc))
                    .unwrap_or_else(|| fallback_lbl.to_string());
                let key_w = f32::from(width_q) * metrics.quarter_unit_px;

                let mut key_lbl = div()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .font_weight(if is_sel {
                        gpui::FontWeight::SEMIBOLD
                    } else {
                        gpui::FontWeight::MEDIUM
                    })
                    .text_color(c_rgb(if is_sel { ACCENT_HOVER } else { TEXT_PRIMARY }))
                    .child(label);
                key_lbl = if metrics.compact_font {
                    key_lbl.text_size(px(10.0))
                } else {
                    key_lbl.text_xs()
                };

                row_el = row_el.child(
                    div()
                        .id(("kb-key", r_idx * 32 + c_idx))
                        .w(px(key_w))
                        .h(px(metrics.key_h))
                        .px_0p5()
                        .rounded_md()
                        .bg(c_rgb(if is_sel { ACCENT_SOFT } else { BG_CONTROL }))
                        .border_1()
                        .border_color(c_rgb(if is_sel {
                            ACCENT
                        } else if is_dirty {
                            WARNING
                        } else {
                            DIVIDER
                        }))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(move |s| {
                            s.bg(c_rgb(if is_sel { ACCENT_SOFT } else { BG_HOVER }))
                                .border_color(c_rgb(if is_sel {
                                    ACCENT_HOVER
                                } else {
                                    BORDER_SUBTLE
                                }))
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.kb_state.selected_key = (r, c);
                            cx.notify();
                        }))
                        .child(key_lbl),
                );
            }
            kb_rows = kb_rows.child(row_el);
        }

        let (conn_title, conn_sub) = if let Some(ref info) = kb.connected {
            (
                format!("{} ({:04X}:{:04X})", info.product, info.vid, info.pid),
                format!(
                    "VIA v{} · {} {}",
                    info.protocol_version,
                    info.layer_count,
                    tr(lang, "camadas", "layers")
                ),
            )
        } else {
            (
                self.active_spec.display_name(),
                tr(
                    lang,
                    "Preview offline — conecte um teclado QMK/VIA para ler e gravar",
                    "Offline preview — connect a QMK/VIA keyboard to read & apply",
                )
                .to_string(),
            )
        };

        let stage = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .bg(c_rgb(BG_STAGE))
            .p_5()
            .flex()
            .flex_col()
            .items_center()
            .justify_between()
            .gap_4()
            // Flex-safe header so buttons never clip even at 980px width
            .child(
                div()
                    .w_full()
                    .min_w_0()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .items_center()
                            .gap_2p5()
                            .child(status_dot(if kb.connected.is_some() {
                                SUCCESS
                            } else {
                                TEXT_MUTED
                            }))
                            .child(
                                div()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                            .text_color(c_rgb(TEXT_PRIMARY))
                                            .whitespace_nowrap()
                                            .overflow_hidden()
                                            .child(conn_title),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(c_rgb(TEXT_MUTED))
                                            .whitespace_nowrap()
                                            .overflow_hidden()
                                            .child(conn_sub),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(action_btn_icon(
                                "kb-read-via",
                                Icon::Refresh,
                                tr(lang, "Ler VIA", "Read VIA"),
                                BtnTone::Neutral,
                                kb.busy,
                                cx.listener(|this, _, _, cx| {
                                    this.sync_via_keyboard_async(cx);
                                    cx.notify();
                                }),
                            ))
                            .child(action_btn_icon(
                                "kb-apply-via",
                                Icon::Check,
                                if kb.busy {
                                    tr(lang, "Aplicando…", "Applying…")
                                } else {
                                    tr(lang, "Aplicar VIA", "Apply VIA")
                                },
                                if !kb.busy && kb.has_dirty() {
                                    BtnTone::Primary
                                } else {
                                    BtnTone::Neutral
                                },
                                kb.busy,
                                cx.listener(|this, _, _, cx| {
                                    this.apply_via_keyboard_async(cx);
                                    cx.notify();
                                }),
                            )),
                    ),
            )
            // Centered vector keyboard matrix
            .child(
                div()
                    .flex_1()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(kb_rows),
            )
            // Bottom key telemetry pill
            .child(
                div()
                    .px_3p5()
                    .py_2()
                    .rounded_xl()
                    .bg(c_rgb(BG_APP))
                    .border_1()
                    .border_color(c_rgb(DIVIDER))
                    .text_xs()
                    .text_color(c_rgb(TEXT_SECONDARY))
                    .child(format!(
                        "{} L{cur_layer} · R{sel_r} C{sel_c} → {current_lbl} (0x{current_kc:04X})",
                        tr(lang, "Tecla selecionada:", "Selected key:")
                    )),
            );

        div().size_full().flex().child(inspector).child(stage)
    }
}
