<template>
  <div
    v-if="lightboxImage"
    class="lightbox-backdrop"
    data-testid="lightbox"
    role="dialog"
    aria-modal="true"
    :aria-label="lightboxImage.name"
    @click.self="store.closeLightbox()"
  >
    <!-- 頂部工具列 -->
    <div class="lightbox-topbar">
      <div class="lightbox-title-group">
        <span class="lightbox-filename" data-testid="lightbox-filename">
          {{ lightboxImage.name }}
        </span>
        <span class="lightbox-counter">
          {{ lightboxIndex + 1 }} / {{ filteredImages.length }}
        </span>
      </div>

      <div class="lightbox-actions">
        <button
          type="button"
          class="lb-btn"
          title="縮小 (-)"
          aria-label="縮小"
          @click="adjustZoom(-0.25)"
        >
          <ZoomOut class="h-4 w-4" />
        </button>
        <button
          type="button"
          class="lb-btn"
          title="符合螢幕 / 100% (0)"
          @click="resetZoom"
        >
          <span class="text-xs font-medium">{{ zoomLabel }}</span>
        </button>
        <button
          type="button"
          class="lb-btn"
          title="放大 (+)"
          aria-label="放大"
          @click="adjustZoom(0.25)"
        >
          <ZoomIn class="h-4 w-4" />
        </button>

        <div class="lb-divider" />

        <button
          type="button"
          class="lb-btn"
          title="複製到..."
          @click="emit('requestTransfer', 'copy', [lightboxImage.path])"
        >
          <Copy class="h-4 w-4" />
          <span class="hidden md:inline">複製</span>
        </button>
        <button
          type="button"
          class="lb-btn"
          title="搬移到..."
          @click="emit('requestTransfer', 'move', [lightboxImage.path])"
        >
          <FolderInput class="h-4 w-4" />
          <span class="hidden md:inline">搬移</span>
        </button>
        <button
          type="button"
          class="lb-btn"
          title="重新命名"
          @click="emit('requestRename', lightboxImage)"
        >
          <Pencil class="h-4 w-4" />
          <span class="hidden md:inline">改名</span>
        </button>
        <button
          type="button"
          class="lb-btn lb-btn-danger"
          title="刪除"
          @click="emit('requestDelete', [lightboxImage.path])"
        >
          <Trash2 class="h-4 w-4" />
          <span class="hidden md:inline">刪除</span>
        </button>
        <button
          type="button"
          class="lb-btn"
          title="在檔案總管顯示"
          @click="store.revealPath(lightboxImage.path)"
        >
          <ExternalLink class="h-4 w-4" />
        </button>

        <button
          type="button"
          class="lb-btn"
          data-testid="lightbox-close-btn"
          title="關閉 (Esc)"
          aria-label="關閉預覽"
          @click="store.closeLightbox()"
        >
          <X class="h-4 w-4" />
        </button>
      </div>
    </div>

    <!-- 中央大圖檢視區 -->
    <div class="lightbox-stage" @click.self="store.closeLightbox()">
      <button
        v-if="filteredImages.length > 1"
        type="button"
        class="nav-arrow nav-arrow-left"
        data-testid="lightbox-prev-btn"
        aria-label="上一張"
        @click.stop="store.stepLightbox(-1)"
      >
        <ChevronLeft class="h-6 w-6" />
      </button>

      <div class="lightbox-image-wrap" @click.self="store.closeLightbox()">
        <img
          :src="fullUrl"
          :alt="lightboxImage.name"
          class="lightbox-img"
          :class="{ 'lightbox-img-zoomed': zoomScale !== null }"
          :style="zoomScale !== null ? { transform: `scale(${zoomScale})` } : undefined"
          data-testid="lightbox-image"
        />
      </div>

      <button
        v-if="filteredImages.length > 1"
        type="button"
        class="nav-arrow nav-arrow-right"
        data-testid="lightbox-next-btn"
        aria-label="下一張"
        @click.stop="store.stepLightbox(1)"
      >
        <ChevronRight class="h-6 w-6" />
      </button>
    </div>

    <!-- 底部詳細資訊列 -->
    <div class="lightbox-footer">
      <div class="meta-chip">
        <span class="meta-label">資料夾</span>
        <span class="meta-value">{{ lightboxImage.relativeDir || '根目錄' }}</span>
      </div>
      <div v-if="lightboxImage.width && lightboxImage.height" class="meta-chip">
        <span class="meta-label">解析度</span>
        <span class="meta-value">{{ lightboxImage.width }} × {{ lightboxImage.height }}</span>
      </div>
      <div class="meta-chip">
        <span class="meta-label">大小</span>
        <span class="meta-value">{{ formatFileSize(lightboxImage.sizeBytes) }}</span>
      </div>
      <div class="meta-chip">
        <span class="meta-label">修改時間</span>
        <span class="meta-value">{{ formatDateTime(lightboxImage.modifiedMs) }}</span>
      </div>
      <div class="meta-chip meta-chip-path" :title="lightboxImage.path">
        <span class="meta-label">完整路徑</span>
        <span class="meta-value truncate">{{ lightboxImage.path }}</span>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import {
  ChevronLeft,
  ChevronRight,
  Copy,
  ExternalLink,
  FolderInput,
  Pencil,
  Trash2,
  X,
  ZoomIn,
  ZoomOut,
} from 'lucide-vue-next';
import { storeToRefs } from 'pinia';
import { computed, onMounted, onUnmounted, ref, watch } from 'vue';
import { buildImageUrl } from '@/services/tauriBridge';
import { useGalleryStore } from '@/stores/galleryStore';
import type { ImageEntry, TransferAction } from '@/types/gallery';
import { formatDateTime, formatFileSize } from '@/utils/treeUtils';

