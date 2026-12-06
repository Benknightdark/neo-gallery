<template>
  <header class="toolbar">
    <div class="toolbar-group">
      <button
        type="button"
        class="btn-primary"
        data-testid="open-folder-btn"
        :disabled="isScanning || isOperating"
        @click="store.openDirectoryDialog()"
      >
        <FolderOpen class="h-4 w-4" />
        <span>開啟目錄</span>
      </button>

      <button
        type="button"
        class="btn-secondary"
        data-testid="refresh-btn"
        title="重新掃描目前目錄"
        :disabled="!rootPath || isScanning || isOperating"
        @click="store.refreshCurrentDirectory()"
      >
        <RefreshCw class="h-4 w-4" :class="{ 'animate-spin': isScanning }" />
        <span class="hidden sm:inline">重新整理</span>
      </button>
    </div>

    <div class="toolbar-search">
      <Search class="pointer-events-none h-4 w-4 text-slate-400" />
      <input
        v-model="searchQuery"
        type="text"
        class="search-input"
        data-testid="search-input"
        placeholder="搜尋檔名、子資料夾或副檔名..."
        :disabled="!rootPath"
      />
      <button
        v-if="searchQuery.length > 0"
        type="button"
        class="clear-search-btn"
        aria-label="清除搜尋"
        @click="searchQuery = ''"
      >
        <X class="h-3.5 w-3.5" />
      </button>
    </div>

    <div class="toolbar-group">
      <button
        type="button"
        class="toggle-pill"
        :class="{ 'toggle-pill-active': includeSubfolders }"
        data-testid="recursive-toggle"
        :aria-pressed="includeSubfolders"
        :disabled="!rootPath"
        title="切換是否遞迴顯示所有子資料夾內的圖片"
        @click="includeSubfolders = !includeSubfolders"
      >
        <FolderTree class="h-4 w-4" />
        <span>包含子資料夾</span>
      </button>

      <div class="sort-controls">
        <select
          v-model="sortField"
          class="sort-select"
          data-testid="sort-select"
          aria-label="排序方式"
          :disabled="!rootPath"
        >
          <option value="name">依名稱</option>
          <option value="modifiedMs">依修改時間</option>
          <option value="sizeBytes">依檔案大小</option>
          <option value="extension">依格式</option>
        </select>

        <button
          type="button"
          class="btn-icon"
          data-testid="sort-direction-btn"
          :title="sortDirection === 'asc' ? '目前：升冪（點擊切換降冪）' : '目前：降冪（點擊切換升冪）'"
          :disabled="!rootPath"
          @click="toggleSortDirection"
        >
          <ArrowUpDown class="h-4 w-4" />
          <span class="text-xs font-medium">{{ sortDirection === 'asc' ? '升' : '降' }}</span>
        </button>
      </div>

      <label class="size-slider-wrap" title="調整縮圖顯示大小">
        <SlidersHorizontal class="h-3.5 w-3.5 text-slate-400" />
        <input
          v-model.number="thumbnailSize"
          type="range"
          min="128"
          max="320"
          step="16"
          class="size-slider"
          aria-label="縮圖大小"
        />
      </label>
    </div>
  </header>
</template>

<script setup lang="ts">
import {
  ArrowUpDown,
  FolderOpen,
  FolderTree,
  RefreshCw,
  Search,
  SlidersHorizontal,
  X,
} from 'lucide-vue-next';
import { storeToRefs } from 'pinia';
import { useGalleryStore } from '@/stores/galleryStore';

const store = useGalleryStore();
const {
  rootPath,
  searchQuery,
  sortField,
  sortDirection,
  includeSubfolders,
  thumbnailSize,
  isScanning,
  isOperating,
} = storeToRefs(store);

function toggleSortDirection(): void {
  sortDirection.value = sortDirection.value === 'asc' ? 'desc' : 'asc';
}
</script>

<style scoped>
.toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
  height: 3.5rem;
  padding: 0 1rem;
  background-color: #0f172a;
  border-bottom: 1px solid rgba(148, 163, 184, 0.16);
  flex-shrink: 0;
}

.toolbar-group {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

.btn-primary {
  display: inline-flex;
  align-items: center;
  gap: 0.45rem;
  padding: 0.45rem 0.85rem;
  border-radius: 0.5rem;
  font-size: 0.875rem;
  font-weight: 600;
  color: #f8fafc;
  background-color: #0284c7;
  transition: background-color 0.15s ease;
  cursor: pointer;
}

.btn-primary:hover:not(:disabled) {
  background-color: #0ea5e9;
}

.btn-primary:disabled,
.btn-secondary:disabled,
.btn-icon:disabled,
.toggle-pill:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.btn-secondary {
  display: inline-flex;
  align-items: center;
  gap: 0.4rem;
  padding: 0.45rem 0.7rem;
  border-radius: 0.5rem;
  font-size: 0.8125rem;
  font-weight: 500;
  color: #cbd5e1;
  background-color: #1e293b;
  border: 1px solid rgba(148, 163, 184, 0.2);
  cursor: pointer;
}

.btn-secondary:hover:not(:disabled) {
  background-color: #334155;
  color: #f8fafc;
}

.toolbar-search {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  flex: 1;
  max-width: 26rem;
  padding: 0.35rem 0.7rem;
  border-radius: 0.5rem;
  background-color: #1e293b;
  border: 1px solid rgba(148, 163, 184, 0.2);
}

.toolbar-search:focus-within {
  border-color: #38bdf8;
}

.search-input {
  width: 100%;
  background: transparent;
  border: none;
  outline: none;
  color: #f1f5f9;
  font-size: 0.8125rem;
}

.search-input::placeholder {
  color: #64748b;
}

.clear-search-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  color: #94a3b8;
  cursor: pointer;
}

.clear-search-btn:hover {
  color: #f8fafc;
}

.toggle-pill {
  display: inline-flex;
  align-items: center;
  gap: 0.4rem;
  padding: 0.4rem 0.75rem;
  border-radius: 9999px;
  font-size: 0.8125rem;
  font-weight: 500;
  color: #94a3b8;
  background-color: #1e293b;
  border: 1px solid rgba(148, 163, 184, 0.2);
  cursor: pointer;
  transition: all 0.15s ease;
}

.toggle-pill-active {
  color: #e0f2fe;
  background-color: rgba(14, 165, 233, 0.22);
  border-color: rgba(56, 189, 248, 0.6);
}

.sort-controls {
  display: flex;
  align-items: center;
  gap: 0.25rem;
}

.sort-select {
  padding: 0.38rem 0.55rem;
  border-radius: 0.5rem;
  background-color: #1e293b;
  border: 1px solid rgba(148, 163, 184, 0.2);
  color: #e2e8f0;
  font-size: 0.8125rem;
  outline: none;
}

.btn-icon {
  display: inline-flex;
  align-items: center;
  gap: 0.25rem;
  padding: 0.38rem 0.55rem;
  border-radius: 0.5rem;
  background-color: #1e293b;
  border: 1px solid rgba(148, 163, 184, 0.2);
  color: #cbd5e1;
  cursor: pointer;
}

.btn-icon:hover:not(:disabled) {
  background-color: #334155;
}

.size-slider-wrap {
  display: none;
  align-items: center;
  gap: 0.4rem;
  padding-left: 0.25rem;
}

@media (min-width: 1024px) {
  .size-slider-wrap {
    display: flex;
  }
}

.size-slider {
  width: 5.5rem;
  accent-color: #38bdf8;
  cursor: pointer;
}
</style>
