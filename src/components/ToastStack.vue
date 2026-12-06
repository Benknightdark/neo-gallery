<template>
  <div class="toast-stack" aria-live="polite">
    <template v-for="toast in toasts" :key="toast.id">
      <div
        class="toast-item"
        :class="`toast-${toast.type}`"
        data-testid="toast-item"
      >
        <div class="toast-content">
          <div class="toast-title">{{ toast.title }}</div>
          <div v-if="toast.detail" class="toast-detail">{{ toast.detail }}</div>
        </div>
        <button
          type="button"
          class="toast-close"
          aria-label="關閉通知"
          @click="store.dismissToast(toast.id)"
        >
          <X class="h-3.5 w-3.5" />
        </button>
      </div>
    </template>
  </div>
</template>

<script setup lang="ts">
import { X } from 'lucide-vue-next';
import { storeToRefs } from 'pinia';
import { useGalleryStore } from '@/stores/galleryStore';

const store = useGalleryStore();
const { toasts } = storeToRefs(store);
</script>

<style scoped>
.toast-stack {
  position: fixed;
  right: 1rem;
  bottom: 1rem;
  z-index: 70;
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  max-width: 22rem;
  pointer-events: none;
}

.toast-item {
  pointer-events: auto;
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 0.65rem;
  padding: 0.7rem 0.85rem;
  border-radius: 0.55rem;
  background-color: #1e293b;
  border: 1px solid rgba(148, 163, 184, 0.25);
  box-shadow: 0 10px 25px rgba(0, 0, 0, 0.45);
}

.toast-success {
  border-color: rgba(52, 211, 153, 0.5);
}

.toast-warning {
  border-color: rgba(251, 191, 36, 0.55);
}

.toast-error {
  border-color: rgba(248, 113, 113, 0.6);
}

.toast-info {
  border-color: rgba(56, 189, 248, 0.5);
}

.toast-content {
  min-width: 0;
}

.toast-title {
  font-size: 0.8125rem;
  font-weight: 600;
  color: #f8fafc;
}

.toast-detail {
  margin-top: 0.15rem;
  font-size: 0.75rem;
  color: #cbd5e1;
  word-break: break-word;
}

.toast-close {
  color: #94a3b8;
  cursor: pointer;
}

.toast-close:hover {
  color: #f8fafc;
}
</style>
