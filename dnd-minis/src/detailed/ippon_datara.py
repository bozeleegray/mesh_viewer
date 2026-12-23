"""Ippon-datara, Medium, 25 mm base: the one-footed bellows spirit of Japanese (Kii, Nara) folklore, a one-eyed,
one-legged mountain giant said to be the ghost of a smith who lost an eye watching the furnace and a leg pumping
the great foot-bellows (tatara); it is seen only on the twentieth of the twelfth month and leaves single footprints
a foot wide in the snow. It stands on its single leg at a mountain forge, one great eye blazing, a huge hammer
raised over an anvil with a glowing ingot, the foot-bellows and a clay furnace beside it.

Built directly as one signed-distance field in the 25 mm frame: a hulking, hunched body in a ragged leather apron,
one thick leg on a huge flat foot, powerful arms (one raising a great hammer, one holding tongs on the anvil), a bald
head with a single great eye, a heavy brow, a broad nose and a scowling mouth, wild hair at the back; an anvil on a
stump with an ingot and sparks, a clay tatara furnace with a flame mouth, a foot-bellows board, and a single giant
footprint in the snow.

Base (rocky): a snowy mountain forge.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Dress, Torus
from detailed.undead import Tube, spline

META = {"name": "Ippon-datara", "diam": 25.0, "size": "M", "height": 17.0, "color": (120, 90, 70)}
TAGS = {"category": "monster", "race": "ippon_datara", "creature_type": "giant", "role": "smith spirit",
        "weapons": ["great hammer"], "gear": ["tongs", "anvil", "bellows", "leather apron"], "armor": "none",
        "features": ["one eye", "one leg", "forge"],
        "pose": "standing on one leg, hammer raised over the anvil"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=8383):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 18.0), config.vox(0.072))
    nz = Noise3(0.8, seed)
    G = H + 0.2
    # ---- snow patch with a single giant footprint
    f.add(Displace(Ellipsoid(np.array([-5.0, -5.0, G - 0.2]), (4.5, 3.5, 0.9)), lambda X, Y, Z: 0.1 * nz(X, Y, Z), 0.12), k=0.3)
    f.sub(Ellipsoid(np.array([-5.5, -5.5, G + 0.7]), (1.3, 2.0, 0.4), rot_matrix(0, 0, 20)), k=0.08)
    # ---- clay tatara furnace with a glowing mouth, and the foot-bellows
    fu = np.array([6.0, 4.5, G])
    f.add(Displace(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - fu[0]) ** 2 + (Y - fu[1]) ** 2) - (2.4 - 0.25 * (Z - fu[2])), np.maximum(Z - (fu[2] + 5.0), (fu[2] - 0.5) - Z)),
                        fu - np.array([2.6, 2.6, 0.6]), fu + np.array([2.6, 2.6, 5.1])), lambda X, Y, Z: 0.1 * nz(X * 2, Y * 2, Z * 2), 0.12), k=0.1)
    f.sub(Ellipsoid(fu + np.array([-1.0, -1.6, 1.4]), (0.9, 0.8, 0.8)), k=0.05)  # furnace mouth
    for j in range(3):  # flames licking out
        b = fu + np.array([-1.0 + 0.4 * (j - 1), -1.9, 1.2])
        f.add(Tube(spline([b, b + np.array([0.1, -0.4, 0.8]), b + np.array([0, -0.5, 1.7 + 0.3 * (j % 2)])], 2), [0.4, 0.36, 0.3, 0.28, rf(0.22)]), k=0.1)
    f.add(Cone(fu + np.array([0, 0, 5.0]), fu + np.array([0, 0, 6.4]), 1.1, 0.7), k=0.1)  # chimney lip
    bl = np.array([1.5, 6.5, G + 0.5])
    f.add(Box(bl, (2.4, 1.2, 0.5), 0.1, rot_matrix(8, 0, 0)), k=0.05)  # foot-bellows board
    f.add(Tube([bl + np.array([0, 0, 0.6]), bl + np.array([0, 0, 1.6])], [0.35, 0.35]), k=0.03)  # pivot post
    # ---- anvil on a stump with a glowing ingot and sparks
    an = np.array([-3.0, -1.0, G])
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - an[0]) ** 2 + (Y - an[1]) ** 2) - 1.4, np.maximum(Z - (an[2] + 2.2), (an[2] - 0.5) - Z)),
               an - np.array([1.6, 1.6, 0.6]), an + np.array([1.6, 1.6, 2.3])), k=0.05)  # stump
    f.add(Box(an + np.array([0, 0, 2.7]), (1.4, 0.6, 0.45), 0.05), k=0.05)  # anvil face
    f.add(Box(an + np.array([0, 0, 2.25]), (0.5, 0.45, 0.25), 0.05), k=0.05)
    f.add(Cone(an + np.array([-1.4, 0, 2.8]), an + np.array([-2.4, 0, 2.85]), 0.45, rf(0.2)), k=0.05)  # horn
    f.add(Box(an + np.array([0.2, 0, 3.3]), (0.7, 0.3, 0.2 if rf(0.2) == 0.2 else 0.3), 0.08), k=0.03)  # glowing ingot
    for (dx, dz) in ((-0.8, 1.2), (0.5, 1.6), (1.2, 1.0)):  # sparks on wires
        f.add(Tube([an + np.array([0.2, 0, 3.4]), an + np.array([dx, -0.6, 3.4 + dz])], [0.25 if rf(0.25) == 0.25 else 0.3] * 2), k=0.02)
        f.add(Sphere(an + np.array([dx, -0.6, 3.4 + dz]), 0.32), k=0.02)
    # ---- the hulking one-legged smith
    c = np.array([1.5, 0.5])
    ft = np.array([c[0], c[1] - 0.5, G + 0.5])
    f.add(Ellipsoid(ft + np.array([0, -0.8, 0]), (1.4, 2.2, 0.6)), k=0.2)  # huge flat foot
    for k_ in range(5):
        f.add(Sphere(ft + np.array([-0.8 + 0.4 * k_, -2.9, 0.0]), 0.38), k=0.06)
    hip = np.array([c[0], c[1], G + 5.0])
    kn = np.array([c[0], c[1] - 0.6, G + 2.8])
    f.add(Tube([hip, kn, ft + np.array([0, 0, 0.4])], [1.5, 1.2, 1.0]), k=0.35)  # one thick leg
    f.add(Dress((c[0], c[1], G + 3.2), 1.9, 1.6, G + 6.8, G + 3.2, flare=0.12, folds=(0.25, 8), hem_amp=0.3, bead=0.3, ragged=0.4, seed=seed), k=0.2)  # leather apron/kilt
    tc = np.array([c[0], c[1], G + 8.4])
    f.add(Ellipsoid(tc, (2.4, 1.7, 2.3), rot_matrix(15, 0, 0)), k=0.7)  # hunched body
    f.add(Box(tc + np.array([0, -1.6, -0.6]), (1.3, 0.3, 1.6), 0.2, rot_matrix(15, 0, 0)), k=0.15)  # apron bib
    # right arm raises the great hammer; left holds tongs on the anvil
    sh_r = tc + np.array([-2.3, -0.3, 1.3])
    el_r = sh_r + np.array([-0.8, -0.6, 1.8])
    hd_r = el_r + np.array([0.6, -0.4, 1.6])
    f.add(Tube([sh_r, el_r, hd_r], [1.1, 0.85, 0.7]), k=0.35)
    f.add(Sphere(hd_r, 0.7), k=0.12)
    hh = hd_r + np.array([-0.2, -1.6, 1.2])
    f.add(Tube([hd_r + np.array([0.1, 0.5, -0.4]), hh], [0.35, 0.35]), k=0.04)  # haft
    f.add(Box(hh, (0.7, 0.7, 1.2), 0.1, rot_matrix(-35, 0, 0)), k=0.04)  # hammer head
    sh_l = tc + np.array([2.3, -0.3, 1.0])
    hd_l = an + np.array([1.6, -0.6, 3.6])
    el_l = (sh_l + hd_l) / 2 + np.array([0.6, -0.8, -1.0])
    f.add(Tube([sh_l, el_l, hd_l], [1.1, 0.85, 0.7]), k=0.35)
    f.add(Sphere(hd_l, 0.7), k=0.12)
    f.add(Tube([hd_l, an + np.array([0.4, 0, 3.45])], [0.3, 0.3]), k=0.03)  # tongs
    # bald head with a single great eye
    hc = tc + np.array([0, -1.5, 2.6])
    f.add(Tube([tc + np.array([0, -0.6, 1.8]), hc + np.array([0, 0.4, -0.7])], [1.0, 0.9]), k=0.4)
    f.add(Ellipsoid(hc, (1.4, 1.35, 1.45)), k=0.3)
    e = hc + np.array([0, -1.15, 0.3])
    f.sub(Sphere(e, 0.7), k=0.06)
    f.add(Sphere(e + np.array([0, 0.1, 0]), 0.62), k=0.03)  # single great eye
    f.sub(Sphere(e + np.array([0, -0.55, 0]), 0.25), k=0.02)
    f.add(Ellipsoid(hc + np.array([0, -1.1, 1.0]), (1.1, 0.45, 0.3)), k=0.15)  # heavy brow
    f.add(Cone(hc + np.array([0, -1.35, -0.3]), hc + np.array([0, -1.7, -0.6]), 0.45, 0.4), k=0.15)  # broad nose
    f.sub(Ellipsoid(hc + np.array([0, -1.2, -1.0]), (0.6, 0.25, 0.14 if rf(0.14) == 0.14 else 0.2)), k=0.04)  # scowl
    for j in range(9):  # wild hair at the back
        a = math.radians(-100 + 25 * j)
        d = np.array([math.sin(a), math.cos(a), 0])
        p = hc + d * 1.2 + np.array([0, 0.3, 0.3])
        f.add(Cone(p, p + d * 1.0 + np.array([0, 0.6, -0.8]), 0.5, rf(0.28)), k=0.12)
    HEAD_TOP = float(hh[2] + 1.2 - H)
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
    """Top of the raised hammer above the base top."""
    return HEAD_TOP
