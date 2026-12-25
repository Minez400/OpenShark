# Protocol Specification: `compx-hid` (Clean Room Wire Reference)

> **Clean Room Notice:** This specification documents neutral USB HID framing observed in publicly documented Linux open-source peripheral utilities (`CX52850` / `BK3633` wireless mouse platforms). It contains no proprietary code, binary data, or vendor symbols.

---

## 1. USB HID Transport

- **Common Vendor IDs:** `0x3554` (and compatible OEM VIDs such as `0x25A7`)
- **Common Product IDs:**
  - `0xF50D` — 1K Hz 2.4 GHz wireless receiver
  - `0xF50F` — Wired USB-C interface
  - `0xF510` — High-rate 4K / 8K Hz wireless receiver
- **HID Interface:** Vendor-defined command channel (`Usage Page 0xFF02`, `Usage 0x0002`, Report ID `0x08`)
- **Frame Size:** Fixed **17 bytes** (`[0x08, op, ctx, addr_hi, addr_lo, len, data[0..10], checksum]`)

---

## 2. Frame Layout & Checksum

| Byte(s) | Field | Description |
| :--- | :--- | :--- |
| `0` | `report_id` | Always `0x08` |
| `1` | `opcode` | Command opcode (`0x04` battery/status, `0x07` write EEPROM/register, `0x08` read EEPROM/register) |
| `2` | `ctx` | Context/status byte (`0x00` on host request) |
| `3` | `addr_hi` | 16-bit big-endian memory address high byte |
| `4` | `addr_lo` | 16-bit big-endian memory address low byte |
| `5` | `len` | Payload length (`0..=10`) |
| `6..15` | `data` | Up to 10 bytes of command/register payload (zero-padded) |
| `16` | `checksum` | `(0x55u8.wrapping_sub(sum(bytes[0..16])))` |

### Value / Inverse-Pair Convention
Several configuration registers store each setting as a 2-byte pair `(value, 0x55u8.wrapping_sub(value))` for EEPROM corruption resistance.

---

## 3. Core Opcodes & Registers

### 3.1 Battery & Connection Query (`opcode = 0x04`)
- Request: `[0x08, 0x04, 0x00, 0x00, 0x00, 0x00, ...zeros..., chk]`
- Response payload (`data[0..4]`):
  - `data[0]`: Battery level percentage (`0..=100`)
  - `data[1]`: Charging indicator (`0x01` = charging, `0x00` = discharging/idle)
  - `data[2..4]`: Optional battery voltage in millivolts (big-endian `u16`)

### 3.2 Register Read (`opcode = 0x08`) / Write (`opcode = 0x07`)
- **`0x0000` (Polling Rate, 2 bytes):** `[rate_code, 0x55 - rate_code]`
  - `0x08` = 125 Hz, `0x04` = 250 Hz, `0x02` = 500 Hz, `0x01` = 1000 Hz
  - High-rate 4K/8K dongles: `0x10` = 2000 Hz, `0x20` = 4000 Hz, `0x40` = 8000 Hz
- **`0x0002` (DPI Stage Count, 2 bytes):** `[count, 0x55 - count]` (`1..=6`)
- **`0x0004` (Active DPI Stage, 2 bytes):** `[index, 0x55 - index]` (`0..count-1`)
- **`0x000A` (LOD Height, 2 bytes):** `[lod_code, 0x55 - lod_code]` (`1` = 1 mm, `2` = 2 mm; `0` = 0.7 mm on PAW3950)
- **`0x00A9` (Debounce, 2 bytes):** `[ms, 0x55 - ms]`
- **`0x00AB` (Motion Sync, 2 bytes):** `[0|1, 0x55 - val]`
- **`0x00AF` (Angle Snap, 2 bytes):** `[0|1, 0x55 - val]`
- **`0x00B1` (Ripple Control, 2 bytes):** `[0|1, 0x55 - val]`
