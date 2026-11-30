"""Run the golden parts through the plugin and compare each rebuild with the part it came from.

    python -I golden/run.py [part ...]      (default: every part in golden/parts.py)

Needs dist/stl-rebuild-<version>.zip (./build.sh --zip) and the compare example
(cargo build --release -p stlr-core --example compare). For each part, in golden/<part>/out:

1. part.json is built and saved as original.sc; it is exported as <part>.stl at SolidCraft's
   standard quality (what a user would export), and finely (chord 0.002 mm) for the comparison.
2. <part>.stl goes through tools/rebuild.py, the plugin's file route, as a user would run it.
3. The rebuilt body is measured and exported finely, and compared with the original:
   - geometry: how far each surface is from the other (stlr-core's compare example, sampled on
     the fine exports), volume, area and bounding box;
   - faces: plane, cylinder, cone and torus counts;
   - features: the kinds the part was made from against the kinds the plugin made;
   - dimensions: which of the design's dimensions come back as a parameter value.

Writes golden/results.json and golden/REPORT.md.
"""
import json
import os
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
sys.path.insert(0, HERE)
import parts as golden_parts  # noqa: E402

CLI = os.environ.get("SOLIDCRAFT_CLI", os.path.join(
    ROOT, "..", "solidcraft-0.52.0", "app", "solidcraft-0.52.0-windows-x64-portable", "solidcraft-cli.exe"))
COMPARE = os.path.join(ROOT, "target", "release", "examples", "compare.exe")
TOL = 0.05
FINE = 0.002


def cli(*args):
    done = subprocess.run([CLI, *args], capture_output=True, text=True, encoding="utf-8")
    if done.returncode != 0:
        raise RuntimeError(f"solidcraft-cli {' '.join(args[:2])}: {done.stderr.strip()[-800:]}")
    return done.stdout


def script(path, steps):
    with open(path, "w", encoding="utf-8") as f:
        json.dump({"commands": steps}, f)
    return path


def measure(design, out):
    cli("eval", design, "--quiet", "--json-out", out)
    with open(out, encoding="utf-8") as f:
        return {b["name"]: b for b in json.load(f)["bodies"]}


def faces(body):
    return {k: v for k, v in sorted(body.get("face_types", {}).items())}


def kinds(features):
    out = {}
    for f in features:
        k = f.get("kind", "extrude")
        out[k] = out.get(k, 0) + 1
    return out


def dims_found(dims, params):
    """Each design dimension and the rebuilt parameter holding that value, if one does."""
    found = {}
    for name, value in dims.items():
        hit = next((p for p in params if abs(p["value"] - value) <= 1e-3), None)
        found[name] = {"value": value, "parameter": hit["name"] if hit else None}
    return found


