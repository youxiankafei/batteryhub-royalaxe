# 059 御斧键盘充电状态误报修复

## 背景

`25A7:2420` 御斧键盘的 `0xFB` 特征回复没有充电字段。实机抓帧显示第 3 字节（`r[3]`）会在 `0` / `1` 间自行跳变：

- `00 01 3D 00 01 00 00 ...`（界面不显示充电）
- `00 01 3D 01 01 00 00 ...`（界面显示充电）

`BatteryHub.log` 中键盘 `charging` 每分钟在 `true` / `false` 间切换，与 `r[3]` 跳变一致；鼠标正常是因为其驱动有真实充电字段。

原实现 `src/drivers/royalaxe.rs` 将 `r[3] != 0` 映射为 `charging`，导致充电图标随机闪现。

## 需求

1. `0xFB` 回复不产生充电状态：`Online` 映射的 `DeviceStatus.charging` 固定为 `false`。
2. 电量百分比、在线/休眠判定、多接收器 key 与既有认领规则不变。
3. `r[3]` 仍按 `0/1` 做帧形状校验（其他值拒绝），但不参与状态语义。
4. 更新驱动注释与单元测试，明确该字节是易变标志、不是充电位。

## 变更

- `src/drivers/royalaxe.rs`
  - `Reading::Online { percent, charging }` → `Reading::Online { percent }`
  - `status_from_reading` 中 `Online` 固定 `charging: false`
  - 注释与测试同步（两种 `r[3]` 值均解析为同一 `Online { percent }`）

## 验收

- 本机无 Rust 工具链，未运行 `cargo test`，以静态检查 + 既有单测同步为准。
- 驱动不再产生 `charging=true`；界面不再因 `r[3]` 跳变闪现/消失充电图标。
- 电量百分比与休眠/离线行为保持原状。
