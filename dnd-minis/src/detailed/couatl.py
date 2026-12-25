"""Couatl, Medium, 25 mm base: a celestial feathered serpent rising from its coils on a temple step,
great feathered wings spread, its reared neck arching forward, the jaws open on fangs, a crest of plumes
fanning back from the head.

Body: a tapering serpent tube coiled 1.3 times on the ground (as the Spirit Naga's body curve) rising
into a reared S-neck, covered in overlapping scales (`_scales`, resin), belly scutes up the reared front, a mane of
overlapping feather blades in three rows lying back down the neck, small feathers along the coil (resin) and a
broad fan of nine tail plumes. Head: a serpent's wedge head with brow scales, eyes, nostrils, an open jaw with two
fangs and a forked tongue, and a crest of five long flowing plumes with vanes and barbs. Wings: the Griffon's
feathered wings (`griffon.feather_wing_ops`) with extra covert rows, rooted on shoulder masses behind the neck.

Base (flagstone): a carved sun disc in the floor, two steps up to an altar with a sun relief, an offering bowl.

Engraved HP 97 (SRD 5.1 Couatl).

Conventions: millimetres, Z up, the couatl faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere, field_from_ops, rot_matrix
from detailed.canine import FlatCone, _n
from detailed.folk import Torus
from detailed.griffon import feather_wing_ops
from detailed.mummy import Band
from detailed.parts import bezier_tube_ops
from detailed.vrock import _Scaled


class _Grown(_Scaled):
    """A scaled primitive grown by g mm (so thin scaled-down parts stay printable)."""

    def __init__(self, p, k, c, g):
        super().__init__(p, k, c)
        self.g = float(g)
        self.pad = self.pad + self.g

    def bbox(self):
        lo, hi = super().bbox()
        return lo - self.g, hi + self.g

    def __call__(self, X, Y, Z):
        return super().__call__(X, Y, Z) - self.g

META = {"name": "Couatl", "diam": 25.0, "size": "M", "height": 25.0, "color": (90, 150, 120)}
TAGS = {"category": "monster", "race": "couatl", "creature_type": "celestial", "role": "guardian",
        "weapons": ["bite", "constrict"], "gear": ["offering bowl"], "armor": "none",
        "features": ["feathered wings", "serpent body", "plume crest", "fangs", "coils"], "pose": "rearing from its coils, wings spread"}
HEAD_TOP = None


def _cubic(c, t):
    return (1 - t) ** 3 * c[0] + 3 * (1 - t) ** 2 * t * c[1] + 3 * (1 - t) * t * t * c[2] + t ** 3 * c[3]


def _ss(x):
    x = np.clip(x, 0.0, 1.0)
    return x * x * (3.0 - 2.0 * x)


def _scales(f, pts, rads, amp, L0, ncol=14, sl=0.75):
    """Overlapping scales as a displacement of the surface band round the body polyline: rows of `ncol`
    scales, alternate rows offset by half a scale, each rising from its overlapped root to a curved free
    edge facing the tail, then dropping to the next row."""
    if amp <= 0:
        return
    pts = np.asarray(pts, float)
    idx = np.nonzero(np.abs(f.d) < 0.6)
    P = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    seg = np.diff(pts, axis=0)
    ln = np.linalg.norm(seg, axis=1)
    cum = np.r_[0.0, np.cumsum(ln)]
    best = np.full(len(P), np.inf)
    L = np.zeros(len(P))
    si = np.zeros(len(P), int)
    rad = np.zeros_like(P)
    for i in range(len(seg)):
        t = np.clip(((P - pts[i]) @ seg[i]) / (ln[i] ** 2), 0.0, 1.0)
        v = P - (pts[i] + t[:, None] * seg[i])
        d = np.linalg.norm(v, axis=1)
        m = d < best
        best[m], L[m], si[m], rad[m] = d[m], cum[i] + t[m] * ln[i], i, v[m]
    rr = np.interp(L, cum, rads)
    w = _ss((rr + 0.4 - best) / 0.3) * _ss((L - L0) / 1.0) * _ss((cum[-1] - 0.6 - L) / 0.6)
    T = seg[si] / ln[si][:, None]
    S = np.cross(T, np.array([0.0, 0.0, 1.0]))
    S /= np.maximum(np.linalg.norm(S, axis=1), 1e-9)[:, None]
    U = np.cross(S, T)
    th = np.arctan2(np.einsum("ij,ij->i", rad, U), np.einsum("ij,ij->i", rad, S))
    a = L / sl
    row = np.floor(a)
    b = th / (2 * math.pi) * ncol + 0.5 * row
    fb = b - np.floor(b) - 0.5
    saw = a + 1.1 * fb * fb
    saw = saw - np.floor(saw)
    f.d[idx] = (f.d[idx] + w * amp * (0.45 - saw ** 1.3)).astype(np.float32)


def build(seed=9797):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.08)
    Z = lambda z: H + z  # noqa: E731
    rf = config.r_feature
    neck = [np.array([0.0, -4.6, Z(16.0)]), np.array([0.0, 1.0, Z(13.0)]), np.array([0.4, -6.0, Z(6.0)]), np.array([0.0, -2.8, Z(1.6)])]
    pts = [_cubic(neck, t) for t in np.linspace(0, 1, 22)]
    rads = [0.95 + 0.75 * t for t in np.linspace(0, 1, 22)]
    for i in range(1, 61):
        u = i / 60
        th = math.radians(-90 - 470 * u)
        r = 2.8 + 5.6 * u
        rt = 1.7 * (1 - u) + 0.45 * u
        pts.append(np.array([r * math.cos(th), r * math.sin(th), Z(rt * 0.9)]))
        rads.append(rt)
    ops = [("add", Cone(pts[i], pts[i + 1], rads[i], rads[i + 1]), 0.25) for i in range(len(pts) - 1)]
    # ---- the head: a serpent's wedge head, looking forward and down
    hc = pts[0] + np.array([0, -0.6, 0.2])
    Rh = rot_matrix(-16, 0, 0)
    P = lambda q: hc + Rh @ np.asarray(q, float)  # noqa: E731
    E = lambda q, r: Ellipsoid(P(q), r, Rh)  # noqa: E731
    ops += [("add", E((0, 0.0, 0.0), (1.1, 1.4, 0.85)), 0.4), ("add", E((0, -1.4, -0.1), (0.8, 1.2, 0.55)), 0.3),
            ("add", E((0, -1.1, -0.75), (0.7, 1.1, 0.32)), 0.25)]  # dropped lower jaw
    wings = []
    gw = config.fdm_pick(0.17, 0.4)  # feather growth: on FDM every feather reaches the 1 mm floor
    for sx in (-1, 1):
        root = pts[6] + np.array([sx * 0.9, 1.0, 0.4])
        wings += [(op, _Grown(p, 0.95, root, gw), kk * 0.95) for op, p, kk in feather_wing_ops(sx, np.zeros(3))]
        z = lambda x, y, zz: np.array([sx * x, y, zz])  # noqa: E731  the wing's own frame (griffon.feather_wing_ops)
        el, wr, hd = z(2.6, 1.4, 1.5), z(5.0, 0.8, 3.1), z(6.9, 0.2, 4.6)
        span = _n(hd - wr)
        nrm = _n(np.cross(span, np.array([0, 1.0, -0.6]))) * sx
        back = _n(np.cross(nrm, span)) * sx
        if back[1] < 0:
            back = -back
        extra = []
        for i in range(8):  # greater coverts: a row of separate feathers over the secondaries
            t = i / 7
            r0 = wr + (el - wr) * t
            d = _n(back - span * 0.1)
            extra.append(("add", Band(r0 + d * 0.9 + nrm * 0.16, nrm, 0.95, 0.42, 0.17, side=d), 0.05))
        for i in range(6):  # primary coverts over the hand
            t = i / 5
            r0 = hd + (wr - hd) * t
            d = _n(span * 0.5 + back)
            extra.append(("add", Band(r0 + d * 0.75 + nrm * 0.16, nrm, 0.8, 0.38, 0.17, side=d), 0.05))
        wings += [(op, _Grown(p, 0.95, root, gw), kk * 0.95) for op, p, kk in extra]
        ops.append(("add", Ellipsoid(pts[6] + np.array([sx * 0.75, 0.75, 0.35]), (0.95, 0.9, 1.15)), 0.5))  # shoulder mass under the wing root
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(26.0)), h)
    f.apply_ops(ops)
    # ---- overlapping scales over the whole serpent body (resin), then the wings blended on
    _scales(f, pts, rads, config.fdm_pick(0.09, 0.0), L0=2.2, ncol=14, sl=0.75)
    f.apply_ops(wings)
    f.sub(E((0, -1.7, -0.45), (0.55, 0.85, 0.2)), k=0.08)  # the gape
    for sx in (-1, 1):
        f.add(E((sx * 0.6, -0.9, 0.55), (0.35, 0.55, 0.2)), k=0.12)  # brow scales
        f.add(Sphere(P((sx * 0.62, -1.0, 0.28)), rf(0.24)), k=0.03)  # eyes
        f.sub(Sphere(P((sx * 0.25, -2.45, 0.05)), rf(0.1)), k=0.02)  # nostrils
        f.add(Cone(P((sx * 0.32, -2.2, -0.35)), P((sx * 0.3, -2.25, -0.8)), rf(0.15), rf(0.14)), k=0.02)  # fangs
    f.apply_ops(bezier_tube_ops(P((0, -1.5, -0.6)), P((0, -2.6, -0.8)), P((0, -3.2, -0.6)), rf(0.16), rf(0.15), n=5, k=0.04))
    for sx in (-1, 1):
        f.add(Cone(P((0, -3.2, -0.6)), P((sx * 0.25, -3.6, -0.5)), rf(0.15), rf(0.14)), k=0.02)  # fork
    # ---- crest of long flowing plumes sweeping back over the neck, fanning a little
    for j in range(5):
        a = (j - 2) / 2.0
        L = 1.0 - 0.18 * abs(a)
        c0 = np.array([0.28 * a, 0.45, 0.62])
        cs = [c0, c0 + np.array([a * 1.0, 0.9, 2.1]) * L, c0 + np.array([a * 2.4, 2.9, 2.5]) * L, c0 + np.array([a * 3.4, 4.8, 1.0]) * L]
        q = [P(_cubic(cs, t)) for t in np.linspace(0, 1, 7)]
        ws = [0.45, 0.62, 0.75, 0.8, 0.72, 0.5, 0.18]  # a plume's vane: narrow at the quill, broad, then a point
        up = Rh @ np.array([0, 0, 1.0])
        for k_ in range(6):
            dd = q[k_ + 1] - q[k_]
            side = _n(np.cross(dd, up))
            f.add(FlatCone(q[k_], q[k_ + 1], ws[k_], max(ws[k_ + 1], config.fdm_pick(0.18, 0.5)), config.fdm_pick(0.6, 1.0), side=side, rr=0.25), k=0.08)
            if not config.FDM and 0 < k_ < 5:  # barbs: fine grooves slanting back from the quill on the upper face
                nu = _n(np.cross(side, dd))
                if nu @ up < 0:
                    nu = -nu
                for fr in (0.25, 0.75):
                    qm = q[k_] + dd * fr + nu * 0.3
                    for sg in (-1, 1):
                        f.sub(Cone(qm, qm + side * sg * ws[k_] * 0.85 + _n(dd) * 0.35, 0.06), k=0.02)
    # ---- a mane of overlapping feather blades lying back down the neck (three rows), belly scutes in front
    T = config.fdm_pick(0.6, 1.0)
    for i in range(1, 20):
        tg = _n(pts[i + 1] - pts[i - 1])
        back = np.array([0, 1.0, 0.0]) - tg * (tg @ np.array([0, 1.0, 0.0]))
        if np.linalg.norm(back) < 1e-3:
            continue
        back = _n(back)
        sdv = _n(np.cross(tg, back))
        for ang in ((0.0,) if i < 3 else (0.0, -0.75, 0.75)):
            if ang and i % 2:
                continue
            br = back * math.cos(ang) + sdv * math.sin(ang)
            q = pts[i] + br * rads[i] * 0.9
            L = 1.7 if ang == 0 else 1.3
            f.add(FlatCone(q - tg * 0.2, q + tg * L + br * 0.3, config.fdm_pick(0.45, 0.6), config.fdm_pick(0.18, 0.5), T, side=np.cross(br, tg), rr=0.2), k=0.06)
        if i % 2 == 0:
            belly = -back
            f.add(Ellipsoid(pts[i] + belly * rads[i] * 0.82, (rads[i] * 0.62, 0.22, 0.3), np.stack([sdv, belly, tg], 1)), k=0.08)
    for i in (range(24, len(pts) - 4, 3) if not config.FDM else ()):  # small feathers lying along the top of the coil (resin)
        tg = _n(pts[i + 1] - pts[i - 1])
        q = pts[i] + np.array([0, 0, rads[i] * 0.85])
        L = 0.6 + 0.9 * rads[i]
        f.add(FlatCone(q - tg * 0.15, q + tg * L + np.array([0, 0, 0.15]), max(0.28, 0.3 * rads[i] + 0.1), 0.15, T,
                       side=np.cross((0, 0, 1), tg), rr=0.2), k=0.06)
    # ---- a broad fan of tail plumes
    tip = pts[-1]
    td = _n(pts[-1] - pts[-3])
    for j in range(9):
        a = math.radians(-64 + 16 * j)
        d = _n(rot_matrix(0, 0, math.degrees(a)) @ td + np.array([0, 0, 0.18]))
        L = 4.0 - 0.9 * abs(j - 4) / 4
        side = _n(np.cross((0, 0, 1), d))
        f.add(FlatCone(tip - d * 0.2, tip + d * L, config.fdm_pick(0.32, 0.5), 0.55, T, side=side, rr=0.25), k=0.08)
        if not config.FDM:
            f.sub(Cone(tip + d * 0.6 + np.array([0, 0, 0.33]), tip + d * (L - 0.3) + np.array([0, 0, 0.33]), 0.07), k=0.03)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(hc, (0, 0, 1), t_max=4.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- temple: a carved sun disc in the floor, two steps up to an altar with a sun relief, an offering bowl
    gops = [("add", Ellipsoid(np.array([0.0, 0.0, Z(0.0)]), (3.0, 3.0, 0.25)), 0.05),
            ("sub", Torus(np.array([0.0, 0.0, Z(0.25)]), (0, 0, 1), 2.2, 0.12), 0.03)]
    for j in range(16):  # alternating long and short rays
        a = 2 * math.pi * j / 16
        r1 = 4.4 if j % 2 == 0 else 3.7
        gops.append(("add", Cone(np.array([3.0 * math.cos(a), 3.0 * math.sin(a), Z(0.05)]), np.array([r1 * math.cos(a), r1 * math.sin(a), Z(0.05)]), 0.34, rf(0.24)), 0.03))
    for y0, y1, x0, ht in ((7.2, 12.0, 6.0, 0.6), (8.4, 12.0, 4.4, 1.2)):  # the steps
        gops.append(("add", Box(np.array([0.0, (y0 + y1) / 2, Z(ht / 2)]), np.array([x0, (y1 - y0) / 2, ht / 2]), 0.08), 0.0))
        for xj in np.arange(-x0 + 1.2, x0 - 0.6, 1.6):  # joints between the blocks of the riser
            gops.append(("sub", Box(np.array([xj, y0, Z(ht / 2)]), np.array([0.06, 0.12, ht / 2 + 0.01])), 0.02))
    ac = np.array([0.0, 10.4, Z(2.2)])
    gops.append(("add", Box(ac, np.array([2.1, 1.0, 1.0]), 0.1), 0.0))  # the altar
    gops.append(("add", Box(ac + np.array([0, 0, 1.05]), np.array([2.35, 1.2, 0.3]), 0.08), 0.02))  # its cap stone
    sc = ac + np.array([0, -1.0, 0.0])
    gops.append(("add", Ellipsoid(sc, (0.65, 0.18, 0.65)), 0.03))  # the sun boss
    for j in range(12):
        a = 2 * math.pi * j / 12
        e = np.array([math.cos(a), 0.0, math.sin(a)])
        gops.append(("add", Cone(sc + e * 0.6, sc + e * (0.95 if j % 2 == 0 else 0.8), rf(0.16), rf(0.12)), 0.02))
    gops.append(("sub", Torus(sc + np.array([0, -0.12, 0]), (0, 1, 0), 0.42, 0.06), 0.02))
    bc = np.array([7.4, -6.0, Z(0.6)])
    gops += [("add", Ellipsoid(bc, (1.4, 1.4, 0.7)), 0.0), ("sub", Ellipsoid(bc + np.array([0, 0, 0.5]), config.fdm_pick((1.05, 1.05, 0.55), (0.75, 0.75, 0.3))), 0.05)]
    for j in range(3):
        a = 2 * math.pi * j / 3
        gops.append(("add", Sphere(bc + np.array([0.4 * math.cos(a), 0.4 * math.sin(a), 0.3]), 0.35), 0.05))  # fruit
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top (crest and wings excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/couatl.py",
#  "items": [
#   {"id": "detail:couatl", "name": "Couatl", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/couatl.jpg", "hp": 97, "armor_class": 19, "challenge": 4.0, "stat_block": "Couatl (SRD 5.1)", "engraved": "HP 97",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["astral-plane", "desert", "forest", "grassland", "jungle", "urban"],
#     "features": ["coils", "fangs", "feathered wings", "plume crest", "serpent body"],
#     "gear": ["offering bowl"],
#     "immunity": ["bludgeoning", "piercing", "psychic", "slashing"],
#     "origin": ["latin american"],
#     "pose": ["rearing from its coils, wings spread"],
#     "race": ["couatl"],
#     "resistance": ["radiant"],
#     "role": ["guardian"],
#     "weapons": ["bite", "constrict"]}}
#  ]}
# ///
