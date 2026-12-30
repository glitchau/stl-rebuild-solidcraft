"""Run the golden parts through the plugin and compare each rebuild's tree and shape with the part it
came from. The report's headline is gates G1-G9 (DESIGN.md §7); the shape match is one column.

    python -I golden/run.py [part ...]      (default: every part in the goldens' manifest)

Needs dist/stl-rebuild-<version>.zip (./build.sh --zip), the compare example
(cargo build --release -p stlr-core --example compare), and the frozen originals: the
stl-rebuild-goldens repository, a submodule at golden/originals (or STLR_GOLDENS set to a
checkout of it). For each part, in golden/out/<part>:

1. The part's original.sc is checked against the manifest's SHA-256 and copied here; it is never
   rebuilt. It is exported as <part>.stl at SolidCraft's standard quality (what a user would
   export), and finely (chord 0.01 mm) for the comparison.
2. <part>.stl goes through tools/rebuild.py, the plugin's file route, as a user would run it.
3. The rebuilt body is measured and exported finely, and compared with the original:
   - geometry: how far each surface is from the other (stlr-core's compare example, sampled on
     the fine exports), volume, area and bounding box;
   - faces: plane, cylinder, cone and torus counts;
   - features: the kinds the part was made from against the kinds the plugin made;
   - dimensions: which of the design's dimensions come back as a parameter value;
   - long dimensions: the sketch dimensions with more than 2 decimal places in mm.

Writes golden/reports/results.json and golden/reports/REPORT.md.
"""
import concurrent.futures
import hashlib
import importlib.util
import json
import os
import re
import shutil
import subprocess
import sys
import time
import zipfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
OUT = os.path.join(HERE, "out")
REPORTS = os.path.join(HERE, "reports")
GOLDENS = os.environ.get("STLR_GOLDENS", os.path.join(HERE, "originals"))
# How a golden's STL is meshed (--style), as the SolidCraft CLI's options (#129):
# - standard: SolidCraft's own export. Its triangles are kept from being thin, so a wall has points
#   all over it;
# - strips: only the triangles the chord needs. A wall is one row of long thin triangles with points
#   at its two ends alone, as most other CAD programs write an STL;
# - coarse: the same at a chord of 0.1 mm.
STRIPS = ["--curved-faces", "chord", "--flat-faces", "compact"]
STYLES = {"standard": [], "strips": STRIPS, "coarse": [*STRIPS, "--chord", "0.1"]}
STYLE = "standard"
# What happened to each STL on its way (--arrives): a kind of golden/arrivals.py, or nothing.
ARRIVES = None


def load_parts():
    """The frozen parts, in the manifest's order: name -> design (what, dims, features) and where
    its original is, with the SHA-256 it must have."""
    path = os.path.join(GOLDENS, "manifest.json")
    if not os.path.exists(path):
        sys.exit(f"no golden originals at {GOLDENS}: run `git submodule update --init` (or set STLR_GOLDENS)")
    with open(path, encoding="utf-8") as f:
        manifest = json.load(f)
    parts = {}
    for p in manifest["parts"]:
        folder = os.path.join(GOLDENS, *p["folder"].split("/"))
        with open(os.path.join(folder, "design.json"), encoding="utf-8") as f:
            design = json.load(f)
        parts[p["name"]] = {**design, "original": os.path.join(folder, "original.sc"), "sha256": p["original_sha256"], "number": p["number"]}
    return parts


PARTS = load_parts()


