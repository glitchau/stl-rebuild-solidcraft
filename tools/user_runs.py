"""Rebuild a list of STLs and append one row per run to a CSV outside the repository (WP0.4).

    python -I tools/user_runs.py FILE.stl [FILE.stl ...] [--csv PATH] [--label TEXT] [--jobs N]

The STLs are the user's own and are never committed: by default the CSV and each run's reply,
script and design go to ../stlr-user-runs/ next to the repository. Each row records the
SolidCraft CLI used, the plugin version, the route, the verdict, the check v2 numbers (both
ways: max, p95, share of samples beyond tolerance), the residual regions, the feature kinds and
the time. --label tags the rows (say "0.54.0 sides fillets") to compare runs later.
"""
import argparse
import concurrent.futures
import csv
import datetime
import importlib.util
import json
import os
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
OUT = os.path.normpath(os.path.join(ROOT, "..", "stlr-user-runs"))

FIELDS = [
    "when", "label", "file", "cli", "plugin", "status", "mode", "verdict", "seconds",
    "volume_diff_percent", "stl_to_rebuilt_max_mm", "stl_to_rebuilt_p95_mm", "stl_beyond_share",
    "rebuilt_to_stl_max_mm", "rebuilt_to_stl_p95_mm", "rebuilt_beyond_share",
    "regions", "largest_region_mm2", "largest_region_kind", "features", "fillets", "fillets_refused",
    "parameters", "flex_ok", "fallback", "error",
    # Measured by area (decision 159): the STL's surface beyond tolerance, over every region.
    "beyond_area_mm2", "beyond_area_share", "missing_mm2", "extra_mm2",
    # The user board (DESIGN.md §7.3, milestone T1): which tree was kept, how far off both ways
    # (the STL's test points classified against the solid), what it explains, its kinds and gaps,
    # and any question it would ask.
    "design", "route", "designer_off_percent", "routes_off_percent", "both_surface_off_share", "both_volume_off_share",
    "explained_share", "gaps", "gap_area_mm2", "kinds", "questions",
    # The sketch dimensions, and those with more than 2 decimal places (tools/long_dims.py).
    "sketch_dims", "long_dims",
    # The sizes that were only tried together with others, and those not tried at all (#430).
    "flex_together", "flex_untried",
    # The most memory the plugin held, in MiB (issue #423).
    "memory_peak_mib",
]

