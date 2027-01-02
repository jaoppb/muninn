import tailwindcss from "@tailwindcss/vite";
import { defineConfig } from "vitest/config";
import { splitCheck } from "./scripts/split/plugin.ts";

export default defineConfig({
  plugins: [tailwindcss(), splitCheck()],
  server: {
    // Headers pass through unchanged, so the server's origin check judges the real one: run it
    // with MUNINN_PUBLIC_URL=http://localhost:5173.
    proxy: { "/api": { target: "http://127.0.0.1:8080", changeOrigin: false } },
  },
  oxc: {
    jsx: { runtime: "automatic", importSource: "preact" },
  },
  test: {
    environment: "jsdom",
    setupFiles: ["tests/setup.ts"],
  },
});
