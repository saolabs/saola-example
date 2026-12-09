import { defineConfig } from "vite";

export default defineConfig({
  publicDir: false,
  build: {
    outDir: "public/build",
    lib: {
      entry: "resources/js/web.ts",
      formats: ["es"],
      fileName: () => "todo.js",
    },
  },
});
