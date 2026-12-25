"""Ratatoskr, Small, 25 mm base: the squirrel of Norse mythology that runs up and down the world tree Yggdrasil, carrying messages between the eagle at its top and the dragon Níðhöggr beneath its roots. It dashes head-first down a stretch of the great trunk, bushy tail raised, with a small horn on its snout as in a 17th-century Icelandic manuscript drawing.

Built here:
- Trunk: a stretch of Yggdrasil broken off in jagged splinters, deeply furrowed bark, buttress roots.
- Squirrel: a seamless spline-swept body (the technique of `giant_weasel.py`) wrapped to the curve of the bark,
  all four feet gripping; round hips, long hind feet, small hands; rounded head with a short snout, big eyes,
  tufted pointed ears and the little snout horn; a broad, flat, grooved S-curved plume of a tail whose tip
  rests on the broken top.
- The eagle's message: one of its feathers lying at the foot of the trunk.

Base (earth): forest floor with a few fallen leaves.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere
from detailed.canine import FlatCone, _n
from detailed.faerie_dragon import _FlatEllipse
from detailed.undead import Tube
from detailed.young_dragon import arclen, catmull

META = {"name": "Ratatoskr", "diam": 25.0, "size": "S", "height": 21.0, "color": (168, 96, 58)}
TAGS = {"category": "monster", "race": "ratatoskr", "creature_type": "beast", "role": "messenger of the world tree",
        "weapons": ["bite"], "gear": [], "armor": "none",
        "features": ["squirrel", "bushy tail", "ear tufts", "small horn", "world tree trunk", "roots", "eagle feather"],
        "pose": "running head-first down the trunk of yggdrasil"}
HEAD_TOP = None

AXIS_Y = 2.5  # the trunk stands a little behind the centre
UP = np.array([0.0, 0.0, 1.0])


def trunk_r(z):
    """Trunk radius at height z above the base top."""
    return np.interp(z, (0.0, 2.0, 5.0, 20.0), (7.0, 6.3, 5.9, 5.6))


def trunk_ops(H, seed):
    nA, nB = Noise3(2.2, seed + 1), Noise3(0.8, seed + 2)

    def body(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        dx, dy = X, Y - AXIS_Y
        rho, th, z = np.hypot(dx, dy), np.arctan2(dx, -dy), Z - H
        furrow = np.abs(np.sin(th * 6.5 + 1.5 * nA(X, Y, Z * 0.45) + 0.08 * z))
        d = rho - trunk_r(z) + 0.55 * np.clip(1.0 - furrow / 0.55, 0, 1) - 0.18 + 0.16 * nB(X, Y, Z * 0.35)
        # the break: a ragged, sloping surface of torn grain, not a saw cut
        # (FDM: broader, lower teeth, as the fine ones come out thinner than 1 mm)
        q, amp, comb = config.fdm_pick((0.6, 1.3, 2.6), (0.35, 0.9, 1.3))
        ragged = 17.4 + 0.9 * np.sin(th + 2.0) + amp * nB(X * q, Y * q, 0 * Z) + 0.7 * np.abs(np.sin(dx * comb + nA(X, Y, 0 * Z)))
        return np.maximum(d, np.maximum((H - 1.0) - Z, (z - ragged) * 0.6))

    ops = [("add", Func(body, (-7.8, AXIS_Y - 7.8, H - 1.0), (7.8, AXIS_Y + 7.8, H + 19.8)), 0.0)]
    for th, reach in ((58, 10.6), (128, 9.2), (182, 8.6), (-66, 10.4), (-132, 9.2)):  # buttress roots
        a = math.radians(th)
        u = np.array([math.sin(a), -math.cos(a), 0.0])
        o = np.array([0.0, AXIS_Y, H])
        P = catmull([o + u * 4.6 + UP * 5.2, o + u * 6.6 + UP * 2.0, o + u * 8.4 + UP * 0.5,
                     o + u * reach - UP * 0.7], 6)
        ops.append(("add", Tube(P, list(np.linspace(1.7, 0.6, len(P))), exact=True), 1.0))
    # the broken top: a torn-out heart and long splinters left standing round it
    top = np.array([0.0, AXIS_Y, H + 17.6])
    ops.append(("sub", Cone(top - UP * 2.2 + np.array([0.6, 0.4, 0]), top + UP * 2.4, 0.3, 2.6), 0.3))
    for th, rho, z, w in ((24, 4.7, 19.3, 1.2), (78, 4.4, 20.2, 1.35), (125, 4.6, 18.6, 1.0), (172, 4.2, 20.7, 1.5),
                          (205, 4.6, 19.0, 1.0), (262, 4.5, 20.4, 1.3), (318, 4.6, 19.2, 1.15)):
        ops.append(("add", Cone(cyl(H, th, rho - 0.2, 15.5), cyl(H, th + 4, rho + 0.2, z), w, config.r_feature(0.4)), 0.35))
    return ops


def cyl(H, th, rho, z):
    """World point from the angle round the trunk (degrees, 0 = front), distance from its axis and height."""
    a = math.radians(th)
    return np.array([rho * math.sin(a), AXIS_Y - rho * math.cos(a), H + z])


def plume(Q, widths, thick=0.6):
    """The bushy tail: a smooth flattened sweep along Q (broad across the trunk, `thick` times as deep), scored
    with twelve shallow lengthwise grooves (strands of fur), its two edges finely rippled."""
    Q = np.asarray(Q, float)
    s = arclen(Q)
    si = np.linspace(0, s[-1], 500)
    P = np.stack([np.interp(si, s, Q[:, k]) for k in range(3)], 1)
    w = np.interp(si / s[-1], np.linspace(0, 1, len(widths)), widths)
    T = np.gradient(P, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    A = np.array([1.0, 0.25, 0.0]) - T * (T @ np.array([1.0, 0.25, 0.0]))[:, None]  # across the plume
    A /= np.linalg.norm(A, axis=1)[:, None]
    B = np.cross(T, A)
    tree = cKDTree(P)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        q = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        _, i = tree.query(q)
        rel = q - P[i]
        a, b, t = (rel * A[i]).sum(1), (rel * B[i]).sum(1), (rel * T[i]).sum(1)
        h = np.maximum(w[i] * thick, config.r_haft(0.5))
        edge = np.abs(a) / (np.hypot(a, b) + 1e-9)
        wi = np.maximum(w[i], h) + 0.15 * np.sin(si[i] * 2 * math.pi / 1.1 + np.sign(a) * 1.3) * edge ** 4
        k = np.sqrt(np.abs(a / wi) ** 3.2 + (b / h) ** 2 + (t / h) ** 2)  # blunt, printable edges
        phi = np.arctan2(b / h, a / wi)
        groove = 0.12 * np.clip(1.0 - np.abs(np.sin(6.0 * phi + 0.35 * np.sin(si[i] * 0.9))) / 0.55, 0.0, 1.0)
        return ((k - 1.0) * h + groove).reshape(X.shape)

    m = float(w.max()) + 0.6
    return Func(fn, P.min(0) - m, P.max(0) + m)


def squirrel(f, H, seed):
    rf = config.r_feature
    C = lambda th, rho, z: cyl(H, th, rho, z)  # noqa: E731
    # ---- body: seamless sweep hugging the bark, slim at chest and waist, round at the hips
    P = catmull([C(-7, 7.5, 9.0), C(-3, 6.8, 10.6), C(3, 6.9, 12.2), C(9, 7.3, 13.8), C(12, 6.8, 15.3)], 10)
    s = arclen(P)
    r = np.interp(s / s[-1], (0, 0.3, 0.55, 0.78, 1.0), (1.2, 1.35, 1.25, 1.6, 1.15))
    f.add(Tube(P, list(r), exact=True))
    # ---- head: round, with a short snout; nose down and a little out from the bark
    hc = C(-10, 8.0, 8.1)
    rad = _n(np.array([hc[0], hc[1] - AXIS_Y, 0.0]))
    fwd = _n(rad * 0.62 - UP * 0.78)
    hz = _n(rad * 0.78 + UP * 0.62)
    hy = -fwd
    hx = _n(np.cross(hy, hz))
    R = np.stack([hx, hy, hz], 1)
    K = 1.12
    L = lambda x, y, z: hc + K * (R @ np.array([x, y, z], float))  # noqa: E731
    E = lambda q, e: Ellipsoid(L(*q), K * np.asarray(e), R)  # noqa: E731
    f.add(E((0, 0.05, 0.1), (1.85, 1.7, 1.75)), k=0.45)
    f.add(Cone(L(0, -0.9, -0.3), L(0, -2.3, -0.35), 1.15 * K, 0.7 * K), k=0.3)  # snout
    for sx in (-1, 1):
        f.add(E((sx * 0.75, -0.5, -0.55), (0.85, 0.9, 0.7)), k=0.3)  # cheeks
    # ---- legs and feet, gripping the bark
    feet = []
    for sx in (-1, 1):
        # short forelegs, small hands
        sh, el = C(-4 + sx * 7, 6.8, 10.4), C(-6 + sx * 19, 6.9, 10.0)
        ft = C(-8 + sx * 22, 6.1, 8.5 + 0.4 * sx)
        f.add(Tube([sh, el, ft], [0.65, 0.5, 0.42], exact=True), k=0.25)
        feet.append((ft, -8 + sx * 22, -1.0, sx, 0.95))
        # rounded haunch, knee drawn down beside it, long hind foot turned back up the trunk
        hip, knee = C(10 + sx * 13, 7.0, 14.0), C(9 + sx * 34, 7.0, 12.2)
        heel, ft = C(11 + sx * 40, 6.5, 13.8), C(12 + sx * 40, 6.1, 16.3 + 0.3 * sx)
        hR = np.stack([_n(np.cross(P[-1] - P[0], rad)), rad, _n(P[-1] - P[0])], 1)
        f.add(Ellipsoid(C(10 + sx * 17, 7.0, 13.7), (1.1, 1.35, 1.85), hR), k=0.45)  # haunch
        f.add(Tube([hip, knee, heel], [0.95, 0.75, 0.55], exact=True), k=0.15)
        f.add(Tube([heel, ft], [0.58, 0.5], exact=True), k=0.15)  # long foot
        feet.append((ft, 12 + sx * 40, 1.0, sx, 1.1))
    for ft, th, up, sx, ln in feet:
        a = math.radians(th)
        side = np.array([math.cos(a), math.sin(a), 0.0])
        out = np.array([math.sin(a), -math.cos(a), 0.0])
        f.add(Sphere(ft, 0.5), k=0.15)
        for j in (-1, 0, 1):
            d = _n(UP * up + side * (j * 0.65 + sx * 0.25))
            q = ft + d * ln - out * 0.1
            f.add(Cone(ft + d * 0.2 + out * 0.1, q, 0.34, rf(0.25)), k=0.06)
            f.add(Cone(q, q + d * 0.35 - out * 0.35, rf(0.25), rf(0.18)), k=0.03)  # claw
    # ---- short fur on the body: fine strands running along it
    idx = np.nonzero(np.abs(f.d) < 0.4)
    X = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    nf = Noise3(0.55, seed + 5)
    bark_side = np.clip((np.hypot(X[:, 0], X[:, 1] - AXIS_Y) - 6.3) / 0.4, 0, 1)  # leave the bark as it is
    v = nf(X[:, 0] * 1.5, X[:, 1] * 1.5, X[:, 2] * 0.45)
    f.d[idx] = (f.d[idx] + 0.09 * v * bark_side).astype(np.float32)
    # ---- face
    for sx in (-1, 1):
        e = L(sx * 1.25, -0.7, 0.42)
        ring = L(sx * 1.45, -0.77, 0.48)
        f.sub(Sphere(ring, 0.72), k=0.08)
        f.add(Sphere(e, 0.64), k=0.03)  # big round eye
        f.sub(Sphere(e + _n(ring - e) * 0.68, 0.19), k=0.03)  # pupil
        # upright pointed ears, each with a tuft
        d = _n(hx * sx * 0.65 + hy * 0.6 + hz * 0.48)
        b = L(sx * 1.0, 0.35, 1.2)
        t = b + d * 1.45
        side = _n(np.cross(d, np.array([0.0, -1.0, 0.35])))  # broad face to the front
        f.add(FlatCone(b - d * 0.35, t, 1.2, rf(0.3), config.fdm_pick(0.9, 1.1), side=side, rr=0.3), k=0.12)
        front = _n(np.cross(side, d)) * (1.0 if np.cross(side, d)[1] < 0 else -1.0)
        f.sub(Cone(b + d * 0.3 + front * 0.6, b + d * 1.05 + front * 0.6, 0.34, 0.14), k=0.05)  # hollow of the ear
        f.add(Cone(t - d * 0.2, t + _n(d + hy * 0.3) * 0.75, rf(0.36), rf(0.2)), k=0.05)  # tuft
        f.sub(Sphere(L(sx * 0.26, -2.9, -0.2), 0.14), k=0.03)  # nostrils
    f.add(E((0, -2.75, -0.25), (0.36, 0.3, 0.3)), k=0.1)  # nose
    f.sub(Cone(L(-0.5, -2.35, -0.75), L(0.5, -2.35, -0.75), 0.13, 0.13), k=0.04)  # mouth
    a = L(0, -1.95, 0.25)  # the little horn, forward and up
    f.add(Cone(a, a + R @ (_n((0.0, -0.5, 0.87)) * 1.45), 0.45, rf(0.12)), k=0.08)
    # ---- bushy tail: up from the rump, out in an S and back to rest on the broken top
    Q = catmull([C(12, 6.8, 14.9), C(20, 8.6, 15.7), C(31, 9.4, 17.9), C(38, 8.8, 20.9), C(42, 8.0, 23.0),
                 C(44, 6.4, 23.1), C(44, 5.1, 21.2), C(43, 4.8, 18.6)], 10)
    f.add(plume(Q, (1.0, 1.7, 2.4, 2.8, 2.7, 2.3, 1.7, 0.9)), k=0.2)


def litter(f, H, seed):
    """The eagle's feather and fallen leaves."""
    rf = config.r_feature
    a, b = np.array([-6.8, -5.2, H + 0.45]), np.array([-0.6, -8.4, H + 0.45])
    d = _n(b - a)
    side = np.cross(UP, d)
    mid = (a + b) / 2 + side * 0.25
    q0, q1 = a + d * 1.3, b
    f.add(FlatCone(q0, mid, 0.5, 1.25, 0.7, side=side, rr=0.25), k=0.05)
    f.add(FlatCone(mid, q1, 1.25, rf(0.25), 0.7, side=side, rr=0.25), k=0.05)
    for u, sg in ((0.32, 1), (0.6, -1), (0.72, 1)):  # notches in the vane
        p = a + (b - a) * u + side * sg * 1.35
        f.sub(Cone(p + UP * 0.2, p - side * sg * 0.95 - d * 0.6, 0.36, 0.08), k=0.03)
    f.add(Tube(catmull([a, mid + UP * 0.35, b - d * 0.5 + UP * 0.2], 8), [rf(0.33)] * 17, exact=True), k=0.04)
    rng = np.random.default_rng(seed + 8)
    for x, y in ((5.2, -7.8), (8.2, -4.6), (-9.3, 1.0), (3.0, -9.4), (-8.0, 6.0)):
        t = rng.uniform(0, math.pi)
        u = np.array([math.cos(t), math.sin(t), 0.0])
        c = np.array([x, y, H + 0.3])
        f.add(_FlatEllipse(c, u, np.cross(UP, u), UP, 1.35, 0.8, 0.34), k=0.1)
        f.add(Cone(c - u * 1.8 + UP * 0.1, c + u * 1.1 + UP * 0.3, rf(0.16), rf(0.12)), k=0.05)


def build(seed=2099):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.1, 0.105))
    f = Field((-R_top, -R_top, H - 0.8), (R_top, R_top, H + 26.0), h)
    f.apply_ops(trunk_ops(H, seed))
    _, _, Zg = f.grid()
    solid = np.nonzero((f.d < 0).any((0, 1)))[0]
    HEAD_TOP = float(f.lo[2] + solid[-1] * f.h - H)  # top of the splintered trunk
    squirrel(f, H, seed)
    litter(f, H, seed)
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.15)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + f.to_manifold()


def measure_height(m):
    """Top of the trunk above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ratatoskr.py",
#  "items": [
#   {"id": "detail:ratatoskr", "name": "Ratatoskr", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/ratatoskr.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "environment": ["forest"],
#     "features": ["bushy tail", "eagle feather", "ear tufts", "roots", "small horn", "squirrel", "world tree trunk"],
#     "origin": ["norse"],
#     "pose": ["running head-first down the trunk of yggdrasil"],
#     "race": ["ratatoskr"],
#     "role": ["messenger of the world tree"],
#     "weapons": ["bite"]}}
#  ]}
# ///
