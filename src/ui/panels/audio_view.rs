use gpui::{Context, IntoElement, Window, div, prelude::*, px};

use crate::drivers::pipewire_audio::AudioNode;
use crate::model::i18n::tr;
use crate::ui::app::OpenSharkApp;
use crate::ui::components::button::{
    BtnTone, action_btn, action_btn_icon, section_header, status_dot, subtle_tag,
};
use crate::ui::components::icons::{Icon, icon};
use crate::ui::components::slider::{SliderRange, slider_track};
use crate::ui::components::toast::ToastKind;
use crate::ui::theme::{
    ACCENT, ACCENT_HOVER, ACCENT_SOFT, BG_APP, BG_CONTROL, BG_PANEL, BG_STAGE, DIVIDER, ERROR,
    SUCCESS, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY, c_rgb,
};

fn launch_system_audio_tool(target: &str) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", target])
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = target;
        Err("Only available on Windows".to_string())
    }
}

impl OpenSharkApp {
    fn render_audio_node_card(
        &mut self,
        node: &AudioNode,
        idx: usize,
        id_prefix: &'static str,
        is_input: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let lang = self.lang();
        let node_id = node.id;
        let is_default = node.is_default;
        let muted = node.muted;
        let vol = node.volume_pct;
        let view = cx.entity().clone();
        let view_drag = view.clone();

        let status_label = if muted {
            tr(lang, "Mudo", "Muted").to_string()
        } else {
            format!("{vol}%")
        };

        let node_icon = if is_input {
            Icon::Mic
        } else if muted {
            Icon::VolumeX
        } else {
            Icon::Volume2
        };

        div()
            .p_4()
            .rounded_xl()
            .bg(c_rgb(BG_APP))
            .border_1()
            .border_color(c_rgb(if is_default { ACCENT } else { DIVIDER }))
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .min_w_0()
                            .child(icon(
                                node_icon,
                                15.0,
                                c_rgb(if muted {
                                    ERROR
                                } else if is_default {
                                    ACCENT_HOVER
                                } else {
                                    TEXT_MUTED
                                }),
                            ))
                            .child(status_dot(if is_default { SUCCESS } else { TEXT_MUTED }))
                            .child(
                                div()
                                    .min_w_0()
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_xs()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(c_rgb(TEXT_PRIMARY))
                                    .child(node.name.clone()),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .flex_shrink_0()
                            .child(subtle_tag(
                                status_label,
                                if muted { ERROR } else { ACCENT_HOVER },
                            ))
                            .child(if is_default {
                                div()
                                    .px_2()
                                    .py_0p5()
                                    .rounded_md()
                                    .bg(c_rgb(ACCENT_SOFT))
                                    .text_xs()
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(c_rgb(ACCENT_HOVER))
                                    .child(tr(lang, "Padrão", "Default"))
                                    .into_any_element()
                            } else {
                                action_btn(
                                    (id_prefix, idx * 10 + 1),
                                    tr(lang, "Usar", "Set Default"),
                                    BtnTone::Neutral,
                                    cx.listener(move |this, _, _, cx| {
                                        this.set_audio_default_async(node_id, cx);
                                        cx.notify();
                                    }),
                                )
                                .into_any_element()
                            }),
                    ),
            )
            .child(slider_track(
                (id_prefix, idx * 10 + 2),
                SliderRange::new(f32::from(vol.min(100)), 0.0, 100.0, 1.0),
                c_rgb(if muted { TEXT_MUTED } else { ACCENT }),
                move |next, _, cx| {
                    let pct = next.round().clamp(0.0, 100.0) as u16;
                    view.update(cx, |this, cx| {
                        this.set_audio_volume_async(node_id, pct, cx);
                        cx.notify();
                    });
                },
                |_, _| {},
                move |drag, _, cx| {
                    view_drag.update(cx, |this, _| this.start_slider_drag(drag));
                },
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_xs()
                            .text_color(c_rgb(TEXT_MUTED))
                            .child(format!("PipeWire ID #{node_id}")),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .child(action_btn(
                                (id_prefix, idx * 10 + 3),
                                "−5%",
                                BtnTone::Ghost,
                                cx.listener(move |this, _, _, cx| {
                                    let next = vol.saturating_sub(5);
                                    this.set_audio_volume_async(node_id, next, cx);
                                    cx.notify();
                                }),
                            ))
                            .child(action_btn(
                                (id_prefix, idx * 10 + 4),
                                "+5%",
                                BtnTone::Ghost,
                                cx.listener(move |this, _, _, cx| {
                                    let next = (vol + 5).min(100);
                                    this.set_audio_volume_async(node_id, next, cx);
                                    cx.notify();
                                }),
                            ))
                            .child(action_btn_icon(
                                (id_prefix, idx * 10 + 5),
                                if muted { Icon::Volume2 } else { Icon::VolumeX },
                                if muted {
                                    tr(lang, "Reativar", "Unmute")
                                } else {
                                    tr(lang, "Mutar", "Mute")
                                },
                                if muted {
                                    BtnTone::Danger
                                } else {
                                    BtnTone::Neutral
                                },
                                false,
                                cx.listener(move |this, _, _, cx| {
                                    this.toggle_audio_mute_async(node_id, cx);
                                    cx.notify();
                                }),
                            )),
                    ),
            )
    }

    pub(crate) fn render_audio_view(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let lang = self.lang();
        let sinks = self.audio_state.sinks.clone();
        let sources = self.audio_state.sources.clone();
        let available = self.audio_state.available;

        if cfg!(not(target_os = "linux")) && !available {
            let platform_name = if cfg!(target_os = "windows") {
                "Windows"
            } else {
                "macOS"
            };

            return div()
                .size_full()
                .bg(c_rgb(BG_STAGE))
                .p_8()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .w(px(540.))
                        .max_w_full()
                        .p_6()
                        .rounded_2xl()
                        .bg(c_rgb(BG_PANEL))
                        .border_1()
                        .border_color(c_rgb(DIVIDER))
                        .shadow_md()
                        .flex()
                        .flex_col()
                        .gap_4()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_3()
                                .child(
                                    div()
                                        .size(px(40.))
                                        .rounded_xl()
                                        .bg(c_rgb(ACCENT_SOFT))
                                        .border_1()
                                        .border_color(c_rgb(ACCENT))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(icon(Icon::Headphones, 20.0, c_rgb(ACCENT_HOVER))),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_0p5()
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                                .text_color(c_rgb(TEXT_PRIMARY))
                                                .child(tr(
                                                    lang,
                                                    "Áudio & Headsets",
                                                    "Audio & Headsets",
                                                )),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(c_rgb(TEXT_MUTED))
                                                .child(format!(
                                                    "{platform_name} · {}",
                                                    tr(
                                                        lang,
                                                        "Gerenciamento nativo do sistema",
                                                        "Native OS audio routing"
                                                    )
                                                )),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(c_rgb(TEXT_SECONDARY))
                                .child(tr(
                                    lang,
                                    "O mixer integrado via PipeWire está disponível nativamente no Linux. No Windows, use os atalhos abaixo para abrir o Mixer de Volume e os Dispositivos de Som do sistema.",
                                    "The integrated PipeWire mixer is available natively on Linux. On Windows, use the quick actions below to open the native Volume Mixer and Sound Devices panel.",
                                )),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap_2()
                                .child(action_btn_icon(
                                    "aud-win-mixer",
                                    Icon::Sliders,
                                    tr(lang, "Abrir Mixer de Volume", "Open Volume Mixer"),
                                    BtnTone::Primary,
                                    !cfg!(target_os = "windows"),
                                    cx.listener(|this, _, _, cx| {
                                        if let Err(e) =
                                            launch_system_audio_tool("ms-settings:apps-volume")
                                        {
                                            this.push_toast(e, ToastKind::Error);
                                            cx.notify();
                                        }
                                    }),
                                ))
                                .child(action_btn_icon(
                                    "aud-win-devices",
                                    Icon::Volume2,
                                    tr(lang, "Dispositivos de Som", "Sound Devices"),
                                    BtnTone::Neutral,
                                    !cfg!(target_os = "windows"),
                                    cx.listener(|this, _, _, cx| {
                                        if let Err(e) = launch_system_audio_tool("mmsys.cpl") {
                                            this.push_toast(e, ToastKind::Error);
                                            cx.notify();
                                        }
                                    }),
                                )),
                        )
                        .child(
                            div()
                                .p_3()
                                .rounded_xl()
                                .bg(c_rgb(BG_APP))
                                .border_1()
                                .border_color(c_rgb(DIVIDER))
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(icon(Icon::Info, 14.0, c_rgb(TEXT_MUTED)))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .text_xs()
                                        .text_color(c_rgb(TEXT_MUTED))
                                        .child(tr(
                                            lang,
                                            "Headsets USB com protocolo HID aberto podem ser registrados em devices/*.toml.",
                                            "USB headsets with open HID protocols can be registered in devices/*.toml.",
                                        )),
                                ),
                        ),
                )
                .into_any_element();
        }

        let mut left_col = div()
            .id("audio-sinks-scroll")
            .flex_1()
            .h_full()
            .overflow_y_scroll()
            .p_7()
            .bg(c_rgb(BG_PANEL))
            .border_r_1()
            .border_color(c_rgb(DIVIDER))
            .flex()
            .flex_col()
            .gap_4()
            .child(section_header(
                tr(
                    lang,
                    "HEADSETS & SAÍDAS (PIPEWIRE)",
                    "HEADSETS & OUTPUTS (PIPEWIRE)",
                ),
                Some(subtle_tag(format!("{}", sinks.len()), TEXT_SECONDARY).into_any_element()),
            ));

        if !available {
            left_col = left_col.child(
                div()
                    .p_4()
                    .rounded_xl()
                    .bg(c_rgb(BG_CONTROL))
                    .text_xs()
                    .text_color(c_rgb(TEXT_MUTED))
                    .child(tr(
                        lang,
                        "PipeWire / wpctl não detectado neste sistema.",
                        "PipeWire / wpctl not detected on this system.",
                    )),
            );
        } else if sinks.is_empty() {
            left_col = left_col.child(
                div()
                    .p_4()
                    .rounded_xl()
                    .bg(c_rgb(BG_APP))
                    .text_xs()
                    .text_color(c_rgb(TEXT_MUTED))
                    .child(tr(
                        lang,
                        "Nenhuma saída encontrada.",
                        "No output devices found.",
                    )),
            );
        } else {
            for (idx, sink) in sinks.iter().enumerate() {
                left_col =
                    left_col.child(self.render_audio_node_card(sink, idx, "aud-sink", false, cx));
            }
        }

        let mut right_col = div()
            .id("audio-sources-scroll")
            .flex_1()
            .h_full()
            .overflow_y_scroll()
            .p_7()
            .bg(c_rgb(BG_STAGE))
            .flex()
            .flex_col()
            .gap_4()
            .child(section_header(
                tr(lang, "MICROFONES & ENTRADAS", "MICROPHONES & INPUTS"),
                Some(
                    action_btn_icon(
                        "aud-refresh-btn",
                        Icon::Refresh,
                        tr(lang, "Atualizar", "Refresh"),
                        BtnTone::Neutral,
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.refresh_audio_state_async(cx);
                            cx.notify();
                        }),
                    )
                    .into_any_element(),
                ),
            ));

        if sources.is_empty() {
            right_col = right_col.child(
                div()
                    .p_4()
                    .rounded_xl()
                    .bg(c_rgb(BG_APP))
                    .text_xs()
                    .text_color(c_rgb(TEXT_MUTED))
                    .child(tr(
                        lang,
                        "Nenhum microfone encontrado.",
                        "No input devices found.",
                    )),
            );
        } else {
            for (idx, src) in sources.iter().enumerate() {
                right_col =
                    right_col.child(self.render_audio_node_card(src, idx, "aud-src", true, cx));
            }
        }

        div()
            .size_full()
            .flex()
            .child(left_col)
            .child(right_col)
            .min_h(px(0.))
            .into_any_element()
    }
}
