use gpui::{Context, IntoElement, SharedString, Window, div, prelude::*, px};

use crate::model::i18n::tr;
use crate::model::x6_state::{
    LodDistance, X6_MAX_DPI_STAGES, default_x6_dpi_stages, snap_debounce_ms,
};
use crate::ui::app::{InlineEdit, OpenSharkApp, SyncScope};
use crate::ui::components::button::{
    BtnTone, action_btn, hairline_divider, icon_btn, pill_btn, section_header, subtle_tag,
};
use crate::ui::components::color_picker::rgb_picker_panel;
use crate::ui::components::dpi_scale::dpi_scale_graph;
use crate::ui::components::icons::{Icon, icon};
use crate::ui::components::scrollbar::scroll_indicator;
use crate::ui::components::slider::{DpiSliderRange, SliderRange, dpi_slider_track, slider_track};
use crate::ui::components::text_input::{InputFilter, TextInputState, render_text_input};
use crate::ui::components::toggle::toggle_row;
use crate::ui::components::tooltip::with_tooltip;
use crate::ui::stage::{MouseStageMode, MouseStageProps, render_mouse_stage};
use crate::ui::theme::{
    ACCENT, ACCENT_HOVER, ACCENT_SOFT, BG_APP, BG_CONTROL, BG_HOVER, BG_PANEL, BORDER_SUBTLE,
    DIVIDER, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY, c_rgb, rgb_to_gpui,
};

const DPI_QUICK_PRESETS: [u16; 4] = [400, 800, 1600, 3200];

