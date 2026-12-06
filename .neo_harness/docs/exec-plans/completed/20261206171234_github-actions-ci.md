# GitHub Actions CI 工作流程建置與跨平台相容調整

## 目的與成果

導入以 GitHub Actions 為平台之持續整合工作流程，使所有 Pull Request、`main` 分支推送與手動觸發皆直接執行專案統一驗證入口 `bun run verify`，並確保前端 Playwright E2E 與後端 Rust / Tauri 整合測試可跨 Linux、macOS 與 Windows 穩定執行。

## 背景

初版建置完成後，本地已具備四層自動化測試與 `bun run verify`，但尚未設定遠端 CI 平台。在確認採用 GitHub Actions 後，須補齊工作流程設定檔、修正跨平台路徑與瀏覽器偵測細節，並將 CI 資產與操作規範同步寫入 `.neo_harness/`。

重要路徑：
- CI 工作流程：`.github/workflows/ci.yml`
- Playwright 設定：`playwright.config.ts`
- 後端端對端整合測試：`src-tauri/tests/backend_e2e.rs`
- 工程架構與測試文件：`.neo_harness/ARCHITECTURE.md`、`.neo_harness/docs/runtime-and-testing.md`、`.neo_harness/docs/scripts.md`

## 目前與期望行為

目前：工作區已完成 `.github/workflows/ci.yml` 與跨平台相容修補，並於本機通過 YAML 語法檢查、Harness 閉環稽核與 `bun run verify`。

期望：每次開啟 PR 或推送至 GitHub `main` 分支時，GitHub Actions 自動跑通 `bun run verify`，不需維護兩套驗證腳本。

## 架構與限制

- CI 僅呼叫單一真相來源 `bun run verify`，與本機開發閉環完全一致。
- Ubuntu runner 明確選用 `ubuntu-24.04` 並安裝 `libwebkit2gtk-4.1-dev`（Tauri v2 所需 WebKitGTK 4.1 堆疊）。
- 最低權限原則：工作流程權限鎖定 `permissions: { contents: read }`，並設定 `concurrency` 自動取消同一分支上過時的佇列執行。
- 相依安裝使用 `bun install --frozen-lockfile`，避免 CI 期間無意升級鎖定版本（特別維持 `"typescript": "~6.0.3"` 與 `vue-tsc@^3.4.0` 相容）。

## 工作計畫

### 里程碑 1：跨平台測試相容修正
調整 `playwright.config.ts` 在 `CI=true` 時固定採用 Playwright `chromium`；調整 `src-tauri/tests/backend_e2e.rs` 路徑串接改用 `PathBuf::join`。

### 里程碑 2：建立 GitHub Actions CI 工作流程
建立 `.github/workflows/ci.yml`，配置 PR（Ubuntu）與 `main`/手動（Ubuntu / macOS / Windows）雙模式矩陣、Bun/Rust/Playwright 快取與失敗診斷 Artifact 上傳。

### 里程碑 3：Harness 資產同步與全流程驗證
更新 `.neo_harness/ARCHITECTURE.md`、`.neo_harness/docs/runtime-and-testing.md`、`.neo_harness/docs/scripts.md`，執行 YAML 驗證、Harness 稽核與完整 `bun run verify`。

## 進度

- [x] 更新 `playwright.config.ts` 區分本機 macOS Chrome 與 CI Chromium
- [x] 更新 `src-tauri/tests/backend_e2e.rs` 改用 `PathBuf::join` 支援 Windows 路徑格式
- [x] 建立 `.github/workflows/ci.yml`（採用最新 `checkout@v7`、`setup-bun@v2`、`rust-cache@v2`、`cache@v6`、`upload-artifact@v7`）
- [x] 同步更新 `.neo_harness/ARCHITECTURE.md`、`runtime-and-testing.md` 與 `scripts.md`
- [x] 完成 YAML 語法稽核、Harness 規格閉環檢查與 `bun run verify` 實測

## 發現

- `src-tauri/tests/backend_e2e.rs` 第 320 行原先以 `format!("{}/does-not-exist.png", scan.root_path)` 構造不存在測試檔案路徑，在 Windows 取得 `\\?\C:\...` 格式之正規化根路徑時混合 `/` 與 `\` 不夠優雅；改為 `PathBuf::from(&scan.root_path).join("does-not-exist.png")` 後即可原生相容三平台。
- `playwright.config.ts` 原先只要在本機偵測到系統 Chrome 執行檔即切為 `channel: 'chrome'`；補上 `!process.env.CI` 條件後，本機 macOS 仍享免下載速度，CI runner 則全面採用與 `bun.lock` 對齊的 Playwright `chromium`。

## 決策紀錄

### 1. PR 與 `main` 分離執行矩陣
決策：`pull_request` 僅執行 `ubuntu-24.04`；`push` 至 `main` 與 `workflow_dispatch` 執行 `["ubuntu-24.04", "macos-latest", "windows-latest"]`。
依據：大幅縮短日常 PR 開發回饋等待並節省 macOS/Windows runner 額度，同時於合入 `main` 時完整守衛三大桌面平台。

### 2. 本次僅建立驗證用 `ci.yml`（不含簽章發版工作流程）
決策：先建立驗證用 `.github/workflows/ci.yml`，暫不新增 `release.yml`。
依據：目前尚無發版簽章憑證與釋出策略，待日後需要自動打包釋出再另案規劃。

## 具體步驟

統一驗證命令：

    bun run verify

預期結果：全部 7 項前端與後端檢查通過且無警告。

## 驗證

自動驗證：

    bun run verify

同時以 Python 腳本檢查 `.github/workflows/ci.yml` YAML 結構及 `.neo_harness/` 規格合規性。

手動驗收：

1. 將專案初始化為 Git Repository 並推送至 GitHub `main` 分支或開啟 Pull Request。
2. 於 GitHub 儲存庫的 **Actions** 分頁確認 `CI` 工作流程自動觸發並成功通過。

## 冪等與復原

所有變更僅涉及設定檔、單行測試路徑相容修補與 `.neo_harness/` 文件；若需調整 CI 矩陣或暫停自動觸發，可直接編輯或移除 `.github/workflows/ci.yml`。

## 結果

本機全套驗證與 Harness 規格檢查皆已通過；剩餘雲端實跑驗收將於使用者推送程式碼至 GitHub 後自動觸發驗證。
