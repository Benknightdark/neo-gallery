import { defineStore } from 'pinia';
import { computed, ref, shallowRef } from 'vue';
import * as tauriBridge from '@/services/tauriBridge';
import type {
  BatchOperationReport,
  ConflictStrategy,
  DeleteMode,
  FolderNode,
  ImageEntry,
  SortDirection,
  SortField,
  ToastMessage,
  ToastType,
  TransferAction,
} from '@/types/gallery';
import {
  collectFolderPaths,
  filterAndSortImages,
  findFolderNode,
  flattenFolders,
  getBreadcrumbNodes,
  normalizePath,
} from '@/utils/treeUtils';

const RECENT_FOLDERS_STORAGE_KEY = 'neo-gallery:recent-folders';
const MAX_RECENT_FOLDERS = 6;

function readRecentFolders(): string[] {
  try {
    const raw = window.localStorage.getItem(RECENT_FOLDERS_STORAGE_KEY);
    if (!raw) {
      return [];
    }
    const parsed: unknown = JSON.parse(raw);
    if (!Array.isArray(parsed)) {
      return [];
    }
    return parsed.filter((item): item is string => typeof item === 'string' && item.length > 0);
  } catch {
    return [];
  }
}

function writeRecentFolders(folders: string[]): void {
  try {
    window.localStorage.setItem(RECENT_FOLDERS_STORAGE_KEY, JSON.stringify(folders));
  } catch {
    // 無權限或無痕模式下略過本機快取寫入
  }
}

export interface SelectionModifier {
  ctrlKey?: boolean;
  metaKey?: boolean;
  shiftKey?: boolean;
}

