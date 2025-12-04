import { defineConfig } from "vite";

export default defineConfig(async () => ({
  build: {
    outDir: "resource",
  },
  server: {
    proxy: {
      "/api": "http://127.0.0.1:8080",
    },
  },
}));
