"""Build golden parts and print what each made: `python -I golden/check_parts.py [part ...]`.

Each must make exactly one closed body; its volume and box are printed for checking against the
numbers worked out by hand.
"""
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import parts  # noqa: E402
from run import CLI  # noqa: E402

names = sys.argv[1:] or list(parts.PARTS)
parts.main()
bad = 0
for n in names:
    done = subprocess.run([CLI, "eval", os.path.join(HERE, n, "part.json")], capture_output=True, text=True, encoding="utf-8")
    try:
        d = json.loads(done.stdout)
        b = d["bodies"]
        box = b[0]["bbox"]
        size = [round(box["max"][k] - box["min"][k], 3) for k in range(3)]
        ok = len(b) == 1 and b[0].get("closed", True)
        bad += not ok
        print(f"{'ok ' if ok else 'BAD'} {n}: {len(b)} body, volume {d['total']['volume_mm3']:.2f}, size {size}, faces {b[0].get('face_types')}")
    except Exception:
        bad += 1
        print(f"BAD {n}: {(done.stderr or done.stdout).strip()[-300:]}")
sys.exit(1 if bad else 0)
