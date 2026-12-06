import { describe, expect, it } from 'vitest';
import type { FolderNode, ImageEntry } from '@/types/gallery';
import {
  collectFolderPaths,
  filterAndSortImages,
  findFolderNode,
  flattenFolders,
  formatFileSize,
  getBreadcrumbNodes,
  isDescendantOrSameDir,
  normalizePath,
} from '@/utils/treeUtils';

const sampleTree: FolderNode = {
  path: '/photos',
  name: 'photos',
  relativePath: '',
  directImageCount: 1,
  totalImageCount: 3,
  children: [
    {
      path: '/photos/2026',
      name: '2026',
      relativePath: '2026',
      directImageCount: 1,
      totalImageCount: 2,
      children: [
        {
          path: '/photos/2026/tokyo',
          name: 'tokyo',
          relativePath: '2026/tokyo',
          directImageCount: 1,
          totalImageCount: 1,
          children: [],
        },
      ],
    },
    {
      path: '/photos/2026-extra',
      name: '2026-extra',
      relativePath: '2026-extra',
      directImageCount: 0,
      totalImageCount: 0,
      children: [],
    },
  ],
};

const sampleImages: ImageEntry[] = [
  {
    path: '/photos/cover.jpg',
    name: 'cover.jpg',
    parentDir: '/photos',
    relativeDir: '',
    extension: 'jpg',
    sizeBytes: 1200,
    modifiedMs: 1000,
    width: 800,
    height: 600,
  },
  {
    path: '/photos/2026/img10.png',
    name: 'img10.png',
    parentDir: '/photos/2026',
    relativeDir: '2026',
    extension: 'png',
    sizeBytes: 4096,
    modifiedMs: 3000,
    width: 1000,
    height: 800,
  },
  {
    path: '/photos/2026/tokyo/img2.webp',
    name: 'img2.webp',
    parentDir: '/photos/2026/tokyo',
    relativeDir: '2026/tokyo',
    extension: 'webp',
    sizeBytes: 512,
    modifiedMs: 2000,
    width: 640,
    height: 480,
  },
  {
    path: '/photos/2026-extra/other.jpg',
    name: 'other.jpg',
    parentDir: '/photos/2026-extra',
    relativeDir: '2026-extra',
    extension: 'jpg',
    sizeBytes: 2048,
    modifiedMs: 2500,
    width: 500,
    height: 500,
  },
];

describe('treeUtils', () => {
  it('normalizes POSIX and Windows paths safely', () => {
    expect(normalizePath('/photos/2026/')).toBe('/photos/2026');
    expect(normalizePath('C:\\Users\\ben\\Photos\\')).toBe('C:/Users/ben/Photos');
    expect(normalizePath('/')).toBe('/');
  });

  it('prevents prefix collision when matching descendant directories', () => {
    expect(isDescendantOrSameDir('/photos/2026', '/photos/2026')).toBe(true);
    expect(isDescendantOrSameDir('/photos/2026/tokyo', '/photos/2026')).toBe(true);
    expect(isDescendantOrSameDir('/photos/2026-extra', '/photos/2026')).toBe(false);
  });

  it('collects, flattens, finds nodes, and builds breadcrumbs', () => {
    expect(collectFolderPaths(sampleTree)).toEqual([
      '/photos',
      '/photos/2026',
      '/photos/2026/tokyo',
      '/photos/2026-extra',
    ]);
    expect(flattenFolders(sampleTree).map((x) => x.depth)).toEqual([0, 1, 2, 1]);
    expect(findFolderNode(sampleTree, '/photos/2026/tokyo')?.name).toBe('tokyo');
    expect(getBreadcrumbNodes(sampleTree, '/photos/2026/tokyo').map((n) => n.name)).toEqual([
      'photos',
      '2026',
      'tokyo',
    ]);
  });

  it('filters recursively and non-recursively and sorts naturally', () => {
    const recursive2026 = filterAndSortImages(sampleImages, {
      selectedFolderPath: '/photos/2026',
      includeSubfolders: true,
      searchQuery: '',
      sortField: 'name',
      sortDirection: 'asc',
    });
    expect(recursive2026.map((i) => i.name)).toEqual(['img2.webp', 'img10.png']);

    const direct2026 = filterAndSortImages(sampleImages, {
      selectedFolderPath: '/photos/2026',
      includeSubfolders: false,
      searchQuery: '',
      sortField: 'name',
      sortDirection: 'asc',
    });
    expect(direct2026.map((i) => i.name)).toEqual(['img10.png']);

    const bySizeDesc = filterAndSortImages(sampleImages, {
      selectedFolderPath: '/photos',
      includeSubfolders: true,
      searchQuery: 'jpg',
      sortField: 'sizeBytes',
      sortDirection: 'desc',
    });
    expect(bySizeDesc.map((i) => i.name)).toEqual(['other.jpg', 'cover.jpg']);
  });

  it('formats file sizes accurately', () => {
    expect(formatFileSize(500)).toBe('500 B');
    expect(formatFileSize(1536)).toBe('1.50 KB');
    expect(formatFileSize(12 * 1024 * 1024)).toBe('12.0 MB');
  });
});
