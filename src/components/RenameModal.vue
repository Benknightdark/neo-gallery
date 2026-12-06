<template>
  <div
    v-if="open && image"
    class="modal-backdrop"
    data-testid="rename-modal"
    role="dialog"
    aria-modal="true"
    @click.self="emit('close')"
  >
    <form class="modal-panel" @submit.prevent="handleConfirm">
      <div class="modal-header">
        <h2 class="modal-title">重新命名圖片</h2>
        <button type="button" class="close-btn" aria-label="關閉" @click="emit('close')">
          <X class="h-4 w-4" />
        </button>
      </div>

      <div class="modal-body">
        <div class="text-xs text-slate-400">原檔名：{{ image.name }}</div>
        <input
          ref="name-input"
          v-model="draftName"
          type="text"
          class="modal-input"
          data-testid="rename-input"
          placeholder="輸入新的完整檔案名稱（含副檔名）"
        />
        <div v-if="validationError" class="text-xs text-rose-400">
          {{ validationError }}
        </div>
      </div>

      <div class="modal-footer">
        <button type="button" class="btn-cancel" @click="emit('close')">取消</button>
        <button
          type="submit"
          class="btn-confirm"
          data-testid="rename-confirm-btn"
          :disabled="Boolean(validationError) || isOperating"
        >
          確認重新命名
        </button>
      </div>
    </form>
  </div>
</template>

<script setup lang="ts">
import { X } from 'lucide-vue-next';
import { storeToRefs } from 'pinia';
import { computed, nextTick, ref, useTemplateRef, watch } from 'vue';
import { useGalleryStore } from '@/stores/galleryStore';
import type { ImageEntry } from '@/types/gallery';

const props = defineProps<{
  open: boolean;
  image: ImageEntry | null;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
}>();

const store = useGalleryStore();
const { isOperating } = storeToRefs(store);

const draftName = ref('');
const nameInputRef = useTemplateRef<HTMLInputElement>('name-input');

watch(
  () => props.open,
  async (isOpen) => {
    if (isOpen && props.image) {
      draftName.value = props.image.name;
      await nextTick();
      const input = nameInputRef.value;
      if (input) {
        input.focus();
        const dotIdx = props.image.name.lastIndexOf('.');
        if (dotIdx > 0) {
          input.setSelectionRange(0, dotIdx);
        } else {
          input.select();
        }
      }
    }
  },
);

const validationError = computed(() => {
  const trimmed = draftName.value.trim();
  if (!trimmed) {
    return '檔案名稱不可為空';
  }
  if (trimmed === '.' || trimmed === '..' || trimmed.includes('/') || trimmed.includes('\\')) {
    return '檔案名稱不可包含路徑分隔符號或 ..';
  }
  return '';
});

async function handleConfirm(): Promise<void> {
  if (!props.image || validationError.value) {
    return;
  }
  const newPath = await store.executeRename(props.image.path, draftName.value.trim());
  if (newPath) {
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
  max-width: 26rem;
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
  gap: 0.65rem;
}

.modal-input {
  width: 100%;
  padding: 0.5rem 0.75rem;
  border-radius: 0.45rem;
  background-color: #1e293b;
  border: 1px solid rgba(148, 163, 184, 0.26);
  color: #f1f5f9;
  font-size: 0.875rem;
  outline: none;
}

.modal-input:focus {
  border-color: #38bdf8;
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

.btn-confirm {
  padding: 0.45rem 1rem;
  border-radius: 0.45rem;
  font-size: 0.8125rem;
  font-weight: 600;
  color: #ffffff;
  background-color: #0284c7;
  cursor: pointer;
}

.btn-confirm:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}
</style>
