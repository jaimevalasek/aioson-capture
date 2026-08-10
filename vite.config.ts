import { defineConfig } from "vitest/config";

const FALLBACK_PORT = 1420;

function runtimePort(rawPort: string | undefined): number {
  if (rawPort === undefined) {
    return FALLBACK_PORT;
  }

  const parsed = Number.parseInt(rawPort, 10);
  return Number.isInteger(parsed) && parsed > 0 && parsed <= 65_535
    ? parsed
    : FALLBACK_PORT;
}

const port = runtimePort(process.env.PORT);

export default defineConfig({
  clearScreen: false,
  server: {
    host: "127.0.0.1",
    port,
    strictPort: true,
    watch: {
      // O watcher morria com EBUSY ao vigiar artefatos que o cargo estava
      // reescrevendo. O frontend não depende de nada dentro de src-tauri.
      ignored: ["**/src-tauri/**"],
    },
  },
  preview: {
    host: "127.0.0.1",
    port,
    strictPort: true,
  },
  test: {
    environment: "node",
    include: ["src/**/*.test.ts"],
    restoreMocks: true,
  },
});
