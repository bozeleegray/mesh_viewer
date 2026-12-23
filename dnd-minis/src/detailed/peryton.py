"""Peryton, Large, 50 mm base: the stag-headed winged beast of the medieval bestiaries (said to cast the
shadow of a man), rearing on a rocky eyrie with great feathered wings raised half open, a forefoot lifted
with talons spread, and the head of a stag crowned with a towering rack of antlers, bellowing.

Built on the Griffon (`griffon.py`: lion-kit body scaled x1.9, eagle forefeet with talons, feathered
wings on humerus/forearm/hand bones, a hackle ruff, a tufted tail, and the rocky eyrie with a nest). The
eagle head is swapped for a stag's (`griffon.eagle_head_ops` patched): a long, narrow skull and muzzle
with a rounded nose pad and flared nostrils, the jaw dropped in a bellow, large eyes with preorbital
pits, long cupped ears set back, and a heavy pair of branching antlers. Each antler has a main beam
sweeping back and up, brow, bez and trez tines forward, and a crown of three points at the top,
with rough burrs at the base.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere
from detailed import griffon
from detailed.folk import Torus
from detailed.undead import Tube

META = {"name": "Peryton", "diam": 50.0, "size": "L", "height": 30.0, "color": (120, 96, 72)}
TAGS = {"category": "monster", "race": "peryton", "creature_type": "monstrosity", "role": "predator",
        "weapons": ["antlers", "talons"], "gear": [], "armor": "none",
        "features": ["stag head", "antlers", "feathered wings", "talons", "tail"], "pose": "rearing, wings raised, bellowing"}


def stag_head_ops(c, R):
    """Stag head with antlers in the head frame (local -Y forward). Returns ops."""
    P = lambda q: c + R @ np.asarray(q, float)  # noqa: E731
    E = lambda q, r: Ellipsoid(P(q), r, R)  # noqa: E731
    rf = config.r_feature
    ops = [("add", E((0, 0.3, 0.3), (1.2, 1.55, 1.2)), 0.0),  # skull
           ("add", Cone(P((0, -0.6, 0.0)), P((0, -3.0, -0.55)), 0.95, 0.55), 0.5),  # long muzzle
           ("add", E((0, -3.0, -0.5), (0.58, 0.5, 0.48)), 0.2),  # nose pad
           ("add", Cone(P((0, -0.4, -0.75)), P((0, -2.7, -1.6)), 0.6, 0.35), 0.3)]  # dropped lower jaw (bellow)
    for sx in (-1, 1):
        ops += [("sub", Sphere(P((sx * 0.28, -3.35, -0.45)), rf(0.16)), 0.03),  # nostrils
                ("add", Sphere(P((sx * 0.85, -0.7, 0.45)), 0.32), 0.05),  # eye
                ("sub", Sphere(P((sx * 0.85, -1.25, 0.2)), rf(0.16)), 0.03),  # preorbital pit
                ("add", E((sx * 0.75, -0.75, 0.75), (0.45, 0.55, 0.2)), 0.1)]  # brow
        e0 = P((sx * 1.0, 0.9, 0.9))  # long cupped ears, set back
        ops.append(("add", Cone(e0, P((sx * 2.4, 1.6, 1.3)), 0.5, rf(0.26)), 0.1))
        ops.append(("sub", Sphere(P((sx * 1.75, 1.15, 1.0)) + R @ np.array([0, -0.3, 0.1]), 0.32), 0.05))
        # antler: main beam sweeping back and up with tines forward and a crown
        b0 = P((sx * 0.7, 0.4, 1.3))
        b1 = P((sx * 1.6, 0.9, 3.0))
        b2 = P((sx * 2.4, 1.6, 5.2))
        b3 = P((sx * 2.6, 1.8, 7.2))
        ops.append(("add", Torus(b0 + R @ np.array([0, 0, 0.15]), R @ np.array([sx * 0.3, 0.2, 1.0]), 0.42, rf(0.2)), 0.05))  # burr
        ops.append(("add", Tube([b0, b1, b2, b3], [0.42, 0.38, 0.32, 0.28]), 0.1))
        for a, d in ((b0 + (b1 - b0) * 0.3, (sx * 0.2, -1.6, 0.7)), (b1, (sx * 0.3, -1.6, 1.0)), (b2 + (b1 - b2) * 0.2, (sx * 0.4, -1.5, 1.2))):
            ops.append(("add", Cone(a, a + R @ np.array(d), 0.3, rf(0.2)), 0.06))  # brow, bez, trez tines
        for d in ((sx * 0.6, -0.8, 1.4), (sx * 0.9, 0.5, 1.3), (-sx * 0.3, -0.2, 1.6)):
            ops.append(("add", Cone(b3, b3 + R @ np.array(d), 0.26, rf(0.18)), 0.05))  # crown points
    return ops


def build(seed=1499):
    orig = (griffon.eagle_head_ops, dict(griffon.META))
    try:
        griffon.eagle_head_ops = stag_head_ops
        griffon.META.update(META)
        m = griffon.build(seed)
    finally:
        griffon.eagle_head_ops = orig[0]
        griffon.META.clear()
        griffon.META.update(orig[1])
    return m


def measure_height(m):
    return griffon.measure_height(m)
