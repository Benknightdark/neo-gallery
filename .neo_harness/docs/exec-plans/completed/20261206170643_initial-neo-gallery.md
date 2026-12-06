# Neo Gallery 初版建置與四層測試環境

## 目的與成果

在空白工作區建立跨平台桌面圖片管理系統 **Neo Gallery**，滿足以下可觀察成果：
- 使用者可透過原生目錄選擇器開啟任意本機資料夾，系統自動遞迴掃描所有子資料夾中的圖片並於主畫廊呈現。
- 左側 Sidebar 顯示目前開啟根目錄的名稱與完整路徑，以及含圖片數量統計的完整遞迴目錄子樹；支援展開/收合、篩選、隱藏空資料夾、新增子資料夾與拖放搬移/複製。
- 主畫廊支援單選/複選/Shift 連選批次複製、搬移（含同名衝突策略）、刪除（預設移至垃圾桶，可選永久刪除）、重新命名、在檔案總管顯示、搜尋排序與 Lightbox 全尺寸預覽。
- 建立涵蓋前端與後端的 Unit Test 與 E2E Test 四層測試，並建立完整的專案治理文件與 `bun run verify` 統一驗證入口。

## 背景

本專案從零建置於 `/Users/ben/Projects/neo-gallery`，目標技術堆疊為最新穩定版 Vite、Bun、Vue 3、Tauri v2 與 TypeScript。

重要路徑：
- 根目錄設定與入口：`package.json`、`vite.config.ts`、`tsconfig.json`、`vitest.config.ts`、`playwright.config.ts`、`AGENTS.md`
- 前端原始碼與測試：`src/`、`src/**/__tests__/*.spec.ts`、`e2e/gallery.spec.ts`、`e2e/fixtures/mockTauriHarness.ts`
- Tauri 與 Rust 後端：`src-tauri/Cargo.toml`、`src-tauri/tauri.conf.json`、`src-tauri/capabilities/default.json`、`src-tauri/src/`、`src-tauri/tests/backend_e2e.rs`
- 工程治理目錄：`.neo_harness/`

## 目前與期望行為

目前：工作區已完成全部應用程式、測試套件與工程治理文件建置。

期望：後續所有協作工作階段皆可直接依賴 `AGENTS.md` 與 `.neo_harness/` 快速掌握架構與安全邊界，並透過 `bun run verify` 進行一致的品質驗證。

## 架構與限制

- 前端採用 `typescript: "~6.0.3"` 搭配 `vue-tsc@^3.4.0`（TS `7.0.2` 與現行 `vue-tsc` 存在編譯器 API 不相容）。
- Tauri 前後端統一採用穩定版 `2.13.0`。
- Rust 後端採 `edition = "2024"`、`rust-version = "1.90"`，禁用 `.unwrap()`，所有 IPC 與 `gallery://` 協定路徑皆經 `WorkspaceState` 白名單驗證。
- 全域不設定靜態萬用 `assetProtocol`，改以自訂非同步 `gallery://` 協定集中控制授權與縮圖快取。

## 工作計畫

### 里程碑 1：專案初始化與前端工具鏈
建立 `package.json`、`vite.config.ts`、`tsconfig.json`、`vitest.config.ts`、`playwright.config.ts`、`index.html`、`src/env.d.ts` 並完成 `bun install`。

### 里程碑 2：Tauri v2 與 Rust 後端實作與測試
實作 `error.rs`、`domain/models.rs`、`state.rs`、`services/{scanner,file_ops,thumbnail}.rs`、`protocol.rs`、`commands.rs`、`lib.rs` 與 `tests/backend_e2e.rs`。

### 里程碑 3：Vue 3 + Pinia + TypeScript 前端介面與測試
實作 `types/gallery.ts`、`services/tauriBridge.ts`、`utils/treeUtils.ts`、`stores/galleryStore.ts`、11 個 Vue SFC 元件、4 份 Vitest 測試與 Playwright E2E 測試套件。

### 里程碑 4：全堆疊驗證與 Harness 工程資產建置
執行 `bun run verify` 通過所有檢查，並產出與實際程式碼 100% 對齊的 `AGENTS.md` 與 `.neo_harness/` 資產。

## 進度

- [x] 完成專案初始化與依賴安裝（`bun.lock` 已產生）
- [x] 完成 Tauri PNG 圖示與 Rust 後端全模組實作
- [x] 完成後端 9 項單元測試與 3 項 Tauri `MockRuntime` E2E 整合測試
- [x] 完成 Vue 3 + Pinia 前端介面與 11 項 Vitest 單元測試
- [x] 完成 Playwright 5 項端對端瀏覽器測試
- [x] 通過 `bun run verify` 全流程檢查（0 錯誤、0 警告）
- [x] 產生所有已確認之 `AGENTS.md` 與 `.neo_harness/` 文件並完成閉環檢查

