pub mod callouts;
mod exoskeleton;
pub mod geometry;
pub mod lighting_fx;

use std::rc::Rc;

use gpui::{
    Animation, AnimationExt, AnyElement, App, ClickEvent, IntoElement, Window, canvas, div,
    prelude::*, px,
};

use crate::core::spec::{DeviceSpec, TopDpiLayout};
use crate::model::i18n::Language;
use crate::model::x6_state::{X6Profile, physical_button_label};
use crate::ui::stage::callouts::{
    BODY_HITBOXES, BUTTON_MAP_CX, BUTTON_MAP_H, BUTTON_MAP_TOP, BUTTON_MAP_W, CALLOUTS,
    compute_button_map_scale,
};
use crate::ui::stage::geometry::{MousePaintConfig, paint_mouse_body};
use crate::ui::stage::lighting_fx::{animation_period, is_animated_mode, resolve_led_visual};
use crate::ui::theme::{
    ACCENT, ACCENT_HOVER, ACCENT_SOFT, BG_CONTROL, BG_HOVER, BG_STAGE, BORDER_SUBTLE, DIVIDER,
    TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY, c_rgb, rgb_to_gpui,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseStageMode {
    Showcase,
    ButtonMap,
}

pub struct MouseStageProps<'a> {
    pub profile: &'a X6Profile,
    pub spec: &'a DeviceSpec,
    pub lang: Language,
    pub mode: MouseStageMode,
    pub selected_slot: Option<usize>,
    pub hovered_slot: Option<usize>,
    pub available_width: f32,
    pub headline_override: Option<String>,
    pub subtitle_override: Option<String>,
    pub animate_rgb: bool,
}

