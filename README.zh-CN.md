[English](README.md) | 简体中文

# WeatherStation 2.0

**具备自动告警能力的实时环境监测系统（Arduino Mega 2560 固件与 `#![no_std]` Rust 核心库）**

---

## 1. 项目概述与目录结构

**WeatherStation 2.0** 起初是一个基于 Arduino 的环境监测站，现已演进出 `v1.0` 至 `v1.4` 多代 Arduino Mega 2560 固件，并在 `firmware-rs/` 下提供零堆分配的 `#![no_std]` Rust 核心库（`weather-station-core`），与 Arduino `V1.3` 的传感器解析、告警阈值判定、`SET:` RTC 对时解析、`Serial1` 帧编码保持逐字节一致，同时补充了面向 ESP32 的 MQTT 遥测 JSON 编码能力。

```text
Weather_Station2.0/
├── firmware/
│   ├── main/                 # 按版本归档的 Arduino Mega 2560 主固件（v1.0 – V1.4）
│   └── Versions/             # 独立传感器、GUI 与告警子系统测试草图
├── firmware-rs/              # 零堆分配 #![no_std] Rust 核心库（weather-station-core）
├── tests/
│   ├── parity_cpp_ref.cpp    # 可在宿主机编译的 V1.3 C++ 参考实现
│   └── golden/               # 黄金一致性测试向量（weather_v13_parity.txt）
├── docs/                     # 版本说明、变更日志、演进路线及 zh-CN 中文镜像文档
├── AUDIT.md                  # 硬件引脚与固件现状审计记录
└── .github/workflows/        # GitHub Actions CI 流水线
```

### 核心特性

- **多传感器采集**：
  - **BMP280**（I2C 地址 `0x76`）：采集温度（°C）与大气压（hPa）。
  - **HC-SR04**（超声波）：非接触测距（cm），`pulseIn` 超时 25 ms，无回波时返回 `-1`。
  - **MQ-135**（`V1.3+` 及 Rust 核心库）：通过 `A15` 读取空气质量模拟原始值（`0–1023`）。
  - **DS3231 RTC**（I2C 地址 `0x68`）：支持纽扣电池断电走时保持与串口对时（`SET:YYYY-MM-DD HH:MM:SS`）。
- **自动告警系统（`V1.2+` 及 Rust 核心库）**：红/黄/绿三色交通灯 LED、1000 Hz 蜂鸣器以及手动测试按键（`INPUT_PULLUP`）。
- **多路数据输出**：
  - USB `Serial`（`115200` 波特率）：每 2 秒输出可读监测日志。
  - `Serial1`（`9600` 波特率）：输出 `TEMP:`、`PRESS:`、`DIST:`（`V1.3` 增加 `MQ135:`）原始键值帧，便于外接显示或网关转发。
  - `V1.4` 集成 `MCUFRIEND_kbv` TFT 屏显输出（`BUZZER` 已改接至非 SPI 空闲引脚 `44`，避免与 `53` 号 `TFT_CS`/SPI-SS 引脚冲突）。
  - `firmware-rs` 提供零堆分配 MQTT 主题与 JSON 载荷编码（`weather/<node_id>/telemetry`）。

---

## 2. 硬件依赖与实测引脚分配（Arduino Mega 2560）

下表严格对应 `firmware/main/V1.2/V1.2_SP_Alarm_System/V1.2_SP_Alarm_System.ino`、`V1.3_ImprovedVersion_GasSensor.ino` 与 `V1.4_Screen_Output_SM.ino` 中的代码定义：

