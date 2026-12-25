use gpui::{AnyElement, Context, IntoElement, Window, WindowControlArea, div, prelude::*, px};

use crate::core::spec::{DeviceKind, DriverFamily};
use crate::hid::HidConnectStatus;
use crate::model::i18n::tr;
use crate::model::x6_state::ConnectionMode;
use crate::ui::app::{ActiveModal, NavSection, OpenSharkApp};
use crate::ui::components::battery::battery_top_badge;
use crate::ui::components::button::{BtnTone, action_btn_icon, icon_btn, status_dot};
use crate::ui::components::device_icons::device_silhouette_icon;
use crate::ui::components::icons::{Icon, icon};
use crate::ui::components::tooltip::with_tooltip;
use crate::ui::theme::{
    ACCENT, BG_CONTROL, BG_HOVER, BG_PANEL, BORDER_SUBTLE, DIVIDER, SHARK_RED, SUCCESS, TEXT_MUTED,
    TEXT_PRIMARY, TEXT_SECONDARY, WARNING, c_rgb,
};

impl OpenSharkApp {
    pub(crate) fn render_top_bar(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let lang = self.lang();
        let active_profile = self.store.active_profile();
        let profile_label = format!(
            "{}  ·  M{}",
            active_profile.name, active_profile.onboard_slot
        );
        let has_dirty = self.dirty.any();
        let busy = self.hid_busy;
        let can_undo = self.undo_history.can_undo();
        let can_redo = self.undo_history.can_redo();
        let is_maximized = window.is_maximized();

        let conn_chip: AnyElement = match self.active_spec.kind {
            DeviceKind::Headset => {
                let live = self.audio_state.available && !self.audio_state.sinks.is_empty();
                let label = if cfg!(target_os = "linux") {
                    if live {
                        format!(
                            "PipeWire · {} {}",
                            self.audio_state.sinks.len(),
                            tr(lang, "saídas", "outputs")
                        )
                    } else {
                        "PipeWire Offline".to_string()
                    }
                } else {
                    tr(lang, "Áudio do Sistema", "System Audio").to_string()
                };
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_2p5()
                    .py_1()
                    .rounded_full()
                    .bg(c_rgb(BG_CONTROL))
                    .border_1()
                    .border_color(c_rgb(DIVIDER))
                    .child(status_dot(if live { SUCCESS } else { TEXT_MUTED }))
                    .child(
                        div()
                            .text_xs()
                            .text_color(c_rgb(if live { TEXT_SECONDARY } else { TEXT_MUTED }))
                            .child(label),
                    )
                    .into_any_element()
            }
            DeviceKind::Keyboard => {
                let (live, label) = if let Some(ref info) = self.kb_state.connected {
                    (
                        true,
                        format!("VIA v{} · {}L", info.protocol_version, info.layer_count),
                    )
                } else {
                    (
                        false,
                        tr(lang, "Offline · Preview", "Offline · Preview").to_string(),
                    )
                };
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_2p5()
                    .py_1()
                    .rounded_full()
                    .bg(c_rgb(BG_CONTROL))
                    .border_1()
                    .border_color(c_rgb(DIVIDER))
                    .child(status_dot(if live { SUCCESS } else { TEXT_MUTED }))
                    .child(
                        div()
                            .text_xs()
                            .text_color(c_rgb(if live { TEXT_SECONDARY } else { TEXT_MUTED }))
                            .child(label),
                    )
                    .into_any_element()
            }
            DeviceKind::Mouse if self.active_spec.driver == DriverFamily::CompXHid => {
                let (live, label) = if let Some(ref st) = self.compx_status {
                    let clean = st
                        .split('·')
                        .next()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .unwrap_or("CompX");
                    (true, clean.to_string())
                } else {
                    (false, "CompX · Preview".to_string())
                };
                let mut row = div().flex().items_center().gap_1p5().child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_2p5()
                        .py_1()
                        .rounded_full()
                        .bg(c_rgb(BG_CONTROL))
                        .border_1()
                        .border_color(c_rgb(DIVIDER))
                        .child(status_dot(if live { SUCCESS } else { TEXT_MUTED }))
                        .child(
                            div()
                                .text_xs()
                                .text_color(c_rgb(if live { TEXT_SECONDARY } else { TEXT_MUTED }))
                                .child(label),
                        ),
                );
                if live && let Some(pct) = self.battery_percent {
                    row = row.child(battery_top_badge(
                        pct,
                        self.charging_state,
                        lang,
                        cx.listener(|this, _, _, cx| {
                            this.switch_nav_section(NavSection::System);
                            cx.notify();
                        }),
                    ));
                }
                row.into_any_element()
            }
            DeviceKind::Mouse => match &self.hid_status {
                HidConnectStatus::Connected(info) if info.spec.id == self.active_spec.id => {
                    let (mode_icon, mode_str) = match info.mode {
                        ConnectionMode::WiredUsb => (Icon::Usb, "USB"),
                        ConnectionMode::Wireless24G => (Icon::Wireless, "2.4G"),
                        ConnectionMode::Disconnected => (Icon::Usb, "Offline"),
                    };
                    let mut row = div().flex().items_center().gap_1p5().child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .px_2p5()
                            .py_1()
                            .rounded_full()
                            .bg(c_rgb(BG_CONTROL))
                            .border_1()
                            .border_color(c_rgb(DIVIDER))
                            .child(status_dot(SUCCESS))
                            .child(icon(mode_icon, 12.0, c_rgb(TEXT_SECONDARY)))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(c_rgb(TEXT_SECONDARY))
                                    .child(mode_str),
                            ),
                    );

                    if let Some(pct) = self.battery_percent {
                        row = row.child(battery_top_badge(
                            pct,
                            self.charging_state,
                            lang,
                            cx.listener(|this, _, _, cx| {
                                this.switch_nav_section(NavSection::System);
                                cx.notify();
                            }),
                        ));
                    }
                    row.into_any_element()
                }
                HidConnectStatus::Connected(_) => div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_2p5()
                    .py_1()
                    .rounded_full()
                    .bg(c_rgb(BG_CONTROL))
                    .border_1()
                    .border_color(c_rgb(DIVIDER))
                    .child(status_dot(TEXT_MUTED))
                    .child(
                        div()
                            .text_xs()
                            .text_color(c_rgb(TEXT_MUTED))
                            .child("Preview"),
                    )
                    .into_any_element(),
                HidConnectStatus::PermissionDenied { device_hint, .. } => {
                    let hint = device_hint.clone();
                    div()
                        .id("hdr-perm-btn")
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_2p5()
                        .py_1()
                        .rounded_full()
                        .bg(c_rgb(BG_CONTROL))
                        .border_1()
                        .border_color(c_rgb(WARNING))
                        .cursor_pointer()
                        .hover(|s| s.bg(c_rgb(BG_HOVER)))
                        .on_click(cx.listener(move |this, _, w, cx| {
                            this.modal = ActiveModal::UdevHelp {
                                detail: hint.clone(),
                            };
                            w.focus(&this.app_focus, cx);
                            cx.notify();
                        }))
                        .child(icon(Icon::AlertTriangle, 12.5, c_rgb(WARNING)))
                        .child(div().text_xs().text_color(c_rgb(WARNING)).child(tr(
                            lang,
                            "Permissão USB",
                            "USB Permission",
                        )))
                        .into_any_element()
                }
                HidConnectStatus::Disconnected | HidConnectStatus::Error(_) => div()
                    .id("hdr-offline-btn")
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_2p5()
                    .py_1()
                    .rounded_full()
                    .bg(c_rgb(BG_CONTROL))
                    .border_1()
                    .border_color(c_rgb(DIVIDER))
                    .cursor_pointer()
                    .hover(|s| s.bg(c_rgb(BG_HOVER)).border_color(c_rgb(BORDER_SUBTLE)))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.request_connect(true);
                        cx.notify();
                    }))
                    .child(status_dot(TEXT_MUTED))
                    .child(div().text_xs().text_color(c_rgb(TEXT_SECONDARY)).child(tr(
                        lang,
                        "Offline · Reconectar",
                        "Offline · Retry",
                    )))
                    .into_any_element(),
            },
        };

        let left = div()
            .flex()
            .items_center()
            .gap_2p5()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon(Icon::SharkLogo, 18.0, c_rgb(ACCENT)))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(c_rgb(TEXT_PRIMARY))
                            .child("OPENSHARK"),
                    )
                    .child(with_tooltip(
                        div()
                            .id("hdr-device-switcher")
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .bg(c_rgb(BG_CONTROL))
                            .border_1()
                            .border_color(c_rgb(DIVIDER))
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .text_xs()
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(c_rgb(TEXT_SECONDARY))
                            .cursor_pointer()
                            .hover(|s| {
                                s.bg(c_rgb(BG_HOVER))
                                    .border_color(c_rgb(BORDER_SUBTLE))
                                    .text_color(c_rgb(TEXT_PRIMARY))
                            })
                            .on_click(cx.listener(|this, _, w, cx| {
                                this.refresh_audio_state_async(cx);
                                this.modal = ActiveModal::DeviceSwitcher;
                                w.focus(&this.app_focus, cx);
                                cx.notify();
                            }))
                            .child(device_silhouette_icon(
                                &self.active_spec,
                                14.5,
                                c_rgb(TEXT_PRIMARY),
                            ))
                            .child(self.active_spec.model.clone())
                            .child(icon(Icon::ChevronDown, 12.0, c_rgb(TEXT_MUTED))),
                        tr(
                            lang,
                            "Trocar periférico (Ctrl+K)",
                            "Switch peripheral (Ctrl+K)",
                        ),
                    )),
            )
            .child(div().w(px(1.)).h(px(14.)).bg(c_rgb(DIVIDER)))
            .child(conn_chip);

        let apply_label = if busy {
            tr(lang, "Aplicando…", "Applying…")
        } else {
            tr(lang, "Aplicar", "Apply")
        };

        let apply_tone = if !busy && has_dirty {
            BtnTone::Primary
        } else {
            BtnTone::Neutral
        };

        let mut right_actions = div().flex().items_center().gap_1p5();
        if self.active_spec.kind == DeviceKind::Mouse {
            if can_undo || can_redo {
                right_actions = right_actions
                    .child(icon_btn(
                        "hdr-undo-btn",
                        Icon::Undo,
                        BtnTone::Ghost,
                        !can_undo || busy,
                        cx.listener(|this, _, _, cx| {
                            this.undo_profile_edit();
                            cx.notify();
                        }),
                    ))
                    .child(icon_btn(
                        "hdr-redo-btn",
                        Icon::Redo,
                        BtnTone::Ghost,
                        !can_redo || busy,
                        cx.listener(|this, _, _, cx| {
                            this.redo_profile_edit();
                            cx.notify();
                        }),
                    ));
            }
            right_actions = right_actions.child(with_tooltip(
                div()
                    .id("hdr-profile-chip")
                    .px_2p5()
                    .py_1()
                    .rounded_full()
                    .bg(c_rgb(BG_CONTROL))
                    .border_1()
                    .border_color(c_rgb(DIVIDER))
                    .text_xs()
                    .text_color(c_rgb(TEXT_PRIMARY))
                    .cursor_pointer()
                    .hover(|s| s.bg(c_rgb(BG_HOVER)).border_color(c_rgb(BORDER_SUBTLE)))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.nav = NavSection::System;
                        cx.notify();
                    }))
                    .child(profile_label),
                tr(
                    lang,
                    "Gerenciar perfis e slots M1–M5",
                    "Manage profiles & slots M1–M5",
                ),
            ));

            if has_dirty && !busy {
                right_actions = right_actions.child(action_btn_icon(
                    "hdr-discard-btn",
                    Icon::RotateCcw,
                    tr(lang, "Descartar", "Discard"),
                    BtnTone::Ghost,
                    false,
                    cx.listener(|this, _, _, cx| {
                        this.discard_unsaved_changes(cx);
                        cx.notify();
                    }),
                ));
            }

            right_actions = right_actions
                .child(action_btn_icon(
                    "hdr-read-btn",
                    Icon::Refresh,
                    tr(lang, "Ler", "Read"),
                    BtnTone::Ghost,
                    busy,
                    cx.listener(|this, _, _, cx| {
                        this.request_sync_from_device(cx);
                        cx.notify();
                    }),
                ))
                .child(action_btn_icon(
                    "hdr-apply-btn",
                    Icon::Check,
                    apply_label,
                    apply_tone,
                    busy,
                    cx.listener(|this, _, _, cx| {
                        this.request_apply(false, cx);
                        cx.notify();
                    }),
                ));
        } else {
            right_actions = right_actions.child(action_btn_icon(
                "hdr-switch-dev-btn",
                Icon::Swap,
                tr(lang, "Periféricos", "Peripherals"),
                BtnTone::Neutral,
                false,
                cx.listener(|this, _, w, cx| {
                    this.refresh_audio_state_async(cx);
                    this.modal = ActiveModal::DeviceSwitcher;
                    w.focus(&this.app_focus, cx);
                    cx.notify();
                }),
            ));
        }

        // Integrated custom window controls on Windows (eliminates the gray double titlebar)
        let mut right_cluster = div().flex().items_center().gap_2().child(right_actions);
        if cfg!(target_os = "windows") {
            let win_controls = div()
                .flex()
                .items_center()
                .ml_1()
                .pl_2()
                .border_l_1()
                .border_color(c_rgb(DIVIDER))
                .gap_0p5()
                .child(
                    div()
                        .id("win-min-btn")
                        .window_control_area(WindowControlArea::Min)
                        .size(px(28.))
                        .rounded_md()
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(|s| s.bg(c_rgb(BG_HOVER)))
                        .on_click(|_, w, _| w.minimize_window())
                        .child(icon(Icon::WindowMin, 12.0, c_rgb(TEXT_SECONDARY))),
                )
                .child(
                    div()
                        .id("win-max-btn")
                        .window_control_area(WindowControlArea::Max)
                        .size(px(28.))
                        .rounded_md()
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(|s| s.bg(c_rgb(BG_HOVER)))
                        .on_click(|_, w, _| w.zoom_window())
                        .child(icon(
                            if is_maximized {
                                Icon::WindowRestore
                            } else {
                                Icon::WindowMax
                            },
                            12.0,
                            c_rgb(TEXT_SECONDARY),
                        )),
                )
                .child(
                    div()
                        .id("win-close-btn")
                        .window_control_area(WindowControlArea::Close)
                        .size(px(28.))
                        .rounded_md()
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(|s| s.bg(c_rgb(SHARK_RED)))
                        .on_click(|_, w, _| w.remove_window())
                        .child(icon(Icon::WindowClose, 12.0, c_rgb(TEXT_PRIMARY))),
                );
            right_cluster = right_cluster.child(win_controls);
        }

        // Center flexible drag handle so users can drag the integrated titlebar cleanly
        let drag_spacer = div()
            .id("titlebar-drag-spacer")
            .flex_1()
            .h_full()
            .window_control_area(WindowControlArea::Drag);

        let mut bar = div()
            .w_full()
            .h(px(46.))
            .px_3p5()
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .bg(c_rgb(BG_PANEL))
            .border_b_1()
            .border_color(c_rgb(if has_dirty { ACCENT } else { DIVIDER }))
            .child(left)
            .child(drag_spacer)
            .child(right_cluster);

        if cfg!(target_os = "macos") {
            bar = bar.pl(px(76.));
        }
        bar
    }
}
