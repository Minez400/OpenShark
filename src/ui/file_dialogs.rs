use gpui::{Context, PathPromptOptions, SharedString, Window};

use crate::core::paths::user_home_dir;
use crate::model::i18n::tr;
use crate::model::x6_state::{MacroDef, X6_MAX_MACROS, X6Profile, export_json, import_json};
use crate::ui::app::{ActiveModal, OpenSharkApp, SyncScope, TextPromptKind};
use crate::ui::components::text_input::{InputFilter, TextInputState};

impl OpenSharkApp {
    pub fn open_text_prompt(
        &mut self,
        kind: TextPromptKind,
        initial: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.modal = ActiveModal::TextPrompt {
            kind,
            input: TextInputState::new_selected(initial, 32, InputFilter::Text),
        };
        window.focus(&self.app_focus, cx);
        cx.notify();
    }

    pub fn submit_text_prompt(&mut self) {
        let ActiveModal::TextPrompt { kind, input } = self.modal.clone() else {
            return;
        };
        let trimmed = input.value.trim();
        if trimmed.is_empty() {
            self.set_toast(
                tr(
                    self.lang(),
                    "O nome não pode ficar vazio.",
                    "Name cannot be empty.",
                ),
                true,
            );
            return;
        }
        match kind {
            TextPromptKind::NewProfile => {
                let mut profile = self.store.active_profile().clone();
                let max_slots =
                    usize::from(self.active_spec.capabilities.onboard_profiles.clamp(1, 5));
                profile.name = trimmed.to_string();
                profile.onboard_slot = ((self.store.profiles.len() % max_slots) + 1) as u8;
                self.store.profiles.push(profile);
                self.store.active_profile_idx = self.store.profiles.len() - 1;
                self.mark_dirty(SyncScope::All, true);
            }
            TextPromptKind::RenameProfile => {
                self.store.active_profile_mut().name = trimmed.to_string();
                self.save_store_quiet();
            }
            TextPromptKind::NewMacro => {
                if self.store.macros.len() >= X6_MAX_MACROS {
                    self.set_toast(
                        tr(
                            self.lang(),
                            "Limite de 32 macros atingido.",
                            "Maximum of 32 macros reached.",
                        ),
                        true,
                    );
                    return;
                }
                let next_num = self.store.macros.len() + 1;
                self.store.macros.push(MacroDef {
                    id: format!("macro-{next_num}"),
                    name: trimmed.to_string(),
                    ..MacroDef::default()
                });
                self.selected_macro_idx = self.store.macros.len() - 1;
                self.macro_selected_step = None;
                self.save_store_quiet();
            }
            TextPromptKind::RenameMacro(idx) => {
                if let Some(m) = self.store.macros.get_mut(idx) {
                    m.name = trimmed.to_string();
                    self.save_store_quiet();
                }
            }
        }
        self.modal = ActiveModal::None;
    }

    pub fn prompt_import_profile(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(SharedString::from(tr(
                self.lang(),
                "Importar perfil JSON do OpenShark",
                "Import OpenShark JSON profile",
            ))),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = this.update(cx, |app, cx| {
                    match import_json::<X6Profile>(&path) {
                        Ok(mut prof) => {
                            prof.sanitize();
                            *app.store.active_profile_mut() = prof;
                            app.mark_dirty(SyncScope::All, true);
                            app.set_toast(
                                tr(
                                    app.lang(),
                                    "Perfil importado — clique em Aplicar para gravar no mouse.",
                                    "Profile imported — click Apply to write to mouse.",
                                ),
                                false,
                            );
                        }
                        Err(e) => app.set_toast(e, true),
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn prompt_export_profile(&mut self, cx: &mut Context<Self>) {
        let start_dir = user_home_dir();
        let suggested = format!(
            "{}.json",
            self.store
                .active_profile()
                .name
                .replace(' ', "_")
                .to_lowercase()
        );
        let rx = cx.prompt_for_new_path(&start_dir, Some(&suggested));
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(path))) = rx.await {
                let _ = this.update(cx, |app, cx| {
                    match export_json(&path, app.store.active_profile()) {
                        Ok(()) => app.set_toast(
                            format!(
                                "{} {}",
                                tr(app.lang(), "Exportado:", "Exported:"),
                                path.display()
                            ),
                            false,
                        ),
                        Err(e) => app.set_toast(e, true),
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn prompt_import_macro(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(SharedString::from(tr(
                self.lang(),
                "Importar Macro JSON",
                "Import Macro JSON",
            ))),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = this.update(cx, |app, cx| {
                    match import_json::<MacroDef>(&path) {
                        Ok(mut m) => {
                            if app.store.macros.len() < X6_MAX_MACROS {
                                m.id = format!("macro-{}", app.store.macros.len() + 1);
                                app.store.macros.push(m);
                                app.selected_macro_idx = app.store.macros.len() - 1;
                                app.macro_selected_step = None;
                                app.save_store_quiet();
                                app.set_toast(
                                    tr(app.lang(), "Macro importada.", "Macro imported."),
                                    false,
                                );
                            } else {
                                app.set_toast(
                                    tr(
                                        app.lang(),
                                        "Limite de 32 macros atingido.",
                                        "Macro list full (max 32).",
                                    ),
                                    true,
                                );
                            }
                        }
                        Err(e) => app.set_toast(e, true),
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn prompt_export_macro(&mut self, macro_idx: usize, cx: &mut Context<Self>) {
        let Some(m) = self.store.macros.get(macro_idx).cloned() else {
            return;
        };
        let start_dir = user_home_dir();
        let suggested = format!("{}.json", m.name.replace(' ', "_").to_lowercase());
        let rx = cx.prompt_for_new_path(&start_dir, Some(&suggested));
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(path))) = rx.await {
                let _ = this.update(cx, |app, cx| {
                    match export_json(&path, &m) {
                        Ok(()) => app.set_toast(
                            format!(
                                "{} {}",
                                tr(app.lang(), "Macro exportada:", "Macro exported:"),
                                path.display()
                            ),
                            false,
                        ),
                        Err(e) => app.set_toast(e, true),
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }
}
