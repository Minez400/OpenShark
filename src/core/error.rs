use thiserror::Error;

use crate::core::spec::DeviceKind;
use crate::model::i18n::{Language, tr};
use crate::model::x6_state::ConnectionMode;

/// Structured domain error type replacing untyped `String` errors across HID, drivers, and storage.
#[derive(Debug, Clone, Error, PartialEq, Eq)]
pub enum OpenSharkError {
    #[error("HID initialization failed: {0}")]
    HidInit(String),

    #[error("Permission denied opening {device_hint} ({mode:?})")]
    PermissionDenied {
        mode: ConnectionMode,
        device_hint: String,
    },

    #[error("No supported {0:?} device connected")]
    DeviceNotFound(DeviceKind),

    #[error("Communication timeout: {context}")]
    Timeout { context: String },

    #[error("Checksum mismatch from {device}")]
    ProtocolChecksum { device: &'static str },

    #[error("Firmware rejected command 0x{opcode:02X}")]
    UnsupportedCommand { opcode: u8 },

    #[error("I/O error: {0}")]
    Io(String),

    #[error("Parse error: {0}")]
    Parse(String),

    #[error("{0}")]
    Validation(String),
}

impl OpenSharkError {
    /// Returns a clean, user-facing localized message suitable for UI toasts and banners.
    pub fn localized(&self, lang: Language) -> String {
        match self {
            OpenSharkError::HidInit(detail) => format!(
                "{}: {detail}",
                tr(
                    lang,
                    "Falha ao inicializar USB HID",
                    "Failed to initialize USB HID"
                )
            ),
            OpenSharkError::PermissionDenied { device_hint, .. } => format!(
                "{}: {device_hint}",
                tr(
                    lang,
                    "Sem permissão USB (instale a regra udev)",
                    "USB permission denied (install udev rule)",
                )
            ),
            OpenSharkError::DeviceNotFound(DeviceKind::Mouse) => tr(
                lang,
                "Nenhum mouse compatível conectado.",
                "No supported mouse connected.",
            )
            .to_string(),
            OpenSharkError::DeviceNotFound(DeviceKind::Keyboard) => tr(
                lang,
                "Nenhum teclado QMK/VIA conectado.",
                "No QMK/VIA keyboard connected.",
            )
            .to_string(),
            OpenSharkError::DeviceNotFound(DeviceKind::Headset) => tr(
                lang,
                "Nenhum dispositivo de áudio disponível.",
                "No audio device available.",
            )
            .to_string(),
            OpenSharkError::Timeout { context } => format!(
                "{} ({context})",
                tr(
                    lang,
                    "Tempo esgotado na comunicação com o periférico",
                    "Timed out waiting for peripheral response",
                )
            ),
            OpenSharkError::ProtocolChecksum { device } => format!(
                "{} ({device}).",
                tr(
                    lang,
                    "Erro de checksum na resposta do dispositivo",
                    "Checksum mismatch in device response",
                )
            ),
            OpenSharkError::UnsupportedCommand { opcode } => format!(
                "{} (0x{opcode:02X}).",
                tr(
                    lang,
                    "Comando não suportado pelo firmware",
                    "Command not supported by firmware",
                )
            ),
            OpenSharkError::Io(detail) => format!(
                "{}: {detail}",
                tr(lang, "Erro de leitura/gravação", "I/O error")
            ),
            OpenSharkError::Parse(detail) => {
                format!("{}: {detail}", tr(lang, "Dados inválidos", "Invalid data"))
            }
            OpenSharkError::Validation(msg) => msg.clone(),
        }
    }
}

impl From<OpenSharkError> for String {
    fn from(err: OpenSharkError) -> Self {
        err.to_string()
    }
}

impl From<String> for OpenSharkError {
    fn from(value: String) -> Self {
        OpenSharkError::Io(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn localizes_all_variants_in_portuguese_and_english() {
        let cases = [
            OpenSharkError::HidInit("err".into()),
            OpenSharkError::PermissionDenied {
                mode: ConnectionMode::WiredUsb,
                device_hint: "/dev/hidraw0".into(),
            },
            OpenSharkError::DeviceNotFound(DeviceKind::Mouse),
            OpenSharkError::DeviceNotFound(DeviceKind::Keyboard),
            OpenSharkError::DeviceNotFound(DeviceKind::Headset),
            OpenSharkError::Timeout {
                context: "report 0x04".into(),
            },
            OpenSharkError::ProtocolChecksum { device: "CompX" },
            OpenSharkError::UnsupportedCommand { opcode: 0x07 },
            OpenSharkError::Io("broken pipe".into()),
            OpenSharkError::Parse("bad json".into()),
            OpenSharkError::Validation("invalid".into()),
        ];

        for err in cases {
            let pt = err.localized(Language::PtBr);
            let en = err.localized(Language::En);
            assert!(!pt.is_empty());
            assert!(!en.is_empty());
        }

        assert!(
            OpenSharkError::DeviceNotFound(DeviceKind::Keyboard)
                .localized(Language::PtBr)
                .contains("Nenhum teclado")
        );
        assert!(
            OpenSharkError::DeviceNotFound(DeviceKind::Keyboard)
                .localized(Language::En)
                .contains("No QMK/VIA keyboard")
        );
    }
}
