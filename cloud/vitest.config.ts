import { cloudflareTest, readD1Migrations } from "@cloudflare/vitest-pool-workers";
import { defineConfig } from "vitest/config";

// Two Workers: Quiet's service (api/wrangler.jsonc, env dev) and a self-hosted server
// (api/wrangler.selfhost.jsonc), which migrates its D1 itself and so gets no setup file.
export default defineConfig({
  test: {
    testTimeout: 60_000,
    projects: [
      {
        plugins: [cloudflareTest(async () => ({
          wrangler: { configPath: "./api/wrangler.jsonc", environment: "dev" },
          miniflare: { bindings: { TEST_MIGRATIONS: await readD1Migrations("./migrations") } },
        }))],
        test: { name: "service", include: ["test/**/*.test.ts"], exclude: ["test/selfhost*.test.ts"], setupFiles: ["./test/setup.ts"], testTimeout: 60_000 },
      },
      {
        plugins: [cloudflareTest(async () => ({ wrangler: { configPath: "./api/wrangler.selfhost.jsonc" } }))],
        test: { name: "selfhost", include: ["test/selfhost*.test.ts"], testTimeout: 60_000 },
      },
    ],
  },
});
