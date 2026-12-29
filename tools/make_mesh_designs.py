"""Write the designs that test cases start from: STLs opened or inserted in SolidCraft, and an earlier
design of an STL, saved as .sc files in stl-rebuild/tests/designs.

    python -I tools/make_mesh_designs.py [path to solidcraft-cli]
"""
import json
import math
import os
import struct
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
STL = os.path.join(ROOT, 'stl-rebuild', 'tests', 'stl')
OUT = os.path.join(ROOT, 'stl-rebuild', 'tests', 'designs')
CLI = sys.argv[1] if len(sys.argv) > 1 else os.path.join(
    ROOT, '..', 'solidcraft-0.52.0', 'app', 'solidcraft-0.52.0-windows-x64-portable', 'solidcraft-cli.exe')


def sphere(path, radius=20.0, rings=100, segments=100):
    """A closed UV sphere of 2 * segments * (rings - 1) triangles, as binary STL."""
    def p(i, j):
        t = math.pi * i / rings
        f = 2 * math.pi * j / segments
        return (radius * math.sin(t) * math.cos(f), radius * math.sin(t) * math.sin(f), radius * math.cos(t))
    tris = []
    for i in range(rings):
        for j in range(segments):
            a, b, c, d = p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1)
            if i > 0:
                tris.append((a, b, d))
            if i < rings - 1:
                tris.append((b, c, d))
    with open(path, 'wb') as f:
        f.write(b'\0' * 80 + struct.pack('<I', len(tris)))
        for t in tris:
            f.write(struct.pack('<3f', 0, 0, 0))
            for v in t:
                f.write(struct.pack('<3f', *v))
            f.write(b'\0\0')
    return len(tris)


def fine_block(path, mirrored=False):
    """A 60 x 40 x 20 mm block without two opposite corners, in triangles of 1 mm: over 16,384 of them.
    Its mirror image has the same box, volume, area and centre of mass, and is another part."""
    def solid(x, y, z):
        x = 59 - x if mirrored else x
        inside = 0 <= x < 60 and 0 <= y < 40 and 0 <= z < 20
        return inside and not (x < 15 and y < 10) and not (x >= 45 and y >= 30)
    tris = []
    for x in range(60):
        for y in range(40):
            for z in range(20):
                for axis in range(3) if solid(x, y, z) else ():
                    for side in (0, 1):
                        beside = [x, y, z]
                        beside[axis] += 2 * side - 1
                        if solid(*beside):
                            continue
                        at = [x, y, z]
                        at[axis] += side
                        u, v = (axis + 1) % 3, (axis + 2) % 3
                        corners = []
                        for i, j in ((0, 0), (1, 0), (1, 1), (0, 1)) if side else ((0, 0), (0, 1), (1, 1), (1, 0)):
                            c = list(at)
                            c[u] += i
                            c[v] += j
                            corners.append(c)
                        a, b, c, d = corners
                        tris += [(a, b, c), (a, c, d)]
    with open(path, 'wb') as f:
        f.write(b'\0' * 80 + struct.pack('<I', len(tris)))
        for t in tris:
            f.write(struct.pack('<12fH', 0, 0, 0, *(k for p in t for k in p), 0))
    return len(tris)


def make(name, steps):
    with tempfile.TemporaryDirectory() as tmp:
        script = os.path.join(tmp, 'steps.json')
        with open(script, 'w', encoding='utf-8') as f:
            json.dump(steps, f)
        out = os.path.join(OUT, name)
        subprocess.run([CLI, 'run', script, '--quiet', '--save', out], check=True)
        print(name, os.path.getsize(out), 'bytes')


