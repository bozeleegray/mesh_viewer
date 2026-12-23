"""Shisa, Medium, 25 mm base: the guardian lion-dogs of Okinawan folklore, set in pairs on gateposts and
roofs to ward off evil: one with its mouth open to frighten evil away, one with its mouth closed to keep good
fortune in. A traditional Okinawan gateway of coral limestone: two block gateposts on either side of a path,
a low stone wall running off each side, and a shisa sitting on top of each post, the left one roaring
open-mouthed with a paw on a ball, the right one with its mouth shut and its tail curled, both with curly
manes and bushy brows.

Built directly as one signed-distance field in the 25 mm frame: two coral-stone gateposts (blocks with
pitted noise, a capstone each) and wall stubs of stacked blocks; two seated shisa (haunches, chest, front
legs, curled-flame tail, a big head with bulging eyes, heavy brows, a broad nose, a curly mane of spiral
knobs, ears and either an open mouth with fangs and tongue or a closed mouth), one with a ball under a paw;
a coral-sand path between the posts with a hibiscus shrub.

Base (cobblestone): a coral-stone path.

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

META = {"name": "Shisa", "diam": 25.0, "size": "M", "height": 17.0, "color": (196, 120, 90)}
TAGS = {"category": "monster", "race": "shisa", "creature_type": "celestial", "role": "guardian",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["guardian pair", "open and closed mouths", "curly mane", "gateposts"],
        "pose": "seated on gateposts, one roaring, one silent"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _shisa(f, c, s, open_mouth, ball, rf, nz, rng):
    """A seated shisa with its haunches at c (on the post top), scale s, facing -Y. Returns the head top."""
    P = lambda v: c + np.asarray(v, float) * s
    fur = lambda X, Y, Z: 0.06 * s * nz(X * 2, Y * 2, Z * 2)
    f.add(Displace(Ellipsoid(P((0, 0.6, 1.0)), np.array([1.5, 1.6, 1.2]) * s), fur, 0.07 * s), k=0.4 * s)  # haunches
    f.add(Displace(Ellipsoid(P((0, -0.3, 2.4)), np.array([1.3, 1.2, 1.6]) * s), fur, 0.07 * s), k=0.6 * s)  # chest
    for sx in (-1, 1):
        f.add(Tube([P((sx * 0.75, -0.6, 2.0)), P((sx * 0.8, -1.2, 0.4))], [0.5 * s, 0.42 * s]), k=0.3 * s)  # front leg
        f.add(Ellipsoid(P((sx * 0.8, -1.45, 0.3)), np.array([0.5, 0.6, 0.32]) * s), k=0.15 * s)  # paw
        for j in (-1, 0, 1):
            f.add(Sphere(P((sx * 0.8 + j * 0.25, -1.95, 0.25)), max(0.17 * s, rf(0.17))), k=0.05 * s)  # toes
        f.add(Ellipsoid(P((sx * 1.3, 0.4, 0.5)), np.array([0.5, 1.0, 0.45]) * s), k=0.3 * s)  # hind foot
    if ball:
        f.add(Sphere(P((-0.85, -1.6, 0.75)), 0.7 * s), k=0.1 * s)  # ball under the left paw
        f.add(Torus(P((-0.85, -1.6, 0.75)), (0.3, 0.2, 1.0), 0.7 * s, 0.1 * s if 0.1 * s > 0.15 else 0.15), k=0.03)
    # curled flame tail up the back
    tl = spline([P((0, 1.9, 1.2)), P((0.2, 2.5, 2.4)), P((0, 2.2, 3.6)), P((-0.4, 1.6, 3.9))], 3)
    f.add(Tube(tl, [0.55 * s] * len(tl)), k=0.25 * s)
    for k_ in range(4):
        f.add(Sphere(tl[-1] + np.array([0.3 * (k_ - 1.5), 0.2, 0.3]) * s, 0.35 * s), k=0.1 * s)  # tail curls
    # head
    hc = P((0, -0.6, 4.3))
    f.add(Displace(Ellipsoid(hc, np.array([1.55, 1.4, 1.35]) * s), fur, 0.07 * s), k=0.4 * s)
    fy = hc[1] - 1.35 * s
    for sx in (-1, 1):
        e = np.array([hc[0] + sx * 0.6 * s, fy + 0.15 * s, hc[2] + 0.35 * s])
        f.add(Sphere(e, 0.42 * s), k=0.05 * s)  # bulging eye
        f.sub(Sphere(e + np.array([0, -0.38 * s, 0]), max(0.15 * s, 0.17)), k=0.03)  # pupil
        f.add(Ellipsoid(e + np.array([0, 0.05, 0.42]) * np.array([1, 1, s]), np.array([0.6, 0.3, 0.25]) * s, rot_matrix(0, -sx * 20, 0)), k=0.08 * s)  # bushy brow
        f.add(Ellipsoid(hc + np.array([sx * 1.45, 0.2, 0.7]) * s, np.array([0.3, 0.5, 0.45]) * s, rot_matrix(0, sx * 30, 0)), k=0.15 * s)  # ear
    f.add(Ellipsoid(np.array([hc[0], fy - 0.05 * s, hc[2] - 0.15 * s]), np.array([0.75, 0.45, 0.5]) * s), k=0.2 * s)  # broad nose
    for sx in (-1, 1):
        f.sub(Sphere(np.array([hc[0] + sx * 0.3 * s, fy - 0.4 * s, hc[2] - 0.2 * s]), max(0.15 * s, 0.17)), k=0.03)  # nostrils
    mc = np.array([hc[0], fy + 0.2 * s, hc[2] - 0.8 * s])
    if open_mouth:
        f.sub(Ellipsoid(mc, np.array([0.95, 0.75, 0.5]) * s), k=0.06 * s)  # roaring mouth
        for sx in (-1, 1):
            for dz in (0.38, -0.38):
                f.add(Cone(mc + np.array([sx * 0.62, 0.15, dz]) * s, mc + np.array([sx * 0.6, 0.1, dz - math.copysign(0.4, dz)]) * s, max(0.17 * s, 0.2), rf(0.16)), k=0.03)  # fangs
        f.add(Ellipsoid(mc + np.array([0, 0.1, -0.3]) * s, np.array([0.55, 0.45, 0.3]) * s), k=0.05)  # tongue
    else:
        f.sub(Tube([mc + np.array([-0.8, 0, 0.1]) * s, mc, mc + np.array([0.8, 0, 0.1]) * s], [0.1 * s if 0.1 * s > 0.12 else 0.12] * 3), k=0.03)  # shut mouth line
        f.add(Ellipsoid(mc + np.array([0, -0.05, 0.15]) * s, np.array([0.9, 0.3, 0.22]) * s), k=0.08 * s)  # pressed upper lip
    for j in range(13):  # curly mane of spiral knobs round the head
        a = math.radians(-100 + 200 * j / 12 + 90)
        d = np.array([math.cos(a), math.sin(a) * 0.7 + 0.4, 0])
        for z in (0.9, 0.0, -0.9):
            p = hc + np.array([d[0] * 1.45, d[1] * 1.2, z]) * s
            if p[1] < hc[1] - 0.8 * s:
                continue
            f.add(Sphere(p, 0.4 * s), k=0.1 * s)
    return hc[2] + 1.5 * s


def build(seed=5656):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 19.0), config.vox(0.085))
    nz = Noise3(0.5, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    coral = lambda X, Y, Z: 0.12 * nz(X * 1.3, Y * 1.3, Z * 1.3)
    tops = []
    for sx in (-1, 1):
        pc = np.array([sx * 5.0, 1.0])
        f.add(Displace(Box(np.array([pc[0], pc[1], G + 3.5]), np.array([2.0, 2.0, 3.5]), 0.25), coral, 0.15), k=0.2)  # gatepost
        f.add(Displace(Box(np.array([pc[0], pc[1], G + 7.3]), np.array([2.3, 2.3, 0.4]), 0.2), coral, 0.15), k=0.2)  # capstone
        for j in range(3):  # wall stub of stacked blocks
            for i in range(2):
                f.add(Displace(Box(np.array([pc[0] + sx * (3.2 + 1.5 * i + 0.4 * (j % 2)), pc[1] + 0.3, G + 0.85 + 1.5 * j]),
                                   np.array([0.75, 1.3, 0.72]), 0.2), coral, 0.15), k=0.15)
        tops.append(_shisa(f, np.array([pc[0], pc[1] + 0.2, G + 7.7]), 1.05, open_mouth=(sx < 0), ball=(sx < 0), rf=rf, nz=nz, rng=rng))
    HEAD_TOP = float(max(tops) - H)
    # ---- coral-sand path and a hibiscus shrub
    f.add(Displace(Box(np.array([0, -2.0, G - 0.2]), np.array([2.6, 10.0, 0.6]), 0.2), lambda X, Y, Z: 0.08 * nz(X * 3, Y * 3, Z * 3), 0.1), k=0.2)
    hc = np.array([6.6, -6.4, G])
    f.add(Displace(Ellipsoid(hc + np.array([0, 0, 1.6]), (2.2, 1.8, 1.8)), lambda X, Y, Z: 0.22 * nz(X, Y, Z), 0.25), k=0.4)
    for j in range(5):  # flowers
        a = j * 2 * math.pi / 5 + 0.3
        c = hc + np.array([1.9 * math.cos(a), 1.6 * math.sin(a), 1.8 + 0.6 * math.sin(2 * a)])
        for k_ in range(5):
            b = k_ * 2 * math.pi / 5
            f.add(Ellipsoid(c + np.array([0.35 * math.cos(b), 0.35 * math.sin(b), 0.1]), (0.32, 0.32, 0.18), rot_matrix(0, 0, math.degrees(b))), k=0.04)
        f.add(Cone(c, c + _n(c - hc - np.array([0, 0, 1.6])) * 0.8, rf(0.17), rf(0.15)), k=0.03)  # stamen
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
    """Top of the taller shisa's head above the base top."""
    return HEAD_TOP
