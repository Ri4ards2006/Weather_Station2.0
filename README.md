English | [简体中文](README.zh-CN.md)

# WeatherStation 2.0

**Real-Time Environmental Monitoring with Automated Alarms (Arduino Mega 2560 Firmware & `#![no_std]` Rust Core)**

---

## 1. Overview & Repository Layout

**WeatherStation 2.0** started as an Arduino-based environmental monitoring station and has evolved across firmware versions `v1.0` through `v1.4` alongside a zero-allocation `#![no_std]` Rust core (`firmware-rs`) that mirrors the Arduino `V1.3` sensor parsing, alarm thresholds, `SET:` RTC parser, legacy `Serial1` framing, and MQTT telemetry encoding.

```text
Weather_Station2.0/
├── firmware/
│   ├── main/                 # Versioned Arduino Mega 2560 sketches (v1.0 – V1.4)
│   └── Versions/             # Standalone sensor, GUI, and alarm test sketches
├── firmware-rs/              # Zero-allocation #![no_std] Rust core (weather-station-core)
├── tests/
│   ├── parity_cpp_ref.cpp    # Host-compilable C++ reference matching V1.3 logic
│   └── golden/               # Golden parity vectors (weather_v13_parity.txt)
├── docs/                     # Version docs, changelog, roadmap, and zh-CN mirrors
├── AUDIT.md                  # Codebase hardware & firmware audit notes
└── .github/workflows/        # CI workflows
```

### Core Capabilities

- **Environmental Sensing**:
  - **BMP280** (I2C `0x76`): Temperature (°C) and atmospheric pressure (hPa).
  - **HC-SR04** (Ultrasonic): Non-contact distance measurement (cm, 25 ms `pulseIn` timeout; returns `-1` on timeout).
  - **MQ-135** (`V1.3+` / Rust core): Analog air-quality raw ADC reading (`0–1023` on `A15`).
  - **DS3231 RTC** (I2C `0x68`): Battery-backed real-time clock with serial sync (`SET:YYYY-MM-DD HH:MM:SS`).
- **Automated Alarm System (`V1.2+` / Rust core)**: Traffic-light LEDs (Green / Yellow / Red), 1000 Hz active buzzer, and a manual test button (`INPUT_PULLUP`).
- **Data Output**:
  - USB `Serial` (`115200` baud) human-readable logs every 2 seconds.
  - `Serial1` (`9600` baud) raw key-value frames (`TEMP:`, `PRESS:`, `DIST:`, and `MQ135:` in `V1.3`).
  - Optional TFT output (`MCUFRIEND_kbv`) in `V1.4` (with `BUZZER` moved to pin `44` to avoid SPI-SS / `TFT_CS` contention on pin `53`).
  - MQTT topic & JSON payload encoding in `firmware-rs` (`weather/<node_id>/telemetry`).

---

## 2. Hardware Requirements & Verified Pinout (Arduino Mega 2560)

The table below reflects the actual pin definitions in `firmware/main/V1.2/V1.2_SP_Alarm_System/V1.2_SP_Alarm_System.ino`, `firmware/main/V1.3/V1.3_ImprovedVersion_GasSensor/V1.3_ImprovedVersion_GasSensor.ino`, and `firmware/main/V1.4/v1.4_1_Screen_SM_Output/V1.4_Screen_Output_SM/V1.4_Screen_Output_SM.ino`:

| Component | Model / Type | Interface | Arduino Mega Pin(s) | Notes |
|---|---|---|---|---|
| Microcontroller | Arduino Mega 2560 | — | — | Required for `Serial1`, `A15`, and GPIO pins `42–53` |
| Temperature & Pressure | BMP280 | I2C (`0x76`) | `SDA` (`20`), `SCL` (`21`) | Hardware I2C bus |
| Real-Time Clock | DS3231 | I2C (`0x68`) | `SDA` (`20`), `SCL` (`21`) | Shared I2C bus; CR2032 backup battery recommended |
| Ultrasonic Distance | HC-SR04 | GPIO | `43` (`TRIG`), `42` (`ECHO`) | 25 ms timeout (~400 cm max); returns `-1` on no echo (`V1.1` used `52`/`53`) |
| Air Quality (`V1.3+`) | MQ-135 | ADC | `A15` | Raw analog value `0–1023` |
| Traffic Light LEDs | Red / Yellow / Green | GPIO | `49` (Red), `50` (Yellow), `51` (Green) | Active-high (`HIGH` = ON); Green ON by default |
| Buzzer | Buzzer (`tone()`) | GPIO | `53` (`V1.2`/`V1.3`), `44` (`V1.4`) | 1000 Hz tone for 500 ms during critical alarms; reassigned to free non-SPI pin `44` in `V1.4` to avoid `TFT_CS`/SPI-SS contention |
| Test Button | Tactile Switch | GPIO | `26` | Wired to `GND` (`INPUT_PULLUP`); `LOW` = pressed |
| TFT Display (`V1.4`) | `MCUFRIEND_kbv` Shield | 8-bit Parallel | `TFT_CS=53`, `TFT_RS=9`, `TFT_RST=8`, `BACKLIGHT=13` | `TFT_CS` uses pin `53` without buzzer conflict (`BUZZER` moved to `44` in `V1.4`) |

> **Note on Schematics**: Dedicated KiCad/Fritzing wiring diagrams are not yet committed (`hardware/` currently contains only `.gitkeep`). See [AUDIT.md](AUDIT.md) for a full hardware and pinout audit across all legacy sketches.

