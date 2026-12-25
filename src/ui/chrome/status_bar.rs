use gpui::{IntoElement, div, prelude::*, px};

use crate::core::spec::{DeviceKind, DriverFamily};
use crate::hid::HidConnectStatus;
use crate::model::i18n::tr;
use crate::ui::app::OpenSharkApp;
use crate::ui::components::button::status_dot;
use crate::ui::theme::{
    ACCENT_HOVER, BG_STAGE, DIVIDER, SUCCESS, TEXT_MUTED, TEXT_SECONDARY, WARNING, c_rgb,
};

impl OpenSharkApp {
    pub(crate) fn render_footer(&self) -> impl IntoElement {
        let lang = self.lang();
        let active_mouse_live = match self.active_spec.kind {
            DeviceKind::Mouse if self.active_spec.driver == DriverFamily::CompXHid => {
                self.compx_status.is_some()
            }
            DeviceKind::Mouse => matches!(
                &self.hid_status,
                HidConnectStatus::Connected(info) if info.spec.id == self.active_spec.id
            ),
            _ => false,
        };

        let (dot_col, msg, fg) = if self.hid_busy {
            (
                ACCENT_HOVER,
                format!(
                    "{} {}…",
                    tr(lang, "Comunicando com", "Communicating with"),
                    self.active_spec.display_name()
                ),
                ACCENT_HOVER,
            )
        } else if self.dirty.any() && self.active_spec.kind == DeviceKind::Mouse {
            (
                WARNING,
                tr(
                    lang,
                    "Alterações pendentes — pressione Ctrl+S ou clique em Aplicar",
                    "Pending changes — press Ctrl+S or click Apply",
                )
                .to_string(),
                TEXT_SECONDARY,
            )
        } else if active_mouse_live {
            (
                SUCCESS,
                format!(
                    "{} {} · Ctrl+K {}",
                    tr(lang, "Sincronizado com", "Synced with"),
                    self.active_spec.display_name(),
                    tr(lang, "periféricos", "peripherals"),
                ),
                TEXT_MUTED,
            )
        } else {
            (
                TEXT_MUTED,
                format!(
                    "{}: {} · Ctrl+K {}",
                    tr(lang, "Modo preview", "Preview mode"),
                    self.active_spec.display_name(),
                    tr(lang, "periféricos", "peripherals"),
                ),
                TEXT_MUTED,
            )
        };

        let fw_hint = match self.active_spec.kind {
            DeviceKind::Headset => {
                if cfg!(target_os = "linux") {
                    "PipeWire".to_string()
                } else {
                    "Windows Audio".to_string()
                }
            }
            DeviceKind::Keyboard => self
                .kb_state
                .connected
                .as_ref()
                .map(|i| format!("VIA v{}", i.protocol_version))
                .unwrap_or_else(|| self.active_spec.display_name()),
            DeviceKind::Mouse if self.active_spec.driver == DriverFamily::CompXHid => {
                "CompX HID".to_string()
            }
            DeviceKind::Mouse => match &self.hid_status {
                HidConnectStatus::Connected(info) => info
                    .firmware_version
                    .as_deref()
                    .map(|v| format!("FW v{v} · {:04X}:{:04X}", info.vid, info.pid))
                    .unwrap_or_else(|| format!("{:04X}:{:04X}", info.vid, info.pid)),
                _ => format!("OpenShark v{}", env!("CARGO_PKG_VERSION")),
            },
        };

        div()
            .w_full()
            .h(px(26.))
            .px_4()
            .flex()
            .items_center()
            .justify_between()
            .bg(c_rgb(BG_STAGE))
            .border_t_1()
            .border_color(c_rgb(DIVIDER))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(status_dot(dot_col))
                    .child(div().text_xs().text_color(c_rgb(fg)).child(msg)),
            )
            .child(div().text_xs().text_color(c_rgb(TEXT_MUTED)).child(fw_hint))
    }
}
