<template>
  <article
    class="image-card"
    :class="{ 'image-card-selected': selected }"
    draggable="true"
    data-testid="image-card"
    :data-image-path="image.path"
    @click="emit('cardClick', $event)"
    @dblclick="emit('openLightbox')"
    @dragstart="emit('cardDragStart', $event)"
  >
    <!-- 縮圖預覽區 -->
    <div class="thumb-frame">
      <img
        v-if="!hasError"
        :src="thumbUrl"
        :alt="image.name"
        class="thumb-img"
        loading="lazy"
        decoding="async"
        @error="hasError = true"
      />
      <div v-else class="thumb-fallback">
        <ImageOff class="h-7 w-7 text-slate-500" />
        <span class="text-[11px] text-slate-400">無法預覽</span>
      </div>

      <!-- 選取核取方塊 -->
      <button
        type="button"
        class="select-checkbox"
        :class="{ 'select-checkbox-checked': selected }"
        :aria-label="selected ? '取消選取此圖片' : '選取此圖片'"
        @click.stop="emit('toggleSelect')"
      >
        <Check v-if="selected" class="h-3.5 w-3.5 text-white" />
      </button>

      <!-- 格式標籤 -->
      <span class="ext-badge">{{ image.extension.toUpperCase() }}</span>

      <!-- Hover 快捷操作鈕 -->
      <div class="hover-actions">
        <button
          type="button"
          class="hover-btn"
          title="全圖預覽"
          aria-label="全圖預覽"
          @click.stop="emit('openLightbox')"
        >
          <Maximize2 class="h-3.5 w-3.5" />
        </button>
        <button
          type="button"
          class="hover-btn"
          title="複製到..."
          aria-label="複製"
          @click.stop="emit('copy')"
        >
          <Copy class="h-3.5 w-3.5" />
        </button>
        <button
          type="button"
          class="hover-btn"
          title="搬移到..."
          aria-label="搬移"
          @click.stop="emit('move')"
        >
          <FolderInput class="h-3.5 w-3.5" />
        </button>
        <button
          type="button"
          class="hover-btn"
          title="重新命名"
          aria-label="重新命名"
          @click.stop="emit('rename')"
        >
          <Pencil class="h-3.5 w-3.5" />
        </button>
        <button
          type="button"
          class="hover-btn hover-btn-danger"
          title="刪除"
          aria-label="刪除"
          @click.stop="emit('deleteItem')"
        >
          <Trash2 class="h-3.5 w-3.5" />
        </button>
      </div>
    </div>

    <!-- 卡片資訊區 -->
    <div class="card-meta">
      <div class="card-filename" :title="image.name">{{ image.name }}</div>
      <div
        v-if="showSubfolderBadge && image.relativeDir"
        class="subfolder-pill"
        :title="`所屬子資料夾：${image.relativeDir}`"
      >
        {{ image.relativeDir }}
      </div>
      <div class="card-submeta">
        <span>{{ formattedSize }}</span>
        <span v-if="dimensionLabel">{{ dimensionLabel }}</span>
      </div>
    </div>
  </article>
</template>

<script setup lang="ts">
import { Check, Copy, FolderInput, ImageOff, Maximize2, Pencil, Trash2 } from 'lucide-vue-next';
import { computed, ref, watch } from 'vue';
import { buildImageUrl } from '@/services/tauriBridge';
import type { ImageEntry } from '@/types/gallery';
import { formatFileSize } from '@/utils/treeUtils';

const props = defineProps<{
  image: ImageEntry;
  selected: boolean;
  showSubfolderBadge: boolean;
}>();

const emit = defineEmits<{
  (e: 'cardClick', event: MouseEvent): void;
  (e: 'toggleSelect'): void;
  (e: 'openLightbox'): void;
  (e: 'copy'): void;
  (e: 'move'): void;
  (e: 'rename'): void;
  (e: 'deleteItem'): void;
  (e: 'cardDragStart', event: DragEvent): void;
}>();

const hasError = ref(false);

const thumbUrl = computed(() =>
  buildImageUrl(props.image.path, 'thumb', props.image.modifiedMs, 400),
);

watch(thumbUrl, () => {
  hasError.value = false;
});

const formattedSize = computed(() => formatFileSize(props.image.sizeBytes));

const dimensionLabel = computed(() => {
  if (props.image.width && props.image.height) {
    return `${props.image.width}×${props.image.height}`;
  }
  return '';
});
</script>

<style scoped>
.image-card {
  display: flex;
  flex-direction: column;
  border-radius: 0.65rem;
  overflow: hidden;
  background-color: #111c33;
  border: 2px solid rgba(148, 163, 184, 0.14);
  transition: transform 0.12s ease, border-color 0.12s ease, box-shadow 0.12s ease;
  cursor: pointer;
  user-select: none;
}

.image-card:hover {
  border-color: rgba(148, 163, 184, 0.4);
}

.image-card-selected {
  border-color: #38bdf8;
  box-shadow: 0 0 0 2px rgba(56, 189, 248, 0.25);
}

.thumb-frame {
  position: relative;
  aspect-ratio: 4 / 3;
  background-color: #090e1a;
  overflow: hidden;
}

.thumb-img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}

.thumb-fallback {
  width: 100%;
  height: 100%;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 0.35rem;
}

.select-checkbox {
  position: absolute;
  top: 0.45rem;
  left: 0.45rem;
  width: 1.35rem;
  height: 1.35rem;
  border-radius: 0.35rem;
  border: 1.5px solid rgba(248, 250, 252, 0.7);
  background-color: rgba(15, 23, 42, 0.7);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  opacity: 0;
  transition: opacity 0.12s ease;
  cursor: pointer;
}

.image-card:hover .select-checkbox,
.select-checkbox-checked {
  opacity: 1;
}

.select-checkbox-checked {
  background-color: #0284c7;
  border-color: #38bdf8;
}

.ext-badge {
  position: absolute;
  top: 0.45rem;
  right: 0.45rem;
  font-size: 0.65rem;
  font-weight: 700;
  letter-spacing: 0.04em;
  padding: 0.1rem 0.38rem;
  border-radius: 0.25rem;
  background-color: rgba(15, 23, 42, 0.78);
  color: #cbd5e1;
}

.hover-actions {
  position: absolute;
  bottom: 0.4rem;
  right: 0.4rem;
  display: flex;
  align-items: center;
  gap: 0.25rem;
  opacity: 0;
  transition: opacity 0.12s ease;
}

.image-card:hover .hover-actions {
  opacity: 1;
}

.hover-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  padding: 0.32rem;
  border-radius: 0.35rem;
  background-color: rgba(15, 23, 42, 0.85);
  color: #e2e8f0;
  border: 1px solid rgba(148, 163, 184, 0.25);
  cursor: pointer;
}

.hover-btn:hover {
  background-color: #0284c7;
  color: #ffffff;
}

.hover-btn-danger:hover {
  background-color: #dc2626;
  border-color: #f87171;
}

.card-meta {
  display: flex;
  flex-direction: column;
  gap: 0.25rem;
  padding: 0.5rem 0.6rem;
}

.card-filename {
  font-size: 0.8rem;
  font-weight: 600;
  color: #f1f5f9;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.subfolder-pill {
  align-self: flex-start;
  max-width: 100%;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 0.68rem;
  padding: 0.06rem 0.4rem;
  border-radius: 0.25rem;
  background-color: rgba(14, 165, 233, 0.14);
  color: #7dd3fc;
}

.card-submeta {
  display: flex;
  align-items: center;
  justify-content: space-between;
  font-size: 0.7rem;
  color: #94a3b8;
}
</style>
