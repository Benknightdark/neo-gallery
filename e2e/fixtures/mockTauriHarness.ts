import type { Page } from '@playwright/test';

export interface MockImageSeed {
  path: string;
  sizeBytes?: number;
  modifiedMs?: number;
  width?: number;
  height?: number;
}

export interface MockHarnessOptions {
  rootPath?: string;
  folders?: string[];
  images?: MockImageSeed[];
  dialogResults?: Array<string | null>;
}

// 1x1 有效 PNG 影像位元組，供 Playwright 路由回傳真實可渲染的圖片
const VALID_1X1_PNG = Buffer.from(
  'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==',
  'base64',
);

const DEFAULT_ROOT = '/Users/demo/Pictures';
const DEFAULT_FOLDERS = [
  '/Users/demo/Pictures',
  '/Users/demo/Pictures/2026',
  '/Users/demo/Pictures/2026/Tokyo',
  '/Users/demo/Pictures/Archive',
  '/Users/demo/Pictures/Archive/EmptyAlbum',
];
const DEFAULT_IMAGES: MockImageSeed[] = [
  {
    path: '/Users/demo/Pictures/cover.png',
    sizeBytes: 245760,
    modifiedMs: 1733443200000,
    width: 1920,
    height: 1080,
  },
  {
    path: '/Users/demo/Pictures/2026/kyoto.jpg',
    sizeBytes: 512000,
    modifiedMs: 1733529600000,
    width: 2400,
    height: 1600,
  },
  {
    path: '/Users/demo/Pictures/2026/Tokyo/shibuya.webp',
    sizeBytes: 128000,
    modifiedMs: 1733616000000,
    width: 1600,
    height: 1200,
  },
  {
    path: '/Users/demo/Pictures/2026/Tokyo/tower.png',
    sizeBytes: 384000,
    modifiedMs: 1733702400000,
    width: 1080,
    height: 1920,
  },
];