def load_module(name, folder):
    """A module of this repository (-I leaves its folders off the import path)."""
    spec = importlib.util.spec_from_file_location(name, os.path.join(folder, f"{name}.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


face_kinds = load_module("face_kinds", HERE)  # G2's measure
long_dims = load_module("long_dims", os.path.join(ROOT, "tools"))  # G9's measure
arrivals = load_module("arrivals", HERE)  # what may have happened to an STL (--arrives)
several = load_module("bodies", os.path.join(ROOT, "tools"))  # parts of several bodies
rebuild = load_module("rebuild", os.path.join(ROOT, "tools"))  # installing the plugin, and what a run used


def load_holds():
    """Parts on hold until SolidCraft fixes a bug that fails them (decision 217): name -> {issue,
    since, why}. They are left out of the gates and of a default run."""
    path = os.path.join(HERE, "holds.json")
    if not os.path.exists(path):
        return {}
    with open(path, encoding="utf-8") as f:
        return json.load(f).get("holds", {})


HOLDS = load_holds()


def load_not_yet():
    """Tier U: parts that don't pass every gate yet, each with the issue that will mend it (#446)."""
    with open(os.path.join(HERE, "not_yet.json"), encoding="utf-8") as f:
        return json.load(f)["parts"]


NOT_YET = load_not_yet()

CLI = os.environ.get("SOLIDCRAFT_CLI", os.path.join(
    ROOT, "..", "solidcraft-0.77.0", "cli", "solidcraft-cli-0.77.0-windows-x64", "solidcraft-cli.exe"))
COMPARE = os.path.join(ROOT, "target", "release", "examples", "compare.exe")
TOL = 0.05
FINE = 0.01


def cli(*args, timeout=None):
    try:
        # The plugin asks for more fuel than SolidCraft allows by default (see tools/rebuild.py).
        limits = ["--plugin-limits", os.path.join(ROOT, "tools", "plugin-limits.json")]
        done = subprocess.run([CLI, *limits, *args], capture_output=True, text=True, encoding="utf-8", timeout=timeout)
    except subprocess.TimeoutExpired:
        raise RuntimeError(f"solidcraft-cli {' '.join(args[:2])}: no answer in {timeout} s")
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
    """Each design dimension and the rebuilt parameter holding that value, if one does. A count is
    found in a count only, and a length or an angle never is (decision 442-p7.1)."""
    counts = [p for p in params if re.search(r"_count(_\d+)?$", p["name"])]
    lengths = [p for p in params if p not in counts]
    found = {}
    for name, value in dims.items():
        hit = next((p for p in (counts if name.endswith("count") else lengths) if abs(p["value"] - value) <= 1e-3), None)
        found[name] = {"value": value, "parameter": hit["name"] if hit else None}
    return found


def run_part(name, spec):
    out = os.path.join(OUT, name)
    os.makedirs(out, exist_ok=True)
    original = os.path.join(out, "original.sc")
    stl = os.path.join(out, f"{name}.stl")
    fine_a = os.path.join(out, "original-fine.stl")
    # The frozen original, exactly: a part that changed would make every result against it moot.
    with open(spec["original"], "rb") as f:
        data = f.read()
    if hashlib.sha256(data).hexdigest() != spec["sha256"]:
        raise RuntimeError(f"{spec['original']} does not match the manifest's SHA-256: the goldens must never change")
    with open(original, "wb") as f:
        f.write(data)
    cli("run", "--in", original, "--quiet", *STYLES[STYLE], "--out", stl)
    cli("run", "--in", original, "--quiet", "--chord", str(FINE), "--out", fine_a)
    placed = False
    if ARRIVES:
        arrivals.damage(ARRIVES, stl)
        # A part that arrives in another place is compared there.
        placed = arrivals.place(ARRIVES, stl) and arrivals.place(ARRIVES, fine_a)
    originals = list(measure(original, os.path.join(out, "original-measure.json")).values())
    if placed and len(originals) > 1:
        raise RuntimeError("a part of several bodies is compared only where its original lies")
    orig = originals[0] if len(originals) == 1 else several.together(originals)
    if placed:
        orig = {**orig, "bbox": arrivals.box(fine_a)}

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
        whole = json.load(f)
    result["memory_peak_mib"] = rebuild.memory_peak(whole)
    reply = several.one_reply(whole)
    each = reply.get("each") or [reply["body"]]
    if not all(each):
        # Nothing recognised: no body, only gaps (decision 170).
        result.update({"status": "ok", "plugin_verdict": reply.get("verdict"), "mode": reply.get("mode"),
                       "rebuilt": {"volume_mm3": 0.0, "area_mm2": 0.0, "bbox": None, "faces": {}, "features": {},
                                   "feature_names": [], "parameters": []},
                       "geometry": {"max_deviation_mm": float("inf"), "measured_by": "none: no body",
                                    "original_to_rebuilt": {"max_mm": float("inf"), "at": None},
                                    "rebuilt_to_original": {"max_mm": float("inf"), "at": None},
                                    "volume_difference_percent": -100.0, "area_difference_percent": -100.0, "bbox_error_mm": float("inf")},
                       "faces_match": False, "dimensions": dims_found(spec["dims"], []), "dimensions_found": 0,
                       "flex_test": None, "notes": reply.get("notes", []), "plugin_check": {}, "golden": "differs"})
        result["metrics"] = metrics(result)
        return result
    measured = measure(rebuilt_sc, os.path.join(out, "rebuilt-measure.json"))
    bodies = [measured[b] for b in each]
    rebuilt = bodies[0] if len(bodies) == 1 else several.together(bodies)
    fine_b = os.path.join(out, "rebuilt-fine.stl")
    # SolidCraft can't tessellate every face at any chord, and can take very long over some
    # (golden rail-frame): then its own "fine" quality, and failing that the plugin's own check.
    exported = False
    for how in ({"chord": FINE}, {"quality": "fine"}):
        try:
            cli("run", script(os.path.join(out, "export.json"),
                              [{"command": "file.export_stl", "params": {"path": fine_b.replace("\\", "/"), "bodies": each, **how}}]),
                "--in", rebuilt_sc, "--quiet", timeout=180)
            exported = True
            break
        except RuntimeError:
            continue
    if exported:
        cmp = json.loads(subprocess.run([COMPARE, fine_a, fine_b, str(TOL)], capture_output=True, text=True, check=True).stdout)
    else:
        dv = reply["check"]["deviation"]
        cmp = {"a_to_b": dv["stl_to_rebuilt"], "b_to_a": dv["rebuilt_to_stl"], "by": "the plugin's own check: the rebuilt body could not be exported"}
    params = reply.get("parameters", [])
    found = dims_found(spec["dims"], params)
    vol_pct = 100.0 * (rebuilt["volume_mm3"] - orig["volume_mm3"]) / orig["volume_mm3"]
    if len(originals) > 1 or len(bodies) > 1:
        # Body by body: the volume furthest off, and a body that was not rebuilt is all missing. The
        # surfaces are compared all at once: the bodies stand further apart than the tolerance.
        off = [100.0 * ((b["volume_mm3"] if b else 0.0) - o["volume_mm3"]) / o["volume_mm3"] for o, b in several.pairs(originals, bodies)]
        vol_pct = max(off + [100.0] * (len(bodies) - len(originals)), key=abs)
        result["bodies"] = {"original": len(originals), "rebuilt": len(bodies), "volume_difference_percent": off}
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
        "geometry": {"max_deviation_mm": dev, "measured_by": cmp.get("by", "the compare tool"), "original_to_rebuilt": cmp["a_to_b"], "rebuilt_to_original": cmp["b_to_a"],
                     "volume_difference_percent": vol_pct,
                     "area_difference_percent": 100.0 * (rebuilt["area_mm2"] - orig["area_mm2"]) / orig["area_mm2"],
                     "bbox_error_mm": bbox_err},
        "faces_match": faces(rebuilt) == faces(orig),
        "dimensions": found,
        "dimensions_found": sum(1 for v in found.values() if v["parameter"]),
        "flex_test": reply.get("flex_test"),
        "notes": reply.get("notes", []),
        # Check v2 (WP0.3): the plugin's own view of where the rebuild is still off.
        "plugin_check": {k: reply.get("check", {}).get(k) for k in ("deviation", "regions", "region_count", "beyond_area", "both_ways")},
        # Questions the run would ask a person (G8, decision 220).
        "questions": 1 if (reply.get("choices") or {}).get("person_needed") else 0,
    })
    # G2 matches faces by where they lie, and the moved part's original lies elsewhere.
    result["face_kinds"] = None if placed else face_kinds_of(result)
    result["sketch_dims"] = sketch_dims_of(result)
    result["golden"] = "match" if dev <= TOL and abs(vol_pct) <= 0.1 else "differs"
    result["metrics"] = metrics(result)
    return result


