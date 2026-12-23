"""Build golden parts from their definitions and print what each made:
`python -I golden/check_parts.py [part ...]`. For checking a new definition before it is frozen
with golden/freeze.py; the tests themselves use the frozen originals.

Each must make as many closed bodies as it says (one, but in tier G); its volume and box are printed for checking against the
numbers worked out by hand.
"""
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "definitions"))
import parts  # noqa: E402
from run import CLI, OUT  # noqa: E402

names = sys.argv[1:] or list(parts.PARTS)
bad = 0
for n in names:
    script = os.path.join(OUT, n, "build.json")
    os.makedirs(os.path.dirname(script), exist_ok=True)
    with open(script, "w", encoding="utf-8") as f:
        json.dump({"commands": parts.PARTS[n]["steps"]}, f)
    done = subprocess.run([CLI, "eval", script], capture_output=True, text=True, encoding="utf-8")
    try:
        d = json.loads(done.stdout)
        b = d["bodies"]
        box = b[0]["bbox"]
        size = [round(box["max"][k] - box["min"][k], 3) for k in range(3)]
        ok = len(b) == parts.PARTS[n]["bodies"] and all(x.get("closed", True) for x in b)
        bad += not ok
        print(f"{'ok ' if ok else 'BAD'} {n}: {len(b)} bod{"y" if len(b) == 1 else "ies"}, volume {d['total']['volume_mm3']:.2f}, size {size}, faces {b[0].get('face_types')}")
    except Exception:
        bad += 1
        print(f"BAD {n}: {(done.stderr or done.stdout).strip()[-300:]}")
sys.exit(1 if bad else 0)
