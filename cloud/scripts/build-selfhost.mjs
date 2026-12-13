// Builds cloud/selfhost/worker.js, the self-hosted server as one module
// (docs/design/cloud-self-host.md §3): what the Deploy to Cloudflare button
// and `wrangler deploy` in cloud/selfhost upload as it is, and what the app's
// deployer carries inside it (crates/core/src/remote/cloud/deploy.rs).
// Kept in git so a deploy needs no build; `--check` (npm test) fails when it
// no longer matches the source.
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const check = process.argv.includes("--check");
execFileSync("node", [join(root, "scripts/gen-migrations.mjs"), ...(check ? ["--check"] : [])], { stdio: "inherit" });
const out = mkdtempSync(join(tmpdir(), "quiet-selfhost-"));
try {
  execFileSync(join(root, "node_modules/.bin/wrangler"), ["deploy", "--dry-run", "--outdir", out, "-c", "api/wrangler.selfhost.jsonc"], { cwd: root, stdio: "pipe", env: { ...process.env, WRANGLER_SEND_METRICS: "false" } });
  const js = "// Quiet's self-hosted sync server, built by cloud/scripts/build-selfhost.mjs from cloud/api; don't edit.\n// Source: https://github.com/s1dashu/quiet-md/tree/main/cloud — docs/design/cloud-self-host.md\n" + readFileSync(join(out, "index.js"), "utf8");
  const file = join(root, "selfhost/worker.js");
  if (check) {
    let had = "";
    try { had = readFileSync(file, "utf8"); } catch { /* missing */ }
    if (had !== js) { console.error("cloud/selfhost/worker.js is out of date: npm run build:selfhost"); process.exit(1); }
  } else writeFileSync(file, js);
} finally { rmSync(out, { recursive: true, force: true }); }
