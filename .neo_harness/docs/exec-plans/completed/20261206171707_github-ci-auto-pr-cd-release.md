# GitHub Actions develop → 自動 PR → main 跨平台 CD 發布管線

## 目的與成果

建置端到端的分支自動化整合與釋出管線：
1. 在 `develop` 分支推送程式碼時自動觸發 CI（執行 `bun run verify`）。
2. CI 驗證全數通過後，自動建立（或更新）`develop` → `main` 的 Pull Request 供人工審查。
3. 使用者核准並合併至 `main` 後，自動觸發 CD 工作流程，平行產出 macOS（Apple Silicon / Intel）、Windows x64 與 Linux x64 安裝檔並發布為公開 GitHub Release。

## 背景

專案此前已具備 `.github/workflows/ci.yml`（PR 與 `main` 驗證）但尚未支援 `develop` 分支自動開 PR 及跨平台 CD 打包釋出，且 `src-tauri/icons/` 僅包含 PNG 檔、缺乏 `.icns` 與 `.ico` 打包資源。

重要路徑：
- CI 工作流程：`.github/workflows/ci.yml`
- CD 發布工作流程：`.github/workflows/cd.yml`
- Tauri 打包設定與圖示：`src-tauri/tauri.conf.json`、`src-tauri/icons/`
- 治理與驗證文件：`.neo_harness/ARCHITECTURE.md`、`.neo_harness/docs/runtime-and-testing.md`、`.neo_harness/docs/scripts.md`

## 目前與期望行為

目前：已完成多平台圖示產出、`ci.yml`（含 `auto-pr` Job）、`cd.yml`（三階段原子發布）與 `.neo_harness/` 文件更新，本機全流程驗證通過。

期望：後續在 GitHub 建立遠端儲存庫並開啟 Actions PR 權限後，推送 `develop` 即自動驗證並開 PR，合併 `main` 即自動產出各平台安裝檔供下載。

## 架構與限制

- **原子發布順序**：`cd.yml` 嚴格採 `prepare`（建立 Draft Release）→ 4 目標平行 `build` → `publish`（四平台皆成功才轉為公開），防止部分平台失敗時將不完整 Release 暴露給使用者。
- **AppImage 與 Ubuntu 24.04 相容性**：由於 `ubuntu-22.04` runner 已進入棄用期，Linux 打包維持 `ubuntu-24.04`，並於 `tauri-apps/tauri-action@v1` 設定 `NO_STRIP: true` 與 `APPIMAGE_EXTRACT_AND_RUN: 1` 避免 `linuxdeploy` 因 `.relr.dyn` 區段失敗。
- **最小權限與並發保護**：`ci.yml` 的 `verify` 僅持 `contents: read`、`auto-pr` 僅追加 `pull-requests: write`；`cd.yml` 設 `cancel-in-progress: false` 確保發布過程不被中斷。

## 工作計畫

### 里程碑 1：跨平台應用圖示生成
執行 `bun run tauri icon src-tauri/icons/icon.png` 並更新 `src-tauri/tauri.conf.json` `bundle.icon`。

### 里程碑 2：CI 與自動 PR 擴充
擴充 `.github/workflows/ci.yml` 支援 `develop` 推送與 `auto-pr` Job（使用 `gh pr create` / `gh pr comment`）。

### 里程碑 3：跨平台 CD Release 管線
建立 `.github/workflows/cd.yml` 實作 `prepare` / `build`（4 平台目標）/ `publish`。

### 里程碑 4：Harness 文件同步與驗證
更新 `.neo_harness/` 文件，執行 YAML/Bash 語法檢查、Harness 閉環稽核與 `bun run verify`。

## 進度

- [x] 生成全平台圖示（含 `icon.icns`、`icon.ico` 與各尺寸 PNG）並更新 `src-tauri/tauri.conf.json`
- [x] 更新 `.github/workflows/ci.yml` 支援 `develop` 分支驗證與 `auto-pr` 自動開 PR
- [x] 建立 `.github/workflows/cd.yml` 實作四平台平行打包與原子 GitHub Release 發布
- [x] 同步更新 `.neo_harness/ARCHITECTURE.md`、`runtime-and-testing.md` 與 `scripts.md`
- [x] 通過 YAML + Bash 語法檢查、Harness 閉環稽核與本機 `bun run verify`

## 發現

- `bun run tauri icon src-tauri/icons/icon.png` 會同時生成 macOS (`icon.icns`)、Windows (`icon.ico`) 與桌面/行動端所需圖示規格，無需額外工具即可滿足三平台打包需求。
- 若合併 `develop` 至 `main` 時忘記手動遞增 `tauri.conf.json` 版本號，CD 自動偵測 `v<version>` 已存在並改以 `v<version>-build.<run_number>` 建置，可避免 Tag 衝突導致整個發布失敗。

## 決策紀錄

### 1. 版號未遞增時自動 fallback 至 `-build.<run_number>`
決策：於 `cd.yml` 的 `prepare` Job 檢查遠端是否已有 `v<version>`，若已存在則加上 `-build.${GITHUB_RUN_NUMBER}`。
依據：兼顧正式語意版號 (`v0.1.0`) 與連續合併 `main` 時的自動化穩定度。

### 2. `develop` 推送執行 `ubuntu-24.04` 快速 CI，合併 `main` 後再行四平台打包與全平台 CI
決策：`push` 至 `develop` 與 `pull_request` 由 `ubuntu-24.04` 執行 `bun run verify` 後即開 PR；合入 `main` 時再跑完整三平台 `verify` 與四目標 `cd.yml`。
依據：減少日常開發等待時間與 runner 資源消耗，同時確保正式分支受三平台檢查與多平台產物驗證保護。

## 具體步驟

統一本機驗證命令：

    bun run verify

預期結果：全部 7 項檢查通過，且 YAML 與嵌入手冊內嵌 Shell 腳本均通過語法解析。

## 驗證

自動驗證：

    bun run verify

同時驗證 `.github/workflows/ci.yml` 與 `.github/workflows/cd.yml` 的 YAML 解析、Shell `bash -n` 檢查與 `.neo_harness/` 規格稽核。

手動驗收（推送 GitHub 後）：

1. 於 GitHub 儲存庫設定開啟 `Allow GitHub Actions to create and approve pull requests`。
2. 建立並推送 `main` 與 `develop` 分支，於 `develop` 提交新更動並推送。
3. 確認 Actions 自動跑完 `CI` 並於 Pull Requests 頁面建立 `develop -> main` PR。
4. 點擊 Merge 合併至 `main`，確認 `CD Release` 建置四平台目標並於 Releases 頁面產出 `.dmg`、`.msi`/`.exe`、`.deb`/`.rpm`/`.AppImage` 供下載。

## 冪等與復原

`auto-pr` 若偵測到已有開啟中的 `develop -> main` PR 僅追加留言不重複開單；`cd.yml` 於四平台全部成功前維持 Draft 狀態，失敗時不影響已公開版本。

## 結果

本機全套驗證與工作流程靜態稽核已全數通過；剩餘步驟為在實際 GitHub 遠端儲存庫完成初次推送與權限啟用後執行雲端實測。
