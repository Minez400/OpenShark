use gpui::{Context, IntoElement, Window, div, prelude::*, px};

use crate::core::spec::DeviceKind;
use crate::hid::HidConnectStatus;
use crate::model::i18n::{Language, tr};
use crate::ui::app::{ActiveModal, NavSection, OpenSharkApp};
use crate::ui::components::button::nav_rail_btn;
use crate::ui::components::icons::{Icon, icon};
use crate::ui::theme::{
    BG_CONTROL, BG_HOVER, BG_PANEL, BORDER_SUBTLE, DIVIDER, TEXT_MUTED, TEXT_PRIMARY,
    TEXT_SECONDARY, WARNING, c_rgb,
};

impl OpenSharkApp {
    pub(crate) fn render_nav_rail(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let lang = self.lang();
        let current = self.nav;
        let has_perm_issue = matches!(self.hid_status, HidConnectStatus::PermissionDenied { .. });
        let compact = f32::from(window.viewport_size().width) < 1040.0;
        let rail_w = if compact { 148.0 } else { 164.0 };

        let mut items = Vec::new();
        match self.active_spec.kind {
            DeviceKind::Mouse => {
                items.push((
                    NavSection::Dpi,
                    Icon::Crosshair,
                    tr(lang, "Sensibilidade", "Sensitivity"),
                ));
                items.push((
                    NavSection::Buttons,
                    Icon::MouseButtons,
                    tr(lang, "Botões", "Buttons"),
                ));
                if self.active_spec.capabilities.has_lighting() {
                    items.push((
                        NavSection::Lighting,
                        Icon::Sparkles,
                        tr(lang, "Iluminação", "Lighting"),
                    ));
                }
                items.push((NavSection::Macros, Icon::Command, "Macros"));
                items.push((
                    NavSection::System,
                    Icon::Sliders,
                    tr(lang, "Sistema", "System"),
                ));
            }
            DeviceKind::Keyboard => {
                items.push((
                    NavSection::Keyboard,
                    Icon::Keyboard,
                    tr(lang, "Teclado", "Keyboard"),
                ));
            }
            DeviceKind::Headset => {
                items.push((
                    NavSection::Audio,
                    Icon::Headphones,
                    tr(lang, "Áudio & Headset", "Audio & Headset"),
                ));
            }
        }

        let bottom_tool_label = if cfg!(target_os = "linux") {
            "USB / udev"
        } else {
            tr(lang, "Diagnóstico", "Diagnostics")
        };

        div()
            .w(px(rail_w))
            .flex_shrink_0()
            .h_full()
            .py_3()
            .px_2()
            .bg(c_rgb(BG_PANEL))
            .border_r_1()
            .border_color(c_rgb(DIVIDER))
            .flex()
            .flex_col()
            .justify_between()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .children(items.into_iter().enumerate().map(|(i, (sec, ic, lbl))| {
                        nav_rail_btn(
                            ("nav-rail", i),
                            ic,
                            lbl,
                            current == sec,
                            cx.listener(move |this, _, _, cx| {
                                this.switch_nav_section(sec);
                                cx.notify();
                            }),
                        )
                    })),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .id("rail-devices-btn")
                            .px_2p5()
                            .py_2()
                            .rounded_lg()
                            .bg(c_rgb(BG_CONTROL))
                            .border_1()
                            .border_color(c_rgb(DIVIDER))
                            .flex()
                            .items_center()
                            .gap_2()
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
                            .child(icon(Icon::Swap, 13.5, c_rgb(TEXT_MUTED)))
                            .child(tr(lang, "Periféricos", "Peripherals")),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .px_0p5()
                            .child(
                                div()
                                    .id("rail-udev-btn")
                                    .px_2()
                                    .py_1()
                                    .rounded_md()
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .text_xs()
                                    .text_color(c_rgb(if has_perm_issue {
                                        WARNING
                                    } else {
                                        TEXT_MUTED
                                    }))
                                    .cursor_pointer()
                                    .hover(|s| {
                                        s.bg(c_rgb(BG_CONTROL)).text_color(c_rgb(TEXT_SECONDARY))
                                    })
                                    .on_click(cx.listener(|this, _, w, cx| {
                                        if cfg!(target_os = "linux") {
                                            this.modal = ActiveModal::UdevHelp {
                                                detail: tr(
                                                    this.lang(),
                                                    "Regras udev para acesso USB sem root",
                                                    "udev rules for rootless USB access",
                                                )
                                                .to_string(),
                                            };
                                        } else {
                                            this.open_diagnostics_modal(cx);
                                        }
                                        w.focus(&this.app_focus, cx);
                                        cx.notify();
                                    }))
                                    .child(icon(
                                        if has_perm_issue {
                                            Icon::AlertTriangle
                                        } else {
                                            Icon::Info
                                        },
                                        12.0,
                                        c_rgb(if has_perm_issue { WARNING } else { TEXT_MUTED }),
                                    ))
                                    .child(bottom_tool_label),
                            )
                            .child(
                                div()
                                    .id("rail-lang-btn")
                                    .px_2()
                                    .py_1()
                                    .rounded_md()
                                    .bg(c_rgb(BG_CONTROL))
                                    .border_1()
                                    .border_color(c_rgb(DIVIDER))
                                    .text_xs()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(c_rgb(TEXT_SECONDARY))
                                    .cursor_pointer()
                                    .hover(|s| {
                                        s.bg(c_rgb(BG_HOVER)).text_color(c_rgb(TEXT_PRIMARY))
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.store.language = this.store.language.toggle();
                                        this.save_store_quiet();
                                        cx.notify();
                                    }))
                                    .child(match lang {
                                        Language::PtBr => "PT",
                                        Language::En => "EN",
                                    }),
                            ),
                    ),
            )
    }
}
