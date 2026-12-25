use serde::{Deserialize, Serialize};

use crate::model::i18n::Language;

/// Raw 3-byte button action tuple sent/received in HID Report 0x08.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionWire {
    pub type_id: u8,
    pub code1: u8,
    pub code2: u8,
}

impl ActionWire {
    pub const fn new(type_id: u8, code1: u8, code2: u8) -> Self {
        Self {
            type_id,
            code1,
            code2,
        }
    }

    pub const fn simple(type_id: u8) -> Self {
        Self {
            type_id,
            code1: 0,
            code2: 0,
        }
    }
}

/// Modifier bitflags used in `Shortcut` (`type_id = 17`, `code1`).
pub const MOD_CTRL: u8 = 0x01;
pub const MOD_SHIFT: u8 = 0x02;
pub const MOD_ALT: u8 = 0x04;
pub const MOD_WIN: u8 = 0x08;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ButtonAction {
    Disabled,
    LeftClick,
    RightClick,
    MiddleClick,
    Backward,
    Forward,
    DoubleClick,
    FireButton,
    ScrollUp,
    ScrollDown,
    TiltLeft,
    TiltRight,
    DpiCycle,
    DpiUp,
    DpiDown,
    EasyAim { stage: u8 },
    Shortcut { modifiers: u8, key_usage: u8 },
    Macro { slot: u8 },
    MediaPlayer,
    PreviousTrack,
    NextTrack,
    PlayPause,
    MediaStop,
    Mute,
    VolumeUp,
    VolumeDown,
    Calculator,
    Email,
    BrowserFavorites,
    BrowserForward,
    BrowserBackward,
    BrowserStop,
    MyComputer,
    BrowserRefresh,
    BrowserHome,
    BrowserSearch,
    PollingRateCycle,
    LedLoop,
    ProfileCycle,
    ProfileUp,
    ProfileDown,
    ModeKey,
    Raw(ActionWire),
}

impl ButtonAction {
    pub fn to_wire(&self) -> ActionWire {
        match *self {
            ButtonAction::Disabled => ActionWire::simple(1),
            ButtonAction::LeftClick => ActionWire::simple(2),
            ButtonAction::RightClick => ActionWire::simple(3),
            ButtonAction::MiddleClick => ActionWire::simple(4),
            ButtonAction::Backward => ActionWire::simple(5),
            ButtonAction::Forward => ActionWire::simple(6),
            ButtonAction::DoubleClick => ActionWire::simple(7),
            ButtonAction::FireButton => ActionWire::simple(8),
            ButtonAction::ScrollUp => ActionWire::simple(9),
            ButtonAction::ScrollDown => ActionWire::simple(10),
            ButtonAction::TiltLeft => ActionWire::simple(11),
            ButtonAction::TiltRight => ActionWire::simple(12),
            ButtonAction::DpiCycle => ActionWire::simple(13),
            ButtonAction::DpiUp => ActionWire::simple(14),
            ButtonAction::DpiDown => ActionWire::simple(15),
            ButtonAction::EasyAim { stage } => ActionWire::new(16, 0, stage),
            ButtonAction::Shortcut {
                modifiers,
                key_usage,
            } => ActionWire::new(17, modifiers, key_usage),
            ButtonAction::Macro { slot } => ActionWire::new(18, 0, slot),
            ButtonAction::MediaPlayer => ActionWire::simple(21),
            ButtonAction::PreviousTrack => ActionWire::simple(22),
            ButtonAction::NextTrack => ActionWire::simple(23),
            ButtonAction::PlayPause => ActionWire::simple(24),
            ButtonAction::MediaStop => ActionWire::simple(25),
            ButtonAction::Mute => ActionWire::simple(26),
            ButtonAction::VolumeUp => ActionWire::simple(27),
            ButtonAction::VolumeDown => ActionWire::simple(28),
            ButtonAction::Calculator => ActionWire::simple(29),
            ButtonAction::Email => ActionWire::simple(30),
            ButtonAction::BrowserFavorites => ActionWire::new(17, MOD_CTRL | MOD_SHIFT, 18),
            ButtonAction::BrowserForward => ActionWire::simple(32),
            ButtonAction::BrowserBackward => ActionWire::simple(33),
            ButtonAction::BrowserStop => ActionWire::simple(34),
            ButtonAction::MyComputer => ActionWire::simple(35),
            ButtonAction::BrowserRefresh => ActionWire::simple(36),
            ButtonAction::BrowserHome => ActionWire::simple(37),
            ButtonAction::BrowserSearch => ActionWire::simple(38),
            ButtonAction::PollingRateCycle => ActionWire::simple(43),
            ButtonAction::LedLoop => ActionWire::new(41, 0, 3),
            ButtonAction::ProfileCycle => ActionWire::simple(52),
            ButtonAction::ProfileUp => ActionWire::simple(53),
            ButtonAction::ProfileDown => ActionWire::simple(54),
            ButtonAction::ModeKey => ActionWire::simple(60),
            ButtonAction::Raw(w) => w,
        }
    }

