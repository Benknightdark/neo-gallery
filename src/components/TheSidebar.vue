<template>
  <aside class="sidebar" :style="{ width: `${sidebarWidth}px` }">
    <!-- 目前開啟根目錄位置資訊卡 -->
    <div v-if="rootPath" class="root-location-card">
      <div class="root-header-row">
        <span class="root-label">目前開啟目錄</span>
        <div class="root-actions">
          <button
            type="button"
            class="mini-icon-btn"
            title="複製完整路徑"
            aria-label="複製完整路徑"
            @click="copyRootPath"
          >
            <Check v-if="copiedPath" class="h-3.5 w-3.5 text-emerald-400" />
            <Copy v-else class="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            class="mini-icon-btn"
            title="在檔案總管中顯示"
            aria-label="在檔案總管中顯示"
            @click="store.revealPath(rootPath)"
          >
            <ExternalLink class="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            class="mini-icon-btn"
            title="更換開啟的目錄"
            aria-label="更換開啟的目錄"
            @click="store.openDirectoryDialog()"
          >
            <FolderOpen class="h-3.5 w-3.5" />
          </button>
        </div>
      </div>

      <div class="root-name" :title="rootName">{{ rootName }}</div>
      <div class="root-full-path" data-testid="sidebar-root-path" :title="rootPath">
        {{ rootPath }}
      </div>
    </div>

    <div v-else class="root-empty-card">
      <div class="text-xs font-semibold uppercase tracking-wider text-slate-400">
        尚未開啟目錄
      </div>
      <p class="mt-1 text-xs leading-relaxed text-slate-400">
        請點選上方「開啟目錄」選擇資料夾，系統將遞迴載入圖片並建立子樹導覽。
      </p>
    </div>

    <!-- 目錄子樹工具列 -->
    <div v-if="folderTree" class="tree-toolbar">
      <span class="tree-toolbar-title">目錄子樹</span>
      <div class="tree-toolbar-actions">
        <button
          type="button"
          class="mini-icon-btn"
          title="全部展開"
          aria-label="全部展開"
          @click="store.expandAllFolders()"
        >
          <ChevronsUpDown class="h-3.5 w-3.5" />
        </button>
        <button
          type="button"
          class="mini-icon-btn"
          title="全部收合"
          aria-label="全部收合"
          @click="store.collapseAllFolders()"
        >
          <ChevronsDownUp class="h-3.5 w-3.5" />
        </button>
        <button
          type="button"
          class="mini-icon-btn"
          :class="{ 'mini-icon-btn-active': hideEmptyFolders }"
          data-testid="hide-empty-toggle"
          :title="hideEmptyFolders ? '目前隱藏空資料夾（點擊顯示全部）' : '隱藏沒有圖片的空資料夾'"
          aria-label="切換隱藏空資料夾"
          @click="hideEmptyFolders = !hideEmptyFolders"
        >
          <EyeOff class="h-3.5 w-3.5" />
        </button>
        <button
          type="button"
          class="mini-icon-btn"
          data-testid="new-folder-btn"
          title="在目前選取資料夾底下新增子資料夾"
          aria-label="新增子資料夾"
          @click="emit('requestCreateFolder', selectedFolderPath || rootPath || '')"
        >
          <FolderPlus class="h-3.5 w-3.5" />
        </button>
      </div>
    </div>

    <!-- 遞迴子樹清單 -->
    <nav v-if="folderTree" class="tree-scroll-area" aria-label="目錄子樹導覽">
      <FolderTreeNode
        :node="folderTree"
        :depth="0"
        :selected-path="selectedFolderPath"
        :expanded-paths="expandedFolderPaths"
        :include-subfolders="includeSubfolders"
        :hide-empty-folders="hideEmptyFolders"
        @select="store.selectFolder($event)"
        @toggle-expand="store.toggleFolderExpand($event)"
        @create-subfolder="emit('requestCreateFolder', $event)"
        @drop-images="handleTreeDrop"
      />
    </nav>

    <!-- 最近開啟目錄（尚未開啟目錄時呈現，或可快速切換） -->
    <div v-if="recentFolders.length > 0" class="recent-section">
      <div class="recent-title">最近開啟</div>
      <div class="recent-list">
        <template v-for="recent in recentFolders" :key="recent">
          <button
            type="button"
            class="recent-item"
            :class="{ 'recent-item-current': recent === rootPath }"
            :title="recent"
            @click="store.loadDirectory(recent)"
          >
            <History class="h-3.5 w-3.5 shrink-0 text-slate-400" />
            <span class="recent-item-path">{{ recent }}</span>
          </button>
        </template>
      </div>
    </div>

    <!-- 可拖曳調整寬度邊界 -->
    <div
      class="resize-handle"
      title="拖曳調整側邊欄寬度"
      @pointerdown="startResize"
    />
  </aside>
</template>

<script setup lang="ts">
import {
  Check,
  ChevronsDownUp,
  ChevronsUpDown,
  Copy,
  ExternalLink,
  EyeOff,
  FolderOpen,
  FolderPlus,
  History,
} from 'lucide-vue-next';
import { storeToRefs } from 'pinia';
import { onUnmounted, ref } from 'vue';
import FolderTreeNode from '@/components/FolderTreeNode.vue';
import { useGalleryStore } from '@/stores/galleryStore';
import type { TransferAction } from '@/types/gallery';

