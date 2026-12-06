<template>
  <div class="app-shell">
    <TheToolbar />

    <div class="app-body">
      <TheSidebar @request-create-folder="openCreateFolderModal" />

      <ImageGrid
        :shortcuts-enabled="!hasAnyOverlayOpen"
        @request-transfer="openTransferModal"
        @request-delete="openDeleteModal"
        @request-rename="openRenameModal"
      />
    </div>

    <ImageLightbox
      :modal-blocking="hasModalOpen"
      @request-transfer="openTransferModal"
      @request-delete="openDeleteModal"
      @request-rename="openRenameModal"
    />

    <TransferModal
      :open="transferState.open"
      :action="transferState.action"
      :source-paths="transferState.sourcePaths"
      @close="transferState.open = false"
    />

    <DeleteConfirmModal
      :open="deleteState.open"
      :target-paths="deleteState.targetPaths"
      @close="deleteState.open = false"
    />

    <RenameModal
      :open="renameState.open"
      :image="renameState.image"
      @close="renameState.open = false"
    />

    <CreateFolderModal
      :open="createFolderState.open"
      :parent-dir="createFolderState.parentDir"
      @close="createFolderState.open = false"
    />

    <ToastStack />
  </div>
</template>

<script setup lang="ts">
import { storeToRefs } from 'pinia';
import { computed, ref } from 'vue';
import CreateFolderModal from '@/components/CreateFolderModal.vue';
import DeleteConfirmModal from '@/components/DeleteConfirmModal.vue';
import ImageGrid from '@/components/ImageGrid.vue';
import ImageLightbox from '@/components/ImageLightbox.vue';
import RenameModal from '@/components/RenameModal.vue';
import TheSidebar from '@/components/TheSidebar.vue';
import TheToolbar from '@/components/TheToolbar.vue';
import ToastStack from '@/components/ToastStack.vue';
import TransferModal from '@/components/TransferModal.vue';
import { useGalleryStore } from '@/stores/galleryStore';
import type { ImageEntry, TransferAction } from '@/types/gallery';

const store = useGalleryStore();
const { lightboxImage } = storeToRefs(store);

const transferState = ref<{
  open: boolean;
  action: TransferAction;
  sourcePaths: string[];
}>({
  open: false,
  action: 'copy',
  sourcePaths: [],
});

const deleteState = ref<{
  open: boolean;
  targetPaths: string[];
}>({
  open: false,
  targetPaths: [],
});

const renameState = ref<{
  open: boolean;
  image: ImageEntry | null;
}>({
  open: false,
  image: null,
});

const createFolderState = ref<{
  open: boolean;
  parentDir: string;
}>({
  open: false,
  parentDir: '',
});

const hasModalOpen = computed(
  () =>
    transferState.value.open ||
    deleteState.value.open ||
    renameState.value.open ||
    createFolderState.value.open,
);

const hasAnyOverlayOpen = computed(() => hasModalOpen.value || lightboxImage.value !== null);

function openTransferModal(action: TransferAction, paths: string[]): void {
  if (paths.length === 0) {
    return;
  }
  transferState.value = {
    open: true,
    action,
    sourcePaths: paths,
  };
}

function openDeleteModal(paths: string[]): void {
  if (paths.length === 0) {
    return;
  }
  deleteState.value = {
    open: true,
    targetPaths: paths,
  };
}

function openRenameModal(image: ImageEntry): void {
  renameState.value = {
    open: true,
    image,
  };
}

function openCreateFolderModal(parentDir: string): void {
  if (!parentDir) {
    return;
  }
  createFolderState.value = {
    open: true,
    parentDir,
  };
}
</script>

<style scoped>
.app-shell {
  display: flex;
  flex-direction: column;
  height: 100vh;
  width: 100vw;
  overflow: hidden;
}

.app-body {
  display: flex;
  flex: 1;
  min-height: 0;
  overflow: hidden;
}
</style>