    pub fn from_wire(w: ActionWire) -> Self {
        match w.type_id {
            0 | 1 => ButtonAction::Disabled,
            2 => ButtonAction::LeftClick,
            3 => ButtonAction::RightClick,
            4 => ButtonAction::MiddleClick,
            5 => ButtonAction::Backward,
            6 => ButtonAction::Forward,
            7 => ButtonAction::DoubleClick,
            8 => ButtonAction::FireButton,
            9 => ButtonAction::ScrollUp,
            10 => ButtonAction::ScrollDown,
            11 => ButtonAction::TiltLeft,
            12 => ButtonAction::TiltRight,
            13 => ButtonAction::DpiCycle,
            14 => ButtonAction::DpiUp,
            15 => ButtonAction::DpiDown,
            16 => ButtonAction::EasyAim {
                stage: if w.code2 == 0 { 3 } else { w.code2 },
            },
            17 => ButtonAction::Shortcut {
                modifiers: w.code1,
                key_usage: w.code2,
            },
            18 => ButtonAction::Macro {
                slot: w.code2.max(1),
            },
            21 => ButtonAction::MediaPlayer,
            22 => ButtonAction::PreviousTrack,
            23 => ButtonAction::NextTrack,
            24 => ButtonAction::PlayPause,
            25 => ButtonAction::MediaStop,
            26 => ButtonAction::Mute,
            27 => ButtonAction::VolumeUp,
            28 => ButtonAction::VolumeDown,
            29 => ButtonAction::Calculator,
            30 => ButtonAction::Email,
            31 => ButtonAction::BrowserFavorites,
            32 => ButtonAction::BrowserForward,
            33 => ButtonAction::BrowserBackward,
            34 => ButtonAction::BrowserStop,
            35 => ButtonAction::MyComputer,
            36 => ButtonAction::BrowserRefresh,
            37 => ButtonAction::BrowserHome,
            38 => ButtonAction::BrowserSearch,
            40 | 43 => ButtonAction::PollingRateCycle,
            41 => ButtonAction::LedLoop,
            52 => ButtonAction::ProfileCycle,
            53 => ButtonAction::ProfileUp,
            54 => ButtonAction::ProfileDown,
            60 => ButtonAction::ModeKey,
            _ => ButtonAction::Raw(w),
        }
    }

