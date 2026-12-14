import { defineConfig } from "@playwright/test";

export default defineConfig({
  testDir: "tests/e2e",
  timeout: 30_000,
  use: {
    baseURL: "http://127.0.0.1:4173/resume-rail/",
    trace: "retain-on-failure"
  },
  webServer: {
    command: "npm run preview",
    url: "http://127.0.0.1:4173/resume-rail/",
    reuseExistingServer: false,
    timeout: 30_000
  },
  reporter: [["list"], ["html", { outputFolder: "evidence/playwright-report", open: "never" }]]
});

