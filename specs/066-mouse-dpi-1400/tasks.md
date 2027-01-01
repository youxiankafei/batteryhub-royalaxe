# Tasks: 066 罗技鼠标 DPI 档位调整（增加 1400、去掉 1600）

- [X] T001 修改 `src/drivers/logitech.rs` 的 `DPI_PRESETS` 为 `[400, 800, 1200, 1400, 3200]`。
- [X] T002 同步 `src/drivers/logitech.rs` `mod tests::dpi_list_and_value` 的 `dpi_chips` 断言：`1400` 出现、`1600` 不出现、当前 `1400` 选中。
- [X] T003 grep 复核 `DPI_PRESETS` 与 `1600` 残留，确认 `parse_dpi_list` 的步进用例保留 `1600`。
