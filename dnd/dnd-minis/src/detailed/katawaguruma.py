"""Katawaguruma, Medium, 25 mm base: the one-wheeled cart of Japanese (Omi) folklore, a burning ox-cart wheel ridden
by a naked, wailing woman, that rolls through villages at night; whoever looks at it has their child spirited away.
A great wooden spoked wheel wreathed in flames rolls down a village lane, a woman with long streaming hair crouched
atop its hub clinging to the spokes, her face anguished, flames licking up around her.

Built directly as one signed-distance field in the 25 mm frame: a big spoked cartwheel with a thick rim of felloes
and iron nails, a hub and an axle stub, standing on edge; flame tongues licking up and back off the rim and the
spokes; the woman crouched on the hub, gripping the rim, with a hunched back, bent knees, long hair streaming back
in the wind, a wailing face; a scorched track behind the wheel, a fence and a lantern-lit house gatepost.

Base (cobblestone): a village lane.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Katawaguruma", "diam": 25.0, "size": "M", "height": 19.0, "color": (90, 60, 40)}
TAGS = {"category": "monster", "race": "katawaguruma", "creature_type": "undead", "role": "burning wheel",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["flaming wheel", "wailing woman", "streaming hair"],
        "pose": "rolling down a lane, the woman crouched on the hub"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=6767):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 20.0), config.vox(0.075))
    G = H + 0.2
    # ---- the great wheel standing on edge, rolling toward -Y (axle along X)
    WR = 7.2
    wc = np.array([0.0, 0.5, G + WR - 0.3])
    f.add(Torus(wc, (1, 0, 0), WR - 0.55, 0.7), k=0.05)  # rim of felloes
    for j in range(16):  # iron nails round the rim
        a = j * 2 * math.pi / 16
        p = wc + np.array([0, (WR - 0.05) * math.cos(a), (WR - 0.05) * math.sin(a)])
        f.add(Sphere(p, 0.3), k=0.03)
    for j in range(6):  # felloe joints
        a = j * 2 * math.pi / 6 + 0.26
        p = wc + np.array([0, (WR - 0.55) * math.cos(a), (WR - 0.55) * math.sin(a)])
        f.add(Box(p, (0.85, 0.3, 0.3), 0.05, rot_matrix(math.degrees(a), 0, 0)), k=0.03)
    f.add(Tube([wc + np.array([-1.3, 0, 0]), wc + np.array([1.3, 0, 0])], [1.3, 1.3]), k=0.1)  # hub
    f.add(Tube([wc + np.array([-2.4, 0, 0]), wc + np.array([-1.3, 0, 0])], [0.55, 0.6]), k=0.05)  # axle stub
    for j in range(12):  # spokes
        a = j * 2 * math.pi / 12
        d = np.array([0, math.cos(a), math.sin(a)])
        f.add(Tube([wc + d * 1.2, wc + d * (WR - 1.0)], [0.38, 0.33]), k=0.05)
    # ---- flame tongues licking up and back off the rim and the spokes
    for j in range(14):
        a = math.radians(-20 + 220 * j / 13)  # mostly the upper/rear rim
        b = wc + np.array([0.25 * ((-1) ** j), (WR - 0.3) * math.cos(a), (WR - 0.3) * math.sin(a)])
        out = _n(np.array([0, math.cos(a), math.sin(a)]))
        L = 1.0 + 0.4 * (j % 3)
        Q = spline([b, b + out * 0.7 * L + np.array([0.2, 0.4 * L, 0.4 * L]), b + out * 0.9 * L + np.array([-0.2, 0.9 * L, 1.0 * L])], 2)
        f.add(Tube(Q, [0.6, 0.55, 0.45, 0.36, rf(0.28)]), k=0.25)
    for j in range(5):  # flames off the spokes
        a = math.radians(30 + 30 * j)
        b = wc + np.array([0.4, 3.6 * math.cos(a), 3.6 * math.sin(a)])
        f.add(Tube(spline([b, b + np.array([0.3, 0.6, 0.8]), b + np.array([0.2, 1.2, 1.8])], 2), [0.45, 0.4, 0.34, 0.3, rf(0.22)]), k=0.15)
    # ---- the woman crouched on the hub, clinging to the rim
    hb = wc + np.array([1.6, 0, 0.6])
    f.add(Ellipsoid(hb + np.array([0.4, 0.2, 1.2]), (0.9, 1.0, 1.3), rot_matrix(-25, 0, 0)), k=0.5)  # hunched torso
    for (dy, dz) in ((-0.4, -0.2), (0.6, -0.1)):  # bent legs folded under
        kn = hb + np.array([0.6, -1.0 + dy, 0.4 + dz])
        ft = hb + np.array([0.3, 0.2 + dy, -0.3])
        f.add(Tube([hb + np.array([0.4, 0.4, 0.4]), kn, ft], [0.55, 0.45, 0.38]), k=0.2)
    hd = hb + np.array([0.5, -0.8, 2.9])
    f.add(Tube([hb + np.array([0.4, -0.2, 2.2]), hd + np.array([0, 0.3, -0.6])], [0.35, 0.32]), k=0.15)  # neck
    f.add(Ellipsoid(hd, (0.75, 0.8, 0.9)), k=0.2)
    for s in (-1, 1):
        f.sub(Ellipsoid(hd + np.array([s * 0.28, -0.7, 0.15]), (0.17, 0.15, 0.12 if rf(0.12) == 0.12 else 0.18)), k=0.03)  # anguished eyes
    f.sub(Ellipsoid(hd + np.array([0, -0.72, -0.4]), (0.22, 0.2, 0.28)), k=0.04)  # wailing mouth
    for s in (-1, 1):  # arms gripping the rim
        sh = hb + np.array([0.4 + s * 0.8, -0.3, 2.0])
        rimp = wc + np.array([0.6, (WR - 0.9) * math.cos(math.radians(70 + 25 * s)), (WR - 0.9) * math.sin(math.radians(70 + 25 * s))])
        el = (sh + rimp) / 2 + np.array([0.8, 0, 0.3])
        f.add(Tube([sh, el, rimp], [0.36, 0.3, 0.28]), k=0.12)
        f.add(Sphere(rimp, 0.34), k=0.05)
    for j in range(9):  # long hair streaming back in the wind
        a = math.radians(-80 + 20 * j)
        p = hd + np.array([0.6 * math.sin(a), 0.4, 0.55 * math.cos(a) + 0.2])
        Q = spline([p, p + np.array([0.3 * math.sin(a), 1.6, 0.5]), p + np.array([0.6 * math.sin(a), 3.4, 0.1 + 0.3 * (j % 3)]),
                    p + np.array([0.6 * math.sin(a), 4.8, -0.5])], 2)
        f.add(Tube(Q, np.linspace(0.4, 0.32, len(Q)).tolist()), k=0.12)
    HEAD_TOP = float(wc[2] + WR + 2.6 - H)
    # ---- scorched track behind, a fence and a gatepost lantern
    for j in range(3):
        f.add(Box(np.array([0.0, 6.5 + 1.6 * j, G + 0.15]), (0.8, 0.6, 0.15), 0.1), k=0.05)  # scorch marks
    for j in range(6):  # fence pickets along the side
        x = -8.5
        y = -6.0 + 2.2 * j
        if math.hypot(x, y) > R_top - 0.8:
            continue
        f.add(Box(np.array([x, y, G + 2.4]), (0.3, 0.35, 2.6), 0.05), k=0.02)
    f.add(Box(np.array([-8.5, -0.5, G + 4.0]), (0.25, 5.6, 0.3), 0.05), k=0.02)  # rail
    gp = np.array([7.5, -5.0, G])
    f.add(Box(gp + np.array([0, 0, 4.0]), (0.5, 0.5, 4.2), 0.05), k=0.03)
    f.add(Box(gp + np.array([-0.85, 0, 6.6]), (0.4, 0.4, 0.65), 0.1), k=0.03)  # lantern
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
    base, _ = textured_base(META["diam"], "cobblestone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the rim flames above the base top."""
    return HEAD_TOP
