use gpui::{AnyElement, ClipboardItem, Context, IntoElement, div, prelude::*, px};

use crate::cli::generated_udev_rules;
use crate::core::paths::user_devices_dir;
use crate::core::spec::{DeviceKind, DeviceSilhouette, DeviceSpec};
use crate::hid::HidConnectStatus;
use crate::model::i18n::tr;
use crate::ui::app::{ActiveModal, OpenSharkApp, SyncScope, TextPromptKind};
use crate::ui::components::button::{
    BtnTone, action_btn, action_btn_icon, pill_btn, section_header, status_dot,
};
use crate::ui::components::device_icons::device_silhouette_icon;
use crate::ui::components::icons::{Icon, icon};
use crate::ui::components::modal::modal_shell;
use crate::ui::components::scrollbar::scroll_indicator;
use crate::ui::components::text_input::{TextInputState, render_text_input};
use crate::ui::components::toast::ToastKind;
use crate::ui::components::tooltip::with_tooltip;
use crate::ui::theme::{
    ACCENT, ACCENT_HOVER, ACCENT_SOFT, BG_APP, BG_CONTROL, BG_HOVER, BORDER_SUBTLE, DANGER_TEXT,
    DIVIDER, SUCCESS, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY, WARNING, c_rgb,
};

impl OpenSharkApp {
    pub(crate) fn render_active_modal(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let modal = self.modal.clone();
        match modal {
            ActiveModal::None => None,
            ActiveModal::TextPrompt { kind, input } => Some(
                self.render_text_prompt_modal(kind, &input, cx)
                    .into_any_element(),
            ),
            ActiveModal::ConfirmFactoryReset => {
                Some(self.render_reset_confirm_modal(cx).into_any_element())
            }
            ActiveModal::ConfirmDeleteProfile => {
                Some(self.render_delete_profile_modal(cx).into_any_element())
            }
            ActiveModal::ConfirmDeleteMacro(idx) => {
                Some(self.render_delete_macro_modal(idx, cx).into_any_element())
            }
            ActiveModal::DeviceSwitcher => {
                Some(self.render_device_switcher_modal(cx).into_any_element())
            }
            ActiveModal::UdevHelp { detail } => {
                Some(self.render_udev_help_modal(&detail, cx).into_any_element())
            }
            ActiveModal::Diagnostics { report } => Some(
                self.render_diagnostics_modal(&report, cx)
                    .into_any_element(),
            ),
        }
    }

    fn render_text_prompt_modal(
        &mut self,
        kind: TextPromptKind,
        input: &TextInputState,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let lang = self.lang();
        let title = match kind {
            TextPromptKind::NewProfile => tr(lang, "Novo Perfil", "New Profile"),
            TextPromptKind::RenameProfile => tr(lang, "Renomear Perfil", "Rename Profile"),
            TextPromptKind::NewMacro => tr(lang, "Nova Macro", "New Macro"),
            TextPromptKind::RenameMacro(_) => tr(lang, "Renomear Macro", "Rename Macro"),
        };

        let content = div()
            .flex()
            .flex_col()
            .gap_3p5()
            .child(div().text_xs().text_color(c_rgb(TEXT_SECONDARY)).child(tr(
                lang,
                "Digite o nome e pressione Enter (suporta setas, Ctrl+A, Ctrl+V):",
                "Enter a name and press Enter (supports arrows, Ctrl+A, Ctrl+V):",
            )))
            .child(render_text_input(input, tr(lang, "Nome…", "Name…"), true))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(action_btn(
                        "tp-cancel",
                        tr(lang, "Cancelar", "Cancel"),
                        BtnTone::Ghost,
                        cx.listener(|this, _, _, cx| {
                            this.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    ))
                    .child(action_btn_icon(
                        "tp-ok",
                        Icon::Check,
                        tr(lang, "Confirmar", "Confirm"),
                        BtnTone::Primary,
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.submit_text_prompt();
                            cx.notify();
                        }),
                    )),
            )
            .into_any_element();

