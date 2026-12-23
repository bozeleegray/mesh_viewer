"""Hihi, Medium, 25 mm base: the giant baboon of Japanese folklore, an ancient monkey grown huge and shaggy with age,
strong enough to carry off people, which laughs with its upper lip flipped up over its eyes and demands maiden
sacrifices from villages until a hero and his dog slay it. It crouches on a mountain shrine's stone steps beside a
toppled offering box, huge and shaggy, mid-laugh with its upper lip rolled back over its face, one great hand
clutching the shrine's torn paper streamer.

Built directly as one signed-distance field in the 25 mm frame: stone steps and a small wooden shrine with a pitched
roof and a toppled offering box; the hihi: a hulking, hunched ape body with a thick shaggy mane and long fur clumps,
long powerful arms with big hands, short bent legs, a long-muzzled baboon face with the upper lip flipped up over
the eyes in a laugh, bared teeth and fangs; a broken shimenawa rope with shide streamers.

Base (rocky): a mountain shrine.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.undead import Tube, spline

META = {"name": "Hihi", "diam": 25.0, "size": "M", "height": 15.0, "color": (120, 80, 50)}
TAGS = {"category": "monster", "race": "hihi", "creature_type": "monstrosity", "role": "giant baboon",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["giant baboon", "shaggy mane", "flipped lip laugh"],
        "pose": "crouched on shrine steps, laughing"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=8787):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 17.0), config.vox(0.075))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- stone steps rising toward the back, a small shrine on top
    for j in range(3):
        f.add(Box(np.array([0, 3.0 + 2.0 * j, G + 0.35 + 0.8 * j]), (6.5, 1.6 + 2.0 * (2 - j) * 0.0 + 1.0, 0.45 + 0.8 * j), 0.1), k=0.03)
    sh = np.array([4.5, 7.5, G + 2.4])
    f.add(Box(sh + np.array([0, 0, 1.6]), (1.6, 1.3, 1.6), 0.1), k=0.03)  # shrine body
    for s in (-1, 1):  # pitched roof
        f.add(Box(sh + np.array([s * 1.0, 0, 3.6]), (1.4, 1.8, 0.25), 0.05, rot_matrix(0, s * 30, 0)), k=0.03)
    f.add(Tube([sh + np.array([0, -1.8, 4.3]), sh + np.array([0, 1.8, 4.3])], [0.3, 0.3]), k=0.03)  # ridge
    ob = np.array([-5.0, -3.5, G + 0.8])
    f.add(Box(ob, (1.4, 0.9, 0.9), 0.1, rot_matrix(0, 70, 25)), k=0.05)  # toppled offering box
    for (dx, dy) in ((1.2, -1.2), (2.0, -0.4), (0.4, -1.9)):
        f.add(Ellipsoid(ob + np.array([dx, dy, -0.5]), (0.35, 0.35, 0.15 if rf(0.15) == 0.15 else 0.3)), k=0.03)  # spilt coins
    # ---- the hihi, crouched on the lowest step
    c = np.array([-0.5, 1.5])
    bc = np.array([c[0], c[1], G + 5.0])
    f.add(Displace(Ellipsoid(bc, (2.6, 2.1, 2.6), rot_matrix(25, 0, 0)), lambda X, Y, Z: 0.2 * nz(X * 2, Y * 2, Z * 2), 0.25), k=0.6)
    for j in range(26):  # long shaggy fur clumps
        a = rng.uniform(0, 2 * math.pi)
        z = rng.uniform(-1.6, 2.2)
        d = np.array([math.cos(a), math.sin(a), 0])
        p = bc + d * 2.2 + np.array([0, 0, z])
        f.add(Cone(p, p + d * 0.6 + np.array([0, 0.2, -1.2]), 0.55, rf(0.3)), k=0.15)
    for j in range(14):  # thick mane over the shoulders
        a = math.radians(-170 + 340 * j / 13)
        d = np.array([math.sin(a), math.cos(a), 0])
        p = bc + d * 1.8 + np.array([0, -0.4, 2.2])
        f.add(Cone(p, p + d * 1.2 + np.array([0, 0.5, -0.6]), 0.65, rf(0.3)), k=0.2)
    for sx in (-1, 1):  # short bent legs
        hp = bc + np.array([sx * 1.4, 0.4, -1.8])
        kn = hp + np.array([sx * 1.0, -1.8, 0.4])
        ft = np.array([hp[0] + sx * 0.8, hp[1] - 1.6, G + 0.4])
        f.add(Tube([hp, kn, ft + np.array([0, 0, 0.3])], [1.1, 0.8, 0.6]), k=0.3)
        f.add(Ellipsoid(ft + np.array([0, -0.6, 0]), (0.7, 1.2, 0.4)), k=0.15)
    # long powerful arms: left knuckles on the ground, right clutching a torn shide streamer
    sh_l = bc + np.array([2.3, -0.6, 1.6])
    hd_l = np.array([sh_l[0] + 1.6, sh_l[1] - 2.6, G + 0.7])
    f.add(Tube([sh_l, (sh_l + hd_l) / 2 + np.array([0.6, 0, 0.3]), hd_l], [1.0, 0.8, 0.7]), k=0.35)
    f.add(Ellipsoid(hd_l, (0.8, 0.9, 0.6)), k=0.15)
    sh_r = bc + np.array([-2.3, -0.6, 1.6])
    el_r = sh_r + np.array([-1.4, -1.4, -0.6])
    hd_r = el_r + np.array([-0.9, -0.8, 1.6])
    f.add(Tube([sh_r, el_r, hd_r], [1.0, 0.8, 0.7]), k=0.35)
    f.add(Ellipsoid(hd_r, (0.8, 0.7, 0.8)), k=0.15)
    rp = spline([hd_r + np.array([-0.3, 0, 0.5]), hd_r + np.array([-1.2, -0.3, 1.0]), hd_r + np.array([-2.2, 0.2, 0.4])], 2)
    f.add(Tube(rp, [0.4] * len(rp)), k=0.05)  # broken shimenawa rope
    for i, p in enumerate(rp[1::2]):
        for j in range(3):  # zigzag shide
            q = p + np.array([0.25 * (1 if j % 2 else -1), -0.2, -0.6 - 0.65 * j])
            f.add(Box(q, (0.38, 0.3, 0.3), 0.05), k=0.02)
    # ---- the baboon face, upper lip flipped up over the eyes in a laugh
    hc = bc + np.array([0, -2.0, 2.8])
    f.add(Ellipsoid(hc, (1.5, 1.5, 1.5)), k=0.4)
    mz = hc + np.array([0, -1.6, -0.5])
    f.add(Ellipsoid(mz, (1.0, 1.4, 0.9)), k=0.3)  # long muzzle
    f.add(Ellipsoid(hc + np.array([0, -1.3, 0.9]), (1.3, 0.7, 0.55)), k=0.2)  # upper lip flipped up over the eyes
    for j in range(7):  # bared teeth below the flipped lip
        x = -0.75 + 0.25 * j
        f.add(Box(mz + np.array([x, -1.2, 0.35]), (0.11 if rf(0.11) == 0.11 else 0.15, 0.15, 0.22), 0.03), k=0.01)
    for sx in (-1, 1):
        f.add(Cone(mz + np.array([sx * 0.7, -1.1, 0.3]), mz + np.array([sx * 0.75, -1.2, -0.5]), 0.28, rf(0.15)), k=0.02)  # fangs
        f.sub(Sphere(mz + np.array([sx * 0.3, -1.4, 0.75]), 0.15 if rf(0.15) == 0.15 else 0.18), k=0.02)  # nostrils
        f.add(Ellipsoid(hc + np.array([sx * 1.4, 0.2, 0.3]), (0.3, 0.45, 0.5)), k=0.1)  # ears
    f.sub(Ellipsoid(mz + np.array([0, -0.8, -0.25]), (0.85, 0.7, 0.4)), k=0.06)  # open laughing mouth
    f.add(Ellipsoid(mz + np.array([0, -0.4, -0.85]), (0.8, 0.9, 0.35)), k=0.15)  # lower jaw
    HEAD_TOP = float(hc[2] + 1.9 - H)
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
    """Top of its head above the base top."""
    return HEAD_TOP