# Feature kinds on one scale, to compare the design's tree with the plugin's (WP0.4): what
# SolidCraft would call each, not how the plugin found it.
SAME_KIND = {
    "side extrude": "extrude", "extrude_boss": "extrude", "boss": "extrude", "post": "extrude", "rail": "extrude",
    "countersunk hole": "hole", "counterbored hole": "hole",
    "rectangular pattern": "pattern", "circular pattern": "pattern",
    "edge round": "fillet", "edge chamfer": "chamfer",
    "outline trim": "cut", "pocket": "cut", "slot": "cut", "window": "cut",
}


def tree_similarity(original, rebuilt):
    """The Jaccard index of the two trees' kinds, counted (sum of the smaller counts over sum of
    the larger): 1 is the same mix of features. Kinds the plugin reports as "not made" are left out."""
    def norm(kinds):
        out = {}
        for k, n in kinds.items():
            if "not made" in k:
                continue
            k = SAME_KIND.get(k, k)
            out[k] = out.get(k, 0) + n
        return out
    a, b = norm(original), norm(rebuilt)
    top = sum(max(a.get(k, 0), b.get(k, 0)) for k in set(a) | set(b))
    return sum(min(a.get(k, 0), b.get(k, 0)) for k in set(a) | set(b)) / top if top else 1.0


# Feature kinds of the retired slice-based design (DESIGN.md §2 rule 1): any of them in a default
# run fails G1. The legacy routes' modes count too.
RETIRED_KINDS = ("slab", "section", "outline trim", "side addition", "trim", "addition")
RETIRED_MODES = ("slabs", "sections", "sides", "features", "turned", "extrusions")
# Kinds that make a golden "not built by extrusion" for G2's M1a target (DESIGN.md §8).
NOT_EXTRUSION = {"revolve", "shell", "draft", "thread", "tapped hole", "loft", "sweep"}


def by_extrusion(r):
    return not (set(r["original"]["features"]) & NOT_EXTRUSION)


def face_kinds_of(r):
    """G2's face-kind agreement (golden/face_kinds.py) for a finished part; None when it can't be
    measured (no body, or SolidCraft can't list the faces)."""
    if r.get("status") != "ok" or not r.get("rebuilt", {}).get("bbox"):
        return None
    out = os.path.join(OUT, r["part"])
    try:
        with open(os.path.join(out, f"{r['part']}.json"), encoding="utf-8") as f:
            reply = several.one_reply(json.load(f))
        names = reply.get("each") or [reply["body"]]
        with open(os.path.join(out, "original-measure.json"), encoding="utf-8") as f:
            m = json.load(f)
        agree = lambda original_body, body: face_kinds.agreement(os.path.join(out, "original.sc"), original_body, os.path.join(out, f"{r['part']}.sc"), body,
                                                                 lambda args: cli(*args, timeout=300))
        if len(m["bodies"]) == 1 and len(names) == 1:
            return agree(m["bodies"][0]["name"], names[0])
        # Several bodies: the one that agrees least.
        with open(os.path.join(out, "rebuilt-measure.json"), encoding="utf-8") as f:
            made = [b for b in json.load(f)["bodies"] if b["name"] in names]
        found = [agree(o["name"], b["name"]) if b else {"share": 0.0} for o, b in several.pairs(m["bodies"], made)]
        return min(found, key=lambda x: x["share"] or 0.0)
    except (OSError, KeyError, ValueError, RuntimeError) as e:
        return {"share": None, "error": str(e)[-300:]}


def face_share(r):
    """G2 for one result, measured now (and saved with it) when an older result lacks it."""
    if "face_kinds" not in r and r.get("status") == "ok":
        r["face_kinds"] = face_kinds_of(r)
        save_again(r)
    return (r.get("face_kinds") or {}).get("share")


def save_again(r):
    """Keep a measure added to an older result."""
    path = os.path.join(OUT, r["part"], "result.json")
    if os.path.exists(path):
        with open(path, "w", encoding="utf-8", newline=chr(10)) as f:
            json.dump(r, f, indent=1)


def sketch_dims_of(r):
    """G9's count (tools/long_dims.py) for a finished part; None when it has no saved design."""
    try:
        return long_dims.count(os.path.join(OUT, r["part"], f"{r['part']}.sc"))
    except (OSError, KeyError, ValueError, zipfile.BadZipFile):
        return None


