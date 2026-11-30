"""The M5 agent trial: build each part's named recipe and check that names changed nothing else.

    python -I agent/trial/run_trial.py OUT_DIR STL...

OUT_DIR holds the unnamed runs (tools/rebuild.py --out OUT_DIR). For each STL whose name is in
recipes.json, the reply's own recipe gets the agent's names, is built with the build entry into
OUT_DIR/named, and its check is compared with the unnamed run's: verdict, volumes and deviations
must be identical, and every name asked for must be in the reply.
"""

import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))


def main():
    out, stls = sys.argv[1], sys.argv[2:]
    names = json.load(open(os.path.join(HERE, "recipes.json"), encoding="utf-8"))
    named_dir = os.path.join(out, "named")
    os.makedirs(named_dir, exist_ok=True)
    bad = 0
    for stl in stls:
        part = os.path.splitext(os.path.basename(stl))[0]
        if part not in names:
            continue
        before = json.load(open(os.path.join(out, f"{part}.json"), encoding="utf-8"))
        recipe = dict(before["recipe"], **names[part])
        path = os.path.join(named_dir, f"{part}.recipe.json")
        json.dump(recipe, open(path, "w", encoding="utf-8"), indent=1)
        done = subprocess.run(
            [sys.executable, "-I", os.path.join(ROOT, "tools", "rebuild.py"), stl, "--recipe", path, "--out", named_dir],
            capture_output=True, text=True, encoding="utf-8",
        )
        print(done.stdout.strip())
        after_path = os.path.join(named_dir, f"{part}.json")
        if done.returncode != 0 or not os.path.exists(after_path):
            print(f"  {part}: the named build failed")
            bad += 1
            continue
        after = json.load(open(after_path, encoding="utf-8"))
        problems = []
        for key in ("verdict", "mode"):
            if before.get(key) != after.get(key):
                problems.append(f"{key} {before.get(key)} -> {after.get(key)}")
        if before["check"]["volume_mm3"] != after["check"]["volume_mm3"]:
            problems.append(f"volume {before['check']['volume_mm3']} -> {after['check']['volume_mm3']}")
        if before["check"]["deviation"] != after["check"]["deviation"]:
            problems.append("deviation changed")
        got_features = {f.get("feature") for f in after["features"]}
        problems += [f"feature `{n}` missing" for n in names[part].get("features", {}).values() if n not in got_features]
        got_params = {p["name"] for p in after["parameters"]}
        problems += [f"parameter `{p['name']}` missing" for p in names[part].get("parameters", {}).values() if p.get("name") not in got_params]
        if "body_name" in names[part] and after.get("body") != names[part]["body_name"]:
            problems.append(f"body is {after.get('body')}")
        flex = after.get("flex_test") or {}
        bad_flex = [r["name"] for r in flex.get("results", []) if not r.get("ok")]
        if bad_flex:
            problems.append(f"flex failed: {bad_flex}")
        status = "same check, all names applied" if not problems else "; ".join(problems)
        print(f"  {part}: {status}")
        bad += bool(problems)
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
