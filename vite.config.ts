import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";

export default defineConfig({
  publicDir: false,
  // `@common/…`: mã dùng chung cho mọi context, cùng tên trong `saola dist` và tsconfig.json
  resolve: { alias: { "@common": fileURLToPath(new URL("./resources/saola/_common", import.meta.url)) } },
  build: {
    outDir: "public/build",
    lib: {
      entry: "resources/js/web.ts",
      formats: ["es"],
      fileName: () => "todo.js",
    },
  },
});