        modal_shell(
            "text-prompt-modal",
            title,
            400.0,
            content,
            cx.listener(|this, _, _, cx| {
                this.modal = ActiveModal::None;
                cx.notify();
            }),
        )
    }

    fn render_reset_confirm_modal(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang();
        let slot = self.store.active_profile().onboard_slot;
        let content = div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap_2p5()
                    .child(icon(Icon::AlertTriangle, 18.0, c_rgb(WARNING)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_xs()
                            .text_color(c_rgb(TEXT_SECONDARY))
                            .child(format!(
                                "{} (Slot M{slot})",
                                tr(
                                    lang,
                                    "Restaurar todas as configurações deste perfil para os valores originais de fábrica?",
                                    "Restore all settings in this profile back to factory defaults?",
                                )
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(action_btn(
                        "rst-cancel",
                        tr(lang, "Cancelar", "Cancel"),
                        BtnTone::Ghost,
                        cx.listener(|this, _, _, cx| {
                            this.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    ))
                    .child(action_btn_icon(
                        "rst-confirm",
                        Icon::RotateCcw,
                        tr(lang, "Restaurar", "Factory Reset"),
                        BtnTone::Danger,
                        false,
                        cx.listener(move |this, _, _, cx| {
                            this.request_factory_reset(slot);
                            this.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    )),
            )
            .into_any_element();

        modal_shell(
            "confirm-reset-modal",
            tr(lang, "Reset de Fábrica", "Factory Reset"),
            430.0,
            content,
            cx.listener(|this, _, _, cx| {
                this.modal = ActiveModal::None;
                cx.notify();
            }),
        )
    }

    fn render_delete_profile_modal(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang();
        let name = self.store.active_profile().name.clone();
        let content = div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap_2p5()
                    .child(icon(Icon::AlertTriangle, 18.0, c_rgb(DANGER_TEXT)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_xs()
                            .text_color(c_rgb(TEXT_SECONDARY))
                            .child(format!(
                                "{} \"{name}\"?",
                                tr(
                                    lang,
                                    "Deseja excluir permanentemente o perfil",
                                    "Permanently delete profile",
                                )
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(action_btn(
                        "del-prof-cancel",
                        tr(lang, "Cancelar", "Cancel"),
                        BtnTone::Ghost,
                        cx.listener(|this, _, _, cx| {
                            this.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    ))
                    .child(action_btn_icon(
                        "del-prof-ok",
                        Icon::Trash,
                        tr(lang, "Excluir Perfil", "Delete Profile"),
                        BtnTone::Danger,
                        false,
                        cx.listener(|this, _, _, cx| {
                            if this.store.profiles.len() > 1 {
                                let idx = this.store.active_profile_idx;
                                this.store.profiles.remove(idx);
                                this.store.active_profile_idx =
                                    idx.min(this.store.profiles.len().saturating_sub(1));
                                this.synced_baseline = this.store.active_profile().clone();
                                this.undo_history.clear();
                                this.mark_dirty(SyncScope::All, true);
                                this.push_toast(
                                    tr(this.lang(), "Perfil excluído.", "Profile deleted."),
                                    ToastKind::Info,
                                );
                            }
                            this.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    )),
            )
            .into_any_element();

        modal_shell(
            "confirm-del-profile-modal",
            tr(lang, "Excluir Perfil", "Delete Profile"),
            410.0,
            content,
            cx.listener(|this, _, _, cx| {
                this.modal = ActiveModal::None;
                cx.notify();
            }),
        )
    }

    fn render_delete_macro_modal(
        &mut self,
        macro_idx: usize,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let lang = self.lang();
        let name = self
            .store
            .macros
            .get(macro_idx)
            .map(|m| m.name.clone())
            .unwrap_or_else(|| format!("Macro {}", macro_idx + 1));
        let content = div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap_2p5()
                    .child(icon(Icon::AlertTriangle, 18.0, c_rgb(DANGER_TEXT)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_xs()
                            .text_color(c_rgb(TEXT_SECONDARY))
                            .child(format!(
                                "{} #{num} \"{name}\"?",
                                tr(lang, "Deseja excluir a macro", "Delete macro",),
                                num = macro_idx + 1
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(action_btn(
                        "del-mac-cancel",
                        tr(lang, "Cancelar", "Cancel"),
                        BtnTone::Ghost,
                        cx.listener(|this, _, _, cx| {
                            this.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    ))
                    .child(action_btn_icon(
                        "del-mac-ok",
                        Icon::Trash,
                        tr(lang, "Excluir Macro", "Delete Macro"),
                        BtnTone::Danger,
                        false,
                        cx.listener(move |this, _, _, cx| {
                            this.delete_macro(macro_idx);
                            this.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    )),
            )
            .into_any_element();

        modal_shell(
            "confirm-del-macro-modal",
            tr(lang, "Excluir Macro", "Delete Macro"),
            410.0,
            content,
            cx.listener(|this, _, _, cx| {
                this.modal = ActiveModal::None;
                cx.notify();
            }),
        )
    }

    fn render_device_switcher_modal(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang();
        let active_id = self.active_spec.id.clone();
        let connected_mouse_id = match &self.hid_status {
            HidConnectStatus::Connected(info) => Some(info.spec.id.clone()),
            _ => None,
        };
        let connected_kb = self.kb_state.connected.clone();
        let default_sink_name = self
            .audio_state
            .sinks
            .iter()
            .find(|s| s.is_default)
            .or_else(|| self.audio_state.sinks.first())
            .map(|s| s.name.clone());
        let specs: Vec<DeviceSpec> = self.registry.all_specs().to_vec();
        let active_filter = self.device_switcher_filter;
        let full_devices_path = user_devices_dir().display().to_string();

        let build_group = |kind: DeviceKind, prefix: &'static str, cx: &mut Context<Self>| {
            let group_specs: Vec<DeviceSpec> =
                specs.iter().filter(|s| s.kind == kind).cloned().collect();
            div()
                .flex()
                .flex_col()
                .gap_1()
                .children(group_specs.into_iter().enumerate().map(|(idx, spec)| {
                    let is_active = spec.id == active_id;
                    let is_live = match kind {
                        DeviceKind::Mouse => {
                            connected_mouse_id.as_deref() == Some(spec.id.as_str())
                        }
                        DeviceKind::Keyboard => connected_kb.as_ref().is_some_and(|kb| {
                            spec.usb.iter().any(|u| u.vid == kb.vid && u.pid == kb.pid)
                                || spec.id == "qmk-via-generic"
                        }),
                        DeviceKind::Headset => {
                            self.audio_state.available && !self.audio_state.sinks.is_empty()
                        }
                    };
                    let subtitle = match kind {
                        DeviceKind::Mouse => {
                            let max_hz = spec
                                .capabilities
                                .polling_rates
                                .iter()
                                .copied()
                                .max()
                                .unwrap_or(1000);
                            let dpi_k = spec.capabilities.dpi_max / 1000;
                            match spec.silhouette {
                                DeviceSilhouette::MagnesiumDiamond
                                | DeviceSilhouette::MagnesiumLattice => format!(
                                    "{} · {dpi_k}k · {max_hz} Hz",
                                    tr(lang, "Magnésio", "Magnesium")
                                ),
                                DeviceSilhouette::ErgonomicRight
                                | DeviceSilhouette::ErgonomicLong => {
                                    format!("Ergo · {dpi_k}k · {max_hz} Hz")
                                }
                                _ => format!("{dpi_k}k DPI · {max_hz} Hz"),
                            }
                        }
                        DeviceKind::Keyboard => {
                            if spec.capabilities.has_hall_effect {
                                "Hall-Effect · Rapid Trigger".to_string()
                            } else {
                                "QMK / VIA Raw HID".to_string()
                            }
                        }
                        DeviceKind::Headset => default_sink_name.clone().unwrap_or_else(|| {
                            if cfg!(target_os = "windows") {
                                "Windows Audio".to_string()
                            } else {
                                "PipeWire Audio".to_string()
                            }
                        }),
                    };
                    let spec_for_click = spec.clone();

                    div()
                        .id((prefix, idx))
                        .px_3()
                        .py_2()
                        .rounded_lg()
                        .bg(c_rgb(if is_active { ACCENT_SOFT } else { BG_CONTROL }))
                        .border_1()
                        .border_color(c_rgb(if is_active { ACCENT } else { DIVIDER }))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .cursor_pointer()
                        .hover(move |s| {
                            s.bg(c_rgb(if is_active { ACCENT_SOFT } else { BG_HOVER }))
                                .border_color(c_rgb(if is_active {
                                    ACCENT_HOVER
                                } else {
                                    BORDER_SUBTLE
                                }))
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.select_peripheral_spec(spec_for_click.clone(), cx);
                            this.modal = ActiveModal::None;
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
                                        .size(px(28.))
                                        .flex_shrink_0()
                                        .rounded_md()
                                        .bg(c_rgb(if is_active { BG_APP } else { 0x131823 }))
                                        .border_1()
                                        .border_color(c_rgb(if is_active {
                                            ACCENT
                                        } else {
                                            DIVIDER
                                        }))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(device_silhouette_icon(
                                            &spec,
                                            17.0,
                                            c_rgb(if is_active {
                                                ACCENT_HOVER
                                            } else {
                                                TEXT_SECONDARY
                                            }),
                                        )),
                                )
                                .child(status_dot(if is_live { SUCCESS } else { TEXT_MUTED }))
                                .child(
                                    div()
                                        .min_w_0()
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .text_xs()
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(c_rgb(if is_active {
                                            ACCENT_HOVER
                                        } else {
                                            TEXT_PRIMARY
                                        }))
                                        .child(spec.display_name()),
                                ),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .text_xs()
                                .text_color(c_rgb(TEXT_MUTED))
                                .child(subtitle),
                        )
                }))
        };

        let mice_list = build_group(DeviceKind::Mouse, "dev-sw-mouse", cx);
        let kb_list = build_group(DeviceKind::Keyboard, "dev-sw-kb", cx);
        let audio_list = build_group(DeviceKind::Headset, "dev-sw-aud", cx);

        let audio_heading = if cfg!(target_os = "linux") {
            tr(
                lang,
                "HEADSETS & ÁUDIO (PIPEWIRE)",
                "HEADSETS & AUDIO (PIPEWIRE)",
            )
        } else {
            tr(lang, "HEADSETS & ÁUDIO", "HEADSETS & AUDIO")
        };

        let filter_tabs = [
            (None, tr(lang, "Todos", "All")),
            (Some(DeviceKind::Mouse), tr(lang, "Mouses", "Mice")),
            (
                Some(DeviceKind::Keyboard),
                tr(lang, "Teclados", "Keyboards"),
            ),
            (Some(DeviceKind::Headset), tr(lang, "Áudio", "Audio")),
        ];

        let mut list_body = div()
            .id("dev-sw-scroll")
            .max_h(px(355.))
            .overflow_y_scroll()
            .track_scroll(&self.device_switcher_scroll)
            .pr_2()
            .flex()
            .flex_col()
            .gap_3p5();

        if active_filter.is_none() || active_filter == Some(DeviceKind::Mouse) {
            list_body = list_body.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .child(section_header(tr(lang, "MOUSES", "MICE"), None))
                    .child(mice_list),
            );
        }
        if active_filter.is_none() || active_filter == Some(DeviceKind::Keyboard) {
            list_body = list_body.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .child(section_header(tr(lang, "TECLADOS", "KEYBOARDS"), None))
                    .child(kb_list),
            );
        }
        if active_filter.is_none() || active_filter == Some(DeviceKind::Headset) {
            list_body = list_body.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .child(section_header(audio_heading, None))
                    .child(audio_list),
            );
        }

        let content = div()
            .flex()
            .flex_col()
            .gap_3()
            .min_h_0()
            .child(div().flex().items_center().gap_1p5().children(
                filter_tabs.into_iter().enumerate().map(|(i, (kind, lbl))| {
                    pill_btn(
                        ("dev-sw-tab", i),
                        lbl,
                        active_filter == kind,
                        cx.listener(move |this, _, _, cx| {
                            this.device_switcher_filter = kind;
                            cx.notify();
                        }),
                    )
                }),
            ))
            .child(
                div()
                    .relative()
                    .w_full()
                    .child(list_body)
                    .child(scroll_indicator(&self.device_switcher_scroll)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(with_tooltip(
                        div()
                            .id("dev-sw-dir-hint")
                            .min_w_0()
                            .text_xs()
                            .text_color(c_rgb(TEXT_MUTED))
                            .child(tr(
                                lang,
                                "Modelos extras: devices/*.toml",
                                "Custom models: devices/*.toml",
                            )),
                        full_devices_path,
                    ))
                    .child(action_btn(
                        "dev-sw-close",
                        tr(lang, "Fechar", "Close"),
                        BtnTone::Ghost,
                        cx.listener(|this, _, _, cx| {
                            this.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    )),
            )
            .into_any_element();

        modal_shell(
            "device-switcher-modal",
            tr(
                lang,
                "Selecionar Periférico (Ctrl+K)",
                "Select Peripheral (Ctrl+K)",
            ),
            550.0,
            content,
            cx.listener(|this, _, _, cx| {
                this.modal = ActiveModal::None;
                cx.notify();
            }),
        )
    }

    fn render_udev_help_modal(&mut self, detail: &str, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang();
        let rules_preview = generated_udev_rules();
        let dev_name = self.active_spec.display_name();
        let udev_cmd = "openshark udev-rules | sudo tee /etc/udev/rules.d/99-openshark.rules >/dev/null && sudo udevadm control --reload-rules && sudo udevadm trigger";

        let content = div()
            .flex()
            .flex_col()
            .gap_3()
            .min_h_0()
            .child(
                div()
                    .text_xs()
                    .text_color(c_rgb(WARNING))
                    .child(detail.to_string()),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(c_rgb(TEXT_SECONDARY))
                    .child(format!(
                        "{} {dev_name} {}",
                        tr(
                            lang,
                            "Instale a regra udev (uaccess) para acesso sem root ao",
                            "Install the least-privilege udev rule (uaccess) for rootless access to",
                        ),
                        tr(
                            lang,
                            "e reconecte o cabo ou receptor USB:",
                            "and replug the USB cable or receiver:",
                        )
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
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_xs()
                            .text_color(c_rgb(ACCENT_HOVER))
                            .child("openshark udev-rules | sudo tee /etc/udev/rules.d/99-openshark.rules >/dev/null"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(c_rgb(ACCENT_HOVER))
                            .child("sudo udevadm control --reload-rules && sudo udevadm trigger"),
                    ),
            )
            // Bounded scrollable rules preview — fixes modal vertical clipping at 640px-700px height!
            .child(
                div()
                    .id("udev-rules-scroll")
                    .max_h(px(195.))
                    .overflow_y_scroll()
                    .p_3()
                    .rounded_xl()
                    .bg(c_rgb(BG_APP))
                    .border_1()
                    .border_color(c_rgb(DIVIDER))
                    .text_xs()
                    .text_color(c_rgb(TEXT_MUTED))
                    .child(rules_preview.trim().to_string()),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(action_btn_icon(
                        "udev-copy-cmd",
                        Icon::Copy,
                        tr(lang, "Copiar Comando", "Copy Command"),
                        BtnTone::Neutral,
                        false,
                        cx.listener(move |this, _, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(udev_cmd.to_string()));
                            this.push_toast(
                                tr(
                                    this.lang(),
                                    "Comando udev copiado para a área de transferência.",
                                    "udev command copied to clipboard.",
                                ),
                                ToastKind::Success,
                            );
                            cx.notify();
                        }),
                    ))
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(action_btn_icon(
                                "udev-retry",
                                Icon::Refresh,
                                tr(lang, "Reconectar", "Retry"),
                                BtnTone::Primary,
                                false,
                                cx.listener(|this, _, _, cx| {
                                    this.request_connect(true);
                                    this.modal = ActiveModal::None;
                                    cx.notify();
                                }),
                            ))
                            .child(action_btn(
                                "udev-close",
                                tr(lang, "Fechar", "Close"),
                                BtnTone::Ghost,
                                cx.listener(|this, _, _, cx| {
                                    this.modal = ActiveModal::None;
                                    cx.notify();
                                }),
                            )),
                    ),
            )
            .into_any_element();

        modal_shell(
            "udev-help-modal",
            tr(
                lang,
                "Permissão USB / Regras udev",
                "USB Permission / udev Rules",
            ),
            590.0,
            content,
            cx.listener(|this, _, _, cx| {
                this.modal = ActiveModal::None;
                cx.notify();
            }),
        )
    }

    fn render_diagnostics_modal(
        &mut self,
        report: &str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let lang = self.lang();
        let report_for_copy = report.to_string();

        let content = div()
            .flex()
            .flex_col()
            .gap_3p5()
            .min_h_0()
            .child(div().text_xs().text_color(c_rgb(TEXT_SECONDARY)).child(tr(
                lang,
                "Informações de sistema, caminhos de configuração e interfaces USB/HID detectadas:",
                "System summary, configuration paths, and detected USB/HID interfaces:",
            )))
            .child(
                div()
                    .relative()
                    .w_full()
                    .rounded_xl()
                    .bg(c_rgb(BG_APP))
                    .border_1()
                    .border_color(c_rgb(DIVIDER))
                    .child(
                        div()
                            .id("diag-report-scroll")
                            .max_h(px(330.))
                            .overflow_y_scroll()
                            .track_scroll(&self.diagnostics_scroll)
                            .p_3p5()
                            .pr_5()
                            .text_xs()
                            .text_color(c_rgb(TEXT_PRIMARY))
                            .child(report.to_string()),
                    )
                    .child(scroll_indicator(&self.diagnostics_scroll)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(action_btn_icon(
                        "diag-copy",
                        Icon::Copy,
                        tr(lang, "Copiar Relatório", "Copy Report"),
                        BtnTone::Primary,
                        false,
                        cx.listener(move |this, _, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(
                                report_for_copy.clone(),
                            ));
                            this.push_toast(
                                tr(
                                    this.lang(),
                                    "Diagnóstico copiado para a área de transferência.",
                                    "Diagnostics copied to clipboard.",
                                ),
                                ToastKind::Success,
                            );
                            cx.notify();
                        }),
                    ))
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(action_btn_icon(
                                "diag-rescan",
                                Icon::Refresh,
                                tr(lang, "Reescanear", "Rescan"),
                                BtnTone::Neutral,
                                false,
                                cx.listener(|this, _, _, cx| {
                                    this.open_diagnostics_modal(cx);
                                }),
                            ))
                            .child(action_btn(
                                "diag-close",
                                tr(lang, "Fechar", "Close"),
                                BtnTone::Ghost,
                                cx.listener(|this, _, _, cx| {
                                    this.modal = ActiveModal::None;
                                    cx.notify();
                                }),
                            )),
                    ),
            )
            .into_any_element();

        modal_shell(
            "diagnostics-modal",
            tr(
                lang,
                "Diagnóstico HID & Sistema",
                "HID & System Diagnostics",
            ),
            610.0,
            content,
            cx.listener(|this, _, _, cx| {
                this.modal = ActiveModal::None;
                cx.notify();
            }),
        )
    }
}