export const useGalleryStore = defineStore('gallery', () => {
  // 1. 核心工作區狀態
  const rootPath = ref<string | null>(null);
  const rootName = ref<string>('');
  const folderTree = ref<FolderNode | null>(null);
  const images = shallowRef<ImageEntry[]>([]);

  // 2. Sidebar 與篩選檢視狀態
  const selectedFolderPath = ref<string | null>(null);
  const expandedFolderPaths = ref<Set<string>>(new Set());
  const includeSubfolders = ref<boolean>(true);
  const hideEmptyFolders = ref<boolean>(false);
  const searchQuery = ref<string>('');
  const sortField = ref<SortField>('name');
  const sortDirection = ref<SortDirection>('asc');
  const thumbnailSize = ref<number>(196);

  // 3. 選取與檢視器狀態
  const selectedImagePaths = ref<Set<string>>(new Set());
  const lastClickedImagePath = ref<string | null>(null);
  const lightboxImagePath = ref<string | null>(null);
  const recentFolders = ref<string[]>(readRecentFolders());

  // 4. 非同步進度與通知狀態
  const isScanning = ref<boolean>(false);
  const isOperating = ref<boolean>(false);
  const errorMessage = ref<string | null>(null);
  const toasts = ref<ToastMessage[]>([]);

  // 5. 計算屬性 (純衍生狀態，無副作用)
  const filteredImages = computed<ImageEntry[]>(() => {
    return filterAndSortImages(images.value, {
      selectedFolderPath: selectedFolderPath.value,
      includeSubfolders: includeSubfolders.value,
      searchQuery: searchQuery.value,
      sortField: sortField.value,
      sortDirection: sortDirection.value,
    });
  });

  const selectedImages = computed<ImageEntry[]>(() => {
    const selected = selectedImagePaths.value;
    if (selected.size === 0) {
      return [];
    }
    return images.value.filter((img) => selected.has(img.path));
  });

  const selectedCount = computed<number>(() => selectedImagePaths.value.size);

  const selectedFolderNode = computed<FolderNode | null>(() => {
    if (!folderTree.value) {
      return null;
    }
    if (!selectedFolderPath.value) {
      return folderTree.value;
    }
    return findFolderNode(folderTree.value, selectedFolderPath.value) ?? folderTree.value;
  });

  const breadcrumbNodes = computed<FolderNode[]>(() => {
    return getBreadcrumbNodes(folderTree.value, selectedFolderPath.value);
  });

  const allFoldersFlat = computed(() => flattenFolders(folderTree.value));

  const lightboxIndex = computed<number>(() => {
    if (!lightboxImagePath.value) {
      return -1;
    }
    return filteredImages.value.findIndex((img) => img.path === lightboxImagePath.value);
  });

  const lightboxImage = computed<ImageEntry | null>(() => {
    const idx = lightboxIndex.value;
    if (idx < 0) {
      return null;
    }
    return filteredImages.value[idx] ?? null;
  });

  // 6. Toast 輔助方法
  function pushToast(type: ToastType, title: string, detail?: string): void {
    const id = `${Date.now()}-${Math.random().toString(36).slice(2, 8)}`;
    toasts.value = [...toasts.value, { id, type, title, detail }];
    window.setTimeout(() => {
      dismissToast(id);
    }, 4500);
  }

  function dismissToast(id: string): void {
    toasts.value = toasts.value.filter((item) => item.id !== id);
  }

  function recordRecentFolder(path: string): void {
    const normalized = normalizePath(path);
    const updated = [
      path,
      ...recentFolders.value.filter((item) => normalizePath(item) !== normalized),
    ].slice(0, MAX_RECENT_FOLDERS);
    recentFolders.value = updated;
    writeRecentFolders(updated);
  }

  // 7. 目錄開啟與重新同步動作
  async function openDirectoryDialog(): Promise<void> {
    try {
      const picked = await tauriBridge.pickDirectory(
        '選擇要管理的圖片目錄',
        rootPath.value ?? undefined,
      );
      if (picked) {
        await loadDirectory(picked);
      }
    } catch (error) {
      const msg = tauriBridge.formatBridgeError(error);
      errorMessage.value = msg;
      pushToast('error', '開啟資料夾對話框失敗', msg);
    }
  }

  async function loadDirectory(targetPath: string, preserveUiState = false): Promise<void> {
    isScanning.value = true;
    errorMessage.value = null;

    try {
      const result = await tauriBridge.scanDirectory(targetPath, false);
      const isSameRoot =
        preserveUiState &&
        rootPath.value !== null &&
        normalizePath(rootPath.value) === normalizePath(result.rootPath);

      rootPath.value = result.rootPath;
      rootName.value = result.rootName;
      folderTree.value = result.tree;
      images.value = result.images;
      recordRecentFolder(result.rootPath);

      if (isSameRoot) {
        // 保留仍存在的資料夾選取與展開狀態，同時清理已不存在的圖片選取
        const existingFolders = new Set(collectFolderPaths(result.tree));
        if (!selectedFolderPath.value || !existingFolders.has(selectedFolderPath.value)) {
          selectedFolderPath.value = result.rootPath;
        }
        const nextExpanded = new Set<string>([result.rootPath]);
        for (const expanded of expandedFolderPaths.value) {
          if (existingFolders.has(expanded)) {
            nextExpanded.add(expanded);
          }
        }
        expandedFolderPaths.value = nextExpanded;

        const existingImages = new Set(result.images.map((img) => img.path));
        const nextSelected = new Set<string>();
        for (const selected of selectedImagePaths.value) {
          if (existingImages.has(selected)) {
            nextSelected.add(selected);
          }
        }
        selectedImagePaths.value = nextSelected;
        if (lightboxImagePath.value && !existingImages.has(lightboxImagePath.value)) {
          lightboxImagePath.value = null;
        }
      } else {
        selectedFolderPath.value = result.rootPath;
        // 預設展開根目錄與第一層子資料夾，方便一眼掌握目錄結構
        const initialExpanded = new Set<string>([result.rootPath]);
        for (const child of result.tree.children) {
          initialExpanded.add(child.path);
        }
        expandedFolderPaths.value = initialExpanded;
        selectedImagePaths.value = new Set();
        lastClickedImagePath.value = null;
        lightboxImagePath.value = null;
      }
    } catch (error) {
      const msg = tauriBridge.formatBridgeError(error);
      errorMessage.value = msg;
      pushToast('error', '掃描圖片目錄失敗', msg);
    } finally {
      isScanning.value = false;
    }
  }

  async function refreshCurrentDirectory(): Promise<void> {
    if (!rootPath.value) {
      return;
    }
    await loadDirectory(rootPath.value, true);
  }

  // 8. Sidebar 子樹導覽動作
  function selectFolder(path: string): void {
    selectedFolderPath.value = path;
    selectedImagePaths.value = new Set();
    lastClickedImagePath.value = null;
  }

  function toggleFolderExpand(path: string): void {
    const next = new Set(expandedFolderPaths.value);
    if (next.has(path)) {
      next.delete(path);
    } else {
      next.add(path);
    }
    expandedFolderPaths.value = next;
  }

  function expandFolderAncestors(targetPath: string): void {
    if (!folderTree.value) {
      return;
    }
    const chain = getBreadcrumbNodes(folderTree.value, targetPath);
    const next = new Set(expandedFolderPaths.value);
    for (const node of chain) {
      next.add(node.path);
    }
    expandedFolderPaths.value = next;
  }

  function expandAllFolders(): void {
    if (!folderTree.value) {
      return;
    }
    expandedFolderPaths.value = new Set(collectFolderPaths(folderTree.value));
  }

  function collapseAllFolders(): void {
    if (!rootPath.value) {
      expandedFolderPaths.value = new Set();
      return;
    }
    expandedFolderPaths.value = new Set([rootPath.value]);
  }

  // 9. 多選互動邏輯
  function handleImageClick(path: string, modifiers: SelectionModifier = {}): void {
    const visible = filteredImages.value;
    const isToggle = Boolean(modifiers.ctrlKey || modifiers.metaKey);
    const isRange = Boolean(modifiers.shiftKey);

    if (isRange && lastClickedImagePath.value) {
      const anchorIdx = visible.findIndex((img) => img.path === lastClickedImagePath.value);
      const currentIdx = visible.findIndex((img) => img.path === path);
      if (anchorIdx !== -1 && currentIdx !== -1) {
        const start = Math.min(anchorIdx, currentIdx);
        const end = Math.max(anchorIdx, currentIdx);
        const next = isToggle ? new Set(selectedImagePaths.value) : new Set<string>();
        for (let idx = start; idx <= end; idx += 1) {
          const item = visible[idx];
          if (item) {
            next.add(item.path);
          }
        }
        selectedImagePaths.value = next;
        return;
      }
    }

    if (isToggle) {
      const next = new Set(selectedImagePaths.value);
      if (next.has(path)) {
        next.delete(path);
      } else {
        next.add(path);
      }
      selectedImagePaths.value = next;
      lastClickedImagePath.value = path;
      return;
    }

    selectedImagePaths.value = new Set([path]);
    lastClickedImagePath.value = path;
  }

  function toggleSingleSelection(path: string): void {
    handleImageClick(path, { ctrlKey: true });
  }

  function selectAllVisible(): void {
    selectedImagePaths.value = new Set(filteredImages.value.map((img) => img.path));
    lastClickedImagePath.value = filteredImages.value[0]?.path ?? null;
  }

  function clearSelection(): void {
    selectedImagePaths.value = new Set();
    lastClickedImagePath.value = null;
  }

  // 10. Lightbox 動作
  function openLightbox(path: string): void {
    lightboxImagePath.value = path;
  }

  function closeLightbox(): void {
    lightboxImagePath.value = null;
  }

  function stepLightbox(delta: number): void {
    const list = filteredImages.value;
    if (list.length === 0 || lightboxIndex.value < 0) {
      return;
    }
    const nextIdx = (lightboxIndex.value + delta + list.length) % list.length;
    const nextImg = list[nextIdx];
    if (nextImg) {
      lightboxImagePath.value = nextImg.path;
    }
  }

  // 11. 檔案管理核心動作（複製、搬移、刪除、重命名、新增子資料夾）
  function reportBatchOutcome(actionLabel: string, report: BatchOperationReport): void {
    if (report.failed === 0 && report.skipped === 0) {
      pushToast('success', `${actionLabel}完成`, `已成功處理 ${report.succeeded} 張圖片`);
    } else if (report.failed === 0) {
      pushToast(
        'info',
        `${actionLabel}完成（含略過）`,
        `成功 ${report.succeeded} 張、略過 ${report.skipped} 張`,
      );
    } else {
      const firstError = report.items.find((i) => i.error)?.error;
      pushToast(
        'warning',
        `${actionLabel}部分完成`,
        `成功 ${report.succeeded}、略過 ${report.skipped}、失敗 ${report.failed}${firstError ? `：${firstError}` : ''}`,
      );
    }
  }

  async function executeTransfer(
    action: TransferAction,
    sourcePaths: string[],
    targetDir: string,
    conflictStrategy: ConflictStrategy,
  ): Promise<BatchOperationReport | null> {
    if (sourcePaths.length === 0) {
      return null;
    }
    isOperating.value = true;
    const label = action === 'copy' ? '複製圖片' : '搬移圖片';

    try {
      const report =
        action === 'copy'
          ? await tauriBridge.copyImages(sourcePaths, targetDir, conflictStrategy)
          : await tauriBridge.moveImages(sourcePaths, targetDir, conflictStrategy);

      reportBatchOutcome(label, report);

      if (action === 'move' && lightboxImagePath.value && report.succeeded > 0) {
        const movedItem = report.items.find(
          (item) => item.sourcePath === lightboxImagePath.value && item.status === 'succeeded',
        );
        if (movedItem?.targetPath) {
          lightboxImagePath.value = movedItem.targetPath;
        }
      }

      await refreshCurrentDirectory();
      if (action === 'move') {
        clearSelection();
      }
      return report;
    } catch (error) {
      const msg = tauriBridge.formatBridgeError(error);
      pushToast('error', `${label}失敗`, msg);
      return null;
    } finally {
      isOperating.value = false;
    }
  }

  async function executeDelete(
    paths: string[],
    mode: DeleteMode,
  ): Promise<BatchOperationReport | null> {
    if (paths.length === 0) {
      return null;
    }
    isOperating.value = true;
    const label = mode === 'trash' ? '移至垃圾桶' : '永久刪除';

    // 預先計算刪除後 Lightbox 若開啟時的接續圖片
    const deleteSet = new Set(paths);
    let nextLightboxCandidate: string | null = null;
    if (lightboxImagePath.value && deleteSet.has(lightboxImagePath.value)) {
      const visible = filteredImages.value;
      const curIdx = visible.findIndex((img) => img.path === lightboxImagePath.value);
      if (curIdx >= 0) {
        const remaining = visible.filter((img) => !deleteSet.has(img.path));
        if (remaining.length > 0) {
          const fallbackIdx = Math.min(curIdx, remaining.length - 1);
          nextLightboxCandidate = remaining[fallbackIdx]?.path ?? null;
        }
      }
    }

    try {
      const report = await tauriBridge.deleteImages(paths, mode);
      reportBatchOutcome(label, report);

      if (lightboxImagePath.value && deleteSet.has(lightboxImagePath.value)) {
        lightboxImagePath.value = nextLightboxCandidate;
      }

      await refreshCurrentDirectory();
      return report;
    } catch (error) {
      const msg = tauriBridge.formatBridgeError(error);
      pushToast('error', `${label}失敗`, msg);
      return null;
    } finally {
      isOperating.value = false;
    }
  }

  async function executeRename(sourcePath: string, newName: string): Promise<string | null> {
    isOperating.value = true;
    try {
      const newPath = await tauriBridge.renameImage(sourcePath, newName);
      if (lightboxImagePath.value === sourcePath) {
        lightboxImagePath.value = newPath;
      }
      if (selectedImagePaths.value.has(sourcePath)) {
        const next = new Set(selectedImagePaths.value);
        next.delete(sourcePath);
        next.add(newPath);
        selectedImagePaths.value = next;
      }
      await refreshCurrentDirectory();
      pushToast('success', '重新命名完成', newName);
      return newPath;
    } catch (error) {
      const msg = tauriBridge.formatBridgeError(error);
      pushToast('error', '重新命名失敗', msg);
      return null;
    } finally {
      isOperating.value = false;
    }
  }

  async function executeCreateSubfolder(
    parentDir: string,
    folderName: string,
  ): Promise<FolderNode | null> {
    isOperating.value = true;
    try {
      const created = await tauriBridge.createSubfolder(parentDir, folderName);
      await refreshCurrentDirectory();
      expandFolderAncestors(created.path);
      selectedFolderPath.value = created.path;
      pushToast('success', '已建立資料夾', created.name);
      return created;
    } catch (error) {
      const msg = tauriBridge.formatBridgeError(error);
      pushToast('error', '建立資料夾失敗', msg);
      return null;
    } finally {
      isOperating.value = false;
    }
  }

  async function revealPath(path: string): Promise<void> {
    try {
      await tauriBridge.revealInFileManager(path);
    } catch (error) {
      const msg = tauriBridge.formatBridgeError(error);
      pushToast('error', '無法在檔案總管中顯示', msg);
    }
  }

  return {
    rootPath,
    rootName,
    folderTree,
    images,
    selectedFolderPath,
    expandedFolderPaths,
    includeSubfolders,
    hideEmptyFolders,
    searchQuery,
    sortField,
    sortDirection,
    thumbnailSize,
    selectedImagePaths,
    lastClickedImagePath,
    lightboxImagePath,
    recentFolders,
    isScanning,
    isOperating,
    errorMessage,
    toasts,
    filteredImages,
    selectedImages,
    selectedCount,
    selectedFolderNode,
    breadcrumbNodes,
    allFoldersFlat,
    lightboxIndex,
    lightboxImage,
    pushToast,
    dismissToast,
    openDirectoryDialog,
    loadDirectory,
    refreshCurrentDirectory,
    selectFolder,
    toggleFolderExpand,
    expandAllFolders,
    collapseAllFolders,
    handleImageClick,
    toggleSingleSelection,
    selectAllVisible,
    clearSelection,
    openLightbox,
    closeLightbox,
    stepLightbox,
    executeTransfer,
    executeDelete,
    executeRename,
    executeCreateSubfolder,
    revealPath,
  };
});
