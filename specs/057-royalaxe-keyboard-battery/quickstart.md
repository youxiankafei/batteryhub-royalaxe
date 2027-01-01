# Quickstart: 御斧键盘电量接入

**Feature**: `057-royalaxe-keyboard-battery`

## 前置条件

- Windows 10/11 x64，已安装 Rust 工具链（`cargo` 可用）。
- 御斧 ROYALAXE 键盘 2.4G 接收器（`25A7:2420`，产品串 `2.4G Wireless Device`）已插入电脑，键盘在 2.4G 模式并保持连接。
- 未安装/未运行会独占接收器的厂商驱动软件。

## 1. 单元测试（不依赖真机）

```powershell
cd D:\project\springboot-demo\demo\Wireless-Device-Battery-Monitor
cargo test royalaxe
```

预期：`parse_replies`、`request_is_read_only_fb`、`collection_matches_exact_shape` 等测试全部通过。

## 2. 真机验证：列出设备与电量

```powershell
cd D:\project\springboot-demo\demo\Wireless-Device-Battery-Monitor
cargo run --example list
```

预期输出包含一行键盘设备：

```text
keyboard    Wireless keyboard    51%   2.4 GHz receiver   royalaxe:...
```

- `percent` 应与当前键盘实际电量一致；本机 2026-12-19 实测为 `51%`（`0x33`）。
- `key` 以 `royalaxe:` 开头；多个同型号接收器各自出现一行且 key 不同。
- 不应出现同为 `25A7:2420` 的其他品牌误认条目（回复不匹配时不会认领）。

## 3. 状态核查

- 充电中：回复 `r[3] != 0`，列表应显示充电标记（⚡）且百分比同步更新。
- 休眠/离线：回复 `r[1] == 0` 且带缓存电量时，显示上次电量并标记 `asleep`，不记为新的历史测量。
- 拔出接收器：设备行消失；重新插入后恢复。
- 全零/畸形回复：不显示 0% 或 100% 占位值。

## 4. 与协议契约对照

协议细节与真机样例见 [contracts/royalaxe-hid-protocol.md](./contracts/royalaxe-hid-protocol.md)；解析规则见 [data-model.md](./data-model.md)。
