import { mount } from '@vue/test-utils';
import { describe, expect, it, vi } from 'vitest';
import type { ImageEntry } from '@/types/gallery';

vi.mock('@/services/tauriBridge', () => ({
  buildImageUrl: (path: string, mode: string) => `gallery://localhost${path}?mode=${mode}`,
}));

import ImageGridCard from '@/components/ImageGridCard.vue';

const sampleImage: ImageEntry = {
  path: '/photos/2026/Tokyo/sky.png',
  name: 'sky.png',
  parentDir: '/photos/2026/Tokyo',
  relativeDir: '2026/Tokyo',
  extension: 'png',
  sizeBytes: 2048,
  modifiedMs: 123456,
  width: 1920,
  height: 1080,
};

describe('ImageGridCard', () => {
  it('renders thumbnail URL, subfolder badge, metadata, and emits management actions', async () => {
    const wrapper = mount(ImageGridCard, {
      props: {
        image: sampleImage,
        selected: true,
        showSubfolderBadge: true,
      },
    });

    const img = wrapper.find('img');
    expect(img.attributes('src')).toContain('mode=thumb');
    expect(wrapper.text()).toContain('sky.png');
    expect(wrapper.text()).toContain('2026/Tokyo');
    expect(wrapper.text()).toContain('1920×1080');
    expect(wrapper.find('[data-testid="image-card"]').classes()).toContain('image-card-selected');

    await wrapper.find('[aria-label="複製"]').trigger('click');
    await wrapper.find('[aria-label="搬移"]').trigger('click');
    await wrapper.find('[aria-label="重新命名"]').trigger('click');
    await wrapper.find('[aria-label="刪除"]').trigger('click');
    await wrapper.find('[data-testid="image-card"]').trigger('dblclick');

    expect(wrapper.emitted('copy')).toHaveLength(1);
    expect(wrapper.emitted('move')).toHaveLength(1);
    expect(wrapper.emitted('rename')).toHaveLength(1);
    expect(wrapper.emitted('deleteItem')).toHaveLength(1);
    expect(wrapper.emitted('openLightbox')).toHaveLength(1);
  });
});
