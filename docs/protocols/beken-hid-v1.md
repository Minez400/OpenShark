# Beken HID v1 Mouse Wire Protocol Specification

Independent interoperability specification describing the USB HID Feature & Interrupt reports used by Beken-based wireless/wired gaming mice (starting with Attack Shark X6).

## 1. USB Identification & Interfaces

| Mode | VID | PID | Runtime Device ID (`Report 0x0B`) | Config Usage Page | Status Listener Usage Page |
| :--- | :---: | :---: | :---: | :---: | :---: |
| USB Wired | `0x1D57` | `0xFA61` | `129` (`0x81`) | `0x000B` | `0x000A` |
| 2.4GHz Dongle | `0x1D57` | `0xFA60` | `131` (`0x83`) | `0x000B` | `0x000A` |

On Linux `hidraw`, both usage pages share Interface 2 (`/dev/hidraw*`).

## 2. Feature Report Lengths & Staging Handshake (`Report 0xA0`)

| Report ID | USB Descriptor Length | Logical Staging Length | Purpose |
| :---: | :---: | :---: | :--- |
| `0xA0` | `8` | — | Read staging request / readiness poll |
| `0x0B` | `8` | `8` | Firmware version & runtime device ID |
| `0x0C` | `6` | `9` (read) / `10` (write) | Active onboard profile slot (`1..=5`) |
| `0x04` | `52` | `56` | DPI stages, colors, active stage, indicator, sensor flags |
| `0x05` | `13` | `15` | Lighting mode/speed/brightness/RGB, sleep timers, debounce |
| `0x06` | `9` | `9` | Polling rate (`125/250/500/1000 Hz`) |
| `0x08` | `59` | `59` | 18-slot button keymap |
| `0x09` | `64` | `64` / `12` | Macro upload (3 chunks, 128-byte payload) |

### Staged Read Procedure
1. `SET_FEATURE(0xA0)`: `[0xA0, report_id, logical_len_lo, logical_len_hi, profile_id, 0, 0, 0]` (`profile_id = 0` for `0x0B`, `1` for `0x0C`, `1..=5` otherwise).
2. Poll `GET_FEATURE(0xA0)` until `buf[1] == 0x01`.
3. Issue `GET_FEATURE(report_id)` with exact USB descriptor length.

### Write Pacing & ACK
After `SET_FEATURE`, firmware emits an interrupt ACK on `Report 0x03` (`[0x03, 0x10, 0x50, 0x00, report_id, ...]`). Flash writes require settling time between consecutive writes (faster over USB wired, longer over 2.4GHz — especially for the 3 macro flash chunks of `Report 0x09`).

## 3. Report Layouts

### `0x0B` — Firmware Version & Device ID (8 bytes)
- `buf[2]`: major version, `buf[3]`: minor version (`"{major}.{minor:02}"`).
- `buf[4]`: runtime device ID (`129` wired / `131` 2.4GHz).

### `0x0C` — Active Onboard Profile (6 bytes)
- **Write**: `[0x0C, 10, slot, !slot, 5, 250]` (`slot` in `1..=5`).
- **Read reply**: `[0x0C, 11, 1, slot, !slot, 5]` (active slot at `buf[3]`, bitwise complement at `buf[4]`).

### `0x04` — DPI & Sensor Configuration (52 bytes)
- `buf[0] = 0x04`, `buf[1] = 56`, `buf[2] = profile_slot (1..=5)`.
- `buf[3] = (lod << 4) | ripple_control` (`lod`: `0 = 1 mm`, `1 = 2 mm`).
- `buf[4] = (angle_snap << 4) | motion_sync`.
- `buf[5]`: enabled DPI stages bitmask (`(1 << count) - 1`, `count` in `1..=6`).
- `buf[6..8] = 0`.
- `buf[8 + i]` / `buf[16 + i]` (`i` in `0..6`): 16-bit little-endian raw DPI `raw = (dpi / 50) - 1` (`50..=26000`, step `50`). Note `50 DPI` encodes as `(0, 0)`.
- `buf[24]`: 1-based active DPI stage (`1..=6`).
- `buf[25 + 3*i .. +3]`: stage `i` RGB color.
- `buf[49]`: DPI LED indicator behavior (`1 = Normal`, `2 = Breath`, `3 = Always On`).
- `buf[50..52]`: big-endian 16-bit sum of `buf[3..50]`.

