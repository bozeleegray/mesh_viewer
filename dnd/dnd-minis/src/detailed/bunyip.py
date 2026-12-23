"""Bunyip, Large, 50 mm base: the lurking water-monster of Australian billabong folklore, heard booming
from swamps and reedbeds at night. A heavy, seal-bodied, shaggy beast heaves itself out of a still
billabong onto a rocky bank, its broad webbed and clawed fore-flippers planted on the stones, its
dog-like muzzle open to bellow, with a pair of walrus tusks, small ears and a dripping mane. Its rump
and a flat paddle tail are still in the water behind it, among clumps of reeds and ripple rings.

Built directly as one signed-distance field in the 50 mm frame: a pitched body ellipsoid with a noise
fur texture, a shaggy neck mane, a dog-like head with an open lower jaw, tusks, eyes and ears, two
thick fore-limbs ending in flat webbed flipper-paws with claws, a pool slab with ripple tori, reed
clumps and bank boulders.

Base (rocky): the swapped-in 50 mm ground.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.undead import Tube

META = {"name": "Bunyip", "diam": 50.0, "size": "L", "height": 22.0, "color": (58, 52, 40)}
TAGS = {"category": "monster", "race": "bunyip", "creature_type": "monstrosity", "role": "lurker",
        "weapons": ["bite", "tusks", "claws"], "gear": [], "armor": "none",
        "features": ["tusks", "flippers", "shaggy", "billabong", "reeds"],
        "pose": "heaving out of the water, bellowing"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=2041):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 22.0), config.vox(0.1))
    nz = Noise3(0.9, seed)
    fine = Noise3(0.35, seed + 1)
    fur = lambda X, Y, Z: 0.35 * nz(X, Y, Z) + 0.12 * fine(X, Y, Z)
    W = H + 1.0  # water surface
    # billabong pool behind, bank boulders in front
    f.add(_FlatEllipse(np.array([0.0, 7.0, H + 0.5]), np.array([1.0, 0, 0]), np.array([0, 1.0, 0]),
                       np.array([0, 0, 1.0]), 17.0, 13.0, 0.5), k=0.6)
    for (x, y, rr) in ((0.0, 7.0, 6.5), (0.0, 7.0, 10.0), (-9.0, 14.0, 2.6), (8.0, 15.0, 3.0)):
        f.add(Torus(np.array([x, y, W]), np.array([0, 0, 1.0]), rr, 0.28), k=0.15)  # ripples
    cn = lambda X, Y, Z: 0.25 * nz(X, Y, Z)
    for (x, y, a, b, c) in ((-7.5, -9.0, 4.0, 3.2, 2.0), (6.5, -10.0, 4.2, 3.0, 2.2), (0.0, -12.5, 5.0, 3.0, 1.4),
                            (-13.0, -2.0, 3.0, 2.6, 1.6), (13.0, -3.0, 2.8, 2.4, 1.5)):
        f.add(Displace(Ellipsoid(np.array([x, y, H + 0.3]), (a, b, c)), cn, 0.3), k=0.6)
    # body: heaving forward and up out of the water
    bc = np.array([0.0, 4.0, H + 5.5])
    f.add(Displace(Ellipsoid(bc, (6.4, 9.5, 5.2), rot_matrix(-14, 0, 0)), fur, 0.5), k=0.5)
    f.add(Displace(Ellipsoid(np.array([0.0, -3.0, H + 8.6]), (5.6, 5.2, 5.0)), fur, 0.5), k=1.2)  # chest
    hc = np.array([0.0, -8.6, H + 15.2])
    # shaggy neck with a dripping mane
    f.add(Displace(Cone(np.array([0.0, -3.5, H + 10.0]), hc + np.array([0, 1.4, -0.8]), 4.2, 2.8), fur, 0.5), k=1.0)
    for i in range(9):
        t = i / 8
        p = np.array([0.0, -1.5, H + 12.5]) + (hc + np.array([0, 2.2, 1.2]) - np.array([0.0, -1.5, H + 12.5])) * t
        for sx in (-1, 1):
            q = p + np.array([sx * 2.6, 0.6, 0])
            f.add(Cone(q, q + np.array([sx * 1.2, 0.8, -2.6]), 0.7, 0.42), k=0.35)  # mane lock
    # head: domed skull, dog-like muzzle, open jaw
    M = rot_matrix(-8, 0, 0)
    f.add(Displace(Ellipsoid(hc, (3.2, 3.6, 2.9), M), fur, 0.4), k=0.6)
    f.add(Cone(hc + np.array([0, -2.0, -0.3]), hc + np.array([0, -6.2, -0.9]), 2.3, 1.55), k=0.6)  # muzzle
    f.add(Sphere(hc + np.array([0, -6.3, -0.7]), 1.6), k=0.3)
    f.add(Sphere(hc + np.array([0, -6.9, -0.3]), 0.9), k=0.2)  # nose pad
    for sx in (-1, 1):
        f.sub(Sphere(hc + np.array([sx * 0.55, -7.6, -0.2]), 0.32), k=0.05)  # nostril
    f.sub(Ellipsoid(hc + np.array([0, -4.6, -2.3]), (1.8, 2.6, 0.55), rot_matrix(-12, 0, 0)), k=0.15)  # mouth gape
    f.add(Cone(hc + np.array([0, -1.6, -2.4]), hc + np.array([0, -5.6, -3.7]), 1.8, 1.2), k=0.4)  # lower jaw
    for sx in (-1, 1):
        e = hc + np.array([sx * 1.9, -2.4, 0.9])
        f.add(Sphere(e, 0.75), k=0.15)  # eye
        f.add(Torus(e + np.array([sx * 0.2, -0.3, 0]), _n((sx, -1.0, 0.2)), 0.72, 0.2), k=0.1)  # brow ring
        ea = hc + np.array([sx * 2.4, 1.6, 2.0])
        f.add(Cone(ea, ea + np.array([sx * 1.3, 1.2, 1.2]), 0.9, 0.5), k=0.3)  # small ear
        t0 = hc + np.array([sx * 1.1, -5.0, -3.4])
        f.add(Tube([t0, t0 + np.array([sx * 0.5, -0.9, -1.6]), t0 + np.array([sx * 0.5, -1.9, -2.8])],
                   [0.55, 0.45, 0.32]), k=0.1)  # walrus tusk
    HEAD_TOP = float(hc[2] + 2.9 - H)
    # fore-limbs ending in webbed flipper-paws planted on the bank
    for sx in (-1, 1):
        sh = np.array([sx * 4.4, -3.4, H + 7.0])
        el = np.array([sx * 6.8, -6.2, H + 4.4])
        wr = np.array([sx * 7.0, -9.2, H + 2.3])
        f.add(Displace(Tube([sh, el, wr], [2.4, 1.8, 1.3]), fur, 0.4), k=0.8)
        pc = wr + np.array([sx * 0.3, -1.6, -0.4])
        f.add(_FlatEllipse(pc, np.array([1.0, 0, 0]), np.array([0, 1.0, 0]), np.array([0, 0, 1.0]), 2.4, 2.1, 0.5), k=0.6)
        for j in range(4):
            a = math.radians(-50 + j * 33) * sx
            d = np.array([math.sin(a), -math.cos(a), -0.25])
            c0 = pc + d * 1.6
            f.add(Cone(c0, c0 + d * 1.5 + np.array([0, 0, -0.5]), 0.42, 0.28), k=0.1)  # claw
    # flat paddle tail breaking the surface behind
    tb = np.array([0.0, 14.0, W])
    f.add(Cone(np.array([0.0, 11.0, H + 2.5]), tb + np.array([0, 2.0, 0.6]), 2.4, 1.2), k=0.8)
    f.add(_FlatEllipse(tb + np.array([0, 4.2, 1.0]), np.array([1.0, 0, 0]), _n((0, 1.0, 0.2)), _n((0, -0.2, 1.0)),
                       3.4, 2.4, 0.7), k=0.6)
    # reed clumps at the water's edge
    rng = np.random.default_rng(seed)
    for (cx, cy) in ((-14.0, 8.0), (14.5, 6.0), (-6.0, 18.5), (9.0, 18.0)):
        f.add(Ellipsoid(np.array([cx, cy, W]), (2.2, 2.0, 0.9)), k=0.4)
        for j in range(6):
            a = rng.uniform(0, 2 * math.pi)
            p = np.array([cx + math.cos(a) * 1.0, cy + math.sin(a) * 1.0, W])
            hgt = rng.uniform(6.0, 10.0)
            lean = np.array([math.cos(a), math.sin(a), 0]) * rng.uniform(0.8, 1.8)
            top = p + lean + np.array([0, 0, hgt])
            f.add(Tube([p, p + lean * 0.4 + np.array([0, 0, hgt * 0.5]), top], [0.48, 0.42, 0.34]), k=0.1)
            if j % 2 == 0:
                f.add(Ellipsoid(top - lean * 0.15 + np.array([0, 0, -1.2]), (0.7, 0.7, 1.4)), k=0.2)  # bulrush head
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.4)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 2.0]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Crown of the head above the base top."""
    return HEAD_TOP
