<template>
  <main class="grid-workspace">
    <!-- 麵包屑與統計列 -->
    <div v-if="rootPath" class="workspace-header">
      <nav class="breadcrumb" data-testid="breadcrumb" aria-label="資料夾位置">
        <template v-for="(crumb, index) in breadcrumbNodes" :key="crumb.path">
          <ChevronRight v-if="index > 0" class="h-3.5 w-3.5 shrink-0 text-slate-500" />
          <button
            type="button"
            class="crumb-btn"
            :class="{ 'crumb-btn-current': index === breadcrumbNodes.length - 1 }"
            @click="store.selectFolder(crumb.path)"
          >
            {{ crumb.name }}
          </button>
        </template>
      </nav>

      <div class="header-stats">
        <span class="stat-text">顯示 {{ filteredImages.length }} 張</span>
        <button
          v-if="filteredImages.length > 0"
          type="button"
          class="select-all-btn"
          data-testid="select-all-btn"
          @click="store.selectAllVisible()"
        >
          全選
        </button>
      </div>
    </div>

    <!-- 批次管理動作列 -->
    <div v-if="selectedCount > 0" class="batch-bar" data-testid="batch-action-bar">
      <span class="batch-count">已選 {{ selectedCount }} 張</span>
      <div class="batch-actions">
        <button
          type="button"
          class="batch-btn"
          data-testid="batch-copy-btn"
          @click="emit('requestTransfer', 'copy', selectedPathList)"
        >
          <Copy class="h-3.5 w-3.5" />
          <span>複製到…</span>
        </button>
        <button
          type="button"
          class="batch-btn"
          data-testid="batch-move-btn"
          @click="emit('requestTransfer', 'move', selectedPathList)"
        >
          <FolderInput class="h-3.5 w-3.5" />
          <span>搬移到…</span>
        </button>
        <button
          type="button"
          class="batch-btn"
          data-testid="batch-rename-btn"
          :disabled="selectedCount !== 1"
          @click="handleBatchRename"
        >
          <Pencil class="h-3.5 w-3.5" />
          <span>重新命名</span>
        </button>
        <button
          type="button"
          class="batch-btn batch-btn-danger"
          data-testid="batch-delete-btn"
          @click="emit('requestDelete', selectedPathList)"
        >
          <Trash2 class="h-3.5 w-3.5" />
          <span>刪除</span>
        </button>
        <button
          v-if="selectedCount === 1 && firstSelectedPath"
          type="button"
          class="batch-btn"
          @click="store.revealPath(firstSelectedPath)"
        >
          <ExternalLink class="h-3.5 w-3.5" />
          <span>在檔案總管顯示</span>
        </button>
        <button
          type="button"
          class="batch-btn-ghost"
          @click="store.clearSelection()"
        >
          <X class="h-3.5 w-3.5" />
          <span>取消選取</span>
        </button>
      </div>
    </div>

    <!-- 尚未開啟目錄引導畫面 -->
    <div v-if="!rootPath" class="empty-hero">
      <div class="empty-hero-card">
        <Images class="h-12 w-12 text-sky-400" />
        <h1 class="mt-3 text-xl font-semibold text-slate-100">歡迎使用 Neo Gallery</h1>
        <p class="mt-2 text-sm leading-relaxed text-slate-400">
          開啟本機圖片目錄後，系統將自動遞迴掃描所有子資料夾中的圖片，並在左側呈現完整目錄子樹供快速瀏覽、複製、搬移與整理。
        </p>
        <button
          type="button"
          class="cta-open-btn"
          @click="store.openDirectoryDialog()"
        >
          <FolderOpen class="h-4 w-4" />
          <span>開啟圖片目錄</span>
        </button>

        <div v-if="recentFolders.length > 0" class="cta-recent">
          <div class="text-xs font-semibold text-slate-400">或快速重開最近目錄：</div>
          <div class="cta-recent-list">
            <template v-for="folder in recentFolders" :key="folder">
              <button
                type="button"
                class="cta-recent-btn"
                @click="store.loadDirectory(folder)"
              >
                {{ folder }}
              </button>
            </template>
          </div>
        </div>
      </div>
    </div>

    <!-- 目錄已開啟但無符合條件圖片 -->
    <div v-else-if="filteredImages.length === 0" class="empty-hero">
      <div class="empty-hero-card">
        <ImageOff class="h-10 w-10 text-slate-500" />
        <h2 class="mt-3 text-base font-semibold text-slate-200">此範圍內沒有符合的圖片</h2>
        <p class="mt-1 text-xs text-slate-400">
          {{
            searchQuery
              ? '找不到符合搜尋關鍵字的圖片，可清除搜尋或切換「包含子資料夾」。'
              : '目前選取的資料夾內尚無圖片，可嘗試開啟「包含子資料夾」或選擇其他子目錄。'
          }}
        </p>
        <div class="mt-4 flex items-center justify-center gap-2">
          <button
            v-if="searchQuery"
            type="button"
            class="batch-btn"
            @click="searchQuery = ''"
          >
            清除搜尋條件
          </button>
          <button
            v-if="!includeSubfolders"
            type="button"
            class="batch-btn"
            @click="includeSubfolders = true"
          >
            開啟包含子資料夾
          </button>
        </div>
      </div>
    </div>

    <!-- 圖片網格區 -->
    <div v-else class="grid-scroll-area" @click.self="store.clearSelection()">
      <div
        class="image-grid"
        :style="{ '--card-size': `${thumbnailSize}px` }"
        data-testid="image-grid"
      >
        <template v-for="img in filteredImages" :key="img.path">
          <ImageGridCard
            :image="img"
            :selected="selectedImagePaths.has(img.path)"
            :show-subfolder-badge="includeSubfolders"
            @card-click="store.handleImageClick(img.path, $event)"
            @toggle-select="store.toggleSingleSelection(img.path)"
            @open-lightbox="store.openLightbox(img.path)"
            @copy="emit('requestTransfer', 'copy', [img.path])"
            @move="emit('requestTransfer', 'move', [img.path])"
            @rename="emit('requestRename', img)"
            @delete-item="emit('requestDelete', [img.path])"
            @card-drag-start="handleCardDragStart(img.path, $event)"
          />
        </template>
      </div>
    </div>
  </main>
