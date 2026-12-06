import type { FolderNode, ImageEntry, SortDirection, SortField } from '@/types/gallery';

export interface FilterSortOptions {
  selectedFolderPath: string | null;
  includeSubfolders: boolean;
  searchQuery: string;
  sortField: SortField;
  sortDirection: SortDirection;
}

export interface FlattenedFolder {
  node: FolderNode;
  depth: number;
}

/** 正規化路徑分隔符號並移除多餘結尾斜線 */
export function normalizePath(inputPath: string): string {
  const unified = inputPath.replace(/\\/g, '/');
  if (unified === '/' || /^[A-Za-z]:\/$/.test(unified)) {
    return unified;
  }
  return unified.replace(/\/+$/, '');
}

/** 判斷候選目錄是否等於目標資料夾或位於其遞迴子目錄內（避免前綴誤判） */
export function isDescendantOrSameDir(candidateDir: string, folderPath: string): boolean {
  const normCandidate = normalizePath(candidateDir);
  const normFolder = normalizePath(folderPath);
  if (normFolder === '/') {
    return normCandidate.startsWith('/');
  }
  return normCandidate === normFolder || normCandidate.startsWith(`${normFolder}/`);
}

/** 遞迴收集整棵子樹中的所有資料夾路徑 */
export function collectFolderPaths(node: FolderNode): string[] {
  const result: string[] = [node.path];
  for (const child of node.children) {
    result.push(...collectFolderPaths(child));
  }
  return result;
}

/** 將樹狀結構攤平為帶有深度層級的陣列，方便目標選擇器顯示 */
export function flattenFolders(root: FolderNode | null, depth = 0): FlattenedFolder[] {
  if (!root) {
    return [];
  }
  const list: FlattenedFolder[] = [{ node: root, depth }];
  for (const child of root.children) {
    list.push(...flattenFolders(child, depth + 1));
  }
  return list;
}

/** 在子樹中依路徑尋找目標資料夾節點 */
export function findFolderNode(root: FolderNode | null, targetPath: string): FolderNode | null {
  if (!root) {
    return null;
  }
  const normalizedTarget = normalizePath(targetPath);
  if (normalizePath(root.path) === normalizedTarget) {
    return root;
  }
  for (const child of root.children) {
    const found = findFolderNode(child, targetPath);
    if (found) {
      return found;
    }
  }
  return null;
}

/** 取得從根目錄一路走到目前選取資料夾的麵包屑節點陣列 */
export function getBreadcrumbNodes(
  root: FolderNode | null,
  selectedPath: string | null,
): FolderNode[] {
  if (!root) {
    return [];
  }
  if (!selectedPath) {
    return [root];
  }
  const normalizedTarget = normalizePath(selectedPath);

  function walk(node: FolderNode): FolderNode[] | null {
    if (normalizePath(node.path) === normalizedTarget) {
      return [node];
    }
    for (const child of node.children) {
      const subPath = walk(child);
      if (subPath) {
        return [node, ...subPath];
      }
    }
    return null;
  }

  return walk(root) ?? [root];
}

const naturalCollator = new Intl.Collator(undefined, {
  numeric: true,
  sensitivity: 'base',
});

/** 依資料夾範圍、遞迴模式、搜尋關鍵字與排序設定過濾並排序圖片 */
export function filterAndSortImages(
  images: readonly ImageEntry[],
  options: FilterSortOptions,
): ImageEntry[] {
  const query = options.searchQuery.trim().toLowerCase();
  const normalizedSelected = options.selectedFolderPath
    ? normalizePath(options.selectedFolderPath)
    : null;

  const filtered = images.filter((img) => {
    if (normalizedSelected !== null) {
      const folderMatch = options.includeSubfolders
        ? isDescendantOrSameDir(img.parentDir, normalizedSelected)
        : normalizePath(img.parentDir) === normalizedSelected;
      if (!folderMatch) {
        return false;
      }
    }

    if (query.length > 0) {
      const nameHit = img.name.toLowerCase().includes(query);
      const relHit = img.relativeDir.toLowerCase().includes(query);
      const extHit = img.extension.toLowerCase().includes(query);
      if (!nameHit && !relHit && !extHit) {
        return false;
      }
    }

    return true;
  });

  const factor = options.sortDirection === 'asc' ? 1 : -1;

  return filtered.slice().sort((a, b) => {
    let cmp = 0;
    switch (options.sortField) {
      case 'name':
        cmp = naturalCollator.compare(a.name, b.name);
        break;
      case 'modifiedMs':
        cmp = a.modifiedMs - b.modifiedMs;
        break;
      case 'sizeBytes':
        cmp = a.sizeBytes - b.sizeBytes;
        break;
      case 'extension':
        cmp = naturalCollator.compare(a.extension, b.extension);
        break;
    }

    if (cmp !== 0) {
      return cmp * factor;
    }
    return naturalCollator.compare(a.path, b.path);
  });
}

/** 將位元組大小格式化為易讀字串 */
export function formatFileSize(bytes: number): string {
  if (bytes < 1024) {
    return `${bytes} B`;
  }
  const units = ['KB', 'MB', 'GB', 'TB'];
  let value = bytes / 1024;
  let unitIndex = 0;
  while (value >= 1024 && unitIndex < units.length - 1) {
    value /= 1024;
    unitIndex += 1;
  }
  const unitLabel = units[unitIndex] ?? 'TB';
  return `${value >= 10 ? value.toFixed(1) : value.toFixed(2)} ${unitLabel}`;
}

/** 將毫秒時間戳格式化為本地日期時間 */
export function formatDateTime(ms: number): string {
  if (!ms || ms <= 0) {
    return '未知時間';
  }
  return new Intl.DateTimeFormat('zh-TW', {
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
  }).format(new Date(ms));
}
