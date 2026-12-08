[English](../../v1.1/README.md) | 简体中文

# WeatherStation 2.0 — 主控节点（v1.1）

## 概述

`v1.1` 将架构调整为单主控直连传感器的模式：Arduino 主控直接读取 BMP280 温压传感器、HC-SR04 超声波测距模块与 DS3231 实时时钟，通过 USB 串口打印监测数据，并支持经由 `Serial1` 向外部设备转发原始帧。

---

## 核心特性

- **BMP280**：采集环境温度（°C）与大气压（hPa）。
- **DS3231 RTC**：高精度实时时钟，支持断电检测（`lostPower()`）以及串口命令校时（`SET:YYYY-MM-DD HH:MM:SS`）。
- **HC-SR04 超声波**：非接触测距（cm），25 ms 超时处理。
- **串口调试输出**：每 2 秒在 `Serial`（`115200` 波特率）格式化输出读数。
- **可选 `Serial1` 转发**：以 `9600` 波特率输出原始数据，供无线模块或外接显示器读取。

---

## 硬件引脚分配（v1.1）

| 组件 | Arduino 引脚 |
|---|---|
| BMP280 `SDA` | `SDA`（Mega `20`） |
| BMP280 `SCL` | `SCL`（Mega `21`） |
| DS3231 `SDA` | `SDA`（Mega `20`） |
| DS3231 `SCL` | `SCL`（Mega `21`） |
| HC-SR04 `TRIG` | `52` |
| HC-SR04 `ECHO` | `53` |

> **依赖库**：`Wire.h`、`Adafruit_BMP280.h`、`RTClib.h`。建议使用 Arduino Mega 2560（提供硬件 `Serial1`）。

---

## 使用方式

1. 连接硬件并将 `firmware/main/V1.1/` 中的草图烧录至开发板。
2. 打开串口监视器，设置波特率为 `115200`。
3. 系统每 2 秒自动刷新一次读数。
4. 如需手动校时，通过串口发送：

```text
SET:2025-11-03 12:34:56
```

---

## 运行机制与输出示例

- `loop()` 持续监听串口输入，检测到 `SET:` 前缀时调用 `parseAndSetRTC()` 更新时钟。
- 每 2 秒轮询一次 BMP280 与 HC-SR04，并在控制台输出如下格式：

```text
🌡 Temperature: 23.5 °C
🌬 Pressure: 1013.2 hPa
📏 Distance: 55.2 cm
⏰ Time: 12:34:56
Unix Time: 1730541296
```

- 超声波使用 `pulseIn`（25 ms 超时），返回值小于 `0` 表示未收到有效回波。
- BMP280 与 DS3231 共用硬件 I2C 总线；若 RTC 检测到断电会打印告警提示。
