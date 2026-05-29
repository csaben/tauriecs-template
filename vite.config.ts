import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// Tauri expects a fixed port and does not want Vite to clear the screen,
// so backend (cargo) errors stay visible during `tauri dev`.
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: {
      // src-tauri is compiled by cargo; no need for Vite to watch it.
      ignored: ["**/src-tauri/**"],
    },
  },
});
