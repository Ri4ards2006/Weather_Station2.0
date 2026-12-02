#![cfg_attr(not(test), no_std)]

use core::fmt::Write;

/// Alarm severity levels matching `V1.3_ImprovedVersion_GasSensor.ino::triggerAlarm()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlarmLevel {
    Normal,   // Green LED
    Warning,  // Yellow LED
    Critical, // Red LED + 1 kHz Buzzer
}

impl AlarmLevel {
    pub const fn as_str(self) -> &'static str {
        match self {
            AlarmLevel::Normal => "normal",
            AlarmLevel::Warning => "warning",
            AlarmLevel::Critical => "critical",
        }
    }
}

/// Parsed RTC date/time from `SET:YYYY-MM-DD HH:MM:SS`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RtcDateTime {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

/// Unified sensor snapshot matching V1.3/V1.4 hardware (BMP280 + HC-SR04 + MQ-135).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SensorReading {
    pub temp_c: f32,
    pub pressure_hpa: f32,
    pub distance_cm: f32,
    pub mq135_raw: u16,
}

/// Exact parity with Arduino `measureDistanceCM()` (pulseIn timeout 25000 us).
pub fn echo_us_to_distance_cm(duration_us: u32) -> f32 {
    if duration_us == 0 {
        -1.0
    } else {
        ((duration_us as f32) * 0.0343) / 2.0
    }
}

/// Exact parity with `V1.3_ImprovedVersion_GasSensor.ino::triggerAlarm()`.
pub fn evaluate_alarm(r: &SensorReading) -> AlarmLevel {
    let bad_air = r.mq135_raw >= 700;
    let warn_air = r.mq135_raw >= 400 && r.mq135_raw < 700;
    let close_obj = r.distance_cm >= 0.0 && r.distance_cm < 10.0;
    let warn_dist = r.distance_cm >= 0.0 && r.distance_cm < 20.0;
    let hot_temp = !r.temp_c.is_nan() && r.temp_c > 40.0;

    if bad_air || close_obj || hot_temp {
        AlarmLevel::Critical
    } else if warn_air || warn_dist {
        AlarmLevel::Warning
    } else {
        AlarmLevel::Normal
    }
}

/// Exact parity with `parseAndSetRTC("SET:YYYY-MM-DD HH:MM:SS")`.
pub fn parse_rtc_set_cmd(line: &str) -> Option<RtcDateTime> {
    let body = line.trim().strip_prefix("SET:")?;
    if !body.is_ascii() || body.len() < 19 {
        return None;
    }
    let b = body.as_bytes();
    if b[4] != b'-' || b[7] != b'-' || b[10] != b' ' || b[13] != b':' || b[16] != b':' {
        return None;
    }
    let year: u16 = body[0..4].parse().ok()?;
    let month: u8 = body[5..7].parse().ok()?;
    let day: u8 = body[8..10].parse().ok()?;
    let hour: u8 = body[11..13].parse().ok()?;
    let minute: u8 = body[14..16].parse().ok()?;
    let second: u8 = body[17..19].parse().ok()?;
    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || hour > 23
        || minute > 59
        || second > 59
    {
        return None;
    }
    Some(RtcDateTime {
        year,
        month,
        day,
        hour,
        minute,
        second,
    })
}

/// Fixed-capacity `no_std` string buffer for zero-heap MQTT/Serial1 encoding.
pub struct FixedBuf<const N: usize> {
    buf: [u8; N],
    len: usize,
}

impl<const N: usize> FixedBuf<N> {
    pub const fn new() -> Self {
        Self {
            buf: [0u8; N],
            len: 0,
        }
    }

    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.buf[..self.len]
    }
}

impl<const N: usize> Default for FixedBuf<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> Write for FixedBuf<N> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let bytes = s.as_bytes();
        if self.len + bytes.len() > N {
            return Err(core::fmt::Error);
        }
        self.buf[self.len..self.len + bytes.len()].copy_from_slice(bytes);
        self.len += bytes.len();
        Ok(())
    }
}

/// Encodes legacy Arduino `Serial1` lines (`TEMP:/PRESS:/DIST:/MQ135:`).
pub fn encode_serial1_frame(r: &SensorReading) -> FixedBuf<128> {
    let mut out = FixedBuf::<128>::new();
    let _ = writeln!(out, "TEMP:{:.2}", r.temp_c);
    let _ = writeln!(out, "PRESS:{:.2}", r.pressure_hpa);
    let _ = writeln!(out, "DIST:{:.2}", r.distance_cm);
    let _ = writeln!(out, "MQ135:{}", r.mq135_raw);
    out
}

/// Encodes MQTT topic `weather/<node_id>/telemetry` and JSON payload (zero heap!).
pub fn encode_mqtt_telemetry(node_id: &str, r: &SensorReading) -> (FixedBuf<64>, FixedBuf<256>) {
    let mut topic = FixedBuf::<64>::new();
    let _ = write!(topic, "weather/{node_id}/telemetry");

    let alarm = evaluate_alarm(r);
    let mut payload = FixedBuf::<256>::new();
    let _ = write!(
        payload,
        "{{\"node\":\"{}\",\"temp_c\":{:.2},\"pressure_hpa\":{:.2},\"distance_cm\":{:.2},\"mq135\":{},\"alarm\":\"{}\"}}",
        node_id, r.temp_c, r.pressure_hpa, r.distance_cm, r.mq135_raw, alarm.as_str()
    );
    (topic, payload)
}

