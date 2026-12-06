import { mount } from '@vue/test-utils';
import { describe, expect, it } from 'vitest';
import FolderTreeNode from '@/components/FolderTreeNode.vue';
import type { FolderNode } from '@/types/gallery';

const treeFixture: FolderNode = {
  path: '/root',
  name: 'root',
  relativePath: '',
  directImageCount: 1,
  totalImageCount: 4,
  children: [
    {
      path: '/root/trip',
      name: 'trip',
      relativePath: 'trip',
      directImageCount: 3,
      totalImageCount: 3,
      children: [],
    },
    {
      path: '/root/empty',
      name: 'empty',
      relativePath: 'empty',
      directImageCount: 0,
      totalImageCount: 0,
      children: [],
    },
  ],
};

describe('FolderTreeNode', () => {
  it('renders recursive tree nodes, switches count by recursive mode, and hides empty folders when toggled', () => {
    const wrapper = mount(FolderTreeNode, {
      props: {
        node: treeFixture,
        depth: 0,
        selectedPath: '/root',
        expandedPaths: new Set(['/root']),
        includeSubfolders: true,
        hideEmptyFolders: false,
      },
    });

    const nodes = wrapper.findAll('[data-testid="folder-node"]');
    expect(nodes).toHaveLength(3);
    expect(nodes[0]?.find('[data-testid="folder-node-count"]').text()).toBe('4');

    const wrapperHideEmpty = mount(FolderTreeNode, {
      props: {
        node: treeFixture,
        depth: 0,
        selectedPath: '/root',
        expandedPaths: new Set(['/root']),
        includeSubfolders: false,
        hideEmptyFolders: true,
      },
    });
    const visibleNodes = wrapperHideEmpty.findAll('[data-testid="folder-node"]');
    expect(visibleNodes).toHaveLength(2);
    expect(visibleNodes[0]?.find('[data-testid="folder-node-count"]').text()).toBe('1');
  });

  it('emits dropImages with move by default and copy when altKey is held', async () => {
    const wrapper = mount(FolderTreeNode, {
      props: {
        node: treeFixture.children[0]!,
        depth: 1,
        selectedPath: '/root',
        expandedPaths: new Set(['/root']),
        includeSubfolders: true,
        hideEmptyFolders: false,
      },
    });

    const row = wrapper.find('[data-testid="folder-node"]');
    const payload = JSON.stringify(['/root/pic.png']);

    await row.trigger('drop', {
      altKey: false,
      dataTransfer: {
        getData: (type: string) =>
          type === 'application/x-neo-gallery-paths' ? payload : '',
      },
    });

    await row.trigger('drop', {
      altKey: true,
      dataTransfer: {
        getData: (type: string) =>
          type === 'application/x-neo-gallery-paths' ? payload : '',
      },
    });

    const emitted = wrapper.emitted('dropImages');
    expect(emitted).toHaveLength(2);
    expect(emitted?.[0]?.[0]).toEqual({
      action: 'move',
      paths: ['/root/pic.png'],
      targetDir: '/root/trip',
    });
    expect(emitted?.[1]?.[0]).toEqual({
      action: 'copy',
      paths: ['/root/pic.png'],
      targetDir: '/root/trip',
    });
  });
});
