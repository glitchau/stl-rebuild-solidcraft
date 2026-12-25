"""Milestone T2's gate: the plugin's tester against SolidCraft's solid, on the goldens.

    python -I golden/tester_check.py [part ...] [--jobs N]

For each golden whose last rebuild matched (golden/out/<part>/result.json), the rebuilt Program
(the reply's `program`) is tested at the STL's test points by the tester (the `tester` example:
cargo build --release -p stlr-core --example tester), and the same points are classified by
SolidCraft against the rebuilt body (`inspect.classify_points`). Points the tester leaves unknown
(blend bands, draft wedges, walls on the shell's thickness) are left out. Prints each part's
agreement and the share left unknown, and the overall agreement; the target is 99.9%.
"""
import concurrent.futures
import json
import os
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
OUT = os.path.join(HERE, "out")
EXE = os.path.join(ROOT, "target", "release", "examples", "tester.exe" if os.name == "nt" else "tester")
CLI = os.environ.get("SOLIDCRAFT_CLI") or os.path.normpath(os.path.join(ROOT, "..", "solidcraft-0.71.0", "cli", "solidcraft-cli-0.71.0-windows-x64", "solidcraft-cli.exe"))
TOL = 0.05


def solidcraft_classes(sc, body, points):
    steps = [{"command": "inspect.classify_points", "params": {"body": body, "points": points[i:i + 256]}} for i in range(0, len(points), 256)]
    with tempfile.TemporaryDirectory() as d:
        script, out = os.path.join(d, "s.json"), os.path.join(d, "o.json")
        with open(script, "w", encoding="utf-8") as f:
            json.dump({"commands": steps}, f)
        done = subprocess.run([CLI, "run", script, "--in", sc, "--results", "--quiet", "--json-out", out], capture_output=True, text=True, encoding="utf-8")
        if done.returncode != 0:
            raise RuntimeError(done.stderr.strip()[-300:])
        with open(out, encoding="utf-8") as f:
            replies = json.load(f)
    return [r["class"] for reply in replies for r in reply["results"]]


def check(part):
    out = os.path.join(OUT, part)
    with open(os.path.join(out, "result.json"), encoding="utf-8") as f:
        result = json.load(f)
    if result.get("golden") != "match":
        return None
    with open(os.path.join(out, f"{part}.json"), encoding="utf-8") as f:
        reply = json.load(f)
    if reply.get("trees"):
        print(f"{part}: left out, it has several bodies", flush=True)
        return None
    if not reply.get("program") or not reply.get("body"):
        return None
    with tempfile.TemporaryDirectory() as d:
        prog = os.path.join(d, "program.json")
        with open(prog, "w", encoding="utf-8") as f:
            json.dump(reply["program"], f)
        done = subprocess.run([EXE, os.path.join(out, f"{part}.stl"), prog, str(TOL)], capture_output=True, text=True, encoding="utf-8")
    if done.returncode != 0:
        return {"part": part, "error": (done.stderr.strip().splitlines() or ["?"])[-1][:200]}
    t = json.loads(done.stdout)
    classes = solidcraft_classes(os.path.join(out, f"{part}.sc"), reply["body"], t["points"])
    known = [(a, b) for a, b in zip(t["tester"], classes) if a != "unknown" and b in ("inside", "outside")]
    agree = sum(1 for a, b in known if (a == "in") == (b == "inside"))
    wrong = [(p, a, b) for p, a, b in zip(t["points"], t["tester"], classes) if a != "unknown" and b in ("inside", "outside") and (a == "in") != (b == "inside")]
    return {"part": part, "route": reply.get("route"), "points": len(t["points"]), "known": len(known), "agree": agree,
            "unknown_share": 1 - len(known) / max(len(t["points"]), 1), "ms": round(t["ms"]), "wrong": wrong[:3]}


def main():
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    args = sys.argv[1:]
    jobs = 1
    if "--jobs" in args:
        k = args.index("--jobs")
        jobs = max(1, int(args[k + 1]))
        del args[k:k + 2]
    if not os.path.isfile(EXE):
        sys.exit(f"{EXE} is missing. Build it first: cargo build --release -p stlr-core --example tester")
    parts = args or sorted(os.listdir(OUT))
    total_known = total_agree = 0
    rows = []
    def safe(part):
        try:
            return check(part)
        except (RuntimeError, OSError, KeyError, ValueError) as e:
            return {"part": part, "error": str(e)[:200]}

    parts = [p for p in parts if os.path.exists(os.path.join(OUT, p, "result.json"))]
    with concurrent.futures.ThreadPoolExecutor(max_workers=jobs) as pool:
        results = list(pool.map(safe, parts))
    for part, r in zip(parts, results):
        if r is None:
            continue
        rows.append(r)
        if "error" in r:
            print(f"{part}: tester error: {r['error']}", flush=True)
            continue
        total_known += r["known"]
        total_agree += r["agree"]
        share = r["agree"] / max(r["known"], 1)
        flag = "" if share >= 0.999 else "  <--"
        print(f"{part}: {100 * share:.2f}% of {r['known']} agree; {100 * r['unknown_share']:.1f}% unknown; {r['ms']} ms{flag}"
              + (f"; e.g. {r['wrong'][0]}" if r["wrong"] else ""), flush=True)
    ok = [r for r in rows if "error" not in r]
    passing = sum(1 for r in ok if r["agree"] >= 0.999 * r["known"])
    print(f"overall {100 * total_agree / max(total_known, 1):.3f}% of {total_known} points; {passing} of {len(ok)} parts at 99.9%; "
          f"{len(rows) - len(ok)} errors")
    with open(os.path.join(HERE, "reports", "tester.json"), "w", encoding="utf-8", newline="\n") as f:
        json.dump(rows, f, indent=1)
    # A run that tested nothing is no pass.
    return 0 if ok and passing == len(rows) else 1


if __name__ == "__main__":
    sys.exit(main())