/** 在瀏覽器頁面載入前注入狀態化的 Tauri v2 IPC 模擬層與圖片 HTTP 路由 */
export async function installMockTauri(
  page: Page,
  options: MockHarnessOptions = {},
): Promise<void> {
  const rootPath = options.rootPath ?? DEFAULT_ROOT;
  const folders = options.folders ?? DEFAULT_FOLDERS;
  const images = options.images ?? DEFAULT_IMAGES;
  const dialogResults = options.dialogResults ?? [rootPath];

  await page.route('**/__e2e_img__**', async (route) => {
    await route.fulfill({
      status: 200,
      contentType: 'image/png',
      body: VALID_1X1_PNG,
    });
  });

  await page.addInitScript(
    (seed) => {
      const folderSet = new Set<string>(seed.folders);
      const imageMap = new Map<
        string,
        {
          path: string;
          sizeBytes: number;
          modifiedMs: number;
          width: number;
          height: number;
        }
      >();
      for (const img of seed.images) {
        imageMap.set(img.path, {
          path: img.path,
          sizeBytes: img.sizeBytes ?? 102400,
          modifiedMs: img.modifiedMs ?? 1733443200000,
          width: img.width ?? 800,
          height: img.height ?? 600,
        });
      }

      const dialogQueue: Array<string | null> = [...seed.dialogResults];
      let cbSeq = 1;
      const callbacks = new Map<number, (payload: unknown) => void>();

      function dirname(p: string): string {
        const idx = p.lastIndexOf('/');
        return idx <= 0 ? '/' : p.slice(0, idx);
      }

      function basename(p: string): string {
        const idx = p.lastIndexOf('/');
        return idx < 0 ? p : p.slice(idx + 1);
      }

      function extOf(name: string): string {
        const idx = name.lastIndexOf('.');
        return idx <= 0 ? '' : name.slice(idx + 1).toLowerCase();
      }

      function relativeFrom(root: string, target: string): string {
        if (target === root) {
          return '';
        }
        return target.startsWith(`${root}/`) ? target.slice(root.length + 1) : '';
      }

      function buildTree(current: string, scanRoot: string): {
        path: string;
        name: string;
        relativePath: string;
        directImageCount: number;
        totalImageCount: number;
        children: ReturnType<typeof buildTree>[];
      } {
        const childDirs = Array.from(folderSet)
          .filter((dir) => dir !== current && dirname(dir) === current)
          .sort((a, b) => basename(a).localeCompare(basename(b)));

        const children = childDirs.map((child) => buildTree(child, scanRoot));
        let directImageCount = 0;
        for (const img of imageMap.values()) {
          if (dirname(img.path) === current) {
            directImageCount += 1;
          }
        }
        const totalImageCount =
          directImageCount + children.reduce((sum, c) => sum + c.totalImageCount, 0);

        return {
          path: current,
          name: basename(current),
          relativePath: relativeFrom(scanRoot, current),
          directImageCount,
          totalImageCount,
          children,
        };
      }

      function resolveTarget(
        sourcePath: string,
        targetDir: string,
        strategy: 'autoRename' | 'overwrite' | 'skip',
      ): string | null {
        const name = basename(sourcePath);
        const candidate = `${targetDir}/${name}`;
        if (candidate === sourcePath) {
          if (strategy === 'autoRename') {
            return nextUniquePath(targetDir, name);
          }
          return null;
        }
        if (!imageMap.has(candidate)) {
          return candidate;
        }
        if (strategy === 'skip') {
          return null;
        }
        if (strategy === 'overwrite') {
          return candidate;
        }
        return nextUniquePath(targetDir, name);
      }

      function nextUniquePath(targetDir: string, fileName: string): string {
        const dotIdx = fileName.lastIndexOf('.');
        const stem = dotIdx > 0 ? fileName.slice(0, dotIdx) : fileName;
        const ext = dotIdx > 0 ? fileName.slice(dotIdx) : '';
        let n = 1;
        while (n < 1000) {
          const candidate = `${targetDir}/${stem} (${n})${ext}`;
          if (!imageMap.has(candidate)) {
            return candidate;
          }
          n += 1;
        }
        return `${targetDir}/${stem} (999)${ext}`;
      }

      function ensureFolderAncestors(dirPath: string): void {
        folderSet.add(dirPath);
      }

      (window as unknown as Record<string, unknown>).isTauri = true;
      (window as unknown as Record<string, unknown>).__MOCK_QUEUE_DIALOG__ = (
        val: string | null,
      ) => {
        dialogQueue.push(val);
      };

      (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__ = {
        convertFileSrc(filePath: string, protocol = 'asset') {
          return `/__e2e_img__?path=${encodeURIComponent(filePath)}&protocol=${encodeURIComponent(protocol)}`;
        },
        transformCallback(callback: (payload: unknown) => void) {
          const id = cbSeq++;
          callbacks.set(id, callback);
          return id;
        },
        async invoke(cmd: string, args: Record<string, unknown> = {}) {
          switch (cmd) {
            case 'plugin:dialog|open': {
              return dialogQueue.length > 0 ? dialogQueue.shift() ?? null : seed.rootPath;
            }
            case 'plugin:opener|reveal_item_in_dir': {
              return null;
            }
            case 'scan_directory': {
              const targetRoot = String(args.rootPath ?? seed.rootPath);
              if (!folderSet.has(targetRoot)) {
                throw { code: 'NotFound', message: `找不到目錄：${targetRoot}` };
              }
              const list = Array.from(imageMap.values())
                .filter(
                  (img) =>
                    dirname(img.path) === targetRoot ||
                    dirname(img.path).startsWith(`${targetRoot}/`),
                )
                .map((img) => {
                  const parentDir = dirname(img.path);
                  const name = basename(img.path);
                  return {
                    path: img.path,
                    name,
                    parentDir,
                    relativeDir: relativeFrom(targetRoot, parentDir),
                    extension: extOf(name),
                    sizeBytes: img.sizeBytes,
                    modifiedMs: img.modifiedMs,
                    width: img.width,
                    height: img.height,
                  };
                });

              return {
                rootPath: targetRoot,
                rootName: basename(targetRoot),
                tree: buildTree(targetRoot, targetRoot),
                images: list,
                skippedEntries: 0,
              };
            }
            case 'copy_images':
            case 'move_images': {
              const isMove = cmd === 'move_images';
              const sources = (args.sourcePaths as string[]) ?? [];
              const targetDir = String(args.targetDir ?? '');
              const strategy = (args.conflictStrategy as 'autoRename' | 'overwrite' | 'skip') ?? 'autoRename';
              ensureFolderAncestors(targetDir);

              let succeeded = 0;
              let skipped = 0;
              let failed = 0;
              const items = [];

              for (const src of sources) {
                const entry = imageMap.get(src);
                if (!entry) {
                  failed += 1;
                  items.push({
                    sourcePath: src,
                    targetPath: null,
                    status: 'failed',
                    error: '來源圖片不存在',
                  });
                  continue;
                }
                const dest = resolveTarget(src, targetDir, strategy);
                if (!dest) {
                  skipped += 1;
                  items.push({
                    sourcePath: src,
                    targetPath: null,
                    status: 'skipped',
                    error: null,
                  });
                  continue;
                }
                imageMap.set(dest, { ...entry, path: dest });
                if (isMove) {
                  imageMap.delete(src);
                }
                succeeded += 1;
                items.push({
                  sourcePath: src,
                  targetPath: dest,
                  status: 'succeeded',
                  error: null,
                });
              }

              return { succeeded, skipped, failed, items };
            }
            case 'delete_images': {
              const paths = (args.paths as string[]) ?? [];
              let succeeded = 0;
              let failed = 0;
              const items = [];
              for (const p of paths) {
                if (imageMap.delete(p)) {
                  succeeded += 1;
                  items.push({
                    sourcePath: p,
                    targetPath: null,
                    status: 'succeeded',
                    error: null,
                  });
                } else {
                  failed += 1;
                  items.push({
                    sourcePath: p,
                    targetPath: null,
                    status: 'failed',
                    error: '找不到目標檔案',
                  });
                }
              }
              return { succeeded, skipped: 0, failed, items };
            }
            case 'rename_image': {
              const src = String(args.sourcePath ?? '');
              const newName = String(args.newName ?? '').trim();
              const entry = imageMap.get(src);
              if (!entry) {
                throw { code: 'NotFound', message: '找不到目標檔案' };
              }
              if (!newName || newName.includes('/') || newName.includes('..')) {
                throw { code: 'InvalidPath', message: '名稱不合法' };
              }
              const dest = `${dirname(src)}/${newName}`;
              if (dest !== src && imageMap.has(dest)) {
                throw { code: 'AlreadyExists', message: '同名檔案已存在' };
              }
              imageMap.delete(src);
              imageMap.set(dest, { ...entry, path: dest });
              return dest;
            }
            case 'create_subfolder': {
              const parentDir = String(args.parentDir ?? '');
              const folderName = String(args.folderName ?? '').trim();
              const newPath = `${parentDir}/${folderName}`;
              if (folderSet.has(newPath)) {
                throw { code: 'AlreadyExists', message: '資料夾已存在' };
              }
              folderSet.add(newPath);
              return {
                path: newPath,
                name: folderName,
                relativePath: folderName,
                directImageCount: 0,
                totalImageCount: 0,
                children: [],
              };
            }
            case 'clear_thumbnail_cache': {
              return 0;
            }
            default:
              throw new Error(`未模擬的 Tauri 指令：${cmd}`);
          }
        },
      };
    },
    { rootPath, folders, images, dialogResults },
  );
}
