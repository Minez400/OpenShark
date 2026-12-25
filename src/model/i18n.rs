use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Language {
    #[default]
    PtBr,
    En,
}

impl Language {
    pub fn toggle(self) -> Self {
        match self {
            Language::PtBr => Language::En,
            Language::En => Language::PtBr,
        }
    }
}

pub fn tr(lang: Language, pt: &'static str, en: &'static str) -> &'static str {
    match lang {
        Language::PtBr => pt,
        Language::En => en,
    }
}