def sketch_dims(r):
    """G9 for one result, counted now (and saved with it) when an older result lacks it."""
    if "sketch_dims" not in r and r.get("status") == "ok":
        r["sketch_dims"] = sketch_dims_of(r)
        save_again(r)
    return r.get("sketch_dims")


def long_count(r):
    """How many long dimensions a result has; None when they weren't counted."""
    dims = r.get("sketch_dims")
    return None if dims is None else len(dims["long"])


def more_long_dims(results, before):
    """The parts with more long dimensions than in the `before` results, as (part, then, now)."""
    old = {r["part"]: long_count(r) for r in before}
    rows = [(r["part"], old.get(r["part"]), long_count(r)) for r in results]
    return [(n, a, b) for n, a, b in rows if a is not None and b is not None and b > a]


def committed_results():
    """`master`'s committed results, or none when git can't give them.

    Only a release PR commits golden/reports/, so a branch's own HEAD holds `master`'s results as of
    the branch's start; origin/master's are newer. HEAD is the fallback when there's no remote."""
    for ref in ("origin/master", "HEAD"):
        done = subprocess.run(["git", "-C", ROOT, "show", f"{ref}:golden/reports/results.json"], capture_output=True)
        if done.returncode == 0:
            return json.loads(done.stdout.decode("utf-8"))
    return []


def gates(r):
    """G1-G9 (DESIGN.md §7) for one part's result: each True, False, a share, or None (not measured)."""
    if r.get("status") != "ok":
        return None
    m = metrics(r)
    reply = reply_of(r)
    kinds = [str(f.get("kind", "")) for f in reply.get("features", [])]
    g1 = r.get("mode") not in RETIRED_MODES and not any(any(x in k for x in RETIRED_KINDS) for k in kinds)
    orig_n = sum(r["original"]["features"].values())
    made_n = sum(v for k, v in r["rebuilt"]["features"].items() if "not made" not in k)
    # Not those the check itself found (`off`, decision 160-p1.2): they excuse no part from its match.
    gaps = [g for g in reply.get("gaps") or [] if "off" not in g]
    area = (r.get("plugin_check") or {}).get("beyond_area") or {}
    if gaps:
        # With gaps the solid is incomplete by design: what is built must not add material the
        # STL lacks (each feature's faces within tolerance).
        g4 = (area.get("extra_mm2") or 0.0) <= 0.005 * (area.get("stl_area_mm2") or 1.0)
    else:
        g4 = r.get("golden") == "match"
    return {
        "G1": g1,
        "G2": face_share(r),
        "tree": m["tree_similarity"],
        "G3": made_n <= 1.5 * orig_n,
        "G4": g4,
        "G5": m["dimension_recall"],
        "G6": m["sketches"] == m["sketches_dof0"],
        "G7": m["flex"] == m["flex_ok"],
        "G8": r.get("questions", 0),
        "G9": sketch_dims(r),
        "gaps": len(gaps),
        "features": made_n,
        "original_features": orig_n,
    }


def long_of(dims):
    """The long dimensions of some parts, out of all of theirs, in words."""
    return f"{sum(len(d['long']) for d in dims)} of {sum(d['total'] for d in dims)}"


def gates_summary(results):
    """The gates for the set but tier U, as report lines: the headline."""
    results = [r for r in results if r["part"] not in NOT_YET]
    rows = [(r, gates(r)) for r in results]
    ok = [(r, g) for r, g in rows if g]
    if not ok:
        return []
    mean = lambda xs: sum(xs) / len(xs) if xs else 0.0
    g2 = [g["G2"] for _, g in ok if g["G2"] is not None]
    rec = [g["G5"] for r, g in ok if g["G5"] is not None]
    count = lambda k: sum(1 for _, g in ok if g[k])
    dims = [g["G9"] for _, g in ok if g["G9"] is not None]
    failed = len(results) - len(ok)
    return [
        "## Gates (DESIGN.md §7)", "",
        "| Gate | Measure | Target | Result |", "|---|---|---|---|",
        f"| G1 | No retired feature kinds (slab, section, trim, addition) | None, ever | {'**holds**' if count('G1') == len(ok) else '**fails**'}: {count('G1')} of {len(ok)} parts |",
        f"| G2 | Face-kind agreement: the original's area made by a compatible kind of feature (decision 218) | 0.85 | {mean(g2):.3f} over {len(g2)} parts; {sum(1 for x in g2 if x >= 0.85)} at 0.85 or more |",
        f"| G3 | Features at most 1.5 times the original's | Every part | {count('G3')} of {len(ok)} |",
        f"| G4 | Geometry: no gap and a match, or with gaps no extra material | Every part | {count('G4')} of {len(ok)} |",
        f"| G5 | Named key dimensions recovered | 70% | {100 * mean(rec):.1f}% |",
        f"| G6 | Sketches fully defined | All | {count('G6')} of {len(ok)} parts |",
        f"| G7 | Flex test passes | All | {count('G7')} of {len(ok)} parts |",
        f"| G8 | Questions a run would ask (decision 220) | None | {sum(g['G8'] for _, g in ok)} |",
        f"| G9 | Sketch dimensions with more than 2 decimal places in mm (decision 230) | None | {long_of(dims)}, in {sum(1 for d in dims if d['long'])} of {len(dims)} parts |",
        "",
        f"Parts with gaps: {sum(1 for _, g in ok if g['gaps'])}; failed runs: {failed}.", "",
    ]


