"""Run the STL Rebuild plugin on STL files with a SolidCraft CLI, outside the app.

    python -I tools/rebuild.py FILE.stl [FILE.stl ...] [--tolerance 0.05] [--units mm] [--out out/runs]

For each file it installs dist/stl-rebuild-<version>.zip (build it with ./build.sh --zip) into a
scratch plugins folder, approving the `file` group and the file's own folder as the `stl` grant,
then runs `rebuild` and writes <out>/<name>.sc (the rebuilt design) and <out>/<name>.json (the
reply: features, volume and deviation check).
"""

import argparse
import json
import os
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
DEFAULT_CLI = os.path.join(
    ROOT, "..", "solidcraft-0.52.0", "app", "solidcraft-0.52.0-windows-x64-portable", "solidcraft-cli.exe"
)


def cli(args, plugins):
    exe = os.environ.get("SOLIDCRAFT_CLI", DEFAULT_CLI)
    cmd = [exe, "--plugins-dir", plugins, "--keep-plugin-approvals", *args]
    done = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8")
    if done.returncode != 0:
        raise RuntimeError(f"{' '.join(args[:2])} failed:\n{done.stderr.strip() or done.stdout.strip()}")
    return done.stdout


def install(zip_path, stl_dir, plugins):
    review = json.loads(cli(["exec", "plugin.install", json.dumps({"path": zip_path, "dry_run": True})], plugins))
    approve = {"command_groups": ["file"], "folders": [{"name": "stl", "path": stl_dir, "read": True, "write": False}]}
    params = {
        "path": zip_path,
        "approval": review["approval"],
        "archive": review["archive"],
        "replace": True,
        "approve": approve,
    }
    cli(["exec", "plugin.install", json.dumps(params)], plugins)
    return review["approval"]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("files", nargs="+")
    ap.add_argument("--tolerance", type=float, default=0.05)
    ap.add_argument("--units", default="mm")
    ap.add_argument("--no-rounds", action="store_true")
    ap.add_argument("--out", default=os.path.join(ROOT, "out", "runs"))
    a = ap.parse_args()

    version = json.load(open(os.path.join(ROOT, "stl-rebuild", "plugin.json"), encoding="utf-8"))["version"]
    zip_path = os.path.join(ROOT, "dist", f"stl-rebuild-{version}.zip")
    if not os.path.exists(zip_path):
        sys.exit(f"{zip_path} is missing: run ./build.sh --zip first")
    os.makedirs(a.out, exist_ok=True)
    plugins = os.path.join(a.out, "plugins")
    failed = 0
    for f in a.files:
        f = os.path.abspath(f)
        name = os.path.splitext(os.path.basename(f))[0]
        approval = install(zip_path, os.path.dirname(f), plugins)
        run = {
            "path": os.path.join(plugins, "stl-rebuild"),
            "approval": approval,
            "entry": "rebuild",
            "params": {"file": os.path.basename(f), "tolerance": a.tolerance, "units": a.units, "folder": os.path.dirname(f), "round_edges": not a.no_rounds},
        }
        script = os.path.join(a.out, f"{name}.script.json")
        with open(script, "w", encoding="utf-8") as s:
            json.dump({"commands": [{"command": "plugin.run", "params": run}]}, s)
        reply_path = os.path.join(a.out, f"{name}.json")
        start = time.time()
        try:
            cli(["run", script, "--results", "--quiet", "--json-out", reply_path, "--save", os.path.join(a.out, f"{name}.sc")], plugins)
            reply = json.load(open(reply_path, encoding="utf-8"))
            result = reply[0].get("result", reply[0]) if isinstance(reply, list) else reply
            with open(reply_path, "w", encoding="utf-8") as r:
                json.dump(result, r, indent=1)
            check = result.get("check", {})
            dev = check.get("deviation", {})
            vol = check.get("volume_mm3", {})
            kinds = {}
            for f in result.get("features", []):
                kinds[f.get("kind", "extrude")] = kinds.get(f.get("kind", "extrude"), 0) + 1
            flex = result.get("flex_test") or {}
            flex_bad = [r["name"] for r in flex.get("results", []) if not r.get("ok")]
            print(
                f"{name}: {result.get('verdict')}; {result.get('mode')}: "
                + ", ".join(f"{v} {k}" for k, v in kinds.items())
                + f"; volume {vol.get('difference_percent', float('nan')):+.4f}%; "
                f"stl->rebuilt {dev.get('stl_to_rebuilt', {}).get('max_mm', float('nan')):.4f} mm, "
                f"rebuilt->stl {dev.get('rebuilt_to_stl', {}).get('max_mm', float('nan')):.4f} mm; "
                + (f"flex {len(flex.get('results', [])) - len(flex_bad)}/{len(flex.get('results', []))} ok; " if flex else "")
                + (f"fallback: {result.get('fallback_reason')}; " if result.get("fallback_reason") else "")
                + f"{time.time() - start:.1f} s"
            )
        except RuntimeError as e:
            failed += 1
            print(f"{name}: FAILED {str(e).splitlines()[-1]}")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
