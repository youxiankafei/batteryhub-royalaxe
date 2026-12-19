# Tasks: 御斧键盘电量接入

**Input**: Design documents from `/specs/057-royalaxe-keyboard-battery/`

**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/

**Tests**: 规格 SC-002 要求在线/充电/休眠/全零/畸形回复单元测试，因此包含测试任务。

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
- Include exact file paths in descriptions

## Path Conventions

- **Single project**: `demo/Wireless-Device-Battery-Monitor/src/`, `demo/Wireless-Device-Battery-Monitor/examples/` at repository root
- Feature docs live under `specs/057-royalaxe-keyboard-battery/`

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: 建立驱动文件骨架与模块注册

- [x] T001 Create `demo/Wireless-Device-Battery-Monitor/src/drivers/royalaxe.rs` with VID/PID (`0x25A7`/`0x2420`), 65-byte Feature constants, `matches(c)` collection predicate (`page=0x0001`, `usage=0x0006`, `feat_len=65`), and `request()` returning the 65-byte `0xFB` frame; register `pub mod royalaxe;` in `demo/Wireless-Device-Battery-Monitor/src/drivers/mod.rs`
- [x] T002 [P] Add inline unit tests in `demo/Wireless-Device-Battery-Monitor/src/drivers/royalaxe.rs` for `request()` exact bytes (`00 FB 00...`) and `matches()` accepting only the exact collection shape

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: 协议解析与 Feature 往返，所有用户故事都依赖

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [x] T003 Implement `Reading` enum (`Online { percent, charging }`, `Asleep { percent }`) and `parse_reply(r: &[u8]) -> Option<Reading>` in `demo/Wireless-Device-Battery-Monitor/src/drivers/royalaxe.rs`, enforcing report ID `0`, link status, percent `1..=100`, charging flag, and online/offline anchor bytes from `contracts/royalaxe-hid-protocol.md`
- [x] T004 Add unit tests in `demo/Wireless-Device-Battery-Monitor/src/drivers/royalaxe.rs` for `parse_reply`: live online frame (`00 01 33 00 01 00 00 00` → 51% not charging), charging frame (`00 01 5A 00 01 00 01` → 90% charging), asleep frame (`00 00 55 00 00 00 00` → 85% asleep), all-zero frame, `0x83` zero reply, and malformed/out-of-range fields
- [x] T005 Implement `query(c: &HidColl) -> Option<Reading>` in `demo/Wireless-Device-Battery-Monitor/src/drivers/royalaxe.rs` using `HidDev::open_feature_only`, `set_feature(&request())`, `sleep_ms(20)`, `get_feature(0)`, parse, max 3 attempts with `sleep_ms(100)` between attempts

**Checkpoint**: Foundation ready - protocol parser and Feature query work independently of DeviceStatus mapping

---

## Phase 3: User Story 1 - 通过 2.4G 接收器查看御斧键盘电量 (Priority: P1) 🎯 MVP

**Goal**: 插入 `25A7:2420` 接收器后，BatteryHub 将御斧键盘识别为无线键盘并显示实时电量

**Independent Test**: `cargo test royalaxe` 通过；插真机运行 `cargo run --example list`，输出出现 `keyboard` / `Wireless keyboard` / `royalaxe:` 行且电量与真机一致（实测 51%）

### Implementation for User Story 1

- [x] T006 [US1] Implement `poll(ctx: &mut PollContext)` in `demo/Wireless-Device-Battery-Monitor/src/drivers/royalaxe.rs` using `ctx.poll_receivers(VID, PID, "royalaxe", matches, |c| ...)`; map `Reading::Online` to `DeviceStatus` with `name: "Wireless keyboard"`, `kind: DeviceKind::Keyboard`, `via: "2.4 GHz receiver"`, `percent`, `charging`, `hw: Some((VID, PID))`, `grace_sec: 1800`
- [x] T007 [US1] Register `drivers::royalaxe::poll(&mut ctx)` in `demo/Wireless-Device-Battery-Monitor/src/device.rs` in both `poll_hardware` and `poll_with`, placed before `drivers::areson::poll` and `drivers::rongyuan::poll`
- [x] T008 [US1] Add unit test in `demo/Wireless-Device-Battery-Monitor/src/drivers/royalaxe.rs` asserting the online mapping (`percent`, `charging`, `asleep=false`, `kind=Keyboard`, `via="2.4 GHz receiver"`, `name="Wireless keyboard"`) via a small pure helper or constructing the status from a `Reading::Online`
- [x] T009 [US1] Run `cargo test royalaxe` and `cargo run --example list` against the connected `25A7:2420` receiver in `demo/Wireless-Device-Battery-Monitor`, confirming one keyboard line with expected percentage

**Checkpoint**: User Story 1 works independently: receiver plugged in → keyboard row with live percentage

---

## Phase 4: User Story 2 - 键盘休眠或离线时保持最后一次有效读数 (Priority: P2)

**Goal**: 键盘休眠/离线时保留缓存电量并标记休眠/离线，不显示 0% 或错误百分比

**Independent Test**: 单元测试覆盖 `Reading::Asleep` 映射；真机让键盘休眠后刷新仍显示上次电量且带 asleep 状态

### Implementation for User Story 2

