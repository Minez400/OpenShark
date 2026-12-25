# Contributing to OpenShark

Thank you for your interest in contributing to **OpenShark**! All contributors are expected to uphold our [Code of Conduct](CODE_OF_CONDUCT.md) and our [Clean Room Policy](CLEAN_ROOM.md).

## Clean Room Policy (Required)

All contributions **must** strictly follow [CLEAN_ROOM.md](CLEAN_ROOM.md):
- Never commit proprietary vendor binaries, drivers, installers, extracted assets, or decompiled code.
- All device silhouettes, icons, and illustrations must be original vector geometry.
- Document new USB/HID wire protocols in `docs/protocols/<family>.md` before implementing drivers.
- Linux `udev` rules must remain least-privilege (`TAG+="uaccess"` scoped by `idVendor`/`idProduct`, never `MODE="0666"`).

## Workflow & Conventions

1. **Branching:** Always create a focused branch from `main` (e.g., `feat/compx-r2-battery`, `fix/via-hsv-rounding`, `docs/beken-v1-ack`).
2. **Commits:** Use [Conventional Commits](https://www.conventionalcommits.org/) (`feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `chore:`).
3. **Architecture & Code Quality:**
   - Keep modules cohesive and separated by responsibility (`core/`, `protocol/`, `drivers/`, `hid/`, `cli/`, `ui/`).
   - Use structured `OpenSharkError` variants instead of untyped strings or silent error swallowing.
   - Never add `#[allow(...)]` attributes to silence compiler or Clippy warnings.
   - Write mock-transport unit tests (`MockHidIo`) for all protocol encoding/decoding and capability clamping logic.

## Adding a New Peripheral

1. Add a declarative TOML descriptor under `devices/mice/`, `devices/keyboards/`, or `devices/headsets/` (or test locally in your user `devices/` folder without recompiling).
2. Choose the closest `silhouette` and `top_dpi_layout` (`dual-top`, `single-top`, or `bottom-only`).
3. Include USB VID/PID entries and hardware capabilities (`dpi_max`, `polling_rates`, `lod_mm`, `light_modes`, `physical_button_slots`).
4. If adding a new USB VID/PID, regenerate/update `udev/99-openshark.rules` using `openshark udev-rules`.
5. Add unit tests for any new protocol encoding/decoding or capability edge cases.

## Local Development Checks

Before opening a pull request, ensure all checks pass with zero warnings:

```bash
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
```

### Build Prerequisites
- **Rust:** `1.85+` (Edition 2024)
- **Windows:** MSVC Build Tools + Windows SDK (`rc.exe` for embedding `assets/openshark.ico`)
- **Linux:** `pkg-config`, `libudev-dev`, `libhidapi-dev`, `libxkbcommon-dev`, `libwayland-dev`, `libxcb1-dev`, `libvulkan-dev`
