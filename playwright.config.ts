import fs from 'node:fs';
import { defineConfig, devices } from '@playwright/test';

const macChromePath = '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome';
const useSystemMacChrome = !process.env.CI && fs.existsSync(macChromePath);

export default defineConfig({
  testDir: './e2e',
  fullyParallel: true,
  retries: process.env.CI ? 1 : 0,
  reporter: 'list',
  use: {
    baseURL: 'http://127.0.0.1:1421',
    trace: 'on-first-retry',
  },
  projects: [
    {
      name: useSystemMacChrome ? 'chrome' : 'chromium',
      use: {
        ...devices['Desktop Chrome'],
        ...(useSystemMacChrome ? { channel: 'chrome' } : {}),
      },
    },
  ],
  webServer: {
    command: 'bun run dev -- --host 127.0.0.1 --port 1421 --strictPort',
    url: 'http://127.0.0.1:1421',
    reuseExistingServer: !process.env.CI,
    timeout: 60000,
  },
});
