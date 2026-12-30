"""Run the STL Rebuild plugin on STL files with a SolidCraft CLI, outside the app.

    python -I tools/rebuild.py FILE.stl [FILE.stl ...] [--tolerance 0.05] [--units mm] [--out out/runs]
    python -I tools/rebuild.py FILE.stl --analyse          (print the candidates; changes nothing)
    python -I tools/rebuild.py FILE.stl --recipe R.json    (build exactly that recipe)

For each file it installs dist/stl-rebuild-<version>.zip (build it with ./build.sh --zip) into a
scratch plugins folder, approving the `file` group and the file's own folder as the `stl` grant,
then runs `rebuild` and writes <out>/<name>.sc (the rebuilt design) and <out>/<name>.json (the
reply: features, volume and deviation check).

Sketches are always constrained: the unconstrained retry, a workaround for a SolidCraft bug
(tangency-labs/solidcraft#22139), was removed by decision 221.
"""

import argparse
import hashlib
import json
import os
import shutil
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
sys.path.insert(0, HERE)
from bodies import one_reply  # noqa: E402

DEFAULT_CLI = os.path.join(
    ROOT, "..", "solidcraft-0.77.0", "cli", "solidcraft-cli-0.77.0-windows-x64", "solidcraft-cli.exe"
)


def cli(args, plugins):
    exe = os.environ.get("SOLIDCRAFT_CLI", DEFAULT_CLI)
    cmd = [exe, "--plugins-dir", plugins, "--keep-plugin-approvals", *args]
    # The plugin asks for 3e11 fuel, over SolidCraft's default "Max plugin fuel" (1e11), so the CLI
    # gets tools/plugin-limits.json; STLR_PLUGIN_LIMITS names another file (a fuel survey).
    limits = os.environ.get("STLR_PLUGIN_LIMITS") or os.path.join(ROOT, "tools", "plugin-limits.json")
    cmd[1:1] = ["--plugin-limits", limits]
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


def precompile(zip_path):
    """Fill SolidCraft's cache with the plugin's fast code, and use that cache from here on.

    SolidCraft runs a plugin's first call on code from a quick compiler and makes the fast code only
    after it. A CLI run is one call, so without the cache every run is on the slow code (issue #420).
    The cache is out/plugin-code, never the user's own. It is filled once for each package and CLI.
    Returns what the runs will use, as a line to print; a failure is said and stops nothing.
    """
    cache = os.path.join(ROOT, "out", "plugin-code")
    exe = os.environ.get("SOLIDCRAFT_CLI", DEFAULT_CLI)
    before = os.environ.get("LOCALAPPDATA")
    try:
        with open(zip_path, "rb") as f:
            key = hashlib.sha256(f.read() + os.path.abspath(exe).encode()).hexdigest()[:16]
        os.makedirs(cache, exist_ok=True)
        os.environ["LOCALAPPDATA"] = cache
        done = os.path.join(cache, f"{key}.done")
        if not os.path.exists(done):
            plugins = os.path.join(cache, f"plugins-{key}-{os.getpid()}")
            install(zip_path, cache, plugins)
            cli(["plugin", "precompile", "stl-rebuild"], plugins)
            shutil.rmtree(plugins, ignore_errors=True)
            open(done, "w").close()
        return "plugin code: optimised (precompiled)"
    except (OSError, RuntimeError, ValueError, KeyError) as e:
        if before is None:
            os.environ.pop("LOCALAPPDATA", None)
        else:
            os.environ["LOCALAPPDATA"] = before
        return f"plugin code: quick, so slower: it could not be precompiled ({(str(e).splitlines() or ['?'])[-1]})"


def memory_peak(reply):
    """The most memory the plugin held in the run of `reply`, in MiB, or None where it isn't said."""
    peak = (reply.get("usage") or {}).get("memory_peak_bytes") if isinstance(reply, dict) else None
    return round(peak / 2**20, 1) if peak else None


