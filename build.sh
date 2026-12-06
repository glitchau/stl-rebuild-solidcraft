#!/usr/bin/env bash
# Build the STL Rebuild plugin package, check it and run its tests with a SolidCraft CLI.
#   ./build.sh            build, check, test
#   ./build.sh --no-test  build and check only
#   ./build.sh --zip      also write dist/stl-rebuild-<version>.zip
# SOLIDCRAFT_CLI picks the CLI (default: the 0.56.0 CLI next to this folder; decision 150).
set -euo pipefail
cd "$(dirname "$0")"
CLI="${SOLIDCRAFT_CLI:-../solidcraft-0.56.0/cli/solidcraft-cli-0.56.0-windows-x64/solidcraft-cli.exe}"

cargo test -p stlr-core --quiet
cargo test -p stlr-plugin --quiet
cargo clippy -p stlr-core --all-targets --quiet -- -D warnings
cargo clippy -p stlr-plugin --target wasm32-unknown-unknown --quiet -- -D warnings
cargo build -p stlr-plugin --release --target wasm32-unknown-unknown --quiet
wasm-tools component new target/wasm32-unknown-unknown/release/stlr_plugin.wasm -o stl-rebuild/stl-rebuild.wasm
"$CLI" plugin check stl-rebuild

if [[ " $* " != *" --no-test "* ]]; then
  "$CLI" plugin test stl-rebuild --require-cases --out out/plugin-test
fi
if [[ " $* " == *" --zip "* ]]; then
  version=$(python -I -c "import json; print(json.load(open('stl-rebuild/plugin.json'))['version'])")
  mkdir -p dist
  (cd stl-rebuild && python -I -c "
import zipfile, sys
with zipfile.ZipFile(sys.argv[1], 'w', zipfile.ZIP_DEFLATED) as z:
    for f in ('plugin.json', 'stl-rebuild.wasm'):
        z.write(f)
" "../dist/stl-rebuild-$version.zip")
  "$CLI" plugin check "dist/stl-rebuild-$version.zip"
fi
