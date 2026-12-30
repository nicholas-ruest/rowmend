import { defineConfig, devices } from '@playwright/test';

const external = process.env['ROWMEND_URL'];

export default defineConfig({
  testDir: 'e2e',
  fullyParallel: true,
  workers: 2,
  reporter: 'list',
  outputDir: 'test-results',
  use: { baseURL: external ?? 'http://127.0.0.1:4319/', trace: 'on' },
  projects: [
    { name: 'desktop', use: { ...devices['Desktop Chrome'], viewport: { width: 1440, height: 900 } } },
    { name: 'mobile', use: { ...devices['Pixel 7'] } },
  ],
  webServer: external ? undefined : { command: 'npx vite preview --host 127.0.0.1 --port 4319 --strictPort', url: 'http://127.0.0.1:4319/', reuseExistingServer: false },
});
