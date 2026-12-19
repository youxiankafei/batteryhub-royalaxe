# Data Model: 御斧键盘电量接入

**Feature**: `057-royalaxe-keyboard-battery`

## 1. 输入设备与集合

| 项 | 值 |
|---|---|
| VID / PID | `0x25A7` / `0x2420` |
| 产品串 | `2.4G Wireless Device`（通用串，不用于品牌判断） |
| 接口 | `MI_00`（interface 0） |
| Usage Page:Usage | `0x0001:0x0006`（键盘） |
| Feature 报告长度 | `65` 字节（含 report ID） |
| 其他集合 | `MI_01` 下键盘/鼠标/消费者/系统控制及 `0xFFFF:0x0001`（4 B Input，无 Feature，不用于查询） |

匹配谓词：`c.page() == 0x0001 && c.usage() == 0x0006 && c.feat_len() == 65`。

## 2. Feature 请求帧

固定 65 字节，report ID `0x00`：

| 偏移 | 值 | 说明 |
|---|---|---|
| `[0]` | `0x00` | Report ID |
| `[1]` | `0xFB` | 只读电量查询 |
| `[2..64]` | `0x00` | 填充 |

不得发送 `0x83` 等其他命令；不得写入配置。

## 3. Feature 回复帧

`HidD_GetFeature(report_id=0)` 返回 65 字节，至少前 7 字节有效：

| 偏移 | 字段 | 取值 / 校验 |
|---|---|---|
| `r[0]` | Report ID | 必须 `0x00` |
| `r[1]` | 链路状态 | `0` 休眠/离线；`1` 在线；其他拒绝 |
| `r[2]` | 电量百分比 | `1..=100`；`0` 或 `>100` 拒绝 |
| `r[3]` | 易变标志 | 只校验 `0/1`，不表示充电（059）；其他拒绝 |
| `r[4]` | 锚点 | 在线必须 `1`；休眠/离线实测 `1`（公开记录 `0`），`0/1` 均接受；`>1` 拒绝 |
| `r[5]` | 固定锚点 | 必须 `0` |
| `r[6]` | 附加标志 | 休眠/离线必须 `0`；在线不约束（实测 0，公开记录可为 1） |
| `r[7..64]` | 扩展/保留 | 忽略 |

实测样例：

- 在线未充电：`00 01 33 00 01 00 00 00 ...` → 51%
- 在线充电（公开记录）：`00 01 5A 00 01 00 01 ...` → 90%（`r[3]` 不驱动充电）
- 休眠/离线（公开记录）：`00 00 55 00 00 00 00 ...` → 缓存 85%
- 休眠/离线（本机实测）：`00 00 55 00 01 00 00 ...`、`00 00 55 01 01 00 00 ...` → 缓存 85%
- 全零/非法：`None`

## 4. 解析结果 `Reading`

```text
Reading =
  | Online { percent: i32 }
  | Asleep { percent: i32 }
```

- `Online`：`r[1]==1 && r[4]==1 && r[5]==0 && r[2] in 1..=100 && r[3]<=1`
- `Asleep`：`r[1]==0 && r[4]<=1 && r[5]==0 && r[6]==0 && r[2] in 1..=100 && r[3]<=1`
- 其他：`None`（不认领、不更新）

## 5. 映射到 `DeviceStatus`

| 字段 | 值 |
|---|---|
| `key` | `poll_receivers` 生成的 `royalaxe:<receiver_id>` |
| `name` | `Wireless keyboard`（通用产品串不推断型号） |
| `kind` | `DeviceKind::Keyboard` |
| `via` | `"2.4 GHz receiver"` |
| `hw` | `Some((0x25A7, 0x2420))` |
| `percent` | `Online.percent` 或 `Asleep.percent` |
| `charging` | 固定 `false`（`0xFB` 无充电字段，059） |
| `asleep` | `Asleep` 为 `true`；`Online` 为 `false` |
| `connected` | `true`（接收器存在） |
| `grace_sec` | `1800` |
| `receiver` | `poll_receivers` 自动填充 |

## 6. 状态流转

| 当前回复 | 结果 |
|---|---|
| 在线合法 | 更新电量（`charging=false`、`asleep=false`） |
| 休眠/离线合法 | 保留回复中的缓存电量，标 `asleep=true`、`charging=false`，不记历史测量 |
| 查询超时/全零/畸形 | 返回 `None`，不产生新读数，沿用现有宽限/上次状态逻辑 |
| 接收器拔出 | 框架按 `hw` 消失处理，不残留设备条目 |

## 7. 多接收器与去重

- 使用 `ctx.poll_receivers(0x25A7, 0x2420, "royalaxe", matches, read)`。
- 每个物理接收器按容器 ID（无容器时按接口实例路径）分组，生成独立 `key`，互不覆盖。
- 回复不匹配时 `read` 返回 `None`，不 `add`、不 `claim`，同号段其他品牌设备不会被认领。
