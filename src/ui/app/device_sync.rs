use std::time::{Duration, Instant};

use gpui::{Context, Task};

use crate::core::error::OpenSharkError;
use crate::core::paths::{config_file_path, user_devices_dir};
use crate::core::spec::{DeviceKind, DeviceSpec, DriverFamily, KeyboardLayout};
use crate::drivers::compx::{CompXDriver, REG_ACTIVE_DPI, REG_DPI_COUNT, REG_POLLING_RATE};
use crate::drivers::pipewire_audio::{
    query_pipewire_audio, set_default as pw_set_default, set_volume as pw_set_volume,
    toggle_mute as pw_toggle_mute,
};
use crate::drivers::via_keyboard::ViaKeyboardDriver;
use crate::hid::worker::{HidCmd, HidEvent};
use crate::hid::{HidConnectStatus, HidTransport};
use crate::model::i18n::tr;
use crate::model::x6_state::{ChargingState, ConnectionMode, PollingRate, X6_MAX_DPI_STAGES};
use crate::protocol::keycodes::ButtonAction;
use crate::ui::app::state::{ActiveModal, InlineEdit, NavSection, OpenSharkApp};
use crate::ui::components::toast::ToastKind;

impl OpenSharkApp {
    pub(crate) fn apply_hid_event(&mut self, ev: HidEvent) {
        match ev {
            HidEvent::Busy(b) => self.hid_busy = b,
            HidEvent::ConnectionChanged(status) => {
                self.connection_mode = match &status {
                    HidConnectStatus::Connected(info) => {
                        self.last_hid_connected_at = Some(Instant::now());
                        if self.active_spec.kind == DeviceKind::Mouse
                            && matches!(
                                self.active_spec.driver,
                                DriverFamily::BekenHidV1 | DriverFamily::BekenHidV2
                            )
                        {
                            self.active_spec = info.spec.clone();
                            self.store.switch_active_device(&info.spec.id);
                            if self.nav == NavSection::Lighting
                                && !self.active_spec.capabilities.has_lighting()
                            {
                                self.nav = NavSection::Dpi;
                            }
                        }
                        info.mode
                    }
                    HidConnectStatus::PermissionDenied { mode, .. } => *mode,
                    HidConnectStatus::Disconnected | HidConnectStatus::Error(_) => {
                        self.battery_percent = None;
                        self.charging_state = ChargingState::Unknown;
                        ConnectionMode::Disconnected
                    }
                };
                self.hid_status = status;
            }
            HidEvent::Battery { percent, charging } => {
                self.battery_percent = Some(percent);
                self.charging_state = charging;
            }
            HidEvent::BatteryLevel(percent) => {
                self.battery_percent = Some(percent);
            }
            HidEvent::HardwareDpiStage(stage_idx) => {
                let profile = self.store.active_profile_mut();
                let max_idx = profile
                    .dpi_count
                    .clamp(1, X6_MAX_DPI_STAGES as u8)
                    .saturating_sub(1);
                let next_idx = stage_idx.min(max_idx);
                if profile.active_dpi_index != next_idx {
                    profile.active_dpi_index = next_idx;
                    self.synced_baseline.active_dpi_index = next_idx;
                    self.save_store_quiet();
                }
            }
            HidEvent::HardwarePollingRate(rate) => {
                let profile = self.store.active_profile_mut();
                if profile.polling_rate != rate {
                    profile.polling_rate = rate;
                    self.synced_baseline.polling_rate = rate;
                    self.save_store_quiet();
                }
            }
            HidEvent::HardwareLightMode(mode) => {
                let profile = self.store.active_profile_mut();
                if profile.light.mode != mode {
                    profile.light.mode = mode;
                    self.synced_baseline.light.mode = mode;
                    self.save_store_quiet();
                }
            }
            HidEvent::ProfileSynced { profile, message } => {
                self.synced_baseline = profile.clone();
                *self.store.active_profile_mut() = profile;
                self.dirty.clear();
                self.undo_history.clear();
                self.save_store_quiet();
                self.push_toast(message, ToastKind::Success);
            }
            HidEvent::ApplyResult {
                ok,
                message,
                clear_dirty,
            } => {
                if ok && clear_dirty {
                    self.dirty.clear();
                    self.synced_baseline = self.store.active_profile().clone();
                }
                self.push_toast(
                    message,
                    if ok {
                        ToastKind::Success
                    } else {
                        ToastKind::Error
                    },
                );
            }
            HidEvent::FactoryResetDone {
                ok,
                profile,
                message,
            } => {
                if let Some(prof) = profile {
                    self.synced_baseline = prof.clone();
                    *self.store.active_profile_mut() = prof;
                    self.dirty.clear();
                    self.undo_history.clear();
                    self.save_store_quiet();
                }
                self.push_toast(
                    message,
                    if ok {
                        ToastKind::Success
                    } else {
                        ToastKind::Error
                    },
                );
            }
        }
    }