def is_older(zip_path, wasm):
    """Whether the package was made before the plugin was last built: it holds an older plugin."""
    return os.path.exists(wasm) and os.path.getmtime(zip_path) < os.path.getmtime(wasm)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("files", nargs="+")
    ap.add_argument("--tolerance", type=float, default=0.05)
    ap.add_argument("--units", default="mm")
    ap.add_argument("--no-rounds", action="store_true")
    ap.add_argument("--out", default=os.path.join(ROOT, "out", "runs"))
    ap.add_argument("--analyse", action="store_true", help="run analyse and print its candidates")
    ap.add_argument("--read", action="store_true", help="read the STL in one run and build what was read in a second")
    ap.add_argument("--recipe", help="a recipe JSON file to build with the build entry (old slice routes only)")
    ap.add_argument("--program", help="a Program JSON file (stl-rebuild.program/1) to build with the build entry")
    ap.add_argument("--legacy", action="store_true", help="the retired slice-based routes (legacy_routes: true)")
    ap.add_argument("--choices", default="", help="the id of the design to build, when an earlier reply's choices offered two")
    ap.add_argument("--open", action="store_true", help="open the STL in SolidCraft and run rebuild-mesh on it, as the ribbon button does")
    ap.add_argument("--plugins", help="the scratch plugins folder (default: <out>/plugins); runs side by side each need their own")
    a = ap.parse_args()
    recipe = json.load(open(a.recipe, encoding="utf-8")) if a.recipe else None
    program = json.load(open(a.program, encoding="utf-8")) if a.program else None

    version = json.load(open(os.path.join(ROOT, "stl-rebuild", "plugin.json"), encoding="utf-8"))["version"]
    # STLR_ZIP: a fixed copy of the plugin to install (golden/run.py takes one when it starts, so
    # the plugin can be rebuilt while a run is going).
    zip_path = os.environ.get("STLR_ZIP") or os.path.join(ROOT, "dist", f"stl-rebuild-{version}.zip")
    if not os.path.exists(zip_path):
        sys.exit(f"{zip_path} is missing: run ./build.sh --zip first")
    if "STLR_ZIP" not in os.environ and is_older(zip_path, os.path.join(ROOT, "stl-rebuild", "stl-rebuild.wasm")):
        sys.exit(f"{zip_path} is older than the built plugin: run ./build.sh --zip (and see that its tests pass)")
    print(precompile(zip_path), flush=True)
    os.makedirs(a.out, exist_ok=True)
    plugins = a.plugins or os.path.join(a.out, "plugins")
    failed = 0
    for f in a.files:
        f = os.path.abspath(f)
        name = os.path.splitext(os.path.basename(f))[0]
        approval = install(zip_path, os.path.dirname(f), plugins)
        params = {"file": os.path.basename(f), "tolerance": a.tolerance, "units": a.units, "folder": os.path.dirname(f)}
        if a.legacy or recipe is not None:
            params["legacy_routes"] = True
        run = {"path": os.path.join(plugins, "stl-rebuild"), "approval": approval, "entry": "rebuild", "params": params}
        if a.analyse:
            run["entry"] = "analyse"
            script = os.path.join(a.out, f"{name}.analyse.json")
            with open(script, "w", encoding="utf-8") as s:
                json.dump({"commands": [{"command": "plugin.run", "params": run}]}, s)
            reply_path = os.path.join(a.out, f"{name}.analysis.json")
            cli(["run", script, "--results", "--quiet", "--json-out", reply_path], plugins)
            reply = json.load(open(reply_path, encoding="utf-8"))
            result = reply[0].get("result", reply[0]) if isinstance(reply, list) else reply
            json.dump(result, open(reply_path, "w", encoding="utf-8"), indent=1)
            if a.legacy:
                for c in result.get("candidates", []):
                    mark = "*" if c.get("plugin_choice") else " "
                    print(f"{name}: {mark} {c['route']:<10} {c['direction']}  {c['surface_explained_percent']:.2f}%  {c['summary']}")
                continue
            prog = result.get("program") or {}
            print(f"{name}: {len(result.get('candidates', []))} candidates; proposed: "
                  + ", ".join(f.get("id", "?") for f in prog.get("features", []))
                  + f"; {len(result.get('gaps', []))} gap(s); {100 * (result.get('explained_share') or 0):.1f}% explained")
            continue
        if recipe is not None or program is not None:
            run["entry"] = "build"
            if program is not None:
                params["program"] = json.dumps(program)
        elif a.open:
            run["entry"] = "rebuild-mesh"
            run["params"] = params = {"tolerance": a.tolerance, "round_edges": not a.no_rounds}
        else:
            params["round_edges"] = not a.no_rounds
        if a.choices and run["entry"] != "build":
            params["choices"] = a.choices
        script = os.path.join(a.out, f"{name}.script.json")
        reply_path = os.path.join(a.out, f"{name}.json")
        start = time.time()
        if a.read:
            with open(script, "w", encoding="utf-8") as s:
                json.dump({"commands": [{"command": "plugin.run", "params": {**run, "entry": "read", "params": {k: v for k, v in params.items() if k != "round_edges"}}}]}, s)
            cli(["run", script, "--results", "--quiet", "--json-out", reply_path], plugins)
            read = json.load(open(reply_path, encoding="utf-8"))
            read = read[-1] if isinstance(read, list) else read
            run["entry"] = "build"
            params["reading"] = read.get("result", read)["reading"]
            params.pop("round_edges", None)

        def attempt():
            with open(script, "w", encoding="utf-8") as s:
                steps = [{"command": "plugin.run", "params": run}]
                if a.open:
                    steps.insert(0, {"command": "doc.open", "params": {"path": f}})
                json.dump({"commands": steps}, s)
            cli(["run", script, "--results", "--quiet", "--json-out", reply_path, "--save", os.path.join(a.out, f"{name}.sc")], plugins)

        try:
            attempt()
            reply = json.load(open(reply_path, encoding="utf-8"))
            reply = reply[-1:] if isinstance(reply, list) else reply
            result = reply[0].get("result", reply[0]) if isinstance(reply, list) else reply
            # SolidCraft 0.55+ reports what a finished run used beside its limits (#26189).
            usage = reply[0].get("usage") if isinstance(reply, list) else None
            if usage:
                result["usage"] = usage  # kept with the reply, to calibrate the plugin's work budget
            with open(reply_path, "w", encoding="utf-8") as r:
                json.dump(result, r, indent=1)
            if result.get("trees"):
                print(f"{name}: {len(result['trees'])} bodies; the check below is of the one furthest off")
                result = one_reply(result)
            check = result.get("check") or {}
            dev = check.get("deviation", {})
            vol = check.get("volume_mm3", {})
            kinds = {}
            for f in result.get("features", []):
                kinds[f.get("kind", "extrude")] = kinds.get(f.get("kind", "extrude"), 0) + 1
            flex = result.get("flex_test") or {}
            flex_bad = [r["name"] for r in flex.get("results", []) if not r.get("ok")]
            print(
                f"{name}: {result.get('verdict')}; " + (f"design {result['design']}; " if result.get("design") else "") + f"{result.get('mode')}: "
                + ", ".join(f"{v} {k}" for k, v in kinds.items())
                + f"; volume {vol.get('difference_percent', float('nan')):+.4f}%; "
                f"stl->rebuilt {dev.get('stl_to_rebuilt', {}).get('max_mm', float('nan')):.4f} mm, "
                f"rebuilt->stl {dev.get('rebuilt_to_stl', {}).get('max_mm', float('nan')):.4f} mm; "
                + (f"flex {len(flex.get('results', [])) - len(flex_bad)}/{len(flex.get('results', []))} ok; " if flex else "")
                + (f"fallback: {result.get('fallback_reason')}; " if result.get("fallback_reason") else "")
                + f"{time.time() - start:.1f} s"
                + (f"; fuel {usage['fuel_consumed']:.3g} of {usage['fuel_limit']:.3g}" if usage and "fuel_consumed" in usage else "")
            )
            for r in flex.get("results", []):
                if r.get("moves"):
                    print(f"    {r['name']} also moves " + ", ".join(f"{m['feature']} by {m['mm']} mm" for m in r["moves"]))
            gaps = result.get("gaps") or []
            if gaps:
                print(f"    {len(gaps)} gap(s), {sum(g.get('area_mm2', 0) for g in gaps):.1f} mm2: "
                      + "; ".join(f"{g.get('area_mm2')} mm2 {'/'.join(g.get('surfaces') or [])} at {g.get('centre')}" + (f" ({g['why']})" if g.get("feature") else "") for g in gaps[:6]))
            # Check v2 (WP0.3): the share of the STL beyond tolerance, p95, and the largest
            # residual regions, so a reader sees where the rebuild is still off.
            s2r = dev.get("stl_to_rebuilt", {})
            if "p95_mm" in s2r:
                print(f"    beyond tolerance {100 * s2r.get('beyond_share', 0):.2f}% of STL vertices; "
                      f"p50/p95/p99 {s2r['p50_mm']:.4f}/{s2r['p95_mm']:.4f}/{s2r['p99_mm']:.4f} mm; "
                      f"{check.get('region_count', 0)} residual regions")
            area = check.get("beyond_area") or {}
            if area:
                print(f"    beyond tolerance {100 * area['share']:.2f}% of the STL's surface ({area['mm2']:.1f} of "
                      f"{area['stl_area_mm2']:.0f} mm2: {area['missing_mm2']:.1f} missing, {area['extra_mm2']:.1f} extra, "
                      f"{area['mixed_mm2']:.1f} mixed)")
            for r in check.get("regions", [])[:5]:
                print(f"    {r['kind']:<7} {r['area_mm2']:>9.2f} mm2, max {r['max_mm']:.3f} mm at {r['at']}, "
                      f"box {r['box']['min']}..{r['box']['max']}")
        except RuntimeError as e:
            failed += 1
            print(f"{name}: FAILED {str(e).splitlines()[-1]}")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