impl OpenSharkApp {
    pub(crate) fn render_dpi_view(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let lang = self.lang();
        let vp_w = f32::from(window.viewport_size().width);
        let compact = vp_w < 1040.0;
        let rail_w = if compact { 148.0 } else { 164.0 };
        let inspector_w = if compact { 376.0 } else { 408.0 };
        let stage_w = (vp_w - rail_w - inspector_w).max(320.0);

        let cap = self.active_spec.capabilities.clone();
        let max_stages = usize::from(cap.dpi_stages.clamp(1, X6_MAX_DPI_STAGES as u8));
        let dpi_min = cap.dpi_min.max(50);
        let dpi_max = cap.dpi_max.max(dpi_min);
        let dpi_step = cap.dpi_step.max(50);
        let profile = self.store.active_profile().clone();
        let stage_count = usize::from(profile.dpi_count.clamp(1, max_stages as u8));
        let active_idx = usize::from(profile.active_dpi_index).min(stage_count - 1);
        let active_stage = profile.dpi_stages[active_idx].clone();
        let view = cx.entity().clone();

        // 1. Exact tick-aligned visual DPI scale bar
        let view_graph = view.clone();
        let scale_bar = dpi_scale_graph(
            &profile.dpi_stages,
            profile.dpi_count,
            profile.active_dpi_index,
            dpi_min,
            dpi_max,
            move |idx, _, cx| {
                view_graph.update(cx, |this, cx| {
                    this.record_undo_snapshot();
                    this.store.active_profile_mut().active_dpi_index = idx as u8;
                    this.mark_dirty(SyncScope::DpiSensor, true);
                    cx.notify();
                });
            },
        );

        // 2. Stage chips + cohesive bordered +/- controls
        let mut stage_row = div().flex().flex_wrap().items_center().gap_1p5();
        for i in 0..stage_count {
            let st = &profile.dpi_stages[i];
            let is_sel = i == active_idx;
            stage_row = stage_row.child(
                div()
                    .id(("dpi-chip", i))
                    .px_2p5()
                    .py_1()
                    .rounded_lg()
                    .bg(c_rgb(if is_sel { ACCENT_SOFT } else { BG_CONTROL }))
                    .border_1()
                    .border_color(c_rgb(if is_sel { ACCENT } else { DIVIDER }))
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .cursor_pointer()
                    .hover(move |s| {
                        s.bg(c_rgb(if is_sel { ACCENT_SOFT } else { BG_HOVER }))
                            .border_color(c_rgb(if is_sel { ACCENT_HOVER } else { BORDER_SUBTLE }))
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.inline_edit = InlineEdit::None;
                        this.record_undo_snapshot();
                        this.store.active_profile_mut().active_dpi_index = i as u8;
                        this.mark_dirty(SyncScope::DpiSensor, true);
                        cx.notify();
                    }))
                    .child(div().size(px(7.)).rounded_full().bg(rgb_to_gpui(st.color)))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(if is_sel {
                                gpui::FontWeight::SEMIBOLD
                            } else {
                                gpui::FontWeight::MEDIUM
                            })
                            .text_color(c_rgb(if is_sel { ACCENT_HOVER } else { TEXT_SECONDARY }))
                            .child(format!("{}", st.dpi)),
                    ),
            );
        }
        if stage_count > 1 {
            stage_row = stage_row.child(icon_btn(
                "dpi-cnt-dec",
                Icon::Minus,
                BtnTone::Neutral,
                false,
                cx.listener(|this, _, _, cx| {
                    this.record_undo_snapshot();
                    let p = this.store.active_profile_mut();
                    let next = p.dpi_count.saturating_sub(1).max(1);
                    p.dpi_count = next;
                    for (i, st) in p.dpi_stages.iter_mut().enumerate() {
                        st.enabled = (i as u8) < next;
                    }
                    if p.active_dpi_index >= next {
                        p.active_dpi_index = next - 1;
                    }
                    this.mark_dirty(SyncScope::DpiSensor, true);
                    cx.notify();
                }),
            ));
        }
        if stage_count < max_stages {
            stage_row = stage_row.child(icon_btn(
                "dpi-cnt-inc",
                Icon::Plus,
                BtnTone::Neutral,
                false,
                cx.listener(move |this, _, _, cx| {
                    this.record_undo_snapshot();
                    let p = this.store.active_profile_mut();
                    let next = (p.dpi_count + 1).min(max_stages as u8);
                    p.dpi_count = next;
                    for (i, st) in p.dpi_stages.iter_mut().enumerate() {
                        st.enabled = (i as u8) < next;
                    }
                    p.active_dpi_index = next - 1;
                    this.mark_dirty(SyncScope::DpiSensor, true);
                    cx.notify();
                }),
            ));
        }

        // 3. Inline-editable DPI display + Quick FPS presets + root-captured slider
        let dpi_readout = if let InlineEdit::DpiValue {
            stage_idx,
            ref input,
        } = self.inline_edit
            && stage_idx == active_idx
        {
            div()
                .w(px(108.))
                .child(render_text_input(input, "DPI", true))
                .into_any_element()
        } else {
            let cur_dpi = active_stage.dpi;
            with_tooltip(
                div()
                    .id("dpi-inline-edit-trigger")
                    .px_1p5()
                    .py_0p5()
                    .rounded_md()
                    .cursor_pointer()
                    .hover(|s| s.bg(c_rgb(BG_CONTROL)))
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.inline_edit = InlineEdit::DpiValue {
                            stage_idx: active_idx,
                            input: TextInputState::new_selected(
                                cur_dpi.to_string(),
                                5,
                                InputFilter::DigitsOnly,
                            ),
                        };
                        w.focus(&this.app_focus, cx);
                        cx.notify();
                    }))
                    .child(
                        div()
                            .text_2xl()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(c_rgb(TEXT_PRIMARY))
                            .child(format!("{}", active_stage.dpi)),
                    ),
                tr(
                    lang,
                    "Clique para digitar o DPI exato (Enter para confirmar)",
                    "Click to type an exact DPI value (Enter to confirm)",
                ),
            )
            .into_any_element()
        };

        let preset_row = div().flex().items_center().gap_1().children(
            DPI_QUICK_PRESETS
                .into_iter()
                .filter(|&p| p >= dpi_min && p <= dpi_max)
                .enumerate()
                .map(|(i, preset)| {
                    pill_btn(
                        ("dpi-preset", i),
                        format!("{preset}"),
                        active_stage.dpi == preset,
                        cx.listener(move |this, _, _, cx| {
                            this.inline_edit = InlineEdit::None;
                            this.record_undo_snapshot();
                            this.store.active_profile_mut().dpi_stages[active_idx].dpi = preset;
                            this.mark_dirty(SyncScope::DpiSensor, true);
                            cx.notify();
                        }),
                    )
                }),
        );

        let v_sl = view.clone();
        let v_sl_commit = view.clone();
        let v_sl_drag = view.clone();
        let v_col = view.clone();
        let v_col_commit = view.clone();
        let v_col_drag = view.clone();

        let mut stage_editor = div()
            .p_3p5()
            .rounded_xl()
            .bg(c_rgb(BG_APP))
            .border_1()
            .border_color(c_rgb(DIVIDER))
            .flex()
            .flex_col()
            .gap_2p5()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .gap_1p5()
                            .child(dpi_readout)
                            .child(div().text_xs().text_color(c_rgb(TEXT_MUTED)).child(format!(
                                "DPI · {} {}",
                                tr(lang, "Nível", "Stage"),
                                active_idx + 1
                            ))),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .child(with_tooltip(
                                div()
                                    .id("dpi-active-color-btn")
                                    .size(px(22.))
                                    .rounded_full()
                                    .bg(rgb_to_gpui(active_stage.color))
                                    .border_2()
                                    .border_color(c_rgb(if self.show_dpi_color_picker {
                                        0xFFFFFF
                                    } else {
                                        BORDER_SUBTLE
                                    }))
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.show_dpi_color_picker = !this.show_dpi_color_picker;
                                        cx.notify();
                                    })),
                                tr(
                                    lang,
                                    "Cor do LED deste nível DPI",
                                    "LED color for this DPI stage",
                                ),
                            ))
                            .child(action_btn(
                                "dpi-step-dec",
                                format!("-{dpi_step}"),
                                BtnTone::Neutral,
                                cx.listener(move |this, _, _, cx| {
                                    this.record_undo_snapshot();
                                    let st =
                                        &mut this.store.active_profile_mut().dpi_stages[active_idx];
                                    st.dpi = st.dpi.saturating_sub(dpi_step).max(dpi_min);
                                    this.mark_dirty(SyncScope::DpiSensor, true);
                                    cx.notify();
                                }),
                            ))
                            .child(action_btn(
                                "dpi-step-inc",
                                format!("+{dpi_step}"),
                                BtnTone::Neutral,
                                cx.listener(move |this, _, _, cx| {
                                    this.record_undo_snapshot();
                                    let st =
                                        &mut this.store.active_profile_mut().dpi_stages[active_idx];
                                    st.dpi = (st.dpi + dpi_step).min(dpi_max);
                                    this.mark_dirty(SyncScope::DpiSensor, true);
                                    cx.notify();
                                }),
                            )),
                    ),
            )
            .child(dpi_slider_track(
                "active-dpi-slider",
                DpiSliderRange::new(active_stage.dpi, dpi_min, dpi_max, dpi_step),
                rgb_to_gpui(active_stage.color),
                move |snapped, _, cx| {
                    v_sl.update(cx, |this, cx| {
                        this.store.active_profile_mut().dpi_stages[active_idx].dpi = snapped;
                        this.mark_dirty(SyncScope::DpiSensor, false);
                        cx.notify();
                    });
                },
                move |_, cx| {
                    v_sl_commit.update(cx, |this, _| {
                        this.save_store_quiet();
                    });
                },
                move |drag, _, cx| {
                    v_sl_drag.update(cx, |this, _| {
                        this.record_undo_snapshot();
                        this.start_slider_drag(drag);
                    });
                },
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .text_color(c_rgb(TEXT_MUTED))
                            .child(tr(lang, "Presets:", "Presets:")),
                    )
                    .child(preset_row),
            );

        if self.show_dpi_color_picker {
            stage_editor = stage_editor.child(rgb_picker_panel(
                "active-dpi-rgb",
                active_stage.color,
                move |next_rgb, _, cx| {
                    v_col.update(cx, |this, cx| {
                        this.store.active_profile_mut().dpi_stages[active_idx].color = next_rgb;
                        this.mark_dirty(SyncScope::DpiSensor, false);
                        cx.notify();
                    });
                },
                move |_, cx| {
                    v_col_commit.update(cx, |this, _| {
                        this.save_store_quiet();
                    });
                },
                move |drag, _, cx| {
                    v_col_drag.update(cx, |this, _| {
                        this.record_undo_snapshot();
                        this.start_slider_drag(drag);
                    });
                },
            ));
        }

        // 4. Polling rate segmented strip
        let supported_rates = cap.supported_polling_rates();
        let rate_strip = div()
            .p_1()
            .rounded_xl()
            .bg(c_rgb(BG_APP))
            .border_1()
            .border_color(c_rgb(DIVIDER))
            .flex()
            .flex_wrap()
            .gap_1()
            .children(supported_rates.into_iter().enumerate().map(|(i, rate)| {
                let active = profile.polling_rate == rate;
                div()
                    .id(("min-rate", i))
                    .flex_1()
                    .min_w(px(62.))
                    .py_1p5()
                    .rounded_lg()
                    .bg(c_rgb(if active { ACCENT_SOFT } else { BG_CONTROL }))
                    .border_1()
                    .border_color(c_rgb(if active { ACCENT } else { DIVIDER }))
                    .flex()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(c_rgb(if active { ACCENT_SOFT } else { BG_HOVER })))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.record_undo_snapshot();
                        this.store.active_profile_mut().polling_rate = rate;
                        this.mark_dirty(SyncScope::PollingRate, true);
                        cx.notify();
                    }))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(if active {
                                gpui::FontWeight::SEMIBOLD
                            } else {
                                gpui::FontWeight::MEDIUM
                            })
                            .text_color(c_rgb(if active { ACCENT_HOVER } else { TEXT_SECONDARY }))
                            .child(format!("{} Hz", rate.hz())),
                    )
            }));

        // 5. Collapsible Advanced Sensor section with crisp SVG chevron
        let sensor = profile.sensor.clone();
        let lod_lbl = sensor.lod.label();
        let expanded = self.show_advanced_sensor;
        let v_deb = view.clone();
        let v_deb_commit = view.clone();
        let v_deb_drag = view.clone();

        let mut sensor_section = div().flex().flex_col().gap_2().child(
            div()
                .id("dpi-sensor-toggle")
                .px_2p5()
                .py_2()
                .rounded_lg()
                .bg(c_rgb(BG_APP))
                .border_1()
                .border_color(c_rgb(DIVIDER))
                .flex()
                .items_center()
                .justify_between()
                .cursor_pointer()
                .hover(|s| s.bg(c_rgb(BG_CONTROL)).border_color(c_rgb(BORDER_SUBTLE)))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.show_advanced_sensor = !this.show_advanced_sensor;
                    cx.notify();
                }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(c_rgb(TEXT_SECONDARY))
                                .child(tr(lang, "SENSOR AVANÇADO", "ADVANCED SENSOR")),
                        )
                        .child(subtle_tag(
                            format!("{lod_lbl} · {} ms", sensor.key_response_ms),
                            TEXT_MUTED,
                        )),
                )
                .child(icon(
                    if expanded {
                        Icon::ChevronDown
                    } else {
                        Icon::ChevronRight
                    },
                    14.0,
                    c_rgb(TEXT_MUTED),
                )),
        );

        if expanded {
            if cap.supports_lod_mm(0) || cap.supports_lod_mm(1) || cap.supports_lod_mm(2) {
                let mut lod_pills = div().flex().gap_1();
                if cap.supports_lod_mm(0) {
                    lod_pills = lod_pills.child(pill_btn(
                        "min-lod-07",
                        "0.7 mm",
                        sensor.lod == LodDistance::Mm07,
                        cx.listener(|this, _, _, cx| {
                            this.record_undo_snapshot();
                            this.store.active_profile_mut().sensor.lod = LodDistance::Mm07;
                            this.mark_dirty(SyncScope::DpiSensor, true);
                            cx.notify();
                        }),
                    ));
                }
                if cap.supports_lod_mm(1) {
                    lod_pills = lod_pills.child(pill_btn(
                        "min-lod-1",
                        "1 mm",
                        sensor.lod == LodDistance::Mm1,
                        cx.listener(|this, _, _, cx| {
                            this.record_undo_snapshot();
                            this.store.active_profile_mut().sensor.lod = LodDistance::Mm1;
                            this.mark_dirty(SyncScope::DpiSensor, true);
                            cx.notify();
                        }),
                    ));
                }
                if cap.supports_lod_mm(2) {
                    lod_pills = lod_pills.child(pill_btn(
                        "min-lod-2",
                        "2 mm",
                        sensor.lod == LodDistance::Mm2,
                        cx.listener(|this, _, _, cx| {
                            this.record_undo_snapshot();
                            this.store.active_profile_mut().sensor.lod = LodDistance::Mm2;
                            this.mark_dirty(SyncScope::DpiSensor, true);
                            cx.notify();
                        }),
                    ));
                }
                sensor_section = sensor_section.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .px_2p5()
                        .py_1()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(c_rgb(TEXT_PRIMARY))
                                .child(tr(lang, "Altura (LOD)", "Lift-Off (LOD)")),
                        )
                        .child(lod_pills),
                );
            }

            let deb_min_u8 = cap.debounce_min_ms;
            let deb_max_u8 = cap.debounce_max_ms.max(deb_min_u8 + 1);
            let deb_step_u8 = cap.debounce_step_ms.max(1);

            sensor_section = sensor_section.child(
                div()
                    .px_2p5()
                    .py_1()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(c_rgb(TEXT_PRIMARY))
                                    .child("Debounce"),
                            )
                            .child(subtle_tag(
                                format!("{} ms", sensor.key_response_ms),
                                TEXT_PRIMARY,
                            )),
                    )
                    .child(slider_track(
                        "min-debounce-slider",
                        SliderRange::new(
                            f32::from(sensor.key_response_ms.clamp(deb_min_u8, deb_max_u8)),
                            f32::from(deb_min_u8),
                            f32::from(deb_max_u8),
                            f32::from(deb_step_u8),
                        ),
                        c_rgb(ACCENT),
                        move |next, _, cx| {
                            let snapped = snap_debounce_ms(
                                next.round() as u8,
                                deb_min_u8,
                                deb_max_u8,
                                deb_step_u8,
                            );
                            v_deb.update(cx, |this, cx| {
                                this.store.active_profile_mut().sensor.key_response_ms = snapped;
                                this.mark_dirty(SyncScope::LightPower, false);
                                cx.notify();
                            });
                        },
                        move |_, cx| {
                            v_deb_commit.update(cx, |this, _| {
                                this.save_store_quiet();
                            });
                        },
                        move |drag, _, cx| {
                            v_deb_drag.update(cx, |this, _| {
                                this.record_undo_snapshot();
                                this.start_slider_drag(drag);
                            });
                        },
                    )),
            );

            if cap.has_ripple_control {
                sensor_section = sensor_section.child(toggle_row(
                    "min-ripple",
                    "Ripple Control",
                    Some(SharedString::from(tr(
                        lang,
                        "Suaviza tremores em DPIs altos",
                        "High-DPI jitter smoothing",
                    ))),
                    sensor.ripple_control,
                    cx.listener(|this, _, _, cx| {
                        this.record_undo_snapshot();
                        let s = &mut this.store.active_profile_mut().sensor;
                        s.ripple_control = !s.ripple_control;
                        this.mark_dirty(SyncScope::DpiSensor, true);
                        cx.notify();
                    }),
                ));
            }

            if cap.has_angle_snap {
                sensor_section = sensor_section.child(toggle_row(
                    "min-anglesnap",
                    "Angle Snap",
                    Some(SharedString::from(tr(
                        lang,
                        "Alinhamento sutil em linha reta",
                        "Straight-line cursor assistance",
                    ))),
                    sensor.angle_snap,
                    cx.listener(|this, _, _, cx| {
                        this.record_undo_snapshot();
                        let s = &mut this.store.active_profile_mut().sensor;
                        s.angle_snap = !s.angle_snap;
                        this.mark_dirty(SyncScope::DpiSensor, true);
                        cx.notify();
                    }),
                ));
            }

            if cap.has_motion_sync {
                sensor_section = sensor_section.child(toggle_row(
                    "min-motionsync",
                    "Motion Sync",
                    Some(SharedString::from(tr(
                        lang,
                        "Sincroniza sensor ao polling rate",
                        "Locks sensor updates to polling rate",
                    ))),
                    sensor.motion_sync,
                    cx.listener(|this, _, _, cx| {
                        this.record_undo_snapshot();
                        let s = &mut this.store.active_profile_mut().sensor;
                        s.motion_sync = !s.motion_sync;
                        this.mark_dirty(SyncScope::DpiSensor, true);
                        cx.notify();
                    }),
                ));
            }
        }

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
                    .id("dpi-inspector-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.dpi_scroll)
                    .p_5()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(section_header(
                                tr(lang, "SENSIBILIDADE (DPI)", "SENSITIVITY (DPI)"),
                                Some(
                                    action_btn(
                                        "dpi-reset-min",
                                        tr(lang, "Padrão", "Reset"),
                                        BtnTone::Ghost,
                                        cx.listener(move |this, _, _, cx| {
                                            this.record_undo_snapshot();
                                            let p = this.store.active_profile_mut();
                                            p.dpi_stages = default_x6_dpi_stages();
                                            for st in &mut p.dpi_stages {
                                                st.dpi = st.dpi.clamp(dpi_min, dpi_max);
                                            }
                                            p.dpi_count = max_stages as u8;
                                            p.active_dpi_index =
                                                1.min((max_stages as u8).saturating_sub(1));
                                            this.mark_dirty(SyncScope::DpiSensor, true);
                                            cx.notify();
                                        }),
                                    )
                                    .into_any_element(),
                                ),
                            ))
                            .child(scale_bar)
                            .child(stage_row)
                            .child(stage_editor),
                    )
                    .child(hairline_divider())
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(section_header(
                                tr(lang, "TAXA DE ATUALIZAÇÃO", "POLLING RATE"),
                                None,
                            ))
                            .child(rate_strip),
                    )
                    .child(hairline_divider())
                    .child(sensor_section),
            )
            .child(scroll_indicator(&self.dpi_scroll));

        let stage = render_mouse_stage(
            MouseStageProps {
                profile: &profile,
                spec: &self.active_spec,
                lang,
                mode: MouseStageMode::Showcase,
                selected_slot: None,
                hovered_slot: None,
                available_width: stage_w,
                headline_override: None,
                subtitle_override: None,
                animate_rgb: true,
            },
            |_, _, _| {},
            |_, _, _| {},
        );

        div()
            .size_full()
            .flex()
            .child(inspector)
            .child(div().flex_1().min_w_0().h_full().child(stage))
    }
}
