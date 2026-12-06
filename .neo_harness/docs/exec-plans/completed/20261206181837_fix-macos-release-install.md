# 修復 macOS GitHub Release 安裝檔

## 目的與可觀察成果

- GitHub Actions 僅建置 Apple Silicon (`aarch64-apple-darwin`) macOS 安裝檔，不再建置 Intel (`x86_64-apple-darwin`) 產物。
- macOS App bundle 採 ad-hoc code signing，修正從瀏覽器下載後被 macOS 判為「已損毀」的問題。
- 同步 CD 架構、發行文件與未配置 Apple Developer ID / notarization 的限制。

## 背景與重要路徑

- `.github/workflows/cd.yml`：建立 Draft Release、跨平台打包並發布。
- `src-tauri/tauri.conf.json`：Tauri bundle 設定。
- `.neo_harness/ARCHITECTURE.md`：平台建置不變量與簽章限制。
- `.neo_harness/docs/runtime-and-testing.md`：GitHub Actions 與安裝排解說明。

## 目前與期望行為

目前 CD 同時建置 Apple Silicon 與 Intel macOS 目標。已下載的 Apple Silicon DMG 內 App 僅有 linker ad-hoc signature，bundle 沒有完整簽章；`codesign` 顯示 `code has no resources but signature indicates they must be present`。GitHub repository 尚無 Actions secrets，且本機只有 Apple Development identity，無法替這次變更配置 Developer ID 簽章與 notarization。

期望 CD 僅輸出 Apple Silicon macOS 產物，並由 Tauri 使用 `signingIdentity: "-"` 為 bundle 簽章，避免下載後顯示「已損毀」。若 GitHub Actions 設定完整的六個 Apple Developer ID / notarization secrets，CD 改用正式簽署和公證；否則使用 ad-hoc 簽章，首次開啟時仍可能需要使用者在「系統設定 > 隱私權與安全性」允許開啟。

## 架構與限制

- 保留 Windows x64 與 Linux x64 產物及既有三階段原子發布流程。
- 不加入或提交任何憑證、密碼或 Apple 帳號資料。
- 若日後要免除使用者手動允許，需設定 Apple Developer ID Application 憑證和 Apple notarization credentials。

## 里程碑與進度

- [x] 檢查現有 GitHub Release DMG 與簽章狀態。
- [x] 從 CD 矩陣移除 macOS Intel 目標。
- [x] 設定 macOS ad-hoc signing identity，並支援完整 Developer ID / notarization secrets。
- [x] 更新 Harness 架構與安裝排解文件。
- [x] 執行工作流程靜態檢查、Tauri macOS bundle 驗證與專案統一驗證。
- [x] 記錄結果並將本計畫移至 `completed/`。

## 發現與決策

1. 最新 Release `v0.1.0-build.2` 同時包含 `aarch64` 和 `x64` DMG；用戶提供的「已損毀」訊息與已下載 DMG 的檢查結果一致。
2. DMG 內的 arm64 App 顯示 `Signature=adhoc`、`TeamIdentifier=not set`，且 bundle 驗證失敗，原因是目前沒有設定 Tauri macOS bundle signing identity。
3. 官方 Tauri 文件說明 ad-hoc identity `-` 可避免 Apple Silicon 下載 App 被判為損毀，但不會免除 Gatekeeper 的使用者允許步驟。CD 現在在完全沒有 Apple secrets 時採 ad-hoc；若只設定部分 secret 則停止 macOS build，完整六項 secret 到位時才使用 Developer ID 簽章和 notarization。

## 具體命令與預期結果

- `actionlint .github/workflows/cd.yml .github/workflows/ci.yml`：GitHub Actions YAML 與 expressions 通過。
- `bun run tauri build --target aarch64-apple-darwin`：成功產生 Apple Silicon macOS bundle / DMG。
- `codesign --verify --deep --strict <app>`：bundle 完整簽章驗證通過。
- `hdiutil verify <dmg>`：DMG checksum valid。
- `spctl --assess --type execute <app>`：ad-hoc bundle 預期仍被 Gatekeeper 拒絕，使用者需允許首次開啟。
- `bun run verify`：專案統一驗證成功。

## 自動與手動驗證

- 自動檢查 workflow lint 與 `bun run verify`。
- 本機 macOS 實際打包後檢查僅有 Apple Silicon DMG，並確認 bundle 的簽章可驗證。
- GitHub Actions 發行後，手動下載最新 DMG，確認不再出現「已損毀」對話框；首次啟動依 macOS 提示到「隱私權與安全性」允許開啟。

## 冪等、失敗復原與回復方式

- 工作流程矩陣與 `tauri.conf.json` 為宣告式設定，可重複執行。
- 若打包或簽章驗證失敗，保留 Draft Release，不發布不完整產物。
- 回復時還原本計畫涉及的 workflow、Tauri 設定與 Harness 文件即可；不需要調整使用者資料或本機系統設定。

## 完成結果與剩餘工作

- `actionlint .github/workflows/ci.yml .github/workflows/cd.yml` 通過。
- 本機 Apple Silicon Tauri build 成功，產生 12.94 MiB `.app` 與 3.69 MiB DMG；`codesign --verify --deep --strict` 顯示 bundle valid，`hdiutil verify` 顯示 DMG checksum valid。
- `spctl` 拒絕 ad-hoc bundle，符合未 notarized app 仍需手動允許的限制；Tauri build 亦提示目前缺少 notarization credentials。
- `env -u NO_COLOR bun run verify` 回傳碼 `0` 且無警告；前端、Playwright（5 項）、Rust lint、後端 unit（9 項）與後端 E2E（3 項）全部通過。
- GitHub 遠端的既有 Release 尚未重建。推送或合併變更至 `main` 後，CD 才會發布只含 Apple Silicon 的新 macOS 產物；若需直接通過 Gatekeeper，需先在 GitHub Actions 設定文件列出的六個 Apple secrets。
