import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: { port: 1420, strictPort: true, watch: { ignored: ["**/src-tauri/**", "**/win-input/**"] } },
  // the content security policy blocks data: sounds and fonts
  build: { target: "chrome123", assetsInlineLimit: 0, rollupOptions: { input: ["index.html", "pill.html"] } },
});
