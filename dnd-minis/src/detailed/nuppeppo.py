"""Nuppeppo, Medium, 25 mm base: the wandering lump of flesh of Japanese folklore, a featureless-looking
blob of sagging, folded skin the size of a child that waddles through temple graveyards and deserted
streets at night and smells of rotting meat. It does no harm beyond the stink. Shown waddling past a
weathered gorinto (a five-part stone grave pagoda) in a temple graveyard, its stubby arms out, its little
face half lost in the rolls of flesh, and a cloud of stink lines and a pair of flies above its head.

Built directly as one signed-distance field in the 25 mm frame: a pear-shaped body of soft lumpy flesh
with sagging rolls (tilted tori blended into the body), a drooping belly fold, a brow fold over two small
sunken eyes, a snub nose and a downturned mouth, stubby arms with mitten hands, stubby legs with toes;
the gorinto is a cube, a sphere, a pyramid, a half-moon and a jewel stacked on a footing stone.

Base (cobblestone): a temple graveyard path.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.undead import Tube, spline

META = {"name": "Nuppeppo", "diam": 25.0, "size": "M", "height": 13.0, "color": (214, 176, 160)}
TAGS = {"category": "monster", "race": "nuppeppo", "creature_type": "aberration", "role": "wanderer",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["lump of flesh", "sagging folds", "tiny face", "stench", "stubby limbs"],
        "pose": "waddling with stubby arms out"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=9127):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 17.0), config.vox(0.07))
    nz = Noise3(0.9, seed)
    fine = Noise3(0.3, seed + 1)
    flesh = lambda X, Y, Z: 0.07 * nz(X, Y, Z) + 0.025 * fine(X, Y, Z)  # noqa: E731  smooth skin
    G = H + 0.25
    bc = np.array([-0.8, -0.6, 0.0])  # body axis (x, y); the gorinto stands behind to its left
    P = lambda x, y, z: np.array([bc[0] + x, bc[1] + y, G + z])
    # ---- stubby legs, mid-waddle
    for sx, fwd in ((-1, -0.7), (1, 0.6)):
        an = P(sx * 1.9, fwd, 0.9)
        f.add(Displace(Cone(P(sx * 1.7, fwd * 0.5, 3.0), an, 1.25, 1.0), flesh, 0.25), k=0.6)
        f.add(Displace(Ellipsoid(P(sx * 1.95, fwd - 0.5, 0.55), (1.05, 1.45, 0.6)), flesh, 0.2), k=0.4)  # foot
        for i, x in enumerate((-0.55, -0.15, 0.25, 0.6)):
            f.add(Sphere(P(sx * 1.95 + x, fwd - 1.85 + 0.08 * abs(i - 1.5), 0.42), 0.34), k=0.12)  # toes
    # ---- pear-shaped body of soft flesh
    f.add(Displace(Ellipsoid(P(0, 0, 5.4), (4.2, 3.7, 4.4)), flesh, 0.25), k=0.6)
    f.add(Displace(Ellipsoid(P(0, -0.4, 3.6), (4.6, 3.9, 2.4)), flesh, 0.25), k=1.2)  # sagging lower bulk
    f.add(Displace(Ellipsoid(P(0, 0.3, 9.0), (3.0, 2.8, 2.4)), flesh, 0.25), k=1.2)  # rounded crown
    # sagging rolls: folds heaviest at the front, sagging lower there, thinning round the sides and
    # fading out at the back, each with a crease tucked under it
    def out_point(c, d):
        d = _n(d)
        ts = np.arange(0.0, 9.0, f.h * 0.5)
        v = f.sample(np.asarray(c, float) + ts[:, None] * d)
        idx = np.nonzero((v[:-1] < 0) & (v[1:] >= 0))[0]
        if len(idx) == 0:
            return None
        i = idx[0]
        return np.asarray(c, float) + (ts[i] + (ts[i + 1] - ts[i]) * v[i] / (v[i] - v[i + 1])) * d
    crease_r = config.fdm_pick(0.36, 0.55)
    rolls = ((3.1, 0.95, 0.0), (4.9, 0.85, 0.7), (6.6, 0.72, 1.3))
    for j, (z, thick, ph) in enumerate(rolls[:3 if not config.FDM else 2]):  # FDM: the top roll left off, it pinched the mouth
        ring, crease = [], []
        for a in np.linspace(-180, 0, 25):  # front half and round the sides (front is -Y)
            r = math.radians(a)
            fr = math.sin(-r)  # 1 at the front, 0 at the sides
            fade = 0.35 + 0.65 * fr
            zz = z - 0.7 * fr + 0.12 * math.sin(3 * r + ph)
            q = out_point(P(0, 0, zz), (math.cos(r), math.sin(r), 0))
            if q is None:
                continue
            n = _n(np.array([q[0] - P(0, 0, 0)[0], q[1] - P(0, 0, 0)[1], 0]))
            ring.append((q + n * 0.15 * fade, fade, r))
            if fade > 0.75 and not config.FDM:  # the crease only where the roll is heavy enough to overhang it (none on FDM)
                crease.append(q + n * 0.1 * fade + np.array([0, 0, -0.62 * thick * fade]))
        for q, fade, r in ring:
            f.add(Displace(Ellipsoid(q, (0.75, 0.85 * thick * fade + 0.15, 0.62 * thick * fade + 0.12), rot_matrix(0, 0, math.degrees(r) - 90)), flesh, 0.1), k=0.35)
        for a, b in zip(crease[:-1], crease[1:]):
            f.sub(Cone(a, b, crease_r), k=0.12)
    f.add(Displace(Ellipsoid(P(0.2, -3.6, 3.0), (2.9, 1.0, 1.4), rot_matrix(-20, 0, 0)), flesh, 0.25), k=0.7)  # drooping belly fold
    # ---- the face, half lost in the folds: enlarged 1.35x, eyes and mouth set deeper
    fc = P(0.0, -3.1, 8.0)
    S = 1.35
    F = lambda v: fc + S * np.asarray(v, float)  # noqa: E731
    f.add(Displace(Ellipsoid(F((0, 0.3, 0.85)), np.array([1.35, 0.5, 0.42]) * S, rot_matrix(-15, 0, 0)), flesh, 0.1), k=0.6)  # brow fold
    for sx in (-1, 1):
        e = F((sx * 0.85, -0.1, 0.15))
        f.sub(Ellipsoid(e, np.array([0.5, 0.6, 0.38]) * S), k=0.15)  # deep sunken socket
        f.add(Sphere(e + np.array([0, 0.45, 0]) * S, 0.3 * S), k=0.05)  # small eye at the back of it
        f.add(Ellipsoid(F((sx * 0.85, 0.0, -0.32)), np.array([0.5, 0.25, 0.2]) * S), k=0.25)  # bag under the eye
    f.add(Ellipsoid(F((0, -0.55, -0.55)), np.array([0.42, 0.42, 0.35]) * S), k=0.2)  # snub nose
    for sx in ((-1, 1) if not config.FDM else ()):
        f.sub(Sphere(F((sx * 0.18, -0.85, -0.7)), rf(0.16)), k=0.03)  # nostrils
    mp = [F((x, -0.32 - 0.05 * (1 - abs(x)), -1.45 - 0.25 * abs(x))) for x in (-0.95, -0.45, 0.0, 0.45, 0.95)]
    f.sub(Tube(mp, [config.fdm_pick(r, r + 0.18) for r in (0.24, 0.3, 0.33, 0.3, 0.24)]), k=0.06)  # deep downturned mouth
    f.add(Tube([p + np.array([0, -0.1, -config.fdm_pick(0.5, 0.65)]) for p in mp[1:4]], [config.fdm_pick(r, r + 0.18) for r in (0.28, 0.32, 0.28)]), k=0.15)  # lower lip
    # warts and moles dotted over the flesh
    rng = np.random.default_rng(seed + 5)
    for _ in range(9):
        a = math.radians(rng.uniform(-170, -10) if rng.random() < 0.7 else rng.uniform(10, 170))
        q = out_point(P(0, 0, rng.uniform(4.0, 9.5)), (math.cos(a), math.sin(a), rng.uniform(-0.2, 0.4)))
        if q is not None:
            f.add(Sphere(q, rf(rng.uniform(0.28, 0.42))), k=0.1)
    # ---- stubby arms out for balance, mitten hands
    for sx, lift in ((-1, 0.6), (1, -0.4)):
        sh = P(sx * 3.4, -0.4, 6.4)
        hd = P(sx * 6.0, -1.6, 5.6 + lift)
        f.add(Displace(Tube(spline([sh, (sh + hd) / 2 + np.array([0, 0, 0.6]), hd], 3), [1.4, 1.25, 1.08, 0.95, 0.85, 0.77, 0.72]), flesh, 0.1), k=0.6)
        ua = sh + (hd - sh) * 0.32
        f.add(Displace(Ellipsoid(ua + np.array([0, 0, -0.55]), (1.25, 0.85, 0.7), rot_matrix(0, 0, -sx * 20)), flesh, 0.1), k=0.5)  # sagging underarm
        for kf, dz in enumerate((0.55, -0.15)):  # folds where the arm meets the shoulder
            fp = sh + np.array([sx * 0.55, -0.35, dz])
            f.add(Ellipsoid(fp, (0.35, 1.05, 0.5), rot_matrix(0, sx * 25, -sx * 15)), k=0.25)
        f.add(Displace(Ellipsoid(hd + np.array([sx * 0.45, -0.2, 0]), (0.85, 0.7, 0.75)), flesh, 0.15), k=0.3)
        for i, a in enumerate((-35, -10, 15)):
            r = math.radians(a)
            d = np.array([sx * math.cos(r), -0.35, math.sin(r)])
            f.add(Cone(hd + np.array([sx * 0.6, -0.2, 0]) + d * 0.5, hd + np.array([sx * 0.6, -0.2, 0]) + d * 1.05, config.fdm_pick(0.33, 0.52), config.fdm_pick(0.3, 0.5)), k=0.12)
        f.add(Cone(hd + np.array([sx * 0.2, -0.6, 0.35]), hd + np.array([sx * 0.25, -1.2, 0.65]), config.fdm_pick(0.33, 0.52), config.fdm_pick(0.3, 0.5)), k=0.12)  # thumb
    HEAD_TOP = float(G + 11.3 - H)
    # ---- stink lines: flat wavy ribbons rising off the crown, thinning and narrowing as they fade
    tk = config.fdm_pick(0.32, 0.52)
    tops = []
    for j, (sx, h) in enumerate(((-1.4, 3.4), (0.3, 4.0), (1.7, 3.1))):
        base = P(sx, 0.6, 10.6)
        pts = [base + np.array([0.45 * math.sin(t * 9.4 + j * 1.3), 0.12 * math.cos(t * 7.0 + j), t * h]) for t in np.linspace(0, 1, 40)]
        for i, (a, b) in enumerate(zip(pts[:-1], pts[1:])):
            t = i / (len(pts) - 2)
            tg = _n(b - a)
            wd = _n(np.cross(tg, (0, 1.0, 0)))
            M = np.stack([wd, np.cross(tg, wd), tg], 1)
            f.add(Ellipsoid((a + b) / 2, (max(0.5 * (1 - 0.6 * t), config.fdm_pick(0.32, 0.52)), tk, np.linalg.norm(b - a) * 0.75 + tk), M), k=0.06)
        tops.append(pts[-1][2])
    HEAD_TOP = float(max([G + 11.3] + tops) - H)
    # ---- weathered gorinto (five-part grave pagoda) on a footing stone
    gc = np.array([5.4, 5.6, G])
    weather = lambda X, Y, Z: 0.08 * nz(X * 2, Y * 2, Z * 2)
    f.add(Displace(Box(gc + np.array([0, 0, 0.5]), np.array([2.6, 2.6, 0.6]), 0.2), weather, 0.1), k=0.2)  # footing
    f.add(Displace(Box(gc + np.array([0, 0, 2.2]), np.array([1.75, 1.75, 1.2]), 0.15), weather, 0.1), k=0.1)  # earth: cube
    f.add(Displace(Sphere(gc + np.array([0, 0, 4.55]), 1.55), weather, 0.1), k=0.2)  # water: sphere
    # fire: a curved, swept-up pyramid roof: a square section shrinking along a concave curve over a
    # straight fascia, its eaves lifting toward the corners
    zb, zt, a0, a1 = gc[2] + 5.95, gc[2] + 7.25, 2.05, 0.8
    fas = config.fdm_pick(0.45, 0.85)
    def roof(X, Y, Z):
        ax, ay = np.abs(X - gc[0]), np.abs(Y - gc[1])
        m = np.maximum(ax, ay)
        c = np.clip((np.minimum(ax, ay) / a0 - 0.35) / 0.65, 0.0, 1.0)
        lift = config.fdm_pick(0.55, 0.35) * c * c
        zr = Z - lift
        t = np.clip((zr - zb - fas) / (zt - zb - fas), 0.0, 1.0)
        a = a1 + (a0 - a1) * (1 - t) ** 2
        slope = 2 * (a0 - a1) / (zt - zb - fas)
        return np.maximum.reduce([(m - a) / np.sqrt(1 + slope * slope * (1 - t) ** 2), zb - zr, zr - zt])
    f.add(Func(roof, gc + np.array([-a0 - 0.2, -a0 - 0.2, 5.7]), gc + np.array([a0 + 0.2, a0 + 0.2, 8.0])), k=0.15)
    moon = Func(lambda X, Y, Z: np.maximum(np.sqrt((X - gc[0]) ** 2 + (Y - gc[1]) ** 2 + (Z - (gc[2] + 7.25)) ** 2) - 1.05,
                                           (gc[2] + 7.3) - Z),
                gc + np.array([-1.3, -1.3, 7.0]), gc + np.array([1.3, 1.3, 8.6]))
    f.add(moon, k=0.12)  # wind: half moon
    f.add(Sphere(gc + np.array([0, 0, 8.75]), 0.68), k=0.2)  # void: jewel
    f.add(Cone(gc + np.array([0, 0, 9.0]), gc + np.array([0, 0, 9.85]), 0.45, 0.12), k=0.15)  # jewel point
    for k_, txt_z in enumerate((2.2, 4.55)):  # carved character slots on the front faces
        f.sub(Box(gc + np.array([0, -1.75 if k_ == 0 else -1.5, txt_z]), np.array([0.32, 0.18, 0.55]), 0.05), k=0.04)
    f.add(Displace(Ellipsoid(gc + np.array([-1.8, -2.2, 1.15]), (1.0, 0.6, 0.35)), weather, 0.1), k=0.3)  # moss on the footing
    lich = lambda X, Y, Z: 0.12 * nz(X * 4, Y * 4, Z * 4)  # noqa: E731
    lt = config.fdm_pick(0.22, 0.4)
    for (q, nrm, a) in (((-1.75, -0.6, 2.6), (-1, 0, 0), 0.7), ((0.6, -1.75, 1.5), (0, -1, 0), 0.6), ((1.75, 0.8, 2.0), (1, 0, 0), 0.55),
                        ((-0.9, -1.2, 4.2), (-0.6, -0.8, 0), 0.5), ((1.6, -1.6, 6.05), (0.7, -0.7, 0.2), 0.5)):
        nrm = _n(nrm)
        u = _n(np.cross(nrm, (0, 0, 1.0)) + 1e-6)
        f.add(Displace(Ellipsoid(gc + np.array(q), (a, a * 0.8, lt), np.stack([u, np.cross(nrm, u), nrm], 1)), lich, 0.15), k=0.08)  # lichen
    for q, r in (((1.75, -1.75, 3.35), 0.45), ((-1.75, 1.75, 1.2), 0.4), ((2.6, -2.6, 1.05), 0.5), ((-2.6, -2.6, 0.2), 0.45), ((-1.75, -1.75, 1.05), 0.35)):
        f.sub(Sphere(gc + np.array(q), r), k=0.05)  # chipped edges and corners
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
    """Top of the flies over the stink lines above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nuppeppo.py",
#  "items": [
#   {"id": "detail:nuppeppo", "name": "Nuppeppo", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 13.0, "preview": "dnd-minis/previews/detail/nuppeppo.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["temple", "tomb", "urban"],
#     "features": ["lump of flesh", "sagging folds", "stench", "stubby limbs", "tiny face"],
#     "origin": ["japanese"],
#     "pose": ["waddling with stubby arms out"],
#     "race": ["nuppeppo"],
#     "role": ["wanderer"]}}
#  ]}
# ///
