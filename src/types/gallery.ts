/** 單張圖片的後端索引資料 */
export interface ImageEntry {
  path: string;
  name: string;
  parentDir: string;
  relativeDir: string;
  extension: string;
  sizeBytes: number;
  modifiedMs: number;
  width: number | null;
  height: number | null;
}

/** Sidebar 樹狀目錄節點 */
export interface FolderNode {
  path: string;
  name: string;
  relativePath: string;
  directImageCount: number;
  totalImageCount: number;
  children: FolderNode[];
}

/** 目錄遞迴掃描回傳結果 */
export interface ScanResult {
  rootPath: string;
  rootName: string;
  tree: FolderNode;
  images: ImageEntry[];
  skippedEntries: number;
}

/** 複製或搬移遇到同名檔案時的衝突處理策略 */
export type ConflictStrategy = 'autoRename' | 'overwrite' | 'skip';

/** 刪除模式：移至系統垃圾桶或永久刪除 */
export type DeleteMode = 'trash' | 'permanent';

/** 批次檔案操作單項狀態 */
export type BatchItemStatus = 'succeeded' | 'skipped' | 'failed';

/** 批次檔案操作單項明細 */
export interface BatchItemResult {
  sourcePath: string;
  targetPath: string | null;
  status: BatchItemStatus;
  error: string | null;
}

/** 批次檔案操作總結報告 */
export interface BatchOperationReport {
  succeeded: number;
  skipped: number;
  failed: number;
  items: BatchItemResult[];
}

/** 圖片排序欄位 */
export type SortField = 'name' | 'modifiedMs' | 'sizeBytes' | 'extension';

/** 排序方向 */
export type SortDirection = 'asc' | 'desc';

/** 圖片傳輸操作類型 */
export type TransferAction = 'copy' | 'move';

/** Toast 通知類型 */
export type ToastType = 'success' | 'warning' | 'error' | 'info';

/** Toast 通知項目 */
export interface ToastMessage {
  id: string;
  type: ToastType;
  title: string;
  detail?: string;
}

/** 後端指令回傳的結構化錯誤 */
export interface GalleryCommandError {
  code: string;
  message: string;
}
