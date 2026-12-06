# Architecture

## 系統概觀

**Neo Gallery** 採用前後端分離的桌面架構：前端使用 Vite 8 + Vue 3.5 + Pinia 4 + TypeScript 6 + Tailwind CSS 4 負責目錄樹導覽、網格呈現、多選互動、拖放操作與 Lightbox 原圖預覽；後端使用 Tauri v2 (`2.13.0`) 與 Rust 2024 Edition 執行高效能遞迴目錄掃描、磁碟檔案操作、系統垃圾桶整合與非同步縮圖快取服務。

## 主要元件

| 元件 | 責任 | 允許依賴 | 禁止依賴 | 證據 |
| :--- | :--- | :--- | :--- | :--- |
| UI 元件層 | 渲染 Toolbar、Sidebar 子樹、圖片網格、Lightbox 與操作彈窗；處理拖放與鍵盤快捷鍵 | `src/stores/galleryStore.ts`、`src/utils/treeUtils.ts`、`src/services/tauriBridge.ts` (`buildImageUrl` / `pickDirectory`)、`src/types/gallery.ts` | 直接呼叫 `@tauri-apps/api/core` 的 `invoke` 或直接修改磁碟 | `src/components/*.vue`、`src/App.vue` |
| Pinia 狀態層 | 集中管理工作區根目錄、樹展開狀態、遞迴開關、多選集合、搜尋排序、最近目錄與同步刷新 | `src/services/tauriBridge.ts`、`src/utils/treeUtils.ts`、`src/types/gallery.ts` | 直接操作 DOM 或直接引用 Vue SFC 元件 | `src/stores/galleryStore.ts` |
| 前端通訊橋接層 | 封裝所有 Tauri IPC 指令、原生資料夾選擇器、檔案總管開啟與 `gallery://` URL 建構 | `@tauri-apps/api/core`、`@tauri-apps/plugin-dialog`、`@tauri-apps/plugin-opener`、`src/types/gallery.ts` | Pinia Store 或任何 UI 元件 | `src/services/tauriBridge.ts` |
| 前端純函式工具層 | 路徑正規化、子樹邊界判斷、遞迴/非遞迴圖片篩選與自然排序、格式化輸出 | `src/types/gallery.ts` | Browser 全域副作用（除純運算外）或 Tauri API | `src/utils/treeUtils.ts` |
| Tauri 入口與指令層 | 註冊外掛、狀態與 `gallery://` 協定；驗證呼叫端路徑授權並將阻塞 I/O 派送至 `spawn_blocking` | `state.rs`、`services/*`、`domain/*`、`error.rs`、`protocol.rs` | 直接在 async command 主執行緒執行大量同步磁碟掃描或圖像解碼 | `src-tauri/src/lib.rs`、`src-tauri/src/commands.rs` |
| 執行期授權與快取狀態 | 維護已授權根目錄集合 `authorized_roots`、縮圖快取路徑與解碼並行度 `Semaphore` | `error.rs`、`std::fs::canonicalize`、`tokio::sync::Semaphore` | 依賴上層 `commands.rs` 或 `protocol.rs` | `src-tauri/src/state.rs` |
| 自訂圖片協定層 | 透過 `gallery://` 非同步回應縮圖 (`mode=thumb`) 或原圖 (`mode=full`)，阻擋未授權與缺檔請求 | `state.rs`、`services/thumbnail.rs`、`error.rs` | 寫入或刪除圖庫原檔 | `src-tauri/src/protocol.rs` |
| 後端領域服務層 | `scanner` 遞迴建樹與讀尺寸；`file_ops` 執行複製/搬移/改名/刪除/建資料夾；`thumbnail` 產製與快取縮圖 | `domain/*`、`error.rs`、`walkdir`、`trash`、`image` | `tauri::WebviewWindow` 或 UI 視窗狀態 | `src-tauri/src/services/*.rs` |
| 領域模型與錯誤定義 | 定義前後端跨 IPC 對齊的 `camelCase` DTO 與結構化 `GalleryError` | `serde`、`thiserror` | 任何服務邏輯或 Tauri runtime 依賴 | `src-tauri/src/domain/models.rs`、`src-tauri/src/error.rs` |

## 資料與控制流程

