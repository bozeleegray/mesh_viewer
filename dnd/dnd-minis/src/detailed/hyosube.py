"""Hyosube, Small, 25 mm base: the hairy river imp of Kyushu folklore, a kappa-kin that crosses the mountains in
autumn calling "hyo-hyo", covered in shaggy fur, bald-headed with a grinning, wrinkled face, that sneaks into eggplant
fields at night to gorge on the crop and bathes in the farmers' bathtubs; whoever sees it laugh catches a fever. It
crouches in an eggplant patch, a half-eaten eggplant in one long-fingered hand and another grabbed in the other,
laughing with its mouth wide open.

Built directly as one signed-distance field in the 25 mm frame: a small, crouching, pot-bellied body covered in
shaggy fur clumps, long gangly arms with knobbly elbows and long fingers, short bowed legs with big flat feet; a
bald, round head with a wrinkled brow, droopy ears, beady eyes, a big nose and a huge laughing mouth with teeth;
eggplant plants with leaves and hanging aubergines on bamboo stakes; a wooden bathtub (goemonburo) behind.

Base (earth): a farm field.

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

META = {"name": "Hyosube", "diam": 25.0, "size": "S", "height": 11.0, "color": (110, 85, 60)}
TAGS = {"category": "monster", "race": "hyosube", "creature_type": "fey", "role": "river imp",
        "weapons": [], "gear": ["eggplants"], "armor": "none",
        "features": ["shaggy fur", "bald head", "laughing mouth", "long arms"],
        "pose": "crouched in an eggplant patch, eating, laughing"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _eggplant(f, top, d, L, rf):
    """A hanging aubergine from `top` along d, with a calyx cap."""
    d = _n(d)
    f.add(Tube(spline([top, top + d * L * 0.4, top + d * L], 2), [0.45, 0.6, 0.7, 0.65, 0.4]), k=0.2)
    for j in range(4):
        a = j * math.pi / 2
        s = _n(np.cross(d, np.array([math.cos(a), math.sin(a), 0.3])))
        f.add(Cone(top, top + d * 0.5 + s * 0.55, 0.3, rf(0.2)), k=0.04)  # calyx


def build(seed=6363):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 12.0), config.vox(0.065))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- field rows and eggplant plants on stakes
    for y in (-6.5, 5.0):
        f.add(Displace(Box(np.array([0, y, G + 0.1]), (11, 1.3, 0.6), 0.5), lambda X, Y, Z: 0.1 * nz(X * 2, Y * 2, Z * 2), 0.12), k=0.2)  # furrow ridge
    plants = ((-6.0, 5.0), (-1.5, 5.4), (3.5, 5.2), (6.5, -6.0), (-6.5, -6.0))
    for (x, y) in plants:
        b = np.array([x, y, G + 0.4])
        f.add(Tube([b, b + np.array([0, 0, 5.5])], [0.32, 0.3]), k=0.04)  # bamboo stake
        f.add(Tube([b + np.array([0.3, 0, 0]), b + np.array([0.5, 0.2, 4.5])], [0.4, 0.3]), k=0.1)  # stem
        for j in range(4):  # leaves
            a = j * 2 * math.pi / 4 + 0.5
            p = b + np.array([0.4, 0.1, 2.0 + 0.7 * j])
            d = np.array([math.cos(a), math.sin(a), 0.3])
            f.add(Ellipsoid(p + d * 0.9, (0.9, 0.5, 0.4), rot_matrix(0, 0, math.degrees(a))), k=0.08)
        _eggplant(f, b + np.array([0.6, -0.2, 3.2]), np.array([0.2, -0.3, -1.0]), 1.8, rf)
    # ---- wooden bathtub behind (goemonburo)
    bt = np.array([7.0, 2.0, G])
    def tub(X, Y, Z):
        r = np.sqrt((X - bt[0]) ** 2 + (Y - bt[1]) ** 2)
        outer = np.maximum(r - 2.3, np.maximum(Z - (bt[2] + 3.2), (bt[2] - 0.5) - Z))
        inner = np.maximum(r - 1.3, (bt[2] + 1.0) - Z)
        return np.maximum(outer, -inner)

    f.add(Func(tub, bt - np.array([2.6, 2.6, 0.6]), bt + np.array([2.6, 2.6, 3.4])), k=0.05)
    for z in (0.8, 2.6):
        f.add(Torus(bt + np.array([0, 0, z]), (0, 0, 1), 2.35, 0.25), k=0.02)
    # ---- the hyosube, crouching
    c = np.array([-0.8, -0.8])
    bc = np.array([c[0], c[1], G + 3.0])
    f.add(Displace(Ellipsoid(bc, (1.9, 1.7, 2.0)), lambda X, Y, Z: 0.2 * nz(X * 2.5, Y * 2.5, Z * 2.5), 0.25), k=0.6)  # pot-bellied furry body
    for j in range(16):  # shaggy fur clumps
        a = rng.uniform(0, 2 * math.pi)
        z = rng.uniform(-1.0, 1.6)
        d = np.array([math.cos(a), math.sin(a), 0])
        p = bc + d * 1.7 + np.array([0, 0, z])
        f.add(Cone(p, p + d * 0.6 + np.array([0, 0, -0.8]), 0.45, rf(0.28)), k=0.15)
    for sx in (-1, 1):  # short bowed legs, big flat feet
        hp = bc + np.array([sx * 1.0, 0.2, -1.4])
        kn = hp + np.array([sx * 1.0, -0.8, -0.2])
        ft = np.array([hp[0] + sx * 0.8, hp[1] - 0.6, G + 0.35])
        f.add(Tube([hp, kn, ft + np.array([0, 0, 0.3])], [0.75, 0.55, 0.45]), k=0.25)
        f.add(Ellipsoid(ft + np.array([0, -0.5, 0]), (0.65, 1.1, 0.35)), k=0.15)
        for k_ in range(3):
            f.add(Sphere(ft + np.array([(k_ - 1) * 0.35, -1.45, 0]), 0.28), k=0.05)  # toes
    # long gangly arms: one to the mouth with a half-eaten eggplant, one grabbing another
    hands = []
    for sx in (-1, 1):
        sh = bc + np.array([sx * 1.6, -0.2, 1.2])
        if sx < 0:
            el = sh + np.array([-1.8, -0.6, -1.2])
            hd = el + np.array([1.2, -1.6, 1.8])
        else:
            el = sh + np.array([1.6, -1.0, -0.2])
            hd = el + np.array([0.6, -1.6, -1.6])
        f.add(Tube([sh, el, hd], [0.5, 0.36, 0.33]), k=0.2)
        f.add(Sphere(el, 0.45), k=0.1)  # knobbly elbow
        f.add(Sphere(hd, 0.45), k=0.1)
        for k_ in range(4):
            d = _n(np.array([sx * 0.3 * (k_ - 1.5), -1.0, 0.3 if sx < 0 else -0.6]))
            f.add(Tube([hd, hd + d * 0.9], [0.24 if rf(0.24) == 0.24 else 0.28] * 2), k=0.03)  # long fingers
        hands.append(hd)
    _eggplant(f, hands[0] + np.array([0.3, -0.3, 0.3]), np.array([0.4, -0.2, 1.0]), 1.4, rf)  # half-eaten, held up
    _eggplant(f, hands[1] + np.array([0.1, -0.4, -0.2]), np.array([0.2, -0.4, -1.0]), 1.8, rf)  # grabbed one
    # ---- bald round head, laughing
    hc = bc + np.array([0, -0.5, 3.0])
    f.add(Sphere(hc, 1.5), k=0.4)
    for z in (0.55, 0.85):  # wrinkled brow
        f.add(Tube([hc + np.array([-0.9, -1.2, z]), hc + np.array([0, -1.42, z + 0.05]), hc + np.array([0.9, -1.2, z])], [0.14 if rf(0.14) == 0.14 else 0.18] * 3), k=0.05)
    for sx in (-1, 1):
        f.add(Ellipsoid(hc + np.array([sx * 1.5, 0, -0.2]), (0.35, 0.55, 0.75), rot_matrix(0, sx * 25, 0)), k=0.1)  # droopy ears
        e = hc + np.array([sx * 0.5, -1.3, 0.2])
        f.add(Sphere(e, 0.2 if rf(0.2) == 0.2 else 0.24), k=0.02)  # beady eyes squeezed in laughter
        f.add(Sphere(hc + np.array([sx * 0.75, -1.1, -0.4]), 0.35), k=0.1)  # cheeks
    f.add(Sphere(hc + np.array([0, -1.55, -0.05]), 0.45), k=0.1)  # big nose
    mo = hc + np.array([0, -1.25, -0.9])
    f.sub(Ellipsoid(mo, (0.8, 0.55, 0.45)), k=0.06)  # huge laughing mouth
    for j in range(5):
        x = -0.5 + 0.25 * j
        f.add(Box(mo + np.array([x, -0.35, 0.35]), (0.1 if rf(0.1) == 0.1 else 0.15, 0.12 if rf(0.12) == 0.12 else 0.15, 0.15), 0.03), k=0.01)  # teeth
    HEAD_TOP = float(hc[2] + 1.5 - H)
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
    """Top of its bald head above the base top."""
    return HEAD_TOP
