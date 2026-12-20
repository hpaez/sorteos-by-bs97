import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";

// Tauri serves the window from this dev server (`tauri dev`) or from `dist/` (release).
export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  // The Fluent files live in the repository's locales/, shared with the Rust side.
  server: { port: 1420, strictPort: true, fs: { allow: [".", "../locales"] } },
  build: { target: "es2022", outDir: "dist", emptyOutDir: true },
});
