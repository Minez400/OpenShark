use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use crate::core::paths::user_devices_dir as core_user_devices_dir;
use crate::core::spec::{DeviceSpec, UsbMatch};

/// Built-in declarative device descriptors (embedded at compile time, zero runtime file dependency).
const BUILTIN_DESCRIPTORS: &[&str] = &[
    // Mice — Beken HID v1
    include_str!("../../devices/mice/attack-shark-x6.toml"),
    include_str!("../../devices/mice/attack-shark-x3.toml"),
    include_str!("../../devices/mice/attack-shark-x11.toml"),
    include_str!("../../devices/mice/attack-shark-r1.toml"),
    include_str!("../../devices/mice/attack-shark-x8.toml"),
    // Mice — CompX HID (4K / 8K multi-brand)
    include_str!("../../devices/mice/attack-shark-x3-pro.toml"),
    include_str!("../../devices/mice/attack-shark-r2.toml"),
    include_str!("../../devices/mice/attack-shark-r3.toml"),
    include_str!("../../devices/mice/vxe-r1-pro.toml"),
    include_str!("../../devices/mice/ajazz-aj159-pro.toml"),
    // Keyboards — Open QMK/VIA + Hall-Effect
    include_str!("../../devices/keyboards/qmk-via-generic.toml"),
    include_str!("../../devices/keyboards/attack-shark-x68-he.toml"),
    include_str!("../../devices/keyboards/attack-shark-k86.toml"),
    // Headsets & Audio — Linux PipeWire
    include_str!("../../devices/headsets/pipewire-usb-audio.toml"),
];

/// Registry of all known peripherals (built-in TOML descriptors + optional user overrides in
/// `~/.config/openshark/devices/*.toml`).
#[derive(Debug, Clone)]
pub struct DeviceRegistry {
    specs: Vec<DeviceSpec>,
}

