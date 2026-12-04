import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";

// https://vitejs.dev/config/
export default defineConfig({
  plugins: [vue()],
  resolve: { alias: { events: "events/" } },

  // Tauri 期望固定端口,不要修改
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: {
      // 避免监听 Rust 目录触发前端重载
      ignored: ["**/src-tauri/**"],
    },
  },
});