    pub fn label(&self, lang: Language) -> String {
        match self {
            ButtonAction::Disabled => match lang {
                Language::PtBr => "Desativado".into(),
                Language::En => "Button Off".into(),
            },
            ButtonAction::LeftClick => match lang {
                Language::PtBr => "Clique Esquerdo".into(),
                Language::En => "Left Click".into(),
            },
            ButtonAction::RightClick => match lang {
                Language::PtBr => "Clique Direito".into(),
                Language::En => "Right Click".into(),
            },
            ButtonAction::MiddleClick => match lang {
                Language::PtBr => "Botão do Meio".into(),
                Language::En => "Middle Button".into(),
            },
            ButtonAction::Backward => match lang {
                Language::PtBr => "Voltar".into(),
                Language::En => "Backward".into(),
            },
            ButtonAction::Forward => match lang {
                Language::PtBr => "Avançar".into(),
                Language::En => "Forward".into(),
            },
            ButtonAction::DoubleClick => match lang {
                Language::PtBr => "Clique Duplo".into(),
                Language::En => "Double Click".into(),
            },
            ButtonAction::FireButton => match lang {
                Language::PtBr => "Botão de Disparo".into(),
                Language::En => "Fire Button".into(),
            },
            ButtonAction::ScrollUp => match lang {
                Language::PtBr => "Rolar para Cima".into(),
                Language::En => "Scroll Up".into(),
            },
            ButtonAction::ScrollDown => match lang {
                Language::PtBr => "Rolar para Baixo".into(),
                Language::En => "Scroll Down".into(),
            },
            ButtonAction::TiltLeft => match lang {
                Language::PtBr => "Rolar p/ Esquerda".into(),
                Language::En => "Scroll to Left".into(),
            },
            ButtonAction::TiltRight => match lang {
                Language::PtBr => "Rolar p/ Direita".into(),
                Language::En => "Scroll to Right".into(),
            },
            ButtonAction::DpiCycle => match lang {
                Language::PtBr => "Ciclo de DPI".into(),
                Language::En => "DPI Cycle".into(),
            },
            ButtonAction::DpiUp => "DPI +".into(),
            ButtonAction::DpiDown => "DPI -".into(),
            ButtonAction::EasyAim { stage } => match lang {
                Language::PtBr => format!("Mira Rápida (DPI {stage})"),
                Language::En => format!("Easy Aim (DPI {stage})"),
            },
            ButtonAction::Shortcut {
                modifiers,
                key_usage,
            } => format_shortcut(*modifiers, *key_usage),
            ButtonAction::Macro { slot } => format!("Macro #{slot}"),
            ButtonAction::MediaPlayer => match lang {
                Language::PtBr => "Reprodutor de Mídia".into(),
                Language::En => "Media Player".into(),
            },
            ButtonAction::PreviousTrack => match lang {
                Language::PtBr => "Faixa Anterior".into(),
                Language::En => "Previous Track".into(),
            },
            ButtonAction::NextTrack => match lang {
                Language::PtBr => "Próxima Faixa".into(),
                Language::En => "Next Track".into(),
            },
            ButtonAction::PlayPause => "Play / Pause".into(),
            ButtonAction::MediaStop => match lang {
                Language::PtBr => "Parar Mídia".into(),
                Language::En => "Media Stop".into(),
            },
            ButtonAction::Mute => match lang {
                Language::PtBr => "Mudo".into(),
                Language::En => "Mute".into(),
            },
            ButtonAction::VolumeUp => "Volume +".into(),
            ButtonAction::VolumeDown => "Volume -".into(),
            ButtonAction::Calculator => match lang {
                Language::PtBr => "Calculadora".into(),
                Language::En => "Calculator".into(),
            },
            ButtonAction::Email => "E-mail".into(),
            ButtonAction::BrowserFavorites => match lang {
                Language::PtBr => "Favoritos do Navegador".into(),
                Language::En => "Browser Favorites".into(),
            },
            ButtonAction::BrowserForward => match lang {
                Language::PtBr => "Navegador: Avançar".into(),
                Language::En => "Browser Forward".into(),
            },
            ButtonAction::BrowserBackward => match lang {
                Language::PtBr => "Navegador: Voltar".into(),
                Language::En => "Browser Backward".into(),
            },
            ButtonAction::BrowserStop => match lang {
                Language::PtBr => "Navegador: Parar".into(),
                Language::En => "Browser Stop".into(),
            },
            ButtonAction::MyComputer => match lang {
                Language::PtBr => "Arquivos / PC".into(),
                Language::En => "My Computer".into(),
            },
            ButtonAction::BrowserRefresh => match lang {
                Language::PtBr => "Atualizar Página".into(),
                Language::En => "Browser Refresh".into(),
            },
            ButtonAction::BrowserHome => match lang {
                Language::PtBr => "Página Inicial".into(),
                Language::En => "Browser Home".into(),
            },
            ButtonAction::BrowserSearch => match lang {
                Language::PtBr => "Pesquisar".into(),
                Language::En => "Browser Search".into(),
            },
            ButtonAction::PollingRateCycle => match lang {
                Language::PtBr => "Ciclo Polling Rate".into(),
                Language::En => "Polling Rate Cycle".into(),
            },
            ButtonAction::LedLoop => match lang {
                Language::PtBr => "Ciclo de LED".into(),
                Language::En => "LED Loop".into(),
            },
            ButtonAction::ProfileCycle => match lang {
                Language::PtBr => "Ciclo de Perfil".into(),
                Language::En => "Profile Cycle".into(),
            },
            ButtonAction::ProfileUp => match lang {
                Language::PtBr => "Perfil +".into(),
                Language::En => "Profile +".into(),
            },
            ButtonAction::ProfileDown => match lang {
                Language::PtBr => "Perfil -".into(),
                Language::En => "Profile -".into(),
            },
            ButtonAction::ModeKey => "Mode / Fn".into(),
            ButtonAction::Raw(w) => format!("Raw(0x{:02X}, {}, {})", w.type_id, w.code1, w.code2),
        }
    }
}

