# 安全規格與信任邊界

本文件記錄 **Neo Gallery** 處理本機檔案系統、自訂協定與桌面權限時的實際安全邊界與不變量。

## 1. 信任邊界定義

| 邊界 | 保護機制 | 實作證據 |
| :--- | :--- | :--- |
| 前端 WebView ↔ 後端磁碟 | 前端無法直接存取任意檔案；僅能透過明確註冊的 7 個 IPC 指令與兩項系統外掛進行受控操作 | `src/services/tauriBridge.ts`、`src-tauri/src/commands.rs` |
| 自訂圖片協定 `gallery://` | 每次請求先經百分號解碼，再以 `WorkspaceState::is_path_authorized` 檢驗是否落於已授權根目錄內，未授權回傳 `403 Forbidden` | `src-tauri/src/protocol.rs`、`src-tauri/src/state.rs` |
| Tauri Capabilities 最小權限 | 僅對 `"main"` 視窗授權 `core:default`、`dialog:allow-open`、`opener:allow-reveal-item-in-dir` | `src-tauri/capabilities/default.json` |
| WebView CSP | 限制指令碼與圖片載入來源（`img-src 'self' gallery: http://gallery.localhost asset: http://asset.localhost data: blob:`） | `src-tauri/tauri.conf.json` |

## 2. 路徑授權與穿越防禦不變量

- **根目錄正規化白名單**：使用者僅能透過 `scan_directory`（經由原生檔案選擇器挑選）將目錄加入 `WorkspaceState::authorized_roots`，所有路徑均先執行 `std::fs::canonicalize`。
- **防兄弟前綴陷阱**：授權檢查使用 `Path::starts_with`（以路徑元件為單位比對），確保授權 `/tmp/photos` 不會誤放行 `/tmp/photos2/secret.png`。
- **防 `..` 路徑穿越**：對於尚未存在的檔案路徑（如查詢不存在檔名以區分 `403` 與 `404`），`resolve_canonical_without_traversal` 僅允許正常路徑元件 (`Component::Normal`)，遇到任何 `..` (`Component::ParentDir`) 一律判定為未授權。
- **檔名與資料夾名稱驗證**：`file_ops::validate_single_name` 拒絕空字串、`.`、`..`、`/`、`\` 與 `\0`，阻擋在 `rename_image` 與 `create_subfolder` 中夾帶相對路徑逃逸（回傳 `GalleryError::InvalidPath`）。

## 3. 檔案操作保護規則

- **禁止自我覆寫毀損**：`file_ops::resolve_conflict_path` 在判斷來源與目標為同一實體檔案時，即使使用者選擇 `ConflictStrategy::Overwrite` 也會安全略過，防止 `fs::copy` 將原圖截斷歸零。
- **安全刪除預設值**：介面刪除確認彈窗（`DeleteConfirmModal.vue`）預設採用 `DeleteMode::Trash`（移至系統垃圾桶）；僅在使用者顯式勾選二次警示方塊後才使用 `DeleteMode::Permanent`。
- **符號連結防迴圈**：`scanner::scan_directory` 使用 `WalkDir::new(...).follow_links(false)`，避免目錄符號連結造成無窮遞迴或跳出授權目錄。
- **縮圖資源限流**：`protocol::handle_gallery_protocol` 透過 `tokio::sync::Semaphore`（上限 8 個併發）限制同時解碼縮圖的執行緒數，避免大型資料夾造成記憶體暴增。

## 4. 安全驗證命令

```bash
bun run lint:backend
bun run test:backend:unit
bun run test:backend:e2e
```

其中 `src-tauri/tests/backend_e2e.rs` 直接驗證：
- 未授權檔案呼叫 `copy_images`、`delete_images`、`rename_image` 必須回傳 `UnauthorizedPath`。
- `rename_image` 傳入 `../escape.png` 必須回傳 `InvalidPath`。
- `gallery://` 存取授權目錄外檔案回傳 HTTP `403`，授權目錄內缺檔回傳 HTTP `404`。
