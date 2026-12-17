import { svelte } from "@sveltejs/vite-plugin-svelte";
import { configDefaults, defineConfig } from "vitest/config";

export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  resolve: { alias: { "@shared": "/shared", "@": "/src" } },
  server: { port: 1420, strictPort: true, host: "127.0.0.1" },
  build: { target: "es2022", outDir: "dist" },
  test: { exclude: [...configDefaults.exclude, "browser-extension/**", "scripts/**"] },
});
