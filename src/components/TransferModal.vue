<template>
  <div
    v-if="open"
    class="modal-backdrop"
    data-testid="transfer-modal"
    role="dialog"
    aria-modal="true"
    @click.self="emit('close')"
  >
    <div class="modal-panel">
      <div class="modal-header">
        <h2 class="modal-title">
          {{ action === 'copy' ? '複製圖片至目標資料夾' : '搬移圖片至目標資料夾' }}
        </h2>
        <button
          type="button"
          class="close-btn"
          aria-label="關閉"
          @click="emit('close')"
        >
          <X class="h-4 w-4" />
        </button>
      </div>

      <div class="modal-body">
        <p class="text-xs text-slate-400">
          已選擇 <strong class="text-sky-300">{{ sourcePaths.length }}</strong> 張圖片。請從左側目錄子樹快選，或瀏覽電腦上的其他資料夾。
        </p>

        <!-- 目錄快速搜尋與系統對話框按鈕 -->
        <div class="target-controls">
          <input
            v-model="folderFilter"
            type="text"
            class="modal-input"
            placeholder="篩選目前目錄子樹..."
          />
          <button
            type="button"
            class="browse-btn"
            data-testid="transfer-browse-btn"
            @click="browseExternalDir"
          >
            <FolderSearch class="h-4 w-4" />
            <span>瀏覽系統資料夾…</span>
          </button>
        </div>

        <!-- 子樹快速選擇清單 -->
        <div class="folder-picker-list">
          <template v-for="item in filteredFolders" :key="item.node.path">
            <button
              type="button"
              class="folder-option"
              :class="{ 'folder-option-selected': selectedTargetDir === item.node.path }"
              :style="{ paddingLeft: `${item.depth * 16 + 12}px` }"
              data-testid="transfer-folder-option"
              :data-folder-path="item.node.path"
              @click="selectedTargetDir = item.node.path"
            >
              <Folder class="h-4 w-4 shrink-0 text-sky-400" />
              <span class="truncate text-sm">{{ item.node.name }}</span>
              <span class="ml-auto text-xs text-slate-500">
                {{ item.node.totalImageCount }}
              </span>
            </button>
          </template>
        </div>

        <div v-if="selectedTargetDir" class="selected-target-box">
          <span class="text-xs text-slate-400">目標位置：</span>
          <code class="text-xs text-sky-300 break-all" data-testid="transfer-selected-target">
            {{ selectedTargetDir }}
          </code>
        </div>

        <!-- 衝突處理策略 -->
        <div class="strategy-section">
          <div class="text-xs font-semibold text-slate-300 mb-2">遇到同名檔案時的處理方式</div>
          <div class="strategy-grid">
            <label class="strategy-option">
              <input v-model="conflictStrategy" type="radio" value="autoRename" />
              <div>
                <div class="text-xs font-semibold text-slate-100">自動重新命名（推薦）</div>
                <div class="text-[11px] text-slate-400">加上序號如 photo (1).jpg</div>
              </div>
            </label>
            <label class="strategy-option">
              <input v-model="conflictStrategy" type="radio" value="skip" />
              <div>
                <div class="text-xs font-semibold text-slate-100">略過已存在</div>
                <div class="text-[11px] text-slate-400">保留目標目錄原有檔案</div>
              </div>
            </label>
            <label class="strategy-option">
              <input v-model="conflictStrategy" type="radio" value="overwrite" />
              <div>
                <div class="text-xs font-semibold text-slate-100">覆蓋原檔案</div>
                <div class="text-[11px] text-slate-400">以來源圖片直接取代</div>
              </div>
            </label>
          </div>
        </div>
      </div>

      <div class="modal-footer">
        <button type="button" class="btn-cancel" @click="emit('close')">取消</button>
        <button
          type="button"
          class="btn-confirm"
          data-testid="transfer-confirm-btn"
          :disabled="!selectedTargetDir || isOperating"
          @click="handleConfirm"
        >
          {{ action === 'copy' ? '確認複製' : '確認搬移' }}
        </button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { Folder, FolderSearch, X } from 'lucide-vue-next';
import { storeToRefs } from 'pinia';
import { computed, ref, watch } from 'vue';
import { pickDirectory } from '@/services/tauriBridge';
import { useGalleryStore } from '@/stores/galleryStore';
import type { ConflictStrategy, TransferAction } from '@/types/gallery';

const props = defineProps<{
  open: boolean;
  action: TransferAction;
  sourcePaths: string[];
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'completed'): void;
}>();

