# Implementation Plan: 御斧键盘电量接入

**Branch**: `057-royalaxe-keyboard-battery` | **Date**: 2026-12-19 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/057-royalaxe-keyboard-battery/spec.md`

## Summary

在 `demo/Wireless-Device-Battery-Monitor` 新增御斧 ROYALAXE 2.4G 接收器（`25A7:2420`）驱动：向 `MI_00` 键盘集合（`0001:0006`，65 B Feature）发送只读查询 `0xFB`，解析在线/休眠、电量百分比与充电标志，作为无线键盘接入现有刷新、任务栏、历史与告警链路。只使用真机实测命令，严格按回复形态锚点校验，复用现有 `HidDev`、`DeviceStatus`、`poll_receivers` 与刷新框架，不新增依赖。

## Technical Context

**Language/Version**: Rust 2024 edition（`rust-version = "1.99"`），Windows 桌面应用

**Primary Dependencies**: 现有 `windows` 0.62.2、项目内部 `hid` / `device` / `util` 模块；无新增 crate

**Storage**: N/A（只读取 HID Feature 报告，沿用现有历史/统计存储）

**Testing**: `cargo test` 内联单元测试（`src/drivers/royalaxe.rs`）；真机验证用 `cargo run --example list`

**Target Platform**: Windows 10/11 x64（与现有 BatteryHub 一致）

**Project Type**: desktop-app（Rust library + 托盘程序）

**Performance Goals**: 每次刷新对接收器做 1 次 Feature 往返（约 20 ms 延迟，最多 3 次重试）；不新增常驻线程，沿用每分钟刷新周期

**Constraints**: 只发已实机验证的只读 `0xFB`；不修改键盘配置；不新增管理员权限；同 VID:PID 多品牌共用，必须按回复形态校验；不改变现有 UI 交互

**Scale/Scope**: 单一设备类型 `25A7:2420`；通过 `poll_receivers` 支持多只同型号接收器；约新增 1 个驱动文件 + 2 处注册 + README 一行

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **原则 I（代码风格）**：Rust 代码，不涉及 Java 行内导包/命名约束；文件注释遵循仓库现有 Rust 风格，仅保留关键协议与锚点说明。
- **原则 IV（构建与测试）**：单元测试不依赖 Spring 容器，可单独 `cargo test` 运行；真机验证用真实设备，不用 mock 冒充硬件。
- **原则 V（Spec 与文档）**：已先完成 `specs/057-royalaxe-keyboard-battery/spec.md`；新建文档使用中文；协议事实与调研依据记录在 `research.md`。
- **合规检查**：本次为 Rust 模块，不涉及 Java 微服务规则；实现后按仓库现有 hook 与 `zbm_dev_rule` 适用项自查。
- **结论**：PASS，无需要说明的违反项。

## Project Structure

### Documentation (this feature)

```text
specs/057-royalaxe-keyboard-battery/
├── plan.md              # This file (/speckit-plan command output)
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/           # Phase 1 output
│   └── royalaxe-hid-protocol.md
└── tasks.md             # Phase 2 output (/speckit-tasks command)
```

### Source Code (repository root)

```text
demo/Wireless-Device-Battery-Monitor/
├── src/
│   ├── device.rs                       # poll_hardware / poll_with 注册 drivers::royalaxe::poll
│   └── drivers/
│       ├── mod.rs                      # pub mod royalaxe;
│       └── royalaxe.rs                 # 新增：查询、解析、poll_receivers、单元测试
├── examples/
│   └── list.rs                         # 复用：真机验证设备列表与电量
└── README.md                           # Supported devices 增加御斧条目
```

**Structure Decision**: 沿用现有 `src/drivers/<vendor>.rs` 单文件驱动模式；协议解析与设备状态映射放在 `royalaxe.rs`，仅修改 `drivers/mod.rs` 与 `device.rs` 两处注册，不改 UI、历史、更新等其他模块。

## Complexity Tracking

> 无 Constitution Check 违反项，无需填写。
