"""Wanyudo, Medium, 25 mm base: the burning wheel of Japanese folklore, the flaming wheel of an ox-cart with
the tormented head of a man at its hub, said to be a cruel lord damned to roll the roads at night and steal
the souls of those who see it. It rolls across a rutted road toward its left, flames streaming back from
its rim and from the scalp of the head, the head scowling and roaring through bared teeth, the road
scorched in its track.

Built directly as one signed-distance field in the 25 mm frame: an ox-cart wheel standing in the x-z plane
(a felloe of six jointed segments with an iron tyre band and nail heads, twelve spokes, a hub ring) with
a man's head as the hub (shaven crown, heavy brow, deep eyes, broad nose, roaring mouth with teeth,
stubbled jaw and ears), a crown of swept flames, swept flame tongues all round the rim trailing to the
right, and a scorched track behind it.

Base (earth): a rutted road.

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

META = {"name": "Wanyudo", "diam": 25.0, "size": "M", "height": 21.0, "color": (150, 110, 80)}
TAGS = {"category": "monster", "race": "wanyudo", "creature_type": "undead", "role": "soul thief",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["burning wheel", "head at the hub", "flames", "roaring face"],
        "pose": "rolling across the road, flames streaming back"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _flame(f, root, out, back, length, r0, rng, rf, k=0.25, fork=True):
    """A flame tongue from root: a broad base rising along `out`, swept toward `back`, tapering to a point,
    with a smaller tongue forking off partway up."""
    a = _n(out)
    b = _n(back)
    side = _n(np.cross(a, np.array([0, 1.0, 0])) + 1e-6)
    ph = rng.uniform(0, 6)
    pts = [root + a * 0.0]
    for t in (0.35, 0.7, 1.0):
        pts.append(root + a * length * t * (1 - 0.3 * t) + b * length * 0.7 * t * t + side * math.sin(ph + 3 * t) * 0.18 * length * t)
    Q = spline(pts, 5)
    _sheet(f, Q, r0 * 1.45, k)
    if fork:
        n = len(Q)
        i0 = n // 3
        d = _n(Q[i0 + 1] - Q[i0]) + side * 0.7 * (1 if rng.uniform() > 0.5 else -1)
        tip = Q[i0] + _n(d) * length * 0.38 + b * length * 0.15
        _sheet(f, spline([Q[i0], (Q[i0] + tip) / 2 + b * 0.15, tip], 4), r0 * 0.85, 0.15)


def _sheet(f, Q, w0, k):
    """A flat, leaf-shaped tongue of fire along the path Q: a sheet lying in the wheel's plane (thin
    along Y), swelling a little above its root and tapering to a point."""
    th = config.fdm_pick(0.36, 0.56)
    n = len(Q)
    for i in range(n - 1):
        t = i / (n - 2)
        tg = _n(Q[i + 1] - Q[i])
        pw = _n(np.cross(np.array([0, 1.0, 0]), tg) + 1e-6)
        nn = np.cross(tg, pw)
        w = max(th, w0 * (1 - t) ** 0.75 * (0.75 + 0.25 * math.sin(math.pi * min(1.0, t * 1.6))))
        seg = float(np.linalg.norm(Q[i + 1] - Q[i]))
        f.add(Ellipsoid((Q[i] + Q[i + 1]) / 2, (w, th, seg * 0.75 + th), np.stack([pw, nn, tg], 1)), k=k if i == 0 else 0.12)


def build(seed=2741):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 23.5), config.vox(0.08))
    nz = Noise3(0.5, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    RW = 7.2  # wheel radius to the middle of the felloe
    wc = np.array([-1.8, 0.0, G + RW + 0.95])  # sunk a little into its rut
    ax = np.array([0, 1.0, 0])
    P = lambda ang, r, y=0.0: wc + np.array([r * math.cos(ang), y, r * math.sin(ang)])
    wood = lambda X, Y, Z: 0.03 * nz(X, Y, Z)  # noqa: E731  crisp, lightly grained
    # ---- felloe: six segments with joints, an iron tyre, nail heads
    f.add(Displace(Torus(wc, ax, RW, 0.95), wood, 0.08), k=0.1)
    f.add(Torus(wc, ax, RW + 0.75, 0.42), k=0.15)  # iron tyre band
    for j in range(6):
        a = j * math.pi / 3 + 0.2
        f.sub(Box(P(a, RW), np.array([1.1, 1.3, 0.09]), 0.0, rot_matrix(0, -math.degrees(a), 0)), k=0.03)  # joint
        for s in (-0.18, 0.18):
            f.add(Sphere(P(a + s, RW + 1.05, -0.0), 0.28), k=0.05)  # tyre nails
    # ---- twelve spokes and a hub ring behind the head
    for j in range(12):  # square-sectioned spokes with lathe-turned collars at both ends
        a = j * math.pi / 6 + 0.1
        p0, p1 = P(a, 2.6, 0.6), P(a, RW - 0.6)
        d = _n(p1 - p0)
        L = float(np.linalg.norm(p1 - p0))
        pin = _n(np.cross(np.array([0, 1.0, 0]), d))
        M = np.stack([pin, np.cross(d, pin), d], 1)
        sq = config.fdm_pick(0.4, 0.52)
        f.add(Box((p0 + p1) / 2, np.array([sq, sq, L / 2 - 0.9]), 0.08, M), k=0.1)
        for e, sgn in ((p0 + d * 0.75, 1), (p1 - d * 0.75, -1)):
            f.add(Sphere(e, 0.56), k=0.08)  # bead
            f.add(Cone(e - d * sgn * 0.75, e - d * sgn * 0.25, 0.5, 0.42), k=0.08)  # neck into the hub or felloe
            f.add(Cone(e + d * sgn * 0.3, e + d * sgn * 0.7, 0.48, 0.34), k=0.08)  # taper into the square shaft
    f.add(Torus(wc + np.array([0, 0.9, 0]), ax, 3.0, 0.65), k=0.3)  # hub ring
    f.add(Cone(wc + np.array([0, 0.5, 0]), wc + np.array([0, 2.6, 0]), 1.3, 1.0), k=0.3)  # axle stub behind
    # ---- the head at the hub, facing the viewer
    hc = wc + np.array([0, -0.9, 0])
    f.add(Ellipsoid(hc, (3.1, 2.5, 3.5)), k=0.3)  # skull
    f.add(Ellipsoid(hc + np.array([0, -0.7, -1.5]), (2.5, 2.0, 2.0)), k=0.6)  # jaw and cheeks
    fy = hc[1] - 2.5
    f.add(Ellipsoid(np.array([hc[0], fy + 0.2, hc[2] + 1.05]), (2.6, 0.7, 0.55), rot_matrix(-10, 0, 0)), k=0.3)  # heavy brow
    for sx in (-1, 1):
        f.add(Ellipsoid(np.array([hc[0] + sx * 0.95, fy + 0.15, hc[2] + 1.5]), (0.95, 0.4, 0.3), rot_matrix(0, sx * 28, 0)), k=0.15)  # scowl knots
        e = np.array([hc[0] + sx * 1.05, fy + 0.3, hc[2] + 0.4])
        f.sub(Ellipsoid(e, (0.62, 0.45, 0.42)), k=0.12)  # socket
        f.add(Sphere(e + np.array([0, -0.05, 0]), 0.62), k=0.04)  # bulging eye, standing out of the socket
        f.sub(Sphere(e + np.array([sx * 0.05, -0.68, 0.05]), rf(0.22)), k=0.03)  # pupil
        f.add(Ellipsoid(hc + np.array([sx * 3.0, -0.2, 0.0]), (0.4, 0.75, 1.0)), k=0.2)  # ear
        f.add(Ellipsoid(np.array([hc[0] + sx * 1.6, fy + 0.55, hc[2] - 0.6]), (0.85, 0.55, 0.65)), k=0.4)  # cheekbone
    f.add(Cone(np.array([hc[0], fy + 0.1, hc[2] + 0.6]), np.array([hc[0], fy - 0.35, hc[2] - 0.45]), 0.35, 0.6), k=0.25)  # nose
    for sx in (-1, 1):
        f.add(Sphere(np.array([hc[0] + sx * 0.45, fy - 0.05, hc[2] - 0.55]), 0.38), k=0.15)  # nostril wings
    mc = np.array([hc[0], fy - 0.05, hc[2] - 1.75])
    mc = mc + np.array([0, 0, -0.2])
    f.sub(Ellipsoid(mc, (1.95, 1.0, 1.08)), k=0.15)  # wide, roaring mouth
    for row, dz in ((1, 0.78), (-1, -0.78)):
        for i, x in enumerate(np.linspace(-1.3, 1.3, config.fdm_pick(7, 5))):
            f.add(Box(mc + np.array([x, 0.25, dz - row * 0.12 * abs(x)]), np.array([config.fdm_pick(0.16, 0.3), 0.22, 0.25]), 0.05), k=0.03)  # teeth
    for sx in (-1, 1):  # fangs at the corners
        f.add(Cone(mc + np.array([sx * 1.55, 0.2, 0.72]), mc + np.array([sx * 1.45, 0.05, 0.05]), rf(0.3), rf(0.12)), k=0.03)
    f.add(Ellipsoid(mc + np.array([0, 0.25, -1.3]), (1.9, 1.0, 0.7)), k=0.35)  # dropped jaw
    for j, dz in enumerate((1.85, 2.5)):  # furrowed forehead: ridges with the furrows between
        pts = []
        for x in np.linspace(-1.6 + 0.2 * j, 1.6 - 0.2 * j, 7):
            zz = 1.0 - (dz / 3.5) ** 2 - (x / 3.1) ** 2
            pts.append(hc + np.array([x, -2.5 * math.sqrt(max(zz, 0.02)) + 0.28, dz + 0.12 * math.cos(x * 1.8)]))
        f.add(Tube(pts, [rf(0.22)] * len(pts)), k=0.12)
    for i, x in enumerate(np.linspace(-1.3, 1.3, 7)):  # beard locks flicking back like flame
        r0 = mc + np.array([x, -0.35, -1.0 - 0.25 * (1 - abs(x) / 1.3)])
        f.add(Tube(spline([r0, r0 + np.array([0.1 * x, -0.25, -0.7]), r0 + np.array([0.35 + 0.15 * x, 0.0, -1.3 + 0.2 * abs(x)])], 3),
                   [0.38, 0.36, 0.33, 0.3, 0.29, 0.28, 0.28]), k=0.15)
    HEAD_TOP = float(wc[2] + RW + 1.2 - H)
    # ---- flames: a swept crown on the scalp, tongues all round the rim streaming to the right (+X)
    back = np.array([1.0, 0.25, 0.35])
    for j in range(9):  # hair of fire: flat tongues from the scalp, merging at their roots
        ang = math.radians(28 + 15.5 * j)
        root = hc + np.array([3.0 * math.cos(ang) * 0.9, 0.35, 3.3 * math.sin(ang) * 0.9])
        _flame(f, root, np.array([math.cos(ang), 0, math.sin(ang)]), back, rng.uniform(2.6, 3.4), 1.0, rng, rf, fork=(j % 2 == 0))
    # a continuous sheet of fire round the back of the rim, behind the tyre, the tongues rising off it
    th = config.fdm_pick(0.36, 0.56)
    for j in range(60):
        ang = j * 2 * math.pi / 60
        if math.sin(ang) < -0.7:
            continue
        q = P(ang, RW + 1.25, 0.65)
        tg = np.array([-math.sin(ang), 0, math.cos(ang)])
        rad = np.array([math.cos(ang), 0, math.sin(ang)])
        f.add(Ellipsoid(q, (1.15, th, 0.55), np.stack([rad, np.array([0, 1.0, 0]), tg], 1)), k=0.15)
    tops = []
    for j in range(13):
        ang = j * 2 * math.pi / 13 + 0.15
        out = np.array([math.cos(ang), 0, math.sin(ang)])
        if out[2] < -0.75:  # no flames under the wheel where it meets the road
            continue
        root = P(ang, RW + 1.6, 0.65 + rng.uniform(-0.15, 0.15))  # behind and above the tyre
        L = rng.uniform(3.2, 4.3) * (0.85 if out[0] > 0.3 else 1.0)
        _flame(f, root, out + np.array([0, 0, 0.35]), back, L, 1.0, rng, rf)
        tops.append(root[2] + L * 1.1)
    HEAD_TOP = float(min(max(tops + [HEAD_TOP + H]), G + 21.5) - H)
    # ---- where the wheel meets the road: a scorched track behind it, a flame licking the ground
    for j in range(7):  # a lumpy crust of char along the rut behind the wheel, joined to the tyre
        x = wc[0] + 0.6 + 1.35 * j
        f.add(Displace(Ellipsoid(np.array([x, 0.1 * math.sin(j * 2.3), H + config.fdm_pick(-0.05, 0.1)]), (1.05, config.fdm_pick(0.85 - 0.05 * j, 1.1), 0.42)),
                       lambda X, Y, Z: config.fdm_pick(0.12, 0.05) * nz(X * 3, Y * 3, Z * 3), 0.13), k=0.3)
    for j in range(10):  # embers scattered along the trail
        x = wc[0] + rng.uniform(1.0, 10.0)
        y = rng.choice([-1, 1]) * rng.uniform(1.1, 2.6)
        if math.hypot(x, y) < R_top - 1.0:
            f.add(Sphere(np.array([x, y, G - 0.05]), rf(rng.uniform(0.3, 0.42))), k=0.08)
    for j, (x, L) in enumerate(((wc[0] + 2.4, 2.0), (wc[0] + 4.4, 1.6), (wc[0] + 6.4, 1.2))):
        _flame(f, np.array([x, rng.uniform(-0.5, 0.5), G + 0.1]), np.array([0.2, 0, 1.0]), back, L, 0.6, rng, rf)
    f.add(Displace(Box(np.array([wc[0], 0.0, G + 0.2]), np.array([1.5, 1.05, 0.5]), 0.35), lambda X, Y, Z: 0.1 * nz(X * 3, Y * 3, Z * 3), 0.1), k=0.35)  # char heaped against the tyre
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
        big = [p for p in parts if p.volume() > 1.0 or p.bounding_box()[2] < H + 0.05]  # keep the embers resting on the road
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "earth", seed=seed)
    rops = []
    for x in np.arange(wc[0] - 2.0, wc[0] + 10.5, 0.6):  # the rut the burning wheel has cut through the road
        if math.hypot(x, 0) < R_top - 1.2:
            rops.append(("add", Ellipsoid(np.array([x, 0.0, H + config.fdm_pick(0.1, 0.25)]), (0.6, 1.05, 0.42)), 0.3))
    from detailkit.sdf import field_from_ops
    base = base - field_from_ops(rops, config.vox(0.08), pad=0.5).to_manifold()
    return base + m


def measure_height(m):
    """Top of the highest flame above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/wanyudo.py",
#  "items": [
#   {"id": "detail:wanyudo", "name": "Wanyudo", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/wanyudo.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["grassland"],
#     "features": ["burning wheel", "flames", "head at the hub", "roaring face"],
#     "origin": ["japanese"],
#     "pose": ["rolling across the road, flames streaming back"],
#     "race": ["wanyudo"],
#     "role": ["soul thief"]}}
#  ]}
# ///
