[English](../../v1.2/README.md) | 简体中文

# WeatherStation 2.0 — 主控节点（v1.2）

**实时环境监测与自动告警系统**

---

## 概述

`v1.2` 在 `v1.1` 传感器采集与 RTC 对时的基础上，引入了完整的**视觉（三色交通灯 LED）与听觉（蜂鸣器）自动告警系统**，以及用于手动触发告警自检的物理测试按键。

---

## v1.2 核心增强

- **环境监测**：
  - **BMP280**（I2C `0x76`）：采集温度（°C）与大气压（hPa）。
  - **HC-SR04**（`TRIG=43`、`ECHO=42`）：超声波测距（cm），25 ms 超时返回 `-1`。
  - **DS3231 RTC**（I2C `0x68`）：高精度走时、断电告警与 `SET:YYYY-MM-DD HH:MM:SS` 串口对时。
- **自动告警系统**（对应 `V1.2_SP_Alarm_System.ino` 实际引脚）：
  - **严重告警（红灯 `49` + 蜂鸣器 `53`）**：当 `0 <= 距离 < 10 cm` 或 `温度 > 40 °C` 时触发，蜂鸣器输出 1000 Hz 提示音（500 ms）。
  - **警告状态（黄灯 `50`）**：当 `10 cm <= 距离 < 20 cm` 时触发。
  - **正常状态（绿灯 `51`）**：默认保持绿灯点亮。
- **手动自检按键（引脚 `26`）**：启用内部上拉（`INPUT_PULLUP`），接地按下时立即触发红灯与蜂鸣器测试，500 ms 后恢复绿灯。

---

## 串口监视器输出示例（`115200` 波特率）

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

// 当距离 < 10 cm 时触发严重告警：
🔔 Alarm aktiv: Entfernung zu gering!
----------- Messdaten -----------
🌡 Temperatur: 25.3 °C
🌬 Luftdruck:  1012.8 hPa
📏 Entfernung: 8.9 cm
⏰ Zeit:       09:30:07
--------------------------------

// 按下测试按键时：
🔔 Button gedrückt: Test-Alarm!
```

---

## 排查与注意事项

- **I2C 冲突排查**：BMP280 与 DS3231 共用 I2C 总线；若无法识别，请使用 I2C 扫描草图确认设备地址。
- **RTC 断电走时**：未安装 CR2032 电池时，`rtc.lostPower()` 会上报断电警告，安装电池后通过 `SET:` 重新校时即可。
- **LED 与蜂鸣器**：LED 为高电平有效（`HIGH` 点亮），注意串联限流电阻；如需调整提示音频率或时长，可修改 `triggerAlarm()` 中的 `tone()` 参数。
- **超声波测距上限**：25 ms 超时对应约 400 cm 上限，如需更长量程可增大 `measureDistanceCM()` 中的 `pulseIn` 超时值。
- **按键接线**：将按键两端分别接至引脚 `26` 与 `GND`，无需外接上拉电阻。

---

## 版本演进

- **v1.1**：基础传感器采集与串口/`Serial1` 数据输出。
- **v1.2**：引入交通灯 LED、蜂鸣器告警、自动阈值判定及测试按键。
- **后续版本**：`V1.3` 增加 MQ-135 空气质量传感器，`V1.4` 集成 TFT 显示，`firmware-rs` 提供 `#![no_std]` Rust 核心实现（详见仓库根目录 [README.zh-CN.md](../../../README.zh-CN.md)）。