pub fn format_shortcut(modifiers: u8, key_usage: u8) -> String {
    let mut parts = Vec::new();
    if modifiers & MOD_CTRL != 0 {
        parts.push("Ctrl");
    }
    if modifiers & MOD_SHIFT != 0 {
        parts.push("Shift");
    }
    if modifiers & MOD_ALT != 0 {
        parts.push("Alt");
    }
    if modifiers & MOD_WIN != 0 {
        parts.push("Super");
    }
    if key_usage != 0 {
        parts.push(hid_usage_label(key_usage));
    }
    if parts.is_empty() {
        "Atalho Vazio".to_string()
    } else {
        parts.join(" + ")
    }
}

/// Common desktop/OS shortcut presets for mouse button assignment.
pub fn preset_shortcuts(lang: Language) -> Vec<(&'static str, u8, u8)> {
    match lang {
        Language::PtBr => vec![
            ("Recortar (Ctrl+X)", MOD_CTRL, 27),
            ("Copiar (Ctrl+C)", MOD_CTRL, 6),
            ("Colar (Ctrl+V)", MOD_CTRL, 25),
            ("Desfazer (Ctrl+Z)", MOD_CTRL, 29),
            ("Refazer (Ctrl+Y)", MOD_CTRL, 28),
            ("Selecionar Tudo (Ctrl+A)", MOD_CTRL, 4),
            ("Abrir (Ctrl+O)", MOD_CTRL, 18),
            ("Salvar (Ctrl+S)", MOD_CTRL, 22),
            ("Buscar (Ctrl+F)", MOD_CTRL, 9),
            ("Imprimir (Ctrl+P)", MOD_CTRL, 19),
            ("Fechar Janela (Alt+F4)", MOD_ALT, 61),
            ("Alternar Janelas (Alt+Tab)", MOD_ALT, 43),
            ("Mostrar Área de Trabalho (Super+D)", MOD_WIN, 7),
            ("Executar (Super+R)", MOD_WIN, 21),
            ("Bloquear Tela (Super+L)", MOD_WIN, 15),
            ("Captura de Tela (Super+Shift+S)", MOD_WIN | MOD_SHIFT, 22),
        ],
        Language::En => vec![
            ("Cut (Ctrl+X)", MOD_CTRL, 27),
            ("Copy (Ctrl+C)", MOD_CTRL, 6),
            ("Paste (Ctrl+V)", MOD_CTRL, 25),
            ("Undo (Ctrl+Z)", MOD_CTRL, 29),
            ("Redo (Ctrl+Y)", MOD_CTRL, 28),
            ("Select All (Ctrl+A)", MOD_CTRL, 4),
            ("Open (Ctrl+O)", MOD_CTRL, 18),
            ("Save (Ctrl+S)", MOD_CTRL, 22),
            ("Find (Ctrl+F)", MOD_CTRL, 9),
            ("Print (Ctrl+P)", MOD_CTRL, 19),
            ("Close Window (Alt+F4)", MOD_ALT, 61),
            ("Swap Windows (Alt+Tab)", MOD_ALT, 43),
            ("Show Desktop (Super+D)", MOD_WIN, 7),
            ("Run Command (Super+R)", MOD_WIN, 21),
            ("Lock PC (Super+L)", MOD_WIN, 15),
            ("Screen Capture (Super+Shift+S)", MOD_WIN | MOD_SHIFT, 22),
        ],
    }
}

