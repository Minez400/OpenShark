use gpui::{Context, IntoElement, Window, div, prelude::*, px};

use crate::model::i18n::tr;
use crate::model::x6_state::LightMode;
use crate::ui::app::{OpenSharkApp, SyncScope};
use crate::ui::components::button::{hairline_divider, pill_btn, section_header, subtle_tag};
use crate::ui::components::color_picker::rgb_picker_panel;
use crate::ui::components::icons::{Icon, icon};
use crate::ui::components::scrollbar::scroll_indicator;
use crate::ui::components::slider::{SliderRange, slider_track};
use crate::ui::stage::{MouseStageMode, MouseStageProps, render_mouse_stage};
use crate::ui::theme::{
    ACCENT, ACCENT_HOVER, ACCENT_SOFT, BG_APP, BG_CONTROL, BG_HOVER, BG_PANEL, BORDER_SUBTLE,
    DIVIDER, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY, c_rgb, rgb_to_gpui,
};

fn light_mode_hint(mode: LightMode, lang: crate::model::i18n::Language) -> &'static str {
    match mode {
        LightMode::Off => tr(lang, "Economia máxima de bateria", "Maximum battery life"),
        LightMode::Static => tr(lang, "Cor fixa personalizada", "Custom solid color"),
        LightMode::Breathing => tr(
            lang,
            "Pulso suave na cor escolhida",
            "Smooth custom-color pulse",
        ),
        LightMode::Neon => tr(
            lang,
            "Transição contínua de espectro",
            "Continuous spectrum cycle",
        ),
        LightMode::ColorBreathing => tr(
            lang,
            "Pulso alternando cores",
            "Multi-color breathing cycle",
        ),
        LightMode::StaticDpi => tr(
            lang,
            "Reflete a cor do nível DPI",
            "Mirrors active DPI stage",
        ),
        LightMode::BreathingDpi => tr(
            lang,
            "Pulso na cor do nível DPI",
            "Pulses in active DPI color",
        ),
    }
}

