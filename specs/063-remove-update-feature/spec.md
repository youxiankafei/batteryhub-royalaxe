# 063 删除全部在线更新功能

## 背景

用户要求删除自动检测更新功能。061 已移除自动检查与静默安装；本次按澄清结果删除剩余的检查更新、版本列表、下载更新与升级提示。

## Clarifications

### Session 2026-12-19

- Q: “自动检测更新功能”指哪一块？ → A: 彻底删除在线检测更新功能：程序不再联网检查/下载 GitHub 版本；同时删除 Help 的“Check for updates...”“Install another version...”、Recent releases、`--releases`、`src/update.rs` 与安装器 `/versions`。
- Q: “Update finished”提示和安装器 `/update` 流程是否保留？ → A: 一并删除主程序的 `UpdatedFrom`/`TIMER_UPDATED`/`WM_SHOW_UPDATED` 提示，以及安装器 `/update` 升级流程。

## 需求

1. 删除 `src/update.rs` 与 `src/lib.rs` 的 `pub mod update;`；保留 `REPO` 常量（放 `report.rs`）供报告/帮助链接使用；把 `sha256_hex` 移入 `src/install.rs` 供文件写入校验使用。
2. `src/bin/taskbar.rs` 删除：Help 的“Check for updates...”“Install another version...”“Recent updates”分组，`ID_CHECK_UPDATES`、`ID_VERSIONS`、`ID_HELP_RELEASE_FIRST`、`HELP_RELEASES`，`RELEASES_VALUE`/`fetch_releases`/`parse_releases`/`recent_releases`/`open_version_list`/`check_for_updates`/`on_update_checked`/`on_update_downloaded`，`WAIT` 相关状态 `UPDATE_BUSY`、`WM_UPDATE_CHECKED`、`WM_UPDATE_DOWNLOADED`，`UpdatedFrom` 读取与 `TIMER_UPDATED`/`WM_SHOW_UPDATED`/`updated_from`；`--releases` CLI 入口；测试 `stored_releases`。
3. `src/bin/taskbar.rs::message` 标题改为固定 `"BatteryHub"`（不再依赖 `UPDATE_TITLE` 翻译键）。
4. 安装器：删除 `/update`、`/nonotify`、`/versions` 选项与 `Action::Update`；删除 `ReleaseInstall`、`run_release_setup`、`release_args`、`install_release`、Choices.notify 和写入 `UpdatedFrom`；删除 `window.rs` 的版本列表页（`Page::Versions`、`Work::Releases`/`HandedOff`、`load_releases`、`versions`、`Other versions...` 链接），保留安装/卸载/修复（Plan::Update 仅表示本安装包比已装版本新）。
5. 清理测试与 `lang/zh-CN.txt` 中不再使用的键。

## 影响范围

- `src/lib.rs`、`src/update.rs`（删）、`src/install.rs`、`src/report.rs`、`src/bin/taskbar.rs`、`lang/zh-CN.txt`
- `installer/src/setup.rs`、`installer/src/window.rs`
- 调用方：`batteryhub-json` 与 `report` 不依赖 update；`installer` 不再依赖 `batteryhub::update`。

## 验收

- 本机无 Rust 工具链，未运行 `cargo test` 与构建；以静态检查与语言键扫描为准。
- Help 菜单不再有检查更新/安装其他版本/Recent updates；程序不联网检查版本；安装器无 `/update`、`/versions` 选项。
