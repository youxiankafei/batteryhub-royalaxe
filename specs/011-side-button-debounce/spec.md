# 011 侧键连击去抖

**Feature Branch**: `011-side-button-debounce`

## 背景

罗技鼠标后退/前进侧键出现机械连击时，一次按下会产生多次 XButton 按下/抬起。任务栏进程已有低级鼠标钩子，但尚未对侧键做时间窗去抖。

## 目标

- 对 `XBUTTON1`（后退）和 `XBUTTON2`（前进）做软件去抖。
- 同一次物理按下只让系统收到一次有效点击。
- 不改动左键、右键、中键和其他输入行为。

## 方案要点

- `src/bin/taskbar.rs` 启动时安装常驻 `WH_MOUSE_LL` 钩子，退出时卸载。
- 使用 `SideButtonDebounce` 按侧键分别记录按下状态与上次抬起时间，时间窗 **40 ms**。
- 抬起后 40 ms 内再次按下视为连击，吞掉该按下及配对的抬起；逻辑按下期间重复按下同样吞掉。
- 忽略 `LLMHF_INJECTED` 注入事件；其他消息调用 `CallNextHookEx` 原样放行。
- 新增单测 `side_buttons_suppress_chatter_and_keep_fast_intentional_clicks`。

## 限制

- `WH_MOUSE_LL` 不区分鼠标型号，对所有鼠标的同一侧键生效。
- 原始输入（Raw Input）游戏或安全桌面可能绕过。
- 阈值固定 40 ms，暂不提供设置界面。
