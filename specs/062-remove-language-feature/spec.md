# 062 删除语言切换，只保留简体中文

## 背景

用户要求去掉 Settings 的“语言”子菜单并删除多语言功能，界面只保留简体中文。

## Clarifications

### Session 2026-12-19

- Q: “只留中文”改到哪一层？ → A: 删除语言功能本身，不只隐藏菜单；仅保留 `lang/zh-CN.txt`。
- Q: 安装器是否也固定简体中文？ → A: 是，任务栏主程序与安装器都固定加载 `zh-CN`。

## 需求

1. 删除 Settings 的“语言”子菜单、`ID_LANG_*` 菜单命令、`language_choice()`、`set_language()` 以及“创建语言文件”“打开语言文件夹”功能。
2. `src/i18n.rs` 精简为简体中文：内嵌 `lang/zh-CN.txt`，`tr`/`trf` 查中文，`set_language("en")` 仍回退英文（供 `batteryhub-json`），其余选择一律中文。
3. 删除 `lang/` 下除 `zh-CN.txt` 外的 22 个语言文件；删除 `zh-CN.txt` 中仅语言功能使用的 6 个键。
4. `src/ui.rs` 删除语言菜单国旗绘制（`FLAGS`、`flag_glyph`、`flag_index`、`flag_rgb`、`flag_tests`）。
5. 任务栏主程序与 `installer/src/bin/taskbar_setup.rs` 启动固定 `set_language("zh-CN")`。
6. 同步 i18n/dashboard 单测以适配单一语言。

## 影响范围

- `src/i18n.rs`、`src/ui.rs`、`src/bin/taskbar.rs`、`src/dashboard.rs`（测试）、`installer/src/bin/taskbar_setup.rs`
- `lang/zh-CN.txt` 与其余 22 个 `lang/*.txt`
- 调用方：`batteryhub::i18n::set_language` 仅剩 taskbar、installer、json 三处显式调用；`n_`/`tr`/`trf`/`fill`/`decimal` 保持签名。

## 验收

- 本机无 Rust 工具链，未运行 `cargo test` 与构建；以静态检查与单测同步为准。
- 右键菜单 Settings 中不再有“语言”；界面与安装器均为简体中文；`batteryhub-json` 仍输出英文。
