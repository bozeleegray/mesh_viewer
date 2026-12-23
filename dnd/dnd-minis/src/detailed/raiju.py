"""Raiju, Medium, 25 mm base: the thunder beast of Japanese folklore, the companion of the thunder god
Raijin, a lithe wolf- or weasel-like animal made of lightning that leaps down with the bolt during storms and
leaves claw marks on the trees it strikes. It crouches snarling on the stump of a tree it has just split,
its fur bristling in spikes, crackling bolts forking off its back and legs, its tail a jagged zigzag of
lightning, the stump scorched and torn open beneath its claws.

Built directly as one signed-distance field in the 25 mm frame: a split, charred stump (two halves leaning
apart, a burnt splintered crown, claw gouges, roots); a lean crouched beast (deep chest, tucked belly,
haunches, four legs with clawed paws gripping the stump, a long wolf-weasel head with pricked ears, a
snarling jaw with fangs) with bristling spike tufts along its back and cheeks, a zigzag lightning tail and
forked bolts crackling off its body; scorched ground with a few smoking embers.

Base (earth): scorched ground.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.undead import Tube, spline

META = {"name": "Raiju", "diam": 25.0, "size": "M", "height": 17.0, "color": (90, 110, 150)}
TAGS = {"category": "monster", "race": "raiju", "creature_type": "elemental", "role": "storm beast",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["lightning body", "zigzag tail", "bristling fur", "split stump"],
        "pose": "crouched snarling on a lightning-split stump"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _bolt(f, a, b, n, jag, rng, r0, r1):
    """A zigzag lightning bolt from a to b in n straight segments, jagging sideways by up to jag."""
    d = b - a
    side = _n(np.cross(d, np.array([0.3, 0.2, 1.0])))
    side2 = _n(np.cross(d, side))
    pts = [a]
    for i in range(1, n):
        t = i / n
        off = (side * (1 if i % 2 else -1) * rng.uniform(0.5, 1.0) + side2 * rng.uniform(-0.4, 0.4)) * jag
        pts.append(a + d * t + off)
    pts.append(b)
    rs = [r0 + (r1 - r0) * i / n for i in range(n + 1)]
    for i in range(n):
        f.add(Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), k=0.05)
    return pts


def build(seed=4141):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 19.0), config.vox(0.075))
    nz = Noise3(0.6, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    bark = lambda X, Y, Z: 0.1 * nz(X * 1.5, Y * 1.5, Z * 0.5)
    # ---- the split stump: two halves leaning apart, charred splintered crown
    ST = G + 5.6
    for sx in (-1, 1):
        half = Func(lambda X, Y, Z, sx=sx: np.maximum(np.maximum(np.sqrt(X ** 2 + (Y - 1.0) ** 2) - (3.0 - 0.12 * (Z - G)), sx * (-X) + 0.25),
                                                        np.maximum(G - 0.5 - Z, Z - (ST + 0.4 * sx * X * 0.3))),
                    np.array([-3.4, -2.4, G - 0.6]), np.array([3.4, 4.4, ST + 1.5]))
        f.add(Displace(half, bark, 0.12), k=0.1)
        for j in range(6):  # splinters on the burnt crown
            x = sx * rng.uniform(0.6, 2.4)
            y = 1.0 + rng.uniform(-2.0, 2.0)
            if x * x + (y - 1.0) ** 2 > 6.0:
                continue
            p = np.array([x, y, ST - 0.2])
            f.add(Cone(p, p + np.array([sx * 0.3, 0, rng.uniform(0.8, 1.6)]), 0.35, rf(0.26)), k=0.08)
    for a in (-120, -40, 30, 100, 170, 240):  # roots
        r = math.radians(a)
        d = np.array([math.cos(r), math.sin(r), 0])
        p0 = np.array([0, 1.0, G + 1.5]) + d * 2.6
        f.add(Displace(Tube(spline([p0, p0 + d * 1.8 + np.array([0, 0, -1.0]), p0 + d * 3.2 + np.array([0, 0, -1.6])], 3), [0.9, 0.75, 0.6, 0.5, 0.42, 0.38, 0.36]), bark, 0.1), k=0.5)
    for j in range(4):  # claw gouges down the front
        f.sub(Cone(np.array([-1.2 + 0.6 * j, -2.0, ST - 0.6]), np.array([-1.3 + 0.6 * j, -2.1, ST - 3.2]), 0.16), k=0.03)
    # ---- the crouched beast on the stump
    furf = lambda X, Y, Z: 0.08 * nz(X * 2, Y * 2, Z * 2)
    ch = np.array([0, -0.6, ST + 3.0])
    hp = np.array([0, 3.0, ST + 2.6])
    f.add(Displace(Ellipsoid(ch, (1.7, 1.9, 1.8)), furf, 0.09), k=0.6)  # deep chest
    f.add(Displace(Ellipsoid(hp, (1.7, 1.6, 1.6)), furf, 0.09), k=0.6)  # haunches
    f.add(Displace(Tube(spline([ch + np.array([0, 0.3, 0.6]), (ch + hp) / 2 + np.array([0, 0, 1.0]), hp + np.array([0, 0, 0.5])], 3), [1.4, 1.2, 1.05, 1.0, 1.05, 1.15, 1.3]), furf, 0.09), k=0.6)  # arched back, tucked belly
    for sx in (-1, 1):
        sh = ch + np.array([sx * 1.1, -0.3, -0.6])
        pw = np.array([sx * 1.4, -1.5, ST + 0.35])
        f.add(Tube(spline([sh, sh + np.array([sx * 0.3, -0.5, -1.1]), pw], 3), [0.7, 0.6, 0.52, 0.46, 0.42, 0.4, 0.4]), k=0.35)  # foreleg
        hk = hp + np.array([sx * 1.2, 0.2, -0.4])
        hpw = np.array([sx * 1.6, 2.4, ST + 0.35 + (0.4 if sx > 0 else 0.0)])
        f.add(Tube(spline([hk, hk + np.array([sx * 0.4, 1.0, -1.0]), hk + np.array([sx * 0.3, -0.2, -1.6]), hpw], 3), [0.9, 0.75, 0.55, 0.48, 0.44, 0.42, 0.42, 0.42, 0.42, 0.42]), k=0.35)  # hind leg
        for p in (pw, hpw):
            f.add(Ellipsoid(p + np.array([0, -0.25, 0]), (0.45, 0.6, 0.3)), k=0.15)
            for j in (-1, 0, 1):
                c0 = p + np.array([j * 0.25, -0.75, 0])
                f.add(Cone(c0, c0 + np.array([0, -0.35, -0.45]), rf(0.18), rf(0.16)), k=0.04)  # claws
    # long wolf-weasel head, snarling, pricked ears
    hc = ch + np.array([0, -2.2, 1.6])
    f.add(Cone(ch + np.array([0, -0.8, 1.0]), hc + np.array([0, 0.6, -0.2]), 1.0, 0.9), k=0.4)  # neck
    f.add(Ellipsoid(hc, (1.15, 1.3, 1.0)), k=0.3)
    f.add(Cone(hc + np.array([0, -0.8, -0.15]), hc + np.array([0, -2.5, -0.35]), 0.72, 0.38), k=0.3)  # muzzle
    f.add(Sphere(hc + np.array([0, -2.6, -0.25]), 0.35), k=0.1)  # nose
    f.sub(Box(hc + np.array([0, -1.9, -0.6]), np.array([0.7, 0.9, 0.14]), 0.05, rot_matrix(-12, 0, 0)), k=0.04)  # snarling gape
    for sx in (-1, 1):
        f.add(Cone(hc + np.array([sx * 0.38, -2.15, -0.45]), hc + np.array([sx * 0.36, -2.2, -0.95]), 0.16 if rf(0.16) == 0.16 else rf(0.18), rf(0.15)), k=0.03)  # fang
        f.add(Cone(hc + np.array([sx * 0.6, 0.2, 0.6]), hc + np.array([sx * 0.9, 0.6, 2.0]), 0.42, rf(0.22)), k=0.15)  # pricked ear
        e = hc + np.array([sx * 0.55, -0.95, 0.35])
        f.sub(Ellipsoid(e, (0.32, 0.2, 0.15), rot_matrix(0, sx * -20, 0)), k=0.04)  # narrowed eye
        for j in range(3):  # cheek spikes
            p = hc + np.array([sx * 1.0, -0.2 - 0.3 * j, -0.2])
            f.add(Cone(p, p + np.array([sx * 0.9, 0.4, -0.3 + 0.2 * j]), 0.25, rf(0.18)), k=0.06)
    HEAD_TOP = float(hc[2] + 2.2 - H)
    # bristling spike tufts along the spine
    sp = spline([ch + np.array([0, 0.3, 1.7]), (ch + hp) / 2 + np.array([0, 0, 2.0]), hp + np.array([0, 0, 1.6])], 4)
    for i, p in enumerate(sp):
        for sx in (-1, 0, 1):
            d = _n(np.array([sx * 0.5, 0.4, 1.0]))
            f.add(Cone(p + np.array([sx * 0.4, 0, 0]), p + np.array([sx * 0.4, 0, 0]) + d * rng.uniform(0.7, 1.2), 0.28, rf(0.18)), k=0.06)
    # zigzag lightning tail and forked bolts crackling off the body
    tl0 = hp + np.array([0, 1.4, 0.6])
    tpts = _bolt(f, tl0, tl0 + np.array([0.8, 2.6, 6.0]), 6, 0.9, rng, 0.55, 0.3)
    HEAD_TOP = float(max(HEAD_TOP + H, tpts[-1][2] + 0.4) - H)
    for (a, b) in ((ch + np.array([1.5, 0, 0.8]), ch + np.array([4.2, -0.6, 2.4])), (ch + np.array([-1.5, 0, 0.6]), ch + np.array([-4.0, -0.2, 2.0])),
                   (hp + np.array([1.4, 0.4, 0.4]), hp + np.array([3.8, 1.2, -1.6])), (sp[len(sp) // 2], sp[len(sp) // 2] + np.array([-1.2, 0.5, 2.8]))):
        pts = _bolt(f, a, b, 4, 0.5, rng, 0.38, 0.3)
        _bolt(f, pts[2], pts[2] + _n(b - a) * 1.2 + np.array([0, 0, -0.8]), 2, 0.3, rng, 0.32, 0.3)  # fork
    # ---- scorched ground with embers
    for j in range(7):
        a = rng.uniform(0, 2 * math.pi)
        r = rng.uniform(5.5, 9.5)
        c = np.array([r * math.cos(a), r * math.sin(a), G])
        f.sub(Ellipsoid(c, (1.2, 0.9, 0.2), rot_matrix(0, 0, math.degrees(a))), k=0.15)  # scorch
        f.add(Sphere(c + np.array([0, 0, 0.1]), 0.35), k=0.08)  # ember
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
    """Top of the lightning tail or the ears, whichever is higher, above the base top."""
    return HEAD_TOP