impl OpenSharkApp {
    pub(crate) fn render_lighting_view(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let lang = self.lang();
        let vp_w = f32::from(window.viewport_size().width);
        let compact = vp_w < 1040.0;
        let rail_w = if compact { 148.0 } else { 164.0 };
        let inspector_w = if compact { 370.0 } else { 404.0 };
        let stage_w = (vp_w - rail_w - inspector_w).max(320.0);

        let cap = self.active_spec.capabilities.clone();
        let profile = self.store.active_profile().clone();
        let light = profile.light.clone();
        let view = cx.entity().clone();

        // Clean 2-column mode selector cards with descriptions
        let supported_modes = cap.supported_light_modes();
        let mut mode_rows = div().flex().flex_col().gap_1p5();
        for chunk in supported_modes.chunks(2) {
            let mut row = div().flex().gap_1p5();
            for &m in chunk {
                let active = light.mode == m;
                row = row.child(
                    div()
                        .id(("lit-mode-card", m as usize))
                        .flex_1()
                        .min_w_0()
                        .px_3()
                        .py_2()
                        .rounded_xl()
                        .bg(c_rgb(if active { ACCENT_SOFT } else { BG_APP }))
                        .border_1()
                        .border_color(c_rgb(if active { ACCENT } else { DIVIDER }))
                        .flex()
                        .flex_col()
                        .gap_0p5()
                        .cursor_pointer()
                        .hover(move |s| {
                            s.bg(c_rgb(if active { ACCENT_SOFT } else { BG_HOVER }))
                                .border_color(c_rgb(if active {
                                    ACCENT_HOVER
                                } else {
                                    BORDER_SUBTLE
                                }))
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.record_undo_snapshot();
                            this.store.active_profile_mut().light.mode = m;
                            this.mark_dirty(SyncScope::LightPower, true);
                            cx.notify();
                        }))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(c_rgb(if active { ACCENT_HOVER } else { TEXT_PRIMARY }))
                                .child(m.label(lang)),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(c_rgb(TEXT_MUTED))
                                .child(light_mode_hint(m, lang)),
                        ),
                );
            }
            if chunk.len() == 1 {
                row = row.child(div().flex_1());
            }
            mode_rows = mode_rows.child(row);
        }

        let mut controls = div()
            .flex()
            .flex_col()
            .gap_3p5()
            .child(section_header(
                tr(lang, "MODO DE ILUMINAÇÃO", "LIGHTING MODE"),
                Some(subtle_tag(light.mode.label(lang), ACCENT_HOVER).into_any_element()),
            ))
            .child(mode_rows);

        if light.mode.supports_brightness() {
            let v_br = view.clone();
            let v_br_commit = view.clone();
            let v_br_drag = view.clone();
            controls = controls.child(
                div()
                    .p_3()
                    .rounded_xl()
                    .bg(c_rgb(BG_APP))
                    .border_1()
                    .border_color(c_rgb(DIVIDER))
                    .flex()
                    .flex_col()
                    .gap_1p5()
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
                                    .child(tr(lang, "Brilho", "Brightness")),
                            )
                            .child(subtle_tag(format!("{}/8", light.brightness), TEXT_PRIMARY)),
                    )
                    .child(slider_track(
                        "lit-bright-slider",
                        SliderRange::new(f32::from(light.brightness), 1.0, 8.0, 1.0),
                        rgb_to_gpui(light.color),
                        move |next, _, cx| {
                            v_br.update(cx, |this, cx| {
                                this.store.active_profile_mut().light.brightness =
                                    next.round().clamp(1.0, 8.0) as u8;
                                this.mark_dirty(SyncScope::LightPower, false);
                                cx.notify();
                            });
                        },
                        move |_, cx| {
                            v_br_commit.update(cx, |this, _| this.save_store_quiet());
                        },
                        move |drag, _, cx| {
                            v_br_drag.update(cx, |this, _| {
                                this.record_undo_snapshot();
                                this.start_slider_drag(drag);
                            });
                        },
                    )),
            );
        }

        if light.mode.supports_speed() {
            let v_sp = view.clone();
            let v_sp_commit = view.clone();
            let v_sp_drag = view.clone();
            controls = controls.child(
                div()
                    .p_3()
                    .rounded_xl()
                    .bg(c_rgb(BG_APP))
                    .border_1()
                    .border_color(c_rgb(DIVIDER))
                    .flex()
                    .flex_col()
                    .gap_1p5()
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
                                    .child(tr(lang, "Velocidade do Efeito", "Effect Speed")),
                            )
                            .child(subtle_tag(format!("{}/8", light.speed), TEXT_PRIMARY)),
                    )
                    .child(slider_track(
                        "lit-speed-slider",
                        SliderRange::new(f32::from(light.speed), 1.0, 8.0, 1.0),
                        c_rgb(ACCENT),
                        move |next, _, cx| {
                            v_sp.update(cx, |this, cx| {
                                this.store.active_profile_mut().light.speed =
                                    next.round().clamp(1.0, 8.0) as u8;
                                this.mark_dirty(SyncScope::LightPower, false);
                                cx.notify();
                            });
                        },
                        move |_, cx| {
                            v_sp_commit.update(cx, |this, _| this.save_store_quiet());
                        },
                        move |drag, _, cx| {
                            v_sp_drag.update(cx, |this, _| {
                                this.record_undo_snapshot();
                                this.start_slider_drag(drag);
                            });
                        },
                    )),
            );
        }

        if light.mode.supports_color() {
            let v_col = view.clone();
            let v_col_commit = view.clone();
            let v_col_drag = view.clone();
            controls = controls.child(rgb_picker_panel(
                "lit-rgb-picker",
                light.color,
                move |next_rgb, _, cx| {
                    v_col.update(cx, |this, cx| {
                        this.store.active_profile_mut().light.color = next_rgb;
                        this.mark_dirty(SyncScope::LightPower, false);
                        cx.notify();
                    });
                },
                move |_, cx| {
                    v_col_commit.update(cx, |this, _| this.save_store_quiet());
                },
                move |drag, _, cx| {
                    v_col_drag.update(cx, |this, _| {
                        this.record_undo_snapshot();
                        this.start_slider_drag(drag);
                    });
                },
            ));
        }

        let mut scroll_content = div()
            .id("lit-inspector-scroll")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.lighting_scroll)
            .p_5()
            .flex()
            .flex_col()
            .gap_4()
            .child(controls);

        if cap.has_dpi_indicator {
            let ind_modes = [
                (1u8, tr(lang, "Normal", "Normal")),
                (2u8, tr(lang, "Respiração", "Breath")),
                (3u8, tr(lang, "Sempre Ligado", "Always On")),
            ];
            let model_name = self.active_spec.model.clone();
            scroll_content = scroll_content.child(hairline_divider()).child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2p5()
                    .child(section_header(
                        tr(lang, "INDICADOR DPI", "DPI INDICATOR"),
                        None,
                    ))
                    .child(
                        div()
                            .flex()
                            .gap_1p5()
                            .children(ind_modes.into_iter().map(|(val, lbl)| {
                                pill_btn(
                                    ("lit-dpi-ind", usize::from(val)),
                                    lbl,
                                    light.dpi_indication_type == val,
                                    cx.listener(move |this, _, _, cx| {
                                        this.record_undo_snapshot();
                                        this.store.active_profile_mut().light.dpi_indication_type =
                                            val;
                                        this.mark_dirty(SyncScope::DpiSensor, true);
                                        cx.notify();
                                    }),
                                )
                            })),
                    )
                    .child(
                        div()
                            .w_full()
                            .min_w_0()
                            .p_3()
                            .rounded_xl()
                            .bg(c_rgb(BG_CONTROL))
                            .border_1()
                            .border_color(c_rgb(DIVIDER))
                            .flex()
                            .items_start()
                            .gap_2()
                            .child(div().mt_0p5().flex_shrink_0().child(icon(
                                Icon::Info,
                                13.5,
                                c_rgb(TEXT_MUTED),
                            )))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_xs()
                                    .text_color(c_rgb(TEXT_SECONDARY))
                                    .child(format!(
                                        "{} {model_name}. {}",
                                        tr(
                                            lang,
                                            "Controla o LED superior do",
                                            "Controls the top LED of the",
                                        ),
                                        tr(
                                            lang,
                                            "O anel RGB de uma base magnética usa seu próprio botão touch físico.",
                                            "A magnetic dock RGB ring uses its own physical touch button.",
                                        )
                                    )),
                            ),
                    ),
            );
        }

        let inspector = div()
            .relative()
            .w(px(inspector_w))
            .flex_shrink_0()
            .h_full()
            .bg(c_rgb(BG_PANEL))
            .border_r_1()
            .border_color(c_rgb(DIVIDER))
            .child(scroll_content)
            .child(scroll_indicator(&self.lighting_scroll));

        let stage_sub = match light.mode {
            LightMode::Off => tr(
                lang,
                "LED desligado · economia máxima de bateria",
                "LED off · maximum battery life",
            )
            .to_string(),
            LightMode::StaticDpi => {
                let st_idx = usize::from(profile.active_dpi_index)
                    .min(profile.dpi_stages.len().saturating_sub(1));
                let active_dpi = profile.dpi_stages.get(st_idx).map(|s| s.dpi).unwrap_or(800);
                format!(
                    "{active_dpi} DPI  ·  {}",
                    tr(lang, "Sincronizado ao nível DPI", "Synced to active DPI")
                )
            }
            _ if light.mode.supports_brightness() && light.mode.supports_speed() => format!(
                "{} {}/8  ·  {} {}/8",
                tr(lang, "Brilho", "Brightness"),
                light.brightness,
                tr(lang, "Velocidade", "Speed"),
                light.speed
            ),
            _ if light.mode.supports_brightness() => format!(
                "{} {}/8  ·  {}",
                tr(lang, "Brilho", "Brightness"),
                light.brightness,
                light_mode_hint(light.mode, lang)
            ),
            _ if light.mode.supports_speed() => format!(
                "{} {}/8  ·  {}",
                tr(lang, "Velocidade", "Speed"),
                light.speed,
                light_mode_hint(light.mode, lang)
            ),
            _ => light_mode_hint(light.mode, lang).to_string(),
        };

        let stage = render_mouse_stage(
            MouseStageProps {
                profile: &profile,
                spec: &self.active_spec,
                lang,
                mode: MouseStageMode::Showcase,
                selected_slot: None,
                hovered_slot: None,
                available_width: stage_w,
                headline_override: Some(light.mode.label(lang).to_string()),
                subtitle_override: Some(stage_sub),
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