def make_rebuilt(name, stl, program=None, steps=()):
    """A design the plugin itself made (dist/, ./build.sh --zip), with `steps` done to it by hand after it."""
    with tempfile.TemporaryDirectory() as tmp:
        cmd = [sys.executable, '-I', os.path.join(HERE, 'rebuild.py'), os.path.join(STL, stl), '--out', tmp]
        if program:
            cmd += ['--program', os.path.join(tmp, 'program.json')]
            with open(cmd[-1], 'w', encoding='utf-8') as f:
                json.dump(program, f)
        subprocess.run(cmd, check=True, env={**os.environ, 'SOLIDCRAFT_CLI': CLI})
        script = os.path.join(tmp, 'steps.json')
        with open(script, 'w', encoding='utf-8') as f:
            json.dump(list(steps), f)
        subprocess.run([CLI, 'run', script, '--in', os.path.join(tmp, stl[:-4] + '.sc'), '--quiet', '--save', os.path.join(OUT, name)], check=True)
        print(name, os.path.getsize(os.path.join(OUT, name)), 'bytes')


def main():
    os.makedirs(OUT, exist_ok=True)
    stl = lambda n: os.path.join(STL, n).replace('\\', '/')
    # File > Open of an STL, as a user does it.
    make('mesh-opened.sc', [{"command": "doc.open", "params": {"path": stl('plate-holes.stl')}}])
    # Two meshes: the one to rebuild must be picked.
    make('mesh-two.sc', [
        {"command": "file.insert_mesh", "params": {"path": stl('plate-holes.stl')}},
        {"command": "file.insert_mesh", "params": {"path": stl('bracket.stl')}},
    ])
    # A mesh and a solid: the solid is not a mesh to rebuild.
    make('mesh-and-box.sc', [
        {"command": "file.insert_mesh", "params": {"path": stl('rounded-plate.stl')}},
        {"command": "solid.box", "params": {"length": 10, "width": 10, "height": 10, "name": "Block"}},
    ])
    # An earlier design of block-pocket.stl in the same place, with the names build.json's Program uses.
    make('block-pocket-built.sc', [
        {"command": "parameters.add", "params": {"name": "base_length", "expression": "60 mm"}},
        {"command": "solid.box", "params": {"length": "base_length", "width": 40, "height": 20, "corner": [0, 0, 0],
                                            "operation": "new", "body_name": "block-pocket", "name": "Block"}},
        {"command": "sketch.create", "params": {"plane": {"face": [5, 32, 20]}, "name": "Pocket 1 sketch"}},
        {"command": "sketch.line", "params": {"points": [[15, 10], [45, 10], [45, 30], [15, 30]], "closed": True}},
        {"command": "sketch.finish", "params": {}},
        {"command": "solid.extrude", "params": {"sketch": "Pocket 1 sketch", "distance": 8, "direction": "negative", "operation": "cut",
                                                "targets": ["block-pocket"], "name": "Pocket 1"}},
    ])
    # A rebuild of double-chamfer.stl that somebody goes on with: one of its two chamfers is made by hand, the other
    # is still missing. Then with both, the part renamed, and with both but moved off the STL.
    rebuilt = [
        {"command": "file.insert_mesh", "params": {"path": stl('double-chamfer.stl'), "name": "Reference: double-chamfer"}},
        {"command": "body.rename", "params": {"body": "double-chamfer", "name": "double-chamfer (STL)"}},
        {"command": "browser.visibility", "params": {"visible": False, "items": ["double-chamfer (STL)"]}},
        {"command": "solid.box", "params": {"length": 40, "width": 30, "height": 20, "corner": [0, 0, 0], "operation": "new",
                                            "body_name": "double-chamfer", "name": "Base"}},
        {"command": "solid.chamfer", "params": {"edges": [[20, 0, 20]], "distance": 5, "name": "Chamfer 1"}},
    ]
    second = {"command": "solid.chamfer", "params": {"edges": [[40, 15, 20]], "distance": 5, "name": "Chamfer 2"}}
    make('chamfer-left.sc', rebuilt)
    # With two sizes of its own: the chamfer's holds when it grows, and the slot's moves it off the part.
    size = lambda n, v: {"command": "parameters.add", "params": {"name": n, "expression": v}}
    make('sizes-by-hand.sc', [size("bevel", "5 mm"), size("inset", "38 mm"), *rebuilt[:-1],
                              {"command": "solid.chamfer", "params": {"edges": [[20, 0, 20]], "distance": "bevel", "name": "Chamfer 1"}},
                              {"command": "solid.box", "params": {"length": 1, "width": 5, "height": 20, "corner": ["inset", 15, 0], "operation": "cut",
                                                                  "targets": ["double-chamfer"], "name": "Slot"}}])
    make('chamfers-made.sc', rebuilt + [second, {"command": "body.rename", "params": {"body": "double-chamfer", "name": "wedge"}}])
    make('chamfers-moved.sc', rebuilt + [second, {"command": "solid.move", "params": {"bodies": ["double-chamfer"], "translate": [7, 0, 0]}}])
    # The plugin's own unfinished design of block-pocket.stl, without its pocket and with a boss it doesn't have, and a
    # note at each. Then the pocket is made by hand, and a second boss that the STL lacks.
    def raised(name, x0, y0, x1, y1, level, height, operation):
        p = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
        return {"id": name, "name": name, "kind": "extrude", "operation": operation, "extent": {"direction": "positive", "distance": height},
                "sketch": {"name": f"{name} sketch", "plane": {"world": "XY", "offset": level}, "loops": [[{"line": [p[i - 1], p[i]]} for i in range(4)]]}}
    block = {"schema": "stl-rebuild.program/1", "units": "mm", "body_name": "block-pocket", "parameters": [],
             "features": [raised("Base", 0, 0, 60, 40, 0.0, 20.0, "new"), raised("Boss 1", 50, 32, 55, 37, 20.0, 5.0, "join")]}
    make_rebuilt('pocket-marked.sc', 'block-pocket.stl', block, [
        {"command": "sketch.create", "params": {"plane": {"face": [5, 25, 20]}, "name": "Pocket sketch"}},
        {"command": "sketch.line", "params": {"points": [[15, 10], [45, 10], [45, 30], [15, 30]], "closed": True}},
        {"command": "sketch.finish", "params": {}},
        {"command": "solid.extrude", "params": {"sketch": "Pocket sketch", "distance": 8, "direction": "negative", "operation": "cut",
                                                "targets": ["block-pocket"], "name": "Pocket"}},
        {"command": "solid.box", "params": {"length": 5, "width": 5, "height": 5, "corner": [3, 3, 20], "operation": "join", "targets": ["block-pocket"], "name": "Boss 2"}},
    ])
    # An STL in inches that was read in millimetres.
    make_rebuilt('inches-as-mm.sc', 'mm-sizes-in-inches.stl')
    # An STL of over 16,384 triangles, hidden by the rebuild that made its design.
    make_rebuilt('fine-block-built.sc', 'fine-block.stl')
    # One of the two bodies of an STL, rebuilt by hand.
    make('body-of-two.sc', [
        {"command": "file.insert_mesh", "params": {"path": stl('two-bodies.stl')}},
        {"command": "solid.box", "params": {"length": 10, "width": 10, "height": 10, "corner": [40, 0, 0], "operation": "new", "body_name": "small"}},
    ])
    with tempfile.TemporaryDirectory() as tmp:
        big = os.path.join(tmp, 'fine-sphere.stl')
        print('fine-sphere.stl', sphere(big), 'triangles')
        make('mesh-too-fine.sc', [{"command": "file.insert_mesh", "params": {"path": big.replace('\\', '/')}}])
    # An STL of over 16,384 triangles that is open in the design, and one that is its mirror image.
    print('fine-block.stl', fine_block(os.path.join(STL, 'fine-block.stl')), 'triangles')
    make('fine-block-opened.sc', [{"command": "doc.open", "params": {"path": stl('fine-block.stl')}}])
    with tempfile.TemporaryDirectory() as tmp:
        other = os.path.join(tmp, 'fine-block.stl')
        fine_block(other, mirrored=True)
        make('fine-block-mirrored.sc', [{"command": "doc.open", "params": {"path": other.replace('\\', '/')}}])


if __name__ == '__main__':
    main()
