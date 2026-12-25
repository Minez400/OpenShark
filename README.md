<p align="center">
  <img src="assets/openshark-social-preview.png" alt="OpenShark — Native Rust + GPUI Peripheral Studio" width="920" />
</p>

<p align="center">
  <img src="https://img.shields.io/badge/version-0.2.0-00A6FF?style=flat-square" alt="Version 0.2.0" />
  <img src="https://img.shields.io/badge/rust-2024%20edition-orange?style=flat-square" alt="Rust 2024" />
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20Linux-22C55E?style=flat-square" alt="Windows and Linux" />
  <img src="https://img.shields.io/badge/license-MIT-blue?style=flat-square" alt="MIT License" />
  <img src="https://img.shields.io/badge/policy-Clean%20Room-00B8FC?style=flat-square" alt="Clean Room" />
</p>

<p align="center">
  <a href="#why-openshark">Why OpenShark</a> ·
  <a href="#screenshots">Screenshots</a> ·
  <a href="#supported-hardware-catalog">Supported Devices</a> ·
  <a href="#installation--building">Installation</a> ·
  <a href="#cli-usage">CLI</a> ·
  <a href="#architecture">Architecture</a> ·
  <a href="#troubleshooting">Troubleshooting</a> ·
  <a href="#trademark--non-affiliation-disclaimer">Disclaimer</a>
</p>

**OpenShark** is a fast, native, open-source desktop configurator and CLI driver for **Attack Shark** and compatible gaming peripherals, built in **Rust + GPUI** (`gpui-ce`) with zero Electron bloat, zero telemetry, and strict **Clean Room** engineering.

> [!WARNING]
> **Hardware Safety Notice:** OpenShark communicates directly with USB HID devices using independently documented wire protocols. While every write path enforces strict bounds clamping and safety checks, direct hardware communication always carries inherent risk. This software is provided **"AS IS"** under the [MIT License](LICENSE) — use at your own risk.

---

## Why OpenShark?

- **Native Speed, Zero Bloat:** Single GPU-accelerated Rust binary built with `gpui-ce` — instant startup, tiny memory footprint, no Electron runtime, no background updater services, and no mandatory cloud account.
- **100% Offline & Private:** Zero network requests, zero telemetry, and zero root/administrator privileges required at runtime.
- **Cross-Platform Parity (Windows & Linux):** Unified transparent titlebar, embedded native icon, zero background CMD window on Windows (with seamless CLI stdout/stderr attachment), and least-privilege `uaccess` USB rules on Linux.
- **Strict Clean Room Engineering:** Built exclusively from neutral wire-protocol specifications (`docs/protocols/*.md`) and 100% original vector geometry. No proprietary binaries, vendor assets, or decompiled code exist anywhere in this repository.

---

## Highlights

- **100% Clean Room Vector UI & Model-Accurate Silhouettes:**
  - 43 crisp monochrome SVG icons plus bespoke per-model miniature peripheral icons.
  - Procedural top-down mouse silhouettes reflecting real chassis shapes (CNC magnesium diamond/hex cutouts on R2/R3, ergonomic contours on R1/X11, claw hump on AJ159 Pro, trigger grooves on VXE R1 Pro, and accurate top vs. underside DPI layouts).
- **Full Hardware Control & Live Sync:**
  - **Sensitivity & Sensor:** Up to 6 DPI stages (`50 – 42,000 DPI`), inline numeric DPI editing, FPS quick presets (`400/800/1600/3200`), per-stage LED colors, polling rates (`125 – 8000 Hz`), LOD (`0.7 / 1 / 2 mm`), Debounce, Ripple Control, Angle Snap, and Motion Sync.
  - **Interactive Button Mapping:** CAD-style callouts with bidirectional hover/selection, left-click safety lock, Easy Aim (DPI hold), keyboard shortcuts with live capture + HID search, media/OS actions, and macro bindings.
  - **RGB Lighting & Power:** Live 30 fps GPU lighting preview, 6×2 color picker with HEX copy, conditional dynamic top-bar battery gauge, LED idle sleep, and deep sleep timers.
  - **Macro Studio v2:** Real `KeyDown`/`KeyUp` chord recording, safety key-release on stop, visual step duration bars, inline delay editing, JSON import/export, and direct flash upload.
  - **Productivity:** Undo/Redo (`Ctrl+Z`/`Ctrl+Y`), Discard Changes, per-device isolated profiles (`M1..M5`), bilingual **Português (BR) / English** UI, built-in HID Diagnostics modal, and global keyboard shortcuts.
