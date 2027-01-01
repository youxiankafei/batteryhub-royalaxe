# Plan: 011 侧键连击去抖

**Branch**: `011-side-button-debounce` | **Spec**: [spec.md](./spec.md)

## 实现位置

- 文件：`src/bin/taskbar.rs`
- 常驻钩子：`WH_MOUSE_LL`，回调 `side_button_debounce_proc`
- 状态机：`SideButtonDebounce::step`，按 `XBUTTON1` / `XBUTTON2` 两路独立记录
- 时间窗常量：`SIDE_BUTTON_DEBOUNCE_MS = 40`

## 行为

1. 首次 `WM_XBUTTONDOWN` 放行，标记该侧键处于按下。
2. 按下期间重复 `WM_XBUTTONDOWN` 丢弃。
3. `WM_XBUTTONUP` 放行并记录抬起时间。
4. 距上次抬起不足 40 ms 的 `WM_XBUTTONDOWN` 丢弃；没有逻辑按下的 `WM_XBUTTONUP` 一并丢弃。
5. 超过 40 ms 的按下视为新的有效点击。
6. `info.flags & 1`（注入事件）和其他消息不处理。

## 测试

`src/bin/taskbar.rs` 单测 `side_buttons_suppress_chatter_and_keep_fast_intentional_clicks` 覆盖：

- 两个侧键独立去抖
- 40 ms 内连击抑制
- 超过 40 ms 的有效点击保留
- 按下期间重复按下被抑制
- 非 XButton1/2 不处理
