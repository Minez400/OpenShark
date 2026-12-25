use gpui::{Context, IntoElement, Window, div, prelude::*, px};

use crate::hid::HidConnectStatus;
use crate::model::i18n::{Language, tr};
use crate::model::x6_state::{ChargingState, ConnectionMode};
use crate::ui::app::{ActiveModal, OpenSharkApp, SyncScope, TextPromptKind};
use crate::ui::components::button::{
    BtnTone, action_btn_icon, hairline_divider, pill_btn, section_header, status_dot, subtle_tag,
};
use crate::ui::components::icons::{Icon, icon};
use crate::ui::components::scrollbar::scroll_indicator;
use crate::ui::components::slider::{SliderRange, slider_track};
use crate::ui::components::toast::ToastKind;
use crate::ui::theme::{
    ACCENT, ACCENT_HOVER, ACCENT_SOFT, BG_APP, BG_CONTROL, BG_HOVER, BG_PANEL, BG_STAGE,
    BORDER_SUBTLE, DIVIDER, ERROR, SUCCESS, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY, WARNING,
    c_rgb,
};

impl OpenSharkApp {
    pub(crate) fn render_system_view(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let lang = self.lang();
        let profile = self.store.active_profile().clone();
        let active_idx = self.store.active_profile_idx;
        let power = profile.power.clone();
        let view = cx.entity().clone();
        let busy = self.hid_busy;

        let (bat_pct_opt, bat_text, bat_color) = match self.battery_percent {
            Some(pct) => {
                let col = if pct <= 20 {
                    ERROR
                } else if pct <= 45 {
                    WARNING
                } else {
                    SUCCESS
                };
                (Some(pct), format!("{pct}%"), col)
            }
            None => (None, "—".to_string(), TEXT_MUTED),
        };
        let charge_label = match self.charging_state {
            ChargingState::Charging => tr(lang, "Carregando", "Charging"),
            ChargingState::Full => tr(lang, "Carga completa", "Fully charged"),
            ChargingState::Discharging => tr(lang, "Na bateria", "On battery"),
            ChargingState::Unknown => match self.connection_mode {
                ConnectionMode::WiredUsb => tr(lang, "Conectado via USB", "USB Wired"),
                ConnectionMode::Wireless24G => "2.4GHz Wireless",
                ConnectionMode::Disconnected => tr(lang, "Offline", "Offline"),
            },
        };

        // 10-segment visual battery gauge
        let filled_segs = bat_pct_opt
            .map(|p| ((p as usize + 5) / 10).min(10))
            .unwrap_or(0);
        let battery_gauge = div()
            .w_full()
            .flex()
            .gap_1()
            .children((0..10usize).map(|idx| {
                let active = idx < filled_segs;
                div().flex_1().h(px(6.)).rounded_full().bg(c_rgb(if active {
                    bat_color
                } else {
                    BG_CONTROL
                }))
            }));

        // Hardware telemetry card
        let (fw_str, usb_str) = match &self.hid_status {
            HidConnectStatus::Connected(info) => (
                info.firmware_version
                    .as_deref()
                    .map(|v| format!("v{v}"))
                    .unwrap_or_else(|| "—".to_string()),
                format!("{:04X}:{:04X}", info.vid, info.pid),
            ),
            _ => ("—".to_string(), "—".to_string()),
        };

        let meta_cell = |label: &'static str, val: String| {
            div()
                .flex_1()
                .min_w_0()
                .px_2p5()
                .py_2()
                .rounded_lg()
                .bg(c_rgb(BG_CONTROL))
                .border_1()
                .border_color(c_rgb(DIVIDER))
                .flex()
                .flex_col()
                .gap_0p5()
                .child(div().text_xs().text_color(c_rgb(TEXT_MUTED)).child(label))
                .child(
                    div()
                        .text_xs()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(c_rgb(TEXT_PRIMARY))
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .child(val),
                )
        };

        let v_l1 = view.clone();
        let v_l1_commit = view.clone();
        let v_l1_drag = view.clone();
        let v_l2 = view.clone();
        let v_l2_commit = view.clone();
        let v_l2_drag = view.clone();

