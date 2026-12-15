import { defineConfig } from '@playwright/test'

declare const process: { env: Record<string, string | undefined> }

const baseURL = 'http://127.0.0.1:4198'

export default defineConfig({
  testDir: './tests',
  workers: 1,
  forbidOnly: !!process.env.CI,
  reporter: 'list',
  use: {
    baseURL,
    locale: 'pt-BR',
    launchOptions: { executablePath: process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH },
  },
  projects: [
    { name: 'desktop', use: { viewport: { width: 1140, height: 760 }, colorScheme: 'light' } },
    { name: 'minimum', use: { viewport: { width: 860, height: 600 }, colorScheme: 'dark' } },
  ],
  webServer: {
    command: 'node node_modules/vite/bin/vite.js --host 127.0.0.1 --port 4198 --strictPort',
    url: baseURL,
    reuseExistingServer: false,
  },
})
