use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::core::registry::DeviceRegistry;
use crate::hid::{HidConnectStatus, HidTransport};
use crate::model::i18n::{Language, tr};
use crate::model::x6_state::{
    ChargingState, ConnectionMode, LightMode, MacroDef, PollingRate, X6Profile,
};
use crate::protocol::keycodes::ButtonAction;
use crate::protocol::x6::InputStatusEvent;

#[derive(Debug, Clone, Default)]
pub struct DirtyFlags {
    pub profile_slot: bool,
    pub polling_rate: bool,
    pub dpi_sensor: bool,
    pub light_power: bool,
    pub keymap: bool,
    pub macro_button_slots: Vec<usize>,
}

impl DirtyFlags {
    pub fn any(&self) -> bool {
        self.profile_slot
            || self.polling_rate
            || self.dpi_sensor
            || self.light_power
            || self.keymap
            || !self.macro_button_slots.is_empty()
    }

    pub fn mark_macro_slot(&mut self, slot_index: usize) {
        if !self.macro_button_slots.contains(&slot_index) {
            self.macro_button_slots.push(slot_index);
        }
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

pub enum HidCmd {
    Connect {
        read_after: bool,
        base_profile: X6Profile,
        lang: Language,
    },
    ReadAll {
        base_profile: X6Profile,
        lang: Language,
    },
    SwitchAndReadSlot {
        slot: u8,
        base_profile: X6Profile,
        lang: Language,
    },
    Apply {
        profile: X6Profile,
        macros: Vec<MacroDef>,
        dirty: DirtyFlags,
        full_sync: bool,
        lang: Language,
    },
    UploadMacro {
        profile: X6Profile,
        macro_def: MacroDef,
        bound_slots: Vec<usize>,
        lang: Language,
    },
    FactoryReset {
        slot: u8,
        profile_name: String,
        lang: Language,
    },
    Housekeep {
        try_reconnect: bool,
        check_wired_upgrade: bool,
        base_profile: X6Profile,
        lang: Language,
    },
    Shutdown,
}

pub enum HidEvent {
    Busy(bool),
    ConnectionChanged(HidConnectStatus),
    Battery {
        percent: u8,
        charging: ChargingState,
    },
    BatteryLevel(u8),
    /// Emitted live when the user presses physical DPI+/DPI-/Cycle buttons on the mouse.
    HardwareDpiStage(u8),
    HardwarePollingRate(PollingRate),
    HardwareLightMode(LightMode),
    ProfileSynced {
        profile: X6Profile,
        message: String,
    },
    ApplyResult {
        ok: bool,
        message: String,
        clear_dirty: bool,
    },
    FactoryResetDone {
        ok: bool,
        profile: Option<X6Profile>,
        message: String,
    },
}

/// Dedicated background OS thread owning all blocking Linux `hidraw` I/O so the GPUI/Wayland
/// main event loop never stalls and physical mouse button changes sync within ~50 ms.
pub struct HidWorker {
    tx: Sender<HidCmd>,
    rx: Receiver<HidEvent>,
    handle: Option<JoinHandle<()>>,
}

impl HidWorker {
    pub fn spawn(registry: Arc<DeviceRegistry>) -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel::<HidCmd>();
        let (ev_tx, ev_rx) = mpsc::channel::<HidEvent>();

        let handle = thread::Builder::new()
            .name("openshark-hid".to_string())
            .spawn(move || run_worker_loop(registry, cmd_rx, ev_tx))
            .expect("spawn openshark HID worker thread");

        Self {
            tx: cmd_tx,
            rx: ev_rx,
            handle: Some(handle),
        }
    }

    pub fn send(&self, cmd: HidCmd) {
        let _ = self.tx.send(cmd);
    }

    pub fn drain_events(&self) -> Vec<HidEvent> {
        let mut out = Vec::new();
        while let Ok(ev) = self.rx.try_recv() {
            out.push(ev);
        }
        out
    }
}

impl Drop for HidWorker {
    fn drop(&mut self) {
        let _ = self.tx.send(HidCmd::Shutdown);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

struct WorkerState {
    registry: Arc<DeviceRegistry>,
    transport: Option<HidTransport>,
    last_profile: X6Profile,
    last_lang: Language,
    ev_tx: Sender<HidEvent>,
}

impl WorkerState {
    fn emit(&self, ev: HidEvent) {
        let _ = self.ev_tx.send(ev);
    }

    fn connect(&mut self) -> HidConnectStatus {
        let (dev, status) = HidTransport::connect_with_registry(&self.registry);
        self.transport = dev;
        self.emit(HidEvent::ConnectionChanged(status.clone()));
        status
    }

    fn dispatch_status_events(&mut self, events: Vec<InputStatusEvent>) {
        let mut switched_slot: Option<u8> = None;
        for ev in events {
            match ev {
                InputStatusEvent::DpiStageChanged { stage_index } => {
                    self.last_profile.active_dpi_index = stage_index;
                    self.emit(HidEvent::HardwareDpiStage(stage_index));
                }
                InputStatusEvent::PollingRateChanged(rate) => {
                    self.last_profile.polling_rate = rate;
                    self.emit(HidEvent::HardwarePollingRate(rate));
                }
                InputStatusEvent::LightModeChanged(mode) => {
                    self.last_profile.light.mode = mode;
                    self.emit(HidEvent::HardwareLightMode(mode));
                }
                InputStatusEvent::Battery { percent, charging } => {
                    self.emit(HidEvent::Battery { percent, charging });
                }
                InputStatusEvent::BatteryLevel { percent } => {
                    self.emit(HidEvent::BatteryLevel(percent));
                }
                InputStatusEvent::ProfileSlotChanged(slot) => {
                    switched_slot = Some(slot);
                }
                InputStatusEvent::ConfigAck { .. } | InputStatusEvent::OnlineHeartbeat => {}
            }
        }

        // If the user switched onboard profiles via a physical mouse button, read that slot live.
        if let Some(slot) = switched_slot
            && let Some(ref dev) = self.transport
        {
            let mut next = self.last_profile.clone();
            next.onboard_slot = slot;
            if dev.read_all_from_device(&mut next).is_ok() {
                self.last_profile = next.clone();
                self.emit(HidEvent::ProfileSynced {
                    profile: next,
                    message: format!(
                        "{} M{slot}.",
                        tr(
                            self.last_lang,
                            "Perfil alterado no mouse: Slot",
                            "Mouse switched to Slot",
                        )
                    ),
                });
            }
        }
    }

    fn poll_live_reports(&mut self) {
        let poll_res = self.transport.as_ref().map(|dev| dev.poll_status_events());
        match poll_res {
            Some(Ok(evs)) if !evs.is_empty() => self.dispatch_status_events(evs),
            Some(Ok(_)) | None => {}
            Some(Err(_)) => {
                self.transport = None;
                self.emit(HidEvent::ConnectionChanged(HidConnectStatus::Disconnected));
                self.emit(HidEvent::ApplyResult {
                    ok: false,
                    message: tr(
                        self.last_lang,
                        "Mouse desconectado — modo offline ativo.",
                        "Mouse disconnected — offline preview active.",
                    )
                    .to_string(),
                    clear_dirty: false,
                });
            }
        }
    }

    fn apply_dirty_changes(
        dev: &HidTransport,
        profile: &X6Profile,
        macros: &[MacroDef],
        dirty: &DirtyFlags,
        full_sync: bool,
    ) -> Result<(), String> {
        if full_sync || !dirty.any() {
            return dev.apply_all(profile, macros);
        }
        if dirty.profile_slot {
            dev.switch_onboard_profile(profile.onboard_slot)?;
        }
        if dirty.polling_rate {
            dev.apply_polling_rate(profile)?;
        }
        if dirty.dpi_sensor {
            dev.apply_dpi_sensor(profile)?;
        }
        if dirty.light_power {
            dev.apply_light_power(profile)?;
        }
        if dirty.keymap {
            dev.apply_keymap(profile)?;
        }
        for slot in &profile.buttons {
            let idx = usize::from(slot.slot_index);
            if let ButtonAction::Macro { slot: lib_slot } = slot.action
                && (dirty.keymap || dirty.macro_button_slots.contains(&idx))
                && let Some(m) = macros.get(usize::from(lib_slot.saturating_sub(1)))
            {
                dev.apply_macro(idx, m)?;
            }
        }
        Ok(())
    }

    fn handle_cmd(&mut self, cmd: HidCmd) -> bool {
        match cmd {
            HidCmd::Shutdown => return false,

            HidCmd::Connect {
                read_after,
                mut base_profile,
                lang,
            } => {
                self.last_lang = lang;
                self.emit(HidEvent::Busy(true));
                let status = self.connect();
                if matches!(status, HidConnectStatus::Connected(_))
                    && let Some(ref dev) = self.transport
                {
                    let dev_name = dev.info.spec.display_name();
                    if read_after {
                        match dev.read_all_from_device(&mut base_profile) {
                            Ok(()) => {
                                self.last_profile = base_profile.clone();
                                self.emit(HidEvent::ProfileSynced {
                                    profile: base_profile,
                                    message: format!(
                                        "{} {dev_name}.",
                                        tr(lang, "Sincronizado com", "Synced with")
                                    ),
                                });
                            }
                            Err(e) => self.emit(HidEvent::ApplyResult {
                                ok: false,
                                message: e,
                                clear_dirty: false,
                            }),
                        }
                    } else {
                        self.last_profile = base_profile;
                        self.emit(HidEvent::ApplyResult {
                            ok: true,
                            message: format!("{dev_name} {}.", tr(lang, "conectado", "connected")),
                            clear_dirty: false,
                        });
                    }
                    self.poll_live_reports();
                }
                self.emit(HidEvent::Busy(false));
            }

            HidCmd::ReadAll {
                mut base_profile,
                lang,
            } => {
                self.last_lang = lang;
                self.emit(HidEvent::Busy(true));
                if self.transport.is_none() {
                    self.connect();
                }
                if let Some(ref dev) = self.transport {
                    match dev.read_all_from_device(&mut base_profile) {
                        Ok(()) => {
                            self.last_profile = base_profile.clone();
                            self.emit(HidEvent::ProfileSynced {
                                profile: base_profile,
                                message: tr(
                                    lang,
                                    "Configurações lidas do mouse.",
                                    "Settings synced from mouse.",
                                )
                                .to_string(),
                            });
                            self.poll_live_reports();
                        }
                        Err(e) => self.emit(HidEvent::ApplyResult {
                            ok: false,
                            message: e,
                            clear_dirty: false,
                        }),
                    }
                } else {
                    self.emit(HidEvent::ApplyResult {
                        ok: false,
                        message: tr(lang, "Mouse não conectado.", "Mouse not connected.")
                            .to_string(),
                        clear_dirty: false,
                    });
                }
                self.emit(HidEvent::Busy(false));
            }

            HidCmd::SwitchAndReadSlot {
                slot,
                mut base_profile,
                lang,
            } => {
                self.last_lang = lang;
                self.emit(HidEvent::Busy(true));
                let clamped = slot.clamp(1, 5);
                base_profile.onboard_slot = clamped;
                if self.transport.is_none() {
                    self.connect();
                }
                if let Some(ref dev) = self.transport {
                    match dev.switch_onboard_profile(clamped) {
                        Ok(()) => match dev.read_all_from_device(&mut base_profile) {
                            Ok(()) => {
                                self.last_profile = base_profile.clone();
                                self.emit(HidEvent::ProfileSynced {
                                    profile: base_profile,
                                    message: format!(
                                        "{} M{clamped}.",
                                        tr(
                                            lang,
                                            "Perfil carregado do Slot",
                                            "Profile loaded from Slot",
                                        )
                                    ),
                                });
                            }
                            Err(e) => self.emit(HidEvent::ApplyResult {
                                ok: false,
                                message: e,
                                clear_dirty: false,
                            }),
                        },
                        Err(e) => self.emit(HidEvent::ApplyResult {
                            ok: false,
                            message: e,
                            clear_dirty: false,
                        }),
                    }
                }
                self.emit(HidEvent::Busy(false));
            }

            HidCmd::Apply {
                profile,
                macros,
                dirty,
                full_sync,
                lang,
            } => {
                self.last_lang = lang;
                self.emit(HidEvent::Busy(true));
                if self.transport.is_none() {
                    self.connect();
                }
                if let Some(ref dev) = self.transport {
                    let res = Self::apply_dirty_changes(dev, &profile, &macros, &dirty, full_sync);
                    match res {
                        Ok(()) => {
                            self.last_profile = profile;
                            self.emit(HidEvent::ApplyResult {
                                ok: true,
                                message: tr(
                                    lang,
                                    "Configurações aplicadas ao mouse.",
                                    "Settings applied to mouse.",
                                )
                                .to_string(),
                                clear_dirty: true,
                            });
                        }
                        Err(e) => self.emit(HidEvent::ApplyResult {
                            ok: false,
                            message: e,
                            clear_dirty: false,
                        }),
                    }
                    self.poll_live_reports();
                } else {
                    self.emit(HidEvent::ApplyResult {
                        ok: false,
                        message: tr(
                            lang,
                            "Mouse desconectado — salvo apenas localmente.",
                            "Mouse disconnected — saved locally only.",
                        )
                        .to_string(),
                        clear_dirty: false,
                    });
                }
                self.emit(HidEvent::Busy(false));
            }

            HidCmd::UploadMacro {
                profile,
                macro_def,
                bound_slots,
                lang,
            } => {
                self.last_lang = lang;
                self.emit(HidEvent::Busy(true));
                if self.transport.is_none() {
                    self.connect();
                }
                if let Some(ref dev) = self.transport {
                    let mut res = dev.apply_keymap(&profile);
                    if res.is_ok() {
                        for &btn_slot in &bound_slots {
                            res = dev.apply_macro(btn_slot, &macro_def);
                            if res.is_err() {
                                break;
                            }
                        }
                    }
                    match res {
                        Ok(()) => {
                            self.last_profile = profile;
                            self.emit(HidEvent::ApplyResult {
                                ok: true,
                                message: format!(
                                    "{} {}: '{}' ({} {})",
                                    tr(lang, "Macro gravada em", "Macro uploaded to"),
                                    dev.info.spec.model,
                                    macro_def.name,
                                    bound_slots.len(),
                                    if bound_slots.len() == 1 {
                                        tr(lang, "botão", "button")
                                    } else {
                                        tr(lang, "botões", "buttons")
                                    }
                                ),
                                clear_dirty: false,
                            });
                        }
                        Err(e) => self.emit(HidEvent::ApplyResult {
                            ok: false,
                            message: e,
                            clear_dirty: false,
                        }),
                    }
                    self.poll_live_reports();
                } else {
                    self.emit(HidEvent::ApplyResult {
                        ok: false,
                        message: tr(
                            lang,
                            "Macro salva e vinculada localmente (mouse offline).",
                            "Macro saved and bound locally (mouse offline).",
                        )
                        .to_string(),
                        clear_dirty: false,
                    });
                }
                self.emit(HidEvent::Busy(false));
            }

            HidCmd::FactoryReset {
                slot,
                profile_name,
                lang,
            } => {
                self.last_lang = lang;
                self.emit(HidEvent::Busy(true));
                if let Some(ref dev) = self.transport {
                    match dev.restore_factory_defaults(slot) {
                        Ok(mut prof) => {
                            prof.name = profile_name;
                            self.last_profile = prof.clone();
                            self.emit(HidEvent::FactoryResetDone {
                                ok: true,
                                profile: Some(prof),
                                message: tr(
                                    lang,
                                    "Perfil restaurado ao padrão de fábrica.",
                                    "Profile restored to factory defaults.",
                                )
                                .to_string(),
                            });
                        }
                        Err(e) => self.emit(HidEvent::FactoryResetDone {
                            ok: false,
                            profile: None,
                            message: e,
                        }),
                    }
                } else {
                    let prof = X6Profile {
                        name: profile_name,
                        onboard_slot: slot.clamp(1, 5),
                        ..Default::default()
                    };
                    self.last_profile = prof.clone();
                    self.emit(HidEvent::FactoryResetDone {
                        ok: true,
                        profile: Some(prof),
                        message: tr(
                            lang,
                            "Perfil restaurado localmente (mouse offline).",
                            "Profile reset locally (mouse offline).",
                        )
                        .to_string(),
                    });
                }
                self.emit(HidEvent::Busy(false));
            }

            HidCmd::Housekeep {
                try_reconnect,
                check_wired_upgrade,
                mut base_profile,
                lang,
            } => {
                self.last_lang = lang;
                if let Some(ref dev) = self.transport {
                    if check_wired_upgrade
                        && dev.info.mode == ConnectionMode::Wireless24G
                        && HidTransport::has_wired_x6_available_with_registry(&self.registry)
                    {
                        self.transport = None;
                        let status = self.connect();
                        if matches!(status, HidConnectStatus::Connected(_))
                            && let Some(ref new_dev) = self.transport
                            && new_dev.read_all_from_device(&mut base_profile).is_ok()
                        {
                            self.last_profile = base_profile.clone();
                            self.emit(HidEvent::ProfileSynced {
                                profile: base_profile,
                                message: tr(
                                    lang,
                                    "Migrado para conexão USB.",
                                    "Switched to USB wired connection.",
                                )
                                .to_string(),
                            });
                        }
                    }
                } else if try_reconnect {
                    let status = self.connect();
                    if let HidConnectStatus::Connected(info) = status {
                        self.emit(HidEvent::ApplyResult {
                            ok: true,
                            message: format!(
                                "{} {}.",
                                info.spec.display_name(),
                                tr(lang, "conectado", "connected")
                            ),
                            clear_dirty: false,
                        });
                    }
                }
            }
        }
        true
    }
}

fn run_worker_loop(
    registry: Arc<DeviceRegistry>,
    cmd_rx: Receiver<HidCmd>,
    ev_tx: Sender<HidEvent>,
) {
    let mut state = WorkerState {
        registry,
        transport: None,
        last_profile: X6Profile::default(),
        last_lang: Language::PtBr,
        ev_tx,
    };

    loop {
        // Adaptive sleep: 45 ms when connected (snappy hardware DPI/LED/battery detection),
        // 1500 ms when offline (zero idle CPU churn, wakes instantaneously on any HidCmd).
        let wait = if state.transport.is_some() {
            Duration::from_millis(45)
        } else {
            Duration::from_millis(1500)
        };
        match cmd_rx.recv_timeout(wait) {
            Ok(cmd) => {
                if !state.handle_cmd(cmd) {
                    break;
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                if state.transport.is_some() {
                    state.poll_live_reports();
                }
            }
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}
