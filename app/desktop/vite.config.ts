/// <reference types="vitest/config" />
import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// Tauri expects a fixed port in development and the built files in dist/.
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  build: { target: "es2022", outDir: "dist" },
  // 30 s: the 10,000-case generators can pass 5 s on a busy machine (found 2026-12-06 while the Rust suites ran)
  test: { include: ["tests/**/*.test.ts"], testTimeout: 30_000 },
});
