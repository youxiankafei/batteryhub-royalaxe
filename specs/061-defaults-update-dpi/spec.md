# 061 默认值调整、删除自动更新、罗技 DPI 1200

## 背景

用户要求三处调整：

1. 外观/通知默认值改为开启：圆环样式、`LevelColors`、`ChargingAnimation`、充满电通知。
2. 删除 Settings 菜单里的“自动检查更新”和“静默安装更新”功能。
3. 罗技鼠标 DPI 档位增加 `1200`。

## Clarifications

### Session 2026-12-19

- Q: 圆环样式默认开启后，“显示电量百分比”是否也默认开启？ → A: 仅改 4 项默认值为 `true`；百分比仍按 `RingPercent=false` 默认不显示（与截图一致）。
- Q: 删除“自动检查更新/静默安装更新”的范围？ → A: 彻底删除自动更新链路：两个菜单项、`auto_update()`/`silent_install()`、启动自动检查、首次安装 `silent_update_question()`、`AutoCheckUpdates`/`SilentUpdates` 读写及对应文案；保留 Help 的“Check for updates...”“Install another version...”。
- Q: 罗技鼠标“增加 DPI 1200 且默认选中”指什么？ → A: 把 `1200` 加入 `DPI_PRESETS`；芯片选中态仍跟随鼠标当前 DPI（当前为 1200 时自动选中），不写硬件。

## 需求

1. 默认值（注册表未写入时）：
   - `WidgetStyle` 默认 `1`（圆环样式开）。
   - `LevelColors` 默认 `1`。
   - `ChargingAnimation` 默认 `1`。
   - `NotifyFullCharge` 默认 `1`。
2. 删除自动更新：
   - Settings 菜单移除 `Automatically check for updates`、`Install updates silently` 两项及命令处理。
   - 删除启动自动检查、`--update-check` 子进程入口、`TIMER_AUTO_UPDATE`、`WM_AUTO_CHECKED`、`UPDATE_SILENT`/`UPDATE_QUIET`、首次安装的 `silent_update_question()`。
   - 保留手动 `Check for updates...`（`batteryhub::update::check/download`）与 `Install another version...`。
   - 23 个 `lang/*.txt` 移除这 5 个已无用键。
3. `src/drivers/logitech.rs`：`DPI_PRESETS = [400, 800, 1200, 1600, 3200]`；补单测确认 1200 在支持时出现在芯片中且当前 1200 选中。

## 影响范围

- `src/bin/taskbar.rs`：默认值读取、菜单项与命令、更新状态机、启动流程。
- `src/drivers/logitech.rs`：`DPI_PRESETS` 与测试。
- `lang/*.txt`：5 个文案键。
- 调用方/测试：`check_for_updates` 改为单参数；仅 taskbar 内部调用；无 installer 引用 `AutoCheckUpdates`/`SilentUpdates`。

## 验收

- 本机无 Rust 工具链，未运行 `cargo test` 与安装包构建；以静态检查和单测同步为准。
- 新装或注册表缺省时，圆环样式/LevelColors/ChargingAnimation/NotifyFullCharge 为开；Settings 菜单不再出现两项自动更新；Help 手动检查更新仍在。
- 罗技鼠标 DPI 芯片含 1200（鼠标支持时）。