    pub(crate) fn spawn_event_loop(&self, cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            let mut ticks = 0u32;
            let mut reconnect_cycles = 0u32;
            let mut wired_probe_cycles = 0u32;
            loop {
                // Adaptive tick interval: 50 ms when active/connected/busy, 250 ms when offline & calm.
                let interval_ms = this
                    .update(cx, |app, _| {
                        if app.is_connected() || app.hid_busy || app.toast.is_some() {
                            50
                        } else {
                            250
                        }
                    })
                    .unwrap_or(250);

                cx.background_executor()
                    .timer(Duration::from_millis(interval_ms))
                    .await;
                ticks = ticks.wrapping_add(1);

                let ok = this
                    .update(cx, |app, cx| {
                        let events = app.hid_worker.drain_events();
                        let mut changed = !events.is_empty();
                        for ev in events {
                            app.apply_hid_event(ev);
                        }

                        if app.toast.as_ref().is_some_and(|t| t.should_auto_dismiss()) {
                            app.toast = None;
                            changed = true;
                        }

                        // Periodic reconnect / USB wired upgrade check (~3-6 s)
                        let housekeep_mod = if interval_ms == 50 { 30 } else { 10 };
                        if ticks.is_multiple_of(housekeep_mod) && !app.hid_busy {
                            let try_reconnect = if !app.is_connected() {
                                reconnect_cycles = reconnect_cycles.wrapping_add(1);
                                reconnect_cycles.is_multiple_of(2)
                            } else {
                                false
                            };
                            let check_wired_upgrade =
                                if app.connection_mode == ConnectionMode::Wireless24G {
                                    wired_probe_cycles = wired_probe_cycles.wrapping_add(1);
                                    wired_probe_cycles.is_multiple_of(4)
                                } else {
                                    false
                                };
                            if try_reconnect || check_wired_upgrade {
                                app.hid_worker.send(HidCmd::Housekeep {
                                    try_reconnect,
                                    check_wired_upgrade,
                                    base_profile: app.store.active_profile().clone(),
                                    lang: app.lang(),
                                });
                            }
                        }

                        if changed {
                            cx.notify();
                        }
                    })
                    .is_ok();

                if !ok {
                    break;
                }
            }
        })
    }

    pub fn request_connect(&mut self, read_after: bool) {
        if self.hid_busy {
            return;
        }
        self.hid_busy = true;
        self.hid_worker.send(HidCmd::Connect {
            read_after,
            base_profile: self.store.active_profile().clone(),
            lang: self.lang(),
        });
    }

    pub fn request_sync_from_device(&mut self, cx: &mut Context<Self>) {
        if self.hid_busy {
            return;
        }
        if self.active_spec.driver == DriverFamily::CompXHid {
            self.hid_busy = true;
            let lang = self.lang();
            let registry = self.registry.clone();
            cx.spawn(async move |this, cx| {
                let res = cx
                    .background_executor()
                    .spawn(async move {
                        let drv = CompXDriver::connect_first_with_registry(&registry)?;
                        let name = drv.spec.display_name();
                        let bat = drv.read_battery().ok();
                        let rate = drv
                            .read_register_pair(REG_POLLING_RATE)
                            .ok()
                            .map(PollingRate::from_wire);
                        let dpi_count = drv.read_register_pair(REG_DPI_COUNT).ok();
                        let active_dpi = drv.read_register_pair(REG_ACTIVE_DPI).ok();
                        Ok::<_, OpenSharkError>((name, bat, rate, dpi_count, active_dpi))
                    })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.hid_busy = false;
                    match res {
                        Ok((name, bat, rate, dpi_count, active_dpi)) => {
                            if let Some(b) = bat {
                                app.battery_percent = Some(b.percent);
                                app.charging_state = if b.charging {
                                    ChargingState::Charging
                                } else {
                                    ChargingState::Discharging
                                };
                                app.compx_status = Some(format!("{name} · {}%", b.percent));
                            } else {
                                app.compx_status = Some(name.clone());
                            }
                            if let Some(r) = rate {
                                app.store.active_profile_mut().polling_rate = r;
                            }
                            if let Some(cnt) = dpi_count {
                                app.store.active_profile_mut().dpi_count =
                                    cnt.clamp(1, X6_MAX_DPI_STAGES as u8);
                            }
                            if let Some(idx) = active_dpi {
                                let max_idx = app
                                    .store
                                    .active_profile()
                                    .dpi_count
                                    .clamp(1, X6_MAX_DPI_STAGES as u8)
                                    .saturating_sub(1);
                                app.store.active_profile_mut().active_dpi_index = idx.min(max_idx);
                            }
                            app.synced_baseline = app.store.active_profile().clone();
                            app.dirty.clear();
                            app.undo_history.clear();
                            app.push_toast(
                                format!("{} {name}.", tr(lang, "Lido de", "Read from")),
                                ToastKind::Success,
                            );
                        }
                        Err(e) => {
                            app.compx_status = None;
                            app.push_toast(e.localized(lang), ToastKind::Error);
                        }
                    }
                    cx.notify();
                });
            })
            .detach();
            return;
        }
        self.hid_busy = true;
        self.hid_worker.send(HidCmd::ReadAll {
            base_profile: self.store.active_profile().clone(),
            lang: self.lang(),
        });
    }

    pub fn request_switch_onboard_slot(&mut self, slot: u8) {
        let max_slots = self.active_spec.capabilities.onboard_profiles.clamp(1, 5);
        let clamped = slot.clamp(1, max_slots);
        self.record_undo_snapshot();
        self.store.active_profile_mut().onboard_slot = clamped;
        self.save_store_quiet();
        if self.hid_busy
            || !matches!(
                self.active_spec.driver,
                DriverFamily::BekenHidV1 | DriverFamily::BekenHidV2
            )
        {
            return;
        }
        self.hid_busy = true;
        self.hid_worker.send(HidCmd::SwitchAndReadSlot {
            slot: clamped,
            base_profile: self.store.active_profile().clone(),
            lang: self.lang(),
        });
    }

    pub fn request_apply(&mut self, full_sync: bool, cx: &mut Context<Self>) {
        self.save_store_quiet();
        if self.hid_busy {
            return;
        }
        if self.active_spec.driver == DriverFamily::CompXHid {
            self.hid_busy = true;
            let profile = self.store.active_profile().clone();
            let lang = self.lang();
            let registry = self.registry.clone();
            cx.spawn(async move |this, cx| {
                let res = cx
                    .background_executor()
                    .spawn(async move {
                        let drv = CompXDriver::connect_first_with_registry(&registry)?;
                        drv.set_polling_rate(profile.polling_rate)?;
                        drv.set_dpi_stage_count(profile.dpi_count)?;
                        drv.set_active_dpi_index(profile.active_dpi_index, profile.dpi_count)?;
                        drv.set_lod(profile.sensor.lod)?;
                        drv.set_debounce_ms(profile.sensor.key_response_ms)?;
                        drv.set_sensor_flags(
                            profile.sensor.motion_sync,
                            profile.sensor.angle_snap,
                            profile.sensor.ripple_control,
                        )?;
                        Ok::<_, OpenSharkError>(drv.spec.display_name())
                    })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.hid_busy = false;
                    match res {
                        Ok(name) => {
                            app.compx_status = Some(name.clone());
                            app.dirty.clear();
                            app.synced_baseline = app.store.active_profile().clone();
                            app.push_toast(
                                format!(
                                    "{} {name}.",
                                    tr(lang, "Configurações aplicadas em", "Applied settings to")
                                ),
                                ToastKind::Success,
                            );
                        }
                        Err(e) => {
                            app.compx_status = None;
                            app.push_toast(e.localized(lang), ToastKind::Error);
                        }
                    }
                    cx.notify();
                });
            })
            .detach();
            return;
        }
        self.hid_busy = true;
        self.hid_worker.send(HidCmd::Apply {
            profile: self.store.active_profile().clone(),
            macros: self.store.macros.clone(),
            dirty: self.dirty.clone(),
            full_sync,
            lang: self.lang(),
        });
    }

    pub fn request_factory_reset(&mut self, slot: u8) {
        if self.hid_busy {
            return;
        }
        self.hid_busy = true;
        self.hid_worker.send(HidCmd::FactoryReset {
            slot: slot.clamp(1, 5),
            profile_name: self.store.active_profile().name.clone(),
            lang: self.lang(),
        });
    }

    pub fn select_peripheral_spec(&mut self, spec: DeviceSpec, cx: &mut Context<Self>) {
        self.stop_macro_recording();
        self.capture_shortcut = false;
        self.inline_edit = InlineEdit::None;
        // Clear stale errors from the previous peripheral so they don't bleed across views.
        if self
            .toast
            .as_ref()
            .is_some_and(|t| t.kind == ToastKind::Error)
        {
            self.toast = None;
        }

        self.active_spec = spec.clone();
        match spec.kind {
            DeviceKind::Mouse => {
                self.store.switch_active_device(&spec.id);
                self.synced_baseline = self.store.active_profile().clone();
                self.undo_history.clear();
                self.dirty.clear();
                self.save_store_quiet();

                if !spec.capabilities.physical_button_slots.is_empty()
                    && !spec
                        .capabilities
                        .physical_button_slots
                        .contains(&self.selected_button_slot)
                {
                    self.selected_button_slot = spec.capabilities.physical_button_slots[0];
                }
                if matches!(self.nav, NavSection::Keyboard | NavSection::Audio)
                    || (self.nav == NavSection::Lighting && !spec.capabilities.has_lighting())
                {
                    self.nav = NavSection::Dpi;
                }
            }
            DeviceKind::Keyboard => {
                self.nav = NavSection::Keyboard;
                if matches!(
                    spec.capabilities.keyboard_layout,
                    Some(KeyboardLayout::Ansi60 | KeyboardLayout::Ansi65)
                ) && self.kb_state.selected_key.0 == 0
                {
                    self.kb_state.selected_key.0 = 1;
                }
                if self.kb_state.connected.is_none() {
                    self.sync_via_keyboard_async(cx);
                }
            }
            DeviceKind::Headset => {
                self.nav = NavSection::Audio;
                self.refresh_audio_state_async(cx);
            }
        }
    }

    pub fn open_diagnostics_modal(&mut self, cx: &mut Context<Self>) {
        let registry = self.registry.clone();
        let active_name = self.active_spec.display_name();
        let active_id = self.active_spec.id.clone();
        let config_path = config_file_path();
        let devices_dir = user_devices_dir();
        let fw = match &self.hid_status {
            HidConnectStatus::Connected(i) => i
                .firmware_version
                .clone()
                .unwrap_or_else(|| "unknown".into()),
            _ => "offline".into(),
        };

        self.modal = ActiveModal::Diagnostics {
            report: format!(
                "OpenShark v{}\nOS: {}\nActive Peripheral: {active_name} [{active_id}]\nFirmware: {fw}\nConfig: {}\nCustom Devices: {}\n\nProbing HID devices…",
                env!("CARGO_PKG_VERSION"),
                std::env::consts::OS,
                config_path.display(),
                devices_dir.display(),
            ),
        };

        cx.spawn(async move |this, cx| {
            let lines = cx
                .background_executor()
                .spawn(async move {
                    match HidTransport::probe_all_hid_with_registry(&registry) {
                        Ok(list) => {
                            let relevant: Vec<String> = list
                                .into_iter()
                                .filter(|d| {
                                    d.matched_spec_id.is_some()
                                        || d.usage_page >= 0xFF00
                                        || matches!(d.usage_page, 0x000A | 0x000B)
                                })
                                .map(|d| {
                                    format!(
                                        "  {:04X}:{:04X}  IF={}  UP=0x{:04X}  match={}  {}",
                                        d.vid,
                                        d.pid,
                                        d.interface_number,
                                        d.usage_page,
                                        d.matched_spec_id.as_deref().unwrap_or("-"),
                                        d.product
                                    )
                                })
                                .collect();
                            if relevant.is_empty() {
                                "  (none matched)".to_string()
                            } else {
                                relevant.join("\n")
                            }
                        }
                        Err(e) => format!("  probe error: {e}"),
                    }
                })
                .await;

            let _ = this.update(cx, |app, cx| {
                if matches!(app.modal, ActiveModal::Diagnostics { .. }) {
                    app.modal = ActiveModal::Diagnostics {
                        report: format!(
                            "OpenShark v{}\nOS: {} ({})\nActive Peripheral: {active_name} [{active_id}]\nFirmware: {fw}\nConfig: {}\nCustom Devices: {}\n\nDetected Vendor / Matched HID Interfaces:\n{lines}",
                            env!("CARGO_PKG_VERSION"),
                            std::env::consts::OS,
                            std::env::consts::ARCH,
                            config_path.display(),
                            devices_dir.display(),
                        ),
                    };
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn refresh_audio_state_async(&mut self, cx: &mut Context<Self>) {
        if !cfg!(target_os = "linux") {
            return;
        }
        cx.spawn(async move |this, cx| {
            let st = cx
                .background_executor()
                .spawn(async move { query_pipewire_audio() })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.audio_state = st;
                cx.notify();
            });
        })
        .detach();
    }

    fn update_audio_node_local(&mut self, node_id: u32, vol_pct: Option<u16>, muted: Option<bool>) {
        for node in self
            .audio_state
            .sinks
            .iter_mut()
            .chain(self.audio_state.sources.iter_mut())
        {
            if node.id == node_id {
                if let Some(v) = vol_pct {
                    node.volume_pct = v;
                }
                if let Some(m) = muted {
                    node.muted = m;
                }
            }
        }
    }

    pub fn set_audio_volume_async(&mut self, node_id: u32, pct: u16, cx: &mut Context<Self>) {
        let clamped = pct.min(100);
        self.update_audio_node_local(node_id, Some(clamped), None);
        self.audio_vol_gen = self.audio_vol_gen.wrapping_add(1);
        let seq = self.audio_vol_gen;

        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(35))
                .await;
            let still_latest = this
                .update(cx, |app, _| app.audio_vol_gen == seq)
                .unwrap_or(false);
            if !still_latest {
                return;
            }
            let res = cx
                .background_executor()
                .spawn(async move { pw_set_volume(node_id, clamped) })
                .await;
            if let Err(e) = res {
                let _ = this.update(cx, |app, cx| {
                    app.push_toast(e, ToastKind::Error);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn toggle_audio_mute_async(&mut self, node_id: u32, cx: &mut Context<Self>) {
        let next_muted = self
            .audio_state
            .sinks
            .iter()
            .chain(self.audio_state.sources.iter())
            .find(|n| n.id == node_id)
            .map(|n| !n.muted);
        if let Some(m) = next_muted {
            self.update_audio_node_local(node_id, None, Some(m));
        }
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    pw_toggle_mute(node_id)?;
                    Ok::<_, String>(query_pipewire_audio())
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                match res {
                    Ok(st) => app.audio_state = st,
                    Err(e) => app.push_toast(e, ToastKind::Error),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn set_audio_default_async(&mut self, node_id: u32, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    pw_set_default(node_id)?;
                    Ok::<_, String>(query_pipewire_audio())
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                match res {
                    Ok(st) => app.audio_state = st,
                    Err(e) => app.push_toast(e, ToastKind::Error),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn sync_via_keyboard_async(&mut self, cx: &mut Context<Self>) {
        if self.kb_state.busy {
            return;
        }
        self.kb_state.busy = true;
        let lang = self.lang();
        let layer = self.kb_state.layer;
        let (r, c) = self.kb_state.selected_key;

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    let (drv, info) = ViaKeyboardDriver::connect_first()?;
                    let kc = drv.get_keycode(layer, r, c).ok();
                    let rgb = drv.read_rgb_matrix().ok();
                    Ok::<_, OpenSharkError>((info, kc, rgb))
                })
                .await;

            let _ = this.update(cx, |app, cx| {
                app.kb_state.busy = false;
                match res {
                    Ok((info, kc, rgb)) => {
                        if let Some(code) = kc {
                            app.kb_state.keymap.insert((layer, r, c), code);
                        }
                        if let Some(rgb_st) = rgb {
                            app.kb_state.rgb = rgb_st;
                        }
                        let name = info.product.clone();
                        app.kb_state.connected = Some(info);
                        app.kb_state.clear_dirty();
                        app.push_toast(
                            format!(
                                "{} {name}.",
                                tr(lang, "Teclado VIA lido:", "VIA keyboard synced:")
                            ),
                            ToastKind::Success,
                        );
                    }
                    Err(e) => {
                        app.kb_state.connected = None;
                        app.push_toast(e.localized(lang), ToastKind::Warning);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn apply_via_keyboard_async(&mut self, cx: &mut Context<Self>) {
        if self.kb_state.busy {
            return;
        }
        self.kb_state.busy = true;
        let lang = self.lang();
        let mut keys_to_write: Vec<(u8, u8, u8, u16)> = self
            .kb_state
            .dirty_keys
            .iter()
            .filter_map(|&(l, r, c)| {
                self.kb_state
                    .keymap
                    .get(&(l, r, c))
                    .map(|&kc| (l, r, c, kc))
            })
            .collect();
        let write_rgb = self.kb_state.dirty_rgb || keys_to_write.is_empty();
        if keys_to_write.is_empty() {
            let l = self.kb_state.layer;
            let (r, c) = self.kb_state.selected_key;
            if let Some(&kc) = self.kb_state.keymap.get(&(l, r, c)) {
                keys_to_write.push((l, r, c, kc));
            }
        }
        let rgb = self.kb_state.rgb.clone();

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    let (drv, info) = ViaKeyboardDriver::connect_first()?;
                    for (l, r, c, kc) in keys_to_write {
                        drv.set_keycode(l, r, c, kc)?;
                    }
                    if write_rgb {
                        drv.write_rgb_matrix(&rgb)?;
                    }
                    Ok::<_, OpenSharkError>(info)
                })
                .await;

            let _ = this.update(cx, |app, cx| {
                app.kb_state.busy = false;
                match res {
                    Ok(info) => {
                        app.kb_state.connected = Some(info);
                        app.kb_state.clear_dirty();
                        app.push_toast(
                            tr(
                                lang,
                                "Alterações gravadas no teclado VIA.",
                                "Applied to VIA keyboard.",
                            ),
                            ToastKind::Success,
                        );
                    }
                    Err(e) => {
                        app.push_toast(e.localized(lang), ToastKind::Error);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn upload_macro_to_mouse(&mut self, macro_idx: usize) {
        if self.hid_busy {
            return;
        }
        let Some(m) = self.store.macros.get(macro_idx).cloned() else {
            return;
        };
        let lib_slot = (macro_idx + 1) as u8;
        let mut bound_slots: Vec<usize> = self
            .store
            .active_profile()
            .buttons
            .iter()
            .filter(|b| b.action == ButtonAction::Macro { slot: lib_slot })
            .map(|b| usize::from(b.slot_index))
            .collect();

        if bound_slots.is_empty() {
            let target = self.macro_target_button_slot;
            let mut candidate = self.store.active_profile().clone();
            candidate.set_button_action(target, ButtonAction::Macro { slot: lib_slot });
            if candidate.left_click_count() == 0 {
                self.push_toast(
                    tr(
                        self.lang(),
                        "Segurança: escolha outro botão (ao menos um deve manter Clique Esquerdo).",
                        "Safety check: choose another button (at least one must remain Left Click).",
                    ),
                    ToastKind::Error,
                );
                return;
            }
            *self.store.active_profile_mut() = candidate;
            bound_slots.push(target);
        }

        self.save_store_quiet();
        self.hid_busy = true;
        self.hid_worker.send(HidCmd::UploadMacro {
            profile: self.store.active_profile().clone(),
            macro_def: m,
            bound_slots,
            lang: self.lang(),
        });
    }
}
