"""Umibozu, Large, 50 mm base: the sea-monk yokai of Japanese folklore, a vast, smooth, dark shape that
rises from calm night seas to capsize boats. Its huge bald head and sloping shoulders loom out of the
swell with two great round glowing eyes and no other face. One immense arm reaches toward a small
fishing boat, demanding a bucket so it can fill the boat with water.

Built from scratch on the SDF primitives:
- Body: a smooth, monk-like dome of a head merging into broad sloping shoulders and a chest that sink
  into the water, with seawater streaming in rivulets down its sides.
- Face: two huge round eyes in shallow sockets with heavy lids, and a faint, wide, closed mouth line.
- Arm: one long arm rising from the sea with a huge four-fingered hand reaching for the boat.
- Sea: a solid swell slab to the waterline with rolling crests, foam rings where the body breaks the
  surface, and splash spurs.
- Boat: a small wooden fishing boat with planked sides, a mast stub, a dropped oar, and a wooden
  bucket floating beside it.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere
from detailed.canine import _n
from detailed.folk import Torus
from detailed.undead import Tube

META = {"name": "Umibozu", "diam": 50.0, "size": "L", "height": 28.0, "color": (52, 60, 70)}
TAGS = {"category": "monster", "race": "umibozu", "creature_type": "elemental", "role": "omen",
        "weapons": ["slam"], "gear": [], "armor": "none",
        "features": ["giant bald head", "glowing eyes", "sea", "boat", "reaching hand"],
        "pose": "rising from the sea, reaching for a boat"}
HEAD_TOP = None


def build(seed=1650):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.12)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    W = H + 3.0  # waterline
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 32.0), h)
    # ---- body: dome head merging into sloping shoulders, sinking into the sea
    hc = np.array([0.0, 5.0, W + 19.0])
    f.add(Ellipsoid(hc, (6.4, 6.0, 7.2)), k=0.0)  # dome head
    f.add(Ellipsoid(np.array([0.0, 6.0, W + 8.0]), (11.0, 7.4, 9.0)), k=4.0)  # shoulders and chest
    f.add(Ellipsoid(np.array([0.0, 6.5, W + 1.0]), (12.5, 8.4, 4.0)), k=2.0)  # bulk at the waterline
    # streaming water rivulets
    nz = Noise3(0.5, seed + 2)
    for j in range(10):
        a = math.pi * (-0.15 + 1.3 * j / 9)
        if abs(math.cos(a)) < 0.6:
            continue  # keep the face clear
        x0 = math.cos(a) * 6.0
        y0 = 5.0 - math.sin(a) * 5.6
        top = np.array([x0, y0, W + 22.0 - abs(math.cos(a)) * 4.0])
        pts = [top, np.array([x0 * 1.35, y0 - 0.8, W + 12.0]), np.array([x0 * 1.75, y0 - 1.0, W + 4.0])]
        f.add(Tube(pts, [rf(0.3), rf(0.34), rf(0.38)]), k=0.12)
    # face: great round eyes, heavy lids, faint mouth line
    fwd = np.array([0, -1.0, 0])
    for sx in (-1, 1):
        ec = hc + np.array([sx * 2.4, -5.0, 0.4])
        f.sub(Sphere(ec + np.array([0, -0.4, 0]), 1.9), k=0.4)
        f.add(Sphere(ec + np.array([0, 0.5, 0]), 1.6), k=0.1)  # glowing eye
        f.add(Ellipsoid(ec + np.array([0, -0.6, 1.5]), (2.0, 0.8, 0.5)), k=0.3)  # heavy lid
    f.sub(Ellipsoid(hc + np.array([0, -5.6, -3.4]), (2.6, 0.5, 0.18)), k=0.1)  # faint mouth line
    # reaching arm and hand
    sh = np.array([9.0, 2.0, W + 10.0])
    el = np.array([12.4, -4.0, W + 9.0])
    wr = np.array([10.0, -10.0, W + 7.0])
    f.add(Tube([sh, (sh + el) / 2 + np.array([0.6, 0, 0.6]), el, wr], [3.2, 2.6, 2.2, 1.7]), k=1.0)
    palm = wr + np.array([-1.2, -1.6, -0.4])
    f.add(Ellipsoid(palm, (2.0, 1.4, 0.9)), k=0.6)
    for j in range(4):
        a = math.radians(-60 + 30 * j)
        d = np.array([math.sin(a), -math.cos(a) * 0.8, -0.6])
        b = palm + d * 1.2
        mid = b + d * 1.6 + np.array([0, 0, 0.4])
        tip = mid + d * 1.2 + np.array([0, 0, -0.8])
        f.add(Tube([b, mid, tip], [0.75, 0.6, 0.5]), k=0.3)  # thick fingers, curling down
    # ---- sea: swell slab, crests, foam rings, splash spurs
    wn = Noise3(2.4, seed + 3)
    wave = lambda X, Y, Z: -0.5 * np.sin(X * 0.4 + Y * 0.2) - 0.35 * wn(X, Y, Z)  # noqa: E731
    f.add(Displace(Box(np.array([0, 0, (H - 0.6 + W) / 2]), np.array([R_top, R_top, (W - H + 0.6) / 2]), 0.3), wave, 0.9), k=0.6)
    fn = Noise3(0.6, seed + 6)
    for c, r in ((np.array([0.0, 6.5, W + 0.2]), 13.0), (np.array([12.0, -1.0, W + 0.2]), 3.6)):
        f.add(Displace(Torus(c, (0, 0, 1.0), r, 0.7), lambda X, Y, Z: 0.2 * fn(X, Y, Z), 0.25), k=0.4)  # foam
    for j in range(16):
        a = 2 * math.pi * j / 16 + rng.uniform(0, 0.3)
        b = np.array([math.cos(a) * 12.6, 6.5 + math.sin(a) * 8.6, W])
        if np.hypot(b[0], b[1]) > R_top - 2.0:
            continue
        f.add(Cone(b, b + np.array([math.cos(a) * 1.2, math.sin(a) * 1.0, rng.uniform(1.0, 2.2)]), 0.5, rf(0.3)), k=0.2)
    # ---- boat, oar, bucket
    bc = np.array([-6.0, -14.0, W + 1.0])
    f.add(Ellipsoid(bc, (5.6, 2.2, 1.4)), k=0.2)  # hull
    f.sub(Ellipsoid(bc + np.array([0, 0, 1.0]), (5.0, 1.7, 1.2)), k=0.1)  # open hull
    f.add(Box(bc + np.array([0, 0, 0.5]), np.array([0.3, 1.9, 0.3]), 0.05), k=0.05)  # thwart
    f.add(Cone(bc + np.array([1.6, 0, 0.3]), bc + np.array([1.4, 0, 4.0]), 0.3, 0.26), k=0.05)  # mast stub
    f.add(Cone(bc + np.array([-3.6, 1.8, 0.6]), bc + np.array([-7.0, 4.6, -0.2]), 0.25, 0.25), k=0.05)  # dropped oar
    f.add(Ellipsoid(bc + np.array([-7.2, 4.8, -0.2]), (0.9, 0.5, 0.18)), k=0.05)  # blade
    bk = np.array([4.0, -16.6, W + 0.4])
    f.add(Cone(bk - np.array([0, 0, 0.6]), bk + np.array([0, 0, 0.7]), 0.9, 1.1), k=0.05)  # bucket
    f.sub(Cone(bk, bk + np.array([0, 0, 0.9]), 0.7, 0.85), k=0.05)
    f.add(Torus(bk + np.array([0, 0, 0.5]), (0, 1.0, 0), 1.1, 0.22), k=0.03)  # handle
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(hc[2] + 7.2 - H)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP
