"""Kurobozu, Medium, 25 mm base: the black monk of Japanese folklore, a shapeless, pitch-black figure like a
shaven-headed monk that creeps into houses at night to suck the breath of sleepers and lick their faces with
its long tongue. It stoops over a sleeper on a futon laid on the tatami, its robe dissolving into smoke
along the floor behind it, its smooth bald head bowed low, a long tongue reaching for the sleeper's face,
its long hands hovering; the sleeper's pillow and a guttering lamp beside the bed.

Built directly as one signed-distance field in the 25 mm frame: tatami with grain and borders; a futon
(mattress with a rolled edge, a quilt over the sleeper's body, a block pillow, the sleeper's head with a
topknot); the black monk: a tall stooped robe that frays into smoke tendrils on the floor, a smooth egg
head with only a wide mouth and a long tongue, two long-fingered hands; a standing oil lamp.

Base (flagstone): tatami laid over the base top.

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

META = {"name": "Kurobozu", "diam": 25.0, "size": "M", "height": 17.0, "color": (40, 40, 46)}
TAGS = {"category": "monster", "race": "kurobozu", "creature_type": "undead", "role": "breath thief",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["black monk", "featureless head", "long tongue", "smoke body"],
        "pose": "stooping over a sleeper on a futon, tongue reaching"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=3838):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 18.5), config.vox(0.08))
    nz = Noise3(0.7, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.15
    TT = G + 0.6
    # ---- tatami floor (solid down into the base so no thin plate floats over the joints)
    f.add(Box(np.array([0, 0, (TT + H - 0.5) / 2]), np.array([12.5, 12.5, (TT - H + 0.5) / 2]), 0.05), k=0.0)
    f.sub(Box(np.array([0, 0, TT + 0.05]), np.array([12.5, 0.3, 0.25]), 0.0), k=0.03)  # seam between mats
    for x in np.arange(-12.0, 12.0, 0.8):
        f.sub(Box(np.array([x, 0, TT + 0.02]), np.array([0.07, 12.5, 0.07]), 0.0), k=0.0)  # grain
    # ---- the futon and the sleeper, at the front
    fc = np.array([-0.5, -4.6, TT])
    f.add(Box(fc + np.array([0, 0, 0.55]), np.array([6.2, 2.9, 0.55]), 0.4), k=0.1)  # mattress
    qc = fc + np.array([0.9, 0, 1.4])
    f.add(Ellipsoid(qc, (4.6, 2.7, 0.95)), k=0.6)  # quilt over the body, smooth
    def qtop(x, y):  # point on the quilt's top surface
        zz = 1 - ((x - qc[0]) / 4.6) ** 2 - ((y - qc[1]) / 2.7) ** 2
        return np.array([x, y, qc[2] + 0.95 * math.sqrt(max(zz, 0.0))]) if zz > 0.05 else None
    for i, x in enumerate(np.arange(qc[0] - 3.3, qc[0] + 3.4, 1.65)):  # patchwork: alternate patches raised a little
        for j, y in enumerate(np.arange(qc[1] - 1.8, qc[1] + 1.9, 1.2)):
            t = qtop(x, y)
            if t is not None and (i + j) % 2 == 0:
                f.add(Ellipsoid(t - np.array([0, 0, 0.1]), (0.75, 0.55, 0.2)), k=0.25)
    sg = config.fdm_pick(0.32, 0.5)
    for x in np.arange(qc[0] - 2.5, qc[0] + 2.6, 1.65):  # stitched seams between the patches
        pts = [qtop(x, y) for y in np.linspace(qc[1] - 2.3, qc[1] + 2.3, 9)]
        pts = [p_ + np.array([0, 0, 0.18]) for p_ in pts if p_ is not None]
        if len(pts) > 2:
            f.sub(Tube(pts, [sg] * len(pts)), k=0.05)
    for y in np.arange(qc[1] - 1.2, qc[1] + 1.3, 1.2):
        pts = [qtop(x, y) for x in np.linspace(qc[0] - 4.1, qc[0] + 4.1, 13)]
        pts = [p_ + np.array([0, 0, 0.18]) for p_ in pts if p_ is not None]
        if len(pts) > 2:
            f.sub(Tube(pts, [sg] * len(pts)), k=0.05)
    f.add(Box(fc + np.array([-4.4, 0, 1.6]), np.array([0.9, 1.4, 0.55]), 0.35), k=0.1)  # block pillow
    sh = fc + np.array([-4.2, 0, 2.6])
    f.add(Ellipsoid(sh, (0.95, 1.05, 0.9)), k=0.15)  # sleeper's head
    f.add(Ellipsoid(sh + np.array([-0.4, 0, 0.75]), (0.45, 0.35, 0.3)), k=0.1)  # topknot
    for sy in (-0.4, 0.4):  # eyes screwed shut, a crease beside each
        f.sub(Tube([sh + np.array([0.55, sy - 0.2, 0.45]), sh + np.array([0.75, sy, 0.38]), sh + np.array([0.55, sy + 0.2, 0.45])], [rf(0.13)] * 3), k=0.03)
    f.add(Ellipsoid(sh + np.array([0.85, 0, 0.35]), (0.32, 0.22, 0.3)), k=0.12)  # nose
    f.sub(Ellipsoid(sh + np.array([0.95, 0, -0.1]), (0.32, 0.32, 0.26)), k=0.08)  # mouth gasping open
    for dyh in (-0.45, -0.15, 0.15, 0.45):  # a hand clutching the quilt's edge up under the chin
        k0 = fc + np.array([-2.9, dyh, 2.3])
        f.add(Tube([k0 + np.array([-0.2, 0, 0.1]), k0 + np.array([0.15, 0, 0.25]), k0 + np.array([0.35, 0, -0.15])], [rf(0.22), rf(0.2), rf(0.18)]), k=0.06)
    # ---- the black monk stooping over from behind the futon
    smoke = lambda X, Y, Z: 0.03 * nz(X, Y, Z)  # noqa: E731  smooth, matte
    bx, by = -1.4, 1.6
    robe = spline([np.array([bx, by + 0.3, TT + 0.6]), np.array([bx, by + 0.1, TT + 5.0]), np.array([bx - 0.4, by - 0.8, TT + 10.5]),
                   np.array([bx - 1.4, by - 2.6, TT + 13.2])], 4)
    n = len(robe)
    f.add(Displace(Tube(robe, [3.0 - 1.4 * i / (n - 1) for i in range(n)]), smoke, 0.14), k=0.8)  # tall stooped robe
    f.add(Displace(Ellipsoid(np.array([bx - 0.6, by - 1.0, TT + 11.2]), (2.4, 1.8, 1.6)), smoke, 0.14), k=0.8)  # hunched shoulders
    for a in np.linspace(-150, 150, 9):  # deep folds falling from the shoulders to the hem
        r = math.radians(a + 180)
        d = np.array([math.sin(r), -math.cos(r), 0])
        pts = []
        for i in range(0, n - 4, 3):
            rad = 3.0 - 1.4 * i / (n - 1)
            pts.append(robe[i] + d * (rad - 0.05) + np.array([0.1 * math.sin(i * 0.5 + a), 0, 0]))
        f.add(Tube(pts, [0.55] + [0.42] * (len(pts) - 1)), k=0.35)
    for j in range(9):  # robe fraying into smoke tendrils along the floor behind
        a = math.radians(rng.uniform(-30, 210))
        d = np.array([math.cos(a), math.sin(a), 0])
        if d[1] < -0.3:
            continue
        p0 = np.array([bx, by, TT + 0.9]) + d * 2.4
        p1 = p0 + d * 2.2 + np.array([0, 0, -0.3])
        p2 = p1 + d * 1.8 + np.array([rng.uniform(-0.8, 0.8), rng.uniform(-0.8, 0.8), 0.6])
        f.add(Tube(spline([p0, p1, p2], 3), [0.85, 0.75, 0.62, 0.52, 0.45, 0.4, rf(0.35)]), k=0.4)
    hc = robe[-1] + np.array([-0.6, -1.0, -0.4])
    f.add(Cone(robe[-1], hc + np.array([0.4, 0.6, 0.3]), 0.9, 0.9), k=0.4)  # neck
    f.add(Ellipsoid(hc, (1.6, 1.75, 2.0), rot_matrix(-40, 0, 10)), k=0.3)  # smooth egg head bowed low
    HEAD_TOP = float(max(p[2] for p in robe) + 2.0 - H)
    f.add(Ellipsoid(hc + np.array([-0.2, -1.0, 0.75]), (1.3, 0.55, 0.4), rot_matrix(-40, 0, 10)), k=0.4)  # faint brow ridge
    mc = hc + np.array([-0.3, -1.3, -1.1])
    f.add(Ellipsoid(mc + np.array([0.0, 0.25, -0.15]), (1.35, 0.95, 0.85), rot_matrix(-40, 0, 10)), k=0.5)  # heavy jaw round the mouth
    f.sub(Ellipsoid(mc, (0.95, 0.6, 0.45), rot_matrix(-40, 0, 10)), k=0.1)  # wide mouth, the only feature
    tip = sh + np.array([0.55, -0.75, 0.35])  # on the sleeper's cheek
    tongue = spline([mc + np.array([0, 0.2, 0]), mc + np.array([-0.2, -0.9, -0.5]), mc + np.array([-1.3, -0.9, -1.4]),
                     mc + np.array([-0.9, -1.8, -2.5]), (mc + tip) / 2 + np.array([-0.6, -0.6, 0.2]), tip + np.array([0.2, -0.3, 0.6])], 4)
    nt = len(tongue)
    f.add(Tube(tongue, [config.fdm_pick(0.55, 0.62) - 0.15 * i / (nt - 1) for i in range(nt)]), k=0.12)  # long sinuous tongue
    f.add(Ellipsoid(tip + np.array([0.05, -0.05, 0.15]), (0.75, 0.6, config.fdm_pick(0.32, 0.45)), rot_matrix(0, -25, 20)), k=0.2)  # broad, wet tip on the cheek
    f.add(Tube([tip + np.array([-0.1, -0.2, 0.0]), tip + np.array([-0.15, -0.3, -0.6])], [rf(0.24), rf(0.28)]), k=0.08)  # a drip of saliva
    for sx in (-1, 1):  # long hands hovering over the sleeper
        s0 = np.array([bx - 0.6 + sx * 2.0, by - 1.0, TT + 10.8])
        e0 = s0 + np.array([sx * 0.8, -2.2, -2.4])
        h0 = fc + np.array([0.3 + sx * 1.8, 0.5 + 0.8 * sx, 3.9])
        f.add(Displace(Tube(spline([s0, e0, h0], 3), [r + config.fdm_pick(0, 0.1) for r in (1.0, 0.9, 0.75, 0.62, 0.5, 0.42, 0.38)]), smoke, 0.14), k=0.5)  # sleeve and arm
        f.add(Ellipsoid(h0, (0.55, 0.65, config.fdm_pick(0.3, 0.45))), k=0.12)
        for j in range(4):
            r = math.radians((j - 1.5) * 18)
            d = np.array([math.sin(r), -math.cos(r), -0.35])
            f.add(Tube(spline([h0 + _n(d) * 0.4, h0 + _n(d) * 1.2, h0 + _n(d) * 1.8 + np.array([0, 0, -0.4])], 2), [config.fdm_pick(0.24, 0.5), config.fdm_pick(0.22, 0.48), rf(0.2), rf(0.18), rf(0.17)]), k=0.05)
    # ---- standing oil lamp by the bed
    lc = np.array([6.6, -1.2, TT])
    f.add(Box(lc + np.array([0, 0, 0.25]), np.array([1.2, 1.2, 0.25]), 0.12), k=0.1)  # andon: its base board
    lpw = config.fdm_pick(0.32, 0.5)
    for sx in (-1, 1):
        for sy in (-1, 1):
            f.add(Box(lc + np.array([sx * 0.95, sy * 0.95, 2.6]), np.array([lpw, lpw, 2.35]), 0.04), k=0.04)  # corner posts
    f.add(Box(lc + np.array([0, 0, 3.4]), np.array([0.95, 0.95, 1.5]), 0.05), k=0.04)  # the paper shade
    for z in (1.9, 4.9):
        f.add(Box(lc + np.array([0, 0, z]), np.array([1.1, 1.1, config.fdm_pick(0.28, 0.4)]), 0.04), k=0.04)  # frame rails
    f.add(Tube([lc + np.array([-0.95, 0, 5.0]), lc + np.array([0, 0, 6.0]), lc + np.array([0.95, 0, 5.0])], [rf(0.3)] * 3), k=0.05)  # carrying handle
    od = np.array([4.6, -3.6, TT])  # a dish of lamp oil knocked over, oil spilled across the tatami
    f.add(Cone(od, od + np.array([0, 0, 0.3]), 0.7, 0.85), k=0.06)
    f.add(Ellipsoid(od + np.array([-0.9, 0.3, -0.05]), (1.4, 0.9, 0.16)), k=0.15)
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
    """Top of the hunched robe above the base top."""
    return HEAD_TOP