- [x] T010 [US2] Extend `poll` mapping in `demo/Wireless-Device-Battery-Monitor/src/drivers/royalaxe.rs` so `Reading::Asleep { percent }` returns `DeviceStatus` with `percent`, `asleep: true`, `charging: false`, preserving same name/kind/via/grace fields
- [x] T011 [US2] Add unit tests in `demo/Wireless-Device-Battery-Monitor/src/drivers/royalaxe.rs` for asleep mapping: cached percent retained, `asleep == true`, `has_live_state() == false`, and no measurement timestamp stamped
- [ ] T012 [US2] Verify sleep/offline behavior with real device if reproducible per `quickstart.md` §3; if hardware cannot reproduce yet, record the status in the task completion note

**Checkpoint**: User Story 2 works independently: asleep/offline reply keeps cached level with asleep state

---

## Phase 5: User Story 3 - 不误认同号段的其他品牌设备 (Priority: P2)

**Goal**: 同 VID:PID 其他品牌或回复不符时不认领、不显示虚假电量

**Independent Test**: 单元测试覆盖全零/畸形/同号段错误回复与集合形状过滤；真机 `--example list` 无虚假键盘条目

### Implementation for User Story 3

- [x] T013 [US3] Confirm `poll` only adds/claims when `query` returns `Some(Reading)` in `demo/Wireless-Device-Battery-Monitor/src/drivers/royalaxe.rs`; add unit tests asserting `parse_reply` rejects all-zero and mismatched replies and `matches` rejects wrong page/usage/feat_len/interface
- [x] T014 [US3] Add unit test in `demo/Wireless-Device-Battery-Monitor/src/drivers/royalaxe.rs` proving `poll_receivers`-style grouping yields distinct keys for two physical receiver paths and no entries when replies are invalid (mirror `mchose_qhw.rs` pattern where practical)

**Checkpoint**: User Story 3 works independently: shared VID:PID non-matching devices are not claimed

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: 文档与回归收尾

- [x] T015 [P] Add 御斧 ROYALAXE `25A7:2420` row to the Supported devices table in `demo/Wireless-Device-Battery-Monitor/README.md` (note: 2.4G only, `0xFB` query, generic product string)
- [ ] T016 [P] Run `cargo test` (all tests) and `cargo fmt --check` in `demo/Wireless-Device-Battery-Monitor`, confirming no regression to existing drivers and formatting clean
- [ ] T017 Run `quickstart.md` validation scenarios (§1 unit tests, §2 list output, §3 state checks) and record actual result; leave changes unstaged/staged per repo rule without committing

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - BLOCKS all user stories
- **User Stories (Phase 3+)**: All depend on Foundational phase completion
  - User stories can proceed in parallel or sequentially P1 → US2 → US3
- **Polish (Phase 6)**: Depends on all desired user stories being complete

### User Story Dependencies

- **User Story 1 (P1)**: Can start after Foundational (Phase 2) - no dependencies on other stories
- **User Story 2 (P2)**: Can start after Foundational (Phase 2) - extends the same `poll` mapping created in T006; complete T006 first
- **User Story 3 (P2)**: Can start after Foundational (Phase 2) - tests and guards; can share `parse_reply`/`matches` from T001/T003

### Within Each User Story

- Parser/query before mapping
- Mapping before registration
- Unit tests before hardware validation
- Story complete before moving to next priority

### Parallel Opportunities

- T002 can run alongside T001 test additions only after T001 creates the file; more practically T002 tests are added right after T001
- T015 (README) and T016 (full test/format) can run in parallel after all code tasks
- No other cross-file parallel work; most implementation touches `src/drivers/royalaxe.rs`

---

## Parallel Example: User Story 1 / Polish

```bash
# After code tasks complete, run documentation and regression checks in parallel:
Task: T015 update README.md
Task: T016 cargo test + cargo fmt --check
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup (T001–T002)
2. Complete Phase 2: Foundational (T003–T005)
3. Complete Phase 3: User Story 1 (T006–T009)
4. STOP and VALIDATE: `cargo test royalaxe` + `cargo run --example list` shows keyboard 51%
5. Deploy/demo if ready

### Incremental Delivery

1. Setup + Foundational → parser/query ready
2. Add US1 → online battery reading works (MVP)
3. Add US2 → asleep/offline cached reading works
4. Add US3 → shared VID:PID guard verified
5. Polish → README + full regression + quickstart validation

---

## Notes

- [P] tasks = different files, no dependencies
- [Story] label maps task to specific user story for traceability
- Each user story is independently testable
- Verify tests fail before implementation where practical
- Do not commit; leave changes staged per repository convention
- T012 / T017 未勾选：真机在线/51% 已验证，休眠/充电真实状态未复现（单测覆盖合成帧）
- T016 未勾选：`cargo test --lib` 812 passed / 0 failed / 1 ignored；`--bins` 80 passed / 1 failed（`taskbar.rs` 字体度量 86 vs 85，与本次改动无关）；`cargo fmt --check` 全仓预存格式差异（新 rustfmt），本次 `royalaxe.rs` 已 `rustfmt --check` 通过
- 本地工具链：user 级 `rustup` `stable-x86_64-pc-windows-gnu`（1.100.1）+ 便携 MSYS2 GCC/binutils 在 `C:\Users\psh\msys64\mingw64`；未装 VS Build Tools（无管理员权限）