</template>

<script setup lang="ts">
import {
  ChevronRight,
  Copy,
  ExternalLink,
  FolderInput,
  FolderOpen,
  ImageOff,
  Images,
  Pencil,
  Trash2,
  X,
} from 'lucide-vue-next';
import { storeToRefs } from 'pinia';
import { computed, onMounted, onUnmounted } from 'vue';
import ImageGridCard from '@/components/ImageGridCard.vue';
import { useGalleryStore } from '@/stores/galleryStore';
import type { ImageEntry, TransferAction } from '@/types/gallery';

const props = defineProps<{
  shortcutsEnabled: boolean;
}>();

const emit = defineEmits<{
  (e: 'requestTransfer', action: TransferAction, paths: string[]): void;
  (e: 'requestDelete', paths: string[]): void;
  (e: 'requestRename', image: ImageEntry): void;
}>();

const store = useGalleryStore();
const {
  rootPath,
  filteredImages,
  selectedImagePaths,
  selectedImages,
  selectedCount,
  breadcrumbNodes,
  includeSubfolders,
  searchQuery,
  thumbnailSize,
  recentFolders,
} = storeToRefs(store);

const selectedPathList = computed(() => Array.from(selectedImagePaths.value));
const firstSelectedPath = computed(() => selectedPathList.value[0] ?? null);

function handleBatchRename(): void {
  const target = selectedImages.value[0];
  if (selectedCount.value === 1 && target) {
    emit('requestRename', target);
  }
}

function handleCardDragStart(cardPath: string, event: DragEvent): void {
  if (!event.dataTransfer) {
    return;
  }
  const dragPaths = selectedImagePaths.value.has(cardPath)
    ? Array.from(selectedImagePaths.value)
    : [cardPath];

  event.dataTransfer.effectAllowed = 'copyMove';
  event.dataTransfer.setData('application/x-neo-gallery-paths', JSON.stringify(dragPaths));
  event.dataTransfer.setData('text/plain', dragPaths.join('\n'));
}

function isEditableElement(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) {
    return false;
  }
  const tag = target.tagName;
  return tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || target.isContentEditable;
}

function handleWindowKeyDown(event: KeyboardEvent): void {
  if (!props.shortcutsEnabled || !rootPath.value || isEditableElement(event.target)) {
    return;
  }

  if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'a') {
    event.preventDefault();
    store.selectAllVisible();
    return;
  }

  if (event.key === 'Escape' && selectedCount.value > 0) {
    event.preventDefault();
    store.clearSelection();
    return;
  }

  if ((event.key === 'Delete' || event.key === 'Backspace') && selectedCount.value > 0) {
    event.preventDefault();
    emit('requestDelete', selectedPathList.value);
    return;
  }

  if (event.key === 'F2' && selectedCount.value === 1 && selectedImages.value[0]) {
    event.preventDefault();
    emit('requestRename', selectedImages.value[0]);
  }
}

onMounted(() => {
  window.addEventListener('keydown', handleWindowKeyDown);
});

