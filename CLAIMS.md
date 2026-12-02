# CLAIMS — Weather_Station2.0 (`feat/rust-port`)

| Claim | Beleg-Pfad | Status |
| :--- | :--- | :--- |
| `#![no_std]` Rust core compiles and passes host unit tests | `firmware-rs/src/lib.rs` (`cargo test`: 3/3) | OK |
| Alarm thresholds (`triggerAlarm`), `SET:` RTC parser & `Serial1` format match Arduino V1.3 | `firmware/main/V1.3/.../V1.3_ImprovedVersion_GasSensor.ino`, `tests/golden/weather_v13_parity.txt` | OK *(wird in WP3 zusätzlich per `g++`-Referenz gehärtet)* |
| ESP32 `esp-hal` + `embassy` flashing | `firmware-rs/README.md` | ABGESCHWÄCHT *(nur Flash-Doku; keine ESP32-Hardware angeschlossen, kein Xtensa-Flash durchgeführt)* |