## 發現

- **TypeScript 6.0 嚴格設定差異**：`tsconfig.json` 在 TS 6.0 下會將 `"baseUrl"` 標為錯誤（`TS5101`），且 `noUncheckedSideEffectImports` 會檢查 `./styles/main.css` 匯入；移除 `baseUrl` 並補上 `src/env.d.ts`（`/// <reference types="vite/client" />`）後通過 `vue-tsc --noEmit`。
- **Tauri `MockRuntime` ACL 與 `setup` 執行時機**：
  1. `mock_context(noop_assets())` 不含 `capabilities/default.json` 權限表，且 macOS 上需使用 `tauri://localhost` 作為 `InvokeRequest.url`。改用共用 `app_context()` 載入真實 ACL。
  2. `tauri::Builder::build` 不會立即執行 `.setup(...)`（保留到 `.run(...)` 才執行）。在共用 `configure_builder` 中對傳入固定快取路徑（`Some(dir)`）的測試情境直接呼叫 `builder.manage(...)`，正式路徑（`None`）維持 `.setup(...)` 取得 `app_cache_dir()`。
  3. 將 `tauri::generate_context!()` 收斂至 `lib.rs` 的 `app_context` 後，同時消除了 macOS 連結器重複符號 `__EMBED_INFO_PLIST` 警告。

## 決策紀錄

### 1. 鎖定 TypeScript `~6.0.3` 與 Tauri `2.13.0`
決策：前端使用 `typescript: "~6.0.3"`，前後端 Tauri 採用 `2.13.0`。
依據：實測 `typescript@7.0.2` 與 `vue-tsc@3.4.0` 不相容；`tauri` Crates 上存在 `3.0.0-alpha` 預覽版，選用 `2.13.0` 可確保桌面端與測試外掛長期穩定。

### 2. 自訂非同步 `gallery://` 協定取代全域 `assetProtocol`
決策：在 Rust 端實作 `gallery://` 非同步協定搭配 `WorkspaceState` 與 `Semaphore(8)` 縮圖快取。
依據：兼顧嚴格路徑授權（403/404 明確區分）與大量圖片縮圖載入效能，避免因靜態開放 `$HOME/**/*` 擴大風險。

### 3. macOS 雙軌 E2E 測試架構
決策：前端以 Playwright 搭配本機 Chrome 驅動實際 Vite + Vue 3 介面並以 `window.__TAURI_INTERNALS__` 模擬層隔離磁碟；後端以 `tauri::test::mock_builder()` 對真實暫存目錄執行端對端 IPC 與協定測試。
依據：彌補官方 `tauri-driver` 尚未支援 macOS `WKWebView` 的缺口，同時確保前端互動與後端真實磁碟行為皆獲得端對端實測。

## 具體步驟

統一驗證命令：

    bun run verify

預期結果：依序通過 `typecheck`、`test:unit`、`build`、`test:e2e`、`lint:backend`、`test:backend:unit` 與 `test:backend:e2e`，回傳碼為 `0`。

## 驗證

自動驗證：

    bun run verify

實測通過項目：
- `vue-tsc --noEmit`：通過（0 錯誤）
- `vitest run`：4 個測試檔案、11 項測試全數通過
- `vue-tsc --noEmit && vite build`：產出 `dist/` 成功
- `playwright test`：5 項 E2E 測試於 Chrome 全數通過
- `cargo fmt --check && cargo clippy --all-targets -- -D warnings`：0 錯誤、0 警告
- `cargo test --lib`：9 項後端單元測試全數通過
- `cargo test --test '*'`：3 項後端 E2E 整合測試全數通過

手動驗收：

1. 執行 `bun run tauri dev` 啟動原生桌面視窗。
2. 點選「開啟目錄」挑選包含多層子資料夾的本機圖片資料夾，確認 Sidebar 根路徑與子樹計數及主畫廊遞迴載入正確。
3. 測試「包含子資料夾」開關、點選子資料夾篩選、拖曳圖片到 Sidebar 子樹節點、複製/搬移衝突處理、重新命名、移至系統垃圾桶刪除與雙擊開啟 Lightbox。

## 冪等與復原

專案所有建置與測試均可重複執行（後端測試使用 `tempfile::tempdir()` 自動清理且刪除測試強制使用 `DeleteMode::Permanent`，不會污染使用者目錄或系統垃圾桶）。如後續調整破壞驗證，可透過版本控制回復受影響檔案後重跑 `bun run verify`。

## 結果

初版實作與四層測試均已驗證通過並歸檔至此目錄；後續剩餘工作為實際使用時的原生視窗手動體驗確認，以及日後若導入遠端 CI 時再行補齊工作流程設定。
