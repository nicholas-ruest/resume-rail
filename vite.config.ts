import { defineConfig } from "vitest/config";

export default defineConfig({
  base: "/resume-rail/",
  build: { target: "es2022", sourcemap: true },
  server: { strictPort: true, port: 5173 },
  test: { exclude: ["tests/e2e/**", "node_modules/**"] }
});

