<template>
  <div class="tree-node-wrapper">
    <div
      ref="rowRef"
      class="tree-node-row"
      :class="{
        'tree-node-selected': isSelected,
        'tree-node-drag-move': isDragOver && dragAction === 'move',
        'tree-node-drag-copy': isDragOver && dragAction === 'copy',
      }"
      :style="{ paddingLeft: `${depth * 14 + 8}px` }"
      data-testid="folder-node"
      :data-folder-path="node.path"
      @click="emit('select', node.path)"
      @dragover.prevent="handleDragOver"
      @dragleave="handleDragLeave"
      @drop.prevent="handleDrop"
    >
      <button
        type="button"
        class="expand-btn"
        :class="{ 'expand-btn-invisible': !hasVisibleChildren }"
        :aria-label="isExpanded ? '收合資料夾' : '展開資料夾'"
        @click.stop="emit('toggleExpand', node.path)"
      >
        <ChevronDown v-if="isExpanded" class="h-3.5 w-3.5" />
        <ChevronRight v-else class="h-3.5 w-3.5" />
      </button>

      <FolderOpen
        v-if="isSelected || (isExpanded && hasVisibleChildren)"
        class="h-4 w-4 shrink-0 text-sky-400"
      />
      <Folder v-else class="h-4 w-4 shrink-0 text-slate-400" />

      <span
        class="node-name"
        :class="{ 'node-name-empty': displayedCount === 0 }"
        :title="node.path"
      >
        {{ node.name }}
      </span>

      <span
        v-if="isDragOver"
        class="drag-badge"
        :class="dragAction === 'copy' ? 'drag-badge-copy' : 'drag-badge-move'"
      >
        {{ dragAction === 'copy' ? '複製至此' : '搬移至此' }}
      </span>

      <button
        v-else
        type="button"
        class="add-sub-btn"
        title="在此資料夾底下新增子資料夾"
        aria-label="新增子資料夾"
        @click.stop="emit('createSubfolder', node.path)"
      >
        <FolderPlus class="h-3.5 w-3.5" />
      </button>

      <span
        class="count-badge"
        :class="{ 'count-badge-zero': displayedCount === 0 }"
        :title="`直屬 ${node.directImageCount} 張／含子資料夾共 ${node.totalImageCount} 張`"
        data-testid="folder-node-count"
      >
        {{ displayedCount }}
      </span>
    </div>

    <div v-if="isExpanded && hasVisibleChildren" class="tree-children">
      <template v-for="child in visibleChildren" :key="child.path">
        <FolderTreeNode
          :node="child"
          :depth="depth + 1"
          :selected-path="selectedPath"
          :expanded-paths="expandedPaths"
          :include-subfolders="includeSubfolders"
          :hide-empty-folders="hideEmptyFolders"
          @select="emit('select', $event)"
          @toggle-expand="emit('toggleExpand', $event)"
          @create-subfolder="emit('createSubfolder', $event)"
          @drop-images="emit('dropImages', $event)"
        />
      </template>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ChevronDown, ChevronRight, Folder, FolderOpen, FolderPlus } from 'lucide-vue-next';
import { computed, ref } from 'vue';
import type { FolderNode, TransferAction } from '@/types/gallery';
import { normalizePath } from '@/utils/treeUtils';

const props = defineProps<{
  node: FolderNode;
  depth: number;
  selectedPath: string | null;
  expandedPaths: Set<string>;
  includeSubfolders: boolean;
  hideEmptyFolders: boolean;
}>();

const emit = defineEmits<{
  (e: 'select', path: string): void;
  (e: 'toggleExpand', path: string): void;
  (e: 'createSubfolder', parentDir: string): void;
  (
    e: 'dropImages',
    payload: { action: TransferAction; paths: string[]; targetDir: string },
  ): void;
}>();

const rowRef = ref<HTMLElement | null>(null);
const isDragOver = ref(false);
const dragAction = ref<TransferAction>('move');

const isSelected = computed(() => {
  if (!props.selectedPath) {
    return false;
  }
  return normalizePath(props.selectedPath) === normalizePath(props.node.path);
});

const isExpanded = computed(() => props.expandedPaths.has(props.node.path));

const visibleChildren = computed(() => {
  if (!props.hideEmptyFolders) {
    return props.node.children;
  }
  return props.node.children.filter((child) => child.totalImageCount > 0);
});

