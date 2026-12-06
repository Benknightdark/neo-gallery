<template>
  <div
    v-if="open"
    class="modal-backdrop"
    data-testid="delete-modal"
    role="dialog"
    aria-modal="true"
    @click.self="emit('close')"
  >
    <div class="modal-panel">
      <div class="modal-header">
        <div class="flex items-center gap-2">
          <AlertTriangle class="h-5 w-5 text-amber-400" />
          <h2 class="modal-title">確認刪除 {{ targetPaths.length }} 張圖片</h2>
        </div>
        <button type="button" class="close-btn" aria-label="關閉" @click="emit('close')">
          <X class="h-4 w-4" />
        </button>
      </div>

      <div class="modal-body">
        <ul class="preview-list">
          <template v-for="name in previewNames" :key="name">
            <li class="preview-item">{{ name }}</li>
          </template>
          <li v-if="overflowCount > 0" class="preview-overflow">
            以及另外 {{ overflowCount }} 張圖片…
          </li>
        </ul>

        <div class="trash-notice">
          預設將圖片移至系統垃圾桶，若需要仍可從系統垃圾桶還原。
        </div>

        <label class="permanent-checkbox">
          <input
            v-model="isPermanent"
            type="checkbox"
            data-testid="delete-permanent-checkbox"
          />
          <span class="text-xs text-rose-300">
            永久刪除（直接從磁碟移除，無法復原）
          </span>
        </label>
      </div>

      <div class="modal-footer">
        <button type="button" class="btn-cancel" @click="emit('close')">取消</button>
        <button
          type="button"
          class="btn-delete"
          data-testid="delete-confirm-btn"
          :disabled="isOperating"
          @click="handleConfirm"
        >
          {{ isPermanent ? '確認永久刪除' : '移至垃圾桶' }}
        </button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { AlertTriangle, X } from 'lucide-vue-next';
import { storeToRefs } from 'pinia';
import { computed, ref, watch } from 'vue';
import { useGalleryStore } from '@/stores/galleryStore';

const props = defineProps<{
  open: boolean;
  targetPaths: string[];
}>();

const emit = defineEmits<{
  (e: 'close'): void;
}>();

const store = useGalleryStore();
const { isOperating } = storeToRefs(store);

const isPermanent = ref(false);

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) {
      isPermanent.value = false;
    }
  },
);

const previewNames = computed(() =>
  props.targetPaths.slice(0, 5).map((p) => {
    const parts = p.split(/[/\\]/);
    return parts[parts.length - 1] ?? p;
  }),
);

const overflowCount = computed(() => Math.max(0, props.targetPaths.length - 5));

async function handleConfirm(): Promise<void> {
  const mode = isPermanent.value ? 'permanent' : 'trash';
  const report = await store.executeDelete(props.targetPaths, mode);
  if (report) {
    emit('close');
  }
}
</script>

<style scoped>
.modal-backdrop {
  position: fixed;
  inset: 0;
  z-index: 60;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 1rem;
  background-color: rgba(2, 6, 23, 0.78);
  backdrop-filter: blur(4px);
}

.modal-panel {
  width: 100%;
  max-width: 28rem;
  border-radius: 0.75rem;
  background-color: #0f172a;
  border: 1px solid rgba(148, 163, 184, 0.22);
  box-shadow: 0 25px 50px rgba(0, 0, 0, 0.5);
  overflow: hidden;
}

.modal-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0.9rem 1.2rem;
  border-bottom: 1px solid rgba(148, 163, 184, 0.14);
}

.modal-title {
  font-size: 0.95rem;
  font-weight: 600;
  color: #f8fafc;
}

.close-btn {
  color: #94a3b8;
  cursor: pointer;
}

.modal-body {
  padding: 1rem 1.2rem;
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

.preview-list {
  margin: 0;
  padding: 0.6rem 0.85rem;
  list-style: disc inside;
  border-radius: 0.45rem;
  background-color: #0b1120;
  border: 1px solid rgba(148, 163, 184, 0.15);
  font-size: 0.78rem;
  color: #cbd5e1;
}

.preview-item {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.preview-overflow {
  list-style: none;
  margin-top: 0.25rem;
  color: #94a3b8;
}

.trash-notice {
  font-size: 0.78rem;
  color: #94a3b8;
}

.permanent-checkbox {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.55rem 0.7rem;
  border-radius: 0.45rem;
  background-color: rgba(153, 27, 27, 0.18);
  border: 1px solid rgba(248, 113, 113, 0.28);
  cursor: pointer;
}

.modal-footer {
  display: flex;
  justify-content: flex-end;
  gap: 0.5rem;
  padding: 0.85rem 1.2rem;
  border-top: 1px solid rgba(148, 163, 184, 0.14);
}

.btn-cancel {
  padding: 0.45rem 0.9rem;
  border-radius: 0.45rem;
  font-size: 0.8125rem;
  color: #cbd5e1;
  background-color: #1e293b;
  cursor: pointer;
}

.btn-delete {
  padding: 0.45rem 1rem;
  border-radius: 0.45rem;
  font-size: 0.8125rem;
  font-weight: 600;
  color: #ffffff;
  background-color: #dc2626;
  cursor: pointer;
}

.btn-delete:hover:not(:disabled) {
  background-color: #ef4444;
}

.btn-delete:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}
</style>
