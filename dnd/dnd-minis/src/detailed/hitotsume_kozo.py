"""Hitotsume-kozo, Small, 25 mm base: the one-eyed boy of Japanese folklore, a harmless yokai in the shape
of a small shaven-headed temple boy who appears on dark roads and in empty rooms, startles people with his
single great eye and a lick of his long tongue, and runs off. He stands on tall wooden geta on the
flagstones of a temple yard, both hands up beside his head to spook the viewer, the wide sleeves of his
short kimono hanging from his forearms, his tongue lolling down over his chin. The temple broom he was
meant to be sweeping with lies on the ground beside a scatter of maple leaves.

Built directly as one signed-distance field in the 25 mm frame: geta with two teeth and thongs, bare
shins and feet, a short kimono (Dress) with crossed lapels and an obi tied in a bow at the back, wide
pouched sleeves, small hands with fingers, a big bald head with one oversized eye in a deep socket, a
brow, a button nose, small ears, an open mouth and a long tongue.

Base (flagstone): a temple yard.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Dress, Torus
from detailed.undead import Tube, spline

META = {"name": "Hitotsume-kozo", "diam": 25.0, "size": "S", "height": 16.0, "color": (196, 170, 150)}
TAGS = {"category": "monster", "race": "hitotsume-kozo", "creature_type": "fey", "role": "trickster",
        "weapons": [], "gear": ["geta", "kimono", "temple broom"], "armor": "none",
        "features": ["single eye", "long tongue", "shaven head", "child"],
        "pose": "standing on geta, hands up to spook, tongue out"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=7351):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 19.0), config.vox(0.07))
    nz = Noise3(0.5, seed)
    G = H + 0.15
    # ---- geta (tall wooden clogs with two teeth) and bare feet
    for sx in (-1, 1):
        gc = np.array([sx * 1.25, -0.3, G])
        Rg = rot_matrix(0, 0, -sx * 8)
        f.add(Box(gc + np.array([0, 0, 1.15]), np.array([0.8, 1.75, 0.32]), 0.12, Rg), k=0.05)  # platform
        for ty in (-1.0, 0.9):
            f.add(Box(gc + Rg @ np.array([0, ty, 0.5]), np.array([0.74, 0.32, 0.48]), 0.08, Rg), k=0.04)  # teeth
        ft = gc + np.array([0, -0.1, 1.62])
        f.add(Ellipsoid(ft + Rg @ np.array([0, -0.2, 0]), (0.55, 1.2, 0.3), Rg), k=0.15)  # foot
        for i, x in enumerate((-0.35, -0.1, 0.12, 0.32)):
            f.add(Sphere(ft + Rg @ np.array([x * sx, -1.25 + 0.06 * i, -0.05]), rf(0.26)), k=0.08)  # toes
        f.add(Tube(spline([ft + Rg @ np.array([-0.55, 0.2, -0.2]), ft + Rg @ np.array([0, -0.55, 0.32]),
                           ft + Rg @ np.array([0.55, 0.2, -0.2])], 3), [rf(0.26)] * 7), k=0.06)  # thong
        f.add(Cone(ft + np.array([0, 0.25, 0.1]), np.array([sx * 1.15, 0.0, G + 4.4]), 0.48, 0.6), k=0.3)  # shin
    # ---- short kimono, obi with a bow at the back
    dress = Dress((0.0, 0.0), 2.0, 1.65, G + 8.0, G + 3.4, flare=0.12, folds=(0.18, 12), hem_amp=0.12, bead=0.38, seed=seed)
    f.add(dress, k=0.2)
    f.add(Ellipsoid(np.array([0, 0.05, G + 8.9]), (2.15, 1.65, 1.9)), k=0.6)  # chest
    f.add(Ellipsoid(np.array([0, 0.0, G + 7.4]), (2.25, 1.85, 0.65)), k=0.15)  # obi
    for sx in (-1, 1):
        f.add(Ellipsoid(np.array([sx * 0.9, 1.95, G + 7.5]), (0.95, 0.45, 0.6), rot_matrix(0, sx * 20, 0)), k=0.12)  # bow loop
        f.add(Box(np.array([sx * 0.45, 1.85, G + 6.4]), np.array([0.35, 0.18, 0.75]), 0.12, rot_matrix(0, -sx * 12, 0)), k=0.1)  # tail
    f.add(Sphere(np.array([0, 1.85, G + 7.5]), 0.45), k=0.08)  # knot
    for sx in (-1, 1):  # crossed lapels: the right side over the left
        a = np.array([sx * 1.35, -0.75, G + 10.4])
        b = np.array([-sx * 0.55, -1.55, G + 7.9])
        f.add(Tube(spline([a, (a + b) / 2 + np.array([0, -0.38, 0]), b], 3), [0.3] * 7), k=0.15)
    # ---- arms raised beside the head, wide pouched sleeves hanging from the forearms
    tips = []
    for sx in (-1, 1):
        sh = np.array([sx * 2.0, 0.1, G + 9.8])
        el = np.array([sx * 3.4, -0.3, G + 9.0])
        wr = np.array([sx * 3.5, -1.0, G + 12.0])
        f.add(Tube([sh, el, wr], [0.85, 0.75, 0.5]), k=0.4)  # arm in its sleeve
        f.add(Displace(Ellipsoid(el + np.array([sx * 0.15, 0.25, -1.1]), (0.85, 1.2, 1.7), rot_matrix(-15, sx * 10, 0)),
                       lambda X, Y, Z: 0.06 * nz(X, Y, Z), 0.08), k=0.35)  # hanging sleeve pouch
        f.add(Torus(wr + np.array([0, 0, -0.15]), _n(wr - el), 0.62, 0.26), k=0.08)  # sleeve cuff
        hand = wr + np.array([0, -0.15, 0.7])
        f.add(Ellipsoid(hand, (0.48, 0.28, 0.55), rot_matrix(0, sx * 10, 0)), k=0.15)  # palm, facing forward
        for j, a in enumerate((-36, -12, 10, 32)):  # spread fingers
            r = math.radians(a * sx)
            d = np.array([math.sin(r), -0.12, math.cos(r)])
            f.add(Cone(hand + d * 0.35, hand + d * (1.0 - 0.06 * abs(j - 1.5)), rf(0.19), rf(0.17)), k=0.05)
        d = _n(np.array([-sx * 0.9, -0.2, 0.3]))
        f.add(Cone(hand + d * 0.25, hand + d * 0.8, rf(0.2), rf(0.18)), k=0.05)  # thumb
        tips.append(hand[2] + 1.0)
    # ---- big shaven head: one great eye, brow, nose, open mouth, long tongue, small ears
    hc = np.array([0.0, -0.35, G + 13.4])
    f.add(Cone(np.array([0, 0, G + 10.0]), hc + np.array([0, 0.2, -1.6]), 0.8, 0.85), k=0.3)  # neck
    f.add(Ellipsoid(hc, (2.4, 2.25, 2.5)), k=0.3)  # cranium
    f.add(Ellipsoid(hc + np.array([0, -0.55, -1.05]), (1.75, 1.6, 1.35)), k=0.6)  # round child's cheeks and jaw
    HEAD_TOP = float(max(hc[2] + 2.5, max(tips)) - H)
    ec = hc + np.array([0.0, -2.05, 0.45])
    f.sub(Ellipsoid(ec + np.array([0, -0.15, 0]), (1.25, 0.7, 0.95)), k=0.15)  # socket
    f.add(Sphere(ec + np.array([0, 0.55, 0]), 1.08), k=0.05)  # eyeball
    f.add(Sphere(ec + np.array([0.0, -0.4, -0.05]), 0.58), k=0.04)  # iris
    f.sub(Sphere(ec + np.array([0.0, -0.9, -0.05]), 0.3), k=0.03)  # pupil
    f.add(Ellipsoid(ec + np.array([0, 0.0, 0.95]), (1.35, 0.45, 0.3), rot_matrix(-10, 0, 0)), k=0.12)  # upper lid
    f.add(Ellipsoid(ec + np.array([0, 0.1, -0.9]), (1.1, 0.4, 0.3)), k=0.12)  # lower lid
    for sx in (-1, 1):
        f.add(Ellipsoid(hc + np.array([sx * 0.75, -1.55, 1.62]), (0.75, 0.34, 0.3), rot_matrix(-35, -sx * 14, sx * 18)), k=0.15)  # brow
        f.add(Ellipsoid(hc + np.array([sx * 2.35, 0.1, -0.2]), (0.3, 0.45, 0.62)), k=0.15)  # ear
    f.add(Sphere(hc + np.array([0, -2.3, -0.9]), 0.26), k=0.1)  # button nose
    mc = hc + np.array([0, -1.95, -1.6])
    f.sub(Ellipsoid(mc, (0.65, 0.5, 0.38)), k=0.08)  # open mouth
    T = spline([mc + np.array([0, 0.2, -0.1]), mc + np.array([0.05, -0.55, -0.25]), mc + np.array([0.15, -0.85, -1.05]),
                mc + np.array([0.2, -0.75, -1.75])], 4)
    for i in range(len(T) - 1):
        d = _n(T[i + 1] - T[i])
        side = _n(np.cross(d, np.array([0, 1.0, 0])))
        nrm = _n(np.cross(side, d))
        w = 0.52 - 0.12 * i / (len(T) - 2)
        f.add(_FlatEllipse((T[i] + T[i + 1]) / 2, side, d, nrm, w, np.linalg.norm(T[i + 1] - T[i]) * 0.7 + 0.2, 0.3), k=0.1)
    # ---- the temple broom and fallen maple leaves
    bh = np.array([-6.8, 2.4, G + 0.45])
    bd = _n(np.array([0.55, -0.85, 0.0]))
    f.add(Cone(bh, bh + bd * 8.2, 0.42, 0.42), k=0.15)  # handle
    bb = bh + bd * 8.2
    f.add(Torus(bb, bd, 0.5, 0.15), k=0.05)  # binding
    for j in range(-3, 4):  # bundled twig head
        side = _n(np.cross(bd, np.array([0, 0, 1.0])))
        tip = bb + bd * 2.6 + side * j * 0.38 + np.array([0, 0, 0.1 * (j % 2)])
        f.add(Cone(bb + side * j * 0.12, tip, rf(0.3), rf(0.24)), k=0.08)
    rng = np.random.default_rng(seed)
    for (x, y) in ((4.6, -5.4), (6.2, -2.8), (-3.2, -6.4), (5.2, 4.6), (-1.8, 6.6)):
        c = np.array([x, y, G - 0.08])
        ang = rng.uniform(0, 2 * math.pi)
        for lobe in range(5):  # five-lobed maple leaf
            a = ang + (lobe - 2) * 0.62
            u = np.array([math.cos(a), math.sin(a), 0])
            f.add(_FlatEllipse(c + u * 0.55, u, np.array([-u[1], u[0], 0]), np.array([0, 0, 1.0]), 0.62, 0.3, 0.36), k=0.08)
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
    base, _ = textured_base(META["diam"], "flagstone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the raised hands or the head, whichever is higher, above the base top."""
    return HEAD_TOP