# The tiers of the golden set (golden/README.md): small parts, blends, feature types, the hydroponic
# system's complex parts (decision 215), repeated features in several patterns (issue #16),
# lofts and sweeps (issue #9), files of several separate bodies (issue #128), and parts that the plugin had
# never met when they were first rebuilt (issue #446).
TIERS = (("A", 1, 60, "small parts"), ("B", 61, 80, "blends"), ("C", 81, 96, "feature types"),
         ("D", 97, 108, "hydroponic system, complex parts"),
         ("E", 109, 110, "repeated features in several patterns"), ("F", 111, 114, "lofts and sweeps"),
         ("G", 115, 115, "several bodies in one file"),
         ("H", 116, None, "parts it had never met"), ("U", None, None, "parts that don't pass every gate yet"))


def tier_of(name):
    if name in NOT_YET:
        return "U"
    n = PARTS.get(name, {}).get("number", 0)
    return next((t for t, lo, hi, _ in TIERS if lo <= n and (hi is None or n <= hi)), "?")


def tiers_summary(results):
    """The gates for each tier, as report lines."""
    mean = lambda xs: sum(xs) / len(xs) if xs else 0.0
    last = max((p.get("number", 0) for p in PARTS.values()), default=0)
    rows = []
    for t, lo, hi, what in TIERS:
        rs = [r for r in results if tier_of(r["part"]) == t]
        if not rs:
            continue
        ok = [g for g in (gates(r) for r in rs) if g]
        rec = [g["G5"] for g in ok if g["G5"] is not None]
        failed = len(rs) - len(ok)
        rows.append(f"| {t} | {f'{lo}–{hi or last}' if lo else 'golden/not_yet.json'} | {what} | {len(rs)}{f' ({failed} failed)' if failed else ''} | {sum(1 for r in rs if r.get('golden') == 'match')} | "
                    f"{sum(1 for g in ok if g['G1'])} | {mean([g['G2'] for g in ok if g['G2'] is not None]):.3f} | {sum(1 for g in ok if g['G4'])} | "
                    f"{100 * mean(rec):.1f}% | {mean([g['original_features'] for g in ok]):.1f} → {mean([g['features'] for g in ok]):.1f} | "
                    f"{long_of([g['G9'] for g in ok if g['G9'] is not None])} |")
    return ["## Gates by tier", "",
            "| Tier | Parts | What | Run | Shape match | G1 (designer tree) | G2 face kinds | G4 geometry | G5 named sizes | Features, original → rebuilt (mean) | G9 long dimensions |",
            "|---|---|---|---|---|---|---|---|---|---|---|", *rows, ""] if rows else []


def passes(r):
    """Whether a part passes every gate that asks something of each part."""
    g = gates(r)
    return bool(r.get("golden") == "match" and g and all(g[k] for k in ("G1", "G3", "G4", "G6", "G7")) and not g["G8"] and not (g["G9"] or {}).get("long"))


def not_yet_section(results):
    """Tier U's parts, with the issue each waits on, as report lines."""
    if not results:
        return []
    return ["## Tier U: not passing every gate yet", "",
            "Left out of the gates above. A part that passes them all moves to tier H: take its entry out of `golden/not_yet.json`.", "",
            "| Part | Passes now | Issue | Why |", "|---|---|---|---|",
            *[f"| {r['part']} | {'yes' if passes(r) else 'no'} | #{NOT_YET[r['part']]['issue']} | {NOT_YET[r['part']]['why']} |" for r in results], ""]


def reply_of(r):
    path = os.path.join(OUT, r["part"], f"{r['part']}.json")
    if not os.path.exists(path):
        return {}
    with open(path, encoding="utf-8") as f:
        return several.one_reply(json.load(f))


def metrics(r):
    """WP0.4's numbers for one part's result (from its saved reply where the result lacks them)."""
    if r.get("status") != "ok":
        return None
    m = r.get("metrics")
    if m:
        return m
    reply = reply_of(r)
    dofs = [f["sketch_dof"] for f in reply.get("features", []) if "sketch_dof" in f]
    flex = (r.get("flex_test") or {}).get("results", [])
    dv = (r.get("plugin_check") or {}).get("deviation") or {}
    ways = [dv.get("stl_to_rebuilt") or {}, dv.get("rebuilt_to_stl") or {}]
    return {
        "tree_similarity": tree_similarity(r["original"]["features"], r["rebuilt"]["features"]),
        "dimension_recall": r["dimensions_found"] / len(r["dimensions"]) if r["dimensions"] else None,
        "sketches": len(dofs),
        "sketches_dof0": sum(1 for d in dofs if d == 0),
        "flex": len(flex),
        "flex_ok": sum(1 for x in flex if x.get("ok")),
        "slab_fallback": r.get("mode") == "slabs",
        "p95_mm": max((w.get("p95_mm") or 0.0) for w in ways),
        "beyond_share": max((w.get("beyond_share") or 0.0) for w in ways),
        # By area, over every region (decision 159); None in a result saved before it.
        "beyond_area_share": ((r.get("plugin_check") or {}).get("beyond_area") or {}).get("share"),
    }


