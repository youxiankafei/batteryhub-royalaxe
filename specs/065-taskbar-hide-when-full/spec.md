# 065 任务栏无空间直接隐藏

## 背景

任务栏被任务按钮/托盘图标占满时，`room_or_squeeze` 会先退回更窄的环样式（`squeeze_step`），再等 `NO_ROOM_GRACE = 10s` 才隐藏。实测在 1920 宽任务栏上，widget 与系统托盘图标挤在一起（见截图：CPU 数字压在鼠标图标上）。

## 需求

1. 无空间直接隐藏，不再退回环样式：`room_or_squeeze` 只返回 `fits_at` 结果，删除 `squeeze_step` 调用；随后改名为 `fits` 并去掉未用参数 `s`。
2. `NO_ROOM_GRACE` 10s → **0s**，无空间当次 tick（`TIMER_PLACE = 1000`）立即 `start_pop(strip, true)` 隐藏。
3. 清理环样式回退的全部残留：
   - 常量 `REGROW_AFTER`、`WM_RESQUEEZE`
   - `App` 字段 `squeezed`、`resqueezed`、`full_w`
   - `render` 中 `squeezed` 分支与 `drop_sensor_strip` 中的 `squeezed.remove`
   - `main_proc` 的 `WM_RESQUEEZE` 分支
   - 函数 `squeeze_step` 与测试 `rings_are_tried_before_giving_up`
   - 说明：CI 第一道门禁是 `cargo fmt --all -- --check`，`ca05030` 在 Formatting 步失败（exit 1），后续步骤未执行
4. 保留不动：`ring_width`（环样式宽度测量，用户主动选环样式时用）、`CROWDED_ENTER_TICKS = 15`、`CROWDED_CONFIRM_TICKS = 3`、`ROOM_SAID_TICKS = 30`、提示文案与 `lang/zh-CN.txt`。

## 验收

- 本机无 Rust 工具链，未运行 `cargo check` / `cargo test`。
- 构建运行后：任务栏放不下 widget 时应立即消失，不缩窄、不压住托盘图标；有空间恢复后重新出现。
