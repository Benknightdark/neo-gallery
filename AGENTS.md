# Neo Gallery 專案規範

**Neo Gallery** 是基於 Vite 8、Bun、Vue 3、Pinia、TypeScript 與 Tauri v2 (Rust 2024 Edition) 建置的跨平台桌面圖片管理系統，提供指定目錄遞迴掃描、Sidebar 根路徑與子樹導覽，以及圖片複製、搬移、刪除、重新命名與全圖預覽功能。

## 開始工作

1. 閱讀 [`.neo_harness/ARCHITECTURE.md`](.neo_harness/ARCHITECTURE.md) 掌握前後端分層邊界與資料流。
2. 檢視任務相關模組、測試與 [安全與信任邊界文件](.neo_harness/docs/security.md)。
3. 涉及跨模組、長任務或架構調整時，依 [`.neo_harness/PLANS.md`](.neo_harness/PLANS.md) 於 `.neo_harness/docs/exec-plans/active/` 建立具時間戳前綴的執行計畫。
4. 修改任何程式碼前，先確認現行基準與驗收條件。

## 專案知識地圖

| 主題 | 來源 |
| :--- | :--- |
| 系統架構與依賴邊界 | [`.neo_harness/ARCHITECTURE.md`](.neo_harness/ARCHITECTURE.md) |
| 持久執行計畫規範 | [`.neo_harness/PLANS.md`](.neo_harness/PLANS.md) |
| 執行計畫歸檔目錄 | [`.neo_harness/docs/exec-plans/`](.neo_harness/docs/exec-plans/completed/20261206170643_initial-neo-gallery.md) |
| 專案已驗證命令清單 | [`.neo_harness/docs/scripts.md`](.neo_harness/docs/scripts.md) |
| 安全規則與信任邊界 | [`.neo_harness/docs/security.md`](.neo_harness/docs/security.md) |
| 執行環境與四層測試手冊 | [`.neo_harness/docs/runtime-and-testing.md`](.neo_harness/docs/runtime-and-testing.md) |

## 命令

完整命令清單：[`.neo_harness/docs/scripts.md`](.neo_harness/docs/scripts.md)

統一驗證命令：`bun run verify`

## 工作閉環

1. 以現有程式碼、設定與測試建立基準。
2. 以最小且符合分層規範的變更完成需求（Vue SFC 採 `<script setup lang="ts">`，Rust 嚴格遵守 `Result` 錯誤傳遞）。
3. 針對異動範圍執行對應快速檢查（`bun run test:unit`、`bun run test:backend:unit` 等），依完整錯誤修正根因。
4. 執行統一驗證入口 `bun run verify`，確保型別檢查、建置、Lint 與前後端 Unit / E2E 全部通過。
5. 驗證通過後更新相關計畫或文件並交付實測證據。

## 專案限制

- **TypeScript 版本鎖定**：`package.json` 釘選 `"typescript": "~6.0.3"` 以維持與 `vue-tsc@^3.4.0` 的相容性，未經驗證前不得升級至 `7.x`。
- **Tauri v2 穩定版對齊**：前端 `@tauri-apps/*` 與後端 `tauri` crate 統一採用 `2.13.x` 穩定版，禁止混用 alpha 預覽版。
- **Rust 安全與 Lint 規範**：`src-tauri/Cargo.toml` 啟用 `edition = "2024"`、`unsafe_op_in_unsafe_fn = "deny"` 與 `clippy::unwrap_used = "warn"`，生產程式碼禁止使用 `.unwrap()`，且必須通過 `cargo clippy --all-targets -- -D warnings`。
- **檔案存取授權邊界**：所有檔案讀取、改名、刪除與 `gallery://` 協定輸出均須通過 `WorkspaceState` 授權根目錄比對；`delete_images` 預設僅移至系統垃圾桶，自動化測試必須使用 `DeleteMode::Permanent` 搭配暫存目錄以免污染系統垃圾桶。
- **Harness 資產位置與版控**：根目錄僅保留 `AGENTS.md`，其餘治理資產統一集中於 `.neo_harness/` 並納入版本控制，不得透過 `.gitignore` 排除。

## 完成條件

- 已完成要求的可觀察行為，且未破壞既有資料夾子樹掃描或檔案安全邊界。
- 相關單元測試與 E2E 測試已補齊或更新並通過。
- `bun run verify` 執行成功（回傳碼為 `0`，無警告與失敗）。
- `.neo_harness/` 架構、安全、命令與執行計畫依需要同步更新。