### `0x05` — Lighting, Sleep & Debounce (13 bytes)
- `buf[0] = 0x05`, `buf[1] = 15`, `buf[2] = profile_slot (1..=5)`.
- `buf[3] = mode << 4` where `mode`: `0=Off, 1=Static, 2=Breathing, 3=Neon, 4=ColorBreathing, 5=StaticDpi, 6=BreathingDpi`.
- `wire_speed = 9 - ui_speed` (`1..=8`, inverted); `wire_brightness = ui_brightness` for `Static`, else `8`.
- `sleep2 = deep_sleep_minutes (1..=60)`.
- `buf[4] = (wire_speed & 0x0F) | (sleep2 & 0xF0)`.
- `buf[5] = (wire_brightness & 0x0F) | ((sleep2 & 0x0F) << 4)`.
- `buf[6..9]`: RGB color.
- `buf[9]`: LED idle off timer in minutes (`1..=60`).
- `buf[10]`: `ceil(key_response_ms / 2)` (`4..=50 ms`, step `2 ms`).
- `buf[11..13]`: big-endian 16-bit sum of `buf[3..11]`.

### `0x06` — Polling Rate (9 bytes)
- `[0x06, 9, profile_slot, wire_rate, !wire_rate, 0, 0, 0, 0]`
- `wire_rate`: `1 = 1000 Hz`, `2 = 500 Hz`, `4 = 250 Hz`, `8 = 125 Hz`.

### `0x08` — 18-Slot Button Keymap (59 bytes)
- `buf[0] = 0x08`, `buf[1] = 59`, `buf[2] = profile_slot`.
- Slots `0..18` at `buf[3 + 3*i .. +3]` = `(type_id, code1, code2)`:
  - Standard physical slots: `0=Left, 1=Right, 2=Middle, 4=DPI+, 5=DPI-, 6=Forward, 7=Backward, 16=ScrollDown, 17=ScrollUp`.
  - Shortcuts: `(17, modifier_mask, hid_usage)`.
  - Macros: `(18, 0, slot_index + 1)` — bound to the physical button's 1-based slot index.
- `buf[57..59]`: big-endian 16-bit sum of `buf[3..57]`.

### `0x09` — Macro Payload (3 × 64-byte packets, 128-byte payload)
- Packet header: `[0x09, 4 + data_len, button_slot_1based, chunk_idx]` (`data_len = 60, 60, 8`).
- Payload (128 bytes): `buf[0] = playback_mode (0..=2)`, `buf[4] = repeat_count (>=1)`, `buf[24..26] = action_count (<=50)`, `buf[26..126] = 2-byte action pairs (bit7=KeyUp, bits0..6=ticks*10ms in 1..=127; byte1=HID usage or 241..=245 for mouse buttons; long delays >1270 ms append `(blocks_200ms, 0x03)`), `buf[126..128]` = big-endian 16-bit sum of `buf[0..126]`.
- Keymap `0x08` must be written before uploading `0x09` for the corresponding button slot.

## 4. Asynchronous Interrupt Events (`Report 0x03`)

Received on the `0x000A` / `hidraw` interrupt stream as `[0x03, 0x10, opcode, param0, param1, ...]`:

| Opcode | Meaning | Parameters |
| :---: | :--- | :--- |
| `0x10` | Physical DPI stage changed (or idle heartbeat if `0`) | `param0`: 1-based stage (`1..=8`) |
| `0x20` | Physical polling rate changed | `param0`: wire rate (`1/2/4/8`) |
| `0x40` / `0x41` | Battery state + level | `param0`: `1=Discharging, 2=Full, 3=Charging`; `param1`: `1..=10` (×10%) |
| `0x50` | Configuration write ACK | `param0`: status (`0 = OK`); `param1`: report ID |
| `0x60` | Battery level update | `param0`: `1..=10` (×10%) |
| `0x70` | Physical LED mode changed | `(param0 >> 4) & 0x0F`: `LightMode` |
| `0x80` | Physical onboard profile changed | `param0`: slot (`1..=5`) |