        let left_power = div()
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .bg(c_rgb(BG_PANEL))
            .border_r_1()
            .border_color(c_rgb(DIVIDER))
            .child(
                div()
                    .id("sys-left-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.sys_left_scroll)
                    .p_6()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(section_header(
                        tr(lang, "ENERGIA & HARDWARE", "POWER & HARDWARE"),
                        None,
                    ))
                    .child(
                        div()
                            .p_4()
                            .rounded_xl()
                            .bg(c_rgb(BG_APP))
                            .border_1()
                            .border_color(c_rgb(DIVIDER))
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2p5()
                                            .child(icon(
                                                if self.charging_state == ChargingState::Charging {
                                                    Icon::BatteryCharging
                                                } else {
                                                    Icon::Battery
                                                },
                                                22.0,
                                                c_rgb(bat_color),
                                            ))
                                            .child(
                                                div()
                                                    .text_2xl()
                                                    .font_weight(gpui::FontWeight::BOLD)
                                                    .text_color(c_rgb(bat_color))
                                                    .child(bat_text),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(c_rgb(TEXT_SECONDARY))
                                                    .child(charge_label),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .child(status_dot(if self.is_connected() {
                                                SUCCESS
                                            } else {
                                                TEXT_MUTED
                                            }))
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(c_rgb(TEXT_MUTED))
                                                    .child(match self.connection_mode {
                                                        ConnectionMode::WiredUsb => "USB Wired",
                                                        ConnectionMode::Wireless24G => "2.4GHz",
                                                        ConnectionMode::Disconnected => "Offline",
                                                    }),
                                            ),
                                    ),
                            )
                            .child(battery_gauge)
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .child(meta_cell(
                                        tr(lang, "Modelo", "Model"),
                                        self.active_spec.model.clone(),
                                    ))
                                    .child(meta_cell("Firmware", fw_str))
                                    .child(meta_cell("USB ID", usb_str)),
                            ),
                    )
                    .child(
                        div()
                            .p_3p5()
                            .rounded_xl()
                            .bg(c_rgb(BG_APP))
                            .border_1()
                            .border_color(c_rgb(DIVIDER))
                            .flex()
                            .flex_col()
                            .gap_3()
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
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(gpui::FontWeight::MEDIUM)
                                                    .text_color(c_rgb(TEXT_PRIMARY))
                                                    .child(tr(
                                                        lang,
                                                        "Apagar LED por Inatividade",
                                                        "LED Idle Sleep Timer",
                                                    )),
                                            )
                                            .child(subtle_tag(
                                                format!("{} min", power.light_off_minutes),
                                                TEXT_PRIMARY,
                                            )),
                                    )
                                    .child(slider_track(
                                        "sys-l1-slider",
                                        SliderRange::new(f32::from(power.light_off_minutes), 1.0, 60.0, 1.0),
                                        c_rgb(ACCENT),
                                        move |next, _, cx| {
                                            v_l1.update(cx, |this, cx| {
                                                this.store
                                                    .active_profile_mut()
                                                    .power
                                                    .light_off_minutes =
                                                    next.round().clamp(1.0, 60.0) as u8;
                                                this.mark_dirty(SyncScope::LightPower, false);
                                                cx.notify();
                                            });
                                        },
                                        move |_, cx| {
                                            v_l1_commit
                                                .update(cx, |this, _| this.save_store_quiet());
                                        },
                                        move |drag, _, cx| {
                                            v_l1_drag.update(cx, |this, _| {
                                                this.record_undo_snapshot();
                                                this.start_slider_drag(drag);
                                            });
                                        },
                                    )),
                            )
                            .child(hairline_divider())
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
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(gpui::FontWeight::MEDIUM)
                                                    .text_color(c_rgb(TEXT_PRIMARY))
                                                    .child(tr(
                                                        lang,
                                                        "Hibernação Profunda",
                                                        "Deep Sleep Timer",
                                                    )),
                                            )
                                            .child(subtle_tag(
                                                format!("{} min", power.deep_sleep_minutes),
                                                TEXT_PRIMARY,
                                            )),
                                    )
                                    .child(slider_track(
                                        "sys-l2-slider",
                                        SliderRange::new(f32::from(power.deep_sleep_minutes), 1.0, 60.0, 1.0),
                                        c_rgb(ACCENT),
                                        move |next, _, cx| {
                                            v_l2.update(cx, |this, cx| {
                                                this.store
                                                    .active_profile_mut()
                                                    .power
                                                    .deep_sleep_minutes =
                                                    next.round().clamp(1.0, 60.0) as u8;
                                                this.mark_dirty(SyncScope::LightPower, false);
                                                cx.notify();
                                            });
                                        },
                                        move |_, cx| {
                                            v_l2_commit
                                                .update(cx, |this, _| this.save_store_quiet());
                                        },
                                        move |drag, _, cx| {
                                            v_l2_drag.update(cx, |this, _| {
                                                this.record_undo_snapshot();
                                                this.start_slider_drag(drag);
                                            });
                                        },
                                    )),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(c_rgb(TEXT_MUTED))
                                    .child(format!(
                                        "{} {}.",
                                        tr(
                                            lang,
                                            "Após hibernação profunda, clique em qualquer botão para despertar o",
                                            "After deep sleep, click any button to wake the",
                                        ),
                                        self.active_spec.model
                                    )),
                            ),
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
                            .justify_between()
                            .gap_3()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(c_rgb(TEXT_SECONDARY))
                                    .child(tr(
                                        lang,
                                        "Regravar todas as configurações no mouse",
                                        "Rewrite all settings to mouse memory",
                                    )),
                            )
                            .child(action_btn_icon(
                                "sys-force-write",
                                Icon::Upload,
                                if busy {
                                    tr(lang, "Aplicando…", "Applying…")
                                } else {
                                    tr(lang, "Regravar Tudo", "Write All")
                                },
                                BtnTone::Neutral,
                                busy,
                                cx.listener(|this, _, _, cx| {
                                    this.request_apply(true, cx);
                                    cx.notify();
                                }),
                            )),
                    ),
            )
            .child(scroll_indicator(&self.sys_left_scroll));

        let max_slots = self.active_spec.capabilities.onboard_profiles.clamp(1, 5);
        let onboard_slots = (1u8..=max_slots).map(|slot| {
            pill_btn(
                ("sys-m-slot", usize::from(slot)),
                format!("M{slot}"),
                profile.onboard_slot == slot,
                cx.listener(move |this, _, _, cx| {
                    this.request_switch_onboard_slot(slot);
                    cx.notify();
                }),
            )
        });

        let profile_rows = self.store.profiles.iter().enumerate().map(|(i, p)| {
            let active = i == active_idx;
            div()
                .id(("sys-prof-row", i))
                .px_3()
                .py_2()
                .rounded_lg()
                .bg(c_rgb(if active { ACCENT_SOFT } else { BG_CONTROL }))
                .border_1()
                .border_color(c_rgb(if active { ACCENT } else { DIVIDER }))
                .flex()
                .items_center()
                .justify_between()
                .cursor_pointer()
                .hover(move |s| {
                    s.bg(c_rgb(if active { ACCENT_SOFT } else { BG_HOVER }))
                        .border_color(c_rgb(if active { ACCENT_HOVER } else { BORDER_SUBTLE }))
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.store.active_profile_idx = i;
                    this.synced_baseline = this.store.active_profile().clone();
                    this.undo_history.clear();
                    this.mark_dirty(SyncScope::All, true);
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
                        .text_color(c_rgb(if active { ACCENT_HOVER } else { TEXT_PRIMARY }))
                        .child(p.name.clone()),
                )
                .child(div().text_xs().text_color(c_rgb(TEXT_MUTED)).child(format!(
                    "M{} · {} Hz",
                    p.onboard_slot,
                    p.polling_rate.hz()
                )))
        });

        let right_profiles = div()
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .bg(c_rgb(BG_STAGE))
            .child(
                div()
                    .id("sys-right-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.sys_right_scroll)
                    .p_6()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2p5()
                            .child(section_header(
                                tr(lang, "MEMÓRIA INTERNA DO MOUSE", "ONBOARD MEMORY"),
                                Some(
                                    subtle_tag(
                                        format!("Slot M{}", profile.onboard_slot),
                                        ACCENT_HOVER,
                                    )
                                    .into_any_element(),
                                ),
                            ))
                            .child(div().flex().flex_wrap().gap_1p5().children(onboard_slots)),
                    )
                    .child(hairline_divider())
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(section_header(
                                format!(
                                    "{} · {}",
                                    tr(lang, "PERFIS SALVOS", "SAVED PROFILES"),
                                    self.active_spec.model
                                ),
                                Some(
                                    action_btn_icon(
                                        "sys-p-new",
                                        Icon::Plus,
                                        tr(lang, "Novo", "Add"),
                                        BtnTone::Neutral,
                                        false,
                                        cx.listener(|this, _, w, cx| {
                                            let n = this.store.profiles.len() + 1;
                                            let def = match this.lang() {
                                                Language::PtBr => format!("Perfil {n}"),
                                                Language::En => format!("Profile {n}"),
                                            };
                                            this.open_text_prompt(
                                                TextPromptKind::NewProfile,
                                                def,
                                                w,
                                                cx,
                                            );
                                        }),
                                    )
                                    .into_any_element(),
                                ),
                            ))
                            .child(div().flex().flex_col().gap_1p5().children(profile_rows))
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .gap_1p5()
                                    .child(action_btn_icon(
                                        "sys-p-ren",
                                        Icon::Edit,
                                        tr(lang, "Renomear", "Rename"),
                                        BtnTone::Neutral,
                                        false,
                                        cx.listener(|this, _, w, cx| {
                                            let cur = this.store.active_profile().name.clone();
                                            this.open_text_prompt(
                                                TextPromptKind::RenameProfile,
                                                cur,
                                                w,
                                                cx,
                                            );
                                        }),
                                    ))
                                    .child(action_btn_icon(
                                        "sys-p-imp",
                                        Icon::Download,
                                        tr(lang, "Importar", "Import"),
                                        BtnTone::Neutral,
                                        false,
                                        cx.listener(|this, _, _, cx| {
                                            this.prompt_import_profile(cx);
                                        }),
                                    ))
                                    .child(action_btn_icon(
                                        "sys-p-exp",
                                        Icon::Upload,
                                        tr(lang, "Exportar", "Export"),
                                        BtnTone::Neutral,
                                        false,
                                        cx.listener(|this, _, _, cx| {
                                            this.prompt_export_profile(cx);
                                        }),
                                    ))
                                    .child(action_btn_icon(
                                        "sys-p-del",
                                        Icon::Trash,
                                        tr(lang, "Excluir", "Delete"),
                                        BtnTone::Danger,
                                        self.store.profiles.len() <= 1,
                                        cx.listener(|this, _, w, cx| {
                                            if this.store.profiles.len() > 1 {
                                                this.modal = ActiveModal::ConfirmDeleteProfile;
                                                w.focus(&this.app_focus, cx);
                                                cx.notify();
                                            } else {
                                                this.push_toast(
                                                    tr(
                                                        this.lang(),
                                                        "Mantenha ao menos 1 perfil.",
                                                        "Keep at least 1 profile.",
                                                    ),
                                                    ToastKind::Warning,
                                                );
                                            }
                                        }),
                                    )),
                            ),
                    )
                    .child(hairline_divider())
                    .child(
                        div()
                            .p_3p5()
                            .rounded_xl()
                            .bg(c_rgb(BG_PANEL))
                            .border_1()
                            .border_color(c_rgb(DIVIDER))
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_0p5()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                            .text_color(c_rgb(TEXT_PRIMARY))
                                            .child(tr(lang, "Reset de Fábrica", "Factory Reset")),
                                    )
                                    .child(div().text_xs().text_color(c_rgb(TEXT_MUTED)).child(
                                        tr(
                                            lang,
                                            "Restaura os padrões originais do Slot atual",
                                            "Restores factory defaults for current Slot",
                                        ),
                                    )),
                            )
                            .child(action_btn_icon(
                                "sys-factory-rst",
                                Icon::RotateCcw,
                                tr(lang, "Resetar", "Reset"),
                                BtnTone::Danger,
                                busy,
                                cx.listener(|this, _, w, cx| {
                                    this.modal = ActiveModal::ConfirmFactoryReset;
                                    w.focus(&this.app_focus, cx);
                                    cx.notify();
                                }),
                            )),
                    ),
            )
            .child(scroll_indicator(&self.sys_right_scroll));

        div()
            .size_full()
            .flex()
            .child(left_power)
            .child(right_profiles)
    }
}
