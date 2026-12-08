#!/usr/bin/env python3
"""Static & smoke checks for Arduino Mega 2560 V1.4 firmware sketches.

Verifies:
1. All hardware pin #define assignments in V1.4 sketches are unique (no pin contention).
2. BUZZER is assigned to a free non-SPI digital pin (not Mega 2560 SPI pins 50-53).
3. setup() initializes buses, GPIO pinMode, BMP280, RTC, and TFT display before
   performing sensor reads or rendering the UI.
"""

from pathlib import Path
import re
import unittest

REPO_ROOT = Path(__file__).resolve().parent.parent
V14_SKETCHES = [
    REPO_ROOT
    / "firmware/main/V1.4/v1.4_1_Screen_SM_Output/V1.4_Screen_Output_SM/V1.4_Screen_Output_SM.ino",
    REPO_ROOT
    / "firmware/main/V1.4/v1.4_1_Screen/V1.4_ScreenOutput/V1.4_ScreenOutput.ino",
]
V14_SM_SKETCH = V14_SKETCHES[0]

PIN_MACROS = {
    "TRIG_PIN",
    "ECHO_PIN",
    "LED_GREEN",
    "LED_YELLOW",
    "LED_RED",
    "BUZZER",
    "BUTTON_PIN",
    "MQ135_PIN",
    "TFT_CS",
    "TFT_RS",
    "TFT_RST",
    "BACKLIGHT",
}
MEGA_SPI_PINS = {"50", "51", "52", "53"}

DEFINE_RE = re.compile(r"^\s*#define\s+([A-Z0-9_]+)\s+([A-Za-z0-9_]+)", re.MULTILINE)


def strip_comments(source: str) -> str:
    source = re.sub(r"/\*.*?\*/", "", source, flags=re.DOTALL)
    return re.sub(r"//[^\n]*", "", source)


def extract_pin_defines(source: str) -> dict[str, str]:
    pins: dict[str, str] = {}
    for name, value in DEFINE_RE.findall(strip_comments(source)):
        if name in PIN_MACROS:
            pins[name] = value
    return pins


def extract_function_body(source: str, func_name: str) -> str:
    clean = strip_comments(source)
    match = re.search(rf"\bvoid\s+{re.escape(func_name)}\s*\(\s*\)\s*\{{", clean)
    if not match:
        raise AssertionError(f"Function {func_name}() not found")
    start = match.end()
    depth = 1
    idx = start
    while idx < len(clean) and depth > 0:
        if clean[idx] == "{":
            depth += 1
        elif clean[idx] == "}":
            depth -= 1
        idx += 1
    if depth != 0:
        raise AssertionError(f"Unbalanced braces in {func_name}()")
    return clean[start : idx - 1]


class TestV14ArduinoFirmware(unittest.TestCase):
    def test_v14_pin_assignments_are_unique_and_buzzer_is_non_spi(self) -> None:
        for sketch in V14_SKETCHES:
            with self.subTest(sketch=sketch.name):
                self.assertTrue(sketch.is_file(), f"Missing sketch: {sketch}")
                pins = extract_pin_defines(sketch.read_text(encoding="utf-8"))
                self.assertEqual(
                    set(pins.keys()),
                    PIN_MACROS,
                    f"Missing expected pin macros in {sketch.name}",
                )

                # Verify no two peripherals share the same pin.
                seen: dict[str, str] = {}
                for macro, pin in pins.items():
                    self.assertNotIn(
                        pin,
                        seen,
                        f"Pin contention in {sketch.name}: {macro} and {seen.get(pin)} both use pin {pin}",
                    )
                    seen[pin] = macro

                # Verify BUZZER is on a non-SPI digital pin and distinct from TFT_CS.
                self.assertNotIn(
                    pins["BUZZER"],
                    MEGA_SPI_PINS,
                    f"BUZZER must not use Mega 2560 SPI pins (50-53), got {pins['BUZZER']}",
                )
                self.assertNotEqual(pins["BUZZER"], pins["TFT_CS"])

    def test_v14_sm_setup_initializes_hardware_before_reads_and_ui(self) -> None:
        body = extract_function_body(
            V14_SM_SKETCH.read_text(encoding="utf-8"), "setup"
        )

        wire_pos = body.find("Wire.begin(")
        trig_mode_pos = body.find("pinMode(TRIG_PIN")
        echo_mode_pos = body.find("pinMode(ECHO_PIN")
        bmp_begin_pos = body.find("bmp.begin(")
        rtc_begin_pos = body.find("rtc.begin(")
        tft_begin_pos = body.find("tft.begin(")
        display_width_pos = body.find("displayWidth =")

        temp_read_pos = body.find("bmp.readTemperature(")
        press_read_pos = body.find("bmp.readPressure(")
        dist_read_pos = body.find("measureDistanceCM(")
        mq_read_pos = body.find("analogRead(MQ135_PIN)")
        ui_update_pos = body.find("updateWeatherUI(")

        for label, pos in [
            ("Wire.begin", wire_pos),
            ("pinMode(TRIG_PIN)", trig_mode_pos),
            ("pinMode(ECHO_PIN)", echo_mode_pos),
            ("bmp.begin", bmp_begin_pos),
            ("rtc.begin", rtc_begin_pos),
            ("tft.begin", tft_begin_pos),
            ("displayWidth", display_width_pos),
            ("bmp.readTemperature", temp_read_pos),
            ("bmp.readPressure", press_read_pos),
            ("measureDistanceCM", dist_read_pos),
            ("analogRead(MQ135_PIN)", mq_read_pos),
            ("updateWeatherUI", ui_update_pos),
        ]:
            self.assertGreaterEqual(pos, 0, f"{label} not found in setup()")

        # I2C must be initialized before I2C sensors.
        self.assertLess(wire_pos, bmp_begin_pos)
        self.assertLess(wire_pos, rtc_begin_pos)

        # BMP280 must be initialized before temperature/pressure reads.
        self.assertLess(bmp_begin_pos, temp_read_pos)
        self.assertLess(bmp_begin_pos, press_read_pos)

        # Ultrasonic GPIO modes must be configured before distance measurement.
        self.assertLess(trig_mode_pos, dist_read_pos)
        self.assertLess(echo_mode_pos, dist_read_pos)

        # TFT display and geometry must be initialized before UI rendering.
        self.assertLess(tft_begin_pos, ui_update_pos)
        self.assertLess(display_width_pos, ui_update_pos)

        # All initial sensor reads must occur before initial UI rendering.
        self.assertLess(temp_read_pos, ui_update_pos)
        self.assertLess(press_read_pos, ui_update_pos)
        self.assertLess(dist_read_pos, ui_update_pos)
        self.assertLess(mq_read_pos, ui_update_pos)


if __name__ == "__main__":
    unittest.main()