/// Complete list of standard USB HID keyboard usages (`Usage Page 0x07`).
pub const HID_KEY_TABLE: &[(u8, &str)] = &[
    (0x04, "A"),
    (0x05, "B"),
    (0x06, "C"),
    (0x07, "D"),
    (0x08, "E"),
    (0x09, "F"),
    (0x0A, "G"),
    (0x0B, "H"),
    (0x0C, "I"),
    (0x0D, "J"),
    (0x0E, "K"),
    (0x0F, "L"),
    (0x10, "M"),
    (0x11, "N"),
    (0x12, "O"),
    (0x13, "P"),
    (0x14, "Q"),
    (0x15, "R"),
    (0x16, "S"),
    (0x17, "T"),
    (0x18, "U"),
    (0x19, "V"),
    (0x1A, "W"),
    (0x1B, "X"),
    (0x1C, "Y"),
    (0x1D, "Z"),
    (0x1E, "1"),
    (0x1F, "2"),
    (0x20, "3"),
    (0x21, "4"),
    (0x22, "5"),
    (0x23, "6"),
    (0x24, "7"),
    (0x25, "8"),
    (0x26, "9"),
    (0x27, "0"),
    (0x28, "Enter"),
    (0x29, "Esc"),
    (0x2A, "Backspace"),
    (0x2B, "Tab"),
    (0x2C, "Space"),
    (0x2D, "-"),
    (0x2E, "="),
    (0x2F, "["),
    (0x30, "]"),
    (0x31, "\\"),
    (0x33, ";"),
    (0x34, "'"),
    (0x35, "`"),
    (0x36, ","),
    (0x37, "."),
    (0x38, "/"),
    (0x39, "CapsLock"),
    (0x3A, "F1"),
    (0x3B, "F2"),
    (0x3C, "F3"),
    (0x3D, "F4"),
    (0x3E, "F5"),
    (0x3F, "F6"),
    (0x40, "F7"),
    (0x41, "F8"),
    (0x42, "F9"),
    (0x43, "F10"),
    (0x44, "F11"),
    (0x45, "F12"),
    (0x46, "PrintScr"),
    (0x47, "ScrollLock"),
    (0x48, "Pause"),
    (0x49, "Insert"),
    (0x4A, "Home"),
    (0x4B, "PageUp"),
    (0x4C, "Delete"),
    (0x4D, "End"),
    (0x4E, "PageDown"),
    (0x4F, "Right"),
    (0x50, "Left"),
    (0x51, "Down"),
    (0x52, "Up"),
    (0x53, "NumLock"),
    (0x54, "Num /"),
    (0x55, "Num *"),
    (0x56, "Num -"),
    (0x57, "Num +"),
    (0x58, "Num Enter"),
    (0x59, "Num 1"),
    (0x5A, "Num 2"),
    (0x5B, "Num 3"),
    (0x5C, "Num 4"),
    (0x5D, "Num 5"),
    (0x5E, "Num 6"),
    (0x5F, "Num 7"),
    (0x60, "Num 8"),
    (0x61, "Num 9"),
    (0x62, "Num 0"),
    (0x63, "Num ."),
    (0x65, "Menu/App"),
    (0xE0, "LCtrl"),
    (0xE1, "LShift"),
    (0xE2, "LAlt"),
    (0xE3, "LSuper"),
    (0xE4, "RCtrl"),
    (0xE5, "RShift"),
    (0xE6, "RAlt"),
    (0xE7, "RSuper"),
];

