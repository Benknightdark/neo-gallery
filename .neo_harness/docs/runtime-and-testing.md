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

## 4. GitHub Actions CI/CD 執行與排錯

專案透過 [`.github/workflows/ci.yml`](../../.github/workflows/ci.yml) 與 [`.github/workflows/cd.yml`](../../.github/workflows/cd.yml) 串聯完整 `develop` → PR 審查 → `main` 自動跨平台釋出流程：

### 4.1 持續整合與自動 PR（`ci.yml`）
- **觸發條件與執行矩陣**：
  - `pull_request` 及 `push` 至 `develop`：於 `ubuntu-24.04` 執行 `bun run verify`，提供快速驗證回饋。
  - `push` 至 `main` 或手動觸發（`workflow_dispatch`）：於 `ubuntu-24.04`、`macos-latest` 與 `windows-latest` 三平台完整矩陣執行 `bun run verify`。
- **自動建立 Pull Request（`auto-pr` Job）**：
  - 僅在 `develop` 分支推送且 `verify` 全數通過後觸發；自動檢查 `origin/main..HEAD` 是否有新提交，若尚無開啟中的 `develop -> main` PR 則自動建立，若已存在則追加驗證紀錄留言。
- **GitHub 儲存庫必要權限設定**：
  - 須於 GitHub 儲存庫 `Settings -> Actions -> General -> Workflow permissions` 勾選 **`Allow GitHub Actions to create and approve pull requests`**，否則 `auto-pr` 會被拒絕。
- **CI 瀏覽器與失敗診斷**：
  - `playwright.config.ts` 於本機 macOS 會自動偵測系統 Chrome；在 CI 環境（`CI=true`）固定使用 Playwright 鎖定版本之 `chromium`。
  - Playwright E2E 失敗時會上傳 `playwright-diagnostics-<os>` artifact（保留 7 天）。
  - 異動 `.github/workflows/*.yml` 後建議於本機先執行 `actionlint .github/workflows/ci.yml .github/workflows/cd.yml` 檢查運算式 Context 與 ShellCheck 警告。

### 4.2 跨平台 CD 自動發布（`cd.yml`）
- **觸發條件**：使用者於 GitHub 同意合併 PR 並推送至 `main`（或手動觸發 `workflow_dispatch`）時啟動。
- **三階段原子發布**：
  1. `prepare`：讀取 `src-tauri/tauri.conf.json` 之 `version`，若 `v<version>` Tag 尚未存在則採用 `v<version>`，若已存在則自動採用 `v<version>-build.<run_number>` 並先建立 Draft Release。
  2. `build`：平行建置 3 項目標（`aarch64-apple-darwin` Apple Silicon `.dmg`、`windows-latest` x64 `.msi`/`.exe`、`ubuntu-24.04` x64 `.deb`/`.rpm`/`.AppImage`），不建置 macOS Intel 安裝檔；Linux 設定 `NO_STRIP: true` 與 `APPIMAGE_EXTRACT_AND_RUN: 1` 避開現代 ELF `.relr.dyn` 造成 `linuxdeploy` 中斷。
  3. `publish`：確認 3 目標全數上傳成功後將 Draft Release 轉為正式公開，供使用者直接下載。
- **macOS 安裝與簽章**：`src-tauri/tauri.conf.json` 設定 ad-hoc signing identity `-`，避免 Apple Silicon DMG 內的 App 從瀏覽器下載後顯示「已損毀」。目前沒有 Developer ID 與 notarization credentials，首次開啟仍可能需要到「系統設定 > 隱私權與安全性」選擇「仍要打開」。若要讓下載後直接通過 Gatekeeper，於 GitHub Actions 設定以下六個 secrets；CD 會自動切換至 Developer ID 簽章及 notarization。只設定部分 secrets 時 macOS build 會失敗並保留 Draft Release。憑證和 Tauri 的行為詳見 [macOS Code Signing | Tauri](https://v2.tauri.app/distribute/sign/macos/)。
  - `APPLE_CERTIFICATE`：Developer ID Application `.p12` 憑證的單行 Base64 內容。
  - `APPLE_CERTIFICATE_PASSWORD`：匯出 `.p12` 時設定的密碼。
  - `APPLE_SIGNING_IDENTITY`：Keychain identity，例如 `Developer ID Application: Name (TEAMID)`。
  - `APPLE_ID`：Apple Developer 帳號 Email。
  - `APPLE_PASSWORD`：Apple 帳號的 app-specific password。
  - `APPLE_TEAM_ID`：Apple Developer Team ID。
- **系統依賴與 Windows 未簽章提示**：Linux runner 會自動安裝 Tauri v2 必備系統套件並透過 `Swatinem/rust-cache@v2` 快取 `src-tauri/target`。Windows Authenticode 憑證尚未配置，Windows 安裝檔仍會顯示未簽章提示。

## 5. 常見排解

- **Playwright 找不到瀏覽器**：確認本機已安裝 Chrome（詳見 `playwright.config.ts` 偵測路徑），或執行 `bunx playwright install chromium`。
- **Rust 測試後殘留縮圖快取**：後端測試皆將快取導向 `tempfile::tempdir()` 隨測試結束自動清除，不會污染使用者的系統 App Cache 或系統垃圾桶。
- **確認測試是否正常失敗**：修改任意斷言後執行 `bun run verify`，系統會在失敗步驟立即中止並回傳非零結束碼（Vitest / Playwright 回傳 `1`、Cargo 回傳 `101`）。
