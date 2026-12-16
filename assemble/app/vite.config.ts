import { defineConfig, normalizePath } from "vite";
import react from "@vitejs/plugin-react";
import process from "node:process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { viteStaticCopy } from "vite-plugin-static-copy";

const host = process.env.TAURI_DEV_HOST;
const pyodideDir = dirname(fileURLToPath(import.meta.resolve("pyodide")));
const sqliteDir = join(
  dirname(fileURLToPath(import.meta.resolve("@sqlite.org/sqlite-wasm/package.json"))),
  "dist",
);
const copy = (source: string, dest: string, name: string) => ({
  src: normalizePath(source),
  dest,
  rename: { stripBase: true as const, name },
});

export default defineConfig(() => ({
  plugins: [
    react(),
    viteStaticCopy({
      targets: [
        copy(join(pyodideDir, "pyodide.mjs"), "runners/pyodide", "pyodide.mjs"),
        copy(join(pyodideDir, "pyodide.asm.mjs"), "runners/pyodide", "pyodide.asm.mjs"),
        copy(join(pyodideDir, "pyodide.asm.wasm"), "runners/pyodide", "pyodide.asm.wasm"),
        copy(join(pyodideDir, "python_stdlib.zip"), "runners/pyodide", "python_stdlib.zip"),
        copy(join(pyodideDir, "pyodide-lock.json"), "runners/pyodide", "pyodide-lock.json"),
        copy(join(sqliteDir, "index.mjs"), "runners/sqlite-wasm", "index.mjs"),
        copy(join(sqliteDir, "sqlite3.wasm"), "runners/sqlite-wasm", "sqlite3.wasm"),
        copy(
          join(sqliteDir, "sqlite3-opfs-async-proxy.js"),
          "runners/sqlite-wasm",
          "sqlite3-opfs-async-proxy.js",
        ),
      ],
    }),
  ],
  clearScreen: false,
  envPrefix: ["VITE_", "TAURI_"],
  optimizeDeps: {
    exclude: ["@assemble/runners", "pyodide", "@sqlite.org/sqlite-wasm"],
  },
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
}));
