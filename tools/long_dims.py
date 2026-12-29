"""Count a design's sketch dimensions that have more decimal places than a person types (issue #15).

    python -I tools/long_dims.py DESIGN.sc [...]      the counts, and each long dimension

A dimension is long when its value in mm is not a whole number of hundredths. Angles and driven
dimensions are left out. golden/run.py (gate G9) and tools/user_runs.py count with this too.
"""
import json
import sys
import zipfile

# A typed value is saved with the solver's last-digit noise, under a billionth of a millimetre. A
# value further off than this is long: 0.999993 was measured, not typed. The plugin's own limit is
# the same (`long` in crates/stlr-plugin/src/dimensions.rs).
NOISE = 1e-9


def is_long(value):
    return abs(value - round(value, 2)) > NOISE


def listed_values(path):
    """Each sketch dimension of a saved design that sets a length: its feature, type and value in mm."""
    with zipfile.ZipFile(path) as z:
        features = json.loads(z.read("document.json"))["features"]
    out = []
    for f in features:
        sketch = f.get("sketch")
        if not isinstance(sketch, dict):
            continue
        for c in sketch.get("constraints", []):
            value = c.get("value")
            if c.get("type") == "angle" or c.get("driven") or not isinstance(value, (int, float)):
                continue
            out.append({"feature": f.get("name") or f.get("id"), "type": c["type"], "value": round(value, 9), "long": is_long(value)})
    return out


def count(path):
    """{"total": dimensions, "long": [{"feature", "type", "value"}, ...]} for a saved design."""
    dims = listed_values(path)
    return {"total": len(dims), "long": [{k: d[k] for k in ("feature", "type", "value")} for d in dims if d["long"]]}


def listed(long, most=8):
    """The long dimensions in words, the first `most` of them."""
    words = "; ".join(f"{d['feature']} {d['type'].replace('_', ' ')} {d['value']}" for d in long[:most])
    return words + (f"; and {len(long) - most} more" if len(long) > most else "")


def main():
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    for path in sys.argv[1:]:
        dims = count(path)
        print(f"{path}: {len(dims['long'])} of {dims['total']} long")
        for d in dims["long"]:
            print(f"  {d['feature']}: {d['type']} {d['value']}")


if __name__ == "__main__":
    main()