- **Multi-Peripheral Architecture:**
  - Declarative `devices/*.toml` catalog covering mice (Beken HID v1 & CompX HID), QMK/VIA keyboards (plus local Hall-Effect / Rapid Trigger UI preview), and system audio (PipeWire on Linux, native mixer shortcuts on Windows).

---

## Screenshots

| Sensitivity & DPI Studio (Attack Shark X6) | CNC Magnesium Exoskeleton (Attack Shark R2) |
| :---: | :---: |
| ![Attack Shark X6 DPI](docs/screenshots/dpi-x6.png) | ![Attack Shark R2 Magnesium](docs/screenshots/mouse-r2-magnesium.png) |

| Interactive Button Map | Peripheral Switcher (`Ctrl+K`) |
| :---: | :---: |
| ![Button Map](docs/screenshots/buttons-map.png) | ![Peripheral Switcher](docs/screenshots/device-switcher.png) |

---

## Supported Hardware Catalog

| Peripheral | Family / Protocol | Max DPI / Layout | Max Polling | Status |
| --- | --- | --- | --- | --- |
| **Attack Shark X6** | [Beken HID v1](docs/protocols/beken-hid-v1.md) (`0x1D57`) | 26,000 DPI · Dual Top DPI | 1000 Hz | Live Verified (USB + 2.4G) |
| **Attack Shark X3 / X8 / X11 / R1** | [Beken HID v1](docs/protocols/beken-hid-v1.md) (`0x1D57`) | 18k – 26k DPI | 1000 Hz | Driver Implemented |
| **Attack Shark R2 / R3 / X3 Pro** | [CompX HID](docs/protocols/compx-hid.md) (`0x3554`) | 26k – 42k DPI | 4000 – 8000 Hz | Driver Implemented |
| **Ajazz AJ159 Pro / VXE R1 Pro** | [CompX HID](docs/protocols/compx-hid.md) (`0x3554`) | 26,000 DPI | 4000 – 8000 Hz | Driver Implemented |
| **QMK / VIA Keyboards (K86, Generic)** | [VIA Raw HID](docs/protocols/via-raw-hid.md) (`0xFF60`) | 65% / 75% · 4 Layers | — | Driver Implemented |
| **Attack Shark X68 HE** | Hall-Effect Keyboard | 65% · Rapid Trigger | — | UI Preview (wire spec pending) |
| **Headsets & Audio** | PipeWire (`wpctl`) / Windows | Sinks & Microphones | — | Native Linux / OS Shortcuts Win |

> [!TIP]
> You can add or test custom peripheral descriptors **without recompiling** by placing `.toml` files in your user `devices/` directory (see **Diagnostics** or `Ctrl+K` for the active path on your OS).

---

## Installation & Building

### Prerequisites
- **Rust** toolchain (`1.85+`, Edition 2024)
- **Windows:** MSVC Build Tools + Windows SDK (`rc.exe` is required to embed `assets/openshark.ico`)
- **Linux (Debian/Ubuntu):**
  ```bash
  sudo apt-get install -y pkg-config libudev-dev libhidapi-dev \
    libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev \
    libxcb1-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
    libfontconfig1-dev libvulkan-dev libasound2-dev
  ```

### Build & Run
```bash
# Run unit tests & strict linter
cargo test
cargo clippy --all-targets -- -D warnings

# Build optimized release binary
cargo build --release

# Launch GUI
cargo run --release
```

