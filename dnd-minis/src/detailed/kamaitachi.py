"""Kamaitachi, Small, 25 mm base: the sickle-weasel of Japanese folklore, a whirlwind spirit that leaves
travellers with sudden, bloodless cuts. A long, sinuous weasel rides a spiralling gust of wind, its
body arched in an S, its forepaws ending in long curved sickle blades swept out to slash, its bushy
tail streaming in the wind and its jaws snarling.

Built from spline primitives:
- Body: a long, low, sinuous weasel body (a spline tube thickening at the chest and hips) arched mid
  -leap, with short legs, a slim neck and a small wedge head.
- Head: a wedge muzzle with a snarl and small fangs, beady eyes and round ears.
- Blades: each foreleg ends in a long curved sickle blade (a thick tapering crescent) instead of a paw.
- Tail: long and bushy, swept up and back along the wind.
- Wind: a spiralling ribbon gust rising from the ground around it, which also supports the body.
- Fur: a fine directional texture.

Base (earth): fallen leaves and a few cut grass stems scattered by the gust.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.undead import Tube, spline

META = {"name": "Kamaitachi", "diam": 25.0, "size": "S", "height": 16.0, "color": (168, 124, 76)}
TAGS = {"category": "monster", "race": "kamaitachi", "creature_type": "fey", "role": "skirmisher",
        "weapons": ["sickle claws", "bite"], "gear": [], "armor": "none",
        "features": ["sickle blades", "whirlwind", "bushy tail", "weasel"], "pose": "leaping on a whirlwind"}
HEAD_TOP = None


def build(seed=1890):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.07)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    Z = lambda z: H + z  # noqa: E731
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(20.0)), h)
    # body spine: an arched S from the hips to the neck
    sp = spline([np.array(p, float) for p in ((0.8, 5.0, Z(8.0)), (0.2, 2.6, Z(10.4)), (-0.4, -0.2, Z(11.2)), (-0.2, -2.8, Z(12.4)), (0.4, -4.6, Z(14.2)))], 8)
    n = len(sp)
    radii = [1.05 + 0.25 * math.sin(math.pi * i / (n - 1)) - (0.35 if i > n * 0.85 else 0.0) for i in range(n)]
    f.add(Tube(sp, radii), k=0.3)
    f.add(Ellipsoid(sp[int(n * 0.25)], (1.3, 1.5, 1.3)), k=0.5)  # hips
    f.add(Ellipsoid(sp[int(n * 0.7)], (1.35, 1.4, 1.4)), k=0.5)  # chest
    # head
    nape = sp[-1]
    hfwd = _n(np.array([0.2, -1.0, -0.15]))
    hc = nape + hfwd * 1.0 + np.array([0, 0, 0.3])
    f.add(Ellipsoid(hc, (1.0, 1.1, 0.85)), k=0.4)
    sn = hc + hfwd * 1.6 + np.array([0, 0, -0.2])
    f.add(Cone(hc + hfwd * 0.4, sn, 0.75, 0.38), k=0.3)  # wedge muzzle
    f.add(Sphere(sn + hfwd * 0.15, 0.3), k=0.1)  # nose
    side = _n(np.cross(hfwd, (0, 0, 1.0)))
    for sx in (-1, 1):
        f.add(Sphere(hc + side * sx * 0.55 + hfwd * 0.6 + np.array([0, 0, 0.4]), rf(0.24)), k=0.03)  # beady eyes
        f.add(Ellipsoid(hc + side * sx * 0.75 + np.array([0, 0.3, 0.75]), (0.35, 0.22, 0.38)), k=0.15)  # round ears
        f.add(Cone(sn - hfwd * 0.2 + side * sx * 0.22 + np.array([0, 0, -0.25]), sn - hfwd * 0.2 + side * sx * 0.22 + np.array([0, 0, -0.65]), rf(0.16), rf(0.12)), k=0.02)  # fangs
    f.sub(Ellipsoid(sn - hfwd * 0.4 + np.array([0, 0, -0.3]), (0.4, 0.8, 0.14)), k=0.05)  # snarl
    # forelegs ending in sickle blades, swept out
    chest = sp[int(n * 0.72)]
    for sx in (-1, 1):
        sh = chest + np.array([sx * 0.9, -0.4, -0.6])
        el = sh + np.array([sx * 1.6, -1.2, -0.8])
        wr = el + np.array([sx * 1.4, -1.0, 0.4])
        f.add(Tube([sh, el, wr], [0.5, 0.42, 0.36]), k=0.2)
        # crescent sickle blade
        pts = [wr + np.array([sx * (2.6 * math.sin(t)), -2.2 * (1 - math.cos(t)) - 0.2, 1.6 * math.sin(t * 0.8)]) for t in np.linspace(0, 2.2, 9)]
        f.add(Tube(pts, [0.42, 0.42, 0.4, 0.38, 0.36, 0.33, 0.3, rf(0.26), rf(0.24)]), k=0.05)
    # hind legs tucked mid-leap
    hip = sp[int(n * 0.22)]
    for sx in (-1, 1):
        k0 = hip + np.array([sx * 0.9, 0.2, -0.6])
        kn = k0 + np.array([sx * 0.3, -1.2, -1.3])
        ft = kn + np.array([0, 1.4, -0.6])
        f.add(Tube([k0, kn, ft], [0.6, 0.45, 0.38]), k=0.2)
        f.add(Ellipsoid(ft + np.array([0, 0.3, 0]), (0.4, 0.7, 0.3)), k=0.1)
    # bushy tail streaming back and up
    t0 = sp[0]
    tail = [t0, t0 + np.array([0.6, 1.6, 0.6]), t0 + np.array([1.8, 3.0, 2.6]), t0 + np.array([2.4, 3.2, 5.2]), t0 + np.array([1.6, 2.2, 7.2])]
    nz = Noise3(0.45, seed)
    f.add(Displace(Tube(tail, [0.75, 1.0, 1.15, 1.0, 0.7]), lambda X, Y, Z: 0.1 * nz(X, Y, Z), 0.12), k=0.3)
    # spiralling wind gust from the ground, supporting the body under the belly
    wn = Noise3(0.6, seed + 2)
    wind = []
    for t in np.linspace(0, 1, 26):
        a = t * 3.2 * math.pi
        r = 5.0 - 2.6 * t
        wind.append(np.array([math.cos(a) * r, 0.8 + math.sin(a) * r, H + 0.2 + 10.4 * t]))
    f.add(Displace(Tube(wind, [0.9 - 0.3 * (i / 25) for i in range(26)]), lambda X, Y, Z: 0.1 * wn(X, Y, Z), 0.12), k=0.3)
    f.add(Tube([wind[-1], sp[int(n * 0.45)] - np.array([0, 0, 0.8])], [0.6, 0.6]), k=0.5)  # gust meeting the belly
    for j in range(3):  # trailing wisps
        a = 2.0 + j * 2.0
        p0 = np.array([math.cos(a) * 5.0, 0.8 + math.sin(a) * 5.0, H + 2.0 + j * 2.6])
        f.add(Tube([p0, p0 + np.array([math.cos(a + 1.2) * 2.0, math.sin(a + 1.2) * 2.0, 0.8])], [0.5, rf(0.3)]), k=0.15)
    # fine directional fur
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.3
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + 0.02 * Noise3(1.6, seed + 5)(Xb, Yb, Zb)).astype(np.float32)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(hc[2] + 1.0 - H)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    gops = []
    for _ in range(12):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(6.0, 10.5)
        p = np.array([math.cos(a) * r, math.sin(a) * r, H + 0.12])
        gops.append(("add", Ellipsoid(p, (0.8, 0.45, 0.16), rot_matrix(0, 0, rng.uniform(0, 180))), 0.02))  # leaves
    for _ in range(6):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(7.0, 10.0)
        p = np.array([math.cos(a) * r, math.sin(a) * r, H - 0.2])
        gops.append(("add", Cone(p, p + np.array([0, 0, 1.0]), rf(0.26), rf(0.24)), 0.02))  # cut stems
    gf = field_from_ops(gops, config.vox(0.07), pad=0.6)
    Xg, Yg, Zg2 = gf.grid()
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(Zg2, gf.d.shape)).astype(np.float32)
    gf.d = np.maximum(gf.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + gf.to_manifold() + m


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP
