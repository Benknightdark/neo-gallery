# 執行環境與四層測試手冊

## 1. 本機開發環境前置條件

- **Bun**（專案使用 `1.4.x`）與 Node 相容環境
- **Rust 工具鏈**（`rustc` 與 `cargo`，MSRV `1.90+`，目前實測環境為 `1.99.0`）
- **macOS Xcode Command Line Tools**（供 Tauri 原生編譯與連結）
- **瀏覽器**：Playwright 設定（`playwright.config.ts`）會自動偵測系統已安裝之 Chrome，若未安裝則使用 Playwright 預設 `chromium`

安裝專案相依套件：

```bash
bun install
```

## 2. 桌面應用程式啟動與停止

- **啟動開發模式桌面視窗**：
  ```bash
  bun run tauri dev
  ```
  Tauri 會自動執行 `bun run dev` 啟動 Vite（`http://localhost:1420`）並開啟原生視窗。於終端機按 `Ctrl+C` 或關閉主視窗即可停止。
- **建置發行用桌面程式**：
  ```bash
  bun run tauri build
  ```

## 3. 四層測試與靜態檢查矩陣

| 層級 | 執行指令 | 涵蓋範圍與隔離方式 |
| :--- | :--- | :--- |
| 前端型別檢查 | `bun run typecheck` | 以 `vue-tsc --noEmit` 驗證嚴格 TypeScript 6 與全部 Vue 3 SFC 範本型別 |
| 前端 Unit Test | `bun run test:unit` | 以 Vitest + `happy-dom` 測試 `treeUtils.ts`、Pinia `galleryStore.ts`（mock `tauriBridge`）與樹節點/卡片元件 |
| 前端 E2E Test | `bun run test:e2e` | 以 Playwright 啟動真實 Vite 前端並以 headless 瀏覽器操作完整畫面流程；透過 `e2e/fixtures/mockTauriHarness.ts` 在 `window.__TAURI_INTERNALS__` 邊界注入狀態化虛擬檔案系統與圖片路由 |
| 後端靜態檢查 | `bun run lint:backend` | 執行 `cargo fmt --check` 與 `cargo clippy --all-targets -- -D warnings` |
| 後端 Unit Test | `bun run test:backend:unit` | 執行 `src-tauri/src/` 各模組內部單元測試（使用 `tempfile::tempdir()` 與 `DeleteMode::Permanent` 隔離磁碟狀態） |
| 後端 E2E Test | `bun run test:backend:e2e` | 執行 `src-tauri/tests/backend_e2e.rs`，透過共用 `configure_builder` + Tauri `MockRuntime` + `app_context()` 對真實暫存磁碟與 `gallery://` 協定進行完整 IPC 與安全邊界測試 |
| **統一驗證入口** | `bun run verify` | 依序執行 `typecheck` -> `test:unit` -> `build` -> `test:e2e` -> `lint:backend` -> `test:backend:unit` -> `test:backend:e2e` |

> [!NOTE]
> `tauri::generate_context!()` 在編譯 Rust 目標時會檢查 `../dist` 目錄是否存在，因此若剛清理過工作區，請先執行 `bun run build`（或直接執行 `bun run verify`，其已將 `build` 排在後端檢查之前）。

## 4. 常見排解

- **Playwright 找不到瀏覽器**：確認本機已安裝 Chrome（詳見 `playwright.config.ts` 偵測路徑），或執行 `bunx playwright install chromium`。
- **Rust 測試後殘留縮圖快取**：後端測試皆將快取導向 `tempfile::tempdir()` 隨測試結束自動清除，不會污染使用者的系統 App Cache 或系統垃圾桶。
- **確認測試是否正常失敗**：修改任意斷言後執行 `bun run verify`，系統會在失敗步驟立即中止並回傳非零結束碼（Vitest / Playwright 回傳 `1`、Cargo 回傳 `101`）。