pub fn hid_usage_label(usage: u8) -> &'static str {
    HID_KEY_TABLE
        .iter()
        .find(|(u, _)| *u == usage)
        .map(|(_, label)| *label)
        .unwrap_or("Key")
}

/// Maps a GPUI key string (lowercase key name from `gpui::Keystroke::key`) to a USB HID Usage ID.
pub fn gpui_key_to_hid_usage(key: &str) -> Option<u8> {
    let k = key.to_ascii_lowercase();
    let code = match k.as_str() {
        "a" => 0x04,
        "b" => 0x05,
        "c" => 0x06,
        "d" => 0x07,
        "e" => 0x08,
        "f" => 0x09,
        "g" => 0x0A,
        "h" => 0x0B,
        "i" => 0x0C,
        "j" => 0x0D,
        "k" => 0x0E,
        "l" => 0x0F,
        "m" => 0x10,
        "n" => 0x11,
        "o" => 0x12,
        "p" => 0x13,
        "q" => 0x14,
        "r" => 0x15,
        "s" => 0x16,
        "t" => 0x17,
        "u" => 0x18,
        "v" => 0x19,
        "w" => 0x1A,
        "x" => 0x1B,
        "y" => 0x1C,
        "z" => 0x1D,
        "1" | "!" => 0x1E,
        "2" | "@" => 0x1F,
        "3" | "#" => 0x20,
        "4" | "$" => 0x21,
        "5" | "%" => 0x22,
        "6" | "^" => 0x23,
        "7" | "&" => 0x24,
        "8" | "*" => 0x25,
        "9" | "(" => 0x26,
        "0" | ")" => 0x27,
        "enter" | "return" | "kp_enter" => 0x28,
        "escape" | "esc" => 0x29,
        "backspace" => 0x2A,
        "tab" => 0x2B,
        "space" | " " => 0x2C,
        "-" | "_" => 0x2D,
        "=" | "+" => 0x2E,
        "[" | "{" => 0x2F,
        "]" | "}" => 0x30,
        "\\" | "|" => 0x31,
        ";" | ":" => 0x33,
        "'" | "\"" => 0x34,
        "`" | "~" => 0x35,
        "," | "<" => 0x36,
        "." | ">" => 0x37,
        "/" | "?" => 0x38,
        "capslock" | "caps_lock" => 0x39,
        "f1" => 0x3A,
        "f2" => 0x3B,
        "f3" => 0x3C,
        "f4" => 0x3D,
        "f5" => 0x3E,
        "f6" => 0x3F,
        "f7" => 0x40,
        "f8" => 0x41,
        "f9" => 0x42,
        "f10" => 0x43,
        "f11" => 0x44,
        "f12" => 0x45,
        "printscreen" | "print" => 0x46,
        "scrolllock" | "scroll_lock" => 0x47,
        "pause" => 0x48,
        "insert" => 0x49,
        "home" => 0x4A,
        "pageup" | "page_up" => 0x4B,
        "delete" => 0x4C,
        "end" => 0x4D,
        "pagedown" | "page_down" => 0x4E,
        "right" => 0x4F,
        "left" => 0x50,
        "down" => 0x51,
        "up" => 0x52,
        "numlock" | "num_lock" => 0x53,
        "control" | "ctrl" | "lctrl" => 0xE0,
        "shift" | "lshift" => 0xE1,
        "alt" | "lalt" => 0xE2,
        "super" | "meta" | "win" | "platform" => 0xE3,
        _ => return None,
    };
    Some(code)
}
