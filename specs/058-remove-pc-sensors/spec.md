# 058 移除电脑传感器（PC sensors）功能

## 背景

用户不需要 BatteryHub 的电脑传感器（PC sensors）功能：CPU / 内存 / GPU 占用率、CPU / GPU 温度、网络实时速度。

## 需求（用户确认 1a 2a 3b 4a）

1. **彻底删除**：`src/sysmon.rs`、`src/cpuhelper.rs`、`src/cputemp.rs`、`assets/pawnio/`，以及 `DeviceKind::{Cpu,Gpu,Memory,Network}`、`DeviceStatus::temp`、`TemperatureUnit`（含 `level_in`）、系统设备判断 `is_system()`。
2. **全部交互与配置移除**：任务栏传感器组件 / 图标、悬浮卡片、菜单项（Show CPU/GPU/RAM、网络速度、温度单位、高温变红、CPU 温度管理/移除、Internet speed test、各设备拆分传感器 widget）、`Look.sources` 与 `Look` 的传感器开关（13 项 → 9 项）、`Layout.dock`、`SplitHome` 相关传感器逻辑；文案同步删除。
3. **保留设备原有功能**：`SplitDevices`（每个设备独立 widget）保留，只移除传感器种类与传感器 widget 创建。
4. **启动时清理旧注册表设置（3b）**：启动任务栏时删除 HKCU 设置下旧 `sys:*` 设备的 `Known` / 各子键值；`forget_unseen` 不再需要跳过 `sys:*`。
5. **语言文件（4a）**：23 个 `lang/*.txt` 中 PC sensors 相关条目同步删除。
6. **卸载清理兼容**：旧版本安装的 CPU 温度助手仍可能残留，installer 卸载时继续用管理员权限调用旧助手 `--cpu-temp-remove` 清理 PawnIO / 助手；相关能力收敛到 `src/legacy_cleanup.rs`（仅卸载清理，不再读取温度）。

## 验收

- 编译无引用残留（因本机无 Rust 工具链，以静态检查为准）。
- 启动后不再出现 CPU / 内存 / GPU / 网络速度项，不再读写 `sys:*`（启动时清理一次旧值）。
- 设备电池、悬浮卡片、历史、拆分设备 widget 功能不变。
- 卸载仍能清理旧助手与 PawnIO。