def summary(results):
    """The set's WP0.4 numbers, as report lines."""
    ms = [m for m in (metrics(r) for r in results) if m]
    if not ms:
        return []
    mean = lambda xs: sum(xs) / len(xs) if xs else 0.0
    rec = [m["dimension_recall"] for m in ms if m["dimension_recall"] is not None]
    sk, sk0 = sum(m["sketches"] for m in ms), sum(m["sketches_dof0"] for m in ms)
    fx, fx0 = sum(m["flex"] for m in ms), sum(m["flex_ok"] for m in ms)
    areas = [m["beyond_area_share"] for m in ms if m.get("beyond_area_share") is not None]
    return [
        "## The set in numbers", "",
        "| Measure | Value |", "|---|---|",
        f"| Match | {sum(1 for r in results if r.get('golden') == 'match')} of {len(PARTS)} |",
        f"| Tree similarity (mean Jaccard of feature kinds) | {mean([m['tree_similarity'] for m in ms]):.3f} |",
        f"| Trees the same mix of kinds | {sum(1 for m in ms if m['tree_similarity'] >= 0.999)} of {len(ms)} |",
        f"| Named dimensions recovered (mean per part) | {100 * mean(rec):.1f}% |",
        f"| Sketches at 0 degrees of freedom | {sk0} of {sk} ({100 * sk0 / sk if sk else 0:.1f}%) |",
        f"| Flex test (+10% per parameter) passing | {fx0} of {fx} ({100 * fx0 / fx if fx else 0:.1f}%) |",
        f"| Slab fallback used | {sum(1 for m in ms if m['slab_fallback'])} |",
        f"| Share of STL vertices beyond tolerance (mean, plugin's check) | {100 * mean([m['beyond_share'] for m in ms]):.3f}% |",
        f"| Share of STL surface beyond tolerance (mean; worst) | {100 * mean(areas):.3f}%; {100 * max(areas, default=0):.3f}% |",
        *([f"| Most memory the plugin held | {most['memory_peak_mib']} MiB ({most['part']}) |"] if (most := max((r for r in results if r.get("memory_peak_mib")), key=lambda r: r["memory_peak_mib"], default=None)) else []),
        f"| p95 deviation (mean, plugin's check) | {mean([m['p95_mm'] for m in ms]):.4f} mm |",
        "",
    ]


def fmt_faces(f):
    return ", ".join(f"{v} {k}" for k, v in f.items()) or "-"


def holds_section(results):
    """The parts on hold, with the SolidCraft issue each waits on, as report lines."""
    if not HOLDS:
        return []
    last = {r["part"]: r for r in results}
    rows = [f"| {n} | {h.get('issue', '')} | {h.get('since', '')} | {h.get('why', '')} | {(last.get(n) or {}).get('golden') or (last.get(n) or {}).get('status') or 'not run'} |"
            for n, h in HOLDS.items()]
    return ["## On hold: waiting for SolidCraft fixes", "",
            "These parts fail because of a SolidCraft bug, which the plugin does not work around (decision 217). They are",
            "left out of the gates above until a release fixes the bug; `python -I golden/run.py --held` runs them again.", "",
            "| Part | SolidCraft issue | Since | Why | Last result |", "|---|---|---|---|---|", *rows, ""]


def drawn_as(value, dims):
    """Where a sketch has `value`, or half of it, as a dimension without a name; None where none does."""
    for part, how in ((value, ""), (value / 2, "half of it, ")):
        hit = next((d for d in dims if abs(d["value"] - part) <= 1e-3), None)
        if hit:
            return f"{how}{hit['feature']} {hit['type'].replace('_', ' ')}"
    return None


def unnamed(r):
    """The original's sizes that came back without a name: (name, value, where a sketch has it)."""
    left = [(n, d["value"]) for n, d in r.get("dimensions", {}).items() if not d["parameter"]]
    if not left:
        return []
    try:
        dims = long_dims.listed_values(os.path.join(OUT, r["part"], f"{r['part']}.sc"))
    except (OSError, KeyError, ValueError, zipfile.BadZipFile):
        dims = []
    # How many there are of something is no length: a dimension of that value is another size.
    return [(n, v, None if n.endswith("count") else drawn_as(v, dims)) for n, v in left]


def unnamed_section(results):
    """The sizes that gate G5 misses, as report lines."""
    rows = [(r["part"], u) for r in results if r["status"] == "ok" and (u := unnamed(r))]
    if not rows:
        return []
    total = sum(len(r.get("dimensions", {})) for r in results if r["status"] == "ok")
    said = lambda n, v, at: f"{n} {v:g}" + (f" ({at})" if at else "")
    return ["## Sizes without a name", "",
            f"What G5 misses: {sum(len(u) for _, u in rows)} of the {total} sizes the parts were drawn with, in {len(rows)} parts. In brackets: a",
            "sketch dimension of the rebuilt part with that value, which may be the size itself.", "",
            "| Part | Sizes |", "|---|---|", *(f"| {n} | {'; '.join(said(*x) for x in u)} |" for n, u in rows), ""]


