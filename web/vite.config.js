import adapter from "@sveltejs/adapter-static";
import { sveltekit } from "@sveltejs/kit/vite";
import { vitePreprocess } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vitest/config";

export default defineConfig({
  ...(process.env.VITEST ? { resolve: { conditions: ["browser"] } } : {}),
  plugins: [sveltekit({ adapter: adapter(), preprocess: vitePreprocess() })],
  server: {
    proxy: {
      "/api": "http://localhost:8080",
      "/mcp": "http://localhost:8080",
    },
  },
  test: {
    environment: "happy-dom",
    include: ["test/**/*.spec.js"],
  },
});