/// Renders the vector mouse stage with responsive ButtonMap scaling, live GPU lighting preview,
/// model-accurate silhouettes/cutouts, and bidirectional hover/selection feedback.
pub fn render_mouse_stage<F, H>(
    props: MouseStageProps<'_>,
    on_select_button: F,
    on_hover_button: H,
) -> impl IntoElement
where
    F: Fn(usize, &mut Window, &mut App) + 'static,
    H: Fn(Option<usize>, &mut Window, &mut App) + 'static,
{
    let profile = props.profile;
    let lang = props.lang;
    let spec = props.spec;
    let silhouette = spec.silhouette;
    let top_dpi_layout = spec.top_dpi_layout;
    let slots = &spec.capabilities.physical_button_slots;
    let has_dpi_down = slots.is_empty() || slots.contains(&5);
    let has_dpi_indicator = spec.capabilities.has_dpi_indicator;
    let has_rgb_modes = !spec.capabilities.light_modes.is_empty();
    let active_idx =
        usize::from(profile.active_dpi_index).min(profile.dpi_stages.len().saturating_sub(1));
    let active_stage = &profile.dpi_stages[active_idx];
    let static_led = resolve_led_visual(profile, 0.5);
    let dot_color = if props.headline_override.is_some() {
        static_led.top_led
    } else {
        active_stage.color
    };

    let (headline, show_dpi_dot, subline) = match props.mode {
        MouseStageMode::Showcase => (
            props
                .headline_override
                .unwrap_or_else(|| format!("{} DPI", active_stage.dpi)),
            true,
            props.subtitle_override.unwrap_or_else(|| {
                format!(
                    "{} Hz  ·  {}  ·  Slot M{}",
                    profile.polling_rate.hz(),
                    profile.light.mode.label(lang),
                    profile.onboard_slot
                )
            }),
        ),
        MouseStageMode::ButtonMap => {
            let slot = props.selected_slot.unwrap_or(0);
            (
                props
                    .headline_override
                    .unwrap_or_else(|| physical_button_label(slot, lang).to_string()),
                false,
                props
                    .subtitle_override
                    .unwrap_or_else(|| profile.button_action(slot).label(lang)),
            )
        }
    };

    let should_animate = props.animate_rgb && has_rgb_modes && is_animated_mode(profile.light.mode);
    let period = animation_period(profile.light.mode, profile.light.speed);
    let profile_owned = profile.clone();

    let stage_visual: AnyElement = match props.mode {
        MouseStageMode::Showcase => {
            let scale = (props.available_width / 460.0).clamp(0.86, 1.06);
            let w = 280.0 * scale;
            let h = 406.0 * scale;
            let build_showcase = move |phase: f32| {
                let led = resolve_led_visual(&profile_owned, phase);
                div().w(px(w)).h(px(h)).child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            let cfg = MousePaintConfig {
                                cx: 140.0,
                                top_y: 30.0,
                                scale,
                                silhouette,
                                top_dpi_layout,
                                has_dpi_down,
                                has_dpi_indicator,
                                has_rgb_modes,
                                led,
                                selected_slot: None,
                                hovered_slot: None,
                                draw_callouts: false,
                            };
                            paint_mouse_body(bounds, &cfg, window);
                        },
                    )
                    .size_full(),
                )
            };

            if should_animate {
                let anim_id = (
                    "mouse-rgb-anim",
                    (profile.light.mode as usize) * 16 + usize::from(profile.light.speed),
                );
                div()
                    .w(px(w))
                    .h(px(h))
                    .with_animation(
                        anim_id,
                        Animation::new(period).repeat_synced().with_max_fps(30.0),
                        move |wrapper, phase| wrapper.child(build_showcase(phase)),
                    )
                    .into_any_element()
            } else {
                build_showcase(0.5).into_any_element()
            }
        }
        MouseStageMode::ButtonMap => {
            let scale = compute_button_map_scale(props.available_width);
            let on_select = Rc::new(on_select_button);
            let on_hover = Rc::new(on_hover_button);
            let led = static_led;
            let selected_slot = props.selected_slot;
            let hovered_slot = props.hovered_slot;

            let hitbox_els = BODY_HITBOXES
                .iter()
                .filter(|hb| {
                    if !has_dpi_down && hb.slot_index == 5 {
                        return false;
                    }
                    if top_dpi_layout == TopDpiLayout::BottomOnly && hb.slot_index == 4 {
                        return false;
                    }
                    true
                })
                .map(|hb| {
                    let cb = on_select.clone();
                    let hov = on_hover.clone();
                    let slot = hb.slot_index;
                    div()
                        .id(("stage-body-hb", slot))
                        .absolute()
                        .left(px(hb.left * scale))
                        .top(px(hb.top * scale))
                        .w(px(hb.width * scale))
                        .h(px(hb.height * scale))
                        .cursor_pointer()
                        .on_hover(move |&entered, w, cx| {
                            hov(entered.then_some(slot), w, cx);
                        })
                        .on_click(move |_: &ClickEvent, window, cx| cb(slot, window, cx))
                });

            let callout_els = CALLOUTS
                .iter()
                .filter(|hs| has_dpi_down || hs.slot_index != 5)
                .map(|hs| {
                    let cb = on_select.clone();
                    let hov = on_hover.clone();
                    let slot = hs.slot_index;
                    let active = selected_slot == Some(slot);
                    let is_hovered = hovered_slot == Some(slot);
                    let action_lbl = profile.button_action(slot).label(lang);

                    div()
                        .id(("stage-callout", slot))
                        .absolute()
                        .left(px(hs.left * scale))
                        .top(px(hs.top * scale))
                        .w(px(hs.width * scale))
                        .px_2()
                        .py_1p5()
                        .rounded_lg()
                        .bg(c_rgb(if active {
                            ACCENT_SOFT
                        } else if is_hovered {
                            BG_HOVER
                        } else {
                            BG_CONTROL
                        }))
                        .border_1()
                        .border_color(c_rgb(if active {
                            ACCENT
                        } else if is_hovered {
                            ACCENT_HOVER
                        } else {
                            DIVIDER
                        }))
                        .cursor_pointer()
                        .hover(move |s| {
                            s.bg(c_rgb(if active { ACCENT_SOFT } else { BG_HOVER }))
                                .border_color(c_rgb(if active {
                                    ACCENT_HOVER
                                } else {
                                    BORDER_SUBTLE
                                }))
                        })
                        .on_hover(move |&entered, w, cx| {
                            hov(entered.then_some(slot), w, cx);
                        })
                        .on_click(move |_: &ClickEvent, window, cx| cb(slot, window, cx))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1p5()
                                .child(
                                    div()
                                        .flex_shrink_0()
                                        .text_xs()
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .text_color(c_rgb(if active || is_hovered {
                                            ACCENT_HOVER
                                        } else {
                                            TEXT_MUTED
                                        }))
                                        .child(hs.tag),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .text_xs()
                                        .font_weight(if active {
                                            gpui::FontWeight::SEMIBOLD
                                        } else {
                                            gpui::FontWeight::MEDIUM
                                        })
                                        .text_color(c_rgb(TEXT_PRIMARY))
                                        .child(action_lbl),
                                ),
                        )
                });

            div()
                .relative()
                .w(px(BUTTON_MAP_W * scale))
                .h(px(BUTTON_MAP_H * scale))
                .child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            let cfg = MousePaintConfig {
                                cx: BUTTON_MAP_CX,
                                top_y: BUTTON_MAP_TOP,
                                scale,
                                silhouette,
                                top_dpi_layout,
                                has_dpi_down,
                                has_dpi_indicator,
                                has_rgb_modes,
                                led,
                                selected_slot,
                                hovered_slot,
                                draw_callouts: true,
                            };
                            paint_mouse_body(bounds, &cfg, window);
                        },
                    )
                    .size_full(),
                )
                .children(hitbox_els)
                .children(callout_els)
                .into_any_element()
        }
    };

    let mut header_row = div().flex().items_center().gap_2();
    if show_dpi_dot {
        header_row = header_row.child(div().size(px(9.)).rounded_full().bg(rgb_to_gpui(dot_color)));
    }
    header_row = header_row.child(
        div()
            .text_xl()
            .font_weight(gpui::FontWeight::BOLD)
            .text_color(c_rgb(TEXT_PRIMARY))
            .child(headline),
    );

    div()
        .size_full()
        .bg(c_rgb(BG_STAGE))
        .p_4()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_3()
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .items_center()
                .gap_1()
                .child(header_row)
                .child(
                    div()
                        .text_xs()
                        .text_color(c_rgb(if props.mode == MouseStageMode::ButtonMap {
                            ACCENT_HOVER
                        } else {
                            TEXT_SECONDARY
                        }))
                        .child(subline),
                ),
        )
        .child(stage_visual)
}