| 模块 | 型号 / 类型 | 接口 | Arduino Mega 引脚 | 说明 |
|---|---|---|---|---|
| 主控板 | Arduino Mega 2560 | — | — | 需使用 `Serial1`、`A15` 及 `42–53` 号 GPIO |
| 温湿度/气压 | BMP280 | I2C（`0x76`） | `SDA`（`20`）、`SCL`（`21`） | 硬件 I2C 总线（仅测温度与气压，无湿度） |
| 实时时钟 | DS3231 | I2C（`0x68`） | `SDA`（`20`）、`SCL`（`21`） | 与 BMP280 共用 I2C；建议安装 CR2032 备用电池 |
| 超声波测距 | HC-SR04 | GPIO | `43`（`TRIG`）、`42`（`ECHO`） | 超时 25 ms（约 400 cm 上限），超时返回 `-1`（`V1.1` 为 `52`/`53`） |
| 空气质量（`V1.3+`） | MQ-135 | ADC | `A15` | 模拟原始值 `0–1023` |
| 交通灯 LED | 红 / 黄 / 绿 | GPIO | `49`（红）、`50`（黄）、`51`（绿） | 高电平有效（`HIGH` 点亮），默认绿灯常亮 |
| 蜂鸣器 | 有源/无源（`tone()`） | GPIO | `53`（`V1.2`/`V1.3`）、`44`（`V1.4`） | 严重告警时输出 1000 Hz 提示音（500 ms）；`V1.4` 改用非 SPI 空闲引脚 `44` 以消除与 `TFT_CS`/SPI-SS 的冲突 |
| 测试按键 | 轻触开关 | GPIO | `26` | 接 `GND`（`INPUT_PULLUP`），`LOW` 表示按下 |
| TFT 显示屏（`V1.4`） | `MCUFRIEND_kbv` 扩展板 | 8 位并口 | `TFT_CS=53`、`TFT_RS=9`、`TFT_RST=8`、`BACKLIGHT=13` | `TFT_CS` 独占 `53` 号引脚（`V1.4` 中 `BUZZER` 已移至 `44`） |

> **原理图说明**：仓库中尚未提交 KiCad / Fritzing 接线图（`hardware/` 目录目前仅有 `.gitkeep`）。各历史草图的完整引脚审计可查阅 [AUDIT.md](AUDIT.md)。

---

## 3. 传感器采样与告警逻辑

系统每 2 秒（`updateInterval = 2000` ms）轮询一次传感器并判定告警级别，`firmware-rs` 与 Arduino `V1.3` 保持完全一致：

| 告警级别 | 触发条件 | 视觉提示 | 声音提示 |
|---|---|---|---|
| **Critical（严重）** | `0 <= distance_cm < 10.0` **或** `temp_c > 40.0` **或** `mq135_raw >= 700`（`V1.3+`） | 红灯（`49`）亮 | 蜂鸣器（`V1.2`/`V1.3` 为 `53`，`V1.4` 为 `44`）：1000 Hz / 500 ms |
| **Warning（警告）** | `10.0 <= distance_cm < 20.0` **或** `400 <= mq135_raw < 700`（`V1.3+`） | 黄灯（`50`）亮 | 关闭 |
| **Normal（正常）** | 其余情况（含 HC-SR04 超时返回 `-1.0 cm`） | 绿灯（`51`）亮 | 关闭 |

### 串口对时与输出示例

通过 USB 串口（`115200` 波特率）发送以下指令可校准 DS3231 时钟：

```text
SET:2026-12-02 23:55:10
```

`Serial`（`115200` 波特率）输出示例：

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
```

`Serial1`（`9600` 波特率，`V1.3`）原始数据帧格式：

```text
TEMP:22.50
PRESS:1013.25
DIST:45.00
MQ135:280
```

---

## 4. 快速开始与本地验证

### A. `#![no_std]` Rust 核心库（`firmware-rs`）

依赖 Rust `1.80+`（建议安装 `rustfmt` 与 `clippy`），无需连接硬件即可在宿主机完成全部单元测试与一致性校验：