1. **開啟與遞迴掃描**：使用者透過 `TheToolbar` 或 `TheSidebar` 觸發 `openDirectoryDialog()` -> `@tauri-apps/plugin-dialog` 回傳選定路徑 -> `tauriBridge.scanDirectory` 呼叫 Rust `scan_directory` -> `WorkspaceState::authorize_root` 正規化並加入白名單 -> `scanner::scan_directory` 走訪所有子目錄（略過隱藏目錄與 `._*`）並建構 `FolderNode` 樹與 `ImageEntry[]` -> 前端以 `shallowRef` 持有清單並預設遞迴顯示全部圖片。
2. **圖片載入與縮圖快取**：`ImageGridCard` 透過 `convertFileSrc(path, 'gallery')` 請求 `gallery://localhost/<encoded_path>?mode=thumb&w=400` -> `protocol::handle_gallery_protocol` 取得 `Semaphore` 許可證 -> `handle_gallery_request_sync` 驗證 `WorkspaceState::is_path_authorized` -> `thumbnail::serve_image_bytes` 查詢 FNV-1a 磁碟快取或縮放為 JPEG 原子寫入快取後回傳；雙擊開啟 `ImageLightbox` 時以 `mode=full` 讀取原圖。
3. **管理操作與一致性同步**：使用者執行複製、搬移（彈窗或拖放至 Sidebar 樹節點）、重新命名、刪除（預設 `Trash`，可選 `Permanent`）或新增子資料夾 -> Rust `commands.rs` 先檢查來源路徑授權再由 `file_ops` 執行磁碟操作 -> 前端收到 `BatchOperationReport` 或結果後自動呼叫 `refreshCurrentDirectory()` 重新掃描並同步樹狀計數、選取狀態與 Toast 通知。

## 執行邊界

- **前端與原生桌面邊界**：前端禁止直接存取本機檔案系統，所有磁碟讀取與變更必須經由 `tauriBridge.ts` 對應之 7 個 Rust IPC 指令或 `plugin-dialog` / `plugin-opener`。
- **Capabilities 與 CSP**：`src-tauri/capabilities/default.json` 僅對 `"main"` 視窗授予 `core:default`、`dialog:allow-open`、`opener:allow-reveal-item-in-dir`；`src-tauri/tauri.conf.json` 的 CSP 限制 `img-src` 僅允許 `'self' gallery: http://gallery.localhost asset: http://asset.localhost data: blob:`。
- **macOS E2E 雙軌隔離邊界**：由於上游 `tauri-driver` 不支援 macOS `WKWebView`，前端 Playwright E2E 僅在測試環境注入 `window.__TAURI_INTERNALS__` 與圖片 HTTP 路由（不更動 `src/` 生產碼）；後端 E2E 則以 Tauri `MockRuntime` 與共用 `configure_builder` 針對真實暫存磁碟執行 IPC 與協定驗證。

## 不變量與機械驗證

| 不變量 | 狀態 | 驗證方式 |
| :--- | :--- | :--- |
| TypeScript 嚴格模式與 Vue SFC 型別正確性 | 可執行規則 | `bun run typecheck` |
| 路徑子樹前綴邊界防誤判與 Store 互動邏輯 | 可執行規則 | `bun run test:unit` |
| 前端完整瀏覽器 UI 操作流程與真實圖片渲染 | 可執行規則 | `bun run test:e2e` |
| Rust 2024 格式化、零 Clippy 警告與禁用 `.unwrap()` | 可執行規則 | `bun run lint:backend` |
| 後端掃描、檔案衝突處理、縮圖快取與授權邊界單元測試 | 可執行規則 | `bun run test:backend:unit` |
| 後端無頭 Tauri `MockRuntime` IPC 生命週期與安全拒絕測試 | 可執行規則 | `bun run test:backend:e2e` |
| 全堆疊完整閉環驗證（依序執行上述所有檢查與正式建置） | 可執行規則 | `bun run verify` |
| GitHub Actions CI 與自動建立 PR（`develop` / PR 跑 Ubuntu；`main`/手動跑三平台） | 可執行規則 | `.github/workflows/ci.yml` 呼叫 `bun run verify` 並於 `develop` 通過後建立 `develop -> main` PR |
| GitHub Actions 跨平台 CD 原子發布（macOS ARM64、Windows x64、Linux x64） | 可執行規則 | `.github/workflows/cd.yml`（`prepare` -> 3 目標 `build` -> `publish` Release） |
| Vue SFC 元件僅透過 `src/services/tauriBridge.ts` 存取 Tauri API | 文件規則 | 程式碼審查 `src/components/*.vue` |

## 未確認事項

- GitHub Actions 尚未配置 Apple Developer ID 與 notarization 憑證；macOS bundle 使用 ad-hoc signing identity `-`，避免 Apple Silicon 下載後被判為損毀，但首次開啟仍可能需要使用者在「系統設定 > 隱私權與安全性」允許。Windows Authenticode 憑證也尚未配置。
