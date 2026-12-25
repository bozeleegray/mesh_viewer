"""Keukegen, Small, 25 mm base: the hairy-hairy-hairy yokai of Japanese folklore (Toriyama Sekien), a small creature
like a dog-sized ball of long, matted hair, that lives in the damp, dark crawlspaces under old houses and brings
sickness to the household. It shuffles out from under the raised floor of an old house, a shaggy heap of long hair
with only two glinting eyes and a little nose peeking out, its feet hidden, dust balls and a mouldy wooden bowl
around it, mushrooms sprouting from the damp posts.

Built directly as one signed-distance field in the 25 mm frame: a narrow veranda edge (engawa, boards running along it
on a sill beam, short posts and foundation stones) leaving a dark crawlspace, with a step stone in front and cobwebs
strung between the posts and the sill; the keukegen: a lumpy round body covered in clumps of fine, wavy, tangled
strands that sweep to the ground with curled, matted tips, stray strands crossing between clumps and dust balls caught
in the hair; the hair parts wide over a hollow face with two raised glinting dome eyes and a small nose, two tiny paws
peeking from under the hair; a centipede scurrying out from under the floor, dust balls, a mouldy bowl, clusters of
mushrooms on the posts, the foundation stones and the step stone.

Base (earth): a damp crawlspace.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Torus, mushroom_ops
from detailed.undead import Tube, spline

META = {"name": "Keukegen", "diam": 25.0, "size": "S", "height": 11.0, "color": (90, 80, 70)}
TAGS = {"category": "monster", "race": "keukegen", "creature_type": "monstrosity", "role": "sickness bringer",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["ball of hair", "two eyes", "crawlspace", "veranda", "step stone", "cobwebs", "centipede", "mushrooms"],
        "pose": "shuffling out from under a raised floor"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=10303):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 12.0), config.vox(0.065))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- a narrow veranda edge (engawa) at the back, on a sill beam, short posts and foundation stones
    FZ = G + 6.2
    YE = 6.0  # front edge of the veranda
    f.add(Box(np.array([0, YE + 1.4, FZ]), (12.5, 1.4, 0.45), 0.05), k=0.03)  # veranda deck
    for y in np.arange(YE + 0.7, YE + 2.7, 0.7):  # boards running along the veranda
        f.sub(Box(np.array([0, y, FZ + 0.45]), (12.5, fp(0.07, 0.15), 0.12), 0.02), k=0.01)
    for x in (-9.3, -3.1, 3.1, 9.3):  # board butt joints
        f.sub(Box(np.array([x, YE + 1.4, FZ + 0.45]), (fp(0.07, 0.15), 1.4, 0.12), 0.02), k=0.01)
    f.add(Box(np.array([0, YE + 0.35, FZ - 0.75]), (12.5, 0.45, 0.4), 0.05), k=0.03)  # sill beam
    posts, stones = [], []
    for x in (-6.0, 0.0, 6.0):
        p = np.array([x, YE + 0.6, G])
        f.add(Displace(Ellipsoid(p + np.array([0, 0, 0.4]), (1.15, 1.05, 0.8)), lambda X, Y, Z: 0.12 * nz(X * 3, Y * 3, Z * 3), 0.15), k=0.2)  # foundation stone
        f.add(Box(p + np.array([0, 0, 3.3]), (0.55, 0.55, 2.9), 0.05), k=0.03)  # short post
        posts.append(p)
        stones.append(p + np.array([0, 0, 0.4]))
    # the step stone (kutsunugi-ishi) in front of the veranda
    ss = np.array([-6.8, 2.6, G])
    f.add(Displace(Box(ss + np.array([0, 0, 0.75]), (1.9, 1.25, 0.75), 0.45), lambda X, Y, Z: 0.1 * nz(X * 2.5, Y * 2.5, Z * 2.5), 0.12), k=0.15)
    # ---- cobwebs strung in the corners between the posts and the sill beam
    wr = fp(0.3, 0.5)
    for (x, sx) in ((-6.0, 1), (6.0, -1), (0.0, 1)):
        cw = np.array([x + sx * 0.55, YE + 0.15, FZ - 1.15])
        L = 2.6 if x != 0.0 else 2.1
        spokes = [cw + np.array([sx * L * math.cos(a), 0, -L * math.sin(a)]) for a in np.linspace(0.08, math.pi / 2 - 0.08, 4)]
        for q in spokes:
            f.add(Tube([cw, q], [wr, wr]), k=0.02)
        for rr in (((1.1, 2.3) if x != 0.0 else (0.9, 1.85)) if not config.FDM else ((1.8,) if x != 0.0 else (1.5,))):
            arc = [cw + np.array([sx * rr * math.cos(a), 0, -rr * math.sin(a)]) for a in np.linspace(0, math.pi / 2, 6)]
            arc = [cw + (q - cw) * (1.0 - 0.07 * math.sin(i * math.pi / 5)) for i, q in enumerate(arc)]  # sagging threads
            f.add(Tube(arc, [wr] * len(arc)), k=0.04)
    # ---- mushrooms clustered on the damp posts, the stones and the step stone
    for i, p in enumerate(posts):
        for (dz, s, ax) in ((1.6, 0.85, -0.5), (2.4, 0.7, 0.5), (3.3, 0.6, -0.3), (1.2, 0.6, 0.55)):
            if i == 1 and dz > 3.0:
                continue
            for op, prim, k in mushroom_ops(p + np.array([ax, -0.5, dz]), (ax * 1.4, -0.6, 0.35), s=s):
                getattr(f, op)(prim, k=k)
    for st in stones:
        for (dx, s) in ((-0.8, 0.7), (0.75, 0.6)):
            for op, prim, k in mushroom_ops(st + np.array([dx, -0.6, 0.1]), (dx * 0.5, -0.4, 1.0), s=s):
                getattr(f, op)(prim, k=k)
    for (dx, dy, s) in ((-1.5, 0.7, 0.8), (-0.6, 0.95, 0.6), (1.5, 0.8, 0.65)):
        for op, prim, k in mushroom_ops(ss + np.array([dx, dy, 1.3]), (dx * 0.3, dy * 0.3, 1.0), s=s):
            getattr(f, op)(prim, k=k)
    # ---- a centipede scurrying out from under the floor
    cp = [np.array([2.8 + 0.42 * i, YE - 2.2 + 0.9 * math.sin(i * 0.55), G + 0.3]) for i in range(13)]
    for i, q in enumerate(cp):
        t = _n(cp[min(i + 1, 12)] - cp[max(i - 1, 0)])
        nrm = np.array([-t[1], t[0], 0])
        f.add(Ellipsoid(q, (0.32, 0.32, 0.28) if i else (0.36, 0.36, 0.3)), k=0.12)
        if 0 < i < 12:
            for sd in (-1, 1):
                ph = 0.35 * sd * (1 if i % 2 else -1)
                tip = q + nrm * sd * 0.75 + t * ph + np.array([0, 0, -0.32])
                f.add(Tube([q, q + nrm * sd * 0.45 + np.array([0, 0, 0.12]), tip], [rf(0.15)] * 3), k=0.03)
    h0, tt = cp[0], _n(cp[0] - cp[1])
    nrm = np.array([-tt[1], tt[0], 0])
    for sd in (-1, 1):
        f.add(Tube(spline([h0, h0 + tt * 0.6 + nrm * sd * 0.3 + np.array([0, 0, 0.15]), h0 + tt * 1.1 + nrm * sd * 0.7 + np.array([0, 0, 0.05])], 2), [rf(0.15)] * 5), k=0.03)  # antennae
    # ---- the keukegen: a heap of long, tangled, dusty hair
    c = np.array([0.0, 0.2, G])
    cb = c + np.array([0, 0, 2.6])
    f.add(Displace(Ellipsoid(cb, (2.8, 2.6, 2.6)), lambda X, Y, Z: 0.15 * nz(X * 2, Y * 2, Z * 2), 0.2), k=0.5)
    r0, r1 = fp(0.36, 0.42), fp(0.3, 0.38)
    NC = 80
    tips = []
    for j in range(NC):  # clumps of fine strands drooping to the ground
        zc = 1 - 1.3 * (j + 0.5) / NC
        a = j * math.pi * (3 - math.sqrt(5)) + rng.uniform(-0.15, 0.15)
        rr = math.sqrt(max(1 - zc * zc, 0))
        d = np.array([rr * math.cos(a), rr * math.sin(a), zc])
        if d[1] < -0.35 and -0.35 < zc < 0.7 and abs(d[0]) < 0.72:
            continue  # leave a wide parting for the face
        p = cb + d * np.array([2.55, 2.35, 2.35])
        out = _n(np.array([d[0], d[1], 0]) + np.array([0, 0, 0.0001]))
        side = np.array([-out[1], out[0], 0])
        reach = 1.0 + 0.6 * rng.random()
        ctip = np.array([p[0] + out[0] * reach, p[1] + out[1] * reach, 0]) + side * rng.normal(0, 0.4)
        ns = 2 if config.FDM else int(rng.integers(2, 4))
        for s_ in range(ns):
            jit = rng.normal(0, 0.28, 3)
            root = p + side * (s_ - (ns - 1) / 2) * 0.45 + jit * np.array([1, 1, 0.5])
            mid = root + out * (0.7 + 0.3 * rng.random()) + side * rng.normal(0, 0.35) + np.array([0, 0, -0.8 - 0.6 * rng.random()])
            tz = G + 0.15 + 0.6 * rng.random() * (1 if zc > 0.2 else 0.4)
            tip = np.array([ctip[0], ctip[1], tz]) + side * rng.normal(0, 0.35) + out * rng.normal(0, 0.2)
            curl = tip + side * rng.choice([-1, 1]) * 0.45 + out * 0.25 + np.array([0, 0, 0.15])  # curled, matted tip
            wav = (mid + tip) / 2 + side * rng.normal(0, 0.3) + out * 0.25  # wavy, tangled lie
            Q = spline([root, mid, wav, tip, curl], 3)
            f.add(Tube(Q, list(np.linspace(r0, r1, len(Q)))), k=0.12)
            tips.append(tip)
    for i in range(0, len(tips) - 6, 5):  # stray strands tangled across neighbouring clumps
        a_, b_ = tips[i], tips[i + 6]
        if np.linalg.norm(a_ - b_) > 3.5:
            continue
        m_ = (a_ + b_) / 2 + np.array([0, 0, 0.6 + 0.5 * rng.random()])
        m_ += _n(np.array([m_[0] - c[0], m_[1] - c[1], 0]) + 1e-4) * 0.3
        f.add(Tube(spline([a_, m_, b_], 3), [r1] * 7), k=0.1)
    for i in range(14):  # dust balls and fluff caught in the hair
        a = rng.uniform(0, 2 * math.pi)
        zc = rng.uniform(-0.1, 0.8)
        d = np.array([math.sqrt(1 - zc * zc) * math.cos(a), math.sqrt(1 - zc * zc) * math.sin(a), zc])
        if d[1] < -0.35 and abs(d[0]) < 0.75 and zc < 0.7:
            continue
        f.add(Displace(Sphere(cb + d * np.array([2.9, 2.7, 2.7]), fp(0.38, 0.5)), lambda X, Y, Z: 0.08 * nz(X * 8, Y * 8, Z * 8), 0.1), k=0.12)
    # the face in the parting: a dark hollow, two glinting dome eyes and a little nose
    fc = c + np.array([0, -2.35, 3.0])
    f.sub(Ellipsoid(fc + np.array([0, -0.6, 0.05]), (1.35, 0.6, 1.0)), k=0.3)  # parted hollow
    f.add(Ellipsoid(fc + np.array([0, 0.1, 0]), (1.1, 0.4, 0.85)), k=0.25)  # face patch
    for sx in (-1, 1):
        e = fc + np.array([sx * 0.48, -0.32, 0.18])
        f.sub(Sphere(e + np.array([0, -0.05, 0]), 0.5), k=0.05)  # socket
        f.add(Sphere(e, 0.38), k=0.03)  # raised dome eye
        f.add(Sphere(e + np.array([sx * -0.08, -0.22, 0.17]), rf(0.16)), k=0.03)  # glint
        f.add(Tube(spline([fc + np.array([sx * 0.15, 0.1, 1.25]), fc + np.array([sx * 0.9, -0.25, 0.95]), fc + np.array([sx * 1.35, -0.35, 0.2]), fc + np.array([sx * 1.5, -0.4, -0.8])], 2), list(np.linspace(0.42, 0.34, 7))), k=0.12)  # fringe swept aside
        f.add(Tube(spline([fc + np.array([sx * 0.4, 0.15, 1.3]), fc + np.array([sx * 1.15, -0.1, 1.05]), fc + np.array([sx * 1.75, -0.2, 0.3]), fc + np.array([sx * 1.9, -0.2, -0.9])], 2), list(np.linspace(0.4, 0.32, 7))), k=0.12)
    f.add(Sphere(fc + np.array([0, -0.42, -0.32]), 0.24), k=0.05)  # little nose
    for sx in (-1, 1):  # two tiny paws peeking out
        f.add(Ellipsoid(c + np.array([sx * 1.0, -2.6, 0.35]), (0.42, 0.55, 0.3)), k=0.1)
        for k_ in range(3):
            f.add(Sphere(c + np.array([sx * 1.0 + (k_ - 1) * 0.2, -3.05, 0.3]), rf(0.17) if rf(0.17) == 0.17 else 0.2), k=0.02)
    HEAD_TOP = float(FZ + 0.45 - H)
    # ---- dust balls and a mouldy bowl
    for (x, y, s) in ((-4.5, -5.5, 0.7), (4.5, -5.8, 0.6), (-8.5, -2.0, 0.55), (7.5, -2.5, 0.75)):
        f.add(Displace(Sphere(np.array([x, y, G + s * 0.6]), s), lambda X, Y, Z: 0.12 * nz(X * 6, Y * 6, Z * 6), 0.15), k=0.15)
    bw = np.array([4.0, -8.0, G])
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - bw[0]) ** 2 + (Y - bw[1]) ** 2 + (Z - bw[2] - 1.1) ** 2) - 1.2, Z - (bw[2] + 1.0)), bw - 1.6, bw + 1.6), k=0.05)
    f.add(Displace(Ellipsoid(bw + np.array([0, 0, 0.9]), (0.8, 0.8, 0.25)), lambda X, Y, Z: 0.08 * nz(X * 6, Y * 6, Z * 6), 0.1), k=0.05)  # mould
    if config.FDM:
        f.d = (f.d - 0.2).astype(np.float32)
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
    """Top of the raised floor above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/keukegen.py",
#  "items": [
#   {"id": "detail:keukegen", "name": "Keukegen", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 11.0, "preview": "dnd-minis/previews/detail/keukegen.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["urban"],
#     "features": ["ball of hair", "centipede", "cobwebs", "crawlspace", "mushrooms", "step stone", "two eyes", "veranda"],
#     "origin": ["japanese"],
#     "pose": ["shuffling out from under a raised floor"],
#     "race": ["keukegen"],
#     "role": ["sickness bringer"]}}
#  ]}
# ///