def run_part(name, spec):
    d = os.path.join(HERE, name)
    out = os.path.join(d, "out")
    os.makedirs(out, exist_ok=True)
    original = os.path.join(out, "original.sc")
    stl = os.path.join(out, f"{name}.stl")
    fine_a = os.path.join(out, "original-fine.stl")
    cli("run", os.path.join(d, "part.json"), "--quiet", "--save", original, "--out", stl)
    cli("run", "--in", original, "--quiet", "--chord", str(FINE), "--out", fine_a)
    orig = next(iter(measure(original, os.path.join(out, "original-measure.json")).values()))

    start = time.time()
    done = subprocess.run([sys.executable, "-I", os.path.join(ROOT, "tools", "rebuild.py"), stl, "--tolerance", str(TOL),
                           "--out", out], capture_output=True, text=True, encoding="utf-8")
    seconds = time.time() - start
    line = (done.stdout.strip().splitlines() or [""])[-1]
    result = {"part": name, "what": spec["what"], "stl_triangles": (os.path.getsize(stl) - 84) // 50,
              "original": {"volume_mm3": orig["volume_mm3"], "area_mm2": orig["area_mm2"], "bbox": orig["bbox"],
                           "faces": faces(orig), "features": spec["features"]},
              "plugin_summary": line, "seconds": round(seconds, 1)}
    reply_path = os.path.join(out, f"{name}.json")
    rebuilt_sc = os.path.join(out, f"{name}.sc")
    if done.returncode != 0 or "FAILED" in line or not os.path.exists(reply_path):
        result["status"] = "failed"
        result["error"] = line or done.stderr.strip()[-800:]
        return result
    with open(reply_path, encoding="utf-8") as f:
        reply = json.load(f)
    body = reply["body"]
    rebuilt = measure(rebuilt_sc, os.path.join(out, "rebuilt-measure.json"))[body]
    fine_b = os.path.join(out, "rebuilt-fine.stl")
    cli("run", script(os.path.join(out, "export.json"),
                      [{"command": "file.export_stl", "params": {"path": fine_b.replace("\\", "/"), "bodies": [body], "chord": FINE}}]),
        "--in", rebuilt_sc, "--quiet")
    cmp = json.loads(subprocess.run([COMPARE, fine_a, fine_b, str(TOL)], capture_output=True, text=True, check=True).stdout)
    params = reply.get("parameters", [])
    found = dims_found(spec["dims"], params)
    vol_pct = 100.0 * (rebuilt["volume_mm3"] - orig["volume_mm3"]) / orig["volume_mm3"]
    dev = max(cmp["a_to_b"]["max_mm"], cmp["b_to_a"]["max_mm"])
    bbox_err = max(abs(rebuilt["bbox"][k][i] - orig["bbox"][k][i]) for k in ("min", "max") for i in range(3))
    result.update({
        "status": "ok",
        "plugin_verdict": reply.get("verdict"),
        "mode": reply.get("mode"),
        "sketches": reply.get("sketches"),
        "rebuilt": {"volume_mm3": rebuilt["volume_mm3"], "area_mm2": rebuilt["area_mm2"], "bbox": rebuilt["bbox"],
                    "faces": faces(rebuilt), "features": kinds(reply.get("features", [])),
                    "feature_names": [f.get("feature") or f.get("kind", "?") for f in reply.get("features", [])],
                    "parameters": [{"name": p["name"], "value": p["value"]} for p in params]},
        "geometry": {"max_deviation_mm": dev, "original_to_rebuilt": cmp["a_to_b"], "rebuilt_to_original": cmp["b_to_a"],
                     "volume_difference_percent": vol_pct,
                     "area_difference_percent": 100.0 * (rebuilt["area_mm2"] - orig["area_mm2"]) / orig["area_mm2"],
                     "bbox_error_mm": bbox_err},
        "faces_match": faces(rebuilt) == faces(orig),
        "dimensions": found,
        "dimensions_found": sum(1 for v in found.values() if v["parameter"]),
        "flex_test": reply.get("flex_test"),
        "notes": reply.get("notes", []),
    })
    result["golden"] = "match" if dev <= TOL and abs(vol_pct) <= 0.1 else "differs"
    return result


def fmt_faces(f):
    return ", ".join(f"{v} {k}" for k, v in f.items()) or "-"


