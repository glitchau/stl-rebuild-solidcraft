#!/usr/bin/env bash
# Build the STL Rebuild plugin package, check it and run its tests with a SolidCraft CLI.
#   ./build.sh            build, check, test
#   ./build.sh --no-test  build and check only
#   ./build.sh --no-cli   everything that needs no SolidCraft: the unit tests, clippy and the WASM
#                         component (what GitHub runs on every pull request, issue #123)
#   ./build.sh --zip      also write dist/stl-rebuild-<version>.zip
# SOLIDCRAFT_CLI picks the CLI (default: the 0.69.1 CLI next to this folder; decisions 158, 214 and 98-p1.1).
set -euo pipefail
cd "$(dirname "$0")"
CLI="${SOLIDCRAFT_CLI:-../solidcraft-0.69.1/cli/solidcraft-cli-0.69.1-windows-x64/solidcraft-cli.exe}"
# The plugin asks for more fuel than SolidCraft allows by default (tools/plugin-limits.json).
CLI_LIMITS=(--plugin-limits tools/plugin-limits.json)

python -I tools/tests/test_long_dims.py
cargo test -p stlr-core --quiet
cargo test -p stlr-plugin --quiet
cargo clippy -p stlr-core --all-targets --quiet -- -D warnings
cargo clippy -p stlr-plugin --target wasm32-unknown-unknown --quiet -- -D warnings
cargo build -p stlr-plugin --release --target wasm32-unknown-unknown --quiet
wasm-tools component new target/wasm32-unknown-unknown/release/stlr_plugin.wasm -o stl-rebuild/stl-rebuild.wasm
if [[ " $* " == *" --no-cli "* ]]; then
  exit 0
fi
"$CLI" "${CLI_LIMITS[@]}" plugin check stl-rebuild

if [[ " $* " != *" --no-test "* ]]; then
  "$CLI" "${CLI_LIMITS[@]}" plugin test stl-rebuild --require-cases --out out/plugin-test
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
  "$CLI" "${CLI_LIMITS[@]}" plugin check "dist/stl-rebuild-$version.zip"
fi