const hasVisibleChildren = computed(() => visibleChildren.value.length > 0);

const displayedCount = computed(() =>
  props.includeSubfolders ? props.node.totalImageCount : props.node.directImageCount,
);

function handleDragOver(event: DragEvent): void {
  if (!event.dataTransfer) {
    return;
  }
  event.dataTransfer.dropEffect = event.altKey ? 'copy' : 'move';
  dragAction.value = event.altKey ? 'copy' : 'move';
  isDragOver.value = true;
}

function handleDragLeave(event: DragEvent): void {
  const related = event.relatedTarget as Node | null;
  if (related && rowRef.value?.contains(related)) {
    return;
  }
  isDragOver.value = false;
}

function handleDrop(event: DragEvent): void {
  isDragOver.value = false;
  const rawJson = event.dataTransfer?.getData('application/x-neo-gallery-paths');
  let paths: string[] = [];

  if (rawJson) {
    try {
      const parsed: unknown = JSON.parse(rawJson);
      if (Array.isArray(parsed)) {
        paths = parsed.filter((p): p is string => typeof p === 'string' && p.length > 0);
      }
    } catch {
      paths = [];
    }
  } else {
    const plain = event.dataTransfer?.getData('text/plain');
    if (plain) {
      paths = plain
        .split('\n')
        .map((s) => s.trim())
        .filter((s) => s.length > 0);
    }
  }

  if (paths.length > 0) {
    emit('dropImages', {
      action: event.altKey ? 'copy' : 'move',
      paths,
      targetDir: props.node.path,
    });
  }
}
</script>

<style scoped>
.tree-node-wrapper {
  user-select: none;
}

.tree-node-row {
  display: flex;
  align-items: center;
  gap: 0.35rem;
  min-height: 2rem;
  padding-right: 0.5rem;
  margin: 0.1rem 0.35rem;
  border-radius: 0.4rem;
  cursor: pointer;
  border: 1px solid transparent;
  transition: background-color 0.12s ease, border-color 0.12s ease;
}

.tree-node-row:hover {
  background-color: rgba(51, 65, 85, 0.55);
}

.tree-node-selected {
  background-color: rgba(14, 165, 233, 0.2);
  border-color: rgba(56, 189, 248, 0.45);
}

.tree-node-drag-move {
  background-color: rgba(14, 165, 233, 0.28);
  border-color: #38bdf8;
}

.tree-node-drag-copy {
  background-color: rgba(16, 185, 129, 0.26);
  border-color: #34d399;
}

.expand-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 1.15rem;
  height: 1.15rem;
  border-radius: 0.25rem;
  color: #94a3b8;
  flex-shrink: 0;
  cursor: pointer;
}

.expand-btn:hover {
  background-color: rgba(148, 163, 184, 0.2);
  color: #f8fafc;
}

.expand-btn-invisible {
  visibility: hidden;
  pointer-events: none;
}

.node-name {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 0.8125rem;
  color: #e2e8f0;
}

.node-name-empty {
  color: #64748b;
}

.add-sub-btn {
  display: none;
  align-items: center;
  justify-content: center;
  padding: 0.15rem;
  border-radius: 0.25rem;
  color: #94a3b8;
  cursor: pointer;
}

.tree-node-row:hover .add-sub-btn {
  display: inline-flex;
}

.add-sub-btn:hover {
  background-color: rgba(148, 163, 184, 0.25);
  color: #38bdf8;
}

.count-badge {
  font-size: 0.7rem;
  font-weight: 600;
  padding: 0.05rem 0.4rem;
  border-radius: 9999px;
  background-color: rgba(51, 65, 85, 0.9);
  color: #cbd5e1;
  flex-shrink: 0;
}

.count-badge-zero {
  background-color: rgba(30, 41, 59, 0.7);
  color: #64748b;
}

.drag-badge {
  font-size: 0.68rem;
  font-weight: 600;
  padding: 0.05rem 0.35rem;
  border-radius: 0.25rem;
  flex-shrink: 0;
}

.drag-badge-move {
  background-color: rgba(14, 165, 233, 0.35);
  color: #e0f2fe;
}

.drag-badge-copy {
  background-color: rgba(16, 185, 129, 0.35);
  color: #d1fae5;
}
</style>
