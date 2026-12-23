"""Kiyohime, Large, 50 mm base: the serpent-demon of the Dojoji legend. Spurned by the monk Anchin, the
girl Kiyohime pursued him, swam a river and turned into a great serpent; Anchin hid under the temple bell of
Dojo-ji, and she coiled round the bell and burned him alive inside it with her fury. A great bronze temple bell
lies on the temple flagstones, its hanging dragon-loop on top; the serpent's coils wrap round it three
times, and from the top rises her upper body with a hannya face: horns, a wide fanged mouth, wild hair and a
kimono torn into scales.

Built directly as one signed-distance field in the 50 mm frame: the bell (a flared bronze shell with a
rounded crown, the dragon-head hanging loop, raised bands, a grid of nipple bosses in panels, two striking
pads), the serpent (a thick scaled body spiralling three turns round the bell and trailing off on the
stones, belly plates), the woman (kimono torso with crossed collar and sleeves, clawed hands gripping the
bell's crown, a hannya head with long horns, glaring eyes, a wide jaw with fangs, wild hair),.

Base (flagstone): a temple courtyard.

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

META = {"name": "Kiyohime", "diam": 50.0, "size": "L", "height": 32.0, "color": (110, 130, 100)}
TAGS = {"category": "monster", "race": "kiyohime", "creature_type": "monstrosity", "role": "avenger",
        "weapons": [], "gear": ["temple bell"], "armor": "scales",
        "features": ["serpent body", "hannya face", "horns", "coiled round a bell"],
        "pose": "coiled three times round a temple bell, rearing from its crown"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _flame(f, root, out, length, r0, rng, rf):
    a = _n(out)
    side = _n(np.cross(a, np.array([0, 1.0, 0.0])) + np.array([1e-6, 0, 0]))
    ph = rng.uniform(0, 6)
    pts = [root] + [root + a * length * t + side * math.sin(ph + 3 * t) * 0.25 * length * t for t in (0.35, 0.7, 1.0)]
    Q = spline(pts, 4)
    n = len(Q)
    f.add(Tube(Q, [max(rf(0.3), r0 * (1 - i / (n - 1)) ** 0.9) for i in range(n)]), k=0.3)


def build(seed=7007):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 34.0), config.vox(0.125))
    nz = Noise3(0.7, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.3
    # ---- the bronze bell
    bc = np.array([0.0, 2.0])
    BH = 17.0  # bell height
    def bell_r(z):
        t = np.clip((z - G) / BH, 0, 1)
        return 8.2 - 2.2 * t ** 0.6 - 0.6 * np.exp(-((t - 0.04) / 0.04) ** 2) * 0  # slight flare at the lip
    bell = Func(lambda X, Y, Z: np.maximum(np.sqrt((X - bc[0]) ** 2 + (Y - bc[1]) ** 2) - bell_r(Z), np.maximum(G - Z, Z - (G + BH))),
                np.array([bc[0] - 9, bc[1] - 9, G - 0.5]), np.array([bc[0] + 9, bc[1] + 9, G + BH + 0.5]))
    f.add(bell, k=0.2)
    top = np.array([bc[0], bc[1], G + BH])
    f.add(Ellipsoid(top, (6.0, 6.0, 3.0)), k=0.8)  # rounded crown
    f.add(Torus(top + np.array([0, 0, 3.4]), (1.0, 0, 0), 1.6, 0.6), k=0.3)  # dragon-head hanging loop
    for sx in (-1, 1):
        f.add(Ellipsoid(top + np.array([sx * 1.4, 0, 2.6]), (1.0, 0.8, 0.9)), k=0.3)  # its two dragon heads
    for z in (G + 1.2, G + 6.0, G + 12.0):
        f.add(Torus(np.array([bc[0], bc[1], z]), (0, 0, 1.0), float(bell_r(z)) + 0.1, 0.4), k=0.15)  # raised bands
    for k_ in range(4):  # boss panels between the upper bands
        a0 = k_ * math.pi / 2 + math.pi / 4
        for i in range(3):
            for j in range(3):
                z = G + 12.8 + 1.0 * j
                a = a0 + (i - 1) * 0.16
                r = float(bell_r(z))
                f.add(Sphere(np.array([bc[0] + r * math.cos(a), bc[1] + r * math.sin(a), z]), 0.42), k=0.08)
    for a in (math.radians(-90 - 40), math.radians(-90 + 40)):  # striking pads (lotus)
        r = float(bell_r(G + 4.0))
        p = np.array([bc[0] + r * math.cos(a), bc[1] + r * math.sin(a), G + 4.0])
        f.add(Torus(p, _n(np.array([math.cos(a), math.sin(a), 0])), 1.0, 0.3), k=0.1)
    # ---- the serpent body spiralling three turns round the bell, tail trailing off on the stones
    pts = []
    for t in np.linspace(0, 1, 60):
        a = -math.pi / 2 + t * 3 * 2 * math.pi
        z = G + 1.5 + t * 14.0
        r = float(bell_r(z)) + 1.6
        pts.append(np.array([bc[0] + r * math.cos(a), bc[1] + r * math.sin(a), z]))
    tail = [np.array([bc[0] - 4.0, bc[1] - 14.5, G + 0.9]), np.array([bc[0] - 1.5, bc[1] - 11.5, G + 1.2]), pts[0] + np.array([0, -0.5, -0.3])]
    body = spline(tail, 4)[:-1] + pts
    nb = len(body)
    rad = [0.5 + 1.4 * min(1.0, i / 14) for i in range(nb)]
    scales = lambda X, Y, Z: 0.08 * np.sin(X * 3.0) * np.sin(Y * 3.0) * np.sin(Z * 3.0)
    f.add(Displace(Tube(body, rad), scales, 0.09), k=0.3)
    for i in range(4, nb - 1, 2):  # belly plates on the inside of the coil
        p = body[i]
        inward = _n(np.array([bc[0] - p[0], bc[1] - p[1], 0]))
        d = _n(body[i + 1] - body[i - 1])
        f.add(Torus(p + inward * 0.2, d, rad[i] * 0.92, 0.18), k=0.04)
    # ---- the woman rising from the crown
    wb = top + np.array([0, -1.0, 1.4])
    f.add(Cone(pts[-1], wb, 1.9, 2.0), k=0.8)  # serpent body joining the waist
    ch = wb + np.array([0, -0.8, 4.2])
    f.add(Displace(Ellipsoid(ch, (2.4, 1.8, 2.4)), lambda X, Y, Z: 0.08 * nz(X * 2, Y * 2, Z * 2), 0.09), k=0.8)  # torso in the torn kimono
    for sx in (-1, 1):
        f.add(Tube([ch + np.array([sx * 1.1, -0.9, 1.8]), ch + np.array([-sx * 0.4, -1.8, -0.8])], [0.32, 0.32]), k=0.1)  # crossed collar
        sh = ch + np.array([sx * 2.2, 0, 1.2])
        el = sh + np.array([sx * 2.0, -1.4, -2.2])
        hd = top + np.array([sx * 4.6, -3.0, 0.4])
        f.add(Tube([sh, el, hd], [0.85, 0.7, 0.55]), k=0.35)
        f.add(Displace(Ellipsoid(el + np.array([sx * 0.2, 0.4, -1.4]), (1.0, 1.4, 1.9)), lambda X, Y, Z: 0.1 * nz(X * 2, Y * 2, Z * 2), 0.12), k=0.35)  # torn sleeve
        f.add(Ellipsoid(hd, (0.6, 0.65, 0.4)), k=0.12)
        for j in range(4):  # clawed fingers gripping the crown
            d = _n(np.array([-sx * 0.2 + 0.25 * (j - 1.5), -0.6, -0.8]))
            f.add(Tube([hd + d * 0.4, hd + d * 1.1, hd + d * 1.5 + np.array([0, 0.2, -0.3])], [0.26, 0.24, rf(0.22)]), k=0.05)
    # hannya head
    hc = ch + np.array([0, -1.0, 4.4])
    f.add(Cone(ch + np.array([0, -0.2, 1.8]), hc + np.array([0, 0.4, -1.4]), 0.9, 0.85), k=0.4)
    f.add(Ellipsoid(hc, (1.85, 1.85, 2.1)), k=0.3)
    f.add(Ellipsoid(hc + np.array([0, -0.7, -1.6]), (1.7, 1.4, 1.2)), k=0.5)  # wide jaw
    fy = hc[1] - 1.85
    f.add(Ellipsoid(np.array([hc[0], fy + 0.4, hc[2] + 0.8]), (1.6, 0.45, 0.4), rot_matrix(-10, 0, 0)), k=0.25)  # knotted brow
    for sx in (-1, 1):
        e = np.array([hc[0] + sx * 0.7, fy + 0.3, hc[2] + 0.25])
        f.add(Sphere(e, 0.42), k=0.05)  # glaring eye
        f.sub(Sphere(e + np.array([0, -0.4, 0]), 0.2), k=0.02)
        f.add(Ellipsoid(e + np.array([sx * 0.15, 0.05, 0.45]), (0.6, 0.22, 0.2), rot_matrix(0, -sx * 30, 0)), k=0.06)  # slanted lid
        horn = spline([hc + np.array([sx * 0.9, 0.2, 1.5]), hc + np.array([sx * 1.6, 0.6, 3.0]), hc + np.array([sx * 1.3, 0.2, 4.5])], 3)
        f.add(Tube(horn, [0.5, 0.45, 0.4, 0.35, 0.3, rf(0.26), rf(0.24)]), k=0.15)  # long horn
    mc = np.array([hc[0], fy + 0.1, hc[2] - 1.3])
    f.sub(Ellipsoid(mc, (1.3, 0.8, 0.6)), k=0.1)  # wide snarling mouth
    for sx in (-1, 1):
        for dz in (0.45, -0.45):
            f.add(Cone(mc + np.array([sx * 0.8, 0.2, dz]), mc + np.array([sx * 0.75, 0.1, dz - math.copysign(0.55, dz)]), 0.24, rf(0.18)), k=0.03)  # fangs
    for j in range(14):  # wild hair
        a = math.radians(-120 + 240 * j / 13 + 90)
        d = np.array([math.cos(a), math.sin(a), 0])
        if d[1] < -0.5:
            continue
        p0 = hc + np.array([d[0] * 1.4, d[1] * 1.4, 1.0])
        p1 = p0 + np.array([d[0] * 1.6, d[1] * 1.2 + 0.8, -0.6])
        p2 = p1 + np.array([d[0] * 1.2, 0.8, rng.uniform(-1.8, -0.4)])
        f.add(Tube(spline([p0, p1, p2], 3), [0.5, 0.46, 0.42, 0.38, 0.35, 0.33, rf(0.3)]), k=0.15)
    HEAD_TOP = float(hc[2] + 4.7 - H)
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
    """Top of the horns above the base top."""
    return HEAD_TOP
