import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';
import { revealItemInDir } from '@tauri-apps/plugin-opener';
import type {
  BatchOperationReport,
  ConflictStrategy,
  DeleteMode,
  FolderNode,
  GalleryCommandError,
  ScanResult,
} from '@/types/gallery';

function isCommandError(value: unknown): value is GalleryCommandError {
  return (
    typeof value === 'object' &&
    value !== null &&
    'code' in value &&
    'message' in value &&
    typeof (value as Record<string, unknown>).message === 'string'
  );
}

/** 將未知錯誤正規化為可顯示於 UI 的繁體中文訊息 */
export function formatBridgeError(error: unknown): string {
  if (isCommandError(error)) {
    return error.message;
  }
  if (error instanceof Error) {
    return error.message;
  }
  if (typeof error === 'string') {
    return error;
  }
  return '發生未預期的系統錯誤';
}

/** 開啟系統原生資料夾選擇器 */
export async function pickDirectory(
  title = '選擇圖片資料夾',
  defaultPath?: string,
): Promise<string | null> {
  const selected = await open({
    directory: true,
    multiple: false,
    title,
    defaultPath,
  });

  if (typeof selected === 'string' && selected.length > 0) {
    return selected;
  }
  return null;
}

/** 在作業系統檔案總管中顯示指定檔案或資料夾 */
export async function revealInFileManager(path: string): Promise<void> {
  await revealItemInDir(path);
}

/** 呼叫 Rust 後端遞迴掃描指定目錄 */
export async function scanDirectory(
  rootPath: string,
  includeHidden = false,
): Promise<ScanResult> {
  return invoke<ScanResult>('scan_directory', { rootPath, includeHidden });
}

/** 批次複製圖片至目標資料夾 */
export async function copyImages(
  sourcePaths: string[],
  targetDir: string,
  conflictStrategy: ConflictStrategy,
): Promise<BatchOperationReport> {
  return invoke<BatchOperationReport>('copy_images', {
    sourcePaths,
    targetDir,
    conflictStrategy,
  });
}

/** 批次搬移圖片至目標資料夾 */
export async function moveImages(
  sourcePaths: string[],
  targetDir: string,
  conflictStrategy: ConflictStrategy,
): Promise<BatchOperationReport> {
  return invoke<BatchOperationReport>('move_images', {
    sourcePaths,
    targetDir,
    conflictStrategy,
  });
}

/** 批次刪除圖片（移至垃圾桶或永久刪除） */
export async function deleteImages(
  paths: string[],
  mode: DeleteMode,
): Promise<BatchOperationReport> {
  return invoke<BatchOperationReport>('delete_images', { paths, mode });
}

/** 重新命名單張圖片 */
export async function renameImage(sourcePath: string, newName: string): Promise<string> {
  return invoke<string>('rename_image', { sourcePath, newName });
}

/** 在指定目錄下建立子資料夾 */
export async function createSubfolder(
  parentDir: string,
  folderName: string,
): Promise<FolderNode> {
  return invoke<FolderNode>('create_subfolder', { parentDir, folderName });
}

/** 清除後端磁碟縮圖快取 */
export async function clearThumbnailCache(): Promise<number> {
  return invoke<number>('clear_thumbnail_cache');
}

/** 產生用於 `<img>` 載入本機圖片的 `gallery://` 自訂協定 URL */
export function buildImageUrl(
  path: string,
  mode: 'thumb' | 'full',
  modifiedMs = 0,
  maxEdge = 400,
): string {
  const baseUrl = convertFileSrc(path, 'gallery');
  const separator = baseUrl.includes('?') ? '&' : '?';
  if (mode === 'full') {
    return `${baseUrl}${separator}mode=full&v=${modifiedMs}`;
  }
  return `${baseUrl}${separator}mode=thumb&w=${maxEdge}&v=${modifiedMs}`;
}
