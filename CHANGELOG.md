# Changelog

All notable changes to **OpenShark** are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.0] - 2026-12-25

### Added
- **Clean Room Minimalist Brand Identity:** New original electric-blue "O + Fin" SVG logo (`assets/openshark-logo.svg`, `assets/openshark-mark.svg`, `assets/openshark-wordmark.svg`) and multi-resolution Windows `.ico` embedded into the binary via `build.rs`.
- **100% Native Vector SVG Icon System:** Replaced all platform-dependent Unicode glyphs with 43 monochrome Clean Room SVGs (`src/ui/components/icons.rs`) plus bespoke per-model silhouette icons (`src/ui/components/device_icons.rs`) in the top bar and peripheral switcher.
- **Model-Accurate Mouse Stage Silhouettes:** Dedicated procedural geometry for Attack Shark R2 (CNC magnesium diamond/triangle cutouts), Attack Shark R3 (CNC magnesium hexagonal lattice), Attack Shark R1 & X11 (asymmetric right-handed ergonomic), Ajazz AJ159 Pro (claw rear hump), VXE R1 Pro (sculpted trigger grooves), and real top vs. underside DPI button layouts.
- **Dynamic Conditional Top-Bar Battery Gauge:** Proportional vector battery indicator with charging bolt, color thresholds, and click-to-open Power settings — displayed only when the active mouse reports live battery telemetry.
- **Windows Native Polish:**
  - `windows_subsystem = "windows"` in release builds (no background CMD window on launch) with automatic `AttachConsole` when invoked with CLI flags.
  - Unified transparent titlebar with custom Windows min/max/close controls.
  - Cross-platform config storage (`%APPDATA%\OpenShark\config.json` on Windows, `$XDG_CONFIG_HOME/openshark` or `~/.config/openshark` on Linux).
  - Native Windows Sound Mixer / Sound Devices shortcuts in Audio view.
  - Built-in **HID & System Diagnostics** modal with one-click clipboard copy.
- **Productivity & Editing Upgrades:**
  - Undo / Redo (`Ctrl+Z` / `Ctrl+Y`), Discard pending changes, and global keyboard shortcuts (`Ctrl+S`, `Ctrl+R`, `Ctrl+K`, `Ctrl+1..5`).
  - Inline numeric editing for DPI values and macro step delays, FPS DPI quick presets (`400/800/1600/3200`), and root-captured smooth slider dragging.
  - Macro Studio v2 with true `KeyDown`/`KeyUp` chord recording, safety key-release on stop, duration bars, macro cloning, and destructive action confirmation modals.
  - Per-device isolated profile buckets with transparent v1 → v2 config migration.
  - Responsive layouts for both `1120×700` and minimum `980×640` windows (including all 15 columns on the QMK/VIA & Hall-Effect keyboard stage).
- **Architecture & Testing:** Structured localized `OpenSharkError` (`thiserror`), modularized `src/cli/`, `src/ui/app/`, `src/ui/chrome/`, `src/ui/components/`, `src/ui/stage/`, shared `Arc<DeviceRegistry>`, adaptive HID worker polling, and 37 unit tests with strict `clippy -D warnings`.

## [0.1.0] - 2026-11-21

### Added
- Initial Rust + GPUI desktop configurator and CLI driver for Attack Shark X6 (`0x1D57:0xFA60` / `0xFA61`).
- DPI stages, PAW3395 sensor controls, polling rate, RGB lighting, 7-button remapping, macro upload, onboard slots (`M1..M5`), and Linux `uaccess` udev rules.