const emit = defineEmits<{
  (e: 'requestCreateFolder', parentDir: string): void;
}>();

const store = useGalleryStore();
const {
  rootPath,
  rootName,
  folderTree,
  selectedFolderPath,
  expandedFolderPaths,
  includeSubfolders,
  hideEmptyFolders,
  recentFolders,
} = storeToRefs(store);

const sidebarWidth = ref(288);
const copiedPath = ref(false);
let isResizing = false;

async function copyRootPath(): Promise<void> {
  if (!rootPath.value) {
    return;
  }
  try {
    await navigator.clipboard.writeText(rootPath.value);
    copiedPath.value = true;
    window.setTimeout(() => {
      copiedPath.value = false;
    }, 1800);
  } catch {
    store.pushToast('warning', '無法存取剪貼簿', rootPath.value);
  }
}

async function handleTreeDrop(payload: {
  action: TransferAction;
  paths: string[];
  targetDir: string;
}): Promise<void> {
  await store.executeTransfer(payload.action, payload.paths, payload.targetDir, 'autoRename');
}

function handlePointerMove(event: PointerEvent): void {
  if (!isResizing) {
    return;
  }
  const clamped = Math.min(480, Math.max(220, event.clientX));
  sidebarWidth.value = clamped;
}

function stopResize(): void {
  if (!isResizing) {
    return;
  }
  isResizing = false;
  window.removeEventListener('pointermove', handlePointerMove);
  window.removeEventListener('pointerup', stopResize);
}

function startResize(): void {
  isResizing = true;
  window.addEventListener('pointermove', handlePointerMove);
  window.addEventListener('pointerup', stopResize);
}

onUnmounted(() => {
  stopResize();
});
</script>

<style scoped>
.sidebar {
  position: relative;
  display: flex;
  flex-direction: column;
  height: 100%;
  flex-shrink: 0;
  background-color: #0f172a;
  border-right: 1px solid rgba(148, 163, 184, 0.16);
}

.root-location-card,
.root-empty-card {
  padding: 0.75rem 0.85rem;
  border-bottom: 1px solid rgba(148, 163, 184, 0.14);
  background-color: rgba(30, 41, 59, 0.45);
}

.root-header-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 0.25rem;
}

.root-label {
  font-size: 0.7rem;
  font-weight: 700;
  letter-spacing: 0.05em;
  text-transform: uppercase;
  color: #38bdf8;
}

.root-actions {
  display: flex;
  align-items: center;
  gap: 0.15rem;
}

.root-name {
  font-size: 0.9rem;
  font-weight: 600;
  color: #f1f5f9;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.root-full-path {
  margin-top: 0.2rem;
  font-size: 0.72rem;
  line-height: 1.35;
  color: #94a3b8;
  word-break: break-all;
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
}

.tree-toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0.5rem 0.75rem;
  border-bottom: 1px solid rgba(148, 163, 184, 0.12);
}

.tree-toolbar-title {
  font-size: 0.72rem;
  font-weight: 700;
  letter-spacing: 0.04em;
  color: #94a3b8;
}

.tree-toolbar-actions {
  display: flex;
  align-items: center;
  gap: 0.2rem;
}

.mini-icon-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  padding: 0.28rem;
  border-radius: 0.35rem;
  color: #94a3b8;
  cursor: pointer;
}

.mini-icon-btn:hover {
  background-color: rgba(148, 163, 184, 0.18);
  color: #f8fafc;
}

.mini-icon-btn-active {
  background-color: rgba(14, 165, 233, 0.25);
  color: #38bdf8;
}

.tree-scroll-area {
  flex: 1;
  overflow-y: auto;
  padding: 0.35rem 0;
}

.recent-section {
  border-top: 1px solid rgba(148, 163, 184, 0.14);
  padding: 0.6rem 0.75rem;
  max-height: 11rem;
  overflow-y: auto;
}

.recent-title {
  font-size: 0.7rem;
  font-weight: 700;
  color: #64748b;
  margin-bottom: 0.35rem;
}

.recent-list {
  display: flex;
  flex-direction: column;
  gap: 0.2rem;
}

.recent-item {
  display: flex;
  align-items: center;
  gap: 0.4rem;
  width: 100%;
  padding: 0.3rem 0.45rem;
  border-radius: 0.35rem;
  text-align: left;
  cursor: pointer;
}

.recent-item:hover {
  background-color: rgba(51, 65, 85, 0.6);
}

.recent-item-current {
  background-color: rgba(14, 165, 233, 0.12);
}

.recent-item-path {
  font-size: 0.72rem;
  color: #cbd5e1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.resize-handle {
  position: absolute;
  top: 0;
  right: -3px;
  width: 6px;
  height: 100%;
  cursor: col-resize;
  z-index: 10;
}

.resize-handle:hover {
  background-color: rgba(56, 189, 248, 0.45);
}
</style>
