# Protocol Specification: `via-raw-hid` (QMK / VIA Open Standard)

> **Clean Room Notice:** QMK Firmware and the VIA Raw HID protocol are open-source specifications. This reference documents the wire format implemented in `src/drivers/via_keyboard.rs`.

---

## 1. USB HID Transport

- **Discovery:** Any USB HID keyboard exposing the standard QMK Raw HID interface:
  - **Usage Page:** `0xFF60`
  - **Usage ID:** `0x0061`
- **Frame Size:** 32-byte Raw HID reports (on Linux `hidraw`, writes prepend Report ID `0x00` -> 33 bytes total; reads return 32 bytes).
- **Compatibility:** Vendor-agnostic — works across Attack Shark VIA-capable keyboards and hundreds of QMK/VIA mechanical keyboards from any brand.

---

## 2. Command IDs

| ID | Name | Request Payload (`bytes[1..]`) | Response Payload (`bytes[1..]`) |
| :--- | :--- | :--- | :--- |
| `0x01` | `GET_PROTOCOL_VERSION` | *(none)* | `[ver_hi, ver_lo]` (big-endian `u16`, e.g., `0x000B` = v11, `0x000C` = v12) |
| `0x04` | `DYNAMIC_KEYMAP_GET_KEYCODE` | `[layer, row, col]` | `[layer, row, col, kc_hi, kc_lo]` (QMK 16-bit keycode) |
| `0x05` | `DYNAMIC_KEYMAP_SET_KEYCODE` | `[layer, row, col, kc_hi, kc_lo]` | Echo of written request |
| `0x07` | `CUSTOM_SET_VALUE` | `[channel_id, value_id, value...]` | Echo |
| `0x08` | `CUSTOM_GET_VALUE` | `[channel_id, value_id]` | `[channel_id, value_id, value...]` |
| `0x09` | `CUSTOM_SAVE` | `[channel_id]` | Echo (commits channel settings to EEPROM) |
| `0x11` | `DYNAMIC_KEYMAP_GET_LAYER_COUNT` | *(none)* | `[layer_count]` |
| `0x12` | `DYNAMIC_KEYMAP_GET_BUFFER` | `[offset_hi, offset_lo, size]` | `[offset_hi, offset_lo, size, data...]` |
| `0x13` | `DYNAMIC_KEYMAP_SET_BUFFER` | `[offset_hi, offset_lo, size, data...]` | Echo |

---

## 3. Custom Channels (VIA Protocol v11+)

| Channel ID | Subsystem | Value IDs |
| :--- | :--- | :--- |
| `0x01` | `QMK_BACKLIGHT` | `1` Brightness (`0..255`), `2` Effect |
| `0x02` | `QMK_RGBLIGHT` | `1` Brightness, `2` Effect, `3` Speed, `4` Color (`[hue, sat]`) |
| `0x03` | `QMK_RGB_MATRIX` | `1` Brightness (`0..255`), `2` Effect (`0..N`), `3` Speed (`0..255`), `4` Color (`[hue, sat]`) |

All colors use QMK's 8-bit HSV representation (`hue: 0..=255`, `sat: 0..=255`), converted cleanly to/from RGB in OpenShark's UI.
