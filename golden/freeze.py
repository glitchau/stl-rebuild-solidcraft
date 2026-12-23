"""Add new parts to the frozen golden set: `python -I golden/freeze.py [part ...]`.

The goldens (golden/originals, the stl-rebuild-goldens repository) never change: results are only
comparable while the parts they were measured against stay the same. This script only adds. For
each part defined in golden/definitions/ that the manifest doesn't have yet (or each one named,
which must be new), it:

1. builds the part from its command script with the SolidCraft CLI and saves it as original.sc;
2. checks that it makes as many closed bodies as it says (one, but in tier G);
3. writes parts/NN-<name>/ (original.sc, build.json, design.json, measure.json), numbered after
   the last part, and adds the part to manifest.json with its SHA-256.

An existing part is never rebuilt or overwritten. Afterwards, commit and push in golden/originals,
then commit the submodule's new commit here.
"""
import hashlib
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "definitions"))
import parts as definitions  # noqa: E402
from run import CLI, GOLDENS, cli, several  # noqa: E402


def dump(path, value):
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        json.dump(value, f, indent=1)
        f.write("\n")


def main():
    manifest_path = os.path.join(GOLDENS, "manifest.json")
    with open(manifest_path, encoding="utf-8") as f:
        manifest = json.load(f)
    frozen = {p["name"] for p in manifest["parts"]}
    named = sys.argv[1:]
    again = [n for n in named if n in frozen]
    if again:
        sys.exit(f"already frozen, and goldens never change: {', '.join(again)}. Define a corrected part under a new name.")
    unknown = [n for n in named if n not in definitions.PARTS]
    if unknown:
        sys.exit(f"not defined in golden/definitions: {', '.join(unknown)}")
    new = named or [n for n in definitions.PARTS if n not in frozen]
    if not new:
        print("nothing to add: every defined part is frozen")
        return
    number = max((p["number"] for p in manifest["parts"]), default=0)
    # Parts saved by a newer SolidCraft open fully only in that release or later: record which.
    version = cli("--version").strip().split()[-1]
    for name in new:
        spec = definitions.PARTS[name]
        number += 1
        rel = f"parts/{number:02d}-{name}"
        folder = os.path.join(GOLDENS, *rel.split("/"))
        if os.path.exists(folder):
            sys.exit(f"{folder} exists already")
        os.makedirs(folder)
        build = os.path.join(folder, "build.json")
        original = os.path.join(folder, "original.sc")
        dump(build, {"commands": spec["steps"]})
        cli("run", build, "--quiet", "--save", original)
        measured = os.path.join(folder, "measure-full.json")
        cli("eval", original, "--quiet", "--json-out", measured)
        with open(measured, encoding="utf-8") as f:
            bodies = json.load(f)["bodies"]
        os.remove(measured)
        if len(bodies) != spec["bodies"] or not all(b.get("closed", True) for b in bodies):
            for leftover in os.listdir(folder):
                os.remove(os.path.join(folder, leftover))
            os.rmdir(folder)
            sys.exit(f"{name} makes {len(bodies)} body(ies), not {spec['bodies']} closed: fix its definition first")
        body = bodies[0]
        design = {"name": name, "what": spec["what"], "dims": spec["dims"], "features": spec["features"]}
        kept = [{k: b[k] for k in ("name", "volume_mm3", "area_mm2", "bbox", "face_types", "faces", "edges", "closed") if k in b} for b in bodies]
        if len(bodies) > 1:
            design["bodies"] = len(bodies)
            body = several.together(bodies)
        dump(os.path.join(folder, "design.json"), design)
        dump(os.path.join(folder, "measure.json"), kept if len(bodies) > 1 else kept[0])
        with open(original, "rb") as f:
            sha = hashlib.sha256(f.read()).hexdigest()
        manifest["parts"].append({"number": number, "name": name, "folder": rel, "what": spec["what"], "original_sha256": sha,
                                  "volume_mm3": body["volume_mm3"], "bbox": body["bbox"], "faces": body.get("face_types"),
                                  "solidcraft": version})
        dump(manifest_path, manifest)
        print(f"froze {rel}: volume {body['volume_mm3']:.2f} mm3")
    print(f"Now commit and push in {GOLDENS}, then commit the submodule here. ({CLI})")


if __name__ == "__main__":
    main()