def report(results):
    lines = ["# Golden parts: rebuilt against the original", "",
             "Ten parts drawn in SolidCraft with named design dimensions (`golden/parts.py`), exported as STL at",
             "SolidCraft's standard quality, rebuilt by the plugin's file route at 0.05 mm, and compared with",
             f"the original solid. Deviation is measured both ways on fine exports (chord {FINE} mm), with",
             "stlr-core's own nearest-point search, apart from the plugin's check. **Match** means within",
             f"{TOL} mm everywhere and the volume within 0.1%. Made by `python -I golden/run.py`.", "",
             "| Part | Golden | Plugin's verdict | Max deviation | Volume | Faces same | Features (original → rebuilt) | Dimensions recovered | Time |",
             "|---|---|---|---|---|---|---|---|---|"]
    for r in results:
        if r["status"] != "ok":
            lines.append(f"| {r['part']} | **failed** | {r['error'][:120]} | | | | | | {r['seconds']} s |")
            continue
        g = r["geometry"]
        o, b = r["original"]["features"], r["rebuilt"]["features"]
        lines.append(
            f"| {r['part']} | {'**match**' if r['golden'] == 'match' else 'differs'} | {r['plugin_verdict']} | "
            f"{g['max_deviation_mm']:.4f} mm | {g['volume_difference_percent']:+.4f}% | {'yes' if r['faces_match'] else 'no'} | "
            f"{fmt_faces(o)} → {fmt_faces(b)} | {r['dimensions_found']}/{len(r['dimensions'])} | {r['seconds']} s |")
    lines += ["", "## Each part", ""]
    for r in results:
        lines += [f"### {r['part']}", "", r["what"] + ".", "", f"- STL: {r['stl_triangles']} triangles", f"- Plugin: {r['plugin_summary']}"]
        if r["status"] != "ok":
            lines += [f"- **Failed:** {r['error']}", ""]
            continue
        g = r["geometry"]
        lines += [
            f"- Deviation: original → rebuilt {g['original_to_rebuilt']['max_mm']:.4f} mm (at {g['original_to_rebuilt']['at']}), "
            f"rebuilt → original {g['rebuilt_to_original']['max_mm']:.4f} mm (at {g['rebuilt_to_original']['at']})",
            f"- Volume {r['original']['volume_mm3']:.2f} → {r['rebuilt']['volume_mm3']:.2f} mm³ ({g['volume_difference_percent']:+.4f}%), "
            f"area {g['area_difference_percent']:+.4f}%, bounding box within {g['bbox_error_mm']:.4f} mm",
            f"- Faces: original {fmt_faces(r['original']['faces'])}; rebuilt {fmt_faces(r['rebuilt']['faces'])}",
            f"- Features: original {fmt_faces(r['original']['features'])}; rebuilt {', '.join(r['rebuilt']['feature_names'])}",
            "- Dimensions: " + "; ".join(
                f"{k} {v['value']} → {v['parameter'] or '**not found**'}" for k, v in r["dimensions"].items()),
        ]
        flex = r.get("flex_test") or {}
        bad = [x["name"] for x in flex.get("results", []) if not x.get("ok")]
        if flex:
            lines.append(f"- Flex test: {len(flex.get('results', [])) - len(bad)}/{len(flex.get('results', []))} ok"
                         + (f" (failed: {', '.join(bad)})" if bad else ""))
        if r["notes"]:
            lines.append("- Notes: " + " / ".join(r["notes"]))
        lines.append("")
    return "\n".join(lines) + "\n"


def main():
    names = sys.argv[1:] or list(golden_parts.PARTS)
    # The plugin rebuild.py installs is the zip: a build whose tests failed leaves an older one.
    version = json.load(open(os.path.join(ROOT, "stl-rebuild", "plugin.json"), encoding="utf-8"))["version"]
    zip_path = os.path.join(ROOT, "dist", f"stl-rebuild-{version}.zip")
    wasm = os.path.join(ROOT, "stl-rebuild", "stl-rebuild.wasm")
    if not os.path.exists(zip_path) or os.path.getmtime(zip_path) < os.path.getmtime(wasm):
        sys.exit(f"{zip_path} is older than the built plugin: run ./build.sh --zip (and see that its tests pass)")
    golden_parts.main()
    results = []
    for n in names:
        print(f"{n} ...", flush=True)
        try:
            r = run_part(n, golden_parts.PARTS[n])
        except Exception as e:  # one part's trouble is reported, the rest still run
            r = {"part": n, "what": golden_parts.PARTS[n]["what"], "status": "failed", "error": str(e), "seconds": 0,
                 "stl_triangles": 0, "plugin_summary": ""}
        print(f"  {r.get('golden', r['status'])}: {r.get('plugin_summary') or r.get('error')}", flush=True)
        results.append(r)
    if len(names) == len(golden_parts.PARTS):
        with open(os.path.join(HERE, "results.json"), "w", encoding="utf-8", newline="\n") as f:
            json.dump(results, f, indent=1)
        with open(os.path.join(HERE, "REPORT.md"), "w", encoding="utf-8", newline="\n") as f:
            f.write(report(results))


if __name__ == "__main__":
    main()
