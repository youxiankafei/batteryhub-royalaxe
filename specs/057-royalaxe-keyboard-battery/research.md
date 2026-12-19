# Research: 御斧键盘电量接入

**Feature**: `057-royalaxe-keyboard-battery` | **Date**: 2026-12-19

## 1. 当前设备与通道

- **Decision**: 只针对 `VID 0x25A7 / PID 0x2420`（产品串 `2.4G Wireless Device`）的御斧 2.4G 接收器，从 `MI_00` 的 `0001:0006` 键盘集合读取 65 B Feature 报告。
- **Rationale**: 本机实测当前接收器就枚举为 `25A7:2420`；`MI_00` 的 `0001:0006` Feature 长度为 65，是唯一有 Feature 能力的集合。`MI_01` 的 `FFFF:0001` 只有 4 B Input，无 Output/Feature，不能作为查询入口。
- **Alternatives considered**:
  - `25A7` 其他 PID（`FA07`/`FA7C`/`FA70` 等）：协议不同，不适用当前设备。
  - `FFFF:0001` 厂商输入报告监听：被动监听 5 秒无任何报告，不能稳定取数。

## 2. 查询命令与回复格式

- **Decision**: 发送 `0xFB` Feature 请求并解析 `GetFeature` 回复；解析锚点见下。
- **Rationale**: 2026-12-19 在本机 `25A7:2420` 上实测：
  - 请求（65 B，report ID `0x00`）：`00 FB 00 ...`
  - 回复：`00 01 33 00 01 00 00 00 ...` → 在线、`0x33`=51%、未充电。
  - 10 次连续轮询回复稳定；`access=0` 句柄即可 `SetFeature`/`GetFeature`。
  - 公开实机逆向记录（Octans Issue #142、myfinder 设备反馈）同号段御斧键盘也使用该格式：`00 01 5A 00 01 00 01` = 在线 90%，`00 00 55 00 00 00 00` = 休眠/离线缓存 85%。
  - 2026-12-19 21:44 本机休眠/离线实测：`00 00 55 00 01 00 00`、`00 00 55 01 01 00 00`（`r[4]=1`，`r[3]` 跳变）= 缓存 85%；详见 `specs/060-royalaxe-asleep-frame-anchor/spec.md`。
- **Reply layout**（按 `HidD_GetFeature` 返回的 65 字节，含 report ID）：

  | 偏移 | 含义 | 校验 |
  |---|---|---|
  | `r[0]` | report ID | 必须 `0x00` |
  | `r[1]` | 链路状态 | `0` 休眠/离线，`1` 在线；其余拒绝 |
  | `r[2]` | 电量百分比 | `1..=100` |
  | `r[3]` | 易变标志 | 只校验 `0/1`，不表示充电（059） |
  | `r[4]` | 锚点 | 在线 `1`；休眠/离线实测 `1`（公开记录 `0`），`0/1` 均接受 |
  | `r[5]` | 固定锚点 | 必须 `0` |
  | `r[6]` | 可选标志 | 在线不约束；休眠/离线要求 `0` |
- **Alternatives considered**:
  - `0x83` + `~sum` 校验：R87/yc300 变体使用，本机实测回复全零，不采用。作为后续扩展，不在本期范围。
  - 仅靠 VID:PID 认领：同号段被 Akko、FEKER、Keydous、达摩鲨等共用，会误报，拒绝。

## 3. 解析模型

- **Decision**: 解析为 `Reading::Online { percent }` 或 `Reading::Asleep { percent }`；非法/全零回复返回 `None`。
- **Rationale**: 现有 `DeviceStatus` 支持 `percent`、`charging`、`asleep`、`grace_sec`；在线帧按现有方式记时，休眠帧保留缓存电量且由 `has_live_state()` 排除出历史测量。
- **规则**：
  - 在线：`r.len() >= 8 && r[0] == 0 && r[1] == 1 && (1..=100).contains(&r[2]) && r[3] <= 1 && r[4] == 1 && r[5] == 0`。
  - 休眠/离线：`r[1] == 0 && (1..=100).contains(&r[2]) && r[3] <= 1 && r[4] <= 1 && r[5] == 0 && r[6] == 0`。
  - 其他：`None`。
- **Alternatives considered**:
  - 不校验 `r[4]/r[5]`：会把同号段其他设备可能返回的无关 Feature 数据误认为电量，风险更高。
  - 额外要求在线帧 `r[6]==1`：本机实测 `r[6]==0`，会误拒绝，因此不约束。

## 4. 传输与重试

- **Decision**: `HidDev::open_feature_only` 打开集合；发送 65 B 请求后 `sleep_ms(20)`，`get_feature(0)` 读取；最多重试 3 次，间隔 `sleep_ms(100)`。
- **Rationale**: 与 `src/drivers/rongyuan.rs` 的 Feature 查询模式一致；实测 20 ms 已稳定，重试用于键盘刚唤醒或接收器忙碌时。
- **Alternatives considered**:
  - `HidDev::open` 读写句柄：Windows 对键盘集合只允许写句柄/零权限句柄，读写打开会 `Access Denied (5)`，不采用。

## 5. 多接收器与认领

- **Decision**: 使用 `ctx.poll_receivers(VID, PID, "royalaxe", matches, read)`，由框架按容器/接口路径生成独立 key（`royalaxe:<receiver_id>`）并设置 `HidReceiver`；匹配条件为 `c.page() == 0x0001 && c.usage() == 0x0006 && c.feat_len() == 65`。
- **Rationale**: 满足 spec FR-008 的多只同型号接收器独立显示；同时避免与 `areson` / `rongyuan` 的 `25A7` 其他 PID 逻辑冲突。`poll_receivers` 仅在读到合法回复时 `add` 并 `claim`，回复不符不认领。
- **Alternatives considered**:
  - 直接 `ctx.add` + 固定 key：无法区分多只同型号接收器，不满足 FR-008。
  - 用产品串匹配：产品串只是通用 `2.4G Wireless Device`，无法区分品牌，不采用。

## 6. 展示字段

- **Decision**: `name = "Wireless keyboard"`（产品串为通用串时不强行推断型号），`kind = Keyboard`，`via = "2.4 GHz receiver"`，`grace_sec = 1800`，`hw = Some((0x25A7, 0x2420))`。
- **Rationale**: 与 `rongyuan` 对通用接收器的命名策略一致；中文界面由现有 i18n 处理。
- **Alternatives considered**:
  - 硬编码 `"御斧 ROYALAXE"`：同号段可能被其他品牌使用，且接收器不回报型号，可能误标；不采用。

## 7. 注册点

- **Decision**: `src/drivers/mod.rs` 增加 `pub mod royalaxe;`；`src/device.rs` 的 `poll_hardware` 与 `poll_with` 两处链中都在 `drivers::areson::poll` / `drivers::rongyuan::poll` 附近加入 `drivers::royalaxe::poll(&mut ctx)`。
- **Rationale**: 全量刷新与追踪设备的快速刷新都能读到；放在 `areson`/`rongyuan` 之前便于先按精确协议认领，避免被宽泛 `25A7` 逻辑抢先（当前两者不处理 `2420`，仅作防御）。
- **Alternatives considered**:
  - 只加 `poll_with`：`poll_hardware` 触发的快速刷新不会更新该设备；不采用。

## 8. 未决项

- 插线充电帧尚未在本机复现；休眠/离线帧已于 2026-12-19 在 `25A7:2420` 实测（`r[1]=0`、`r[4]=1`，见 060 修复）。
- R87/yc300 的 `0x83` 校验变体不在本期范围，后续有对应实机再评估。