_spec = importlib.util.spec_from_file_location("long_dims", os.path.join(HERE, "long_dims.py"))
long_dims = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(long_dims)
_spec = importlib.util.spec_from_file_location("bodies", os.path.join(HERE, "bodies.py"))
several = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(several)
_spec = importlib.util.spec_from_file_location("rebuild", os.path.join(HERE, "rebuild.py"))
rebuild = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(rebuild)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("files", nargs="+")
    ap.add_argument("--csv", default=os.path.join(OUT, "runs.csv"))
    ap.add_argument("--label", default="")
    ap.add_argument("--tolerance", default=None)
    ap.add_argument("--jobs", type=int, default=1, help="STLs rebuilt side by side (their times are then noisier)")
    ap.add_argument("--runs", default=os.path.join(OUT, "runs"), help="the folder for each run's reply, script and design (another one lets two sets run at once)")
    a = ap.parse_args()
    runs = a.runs
    os.makedirs(runs, exist_ok=True)
    version = json.load(open(os.path.join(ROOT, "stl-rebuild", "plugin.json"), encoding="utf-8"))["version"]
    # Once, before the STLs run side by side (issue #420).
    zip_path = os.environ.get("STLR_ZIP") or os.path.join(ROOT, "dist", f"stl-rebuild-{version}.zip")
    print(rebuild.precompile(zip_path) if os.path.exists(zip_path) else f"{zip_path} is missing", flush=True)
    cli_path = os.environ.get("SOLIDCRAFT_CLI") or "default (see tools/rebuild.py)"
    new = not os.path.exists(a.csv)
    if not new:
        # An older file lacks the newer columns: rewrite it with them (left empty) so rows append.
        with open(a.csv, newline="", encoding="utf-8") as f:
            old = list(csv.DictReader(f))
            header = list(old[0].keys()) if old else []
        if header and header != FIELDS:
            with open(a.csv, "w", newline="", encoding="utf-8") as f:
                w = csv.DictWriter(f, fieldnames=FIELDS, extrasaction="ignore")
                w.writeheader()
                w.writerows(old)
    with open(a.csv, "a", newline="", encoding="utf-8") as out:
        w = csv.DictWriter(out, fieldnames=FIELDS)
        if new:
            w.writeheader()
        def one(f):
            name = os.path.splitext(os.path.basename(f))[0]
            row = {k: "" for k in FIELDS}
            row.update(when=datetime.datetime.now().isoformat(timespec="seconds"), label=a.label, file=os.path.basename(f),
                       cli=cli_path, plugin=version)
            # Each STL installs the plugin into its own folder, so several can run side by side.
            cmd = [sys.executable, "-I", os.path.join(HERE, "rebuild.py"), f, "--out", runs, "--plugins", os.path.join(runs, f"plugins-{name}")]
            if a.tolerance:
                cmd += ["--tolerance", a.tolerance]
            start = time.time()
            done = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8")
            row["seconds"] = round(time.time() - start, 1)
            reply_path = os.path.join(runs, f"{name}.json")
            if done.returncode != 0 or not os.path.exists(reply_path):
                row.update(status="failed", error=(done.stdout.strip() or done.stderr.strip()).splitlines()[-1][:300] if (done.stdout or done.stderr) else "")
                return row
            if True:
                reply = json.load(open(reply_path, encoding="utf-8"))
                row["memory_peak_mib"] = rebuild.memory_peak(reply)
                r = several.one_reply(reply)
                check = r.get("check") or {}
                dev = check.get("deviation", {})
                s2r, r2s = dev.get("stl_to_rebuilt", {}), dev.get("rebuilt_to_stl", {})
                regions = check.get("regions") or []
                feats = r.get("features", [])
                flex = (r.get("flex_test") or {}).get("results", [])
                row.update(
                    status="ok", mode=r.get("mode"), verdict=r.get("verdict"),
                    volume_diff_percent=check.get("volume_mm3", {}).get("difference_percent"),
                    stl_to_rebuilt_max_mm=s2r.get("max_mm"), stl_to_rebuilt_p95_mm=s2r.get("p95_mm"), stl_beyond_share=s2r.get("beyond_share"),
                    rebuilt_to_stl_max_mm=r2s.get("max_mm"), rebuilt_to_stl_p95_mm=r2s.get("p95_mm"), rebuilt_beyond_share=r2s.get("beyond_share"),
                    regions=check.get("region_count"),
                    largest_region_mm2=regions[0]["area_mm2"] if regions else 0,
                    largest_region_kind=regions[0]["kind"] if regions else "",
                    features=len(feats),
                    fillets=sum(1 for x in feats if x.get("kind") == "fillet"),
                    fillets_refused=sum(1 for x in feats if x.get("kind") == "fillet (not made)"),
                    parameters=len(r.get("parameters", [])),
                    flex_ok=f"{sum(1 for x in flex if x.get('ok'))}/{len(flex)}" if flex else "",
                    flex_together=len((r.get("flex_test") or {}).get("together", [])), flex_untried=len((r.get("flex_test") or {}).get("untried", [])),
                    fallback=r.get("fallback_reason") or "",
                )
                area = check.get("beyond_area") or {}
                row.update(beyond_area_mm2=area.get("mm2", ""), beyond_area_share=area.get("share", ""),
                           missing_mm2=area.get("missing_mm2", ""), extra_mm2=area.get("extra_mm2", ""))
                both = check.get("both_ways") or {}
                compared = r.get("compared") or {}
                gaps = r.get("gaps") or []
                kinds = {}
                for x in feats:
                    kinds[x.get("kind", "?")] = kinds.get(x.get("kind", "?"), 0) + 1
                row.update(design=r.get("design", ""), route=r.get("route", ""), designer_off_percent=compared.get("designer_off_percent", ""),
                           routes_off_percent="" if compared.get("routes_off_percent") is None else compared["routes_off_percent"],
                           both_surface_off_share=both.get("surface_off_share", ""), both_volume_off_share=both.get("volume_off_share", ""),
                           explained_share=r.get("explained_share", ""), gaps=len(gaps),
                           gap_area_mm2=round(sum(g.get("area_mm2", 0) for g in gaps), 1),
                           kinds="; ".join(f"{v} {k}" for k, v in kinds.items()),
                           questions=1 if (r.get("choices") or {}).get("person_needed") else 0)
                design = os.path.join(runs, f"{name}.sc")
                if os.path.exists(design):
                    dims = long_dims.count(design)
                    row.update(sketch_dims=dims["total"], long_dims=len(dims["long"]))
            return row

        # Rows are written as each STL finishes (in the order given), so a long run keeps its
        # progress.
        pool = concurrent.futures.ThreadPoolExecutor(max_workers=max(1, a.jobs))
        counted = {}
        for row in pool.map(one, a.files):
            counted[row["design"] or "failed"] = counted.get(row["design"] or "failed", 0) + 1
            w.writerow(row)
            out.flush()
            print(f"{row['file']}: {row['status']} {row['design'] or row['route'] or row['mode']} {row['verdict']} "
                  f"max {row['stl_to_rebuilt_max_mm']}/{row['rebuilt_to_stl_max_mm']} mm, "
                  f"{row['regions']} regions"
                  + (f", {100 * row['beyond_area_share']:.2f}% of the surface off" if row["beyond_area_share"] != "" else "")
                  + (f", {100 * row['both_surface_off_share']:.2f}% off by test points" if row["both_surface_off_share"] != "" else "")
                  + (f", {row['long_dims']} of {row['sketch_dims']} dimensions long" if row["sketch_dims"] != "" else "")
                  + (f", {row['memory_peak_mib']} MiB" if row["memory_peak_mib"] else "")
                  + f", {row['seconds']} s {row['error']}")
        pool.shutdown()
        # Counted apart (issue #160): a tree kept with gaps is no tree that fits.
        print("designs: " + ", ".join(f"{n} {k}" for k, n in counted.items()))


if __name__ == "__main__":
    main()
