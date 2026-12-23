"""Yamauba, Medium, 25 mm base: the mountain hag of Japanese folklore, an old woman of the deep mountains with
wild, unkempt white hair, a ragged kimono and a mouth that splits wide enough to swallow a child whole. She waits
for lost travellers at her lonely hut and sharpens her knife at night. She stands hunched on a mountain path in
front of a whetstone, a long carving knife in one bony hand and a lantern hanging from a staff in the other, her
great mane of hair streaming down her back, her mouth split in a huge grin.

Built directly as one signed-distance field in the 25 mm frame: a hunched, ragged-hemmed kimono with folds, an
obi sash, wide tattered sleeves, bony forearms and clawed hands; a gaunt face with sunken cheeks, a hooked nose,
glaring eyes, a huge grinning mouth full of teeth, and an enormous mane of tangled white hair falling to her
knees; a carving knife, a gnarled staff with a hanging paper lantern, a whetstone on a stump, and mountain rocks.

Base (rocky): a mountain path.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Dress, Torus
from detailed.undead import Tube, spline

META = {"name": "Yamauba", "diam": 25.0, "size": "M", "height": 19.0, "color": (190, 185, 170)}
TAGS = {"category": "monster", "race": "yamauba", "creature_type": "fey", "role": "mountain hag",
        "weapons": ["carving knife"], "gear": ["staff", "lantern", "whetstone"], "armor": "none",
        "features": ["wild white hair", "ragged kimono", "splitting grin", "clawed hands"],
        "pose": "hunched on a mountain path, knife raised, lantern on a staff"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=2525):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 20.0), config.vox(0.075))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- mountain rocks and a stump with a whetstone
    for (x, y, sx_, sy_, sz_) in ((6.5, 5.5, 3.2, 2.6, 3.0), (-7.5, 5.0, 2.6, 2.4, 2.0), (8.0, -4.5, 1.6, 1.4, 1.0)):
        f.add(Displace(Ellipsoid(np.array([x, y, G]), (sx_, sy_, sz_)), lambda X, Y, Z: 0.25 * nz(X * 1.5, Y * 1.5, Z * 1.5), 0.3), k=0.3)
    sc = np.array([5.2, -2.0])
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - sc[0]) ** 2 + (Y - sc[1]) ** 2) - 1.5, np.maximum(Z - (G + 2.4), (G - 0.5) - Z)),
               (sc[0] - 2, sc[1] - 2, G - 1), (sc[0] + 2, sc[1] + 2, G + 2.6)), k=0.15)  # stump
    f.add(Box(np.array([sc[0], sc[1], G + 2.75]), (1.0, 0.45, 0.35), 0.1, rot_matrix(0, 0, 20)), k=0.1)  # whetstone
    # ---- ragged kimono, hunched
    c = np.array([-0.5, 0.2])
    f.add(Dress((c[0], c[1], G), 1.5, 1.3, G + 7.0, G + 0.0, flare=0.22, folds=(0.25, 11), hem_amp=0.35, bead=0.3,
                ragged=0.35, seed=seed), k=0.2)
    sh = np.array([c[0], c[1] - 0.6, G + 10.0])
    f.add(Ellipsoid(np.array([c[0], c[1] + 0.2, G + 8.2]), (1.7, 1.4, 2.0), rot_matrix(25, 0, 0)), k=0.6)  # hunched torso
    f.add(Ellipsoid(np.array([c[0], c[1] + 0.6, G + 9.6]), (1.8, 1.3, 1.1)), k=0.5)  # hump of the back
    f.add(Torus(np.array([c[0], c[1] + 0.05, G + 6.9]), np.array([0, 0.15, 1.0]), 1.55, 0.45), k=0.2)  # obi
    # ---- head: gaunt face, hooked nose, a huge grin
    hc = np.array([c[0], c[1] - 1.7, G + 11.3])
    f.add(Tube([sh + np.array([0, 0.6, -0.3]), hc + np.array([0, 0.5, -0.6])], [0.85, 0.7]), k=0.3)
    f.add(Ellipsoid(hc, (1.1, 1.15, 1.35)), k=0.3)
    f.add(Ellipsoid(hc + np.array([0, -0.85, 0.5]), (0.85, 0.35, 0.22)), k=0.15)  # brow
    for sx in (-1, 1):
        e = hc + np.array([sx * 0.42, -0.95, 0.3])
        f.sub(Sphere(e, 0.27), k=0.06)
        f.add(Sphere(e + np.array([0, 0.03, 0]), 0.2 if rf(0.2) == 0.2 else 0.23), k=0.02)  # glaring eyes
        f.add(Ellipsoid(hc + np.array([sx * 0.6, -0.75, -0.05]), (0.28, 0.25, 0.3)), k=0.1)  # cheekbones
    f.add(Tube(spline([hc + np.array([0, -1.05, 0.25]), hc + np.array([0, -1.45, -0.05]), hc + np.array([0, -1.3, -0.35])], 2),
               [0.26, 0.28, 0.27, 0.25, rf(0.22)]), k=0.1)  # hooked nose
    mo = hc + np.array([0, -0.95, -0.7])
    f.sub(Ellipsoid(mo, (0.85, 0.5, 0.3)), k=0.08)  # mouth split wide
    for j in range(7):  # teeth
        x = -0.6 + 0.2 * j
        f.add(Cone(mo + np.array([x, -0.3, 0.3]), mo + np.array([x, -0.32, 0.02]), 0.13 if rf(0.13) == 0.13 else 0.14, rf(0.1)), k=0.02)
    f.add(Ellipsoid(hc + np.array([0, -0.75, -1.15]), (0.45, 0.35, 0.28)), k=0.15)  # pointed chin
    # ---- enormous tangled mane of white hair streaming down her back
    for j in range(26):
        a = math.radians(-120 + 240 * j / 25)  # around the back of the head
        d = np.array([math.sin(a), math.cos(a), 0.0])
        p = hc + d * 0.85 + np.array([0, 0, 0.6 - 0.2 * abs(math.cos(a))])
        dn = rng.uniform(4.5, 8.5)
        wig = rng.uniform(-0.6, 0.6)
        Q = spline([p, p + d * 1.4 + np.array([wig, 0.4, -1.0]), p + d * 2.0 + np.array([-wig, 0.8, -dn * 0.55]),
                    p + d * 2.2 + np.array([wig * 1.5, 1.0, -dn])], 2)
        f.add(Tube(Q, np.linspace(0.6, 0.42, len(Q)).tolist()), k=0.2)
    for j in range(8):  # wild strands on the crown
        a = j * 2 * math.pi / 8
        p = hc + np.array([0.5 * math.cos(a), 0.5 * math.sin(a) + 0.2, 1.1])
        f.add(Cone(p, p + np.array([0.9 * math.cos(a), 0.9 * math.sin(a) + 0.3, 0.5]), 0.42, rf(0.28)), k=0.15)
    # ---- arms in tattered sleeves; bony clawed hands
    for sx in (-1, 1):
        s0 = sh + np.array([sx * 1.4, 0.4, -0.2])
        if sx > 0:  # her left raises the carving knife
            el = s0 + np.array([0.9, -1.0, -0.8])
            hd = el + np.array([0.3, -1.4, 1.4])
        else:  # her right grips the staff
            el = s0 + np.array([-0.9, -1.0, -1.4])
            hd = el + np.array([-0.5, -1.3, 0.0])
        # wide tattered sleeve hanging from the upper arm
        f.add(Tube([s0, el], [0.75, 0.75]), k=0.3)
        f.add(Ellipsoid((s0 + el) / 2 + np.array([0, 0.3, -0.9]), (0.7, 0.9, 1.3)), k=0.3)
        for t in range(3):
            q = (s0 + el) / 2 + np.array([sx * 0.2 * (t - 1), 0.2 + 0.4 * (t - 1), -2.0])
            f.add(Cone(q + np.array([0, 0, 0.6]), q + np.array([0, 0, -0.5]), 0.4, rf(0.28)), k=0.1)
        f.add(Tube([el, hd], [0.36, 0.32]), k=0.15)  # bony forearm
        f.add(Sphere(hd, 0.42), k=0.12)
        for k_ in range(4):  # claws
            dk = _n(np.array([sx * (0.3 - 0.2 * k_), -1.0, -0.6]))
            f.add(Cone(hd + dk * 0.3, hd + dk * 0.95, 0.15 if rf(0.15) == 0.15 else 0.17, rf(0.12)), k=0.05)
        if sx > 0:
            kb = hd + np.array([0, 0, 0.2])
            f.add(Tube([kb + np.array([0, 0, -0.4]), kb + np.array([0, 0, 0.7])], [0.32, 0.32]), k=0.05)  # hilt
            f.add(Func(lambda X, Y, Z, kb=kb: np.maximum(np.maximum(np.abs(Y - kb[1]) - 0.3, np.abs(X - kb[0] - 0.25 + 0.08 * (Z - kb[2] - 0.7)) - 0.5 + 0.1 * np.clip(Z - kb[2] - 0.7, 0, 3)),
                                                              np.maximum((kb[2] + 0.7) - Z, Z - (kb[2] + 3.6))),
                       kb - np.array([1, 2, 1]), kb + np.array([1, 2, 4.0])), k=0.05)  # broad carving blade
        else:
            sb = np.array([hd[0] - 0.2, hd[1] - 0.2, G - 0.3])
            st = hd + np.array([0, 0, 4.2])
            f.add(Tube(spline([sb, (sb + st) / 2 + np.array([0.2, 0.1, 0]), st], 2), [0.42, 0.4, 0.38, 0.36, 0.36]), k=0.1)  # staff
            hook = st + np.array([0, -1.2, 0.2])
            f.add(Tube(spline([st, st + np.array([0, -0.7, 0.6]), hook], 2), [0.36, 0.34, 0.32, 0.32, 0.32]), k=0.06)
            ln = hook + np.array([0, 0, -1.9])
            f.add(Tube([hook, ln + np.array([0, 0, 1.0])], [0.3, 0.3]), k=0.04)  # cord
            f.add(Ellipsoid(ln, (0.75, 0.75, 1.0)), k=0.05)  # paper lantern
            for z in (-0.5, 0.0, 0.5):
                f.add(Torus(ln + np.array([0, 0, z]), (0, 0, 1), 0.68 + (0.05 if z == 0 else 0.0), 0.14), k=0.02)
            f.add(Cone(ln + np.array([0, 0, 0.8]), ln + np.array([0, 0, 1.1]), 0.45, 0.4), k=0.04)
    HEAD_TOP = float(hc[2] + 2.2 - H)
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
    """Top of her hair above the base top."""
    return HEAD_TOP
