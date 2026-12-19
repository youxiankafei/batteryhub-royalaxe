# Plan: 058 移除电脑传感器

1. 删除 `src/sysmon.rs`、`src/cpuhelper.rs`、`src/cputemp.rs`、`assets/pawnio/`；lib.rs 注册改为 `legacy_cleanup`（仅保留旧助手卸载清理：helper_exe / installed / run_elevated / REMOVE_ARG）。
2. `device.rs`：删除 `TemperatureUnit`、`DeviceKind::{Cpu,Gpu,Memory,Network}`、`DeviceStatus::temp`、`is_system()`、`level_in()`；`level()` 直接返回百分比 / `level_text`。
3. `settings.rs`：删除温度单位读写与测试；`append_device_menus` 去掉 `units` 参数及 sys/network 分支；`device_setting_rows` 去掉 sys/network 分支；`forget_unseen` 去掉 `sys:*` 过滤；启动清理旧 `sys:*` 设置值。
4. `alerts.rs` / `dashboard.rs` / `bin/json.rs`：去掉 `is_system()` 判断；序列化仅保留 8 种设备 kind。
5. `bin/taskbar.rs`：删除传感器线程/数据/菜单/卡片/条带/温度设置字段与函数；保留设备条带与 `SplitDevices`（设备拆分为独立 widget）；`Look` 开关 13→9，移除 `sources` 与 `dock`；启动时清理旧注册表 `sys:*` 值。
6. `installer/src/setup.rs`：调用 `legacy_cleanup`。
7. 23 个 `lang/*.txt`：删除 PC sensors 相关键（CPU/GPU 温度、PawnIO 提示、系统占用、网速、Internet speed test）。
8. 静态全局 grep 校验无残留引用。