def report(results):
    for r in results:  # the parts on hold too, which the gates leave out
        sketch_dims(r)
    held = [r for r in results if r["part"] in HOLDS]
    results = [r for r in results if r["part"] not in HOLDS]
    lines = ["# Golden parts: rebuilt against the original", "",
             f"{len(PARTS)} parts drawn in SolidCraft with named design dimensions (frozen in stl-rebuild-goldens), exported as STL at",
             f"SolidCraft's standard quality{'' if STYLE == 'standard' else f' (mesh style {STYLE})'}{f' and then {arrivals.KINDS[ARRIVES][0]}' if ARRIVES else ''}, rebuilt by the plugin's file route at 0.05 mm, and compared with",
             f"the original solid. Deviation is measured both ways on fine exports (chord {FINE} mm), with",
             "stlr-core's own nearest-point search, apart from the plugin's check. **Match** means within",
             f"{TOL} mm everywhere and the volume within 0.1%. Made by `python -I golden/run.py`.", "",
             *gates_summary(results),
             *tiers_summary(results),
             *not_yet_section([r for r in results if r["part"] in NOT_YET]),
             *([] if ARRIVES else arrivals.section(OUT, results, passes)),
             *holds_section(held),
             *summary(results),
             *unnamed_section(results),
             "G2: the share of the original's area made by a feature kind compatible with the rebuilt one (golden/face_kinds.py). Dof 0: sketches fully",
             "constrained. Beyond: the share of the STL's vertices beyond tolerance in the plugin's check;",
             "Area: the share of its surface beyond tolerance, over every residual region. Long dimensions: the sketch",
             "dimensions with more than 2 decimal places in mm, of all of them (tools/long_dims.py).", "",
             "| Part | G1 | G2 face kinds | G3 | G4 | Gaps | Shape match | Plugin's verdict | Max deviation | Volume | Features (original → rebuilt) | Dimensions recovered | Dof 0 | Long dimensions | Flex | Area | Time |",
             "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for r in results:
        if r["status"] != "ok":
            lines.append(f"| {r['part']} | | | | | | **failed** | {r['error'][:120]} | | | | | | | | | {r['seconds']} s |")
            continue
        g = r["geometry"]
        m = metrics(r)
        o, b = r["original"]["features"], r["rebuilt"]["features"]
        gt = gates(r)
        yn = lambda v: "yes" if v else "**no**"
        lines.append(
            f"| {r['part']} | {yn(gt['G1'])} | {'-' if gt['G2'] is None else f"{gt['G2']:.2f}"} | {yn(gt['G3'])} | {yn(gt['G4'])} | {gt['gaps']} | "
            f"{'**match**' if r['golden'] == 'match' else 'differs'} | {r['plugin_verdict']} | "
            f"{g['max_deviation_mm']:.4f} mm | {g['volume_difference_percent']:+.4f}% | "
            f"{fmt_faces(o)} → {fmt_faces(b)} | {r['dimensions_found']}/{len(r['dimensions'])} | "
            f"{m['sketches_dof0']}/{m['sketches']} | "
            f"{'-' if gt['G9'] is None else f"{len(gt['G9']['long'])}/{gt['G9']['total']}"} | "
            f"{m['flex_ok']}/{m['flex']} | "
            f"{'-' if m.get('beyond_area_share') is None else f'{100 * m['beyond_area_share']:.2f}%'} | {r['seconds']} s |")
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
        long = (r.get("sketch_dims") or {}).get("long")
        if long:
            lines.append(f"- Long dimensions: {long_dims.listed(long)}")
        flex = r.get("flex_test") or {}
        bad = [x["name"] for x in flex.get("results", []) if not x.get("ok")]
        if flex:
            lines.append(f"- Flex test: {len(flex.get('results', [])) - len(bad)}/{len(flex.get('results', []))} ok"
                         + (f" (failed: {', '.join(bad)})" if bad else ""))
            moves = [f"{x['name']} ({', '.join(m['feature'] + ' ' + str(m['mm']) + ' mm' for m in x['moves'])})" for x in flex.get("results", []) if x.get("moves")]
            if moves:
                lines.append("- Sizes that move other faces too: " + "; ".join(moves))
        if r["notes"]:
            lines.append("- Notes: " + " / ".join(r["notes"]))
        lines.append("")
    return "\n".join(lines) + "\n"


def saved(name):
    """A part's last result, kept in its own folder, or None."""
    path = os.path.join(OUT, name, "result.json")
    if not os.path.exists(path):
        return None
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def main():
    """`python -I golden/run.py [part ...] [--failing] [--batch N --index K] [--jobs N] [--style S] [--arrives KIND]`

    Each part's result is kept in golden/out/<part>/result.json, so parts can be run in small
    portions and only the ones with problems run again; the report is put together from every
    part's latest result each time. With no part named, every part runs; --report runs none and
    only puts the report together again. --failing runs the
    parts whose last result is not a match (or that have none). --batch N --index K runs the
    K-th portion (from 0) of N parts of that list. Parts on hold for a SolidCraft fix
    (golden/holds.json, decision 217) are left out unless named or --held is given; --held runs
    only them, to see whether a new SolidCraft release has fixed them. --jobs N runs N parts at
    once (each in its own folder and SolidCraft process); the parts' times are then noisier, so
    leave it at 1 when the timings matter. --style strips or coarse rebuilds the parts from another
    mesh of them (STYLES); its results and report go to golden/out/<style>/, never golden/reports/.
    --arrives KIND changes each STL before the rebuild, as it may have changed on its way (moved,
    away, turned, tilted, rounded or missing: golden/arrivals.py). Its results go to
    golden/out/<kind>/, and the next plain run or --report puts a line for each kind in the report.
    """
    # The report's lines have arrows and dashes; a console or a redirected log may not be UTF-8.
    global OUT, REPORTS, STYLE, ARRIVES
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    args = sys.argv[1:]
    if "--style" in args:
        k = args.index("--style")
        STYLE = args[k + 1] if k + 1 < len(args) else ""
        del args[k:k + 2]
        if STYLE not in STYLES:
            sys.exit(f"--style takes one of {', '.join(STYLES)}")
        if STYLE != "standard":
            OUT = REPORTS = os.path.join(OUT, STYLE)
            os.makedirs(OUT, exist_ok=True)
    if "--arrives" in args:
        k = args.index("--arrives")
        ARRIVES = args[k + 1] if k + 1 < len(args) else ""
        del args[k:k + 2]
        if ARRIVES not in arrivals.KINDS or STYLE != "standard":
            sys.exit(f"--arrives takes one of {', '.join(arrivals.KINDS)}, and no --style")
        OUT = REPORTS = os.path.join(OUT, ARRIVES)
        os.makedirs(OUT, exist_ok=True)
    flag = lambda f: f in args and (args.remove(f) or True)
    value = lambda f: (int(args.pop(args.index(f) + 1)), args.remove(f))[0] if f in args else None
    failing = flag("--failing")
    only_report = flag("--report")
    held_only = flag("--held")
    batch, index = value("--batch"), value("--index")
    jobs = max(1, value("--jobs") or 1)
    unknown = [n for n in args if n not in PARTS]
    if unknown:
        sys.exit(f"no golden part named {', '.join(unknown)}")
    names = args or list(PARTS)
    if held_only:
        names = [n for n in names if n in HOLDS]
    elif not args:
        # Parts on hold wait for a SolidCraft release (decision 217): --held runs them.
        names = [n for n in names if n not in HOLDS]
    if ARRIVES and arrivals.KINDS[ARRIVES][1]:
        names = [n for n in names if PARTS[n].get("bodies", 1) == 1]
    if failing:
        names = [n for n in names if (saved(n) or {}).get("golden") != "match"]
    if batch:
        names = names[(index or 0) * batch:((index or 0) + 1) * batch]
    if only_report:
        names = []
    # The plugin rebuild.py installs is the zip: a build whose tests failed leaves an older one.
    version = json.load(open(os.path.join(ROOT, "stl-rebuild", "plugin.json"), encoding="utf-8"))["version"]
    zip_path = os.path.join(ROOT, "dist", f"stl-rebuild-{version}.zip")
    wasm = os.path.join(ROOT, "stl-rebuild", "stl-rebuild.wasm")
    if names and (not os.path.exists(zip_path) or os.path.getmtime(zip_path) < os.path.getmtime(wasm)):
        sys.exit(f"{zip_path} is older than the built plugin: run ./build.sh --zip (and see that its tests pass)")
    # This run's own copy of the plugin, so a rebuild while it runs changes nothing here.
    snapshot = os.path.join(ROOT, "out", f"golden-plugin-{os.getpid()}.zip")
    if names:
        os.makedirs(os.path.dirname(snapshot), exist_ok=True)
        shutil.copyfile(zip_path, snapshot)
        os.environ["STLR_ZIP"] = snapshot
        # Once, before the parts run side by side (issue #420).
        print(rebuild.precompile(snapshot), flush=True)
    def one(n):
        try:
            r = run_part(n, PARTS[n])
        except Exception as e:  # one part's trouble is reported, the rest still run
            r = {"part": n, "what": PARTS[n]["what"], "status": "failed", "error": str(e), "seconds": 0,
                 "stl_triangles": 0, "plugin_summary": ""}
        r["plugin_zip_time"] = time.strftime("%Y-%m-%d %H:%M:%S", time.localtime(os.path.getmtime(zip_path)))
        os.makedirs(os.path.join(OUT, n), exist_ok=True)
        with open(os.path.join(OUT, n, "result.json"), "w", encoding="utf-8", newline=chr(10)) as f:
            json.dump(r, f, indent=1)
        return r

    try:
        if jobs == 1:
            for n in names:
                print(f"{n} ...", flush=True)
                r = one(n)
                print(f"  {r.get('golden', r['status'])}: {r.get('plugin_summary') or r.get('error')}", flush=True)
        else:
            # Each part has its own folder and SolidCraft processes, so parts run side by side.
            with concurrent.futures.ThreadPoolExecutor(max_workers=jobs) as pool:
                for r in pool.map(one, names):
                    print(f"{r['part']}: {r.get('golden', r['status'])}: {r.get('plugin_summary') or r.get('error')}", flush=True)
    finally:
        if os.path.exists(snapshot):
            os.remove(snapshot)
    results = [r for r in (saved(n) for n in PARTS) if r]
    # The report first: it adds a measure that an older result lacks, and the results keep it.
    text = report(results)
    with open(os.path.join(REPORTS, "results.json"), "w", encoding="utf-8", newline=chr(10)) as f:
        json.dump(results, f, indent=1)
    with open(os.path.join(REPORTS, "REPORT.md"), "w", encoding="utf-8", newline=chr(10)) as f:
        f.write(text)
    done = sum(1 for r in results if r.get("golden") == "match")
    print(f"{done} of {len(PARTS)} match ({len(results)} with a result; {len(HOLDS)} on hold for SolidCraft fixes)")
    results = [r for r in results if r["part"] not in HOLDS]
    for line in gates_summary(results):
        if line.startswith("| G"):
            print(line)
    for line in tiers_summary(results):
        if line.startswith("| ") and not line.startswith("| Tier"):
            print(line)
    unmet = [r for r in results if r["part"] in NOT_YET]
    if unmet:
        ready = [r["part"] for r in unmet if passes(r)]
        print(f"tier U: {len(ready)} of {len(unmet)} pass every gate now{': ' + ', '.join(ready) if ready else ''} (golden/not_yet.json)")
    if STYLE != "standard" or ARRIVES:
        usual = {r["part"] for r in committed_results() if r.get("golden") == "match"}
        lost = [r["part"] for r in results if r.get("golden") != "match" and r["part"] in usual]
        print(f"match in master's committed results (standard mesh) but not {ARRIVES or f'on {STYLE}'}: {', '.join(lost) or 'none'}")
        return
    more = more_long_dims(results, committed_results())
    if more:
        print("more long dimensions than in master's committed results: " + ", ".join(f"{n} {a} → {b}" for n, a, b in more))


if __name__ == "__main__":
    main()