onUnmounted(() => {
  window.removeEventListener('keydown', handleWindowKeyDown);
});
</script>

<style scoped>
.grid-workspace {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  height: 100%;
  background-color: #0b1120;
}

.workspace-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
  padding: 0.55rem 1rem;
  border-bottom: 1px solid rgba(148, 163, 184, 0.14);
  background-color: rgba(15, 23, 42, 0.65);
}

.breadcrumb {
  display: flex;
  align-items: center;
  gap: 0.25rem;
  flex-wrap: wrap;
  min-width: 0;
}

.crumb-btn {
  padding: 0.15rem 0.45rem;
  border-radius: 0.3rem;
  font-size: 0.8rem;
  color: #94a3b8;
  cursor: pointer;
}

.crumb-btn:hover {
  background-color: rgba(51, 65, 85, 0.6);
  color: #f8fafc;
}

.crumb-btn-current {
  font-weight: 600;
  color: #e0f2fe;
}

.header-stats {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  flex-shrink: 0;
}

.stat-text {
  font-size: 0.78rem;
  color: #94a3b8;
}

.select-all-btn {
  padding: 0.2rem 0.55rem;
  border-radius: 0.35rem;
  font-size: 0.75rem;
  color: #cbd5e1;
  background-color: #1e293b;
  border: 1px solid rgba(148, 163, 184, 0.2);
  cursor: pointer;
}

.select-all-btn:hover {
  background-color: #334155;
}

.batch-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 0.5rem;
  padding: 0.5rem 1rem;
  background-color: rgba(14, 165, 233, 0.12);
  border-bottom: 1px solid rgba(56, 189, 248, 0.35);
}

.batch-count {
  font-size: 0.8125rem;
  font-weight: 600;
  color: #7dd3fc;
}

.batch-actions {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 0.4rem;
}

.batch-btn {
  display: inline-flex;
  align-items: center;
  gap: 0.35rem;
  padding: 0.35rem 0.65rem;
  border-radius: 0.4rem;
  font-size: 0.78rem;
  font-weight: 500;
  color: #f1f5f9;
  background-color: #1e293b;
  border: 1px solid rgba(148, 163, 184, 0.25);
  cursor: pointer;
}

.batch-btn:hover:not(:disabled) {
  background-color: #334155;
}

.batch-btn:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.batch-btn-danger {
  color: #fecaca;
  border-color: rgba(248, 113, 113, 0.35);
  background-color: rgba(153, 27, 27, 0.35);
}

.batch-btn-danger:hover:not(:disabled) {
  background-color: #dc2626;
  color: #ffffff;
}

.batch-btn-ghost {
  display: inline-flex;
  align-items: center;
  gap: 0.25rem;
  padding: 0.35rem 0.55rem;
  border-radius: 0.4rem;
  font-size: 0.78rem;
  color: #94a3b8;
  cursor: pointer;
}

.batch-btn-ghost:hover {
  color: #f8fafc;
}

.grid-scroll-area {
  flex: 1;
  overflow-y: auto;
  padding: 1rem;
}

.image-grid {
  display: grid;
  gap: 0.85rem;
  grid-template-columns: repeat(auto-fill, minmax(var(--card-size, 196px), 1fr));
  align-items: start;
}

.empty-hero {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 2rem;
}

.empty-hero-card {
  max-width: 28rem;
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
  padding: 2rem;
  border-radius: 0.9rem;
  background-color: #0f172a;
  border: 1px solid rgba(148, 163, 184, 0.16);
}

.cta-open-btn {
  margin-top: 1.25rem;
  display: inline-flex;
  align-items: center;
  gap: 0.45rem;
  padding: 0.6rem 1.2rem;
  border-radius: 0.55rem;
  font-size: 0.875rem;
  font-weight: 600;
  color: #ffffff;
  background-color: #0284c7;
  cursor: pointer;
}

.cta-open-btn:hover {
  background-color: #0ea5e9;
}

.cta-recent {
  width: 100%;
  margin-top: 1.25rem;
  padding-top: 1rem;
  border-top: 1px solid rgba(148, 163, 184, 0.12);
}

.cta-recent-list {
  margin-top: 0.5rem;
  display: flex;
  flex-direction: column;
  gap: 0.3rem;
}

.cta-recent-btn {
  width: 100%;
  padding: 0.35rem 0.6rem;
  border-radius: 0.4rem;
  background-color: #1e293b;
  color: #cbd5e1;
  font-size: 0.75rem;
  text-align: left;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  cursor: pointer;
}

.cta-recent-btn:hover {
  background-color: #334155;
  color: #38bdf8;
}
</style>