### Linux USB Permissions (`udev`)
Linux restricts `/dev/hidraw*` to `root` by default. Install the least-privilege `uaccess` rule (never `0666`) and replug your USB cable or 2.4GHz receiver:

```bash
sudo install -Dm644 udev/99-openshark.rules /etc/udev/rules.d/99-openshark.rules
sudo udevadm control --reload-rules && sudo udevadm trigger
```

---

## Keyboard Shortcuts (GUI)

| Shortcut | Action |
| --- | --- |
| `Ctrl+S` | Apply pending changes to device flash |
| `Ctrl+R` | Re-read live settings from connected hardware |
| `Ctrl+Z` / `Ctrl+Y` | Undo / Redo profile edits |
| `Ctrl+K` | Open Peripheral Switcher modal |
| `Ctrl+1` … `Ctrl+5` | Switch active tab (DPI, Buttons, Lighting, Macros, System) |
| `Escape` | Close active modal or cancel inline edit |

---

## CLI Usage

```bash
openshark status
openshark probe
openshark read
openshark set-dpi --stage 2 --dpi 1600 --active 2
openshark set-rate 1000
openshark set-sensor --lod 1 --debounce 6 --motion-sync true
openshark set-light --mode static --color 00A6FF --brightness 6
openshark set-sleep --light-off 1 --deep-sleep 10
openshark set-button forward shortcut:ctrl+c
openshark profile export my-profile.json
openshark udev-rules
```

---

## Architecture

OpenShark enforces strict separation between declarative hardware specs, wire protocols, HID transports, and UI rendering:

```text
devices/                 Declarative TOML descriptors (mice, keyboards, headsets)
docs/protocols/          Clean Room wire-protocol specifications (Step 1)
src/
├── core/                Domain specs, DeviceRegistry, typed OpenSharkError, paths, MockHidIo
├── protocol/            Pure byte codecs (Beken HID v1, HID keycodes, macro codec)
├── drivers/             Independent device drivers (CompX HID, QMK/VIA, PipeWire)
├── hid/                 USB transport & adaptive background worker
├── cli/                 Subcommands & human/JSON terminal output
└── ui/                  GPUI desktop studio (app, chrome, components, panels, stage)
udev/                    Least-privilege Linux udev rules (TAG+="uaccess")
```

Configuration files are stored locally using native OS conventions:
- **Windows:** `%APPDATA%\OpenShark\config.json`
- **Linux:** `$XDG_CONFIG_HOME/openshark/config.json` (defaults to `~/.config/openshark/config.json`)

---

## Troubleshooting

- **Linux says `Permission denied` on `/dev/hidraw*`:** Install `udev/99-openshark.rules` as shown above, reload `udevadm`, and **unplug/replug** your mouse or wireless dongle.
- **2.4GHz wireless mouse shows as disconnected:** Wake the mouse by clicking any button or moving it, then press `Ctrl+R` to re-sync. Some mice stop responding to HID feature requests while in deep sleep.
- **Need to report a hardware issue or request a model?** Open the **Diagnostics** modal from the bottom-left sidebar (or run `openshark probe`) and paste the output into a GitHub Issue.

---

## Clean Room Policy, Security & Contributing

- **Clean Room Policy:** [CLEAN_ROOM.md](CLEAN_ROOM.md)
- **Contributing Guide:** [CONTRIBUTING.md](CONTRIBUTING.md)
- **Code of Conduct:** [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)
- **Security Policy:** [SECURITY.md](SECURITY.md)
- **Changelog:** [CHANGELOG.md](CHANGELOG.md)

---

## Trademark & Non-Affiliation Disclaimer

OpenShark is an **independent, community-developed open-source project**. It is **not** affiliated with, endorsed by, sponsored by, or officially connected with **Attack Shark**, **Ajazz**, **VXE**, **PixArt**, **Beken**, **CompX**, or **QMK / VIA**.

All product names, trademarks, registered trademarks, and hardware model identifiers mentioned in this repository are the property of their respective owners and are used strictly for nominative identification and hardware interoperability purposes.

## License

Licensed under the [MIT License](LICENSE).
