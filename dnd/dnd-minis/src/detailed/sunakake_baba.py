"""Sunakake-baba, Medium, 25 mm base: the sand-throwing hag of Japanese folklore (Nara and Hyogo), an old
woman who hides in the trees by lonely shrines and throws sand down on people walking beneath. She crouches
on a crooked branch of an old pine by a shrine path, cackling, one hand flinging a stream of sand that pours
down to the path in a widening plume, the other gripping the trunk; a little bag of sand hangs at her waist,
and sand lies heaped on a stone lantern below.

Built directly as one signed-distance field in the 25 mm frame: a gnarled pine (trunk, roots, a crooked
branch, needle tufts); a crouching old woman (bent back, knobbly knees, bare feet gripping the branch, a
ragged kimono, a sash with a cloth sand bag, wild white hair, a hooked nose, a toothy cackle); the flung sand
as a plume of particles joined into a falling stream down to a sand heap on the path (which also braces the
pose); a small stone lantern.

Base (earth): a shrine path.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Sunakake-baba", "diam": 25.0, "size": "M", "height": 20.0, "color": (150, 130, 110)}
TAGS = {"category": "monster", "race": "sunakake-baba", "creature_type": "fey", "role": "trickster",
        "weapons": [], "gear": ["sand bag"], "armor": "none",
        "features": ["old woman", "throws sand", "lurks in trees", "wild white hair"],
        "pose": "crouched on a pine branch, flinging sand down onto the path"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=2727):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 21.5), config.vox(0.075))
    nz = Noise3(0.6, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    bark = lambda X, Y, Z: 0.12 * nz(X * 1.5, Y * 1.5, Z * 0.5)
    # ---- the old pine
    tc = np.array([5.0, 4.5])
    trunk = spline([np.array([tc[0], tc[1], G - 0.5]), np.array([tc[0] - 0.5, tc[1], G + 7.0]), np.array([tc[0] + 0.3, tc[1] - 0.3, G + 14.0]),
                    np.array([tc[0] - 0.3, tc[1] + 0.2, G + 20.0])], 5)
    n = len(trunk)
    f.add(Displace(Tube(trunk, [1.9 - 0.9 * i / (n - 1) for i in range(n)]), bark, 0.15), k=0.3)
    for a in (-140, -60, 20, 100, 180):
        r = math.radians(a)
        d = np.array([math.cos(r), math.sin(r), 0])
        p0 = np.array([tc[0], tc[1], G + 2.0]) + d * 1.4
        f.add(Displace(Tube(spline([p0, p0 + d * 1.8 + np.array([0, 0, -1.2]), p0 + d * 3.0 + np.array([0, 0, -1.8])], 3), [0.9, 0.75, 0.6, 0.5, 0.42, 0.38, 0.36]), bark, 0.12), k=0.5)
    br = spline([np.array([tc[0] - 0.4, tc[1], G + 11.0]), np.array([2.0, 3.0, G + 11.8]), np.array([-1.5, 1.8, G + 11.2]), np.array([-4.8, 1.2, G + 12.4])], 4)
    nb = len(br)
    f.add(Displace(Tube(br, [1.0 - 0.45 * i / (nb - 1) for i in range(nb)]), bark, 0.1), k=0.4)  # crooked branch
    for p in (br[-1], trunk[-1], trunk[int(n * 0.75)]):  # needle tufts
        for j in range(8):
            a = j * 2 * math.pi / 8
            d = _n(np.array([math.cos(a), math.sin(a), rng.uniform(0.1, 0.6)]))
            f.add(Cone(p, p + d * rng.uniform(1.4, 2.0), rf(0.32), rf(0.27)), k=0.08)
    HEAD_TOP = float(trunk[-1][2] + 2.2 - H)
    # ---- the crouching old woman on the branch
    seat = br[int(nb * 0.55)] + np.array([0, 0, 0.9])
    rag = lambda X, Y, Z: 0.07 * nz(X * 2, Y * 2, Z * 2)
    f.add(Displace(Ellipsoid(seat + np.array([0, 0.2, 0.6]), (1.6, 1.3, 1.2)), rag, 0.08), k=0.4)  # haunches in the kimono
    f.add(Displace(Tube(spline([seat + np.array([0, 0.3, 0.8]), seat + np.array([0, -0.2, 2.6]), seat + np.array([0, -1.4, 3.6])], 3),
                        [1.5, 1.45, 1.4, 1.35, 1.3, 1.2, 1.1]), rag, 0.08), k=0.6)  # bent back
    for sx in (-1, 1):  # knobbly knees up, bare feet gripping the branch
        kn = seat + np.array([sx * 1.0, -1.4, 1.6])
        ft = seat + np.array([sx * 0.8, -1.0, -0.5])
        f.add(Tube([seat + np.array([sx * 0.8, -0.2, 0.4]), kn, ft], [0.6, 0.45, 0.38]), k=0.25)
        f.add(Sphere(kn, 0.5), k=0.12)
        f.add(Ellipsoid(ft + np.array([0, -0.3, -0.1]), (0.4, 0.7, 0.28)), k=0.12)
        for j in range(3):
            f.add(Cone(ft + np.array([-0.25 + 0.25 * j, -0.85, -0.05]), ft + np.array([-0.25 + 0.25 * j, -0.95, -0.55]), rf(0.18), rf(0.16)), k=0.04)  # toes curled over
    f.add(Torus(seat + np.array([0, 0.1, 1.6]), _n(np.array([0, 0.3, 1.0])), 1.45, 0.24), k=0.05)  # sash
    bag = seat + np.array([1.4, -0.6, 0.6])
    f.add(Displace(Ellipsoid(bag, (0.6, 0.55, 0.75)), rag, 0.08), k=0.15)  # cloth sand bag
    f.add(Ellipsoid(bag + np.array([0, 0, 0.75]), (0.35, 0.3, 0.25)), k=0.08)  # its tie
    # head: wild white hair, hooked nose, toothy cackle
    hc = seat + np.array([0, -2.4, 4.3])
    f.add(Cone(seat + np.array([0, -1.4, 3.6]), hc + np.array([0, 0.5, -0.8]), 0.5, 0.5), k=0.25)
    f.add(Ellipsoid(hc, (1.15, 1.25, 1.3)), k=0.2)
    fy = hc[1] - 1.2
    for sx in (-1, 1):
        e = np.array([hc[0] + sx * 0.45, fy + 0.15, hc[2] + 0.25])
        f.sub(Ellipsoid(e, (0.3, 0.22, 0.18)), k=0.05)
        f.add(Sphere(e + np.array([0, 0.08, 0]), 0.16 if rf(0.16) == 0.16 else rf(0.16)), k=0.02)
    f.add(Tube(spline([np.array([0, fy + 0.15, hc[2] + 0.2]), np.array([0, fy - 0.45, hc[2] - 0.1]), np.array([0, fy - 0.35, hc[2] - 0.55])], 2), [0.28, 0.3, 0.28, 0.27, rf(0.26)]), k=0.1)  # hooked nose
    mc = np.array([0, fy + 0.2, hc[2] - 0.75])
    f.sub(Ellipsoid(mc, (0.45, 0.35, 0.25)), k=0.05)  # cackling mouth
    for x in (-0.22, 0.2):
        f.add(Box(mc + np.array([x, 0.15, 0.15]), np.array([0.17, 0.3, 0.32]), 0.05), k=0.03)  # two teeth
    f.add(Ellipsoid(np.array([0, fy + 0.35, hc[2] - 1.2]), (0.45, 0.35, 0.3)), k=0.15)  # pointed chin
    for j in range(15):  # wild white hair
        a = math.radians(-110 + 220 * j / 14 + 90)
        d = np.array([math.cos(a), math.sin(a), 0])
        if d[1] < -0.55:
            continue
        p0 = hc + np.array([d[0] * 0.9, d[1] * 0.9, 0.8])
        p1 = p0 + np.array([d[0] * 1.4, d[1] * 1.2 + 0.4, rng.uniform(-0.6, 0.8)])
        f.add(Tube(spline([p0, (p0 + p1) / 2 + np.array([0, 0, 0.4]), p1], 2), [0.34, 0.32, 0.3, rf(0.28), rf(0.27)]), k=0.1)
    # arms: one gripping the trunk, one flinging sand
    for sx, hd in ((1, np.array([tc[0] - 1.3, tc[1] - 0.9, G + 14.5])), (-1, hc + np.array([-2.6, -1.5, 0.8]))):
        sh = seat + np.array([sx * 1.2, -1.0, 3.2])
        el = (sh + hd) / 2 + np.array([sx * 0.6, 0.4, -0.6])
        f.add(Tube([sh, el, hd], [0.48, 0.4, 0.34]), k=0.2)
        f.add(Displace(Ellipsoid(el + np.array([0, 0.3, -0.5]), (0.55, 0.7, 0.9)), rag, 0.08), k=0.2)  # ragged sleeve
        f.add(Ellipsoid(hd, (0.36, 0.3, 0.32)), k=0.1)
        for j in range(4):
            d = _n(np.array([-sx * 0.6 + 0.3 * (j - 1.5), -0.8, 0.3]))
            f.add(Cone(hd + d * 0.25, hd + d * 0.85, rf(0.17), rf(0.16)), k=0.04)  # bony fingers
    HEAD_TOP = float(max(HEAD_TOP + H, hc[2] + 2.2) - H)
    # ---- the flung sand: a plume of grains joined into a falling stream to a heap on the path
    hand = hc + np.array([-2.6, -1.5, 0.8])
    heap = np.array([-4.0, -5.6, G + 0.6])
    Q = spline([hand + np.array([-0.3, -0.5, 0.1]), hand + np.array([-1.2, -1.8, -0.6]), np.array([-4.2, -4.6, G + 5.0]), heap + np.array([0, 0, 0.4])], 4)
    nq = len(Q)
    f.add(Displace(Tube(Q, [0.3 + 0.55 * i / (nq - 1) for i in range(nq)]), lambda X, Y, Z: 0.1 * nz(X * 2.5, Y * 2.5, Z * 2.5), 0.11), k=0.2)  # falling stream
    for j in range(24):  # scattered grains in the plume
        t = rng.uniform(0.05, 0.95)
        i0 = int(t * (nq - 1))
        p = Q[i0] + rng.normal(0, 0.45 + 0.6 * t, 3)
        f.add(Sphere(p, 0.38), k=0.3)
    f.add(Displace(Ellipsoid(heap, (2.0, 1.7, 0.8)), lambda X, Y, Z: 0.1 * nz(X * 3, Y * 3, Z * 3), 0.12), k=0.4)  # sand heap
    # ---- small stone lantern
    lc = np.array([-6.4, 3.4, G])
    f.add(Box(lc + np.array([0, 0, 0.3]), np.array([1.1, 1.1, 0.3]), 0.1), k=0.1)
    f.add(Cone(lc + np.array([0, 0, 0.5]), lc + np.array([0, 0, 3.4]), 0.55, 0.5), k=0.1)
    f.add(Box(lc + np.array([0, 0, 4.1]), np.array([0.9, 0.9, 0.7]), 0.12), k=0.1)
    f.sub(Box(lc + np.array([0, -0.6, 4.1]), np.array([0.45, 0.5, 0.4]), 0.05), k=0.03)  # light window
    f.add(Cone(lc + np.array([0, 0, 4.8]), lc + np.array([0, 0, 5.8]), 1.4, 0.3), k=0.1)  # roof
    # ---- clip to the base
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 1.0]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "earth", seed=seed)
    return base + m


def measure_height(m):
    """Top of the pine's crown above the base top."""
    return HEAD_TOP
