# Clean Room Engineering Policy

OpenShark is an independent, open-source **cross-platform (Windows & Linux)** peripheral configurator and CLI driver developed strictly under **Clean Room** engineering principles for hardware interoperability.

## Interoperability Purpose

All protocol specifications and drivers in this repository are developed exclusively through black-box wire-level observation and open standards for the purpose of enabling cross-platform interoperability on legally owned hardware.

## Core Rules

1. **No Proprietary Code, Binaries, or Vendor Assets:**
   - Do **not** commit, copy, or redistribute vendor executables (`.exe`, `.dll`, `.msi`), installer archives (`.zip`, `.rar`, `.7z`), Electron/ASAR bundles, firmware blobs, decompiled code, vendor XML/JS scripts, or vendor artwork/photos/logos.
   - All brand identity, icons, and device illustrations in `assets/` and `src/ui/` must be 100% original vector geometry authored specifically for OpenShark.
   - CI enforces an automated **Clean Room Guard** that rejects forbidden binary extensions and unsafe `udev` permissions on every push and pull request.
2. **Two-Step Interoperability Workflow:**
   - **Step 1 — Wire-Protocol Specification (`docs/protocols/*.md`):** Document only observable USB/HID wire behavior (Report IDs, buffer lengths, byte layouts, checksum formulas, ACK timing, and public USB HID descriptors) captured via Linux `usbmon` + Wireshark, Windows `USBPcap` + Wireshark, `lsusb -v`, or open specifications (e.g., USB HID Usage Tables, QMK/VIA).
   - **Step 2 — Independent Implementation (`src/` & `devices/*.toml`):** Write Rust codecs, drivers, and declarative TOML descriptors exclusively from `docs/protocols/*.md`, and verify with mock-transport unit tests (`MockHidIo`) plus live hardware testing.
   - **Planned Driver Families:** Placeholder `DriverFamily` enum variants in `src/core/spec.rs` must never include hardcoded protocol payloads until a matching wire specification is documented in `docs/protocols/`.
3. **Least-Privilege Linux Access (`udev`):**
   - Always scope `udev` rules strictly by `idVendor` and `idProduct`.
   - Use `TAG+="uaccess"` so `systemd-logind` grants `/dev/hidraw*` access only to the active local desktop session — never use world-writable `MODE="0666"`.
4. **Nominative Fair Use Only:**
   - Hardware brand and model names (e.g., Attack Shark, Ajazz, VXE) may appear strictly to identify compatible devices. Never imply official affiliation, sponsorship, or endorsement.

## How to Capture a New Device Safely

### On Linux (`usbmon` + Wireshark)

```bash
# 1. Inspect HID interfaces and descriptors
openshark probe

# 2. Load kernel USB monitor and identify bus number
sudo modprobe usbmon
lsusb

# 3. Capture isolated single-setting changes in Wireshark on usbmon<BUS>
#    (e.g., change DPI 800 -> 1600, toggle Motion Sync, change LED color)
# 4. Document only neutral byte layouts in docs/protocols/<family>.md
# 5. Add a declarative descriptor in devices/<category>/<model>.toml
```

### On Windows (`USBPcap` + Wireshark)

```powershell
# 1. Inspect HID interfaces, Usage Pages, and VID/PID
.\openshark.exe probe

# 2. Capture isolated single-setting USB HID transfers with Wireshark + USBPcap
# 3. Document neutral byte layouts in docs/protocols/<family>.md (no vendor code/assets)
# 4. Implement and test against MockHidIo before testing on live hardware
```