const props = defineProps<{
  modalBlocking: boolean;
}>();

const emit = defineEmits<{
  (e: 'requestTransfer', action: TransferAction, paths: string[]): void;
  (e: 'requestDelete', paths: string[]): void;
  (e: 'requestRename', image: ImageEntry): void;
}>();

const store = useGalleryStore();
const { lightboxImage, lightboxIndex, filteredImages } = storeToRefs(store);

const zoomScale = ref<number | null>(null);

const fullUrl = computed(() => {
  if (!lightboxImage.value) {
    return '';
  }
  return buildImageUrl(lightboxImage.value.path, 'full', lightboxImage.value.modifiedMs);
});

const zoomLabel = computed(() => {
  if (zoomScale.value === null) {
    return '符合視窗';
  }
  return `${Math.round(zoomScale.value * 100)}%`;
});

watch(lightboxImage, () => {
  zoomScale.value = null;
});

function adjustZoom(delta: number): void {
  const current = zoomScale.value ?? 1;
  const next = Math.min(4, Math.max(0.25, Number((current + delta).toFixed(2))));
  zoomScale.value = next;
}

function resetZoom(): void {
  zoomScale.value = zoomScale.value === null ? 1 : null;
}

function handleKeyDown(event: KeyboardEvent): void {
  if (!lightboxImage.value || props.modalBlocking) {
    return;
  }

  switch (event.key) {
    case 'Escape':
      event.preventDefault();
      store.closeLightbox();
      break;
    case 'ArrowLeft':
      event.preventDefault();
      store.stepLightbox(-1);
      break;
    case 'ArrowRight':
      event.preventDefault();
      store.stepLightbox(1);
      break;
    case '+':
    case '=':
      event.preventDefault();
      adjustZoom(0.25);
      break;
    case '-':
      event.preventDefault();
      adjustZoom(-0.25);
      break;
    case '0':
      event.preventDefault();
      zoomScale.value = null;
      break;
  }
}

onMounted(() => {
  window.addEventListener('keydown', handleKeyDown);
});

onUnmounted(() => {
  window.removeEventListener('keydown', handleKeyDown);
});
</script>

<style scoped>
.lightbox-backdrop {
  position: fixed;
  inset: 0;
  z-index: 50;
  display: flex;
  flex-direction: column;
  background-color: rgba(2, 6, 23, 0.94);
  backdrop-filter: blur(8px);
}

.lightbox-topbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.7rem 1.25rem;
  border-bottom: 1px solid rgba(148, 163, 184, 0.16);
  background-color: rgba(15, 23, 42, 0.85);
}

.lightbox-title-group {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  min-width: 0;
}

.lightbox-filename {
  font-size: 0.95rem;
  font-weight: 600;
  color: #f8fafc;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.lightbox-counter {
  font-size: 0.78rem;
  color: #94a3b8;
  flex-shrink: 0;
}

.lightbox-actions {
  display: flex;
  align-items: center;
  gap: 0.35rem;
}

.lb-divider {
  width: 1px;
  height: 1.25rem;
  background-color: rgba(148, 163, 184, 0.25);
  margin: 0 0.25rem;
}

.lb-btn {
  display: inline-flex;
  align-items: center;
  gap: 0.3rem;
  padding: 0.38rem 0.6rem;
  border-radius: 0.4rem;
  font-size: 0.78rem;
  color: #e2e8f0;
  background-color: rgba(30, 41, 59, 0.85);
  border: 1px solid rgba(148, 163, 184, 0.2);
  cursor: pointer;
}

.lb-btn:hover {
  background-color: #334155;
}

.lb-btn-danger:hover {
  background-color: #dc2626;
  border-color: #f87171;
}

.lightbox-stage {
  position: relative;
  flex: 1;
  min-height: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  overflow: auto;
  padding: 1.5rem 3.5rem;
}

.lightbox-image-wrap {
  display: flex;
  align-items: center;
  justify-content: center;
  max-width: 100%;
  max-height: 100%;
}

.lightbox-img {
  max-width: 100%;
  max-height: calc(100vh - 9.5rem);
  object-fit: contain;
  border-radius: 0.35rem;
  box-shadow: 0 20px 50px rgba(0, 0, 0, 0.6);
  transition: transform 0.15s ease;
}

.lightbox-img-zoomed {
  max-height: none;
  max-width: none;
}

.nav-arrow {
  position: absolute;
  top: 50%;
  transform: translateY(-50%);
  width: 2.75rem;
  height: 2.75rem;
  border-radius: 9999px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  background-color: rgba(15, 23, 42, 0.8);
  color: #f8fafc;
  border: 1px solid rgba(148, 163, 184, 0.28);
  cursor: pointer;
  z-index: 2;
}

.nav-arrow:hover {
  background-color: #0284c7;
}

.nav-arrow-left {
  left: 1rem;
}

.nav-arrow-right {
  right: 1rem;
}

.lightbox-footer {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 1rem;
  padding: 0.65rem 1.25rem;
  border-top: 1px solid rgba(148, 163, 184, 0.16);
  background-color: rgba(15, 23, 42, 0.9);
}

.meta-chip {
  display: flex;
  align-items: center;
  gap: 0.4rem;
  font-size: 0.78rem;
}

.meta-chip-path {
  flex: 1;
  min-width: 12rem;
}

.meta-label {
  color: #64748b;
}

.meta-value {
  color: #cbd5e1;
}
</style>
