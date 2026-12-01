#!/usr/bin/env python3
"""Shared macOS, Windows and Linux checks; run inside the platform build environment."""
import os
from pathlib import Path
import subprocess
import sys

os.chdir(Path(__file__).resolve().parent.parent)
# A failing step doesn't stop the rest: every step runs, then the failed ones are listed.
failed = []
def cargo(*args, env=None):
    if subprocess.run(["cargo", *args], env=env).returncode != 0:
        failed.append(" ".join(["cargo", *args]))

def has_metal_compiler():
    sdk = os.environ.get("SDKROOT") or "macosx"
    try:
        return all(
            subprocess.run(
                ["xcrun", "-sdk", sdk, "-f", tool],
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            ).returncode == 0
            for tool in ("metal", "metallib")
        )
    except OSError:
        return False

# Full Xcode supplies the offline Metal shader compiler; on CommandLineTools-only
# Macs, compile the same Metal shaders at runtime instead. CI stays strict.
runtime_shaders = sys.platform == "darwin" and not os.environ.get("CI") and not has_metal_compiler()
if runtime_shaders:
    print("Xcode metal compiler not found; using gpui_platform/runtime_shaders")
shader_args = ["--features", "gpui_platform/runtime_shaders"] if runtime_shaders else []
devtools_features = "devtools,gpui_platform/runtime_shaders" if runtime_shaders else "devtools"

cargo("test", "--release", "--workspace", "--locked", "--no-fail-fast", *shader_args)
# tools/vendor-sync is its own workspace (the patch series tool, vendor/PATCHES.md); a cold build takes seconds.
cargo("test", "--locked", "--manifest-path", "tools/vendor-sync/Cargo.toml", "--target-dir", "target/tools", "--no-fail-fast")
for library in ["shared-mock/library", "shared-mock/library-zh"]:
    cargo("test", "--release", "--locked", "--no-fail-fast", "-p", "fdl_core", "library_round_trips", "--", "--ignored",
          env={**os.environ, "FDL_ROUNDTRIP_DIR": str(Path(library).resolve())})
source = Path("shared-mock/guides/assets")
bundled = Path("shared-mock/library/.assets/guides")
for image in source.rglob("*"):
    if image.is_file() and not image.name.startswith("."):
        target = bundled / image.relative_to(source)
        if not target.is_file() or target.read_bytes() != image.read_bytes():
            failed.append(f"Bundled guide asset is stale: {target}")
cargo("clippy", "--release", "--workspace", "--locked", "--all-targets", *shader_args, "--", "-D", "warnings")
# The harness build (script driver compiled in) must stay clean too.
cargo("clippy", "--release", "--workspace", "--locked", "--all-targets", "--features", devtools_features, "--", "-D", "warnings")

if failed:
    print("\nFailed:\n" + "\n".join(f"  {f}" for f in failed), file=sys.stderr)
    sys.exit(1)
print("All checks passed")
