use serde::{Deserialize, Serialize};

/// 單張圖片的後端索引資料
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ImageEntry {
    pub path: String,
    pub name: String,
    pub parent_dir: String,
    pub relative_dir: String,
    pub extension: String,
    pub size_bytes: u64,
    pub modified_ms: u64,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

/// Sidebar 樹狀目錄節點
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FolderNode {
    pub path: String,
    pub name: String,
    pub relative_path: String,
    pub direct_image_count: usize,
    pub total_image_count: usize,
    pub children: Vec<FolderNode>,
}

/// 目錄遞迴掃描回傳結果
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
    pub root_path: String,
    pub root_name: String,
    pub tree: FolderNode,
    pub images: Vec<ImageEntry>,
    pub skipped_entries: usize,
}

/// 複製或搬移遇到同名檔案時的衝突處理策略
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ConflictStrategy {
    AutoRename,
    Overwrite,
    Skip,
}

/// 刪除模式：系統垃圾桶或永久刪除
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum DeleteMode {
    Trash,
    Permanent,
}

/// 批次檔案操作單項結果狀態
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum BatchItemStatus {
    Succeeded,
    Skipped,
    Failed,
}

/// 批次檔案操作單筆明細
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BatchItemResult {
    pub source_path: String,
    pub target_path: Option<String>,
    pub status: BatchItemStatus,
    pub error: Option<String>,
}

/// 批次檔案操作總結報告
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BatchOperationReport {
    pub succeeded: usize,
    pub skipped: usize,
    pub failed: usize,
    pub items: Vec<BatchItemResult>,
}
