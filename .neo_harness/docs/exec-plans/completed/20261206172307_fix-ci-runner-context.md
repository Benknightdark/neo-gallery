# 修正 GitHub Actions 工作流程 runner Context 與 ShellCheck 競態問題

## 目的與成果

修正推送至 GitHub 後回報的工作流程解析錯誤 `Invalid workflow file: .github/workflows/ci.yml#L1 (Line: 29, Col: 33): Unrecognized named-value: 'runner'`，並消除 `.github/workflows/cd.yml` 中 `actionlint` 檢出的 `SC2337` 管線競態警告，確保兩個工作流程皆通過 `actionlint` 零錯誤檢查。

## 背景

在 GitHub Actions 中，`jobs.<job_id>.env` 於 Runner 尚未指派前即進行求值，不允許存取 `runner` context；此外，在 `set -euo pipefail` 模式下執行 `git ls-remote ... | grep -q .` 可能因 `grep -q` 提早結束而觸發 `SIGPIPE`。

重要路徑：
- `.github/workflows/ci.yml`
- `.github/workflows/cd.yml`
- `.neo_harness/docs/runtime-and-testing.md`
- `.neo_harness/docs/scripts.md`

## 目前與期望行為

目前：`ci.yml` 與 `cd.yml` 已依 `actionlint` 與官方 context 可用性規範修正，通過本機所有靜態與整合檢查。

期望：推送至 GitHub 後，GitHub Actions 解析器能正確載入並執行 `ci.yml` 與 `cd.yml`，不出現 `Unrecognized named-value` 或無預期的指令碼終止錯誤。

## 架構與限制

- Step 層級的 `env` 與 `with` 才可使用 `runner.temp`；Job 層級 `env` 僅能存取 `github`、`inputs`、`matrix`、`needs`、`secrets`、`strategy`、`vars`。
- 異動 `.github/workflows/*.yml` 後必須執行 `actionlint` 驗證。

## 工作計畫

### 里程碑 1：修正工作流程檔案
移除 `ci.yml` 中 `jobs.verify.env` 內的 `runner.temp` 參照，改於各對應步驟下使用 `runner.temp`；同時改寫 `cd.yml` 的 Tag 檢查腳本避免 `pipefail` + `grep -q` 競態。

### 里程碑 2：Harness 紀錄與閉環驗證
將 `actionlint` 命令補入 `.neo_harness/docs/scripts.md` 與 `runtime-and-testing.md`，執行 `actionlint`、Harness 規格稽核與 `bun run verify`。

## 進度

- [x] 修正 `.github/workflows/ci.yml` 將 `PLAYWRIGHT_BROWSERS_PATH` 移至步驟層級
- [x] 修正 `.github/workflows/cd.yml` 消除 `SC2337` 管線競態
- [x] 更新 `.neo_harness/docs/scripts.md` 與 `runtime-and-testing.md`
- [x] 執行 `actionlint -verbose .github/workflows/ci.yml .github/workflows/cd.yml` 通過（0 錯誤、0 警告）
- [x] 執行 Harness 閉環檢查與 `bun run verify` 全數通過

## 發現

- GitHub Actions 線上驗證器與本地 `actionlint` 對表達式可用 Context 檢查一致：`jobs.<job_id>.env` 不接受 `runner.*`；先前僅用通用 YAML 解析器無法檢查出 GitHub Actions 特有的 Context 作用域規則。

## 決策紀錄

### 1. 將 `PLAYWRIGHT_BROWSERS_PATH` 下移至步驟層級並納入 `actionlint` 檢查流程
決策：於 `actions/cache@v6` 的 `path` 與 Playwright 相關步驟的 `env:` 分別指定 `runner.temp` 底下的 `ms-playwright` 目錄，並在測試手冊中補列 `actionlint` 本地檢查。
依據：維持臨時目錄隔離於 `runner.temp` 內而不污染工作區，且能直接通過本地 `actionlint` 與 GitHub 伺服器端解析。

## 具體步驟

工作流程驗證命令：

    actionlint -verbose .github/workflows/ci.yml .github/workflows/cd.yml

全專案統一驗證命令：

    bun run verify

預期結果：兩者皆以回傳碼 `0` 結束且無任何錯誤或警告。

## 驗證

自動驗證：

    actionlint -verbose .github/workflows/ci.yml .github/workflows/cd.yml && bun run verify

手動驗收：將更新後的工作流程推送至 GitHub，確認不再出現 `Invalid workflow file` 錯誤且 Actions 正常觸發。

## 冪等與復原

僅調整工作流程 YAML 作用域與單一條件判斷，可隨時透過版本控制回復或修改。

## 結果

本機 `actionlint` 靜態分析、Harness 閉環稽核與 `bun run verify` 均已通過，修正完成。
