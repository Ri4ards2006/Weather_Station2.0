# Weather_Station2.0 — `no_std` Rust Core (`feat/rust-port`)

Zero-allocation `#![no_std]` Rust core porting the Arduino V1.3/V1.4 sensor parsing, alarm state thresholds (`triggerAlarm`), `SET:` RTC parser, legacy `Serial1` encoder, and ESP32 MQTT telemetry payload encoder.

## Host Verification (No Hardware Required)

```bash
cd firmware-rs
cargo test
```

## Flashing to ESP32 (`esp-hal` + `embassy`)

> Hardware is not attached during CI/host verification; flash from a workstation with an ESP32 connected over USB:

```bash
# 1. Install ESP32 toolchain & flasher
cargo install espup espflash
espup install
source ~/export-esp.sh

# 2. Flash to connected ESP32 (adjust target for esp32 / esp32s3 / esp32c3)
espflash flash --monitor target/xtensa-esp32-none-elf/release/weather-station-esp32
```
