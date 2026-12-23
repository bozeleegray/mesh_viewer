"""Hoko, Medium, 25 mm base: the tree spirit of Japanese folklore (from the Hakutakuzu and the Soushenji), the
spirit of a thousand-year-old camphor tree that looks like a tailless black dog with a human face. Cut the tree
and it bleeds; cook the Hoko and it tastes like dog. It stands at the foot of its ancient, gnarled camphor tree,
half stepping out of a hollow in the trunk between the great buttress roots, its strangely human face turned
to the viewer.

Built directly as one signed-distance field in the 25 mm frame: a massive, twisted camphor trunk with bark
ridges, a dark hollow, flaring buttress roots, a sawn-off stump of a limb weeping sap, and a sacred straw rope
(shimenawa) tied round it; the Hoko is a lean, tailless dog body with a deep chest, ridge
of rough fur along the back, thin legs with paws, and a man's face: brow, deep-set eyes, a nose, a thin mouth,
a beard of fur and small ears.

Base (rocky): a forest floor of roots and stones.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Hoko", "diam": 25.0, "size": "M", "height": 20.0, "color": (70, 55, 40)}
TAGS = {"category": "monster", "race": "hoko", "creature_type": "fey", "role": "tree spirit",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["tailless dog body", "human face", "ancient camphor tree", "shimenawa rope"],
        "pose": "stepping out from between the buttress roots of its tree"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=2121):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 21.0), config.vox(0.08))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- the ancient camphor trunk, twisted, with bark ridges
    tc = np.array([1.5, 4.2])
    TOP = G + 20.0

    def trunk(X, Y, Z):
        t = np.clip((Z - G) / 20.0, 0, 1)
        a = 0.9 * t
        cx = tc[0] + 0.8 * np.sin(t * 2.5)
        cy = tc[1] + 0.5 * t
        dx, dy = X - cx, Y - cy
        r = np.sqrt(dx * dx + dy * dy)
        th = np.arctan2(dy, dx)
        rad = 4.2 - 1.3 * t + 1.4 * np.exp(-((Z - G) / 2.0) ** 2) + 0.22 * np.cos(9 * (th + a))
        d = r - rad
        return np.maximum(d, Z - TOP)

    f.add(Displace(Func(trunk, (tc[0] - 8, tc[1] - 8, G - 1), (tc[0] + 8, tc[1] + 8, TOP + 0.5)),
                   lambda X, Y, Z: 0.12 * nz(X * 1.5, Y * 1.5, Z * 0.6), 0.15), k=0.2)
    # dark hollow in the trunk, facing the viewer, where the Hoko lives
    f.sub(Ellipsoid(np.array([0.8, 1.4, G + 4.4]), (1.9, 1.6, 3.4)), k=0.4)
    # buttress roots
    for a in (-150, -110, -60, -20, 30, 80, 140):
        r = math.radians(a)
        d = np.array([math.cos(r), math.sin(r), 0])
        b = np.array([tc[0], tc[1], G + 2.6]) + d * 3.0
        P = spline([b, b + d * 2.2 + np.array([0, 0, -1.6]), b + d * 3.6 + np.array([0, 0, -2.4])], 3)
        f.add(Tube(P, [1.3, 1.1, 0.9, 0.75, 0.6, 0.55, 0.5]), k=0.4)
    # sawn limb stump weeping sap, and a living branch
    lb = np.array([tc[0] - 2.4, tc[1] - 0.5, G + 13.5])
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((Y - lb[1]) ** 2 + (Z - lb[2]) ** 2) - 1.1, np.maximum(X - (lb[0] + 1.0), (lb[0] - 1.6) - X)),
               lb - 2, lb + 2), k=0.3)
    f.add(Tube(spline([lb + np.array([-1.5, -0.3, -0.6]), lb + np.array([-1.6, -0.4, -1.6]), lb + np.array([-1.5, -0.4, -2.5])], 2), [0.38, 0.34, 0.32, 0.34, 0.42]), k=0.1)  # sap
    br = np.array([tc[0] + 2.2, tc[1] - 0.4, G + 17.0])
    f.add(Tube(spline([br, br + np.array([2.2, -0.8, 1.6]), br + np.array([3.4, -1.6, 2.6])], 3), [1.0, 0.85, 0.7, 0.6, 0.5, 0.45, 0.42]), k=0.3)
    # shimenawa: twisted straw rope round the trunk, with zigzag paper streamers
    zr = G + 9.4
    for i in range(48):
        a = i * 2 * math.pi / 48
        t = (zr - G) / 20.0
        cx = tc[0] + 0.8 * math.sin(t * 2.5)
        cy = tc[1] + 0.5 * t
        rr = 4.2 - 1.3 * t + 0.35
        p = np.array([cx + rr * math.cos(a), cy + rr * math.sin(a), zr + 0.18 * math.sin(3 * a)])
        f.add(Sphere(p, 0.55), k=0.15)
    # ---- the Hoko: a lean, tailless black dog with a man's face
    bc = np.array([-1.6, -3.0, G + 5.2])
    ax = _n(np.array([-0.35, -1.0, -0.05]))
    f.add(Displace(Ellipsoid(bc, (1.9, 3.4, 1.9), rot_matrix(0, 0, -20)), lambda X, Y, Z: 0.08 * nz(X * 4, Y * 4, Z * 4), 0.1), k=0.6)
    f.add(Ellipsoid(bc + ax * 2.2 + np.array([0, 0, 0.3]), (1.9, 1.8, 2.1)), k=0.7)  # deep chest
    f.add(Ellipsoid(bc - ax * 2.4 + np.array([0, 0, 0.2]), (1.6, 1.6, 1.6)), k=0.6)  # haunches, no tail
    for j in range(8):  # rough fur ridge along the back
        p = bc + ax * (2.6 - 0.75 * j) + np.array([0, 0, 1.75 - 0.08 * abs(j - 3)])
        f.add(Cone(p, p + np.array([0.2 * ((-1) ** j), 0.5, 0.7]), 0.45, rf(0.25)), k=0.15)
    # legs, mid-stride, with paws
    sd = _n(np.cross(ax, np.array([0, 0, 1.0])))
    for (fwd, sx, step) in ((2.4, 1, -0.9), (2.4, -1, 0.5), (-2.3, 1, 0.6), (-2.3, -1, -0.6)):
        top = bc + ax * fwd + sd * sx * 1.1 + np.array([0, 0, -0.6])
        knee = top + ax * (step + (0.5 if fwd < 0 else 0.1)) + np.array([0, 0, -2.0])
        paw = np.array([top[0] + ax[0] * step * 1.4, top[1] + ax[1] * step * 1.4, G + 0.45])
        f.add(Tube([top, knee, paw], [0.95, 0.6, 0.5]), k=0.35)
        f.add(Ellipsoid(paw + ax * 0.4 + np.array([0, 0, -0.05]), (0.65, 0.85, 0.45), rot_matrix(0, 0, -20)), k=0.2)
    # neck and the man's face, turned toward the viewer
    nb = bc + ax * 3.4 + np.array([0, 0, 1.0])
    hc = nb + np.array([-0.5, -1.4, 1.5])
    f.add(Tube([nb, hc + np.array([0, 0.6, -0.6])], [1.5, 1.2]), k=0.5)
    f.add(Ellipsoid(hc, (1.35, 1.45, 1.6)), k=0.4)  # skull
    fc = hc + np.array([0, -1.15, -0.1])
    f.add(Ellipsoid(fc, (1.1, 0.55, 1.2)), k=0.4)  # flat human face plane
    f.add(Ellipsoid(fc + np.array([0, -0.15, 0.55]), (1.05, 0.45, 0.25)), k=0.15)  # heavy brow
    for sx in (-1, 1):
        e = fc + np.array([sx * 0.45, -0.25, 0.25])
        f.sub(Sphere(e, 0.3), k=0.08)  # deep-set sockets
        f.add(Sphere(e + np.array([0, 0.05, 0]), 0.2 if rf(0.2) == 0.2 else 0.24), k=0.03)  # eyes
        f.add(Ellipsoid(fc + np.array([sx * 1.05, 0.4, 0.3]), (0.25, 0.35, 0.45)), k=0.1)  # human ears
        f.add(Ellipsoid(fc + np.array([sx * 0.55, -0.2, -0.3]), (0.35, 0.3, 0.3)), k=0.12)  # cheekbones
    f.add(Cone(fc + np.array([0, -0.4, 0.15]), fc + np.array([0, -0.75, -0.3]), 0.24, rf(0.26)), k=0.12)  # nose
    f.sub(Box(fc + np.array([0, -0.55, -0.7]), (0.45, 0.2, 0.06 if rf(0.06) == 0.06 else 0.12), 0.05), k=0.04)  # thin mouth
    for j in range(5):  # beard of fur under the jaw
        p = fc + np.array([-0.6 + 0.3 * j, -0.1, -0.95])
        f.add(Cone(p, p + np.array([0.1 * (j - 2), 0.3, -0.9]), 0.38, rf(0.25)), k=0.12)
    for j in range(5):  # mane over the crown and nape
        p = hc + np.array([-0.8 + 0.4 * j, 0.4, 1.2])
        f.add(Cone(p, p + np.array([0.1 * (j - 2), 1.0, 0.1]), 0.45, rf(0.28)), k=0.15)
    HEAD_TOP = float(TOP + 2.6 - H)
    # ---- stones on the forest floor
    for (x, y, s) in ((6.5, -5.5, 1.1), (-7.0, 2.0, 0.9), (3.5, -8.5, 0.8)):
        f.add(Ellipsoid(np.array([x, y, G + 0.1]), (s * 1.2, s, s * 0.7)), k=0.2)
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
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the camphor tree above the base top."""
    return HEAD_TOP
