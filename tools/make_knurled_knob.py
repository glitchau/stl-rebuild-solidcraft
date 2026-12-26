"""Write the STL of the test case rebuild-knurled-knob: a knob with a diamond knurl, made from its sizes.

    python -I tools/make_knurled_knob.py [out.stl]

A 30 mm head, 12 mm high, on an 18 mm hub, 8 mm high, with an 8 mm hole through both. Round the head run
36 V grooves each way, 0.8 mm deep, each a turn in 144 mm. At the head's foot a left groove starts halfway
between two right ones, so the two don't meet there. The mesh's edges follow the grooves and the teeth.
"""
import math
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = sys.argv[1] if len(sys.argv) > 1 else os.path.join(HERE, '..', 'stl-rebuild', 'tests', 'stl', 'knurled-knob.stl')

TEETH, PER, LEAD = 36, 4, 144.0  # grooves each way, facets for each, mm a turn
HEAD, DEPTH, FOOT, TOP = 15.0, 0.8, 8.0, 20.0
HUB, HOLE = 9.0, 4.0
AROUND = TEETH * PER
PASSED = TEETH * (TOP - FOOT) / LEAD  # grooves passed from the head's foot to its top
ROWS = round(PASSED * PER)


def radius(i, j):
    """The head's radius `i` facets round and `j` rows up: the deeper of the two grooves there."""
    def groove(x):
        return HEAD - DEPTH + 2 * DEPTH * abs(x - round(x))
    turn, up = i / PER, PASSED * j / ROWS
    return min(groove(turn - up), groove(turn + up + 0.5))


def at(r, i, z):
    t = 2 * math.pi * i / AROUND
    return (r * math.cos(t), r * math.sin(t), z)


def main():
    tris = []

    def quad(a, b, c, d):
        tris.extend([(a, b, c), (a, c, d)])

    def height(j):
        return FOOT + (TOP - FOOT) * j / ROWS

    for i in range(AROUND):
        k = (i + 1) % AROUND
        for j in range(ROWS):
            a, b = at(radius(i, j), i, height(j)), at(radius(k, j), k, height(j))
            c, d = at(radius(k, j + 1), k, height(j + 1)), at(radius(i, j + 1), i, height(j + 1))
            # Split along the groove or the tooth that crosses it.
            middle = radius(i + 0.5, j + 0.5)
            if abs(radius(i, j) + radius(k, j + 1) - 2 * middle) <= abs(radius(k, j) + radius(i, j + 1) - 2 * middle):
                quad(a, b, c, d)
            else:
                quad(b, c, d, a)
        quad(at(radius(i, ROWS), i, TOP), at(radius(k, ROWS), k, TOP), at(HOLE, k, TOP), at(HOLE, i, TOP))
        quad(at(HUB, i, FOOT), at(HUB, k, FOOT), at(radius(k, 0), k, FOOT), at(radius(i, 0), i, FOOT))
        quad(at(HUB, i, 0.0), at(HUB, k, 0.0), at(HUB, k, FOOT), at(HUB, i, FOOT))
        quad(at(HOLE, i, 0.0), at(HOLE, k, 0.0), at(HUB, k, 0.0), at(HUB, i, 0.0))
        quad(at(HOLE, k, 0.0), at(HOLE, i, 0.0), at(HOLE, i, TOP), at(HOLE, k, TOP))
    with open(OUT, 'wb') as f:
        f.write(b'\0' * 80 + struct.pack('<I', len(tris)))
        for t in tris:
            f.write(struct.pack('<12f', 0, 0, 0, *(v for p in t for v in p)) + b'\0\0')
    print(os.path.normpath(OUT), len(tris), 'triangles')


if __name__ == '__main__':
    main()
