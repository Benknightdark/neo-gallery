import { expect, test } from '@playwright/test';
import { installMockTauri } from './fixtures/mockTauriHarness';

test.describe('Neo Gallery E2E Flows', () => {
  test.beforeEach(async ({ page }) => {
    await installMockTauri(page);
    await page.goto('/');
  });

  test('opens directory, renders root path & recursive subtree in sidebar, and loads recursive images', async ({
    page,
  }) => {
    await page.getByTestId('open-folder-btn').click();

    await expect(page.getByTestId('sidebar-root-path')).toHaveText('/Users/demo/Pictures');

    // Sidebar 子樹應呈現根目錄及 2026 / Tokyo / Archive / EmptyAlbum
    const folderNodes = page.getByTestId('folder-node');
    await expect(folderNodes).toHaveCount(5);
    await expect(
      page.locator('[data-folder-path="/Users/demo/Pictures"] [data-testid="folder-node-count"]'),
    ).toHaveText('4');

    // 主畫面預設遞迴載入全部 4 張圖片並實際渲染
    const cards = page.getByTestId('image-card');
    await expect(cards).toHaveCount(4);

    const firstImg = cards.first().locator('img');
    await expect(firstImg).toBeVisible();
    await expect
      .poll(async () =>
        firstImg.evaluate((el: HTMLImageElement) => el.complete && el.naturalWidth > 0),
      )
      .toBe(true);
  });

  test('filters by sidebar subfolder, recursive toggle, hide-empty toggle, and search/sort', async ({
    page,
  }) => {
    await page.getByTestId('open-folder-btn').click();
    await expect(page.getByTestId('image-card')).toHaveCount(4);

    // 點選 2026（含遞迴 Tokyo，共 3 張）
    await page.locator('[data-folder-path="/Users/demo/Pictures/2026"]').click();
    await expect(page.getByTestId('image-card')).toHaveCount(3);
    await expect(page.getByTestId('breadcrumb')).toContainText('2026');

    // 關閉遞迴開關，僅顯示 2026 直屬圖片 (kyoto.jpg)
    await page.getByTestId('recursive-toggle').click();
    await expect(page.getByTestId('image-card')).toHaveCount(1);
    await expect(page.getByTestId('image-card').first()).toContainText('kyoto.jpg');

    // 重新開啟遞迴並切換隱藏空資料夾（EmptyAlbum 應被隱藏）
    await page.getByTestId('recursive-toggle').click();
    await page.getByTestId('hide-empty-toggle').click();
    await expect(page.locator('[data-folder-path="/Users/demo/Pictures/Archive/EmptyAlbum"]')).toHaveCount(0);

    // 回到根目錄搜尋 shibuya
    await page.locator('[data-folder-path="/Users/demo/Pictures"]').click();
    await page.getByTestId('search-input').fill('shibuya');
    await expect(page.getByTestId('image-card')).toHaveCount(1);
    await expect(page.getByTestId('image-card').first()).toContainText('shibuya.webp');
  });

  test('supports multi-select copy, move modal, and drag-and-drop to sidebar folder', async ({
    page,
  }) => {
    await page.getByTestId('open-folder-btn').click();
    await expect(page.getByTestId('image-card')).toHaveCount(4);

    // 單選 + 複選兩張圖片
    const coverCard = page.locator('[data-image-path="/Users/demo/Pictures/cover.png"]');
    const kyotoCard = page.locator('[data-image-path="/Users/demo/Pictures/2026/kyoto.jpg"]');
    await coverCard.click();
    await kyotoCard.click({ modifiers: [process.platform === 'darwin' ? 'Meta' : 'Control'] });

    await expect(page.getByTestId('batch-action-bar')).toContainText('已選 2 張');

    // 複製到 Archive
    await page.getByTestId('batch-copy-btn').click();
    await expect(page.getByTestId('transfer-modal')).toBeVisible();
    await page
      .locator('[data-testid="transfer-folder-option"][data-folder-path="/Users/demo/Pictures/Archive"]')
      .click();
    await page.getByTestId('transfer-confirm-btn').click();

    await expect(page.getByTestId('toast-item').first()).toContainText('複製圖片完成');
    await expect(
      page.locator('[data-folder-path="/Users/demo/Pictures/Archive"] [data-testid="folder-node-count"]'),
    ).toHaveText('2');
    await expect(page.getByTestId('image-card')).toHaveCount(6);

    // 拖曳 tower.png 至 Sidebar 的 Archive 資料夾進行搬移
    const towerCard = page.locator('[data-image-path="/Users/demo/Pictures/2026/Tokyo/tower.png"]');
    const archiveNode = page.locator('[data-folder-path="/Users/demo/Pictures/Archive"]');
    await towerCard.dragTo(archiveNode);

    await expect(
      page.locator('[data-folder-path="/Users/demo/Pictures/Archive"] [data-testid="folder-node-count"]'),
    ).toHaveText('3');
    await expect(
      page.locator('[data-folder-path="/Users/demo/Pictures/2026/Tokyo"] [data-testid="folder-node-count"]'),
    ).toHaveText('1');
  });

  test('supports creating subfolder, renaming image, and deleting to trash', async ({ page }) => {
    await page.getByTestId('open-folder-btn').click();

    // 在根目錄建立新子資料夾 Favorites
    await page.getByTestId('new-folder-btn').click();
    await expect(page.getByTestId('create-folder-modal')).toBeVisible();
    await page.getByTestId('create-folder-input').fill('Favorites');
    await page.getByTestId('create-folder-confirm-btn').click();
    await expect(
      page.locator('[data-folder-path="/Users/demo/Pictures/Favorites"]'),
    ).toBeVisible();

    // 切回根目錄並重新命名 cover.png -> hero-cover.png
    await page.locator('[data-folder-path="/Users/demo/Pictures"]').click();
    await page.locator('[data-image-path="/Users/demo/Pictures/cover.png"]').click();
    await page.getByTestId('batch-rename-btn').click();
    await expect(page.getByTestId('rename-modal')).toBeVisible();
    await page.getByTestId('rename-input').fill('hero-cover.png');
    await page.getByTestId('rename-confirm-btn').click();

    await expect(
      page.locator('[data-image-path="/Users/demo/Pictures/hero-cover.png"]'),
    ).toBeVisible();

    // 刪除 hero-cover.png（預設移至垃圾桶）
    await page.locator('[data-image-path="/Users/demo/Pictures/hero-cover.png"]').click();
    await page.getByTestId('batch-delete-btn').click();
    await expect(page.getByTestId('delete-modal')).toBeVisible();
    await page.getByTestId('delete-confirm-btn').click();

    await expect(
      page.locator('[data-image-path="/Users/demo/Pictures/hero-cover.png"]'),
    ).toHaveCount(0);
    await expect(page.getByTestId('image-card')).toHaveCount(3);
  });

  test('opens lightbox on double click, navigates with keyboard, and closes with Escape', async ({
    page,
  }) => {
    await page.getByTestId('open-folder-btn').click();

    const firstCard = page.getByTestId('image-card').first();
    const firstName = await firstCard.locator('.card-filename').textContent();
    await firstCard.dblclick();

    await expect(page.getByTestId('lightbox')).toBeVisible();
    await expect(page.getByTestId('lightbox-filename')).toHaveText(firstName ?? '');

    const lbImg = page.getByTestId('lightbox-image');
    await expect
      .poll(async () =>
        lbImg.evaluate((el: HTMLImageElement) => el.complete && el.naturalWidth > 0),
      )
      .toBe(true);

    // 按右鍵切換至下一張
    await page.keyboard.press('ArrowRight');
    await expect(page.getByTestId('lightbox-filename')).not.toHaveText(firstName ?? '');

    // 按 Escape 關閉 Lightbox
    await page.keyboard.press('Escape');
    await expect(page.getByTestId('lightbox')).toHaveCount(0);
  });
});
