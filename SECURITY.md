# Security Policy

## Supported Versions

| Version | Supported |
| --- | :---: |
| `0.2.x` | Yes |
| `< 0.2.0` | No |

## Architecture & Threat Model

OpenShark communicates locally with USB HID peripherals over OS-native HID interfaces (`hidraw` on Linux, native HID API on Windows) and stores user profiles locally in standard OS configuration directories.

- **Zero Network Access:** OpenShark makes zero outbound or inbound network connections.
- **Zero Elevated Privileges at Runtime:** OpenShark never requests administrator/root privileges.
- **Hardware Safety Bounds:** All protocol codecs clamp DPI values, polling rates, LOD modes, debounce timers, macro chunk sizes, and button indices before transmitting HID feature reports to onboard flash.

## Least-Privilege Linux Permissions

The bundled `udev` rules (`udev/99-openshark.rules` and `openshark udev-rules`) strictly scope device access by `idVendor` and `idProduct` using `TAG+="uaccess"`. World-writable permissions (`MODE="0666"`) are never used and are rejected by CI and unit tests.

## Reporting a Vulnerability

If you discover a security or hardware-safety issue (such as unsafe HID buffer parsing, path traversal during JSON/TOML import/export, or command execution bugs):

1. **Do not** open a public GitHub issue with exploit details.
2. Submit a report privately using **GitHub Security Advisories** ("Report a vulnerability" in the repository's **Security** tab).
3. Include reproduction steps, affected OS/version, and impact assessment.

We aim to acknowledge good-faith reports within **72 hours** and coordinate a fix before public disclosure.
