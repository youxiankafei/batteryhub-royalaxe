# Tasks: 011 侧键连击去抖

**Input**: Design documents from `/specs/011-side-button-debounce/`

- [x] T1 在 `src/bin/taskbar.rs` 增加 `SideButtonDebounce` 状态机与 40 ms 常量。
- [x] T2 在 `src/bin/taskbar.rs` 增加常驻 `WH_MOUSE_LL` 钩子 `side_button_debounce_proc`，仅拦截 `WM_XBUTTONDOWN` / `WM_XBUTTONUP` 的 `XBUTTON1` / `XBUTTON2`。
- [x] T3 主程序启动时安装钩子，消息循环结束后卸载。
- [x] T4 增加单测 `side_buttons_suppress_chatter_and_keep_fast_intentional_clicks`。
- [x] T5 保持其他输入事件、注入事件和其他 XButton 原样放行。
- [x] T6 增加 `specs/011-side-button-debounce/` 三件套以通过 Spec 闸门。
- [x] T7 校验 `src/bin/taskbar.rs` 通过 `cargo check --all-targets`。
