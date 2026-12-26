"""Shisa, Medium, 25 mm base: the guardian lion-dogs of Okinawan folklore, set in pairs on gateposts and
roofs to ward off evil: one with its mouth open to frighten evil away, one with its mouth closed to keep good
fortune in. A traditional Okinawan gateway of coral limestone: two block gateposts on either side of a path,
a low stone wall running off each side, and a shisa sitting on top of each post, the left one roaring
open-mouthed with a paw on a ball, the right one with its mouth shut and its tail curled, both with curly
manes and bushy brows.

Built directly as one signed-distance field in the 25 mm frame: two coral-stone gateposts (blocks with
pitted noise, a capstone each) and wall stubs of stacked blocks; two seated shisa (haunches, chest, front
legs, curled-flame tail, a big head with bulging eyes, heavy brows, a broad nose, a curly mane of spiral
knobs, ears and either an open mouth with fangs and tongue or a closed mouth), one with a ball under a paw;
a coral-sand path between the posts with a hibiscus shrub.

Base (cobblestone): a coral-stone path.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.undead import Tube, spline

META = {"name": "Shisa", "diam": 25.0, "size": "M", "height": 17.0, "color": (196, 120, 90)}
TAGS = {"category": "monster", "race": "shisa", "creature_type": "celestial", "role": "guardian",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["guardian pair", "open and closed mouths", "curly mane", "gateposts"],
        "pose": "seated on gateposts, one roaring, one silent"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _basis(n):
    n = _n(n)
    u = _n(np.cross(n, (0, 0, 1)) if abs(n[2]) < 0.9 else np.cross(n, (1, 0, 0)))
    return u, np.cross(n, u), n


def _curl(f, p, n, r, turn=1.0):
    """A spiral curl: a low dome of radius r at p facing n, with a spiral groove cut into its face."""
    u, v, n = _basis(n)
    h = config.fdm_pick(0.55, 0.7) * r
    f.add(Ellipsoid(p, (r, r, h), np.column_stack([u, v, n])), k=config.fdm_pick(0.3, 0.6) * r)
    if config.FDM:  # a spiral groove leaves ridges too thin for FDM: a dimpled curl instead
        f.sub(Sphere(p + n * (h + 0.12), 0.3), k=0.06)
        return
    g = 0.15
    T = 1.45 * math.pi
    pts = []
    for t in np.linspace(0, T, 12):
        rr = r * (0.15 + 0.6 * t / T)
        z = h * math.sqrt(max(1 - (rr / r) ** 2, 0.0)) + 0.5 * g
        a = turn * t
        pts.append(p + rr * (math.cos(a) * u + math.sin(a) * v) + z * n)
    f.sub(Tube(pts, [g] * len(pts)), k=0.04)


def _groove(f, pts, g=None):
    """An incised line through pts (already set just inside the surface)."""
    g = g or config.fdm_pick(0.14, 0.2)
    f.sub(Tube(pts, [g] * len(pts)), k=0.04)


def _shisa(f, c, s, open_mouth, ball, yaw, tilt, rf):
    """A seated shisa with its haunches at c (on the post top), scale s, facing -Y turned by yaw, head tilted
    by tilt. Glazed-terracotta finish: smooth bodies with incised fur lines and spiral curls. Returns the head top."""
    Rb = rot_matrix(0, 0, yaw)
    P = lambda v: c + Rb @ (np.asarray(v, float) * s)
    D = lambda v: Rb @ np.asarray(v, float)
    f.add(Ellipsoid(P((0, 0.6, 1.0)), np.array([1.5, 1.6, 1.2]) * s, Rb), k=0.4 * s)  # haunches
    f.add(Ellipsoid(P((0, -0.3, 2.4)), np.array([1.3, 1.2, 1.6]) * s, Rb), k=0.6 * s)  # chest
    for sx in (-1, 1):
        f.add(Tube([P((sx * 0.75, -0.6, 2.0)), P((sx * 0.8, -1.2, 0.4))], [0.5 * s, 0.42 * s]), k=0.3 * s)  # front leg
        f.add(Ellipsoid(P((sx * 0.8, -1.45, 0.3)), np.array([0.5, 0.6, 0.32]) * s, Rb), k=0.15 * s)  # paw
        for j in (-1, 0, 1):
            f.add(Sphere(P((sx * 0.8 + j * 0.25, -1.95, 0.25)), max(0.17 * s, rf(0.17))), k=0.05 * s)  # toes
        f.add(Ellipsoid(P((sx * 1.3, 0.4, 0.5)), np.array([0.5, 1.0, 0.45]) * s, Rb), k=0.3 * s)  # hind foot
    if ball:
        bc = P((-0.85, -1.6, 0.75))
        f.add(Sphere(bc, 0.7 * s), k=0.1 * s)  # ball under the left paw
        for a in ((0, 60, 120) if not config.FDM else ()):  # incised bands on the ball
            R = rot_matrix(a, 35, 0)
            pts = [bc + R @ np.array([math.cos(t), math.sin(t), 0]) * (0.7 * s + 0.06) for t in np.linspace(0, 2 * math.pi, 17)]
            _groove(f, pts)
    # incised fur lines: chevrons down the chest, sweeps on the haunches
    for z0 in ((2.35, 1.85) if not config.FDM else (2.3,)):
        pts = []
        for x in np.linspace(-0.42, 0.42, 7):
            z = z0 - 0.22 * (1 - abs(x) / 0.42)
            q = 1 - (x / 1.3) ** 2 - ((z - 2.4) / 1.6) ** 2
            pts.append(P((x, -0.3 - 1.2 * math.sqrt(max(q, 0.0)) + 0.06 / s, z)))
        _groove(f, pts)
    for sx in (-1, 1):
        for dz in ((0.0, 0.45) if not config.FDM else ()):
            pts = []
            for y in np.linspace(-0.2, 1.4, 6):
                z = 1.5 + dz - 0.5 * (y + 0.2) / 1.6
                q = 1 - ((y - 0.6) / 1.6) ** 2 - ((z - 1.0) / 1.2) ** 2
                pts.append(P((sx * (1.5 * math.sqrt(max(q, 0.0)) + 0.06 / s), y, z)))
            _groove(f, pts)
        _curl(f, P((sx * 1.35, 0.75, 0.75)), D((sx, 0.1, 0.25)), 0.5 * s, turn=sx)  # curl on the hip
        if not config.FDM:
            _curl(f, P((sx * 1.12, -0.95, 1.15)), D((sx, -0.25, 0.1)), 0.36 * s, turn=sx)  # curl on the foreleg
    # curled flame tail up the back, ending in a fan of three curls
    tl = spline([P((0, 1.9, 1.2)), P((0.2, 2.5, 2.4)), P((0, 2.2, 3.6)), P((-0.4, 1.6, 3.9))], 3)
    f.add(Tube(tl, [0.55 * s] * len(tl)), k=0.25 * s)
    for k_, (dx, dz) in enumerate(((-0.45, 0.25), (0.0, 0.5), (0.45, 0.25))):
        cp = tl[-1] + D((dx, 0.35, dz)) * s
        _curl(f, cp, D((dx, 0.8, 0.5)), 0.45 * s, turn=(-1) ** k_)
    # head, tilted
    hc = P((0, -0.6, 4.3))
    Rh = Rb @ rot_matrix(0, tilt, 0)
    Hp = lambda v: hc + Rh @ (np.asarray(v, float) * s)
    f.add(Ellipsoid(hc, np.array([1.55, 1.4, 1.35]) * s, Rh), k=0.4 * s)
    for sx in (-1, 1):
        e = Hp((sx * 0.6, -1.2, 0.35))
        f.add(Sphere(e, 0.42 * s), k=0.05 * s)  # bulging eye
        f.sub(Sphere(Hp((sx * 0.6, -1.58, 0.35)), max(0.15 * s, 0.17)), k=0.03)  # pupil
        f.add(Ellipsoid(Hp((sx * 0.6, -1.15, 0.8)), np.array([0.62, config.fdm_pick(0.32, 0.42), config.fdm_pick(0.26, 0.4)]) * s, Rh @ rot_matrix(0, -sx * 20, 0)), k=config.fdm_pick(0.08, 0.2) * s)  # bushy brow
        for j in range(3 if not config.FDM else 0):  # incised brow hairs
            x0 = sx * (0.3 + 0.25 * j)
            _groove(f, [Hp((x0, -1.5, 0.9)), Hp((x0 + sx * 0.12, -1.42, 1.05))])
        f.add(Ellipsoid(Hp((sx * 1.45, 0.2, 0.7)), np.array([config.fdm_pick(0.3, 0.45), 0.5, 0.45]) * s, Rh @ rot_matrix(0, sx * 30, 0)), k=0.15 * s)  # ear
    f.add(Ellipsoid(Hp((0, -1.4, -0.15)), np.array([0.75, 0.45, 0.5]) * s, Rh), k=0.2 * s)  # broad nose
    for sx in (-1, 1):
        f.sub(Sphere(Hp((sx * 0.3, -1.75, -0.2)), max(0.15 * s, 0.17)), k=0.03)  # nostrils
    f.add(Ellipsoid(Hp((0, -1.15, -0.8)), np.array([0.95, 0.55, 0.55]) * s, Rh), k=0.2 * s)  # muzzle
    if open_mouth:
        f.add(Ellipsoid(Hp((0, -0.9, -1.45)), np.array([0.9, 0.6, 0.35]) * s, Rh), k=0.2 * s)  # dropped lower jaw
        mc = Hp((0, -1.45, -0.95))
        f.sub(Ellipsoid(mc, np.array([config.fdm_pick(1.0, 0.8), 0.85, config.fdm_pick(0.62, 0.55)]) * s, Rh), k=0.06 * s)  # roaring mouth, wide open
        for sx in (-1, 1):
            for dz in (0.5, -0.5):
                a = Hp((sx * 0.68, -1.15, -0.95 + dz))
                b = Hp((sx * 0.64, -1.2, -0.95 + dz - math.copysign(0.4, dz)))
                f.add(Cone(a, b, max(0.17 * s, 0.2), rf(0.16)), k=0.03)  # fangs
        f.add(Ellipsoid(Hp((0, -0.85, -1.35)), np.array([0.5, 0.55, config.fdm_pick(0.2, 0.42)]) * s, Rh), k=0.05)  # tongue, low in the mouth
    else:
        line = []
        for x in np.linspace(-0.85, 0.85, 11):
            z = -0.85 + 0.3 * x * x
            q = 1 - (x / 0.95) ** 2 - ((z + 0.8) / 0.55) ** 2
            line.append(Hp((x, -1.15 - 0.55 * math.sqrt(max(q, 0.0)) - 0.04, z)))
        _groove(f, line, config.fdm_pick(0.17, 0.22))  # broad shut mouth across the muzzle, corners turned up
        f.add(Ellipsoid(Hp((0, -1.0, -1.35)), np.array([0.7, 0.45, 0.25]) * s, Rh), k=0.2 * s)  # firm chin
    # mane of spiral curls round the face
    rings = ((1.5, 0.0, 11), (1.25, 0.95, 7), (1.25, -0.95, 7)) if not config.FDM else ((1.5, 0.0, 9), (1.25, 0.95, 5))
    for ring, (rr, zz, n) in enumerate(rings):
        for j in range(n):
            a = math.radians(-105 + 210 * j / (n - 1) + 90)
            d = np.array([math.cos(a), math.sin(a) * 0.75 + 0.35, zz * 0.5])
            if d[1] < -0.55:
                continue
            p = Hp((d[0] * rr, d[1] * 1.15, zz))
            _curl(f, p, Rh @ _n(d), config.fdm_pick(0.52, 0.62) * s, turn=(-1) ** (j + ring))
    return float(max(hc[2] + 1.5 * s, Hp((0, 0.35, 1.4))[2]))


def _stone(f, c, e, faces, rng, joints_z, step, ext=0.3, pits=9):
    """A coral-limestone block body: a flat-faced box with cut joint lines and coarse coral pitting on its faces."""
    f.add(Box(c, e, 0.22), k=0.12)
    g = config.fdm_pick(0.16, 0.22)
    for z in joints_z:  # bed joints all round
        for (ax, sg) in faces:
            o = np.array(c, float)
            o[ax] += sg * (e[ax] + 0.06)
            o[2] = z
            half = np.array(e, float) + ext
            half[ax] = g
            half[2] = g
            f.sub(Box(o, half, g * 0.9), k=0.04)
    zs = [c[2] - e[2]] + list(joints_z) + [c[2] + e[2]]
    for i in range(len(zs) - 1):  # head joints, staggered course to course
        for (ax, sg) in faces:
            other = 1 - ax if ax < 2 else 0
            off = (step if i % 2 else -step) * e[other]
            o = np.array(c, float)
            o[ax] += sg * (e[ax] + 0.06)
            o[other] += off
            o[2] = 0.5 * (zs[i] + zs[i + 1])
            half = np.array([g, g, 0.5 * (zs[i + 1] - zs[i]) - 0.05])
            f.sub(Box(o, half, g * 0.9), k=0.04)
    for (ax, sg) in faces:  # coral pitting
        other = 1 - ax if ax < 2 else 0
        for _ in range(pits):
            r = rng.uniform(0.2, 0.36) * config.fdm_pick(1.0, 1.4)
            o = np.array(c, float)
            o[ax] += sg * (e[ax] + 0.12)
            o[other] += rng.uniform(-0.8, 0.8) * e[other]
            o[2] += rng.uniform(-0.85, 0.85) * e[2]
            f.sub(Sphere(o, r), k=0.05)


def _hibiscus(f, hc, rng, rf):
    t = 0.34
    core = hc + np.array([0, 0, 1.25])
    f.add(Ellipsoid(core, (1.7, 1.4, 1.45)), k=0.4)  # the shrub, sitting down into the ground
    f.add(Ellipsoid(hc + np.array([0, 0, 0.05]), (2.0, 1.7, 0.45)), k=0.4)  # leaf litter at its foot
    nl = config.fdm_pick(24, 9)
    for j in range(nl):  # leaves, pointed, standing out from the bush down to the ground
        az = j * 2.4 + 0.3
        el = -0.55 + 1.4 * (j + 0.5) / nl
        d = _n((math.cos(az) * math.cos(el), math.sin(az) * math.cos(el), math.sin(el)))
        p = core + d * np.array([1.7, 1.4, 1.4]) * 0.95
        u = _n(d + np.array([0, 0, 0.15]))
        w = _n(np.cross(u, (0, 0, 1)))
        n = np.cross(u, w)
        if config.FDM:  # a rounded leaf: thin plate edges fail the FDM wall check
            f.add(Ellipsoid(p + u * 0.45, (0.85, 0.5, 0.48), np.column_stack([u, w, n])), k=0.2)
        else:
            f.add(_FlatEllipse(p + u * 0.45, u, w, n, 0.8, 0.42, t), k=0.1)
        if not config.FDM:
            _groove(f, [p + u * 0.1 + n * (t + 0.05), p + u * 1.0 + n * (t + 0.05)], 0.12)  # midrib
    for j in range(config.fdm_pick(4, 3)):  # open five-petalled flowers
        az = j * 1.6 - 0.4
        m = _n((math.cos(az), math.sin(az), 0.6 + 0.3 * (j % 2)))
        fc = core + m * np.array([1.7, 1.4, 1.4]) * 1.0
        u0, v0, _ = _basis(m)
        for k_ in range(5):
            b = k_ * 2 * math.pi / 5 + j
            dk = math.cos(b) * u0 + math.sin(b) * v0
            w = _n(dk * math.cos(math.radians(40)) + m * math.sin(math.radians(40)))
            vv = _n(np.cross(m, dk))
            if config.FDM:
                f.add(Ellipsoid(fc + w * 0.5, (0.65, 0.5, 0.46), np.column_stack([w, vv, np.cross(w, vv)])), k=0.15)  # petal
            else:
                f.add(_FlatEllipse(fc + w * 0.5, w, vv, np.cross(w, vv), 0.6, 0.45, t), k=0.06)  # petal
        f.add(Sphere(fc, 0.35), k=0.08)
        f.add(Cone(fc, fc + m * 1.2, rf(0.2), rf(0.17)), k=0.04)  # long stamen
        f.add(Sphere(fc + m * 1.25, rf(0.26)), k=0.03)


def build(seed=5656):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 19.0), config.vox(0.085))
    nz = Noise3(0.5, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- coral-sand path, raked in lines along its length, with stepping stones
    rake = lambda X, Y, Z: 0.07 * np.sin(X * 2 * math.pi / 0.85) + 0.03 * nz(X * 3, Y * 3, Z * 3)
    f.add(Displace(Box(np.array([0, -2.0, G - 0.2]), np.array([2.6, 10.0, 0.6]), 0.2), rake, 0.12), k=0.2)
    for (x, y, a) in ((0.1, 0.9, 10), (-0.3, -4.0, -15), (0.35, -8.2, 25)):
        f.add(Box(np.array([x, y, G + 0.45]), np.array([1.25, 0.85, 0.35]), 0.3, rot_matrix(0, 0, a)), k=0.1)  # stepping stone
    tops = []
    for sx in (-1, 1):
        pc = np.array([sx * 5.0, 1.0])
        _stone(f, np.array([pc[0], pc[1], G + 3.5]), np.array([2.0, 2.0, 3.5]),
               [(1, -1), (0, -sx), (1, 1)], rng, [G + 2.35, G + 4.7], 0.3, pits=config.fdm_pick(9, 4))  # gatepost
        f.add(Box(np.array([pc[0], pc[1], G + 7.3]), np.array([2.3, 2.3, 0.4]), 0.2), k=0.2)  # capstone
        # wall running off to the side, with a red-tiled cap
        wx = sx * 9.7
        _stone(f, np.array([wx, pc[1] + 0.3, G + 2.2]), np.array([2.8, 1.3, 2.2]), [(1, -1), (1, 1)], rng,
               [G + 1.5, G + 3.0], 0.35, ext=-0.45, pits=config.fdm_pick(9, 0))
        f.add(Box(np.array([wx, pc[1] + 0.3, G + 4.55]), np.array([2.8, 1.5, 0.3]), 0.15), k=0.1)  # mortar bed
        for xi in np.arange(sx * 7.3, sx * config.fdm_pick(12.6, 10.9), sx * config.fdm_pick(0.85, 0.95)):  # FDM: no tile that the rim would cut to a sliver
            pts = [np.array([xi, pc[1] + 0.3 + yy, G + 4.75 + 0.4 * (1 - (yy / 1.6) ** 2)]) for yy in np.linspace(-1.65, 1.65, 7) * config.fdm_pick(1.0, 0.9)]
            f.add(Tube(pts, [config.fdm_pick(0.3, 0.47)] * len(pts)), k=config.fdm_pick(0.06, 0.3))  # round tile
        f.add(Tube([np.array([sx * 7.2, pc[1] + 0.3, G + 5.2]), np.array([sx * 12.6, pc[1] + 0.3, G + 5.2])], [0.42, 0.42]), k=0.1)  # ridge
        tops.append(_shisa(f, np.array([pc[0], pc[1] + 0.2, G + 7.7]), 1.05, open_mouth=(sx < 0), ball=(sx < 0),
                           yaw=(14 if sx < 0 else -6), tilt=(0 if sx < 0 else 12), rf=rf))
    HEAD_TOP = float(max(tops) - H)
    _hibiscus(f, np.array([6.6, -6.4, G]), rng, rf)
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
    base, _ = textured_base(META["diam"], "cobblestone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the taller shisa's head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/shisa.py",
#  "items": [
#   {"id": "detail:shisa", "name": "Shisa", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/shisa.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["coast", "urban"],
#     "features": ["curly mane", "gateposts", "guardian pair", "open and closed mouths"],
#     "origin": ["japanese"],
#     "pose": ["seated on gateposts, one roaring, one silent"],
#     "race": ["shisa"],
#     "region": ["okinawan"],
#     "role": ["guardian"]}}
#  ]}
# ///
