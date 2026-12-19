# Contract: 御斧 2.4G 接收器 HID 协议

**Feature**: `057-royalaxe-keyboard-battery` | **Version**: 1.0 | **Date**: 2026-12-19

## 1. 设备与集合

- `VID:PID`: `25A7:2420`
- 集合选择：`UsagePage=0x0001`、`Usage=0x0006`、Feature 报告长度 `65`（`MI_00`）
- 打开方式：`HidDev::open_feature_only`（零权限句柄即可 Set/Get Feature）

## 2. 请求

固定 65 字节（含 report ID `0x00`）：

```text
[0]     = 0x00   // Report ID
[1]     = 0xFB   // 只读电量查询
[2..65) = 0x00
```

约束：

- 只允许发送上述 `0xFB` 查询；不得发送 `0x83`、`0xF6`、`0xF7`、`0xFC` 等其他命令。
- 发送后等待 `20 ms` 再读回复；失败最多重试 `3` 次，重试间隔 `100 ms`。

## 3. 回复

`GetFeature(report_id=0)` 返回至少 7 字节：

```text
r[0] = Report ID，必须 0x00
r[1] = 链路状态：0 休眠/离线，1 在线
r[2] = 电量百分比：1..=100
r[3] = 充电标志：0 未充电，非 0 充电
r[4] = 在线锚点：在线 1，休眠/离线 0
r[5] = 固定锚点：必须 0
r[6] = 附加标志：休眠/离线必须 0；在线不约束
```

## 4. 解析不变量

- 在线：`r.len() >= 8 && r[0] == 0 && r[1] == 1 && r[2] in 1..=100 && r[3] <= 1 && r[4] == 1 && r[5] == 0`
- 休眠/离线：`r.len() >= 7 && r[0] == 0 && r[1] == 0 && r[2] in 1..=100 && r[3] <= 1 && r[4] == 0 && r[5] == 0 && r[6] == 0`
- 全零、长度不足、`r[2]` 越界、锚点不符：必须返回 `None`，不得显示 0% 或 100%。

## 5. 真机样例

| 场景 | 回复前缀 | 解析结果 |
|---|---|---|
| 在线未充电（本机实测） | `00 01 33 00 01 00 00 00` | `Online { percent: 51, charging: false }` |
| 在线充电（公开记录） | `00 01 5A 00 01 00 01` | `Online { percent: 90, charging: true }` |
| 休眠/离线（公开记录） | `00 00 55 00 00 00 00` | `Asleep { percent: 85 }` |
| 全零帧 | `00 00 00 00 00 00 00` | `None` |
| 错误命令回复（本机 `0x83`） | `00 00 00 ...` | `None` |

## 6. 验收测试映射

- 单元测试：`src/drivers/royalaxe.rs` 的 `parse_replies`、`request_is_read_only_fb`、`collection_matches_exact_shape` 等。
- 真机验证：`cargo run --example list` 输出出现 `keyboard` 类型且 key 以 `royalaxe:` 开头，电量与 `0xFB` 实测一致。
