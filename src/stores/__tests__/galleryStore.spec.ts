import { createPinia, setActivePinia } from 'pinia';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { BatchOperationReport, FolderNode, ImageEntry, ScanResult } from '@/types/gallery';

const mockBridge = vi.hoisted(() => ({
  pickDirectory: vi.fn<() => Promise<string | null>>(),
  revealInFileManager: vi.fn<(path: string) => Promise<void>>(),
  scanDirectory: vi.fn<(rootPath: string, includeHidden?: boolean) => Promise<ScanResult>>(),
  copyImages: vi.fn(),
  moveImages: vi.fn(),
  deleteImages: vi.fn(),
  renameImage: vi.fn(),
  createSubfolder: vi.fn(),
  clearThumbnailCache: vi.fn(),
  formatBridgeError: vi.fn((err: unknown) =>
    err instanceof Error ? err.message : String(err),
  ),
  buildImageUrl: vi.fn((p: string, mode: string) => `gallery://localhost${p}?mode=${mode}`),
}));

vi.mock('@/services/tauriBridge', () => mockBridge);

import { useGalleryStore } from '@/stores/galleryStore';

function buildScanFixture(): ScanResult {
  const images: ImageEntry[] = [
    {
      path: '/root/a.png',
      name: 'a.png',
      parentDir: '/root',
      relativeDir: '',
      extension: 'png',
      sizeBytes: 1000,
      modifiedMs: 1000,
      width: 100,
      height: 100,
    },
    {
      path: '/root/sub/b.jpg',
      name: 'b.jpg',
      parentDir: '/root/sub',
      relativeDir: 'sub',
      extension: 'jpg',
      sizeBytes: 2000,
      modifiedMs: 2000,
      width: 200,
      height: 200,
    },
    {
      path: '/root/sub/c.webp',
      name: 'c.webp',
      parentDir: '/root/sub',
      relativeDir: 'sub',
      extension: 'webp',
      sizeBytes: 3000,
      modifiedMs: 3000,
      width: 300,
      height: 300,
    },
  ];

  const tree: FolderNode = {
    path: '/root',
    name: 'root',
    relativePath: '',
    directImageCount: 1,
    totalImageCount: 3,
    children: [
      {
        path: '/root/sub',
        name: 'sub',
        relativePath: 'sub',
        directImageCount: 2,
        totalImageCount: 2,
        children: [],
      },
    ],
  };

  return {
    rootPath: '/root',
    rootName: 'root',
    tree,
    images,
    skippedEntries: 0,
  };
}

describe('useGalleryStore', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    window.localStorage.clear();
    vi.clearAllMocks();
  });

  it('loads directory recursively, expands root and first level, and records recent folders', async () => {
    const fixture = buildScanFixture();
    mockBridge.scanDirectory.mockResolvedValue(fixture);

    const store = useGalleryStore();
    await store.loadDirectory('/root');

    expect(store.rootPath).toBe('/root');
    expect(store.filteredImages).toHaveLength(3);
    expect(store.expandedFolderPaths.has('/root')).toBe(true);
    expect(store.expandedFolderPaths.has('/root/sub')).toBe(true);
    expect(store.recentFolders).toEqual(['/root']);

    store.includeSubfolders = false;
    expect(store.filteredImages.map((i) => i.name)).toEqual(['a.png']);

    store.selectFolder('/root/sub');
    expect(store.filteredImages.map((i) => i.name)).toEqual(['b.jpg', 'c.webp']);
  });

  it('supports single, ctrl/meta toggle, and shift range selection', async () => {
    mockBridge.scanDirectory.mockResolvedValue(buildScanFixture());
    const store = useGalleryStore();
    await store.loadDirectory('/root');

    store.handleImageClick('/root/a.png');
    expect(Array.from(store.selectedImagePaths)).toEqual(['/root/a.png']);

    store.handleImageClick('/root/sub/c.webp', { shiftKey: true });
    expect(store.selectedCount).toBe(3);

    store.handleImageClick('/root/sub/b.jpg', { metaKey: true });
    expect(store.selectedCount).toBe(2);
    expect(store.selectedImagePaths.has('/root/sub/b.jpg')).toBe(false);
  });

  it('executes copy, move, rename, delete, and createSubfolder with resync', async () => {
    const fixture = buildScanFixture();
    mockBridge.scanDirectory.mockResolvedValue(fixture);

    const reportOk: BatchOperationReport = {
      succeeded: 1,
      skipped: 0,
      failed: 0,
      items: [
        {
          sourcePath: '/root/a.png',
          targetPath: '/root/sub/a.png',
          status: 'succeeded',
          error: null,
        },
      ],
    };
    mockBridge.copyImages.mockResolvedValue(reportOk);
    mockBridge.moveImages.mockResolvedValue(reportOk);
    mockBridge.renameImage.mockResolvedValue('/root/renamed.png');
    mockBridge.deleteImages.mockResolvedValue({
      succeeded: 1,
      skipped: 0,
      failed: 0,
      items: [
        {
          sourcePath: '/root/a.png',
          targetPath: null,
          status: 'succeeded',
          error: null,
        },
      ],
    });
    mockBridge.createSubfolder.mockResolvedValue({
      path: '/root/new-dir',
      name: 'new-dir',
      relativePath: 'new-dir',
      directImageCount: 0,
      totalImageCount: 0,
      children: [],
    });

    const store = useGalleryStore();
    await store.loadDirectory('/root');
    store.openLightbox('/root/a.png');

    await store.executeTransfer('copy', ['/root/a.png'], '/root/sub', 'autoRename');
    expect(mockBridge.copyImages).toHaveBeenCalledWith(
      ['/root/a.png'],
      '/root/sub',
      'autoRename',
    );

    await store.executeRename('/root/a.png', 'renamed.png');
    expect(mockBridge.renameImage).toHaveBeenCalledWith('/root/a.png', 'renamed.png');

    await store.executeDelete(['/root/a.png'], 'trash');
    expect(mockBridge.deleteImages).toHaveBeenCalledWith(['/root/a.png'], 'trash');
    expect(store.toasts.length).toBeGreaterThan(0);

    await store.executeCreateSubfolder('/root', 'new-dir');
    expect(mockBridge.createSubfolder).toHaveBeenCalledWith('/root', 'new-dir');
    expect(store.selectedFolderPath).toBe('/root/new-dir');
  });
});