---

## 3. Sensor & Alarm Logic

The system evaluates sensor readings every 2 seconds (`updateInterval = 2000` ms) and sets the alarm state as follows (exact parity between `V1.3` and `firmware-rs`):

| Alarm Level | Trigger Conditions | Visual Alert | Auditory Alert |
|---|---|---|---|
| **Critical** | `0 <= distance_cm < 10.0` **OR** `temp_c > 40.0` **OR** `mq135_raw >= 700` (`V1.3+`) | Red LED (`49`) ON | Buzzer (`53` in `V1.2`/`V1.3`, `44` in `V1.4`): 1000 Hz / 500 ms |
| **Warning** | `10.0 <= distance_cm < 20.0` **OR** `400 <= mq135_raw < 700` (`V1.3+`) | Yellow LED (`50`) ON | Off |
| **Normal** | All other readings (including HC-SR04 timeout `-1.0 cm`) | Green LED (`51`) ON | Off |

### Serial Commands & Example Output

Set the DS3231 RTC over USB Serial (`115200` baud):

```text
SET:2026-12-02 23:55:10
```

Example `Serial` output (`115200` baud):

```text
🌦 Wetterstation v1.2 startet...
✅ BMP280 verbunden
✅ RTC verbunden
Setup abgeschlossen.
Drücke Button zum Testen des Alarms.

----------- Messdaten -----------
🌡 Temperatur: 25.3 °C
🌬 Luftdruck:  1012.8 hPa
📏 Entfernung: 22.1 cm
⏰ Zeit:       09:30:05
--------------------------------

// During Critical Alarm (distance < 10 cm, temp > 40 °C, or MQ-135 >= 700):
🔔 Alarm aktiv: Entfernung zu gering!
----------- Messdaten -----------
🌡 Temperatur: 25.3 °C
🌬 Luftdruck:  1012.8 hPa
📏 Entfernung: 8.9 cm
⏰ Zeit:       09:30:07
--------------------------------
```

Example `Serial1` raw frame (`9600` baud, `V1.3`):

```text
TEMP:22.50
PRESS:1013.25
DIST:45.00
MQ135:280
```

---

## 4. Quick Start & Local Verification

### A. `#![no_std]` Rust Core (`firmware-rs`)

Requires Rust `1.80+` (`rustfmt` and `clippy` recommended). No hardware is needed for host verification:

```bash
cd firmware-rs
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

See [firmware-rs/README.md](firmware-rs/README.md) for ESP32 (`esp-hal` + `embassy`) flashing instructions.

### B. C++ Reference Parity Check

Verify bit-exact parity between the extracted Arduino `V1.3` C++ reference and `tests/golden/weather_v13_parity.txt`:

```bash
g++ -std=c++17 -Wall -Wextra -Werror tests/parity_cpp_ref.cpp -o /tmp/parity_cpp_ref
diff -u tests/golden/weather_v13_parity.txt <(/tmp/parity_cpp_ref)
rm -f /tmp/parity_cpp_ref
```

### C. Arduino Mega 2560 Firmware

1. Open the target sketch folder under `firmware/main/` (e.g., `firmware/main/V1.3/V1.3_ImprovedVersion_GasSensor/`) in Arduino IDE.
2. Select board **Arduino Mega or Mega 2560**.
3. Install required libraries via Library Manager:
   - `Adafruit BMP280 Library` (plus `Adafruit Unified Sensor`)
   - `RTClib`
   - For `V1.4`: `Adafruit GFX Library` and `MCUFRIEND_kbv`
4. Upload and open Serial Monitor at `115200` baud.

---

## 5. Troubleshooting

- **BMP280 / DS3231 Not Detected**: Both share the I2C bus (`SDA`/`SCL`). Verify wiring, power, and I2C addresses (`0x76` for BMP280, `0x68` for DS3231).
- **HC-SR04 Returns `-1`**: Echo timed out (> 25 ms, roughly > 400 cm) or sensor is disconnected. Adjust the `pulseIn` timeout (`25000` µs) in `measureDistanceCM()` if needed.
- **LED / Buzzer Not Responding**: Check pin mapping (`49`/`50`/`51` for LEDs; `53` for `BUZZER` in `V1.2`/`V1.3`, or `44` in `V1.4` where pin `53` is reserved for `TFT_CS`) and current-limiting resistors for LEDs.
- **RTC Resets on Power Loss**: Install a CR2032 backup battery in the DS3231 module and re-sync via `SET:YYYY-MM-DD HH:MM:SS`.

---

## 6. Documentation & Roadmap

- **Version Docs**: [v1.0](docs/v1.0/README.md) | [v1.1](docs/v1.1/README.md) | [v1.2](docs/v1.2/README.md)
- **Changelog**: [docs/ChangeLogs/ChangeLog.md](docs/ChangeLogs/ChangeLog.md)
- **Roadmap**: [docs/FutureVersionPlans/FutureVersionPlans.md](docs/FutureVersionPlans/FutureVersionPlans.md)
- **Rust Core**: [firmware-rs/README.md](firmware-rs/README.md)
- **Codebase Audit**: [AUDIT.md](AUDIT.md)

---

## 7. License & Credits

- **License**: MIT (declared in `firmware-rs/Cargo.toml`).
- **Arduino Libraries**: `Wire.h`, `Adafruit_BMP280.h` (MIT), `RTClib.h` (MIT), `Adafruit_GFX.h`, `MCUFRIEND_kbv`.
