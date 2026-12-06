| 指令 | 用途 |
| :--- | :--- |
| `bun install` | 安裝並鎖定前端與 Tauri CLI 相依套件 |
| `bun install --frozen-lockfile` | 依既有 `bun.lock` 嚴格安裝相依套件（供 CI 與可重現建置使用） |
| `bun run dev` | 啟動 Vite 開發伺服器（埠號 1420） |
| `bun run build` | 執行 `vue-tsc --noEmit` 型別檢查並建置前端產物至 `dist/` |
| `bun run preview` | 本機預覽建置後的 `dist/` 靜態產物 |
| `bun run typecheck` | 執行 TypeScript 與 Vue SFC 靜態型別檢查（`vue-tsc --noEmit`） |
| `bun run test:unit` | 以 Vitest 執行前端工具、Store 與元件單元測試 |
| `bun run test:e2e` | 以 Playwright 執行前端瀏覽器端對端測試 |
| `bun run lint:backend` | 檢查 Rust 程式碼格式並以 `-D warnings` 執行 Clippy 全目標靜態檢查 |
| `bun run test:backend:unit` | 執行 `src-tauri` 函式庫內部單元測試 |
| `bun run test:backend:e2e` | 執行 `src-tauri/tests/` 下之 Tauri 無頭端對端整合測試 |
| `bun run verify` | 統一驗證入口：依序執行型別檢查、前端 Unit、建置、前端 E2E、後端 Lint 與前後端後置測試 |
| `bun run tauri dev` | 啟動完整 Tauri 桌面開發視窗並自動連線至 Vite |
| `bun run tauri build` | 建置並打包發行用 Tauri 原生桌面應用程式 |
| `bun run tauri icon src-tauri/icons/icon.png` | 依來源圖示產生 macOS (`.icns`)、Windows (`.ico`) 與各尺寸 PNG 圖示資源 |
| `actionlint .github/workflows/ci.yml .github/workflows/cd.yml` | 本機靜態檢查 GitHub Actions 工作流程運算式、Context 權限與內嵌 Shell 腳本（需已安裝 `actionlint`） |
| `cargo fmt --manifest-path src-tauri/Cargo.toml` | 自動格式化 `src-tauri` 所有 Rust 原始碼 |
| `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` | 檢查 `src-tauri` Rust 原始碼是否符合標準格式 |
| `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` | 對 `src-tauri` 所有目標執行嚴格 Clippy 靜態分析 |
| `cargo test --manifest-path src-tauri/Cargo.toml` | 執行 `src-tauri` 全部單元測試與整合測試 |
| `cargo check --manifest-path src-tauri/Cargo.toml --all-targets` | 編譯檢查 `src-tauri` 函式庫、執行檔與測試目標 |