/// IEEE CRC-32 over raw bytes (no_std).
pub fn crc32_bytes(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ 0xEDB8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    crc ^ 0xFFFF_FFFF
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alarm_thresholds_match_arduino_v13_exactly() {
        // Normal
        let ok = SensorReading {
            temp_c: 22.5,
            pressure_hpa: 1013.25,
            distance_cm: 45.0,
            mq135_raw: 280,
        };
        assert_eq!(evaluate_alarm(&ok), AlarmLevel::Normal);

        // Warning via MQ135 (400..699)
        let warn_mq = SensorReading {
            mq135_raw: 400,
            ..ok
        };
        assert_eq!(evaluate_alarm(&warn_mq), AlarmLevel::Warning);

        // Warning via distance (10..19.99)
        let warn_dist = SensorReading {
            distance_cm: 15.0,
            ..ok
        };
        assert_eq!(evaluate_alarm(&warn_dist), AlarmLevel::Warning);

        // Critical via MQ135 (>= 700), close object (< 10), or temp (> 40)
        assert_eq!(
            evaluate_alarm(&SensorReading {
                mq135_raw: 700,
                ..ok
            }),
            AlarmLevel::Critical
        );
        assert_eq!(
            evaluate_alarm(&SensorReading {
                distance_cm: 9.9,
                ..ok
            }),
            AlarmLevel::Critical
        );
        assert_eq!(
            evaluate_alarm(&SensorReading { temp_c: 40.1, ..ok }),
            AlarmLevel::Critical
        );
        // Sensor timeout (-1.0 cm) must NOT trigger close_obj alarm
        assert_eq!(
            evaluate_alarm(&SensorReading {
                distance_cm: -1.0,
                ..ok
            }),
            AlarmLevel::Normal
        );
    }

    #[test]
    fn rtc_parser_and_hcsr04_math() {
        let dt = parse_rtc_set_cmd("SET:2026-12-02 23:55:10").unwrap();
        assert_eq!(
            (dt.year, dt.month, dt.day, dt.hour, dt.minute, dt.second),
            (2026, 12, 2, 23, 55, 10)
        );
        assert!(parse_rtc_set_cmd("BAD:2026-12-02 23:55:10").is_none());
        assert_eq!(echo_us_to_distance_cm(0), -1.0);
        assert!((echo_us_to_distance_cm(1000) - 17.15).abs() < 1e-4);
    }

    #[test]
    fn golden_parity_serial1_and_mqtt_payload_hash() {
        let cases = [
            SensorReading {
                temp_c: 22.50,
                pressure_hpa: 1013.25,
                distance_cm: 45.00,
                mq135_raw: 280,
            },
            SensorReading {
                temp_c: 26.80,
                pressure_hpa: 1009.40,
                distance_cm: 15.50,
                mq135_raw: 450,
            },
            SensorReading {
                temp_c: 42.10,
                pressure_hpa: 998.00,
                distance_cm: 8.20,
                mq135_raw: 760,
            },
        ];
        let mut combined = String::new();
        for c in &cases {
            let s1 = encode_serial1_frame(c);
            let (topic, payload) = encode_mqtt_telemetry("station-01", c);
            combined.push_str(s1.as_str());
            combined.push_str(topic.as_str());
            combined.push('|');
            combined.push_str(payload.as_str());
            combined.push('\n');
        }
        let golden = std::fs::read_to_string("../tests/golden/weather_v13_parity.txt").unwrap();
        assert_eq!(combined, golden, "Parity mismatch against golden vectors");
        let crc = crc32_bytes(combined.as_bytes());
        assert_eq!(crc, 0x6b6f_c99f, "Parity CRC-32 mismatch (got 0x{crc:08x})");
    }

    #[test]
    fn fuzz_rtc_set_parser_100k_inputs_no_panic() {
        // Regression test: multi-byte UTF-8 after SET: previously panicked on byte-index slice!
        assert!(parse_rtc_set_cmd("SET:2026-12-02 23:55:äöü").is_none());
        assert!(parse_rtc_set_cmd("SET:🌦🌦🌦🌦🌦🌦🌦🌦").is_none());
        assert!(parse_rtc_set_cmd("SET:2026-00-10 12:00:00").is_none());
        assert!(parse_rtc_set_cmd("SET:2026-13-10 12:00:00").is_none());
        assert!(parse_rtc_set_cmd("SET:2026-12-32 12:00:00").is_none());
        assert!(parse_rtc_set_cmd("SET:2026-12-02 24:00:00").is_none());

        let alphabet = b"SET:0123456789- :abcXYZ\x00\n\r\t";
        let mut rng: u64 = 0xDEADBEEF_20261203;
        let mut buf = String::with_capacity(40);
        for i in 0..100_000u32 {
            buf.clear();
            if i % 3 == 0 {
                buf.push_str("SET:");
            }
            rng = rng
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let len = ((rng >> 32) % 32) as usize;
            for _ in 0..len {
                rng ^= rng << 13;
                rng ^= rng >> 7;
                rng ^= rng << 17;
                if (rng & 0x1F) == 0 {
                    buf.push('ä');
                } else {
                    buf.push(alphabet[(rng as usize) % alphabet.len()] as char);
                }
            }
            if let Some(dt) = parse_rtc_set_cmd(&buf) {
                assert!((1..=12).contains(&dt.month));
                assert!((1..=31).contains(&dt.day));
                assert!(dt.hour <= 23 && dt.minute <= 59 && dt.second <= 59);
            }
        }
    }
}
