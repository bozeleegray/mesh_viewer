"""Yochlol, Medium, 25 mm base: a handmaiden of the Spider Queen dropping her drow disguise.

Body: a leaning column of molten slime, like a guttering candle, that spreads into a puddle. Runnels of every length
stream down it and end in fat drops. High on the front one great eye with a slit pupil stares out under a heavy lid.
Tentacles: six. Three rear up and curl, one feels forward, one props on the floor, and one is coiled round a shrine stone.
Disguise: a drow's face with an open mouth is sinking into the left flank, and one arm still reaches out of the front.

Base (flagstone): the puddle, a broken shrine stone carved with a spider, and a live spider.

No SRD stat block, so the base is engraved with the name only. The pose and scene are original.

Conventions: millimetres, Z up, the yochlol faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Local, Noise3, Sphere, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Yochlol", "diam": 25.0, "size": "M", "height": 29.0, "color": (164, 140, 96)}
TAGS = {"category": "monster", "race": "yochlol", "creature_type": "fiend", "role": "handmaiden of the spider queen",
        "weapons": ["tentacles"], "gear": ["shrine stone"], "armor": "none",
        "features": ["single eye", "tentacles", "molten slime body", "sinking drow face", "spider"],
        "pose": "rearing out of its puddle, tentacles raised, one coiled round a shrine stone"}
UP = np.array([0, 0, 1.0])
# height above the base top, axis x, axis y, radius
SPINE = np.array([(-0.5, 1.6, 1.4, 8.2), (0.8, 1.6, 1.4, 7.0), (2.5, 1.7, 1.5, 5.7), (6, 1.9, 1.6, 4.7), (11, 1.9, 1.6, 4.0), (15, 1.4, 1.2, 3.9),
                  (19, 0.7, 0.5, 4.3), (22.5, 0.2, -0.2, 4.3), (25.5, 0.1, -0.5, 3.5), (27.6, 0.3, -0.4, 2.2), (28.8, 0.4, -0.3, 0.5)])


_CURVES = PchipInterpolator(SPINE[:, 0], SPINE[:, 1:])


def _at(z):
    """Axis x, axis y and radius of the column at height z."""
    return np.moveaxis(_CURVES(np.clip(z, SPINE[0, 0], SPINE[-1, 0])), -1, 0)


def skin(a, z, out=0.0):
    """Point on the column at azimuth a (0 = front, + = its left) and height z, moved outward by `out`."""
    x, y, r = _at(z)
    return np.array([x + (r + out) * math.sin(a), y - (r + out) * math.cos(a), z])


# control points (height above the base top), root radius, tip radius
TENTACLES = (
    ([(-1.5, 0.3, 18.5), (-5.2, -0.8, 19.0), (-9.0, -1.6, 22.0), (-10.1, -1.4, 26.6), (-8.0, -1.0, 30.4), (-5.4, -1.2, 30.2), (-5.2, -1.6, 27.8), (-6.7, -1.7, 27.3)], 1.6, 0.6),
    ([(2.0, 0.3, 19.0), (6.0, 0.0, 18.4), (9.8, -0.6, 21.0), (10.4, 0.2, 25.8), (8.2, 1.2, 30.0), (8.0, 1.6, 33.4), (10.0, 1.4, 35.0)], 1.6, 0.55),
    ([(0.8, -1.4, 15.5), (-2.4, -5.8, 14.0), (-5.6, -8.4, 14.0), (-7.8, -8.0, 17.0), (-7.0, -8.0, 20.4), (-4.9, -8.8, 20.6), (-4.8, -9.2, 18.7)], 1.45, 0.55),
    ([(1.2, 2.0, 18.0), (2.6, 6.4, 19.0), (4.8, 9.2, 22.4), (4.2, 9.6, 27.4), (1.0, 8.2, 31.0), (-1.6, 7.4, 30.2), (-1.6, 7.6, 28.0)], 1.55, 0.6),
    ([(2.4, 1.8, 14.5), (6.6, 3.8, 13.4), (9.8, 4.0, 9.6), (10.6, 1.8, 5.2), (10.3, -1.2, 1.7), (9.4, -4.0, 0.8), (7.4, -6.2, 0.7)], 1.5, 0.6),
)
STONE = np.array([-6.7, 3.6])


def _coil():
    """The sixth tentacle: out of the back of the column, then down round the shrine stone."""
    pts = [(0.2, 2.6, 17.0), (-2.2, 6.6, 15.6), (-4.6, 7.8, 11.6)]
    for i in range(11):
        a = math.radians(100 + 50 * i)
        pts.append((STONE[0] + 2.75 * math.cos(a), STONE[1] + 2.3 * math.sin(a), 8.0 - 0.6 * i))
    return pts, 1.4, 0.55


def build(seed=1173):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    V = lambda p: np.asarray(p, float) + (0, 0, H)  # noqa: E731
    rf, fdm = config.r_feature, config.FDM
    rng = np.random.default_rng(seed)
    f = Field((-R_b, -R_b, H - 0.7), (R_b, R_b, H + 36.6), config.vox(0.129))
    nz = Noise3(1.0, seed)

    # ---- column: soft vertical folds that deepen toward the floor
    def column(X, Y, Zg):
        z = Zg - H
        x, y, r = _at(z)
        dx, dy = X - x, Y - y
        a = np.arctan2(dx, -dy)
        low = np.clip((20 - z) / 20, 0, 1)
        fold = np.sin(7 * a + 0.22 * z) * 0.32 + np.sin(12 * a - 0.15 * z + 1.3) * 0.18
        d = np.sqrt(dx * dx + dy * dy) - r - fold * (0.25 + 1.1 * low)
        return np.maximum(d * 0.8, z - 28.8)
    f.add(Func(column, (-R_b, -R_b, H - 0.7), (R_b, R_b, H + 28.8)))

    # ---- tentacles, each with drips hanging off it
    for n, (pts, r0, r1) in enumerate((*TENTACLES, _coil())):
        P = spline([V(p) for p in pts], 9)
        t = np.linspace(0, 1, len(P))
        rs = r1 + (r0 - r1) * (1 - t) ** 0.85 + 0.13 * np.sin(t * (30 + 3 * n)) * (1 - 0.6 * t)
        f.add(Tube(P, rs, exact=True), 1.1)
        f.add(Sphere(P[-1], r1 * 1.12), 0.3)
        for u in np.arange(0.16, 0.62, 0.09):
            i = int((u + rng.uniform(-0.02, 0.02)) * (len(P) - 1))
            d = _n(P[i + 1] - P[i])
            if abs(d[2]) > 0.8 or (n == 5 and u > 0.3):
                continue
            L = rng.uniform(0.7, 2.3)
            a = P[i] - UP * rs[i] * 0.7
            b = a - UP * (0.4 + L)
            f.add(Cone(a, b, 0.62, rf(0.36)), 0.35)
            f.add(Sphere(b, rf(0.52)), 0.2)

    # ---- shrine stone, snapped off at a slant, with a spider carved on it
    S = Local(V((STONE[0], STONE[1], 0)), rot_matrix(0, 0, -14) @ rot_matrix(3, -3, 0))
    slab = Displace(S.box((0, 0, 6.4), (2.2, 1.45, 7.6), 0.2), lambda X, Y, Q: 0.08 * nz(X * 1.1, Y * 1.1, Q * 1.1), 0.25)
    cut, q0 = S.R @ _n([-0.5, -0.12, 1.0]), S.p((0, 0, 13.4))
    f.add(Func(lambda X, Y, Q: np.maximum(slab(X, Y, Q), (X - q0[0]) * cut[0] + (Y - q0[1]) * cut[1] + (Q - q0[2]) * cut[2]
                                          + 0.35 * nz(X * 1.2, Y * 1.2, Q * 1.2)), *slab.bbox()), 0.06)
    f.add(S.box((0, 0, 0.5), (2.7, 2.0, 0.75), 0.2), 0.05)

    # ---- runnels down the column, each ending in a drop
    for j in range(46):
        a = 2.39996 * j + rng.uniform(-0.15, 0.15)
        front = abs((a + math.pi) % (2 * math.pi) - math.pi) < 0.75
        z0 = rng.uniform(5, 17.5) if front else rng.uniform(6, 27)
        L = rng.uniform(3.0, 10.5)
        z1 = max(z0 - L, 0.7)
        w = rng.uniform(0.42, 0.72)
        zs = np.linspace(z0, z1, 10)
        ph = rng.uniform(0, 6.28)
        P = [V(skin(a + 0.07 * math.sin(0.6 * z + ph), z, 0.08 + 0.32 * k / 9)) for k, z in enumerate(zs)]
        f.add(Tube(P, np.linspace(w * 0.7, w, 10)), 0.28)
        if z1 > 0.8:
            f.add(Ellipsoid(P[-1], (w * 1.45, w * 1.45, w * 1.9)), 0.2)
    # wax-like collars where the slime has sagged and set
    for z, r, tilt in ((17.6, 4.0, 0.2), (12.6, 4.0, -0.25), (7.4, 4.55, 0.2)):
        x, y, _ = _at(z)
        N = 40
        P = [V((x + r * math.sin(a), y - r * math.cos(a), z + tilt * 3 * math.sin(a) + 0.5 * math.sin(5 * a + z)))
             for a in np.linspace(0, 2 * math.pi, N + 1)]
        f.add(Tube(P, np.full(N + 1, 0.55)), 0.7)

    # ---- the eye
    e = V((0.1, -3.0, 23.0))
    E = Local(e, rot_matrix(6, 0, 0))
    f.add(E.ell((0, 0.6, 0), (3.5, 2.2, 3.1)), 0.9)
    f.sub(E.ell((0, -2.0, 0), (2.65, 1.5, 1.9)), 0.25)
    f.add(E.sphere((0, 0.0, 0), 2.25), 0.04)
    f.sub(Torus(E.p((0, -1.85, 0)), E.R @ np.array([0, -1.0, 0]), 1.32, 0.22), 0.05)  # iris
    f.sub(E.ell((0, -2.25, 0), (rf(0.3) if fdm else 0.3, 0.6, 1.0)), 0.05)  # slit pupil
    for g, z1, w in ((1, 2.05, 0.85), (-1, -1.75, 0.6)):  # lids
        f.add(Tube(spline([E.p((-2.95, -0.7, -0.1 * g)), E.p((-1.7, -1.85, z1 * 0.8)), E.p((0, -2.2, z1)), E.p((1.7, -1.85, z1 * 0.8)), E.p((2.95, -0.7, -0.1 * g))], 6),
                   0.4 + (w - 0.4) * np.sin(np.linspace(0, math.pi, 25))), 0.3)
    for x, L in ((-2.3, 3.0), (-0.9, 1.6), (0.7, 2.5), (2.1, 3.6)):  # it weeps
        a, b = E.p((x, -1.5 + 0.12 * x * x, -1.9 + 0.12 * x * x)), E.p((x * 0.95, -1.35 + 0.1 * x * x, -2.2 - L))
        f.add(Cone(a, b, 0.42, 0.5), 0.25)
        f.add(Sphere(b, 0.68), 0.15)
    for x, y, z, r in ((-1.5, -0.6, 27.2, 1.0), (1.3, 0.4, 27.9, 1.1), (0.0, 0.9, 27.9, 1.2), (2.6, -0.6, 26.0, 0.8), (-2.7, 0.6, 25.6, 0.9)):
        f.add(Sphere(V((x, y, z)), r), 0.7)  # bubbling crown

    # ---- the drow's face sinking into the left flank
    a = 0.86
    out = np.array([math.sin(a), -math.cos(a), 0.12])
    y = -_n(out)
    M = np.stack([np.cross(y, _n(UP - y * (UP @ y))), y, _n(UP - y * (UP @ y))], 1)
    F = Local(V(skin(a, 10.4, 0.5)), M @ rot_matrix(-6, 9, 0), 1.36)  # local -y is outward
    f.add(F.ell((0, 0.4, 0.45), (1.7, 1.8, 2.1)), 0.5)
    f.add(F.ell((0, -0.45, -1.35), (1.05, 0.95, 1.35)), 0.45)  # long, dropped jaw
    f.add(F.ell((0, -1.25, 0.95), (1.05, 0.35, 0.4)), 0.3)  # brow ridge
    for s in (-1, 1):
        f.add(F.ell((s * 0.95, -0.95, -0.25), (0.42, 0.45, 0.3), rot_matrix(0, -s * 25, 0)), 0.25)  # cheekbones
        f.sub(F.ell((s * 0.62, -1.5, 0.42), (0.48, 0.55, 0.36), rot_matrix(0, -s * 12, 0)), 0.12)  # hollow sockets
        f.add(F.sphere((s * 0.62, -0.98, 0.4), 0.3), 0.04)
        f.add(F.cone((s * 1.5, 0.0, 0.3), (s * 2.75, 0.5, 1.75), 0.45, rf(0.32) / 1.36), 0.15)  # ears
        for u, w, L in ((0.05, 0.36, 2.5), (0.5, 0.34, 4.6), (1.0, 0.34, 3.4)):  # hair parted in the middle, running into the slime
            f.add(Tube(spline([F.p((s * 0.08, -1.05 + 1.3 * u, 2.25 + 0.35 * u)), F.p((s * (0.95 + 0.2 * u), -0.85 + 1.3 * u, 1.95 + 0.3 * u)),
                               F.p((s * (1.6 + 0.15 * u), -0.45 + 1.0 * u, 0.6)), F.p((s * (1.45 + 0.75 * u), -0.35 + 0.8 * u, -1.3)),
                               F.p((s * (1.75 + 0.9 * u), 0.0 + 0.5 * u, -L))], 5), np.linspace(w * 1.1, w * 0.75, 21) * 1.36), 0.06)
    f.add(F.cone((0, -1.4, 0.7), (0, -1.85, -0.2), 0.17, 0.27), 0.12)  # nose
    f.sub(F.ell((0, -1.45, -1.3), (0.46, 0.75, 0.72)), 0.12)  # screaming mouth

    # ---- her arm, still reaching out
    A = [V(p) for p in ((0.2, -2.0, 7.6), (-1.6, -5.4, 6.4), (-3.6, -8.2, 8.6))]
    f.add(Tube(spline(A, 5), np.linspace(1.35, 0.8, 11)), 0.5)
    d = _n(A[2] - A[1])
    sd = _n(np.cross(d, (0.5, -1.0, 0.2)))
    nm = np.cross(sd, d)
    palm = A[2] + d * 1.0
    f.add(Ellipsoid(palm, (1.1, 0.6, 1.25), np.stack([sd, nm, d], 1)), 0.25)
    for u, spread, L in ((-0.8, -0.42, 2.0), (-0.28, -0.13, 2.4), (0.28, 0.14, 2.3), (0.8, 0.45, 1.9)):
        r = palm + d * 0.8 + sd * u
        k = r + _n(d + sd * spread) * L * 0.55
        f.add(Tube([r, k, k + _n(d * 0.8 + sd * spread + nm * 0.55) * L * 0.55], [rf(0.42), rf(0.4), rf(0.34)]), 0.12)
    r = palm - d * 0.3 + sd * 0.8
    f.add(Tube([r, r + sd * 1.0 + d * 0.5, r + sd * 1.3 + d * 1.4], [0.48, rf(0.42), rf(0.36)]), 0.12)
    for t, L in ((0.35, 1.5), (0.7, 1.9)):  # slime sheeting off the sleeve
        q = A[0] + (A[1] - A[0]) * (t + 0.3)
        f.add(Cone(q, q - UP * (1.0 + L), 0.7, rf(0.42)), 0.4)
        f.add(Sphere(q - UP * (1.0 + L), 0.6), 0.2)

    # ---- spider carved on the stone, above the coils
    c = np.array([0, -1.5, 10.6])
    f.add(S.ell(c + (0, 0, 0.55), (0.62, 0.5, 0.75)), 0.05)
    f.add(S.ell(c + (0, 0, -0.45), (0.42, 0.42, 0.45)), 0.05)
    for s in (-1, 1):
        for z0, z1, z2 in ((-0.6, -1.0, -1.9), (-0.4, -0.2, -0.9), (-0.2, 0.6, 0.4), (0.0, 1.3, 1.9)):
            f.add(Tube([S.p(c + (s * 0.2, 0, z0)), S.p(c + (s * 1.05, 0, z1)), S.p(c + (s * 1.75, 0, z2))], [rf(0.26)] * 3), 0.04)

    # ---- puddle lobes, bubbles and the live spider
    for a, r, w in ((-0.5, 7.6, 2.3), (0.35, 8.2, 2.0), (1.1, 7.0, 2.4), (2.0, 7.2, 2.2), (2.9, 7.4, 2.2), (-2.4, 7.4, 2.0), (-1.3, 7.6, 2.0)):
        p = np.array([1.2 + r * math.sin(a), 0.8 - r * math.cos(a)])
        p *= min(1, (R_top - w - 0.2) / np.hypot(*p))
        f.add(Ellipsoid(V((*p, 0.1)), (w, w * 0.85, 0.75), rot_matrix(0, 0, 40 * a)), 0.7)
    for x, y, r in ((0.6, -7.2, 0.8), (2.0, -8.2, 0.55), (-1.2, 9.2, 0.8), (6.5, 7.4, 0.7), (4.6, -6.4, 0.6)):
        f.add(Sphere(V((x, y, 0.65)), r), 0.1)
    G = Local(V((-5.6, -6.1, 1.2)), rot_matrix(0, 0, -35))
    f.add(G.ell((0, 1.3, 0.25), (1.15, 1.4, 1.05)), 0.1)
    f.add(G.ell((0, -0.4, 0), (0.75, 0.85, 0.65)), 0.1)
    for s in (-1, 1):
        f.add(G.cone((s * 0.28, -1.0, -0.1), (s * 0.3, -1.5, -0.8), 0.32, 0.3), 0.05)
        for y0, y1, y2 in ((-0.8, -1.8, -2.9), (-0.5, -0.8, -1.1), (-0.2, 0.6, 1.0), (0.1, 1.9, 2.9)):
            f.add(Tube([G.p((s * 0.4, y0, 0)), G.p((s * 1.6, y1, 0.75)), G.p((s * 2.5, y2, -1.2))], [rf(0.36), rf(0.36), rf(0.34)]), 0.06)

    if fdm:
        f.d -= 0.1
    # ---- trim to the base
    X, Y, Zg = f.grid()
    Zf = np.broadcast_to(Zg, f.d.shape)
    rad = np.broadcast_to(np.sqrt(X ** 2 + Y ** 2), f.d.shape)
    f.d = np.maximum(f.d, (H - 0.6) - Zf).astype(np.float32)
    f.d = np.where(Zf < H + 0.4, np.maximum(f.d, rad - (R_top - 0.15)), f.d).astype(np.float32)
    f.d = np.maximum(f.d, rad - (R_b - 0.05)).astype(np.float32)
    f.fill_voids()
    base, _ = textured_base(D, "flagstone", seed=seed)
    parts = (base + f.to_manifold()).decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda q: q.volume())


def measure_height(m):
    """Top of the slime crown, without the raised tentacles, above the base top."""
    return 29.1


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/yochlol.py",
#  "items": [
#   {"id": "detail:yochlol", "name": "Yochlol", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 29.0, "preview": "dnd-minis/previews/detail/yochlol.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["abyss", "underdark"],
#     "features": ["molten slime body", "single eye", "sinking drow face", "spider", "tentacles"],
#     "gear": ["shrine stone"],
#     "pose": ["rearing out of its puddle, tentacles raised, one coiled round a shrine stone"],
#     "race": ["yochlol"],
#     "role": ["handmaiden of the spider queen"],
#     "weapons": ["tentacles"]}}
#  ]}
# ///
