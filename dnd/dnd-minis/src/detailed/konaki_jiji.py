"""Konaki-jiji, Small, 25 mm base: the old man who cries like a baby, from the folklore of Tokushima. A
creature with the body of an infant and the wrinkled face of an old man sits crying by a mountain path;
whoever picks it up finds it growing heavier and heavier until it crushes them. It sits on the path in a
red bib (haragake) with its arms held up to be lifted, mouth open in a wail, its wrinkled old face screwed up
with tears, a few wisps of white hair and a straggly beard; beside it a traveller's dropped bundle and a
stone that shows how heavy it will become.

Built directly as one signed-distance field in the 25 mm frame: a chubby infant body (round belly, creased
limbs, fat feet with toes) in a bib with a tie at the neck and a printed border, arms raised with little
hands, an old man's head (bald with wisps, deep forehead wrinkles, bags under squeezed-shut eyes with
tear tracks, a big nose, a toothless wailing mouth, a straggly beard), sitting on a cushion of moss;
a stone and a cloth bundle on a mountain path.

Base (rocky): a mountain path.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Konaki-jiji", "diam": 25.0, "size": "S", "height": 11.0, "color": (206, 170, 150)}
TAGS = {"category": "monster", "race": "konaki-jiji", "creature_type": "fey", "role": "trickster",
        "weapons": [], "gear": ["bib"], "armor": "none",
        "features": ["infant body", "old man's face", "crying", "grows heavy"],
        "pose": "sitting on a mountain path, arms up to be lifted, wailing"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=2525):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 13.5), config.vox(0.065))
    nz = Noise3(0.5, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.3
    # ---- moss cushion it sits on
    f.add(Displace(Ellipsoid(np.array([0, 0.5, G + 0.2]), (3.6, 3.2, 0.8)), lambda X, Y, Z: 0.15 * nz(X * 3, Y * 3, Z * 3), 0.16), k=0.4)
    S0 = G + 0.8
    # ---- chubby infant body: sitting, legs out front, fat feet
    pel = np.array([0, 0.6, S0 + 1.2])
    f.add(Ellipsoid(pel, (2.3, 2.0, 1.4)), k=0.5)  # bottom and hips
    f.add(Ellipsoid(pel + np.array([0, -0.4, 1.9]), (2.2, 1.9, 2.1)), k=0.8)  # round belly
    f.add(Ellipsoid(pel + np.array([0, 0.0, 3.5]), (1.8, 1.5, 1.2)), k=0.8)  # chest
    for sx in (-1, 1):
        hip = pel + np.array([sx * 1.2, -0.6, -0.3])
        kn = hip + np.array([sx * 0.7, -2.0, 0.2])
        an = kn + np.array([sx * 0.2, -1.6, -0.3])
        f.add(Tube(spline([hip, kn, an], 3), [1.05, 0.98, 0.95, 0.9, 0.82, 0.72, 0.62]), k=0.4)  # chubby leg
        f.add(Torus(kn + np.array([0, 0.3, 0]), _n(an - hip), 0.92, 0.14), k=0.05)  # skin crease
        ft = an + np.array([0, -0.7, 0.1])
        f.add(Ellipsoid(ft, (0.7, 0.85, 0.6), rot_matrix(-30, 0, 0)), k=0.25)  # fat foot sole up
        for j, x in enumerate((-0.45, -0.15, 0.15, 0.42)):
            f.add(Sphere(ft + np.array([x, -0.6, 0.35 - 0.05 * j]), rf(0.22)), k=0.06)  # toes
    # ---- red bib (haragake) over the belly with a neck tie and border
    belly_c = pel + np.array([0, -0.4, 1.9])
    def bib_fn(X, Y, Z):
        dx, dy, dz = (X - belly_c[0]) / 2.35, (Y - belly_c[1]) / 2.05, (Z - belly_c[2]) / 2.25
        shell = (np.sqrt(dx * dx + dy * dy + dz * dz) - 1.0) * 2.0
        front = (Y - (belly_c[1] - 0.9))  # only the front of the belly
        span = np.sqrt(((X - belly_c[0]) / 1.8) ** 2 + ((Z - (belly_c[2] + 0.4)) / 2.1) ** 2) - 1.0
        return np.maximum(np.maximum(shell, front), span * 1.5)
    f.add(Func(bib_fn, belly_c - np.array([2.6, 2.4, 2.6]), belly_c + np.array([2.6, 0.5, 2.6])), k=0.15)  # bib over the belly
    for t in np.linspace(0, 2 * math.pi, 40, endpoint=False):  # printed border
        x = belly_c[0] + 1.55 * math.cos(t)
        z = belly_c[2] + 0.4 + 1.8 * math.sin(t)
        r2 = 1 - ((x - belly_c[0]) / 2.35) ** 2 - ((z - belly_c[2]) / 2.25) ** 2
        if r2 > 0:
            f.add(Sphere(np.array([x, belly_c[1] - 2.05 * math.sqrt(r2) - 0.2, z]), 0.3), k=0.06)
    f.add(Torus(pel + np.array([0, -0.1, 4.25]), (0, 0, 1.0), 1.25, 0.22), k=0.05)  # neck tie
    # ---- arms held up to be lifted, little hands
    tops = []
    for sx in (-1, 1):
        sh = pel + np.array([sx * 1.7, -0.1, 3.6])
        el = sh + np.array([sx * 1.2, -0.7, 1.0])
        hd = el + np.array([sx * 0.2, -0.6, 1.9])
        f.add(Tube(spline([sh, el, hd], 3), [0.85, 0.8, 0.75, 0.7, 0.65, 0.6, 0.55]), k=0.35)
        f.add(Torus(el, _n(hd - sh), 0.72, 0.12), k=0.04)  # crease
        f.add(Ellipsoid(hd + np.array([0, 0, 0.35]), (0.55, 0.38, 0.6)), k=0.15)  # hand
        for j in range(4):
            f.add(Cone(hd + np.array([(j - 1.5) * 0.24, -0.05, 0.7]), hd + np.array([(j - 1.5) * 0.3, -0.12, 1.25]), rf(0.2), rf(0.18)), k=0.05)  # little fingers
        tops.append(hd[2] + 1.4)
    # ---- the old man's head: bald with wisps, wrinkles, crying eyes, big nose, wailing mouth, beard
    hc = pel + np.array([0, -0.4, 5.9])
    f.add(Ellipsoid(hc, (1.85, 1.75, 1.85)), k=0.4)
    fy = hc[1] - 1.7
    for j in range(3):  # deep forehead wrinkles
        z = hc[2] + 0.85 + 0.28 * j
        f.sub(Tube([np.array([hc[0] - 0.9, fy + 0.25 + 0.05 * j, z]), np.array([hc[0], fy + 0.15 + 0.05 * j, z + 0.08]), np.array([hc[0] + 0.9, fy + 0.25 + 0.05 * j, z])], [0.07, 0.08, 0.07]), k=0.03)
    for sx in (-1, 1):
        e = np.array([hc[0] + sx * 0.62, fy + 0.15, hc[2] + 0.3])
        f.add(Ellipsoid(e + np.array([0, 0, 0.18]), (0.48, 0.2, 0.2), rot_matrix(0, sx * 15, 0)), k=0.06)  # squeezed upper lid
        f.add(Ellipsoid(e + np.array([0, 0.02, -0.2]), (0.45, 0.2, 0.2), rot_matrix(0, -sx * 10, 0)), k=0.06)  # bag under the eye
        f.add(Tube([e + np.array([sx * 0.15, -0.12, -0.3]), e + np.array([sx * 0.25, -0.08, -0.9]), e + np.array([sx * 0.3, 0.0, -1.3])], [0.24, 0.25, 0.27]), k=0.05)  # tear track
        f.add(Ellipsoid(hc + np.array([sx * 1.8, 0.1, 0.0]), (0.3, 0.5, 0.7)), k=0.15)  # ear
        for k_ in range(3):  # wisps of white hair over the ears
            p0 = hc + np.array([sx * 1.5, 0.6 + 0.3 * k_, 0.6])
            f.add(Cone(p0, p0 + np.array([sx * 0.45, 0.4, -0.5 - 0.15 * k_]), rf(0.2), rf(0.18)), k=0.08)
    f.add(Ellipsoid(np.array([hc[0], fy - 0.2, hc[2] - 0.2]), (0.5, 0.45, 0.5)), k=0.15)  # big nose
    mc = np.array([hc[0], fy + 0.15, hc[2] - 0.95])
    f.sub(Ellipsoid(mc, (0.65, 0.45, 0.42)), k=0.08)  # toothless wailing mouth
    f.add(Ellipsoid(mc + np.array([0, -0.05, -0.45]), (0.6, 0.3, 0.2)), k=0.08)  # lower lip
    for j in range(7):  # straggly beard
        x = -0.6 + 0.2 * j
        p0 = np.array([hc[0] + x, fy + 0.45, hc[2] - 1.35])
        f.add(Cone(p0, p0 + np.array([x * 0.4, -0.25, -1.0 - 0.3 * (1 - abs(x) / 0.6)]), rf(0.2), rf(0.18)), k=0.06)
    HEAD_TOP = float(max(tops + [hc[2] + 1.85]) - H)
    # ---- a heavy stone and a dropped cloth bundle on the path
    f.add(Displace(Ellipsoid(np.array([5.6, -3.2, G + 1.0]), (2.0, 1.7, 1.4)), lambda X, Y, Z: 0.2 * nz(X, Y, Z), 0.22), k=0.3)
    bc = np.array([-5.4, -3.4, G + 0.6])
    f.add(Displace(Ellipsoid(bc, (1.7, 1.3, 1.0)), lambda X, Y, Z: 0.07 * nz(X * 2, Y * 2, Z * 2), 0.08), k=0.3)
    for sx in (-1, 1):
        f.add(Ellipsoid(bc + np.array([sx * 0.45, 0, 1.0]), (0.5, 0.3, 0.55), rot_matrix(0, sx * 35, 0)), k=0.12)  # knot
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
    """Top of the raised hands or the head, whichever is higher, above the base top."""
    return HEAD_TOP