impl DeviceRegistry {
    pub fn load() -> Self {
        let mut by_id: BTreeMap<String, DeviceSpec> = BTreeMap::new();

        for raw in BUILTIN_DESCRIPTORS {
            let spec = toml::from_str::<DeviceSpec>(raw)
                .expect("built-in device TOML descriptor must parse cleanly");
            by_id.insert(spec.id.clone(), spec);
        }

        // Load user-supplied TOML descriptors without requiring recompilation.
        if let Some(dir) = Self::user_devices_dir()
            && let Ok(entries) = fs::read_dir(dir)
        {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|s| s.to_str()) == Some("toml")
                    && let Ok(raw) = fs::read_to_string(&path)
                    && let Ok(spec) = toml::from_str::<DeviceSpec>(&raw)
                {
                    by_id.insert(spec.id.clone(), spec);
                }
            }
        }

        Self {
            specs: by_id.into_values().collect(),
        }
    }

    pub fn load_shared() -> Arc<Self> {
        Arc::new(Self::load())
    }

    pub fn user_devices_dir() -> Option<PathBuf> {
        Some(core_user_devices_dir())
    }

    pub fn all_specs(&self) -> &[DeviceSpec] {
        &self.specs
    }

    /// Returns the default preview spec when running offline (Attack Shark X6).
    pub fn default_spec(&self) -> DeviceSpec {
        self.specs
            .iter()
            .find(|s| s.id == "attack-shark-x6")
            .or_else(|| self.specs.first())
            .cloned()
            .expect("at least one built-in device descriptor must be embedded")
    }

    /// Matches a USB `(vid, pid)` against all registered descriptors.
    pub fn match_usb(&self, vid: u16, pid: u16) -> Vec<(&DeviceSpec, &UsbMatch)> {
        let mut out = Vec::new();
        for spec in &self.specs {
            for usb in &spec.usb {
                if usb.vid == vid && usb.pid == pid {
                    out.push((spec, usb));
                }
            }
        }
        out
    }

    /// Disambiguates models sharing a common VID:PID using the firmware's runtime device ID.
    pub fn resolve_runtime(&self, vid: u16, pid: u16, runtime_id: u8) -> Option<&DeviceSpec> {
        let matches = self.match_usb(vid, pid);
        matches
            .iter()
            .find(|(_, usb)| usb.runtime_device_id == Some(runtime_id))
            .or_else(|| matches.first())
            .map(|(spec, _)| *spec)
    }

    /// Generates least-privilege Linux `udev` rules (`TAG+="uaccess"`, never `MODE="0666"`)
    /// covering every USB VID:PID in the registry.
    pub fn generate_udev_rules(&self) -> String {
        let mut out = String::from(
            "# OpenShark — Auto-generated Linux udev rules (least-privilege uaccess)\n\
             # Install:\n\
             #   openshark udev-rules | sudo tee /etc/udev/rules.d/99-openshark.rules >/dev/null\n\
             #   sudo udevadm control --reload-rules && sudo udevadm trigger\n\n",
        );

        let mut seen: BTreeMap<(u16, u16), Vec<String>> = BTreeMap::new();
        for spec in &self.specs {
            for usb in &spec.usb {
                let entry = seen.entry((usb.vid, usb.pid)).or_default();
                let name = spec.display_name();
                if !entry.contains(&name) {
                    entry.push(name);
                }
            }
        }

        for ((vid, pid), names) in seen {
            out.push_str(&format!("# {}\n", names.join(", ")));
            out.push_str(&format!(
                "ACTION==\"add|change\", SUBSYSTEM==\"hidraw\", ATTRS{{idVendor}}==\"{vid:04x}\", ATTRS{{idProduct}}==\"{pid:04x}\", TAG+=\"uaccess\"\n"
            ));
        }

        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::spec::{DeviceKind, DriverFamily};

    #[test]
    fn loads_builtin_x6_descriptor_and_resolves_ids() {
        let reg = DeviceRegistry::load();
        let x6 = reg.default_spec();
        assert_eq!(x6.id, "attack-shark-x6");
        assert_eq!(x6.kind, DeviceKind::Mouse);
        assert_eq!(x6.driver, DriverFamily::BekenHidV1);
        assert_eq!(x6.capabilities.dpi_max, 26_000);
        assert_eq!(x6.capabilities.onboard_profiles, 5);
        assert_eq!(x6.capabilities.supported_polling_rates().len(), 4);
        assert_eq!(x6.capabilities.supported_light_modes().len(), 7);

        let matched = reg.match_usb(0x1D57, 0xFA60);
        assert!(matched.iter().any(|(s, _)| s.id == "attack-shark-x6"));
        assert_eq!(
            reg.resolve_runtime(0x1D57, 0xFA60, 131)
                .map(|s| s.id.as_str()),
            Some("attack-shark-x6")
        );
        assert!(reg.all_specs().len() >= 14);
        assert!(
            reg.match_usb(0x3554, 0xF510)
                .iter()
                .any(|(s, _)| s.id == "attack-shark-r2")
        );
        assert!(reg.all_specs().iter().any(|s| s.id == "qmk-via-generic"));
        assert!(reg.all_specs().iter().any(|s| s.id == "pipewire-usb-audio"));
    }

    #[test]
    fn generated_udev_rules_use_uaccess_only() {
        let reg = DeviceRegistry::load();
        let rules = reg.generate_udev_rules();
        assert!(rules.contains("ATTRS{idVendor}==\"1d57\""));
        assert!(rules.contains("ATTRS{idProduct}==\"fa60\""));
        assert!(rules.contains("ATTRS{idProduct}==\"fa61\""));
        assert!(rules.contains("ATTRS{idVendor}==\"3554\""));
        assert!(rules.contains("ATTRS{idProduct}==\"f510\""));
        assert!(rules.contains("TAG+=\"uaccess\""));
        assert!(!rules.contains("0666"));
    }
}