```bash
cd firmware-rs
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

> **国内开发者提示**：`firmware-rs` 核心库无第三方 crate 依赖，可直接离线编译测试；如需安装 `espup` / `espflash` 工具链，可配置 `RUSTUP_DIST_SERVER`、`RUSTUP_UPDATE_ROOT` 及 Cargo 镜像源（如 `rsproxy.cn` 或清华源）加速下载。ESP32（`esp-hal` + `embassy`）烧录步骤见 [firmware-rs/README.md](firmware-rs/README.md)。

### B. C++ 参考实现一致性校验

验证从 Arduino `V1.3` 提取的 C++ 参考代码与黄金向量 `tests/golden/weather_v13_parity.txt` 输出完全一致：

```bash
g++ -std=c++17 -Wall -Wextra -Werror tests/parity_cpp_ref.cpp -o /tmp/parity_cpp_ref
diff -u tests/golden/weather_v13_parity.txt <(/tmp/parity_cpp_ref)
rm -f /tmp/parity_cpp_ref
```

### C. Arduino Mega 2560 固件编译与烧录

1. 在 Arduino IDE 中打开 `firmware/main/` 下对应版本的草图目录（推荐 `firmware/main/V1.3/V1.3_ImprovedVersion_GasSensor/`）。
2. 开发板选择 **Arduino Mega or Mega 2560**。
3. 在库管理器中安装以下依赖：
   - `Adafruit BMP280 Library`（连同 `Adafruit Unified Sensor`）
   - `RTClib`
   - 若使用 `V1.4`，还需安装 `Adafruit GFX Library` 与 `MCUFRIEND_kbv`
4. 上传固件后，打开串口监视器并将波特率设为 `115200`。

---

## 5. 常见问题排查

- **检测不到 BMP280 或 DS3231**：两者共用硬件 I2C 总线（`SDA`/`SCL`），请检查供电、接线及 I2C 地址（BMP280 默认 `0x76`，DS3231 默认 `0x68`）。
- **HC-SR04 持续返回 `-1`**：说明回波超时（超过 25 ms，约 400 cm）或模块未接好；如需更长测距，可调整 `measureDistanceCM()` 中的 `pulseIn` 超时参数（默认 `25000` µs）。
- **LED 或蜂鸣器无响应**：确认引脚号与代码定义一致（LED 为 `49`/`50`/`51`；蜂鸣器在 `V1.2`/`V1.3` 为 `53`，在 `V1.4` 为 `44`，`53` 号引脚保留给 `TFT_CS`）并串联合适限流电阻。
- **断电后时间归零**：请为 DS3231 安装 CR2032 电池，并通过 `SET:YYYY-MM-DD HH:MM:SS` 重新对时。

---

## 6. 文档索引

- **中文镜像文档**：
  - 版本说明：[v1.0](docs/zh-CN/v1.0/README.md) | [v1.1](docs/zh-CN/v1.1/README.md) | [v1.2](docs/zh-CN/v1.2/README.md)
  - 变更日志：[docs/zh-CN/ChangeLogs/ChangeLog.md](docs/zh-CN/ChangeLogs/ChangeLog.md)
  - 演进路线：[docs/zh-CN/FutureVersionPlans/FutureVersionPlans.md](docs/zh-CN/FutureVersionPlans/FutureVersionPlans.md)
- **原始英文 / 德文文档**：
  - [v1.0](docs/v1.0/README.md) | [v1.1](docs/v1.1/README.md) | [v1.2](docs/v1.2/README.md) | [ChangeLog](docs/ChangeLogs/ChangeLog.md) | [FutureVersionPlans](docs/FutureVersionPlans/FutureVersionPlans.md)
  - Rust 核心说明：[firmware-rs/README.md](firmware-rs/README.md)
  - 现状审计报告：[AUDIT.md](AUDIT.md)

---

## 7. 许可协议与致谢

- **开源协议**：MIT（声明于 `firmware-rs/Cargo.toml`）。
- **依赖库**：`Wire.h`、`Adafruit_BMP280.h`（MIT）、`RTClib.h`（MIT）、`Adafruit_GFX.h`、`MCUFRIEND_kbv`。