const store = useGalleryStore();
const { allFoldersFlat, selectedFolderPath, rootPath, isOperating } = storeToRefs(store);

const folderFilter = ref('');
const selectedTargetDir = ref<string>('');
const conflictStrategy = ref<ConflictStrategy>('autoRename');

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) {
      folderFilter.value = '';
      conflictStrategy.value = 'autoRename';
      selectedTargetDir.value = selectedFolderPath.value ?? rootPath.value ?? '';
    }
  },
);

const filteredFolders = computed(() => {
  const q = folderFilter.value.trim().toLowerCase();
  if (!q) {
    return allFoldersFlat.value;
  }
  return allFoldersFlat.value.filter(
    (item) =>
      item.node.name.toLowerCase().includes(q) ||
      item.node.relativePath.toLowerCase().includes(q),
  );
});

async function browseExternalDir(): Promise<void> {
  const picked = await pickDirectory(
    props.action === 'copy' ? '選擇複製目標資料夾' : '選擇搬移目標資料夾',
    selectedTargetDir.value || rootPath.value || undefined,
  );
  if (picked) {
    selectedTargetDir.value = picked;
  }
}

async function handleConfirm(): Promise<void> {
  if (!selectedTargetDir.value) {
    return;
  }
  const report = await store.executeTransfer(
    props.action,
    props.sourcePaths,
    selectedTargetDir.value,
    conflictStrategy.value,
  );
  if (report) {
    emit('completed');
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
  max-width: 34rem;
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

.close-btn:hover {
  color: #f8fafc;
}

.modal-body {
  padding: 1rem 1.2rem;
  display: flex;
  flex-direction: column;
  gap: 0.85rem;
}

.target-controls {
  display: flex;
  gap: 0.5rem;
}

.modal-input {
  flex: 1;
  padding: 0.45rem 0.7rem;
  border-radius: 0.45rem;
  background-color: #1e293b;
  border: 1px solid rgba(148, 163, 184, 0.24);
  color: #f1f5f9;
  font-size: 0.8125rem;
  outline: none;
}

.modal-input:focus {
  border-color: #38bdf8;
}

.browse-btn {
  display: inline-flex;
  align-items: center;
  gap: 0.35rem;
  padding: 0.45rem 0.75rem;
  border-radius: 0.45rem;
  background-color: #1e293b;
  border: 1px solid rgba(148, 163, 184, 0.25);
  color: #e2e8f0;
  font-size: 0.8rem;
  cursor: pointer;
  flex-shrink: 0;
}

.browse-btn:hover {
  background-color: #334155;
}

.folder-picker-list {
  max-height: 13rem;
  overflow-y: auto;
  border-radius: 0.5rem;
  background-color: #0b1120;
  border: 1px solid rgba(148, 163, 184, 0.16);
  padding: 0.3rem;
}

.folder-option {
  width: 100%;
  display: flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.4rem 0.65rem;
  border-radius: 0.35rem;
  color: #e2e8f0;
  text-align: left;
  cursor: pointer;
}

.folder-option:hover {
  background-color: rgba(51, 65, 85, 0.55);
}

.folder-option-selected {
  background-color: rgba(14, 165, 233, 0.22);
  color: #e0f2fe;
}

.selected-target-box {
  padding: 0.5rem 0.7rem;
  border-radius: 0.45rem;
  background-color: rgba(30, 41, 59, 0.65);
  border: 1px solid rgba(56, 189, 248, 0.25);
}

.strategy-section {
  padding-top: 0.25rem;
}

.strategy-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 0.5rem;
}

.strategy-option {
  display: flex;
  align-items: flex-start;
  gap: 0.45rem;
  padding: 0.55rem;
  border-radius: 0.45rem;
  background-color: #1e293b;
  border: 1px solid rgba(148, 163, 184, 0.18);
  cursor: pointer;
}

.modal-footer {
  display: flex;
  justify-content: flex-end;
  gap: 0.5rem;
  padding: 0.85rem 1.2rem;
  border-top: 1px solid rgba(148, 163, 184, 0.14);
  background-color: rgba(15, 23, 42, 0.7);
}

.btn-cancel {
  padding: 0.45rem 0.9rem;
  border-radius: 0.45rem;
  font-size: 0.8125rem;
  color: #cbd5e1;
  background-color: #1e293b;
  cursor: pointer;
}

.btn-cancel:hover {
  background-color: #334155;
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

.btn-confirm:hover:not(:disabled) {
  background-color: #0ea5e9;
}

.btn-confirm:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}
</style>
