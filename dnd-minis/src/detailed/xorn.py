"""Xorn, Medium, 25 mm base: an elemental stone-eater with three-fold symmetry, half risen out of the
rock floor it has just swum through, its three long clawed arms reaching out and up, its great mouth on
the crown of its head gaping open to the sky, rimmed with rings of teeth, three eyes between the arms.

Body: a wide, squat barrel of stony hide (Worley plates, domed, parted by grooved seams), three crisp
bands of segmented plates round it and three shingled ridges of plates running down between the arms;
three short thick legs with broad clawed feet (two out of the floor, the third still sunk in it, its knee
heaving the floor up in a hump of hide). Arms: three, spaced at 120 degrees round the shoulders, thick
and muscled, each with a knobbed elbow and a three-fingered hand of long, hooked, two-segment talons.
Eyes: three, deep-set with slit pupils (resin) under heavy brow ridges and lower lids. The crown is a
wide maw: a flat-topped crown (`Cyl`) with a rolled lip, two rings of rounded-triangular fangs angled
inward (`RoundTriFang`, an exact rounded-triangle section tapering to a point) round a deep, fleshy
throat ringed with folds.

Base (cobblestone): the cracked floor it bursts out of, broken slabs with jagged corners and bitten
edges heaved up round its waist and leaning off the hump over the sunk knee, angular rubble and a gem
it is about to eat.

Engraved HP 73 (SRD 5.1 Xorn).

Conventions: millimetres, Z up, the xorn's first arm faces -Y.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from scipy.spatial import cKDTree

from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, Prim, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n, _tip
from detailed.folk import Torus
from detailed.parts import bezier_tube_ops

META = {"name": "Xorn", "diam": 25.0, "size": "M", "height": 25.0, "color": (132, 118, 104)}
TAGS = {"category": "monster", "race": "xorn", "creature_type": "elemental", "role": "brute",
        "weapons": ["claws", "bite"], "gear": ["gem"], "armor": "none",
        "features": ["three arms", "three eyes", "crown mouth", "stony hide", "emerging from stone"],
        "pose": "rising from the floor, arms reaching"}
HEAD_TOP = None


class Cyl(Cone):
    """Flat-ended cylinder (a frustum) from a (radius ra) to b (radius rb); `Cone` is round-ended."""

    def __call__(self, X, Y, Z):
        ba = self.b - self.a
        L = float(np.linalg.norm(ba)) + 1e-12
        n = ba / L
        px, py, pz = X - self.a[0], Y - self.a[1], Z - self.a[2]
        t = px * n[0] + py * n[1] + pz * n[2]
        radial = np.sqrt(np.maximum(px * px + py * py + pz * pz - t * t, 0.0))
        dr = radial - (self.ra + (self.rb - self.ra) * np.clip(t / L, 0.0, 1.0))
        dz = np.abs(t - 0.5 * L) - 0.5 * L
        return np.minimum(np.maximum(dr, dz), 0.0) + np.sqrt(np.maximum(dr, 0.0) ** 2 + np.maximum(dz, 0.0) ** 2)


def _tri2d(px, py, P):
    """Exact signed distance to a 2D triangle P (3 x 2), vectorised (after I. Quilez)."""
    out_d, out_s = None, None
    e = [P[1] - P[0], P[2] - P[1], P[0] - P[2]]
    sgn = np.sign(e[0][0] * e[2][1] - e[0][1] * e[2][0])
    for i in range(3):
        vx, vy = px - P[i][0], py - P[i][1]
        ex, ey = e[i]
        t = np.clip((vx * ex + vy * ey) / (ex * ex + ey * ey), 0.0, 1.0)
        qx, qy = vx - ex * t, vy - ey * t
        dd = qx * qx + qy * qy
        ss = sgn * (vx * ey - vy * ex)
        out_d = dd if out_d is None else np.minimum(out_d, dd)
        out_s = ss if out_s is None else np.minimum(out_s, ss)
    return -np.sqrt(out_d) * np.sign(out_s)


class RoundTriFang(Prim):
    """A fang of rounded-triangular section: a core triangle (u, v) shrinking along local z to `st` of
    its size at length L, offset by rr (flat faces, edges rounded to rr), flat-ended."""

    def __init__(self, b, ax, u, tri, L, st, rr):
        self.b, self.ax, self.u = np.asarray(b, float), _n(ax), _n(u)
        self.v = np.cross(self.ax, self.u)
        self.tri, self.L, self.st, self.rr = np.asarray(tri, float), float(L), float(st), float(rr)

    def bbox(self):
        e = np.abs(self.tri).max() + self.rr + 0.05
        p0, p1 = self.b, self.b + self.ax * self.L
        return np.minimum(p0, p1) - e, np.maximum(p0, p1) + e

    def __call__(self, X, Y, Z):
        dx, dy, dz = X - self.b[0], Y - self.b[1], Z - self.b[2]
        lu = dx * self.u[0] + dy * self.u[1] + dz * self.u[2]
        lv = dx * self.v[0] + dy * self.v[1] + dz * self.v[2]
        lz = dx * self.ax[0] + dy * self.ax[1] + dz * self.ax[2]
        g = 1.0 - (1.0 - self.st) * np.clip(lz / self.L, 0.0, 1.0)
        d2 = _tri2d(lu / g, lv / g, self.tri) * g - self.rr
        return np.maximum(d2, np.maximum(-lz, lz - self.L))


def _fang(ops, b, inward, ln, w, dep, k=0.06):
    """Rounded-triangular fang rooted at b, its leading edge towards `inward`, angled in over the maw."""
    up = np.array([0, 0, 1.0])
    dn = _n(inward - up * (inward @ up))
    t = np.cross(up, dn)
    ax = _n(dn * 0.6 + up * 0.8)
    rr = config.fdm_pick(0.3, 0.5)
    tri = [(w / 2, -dep / 3), (-w / 2, -dep / 3), (0.0, dep * 2 / 3)]
    ops.append(("add", RoundTriFang(b - ax * 0.45, ax, t, tri, ln + 0.45, 0.12, rr), k))


def build(seed=7373):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.097, 0.1))
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    up = np.array([0, 0, 1.0])
    ops = []
    c = np.array([0.0, 0.6, Z(8.0)])
    ops.append(("add", Ellipsoid(c, (5.6, 5.6, 7.2)), 0.0))  # the barrel
    ops.append(("add", Ellipsoid(c + np.array([0, 0, -5.0]), (6.0, 6.0, 3.4)), 1.0))  # broad base
    dirs = []
    for i in range(3):
        a = math.radians(-90 + 120 * i)
        dirs.append(np.array([math.cos(a), math.sin(a), 0.0]))
    for i, d in enumerate(dirs):  # arms: thick and muscled, up and out, knobbed elbows, three long talons
        sd = np.cross(up, d)
        sh = c + d * 4.0 + np.array([0, 0, 3.4])
        el = sh + d * 3.0 + np.array([0, 0, 2.0]) + sd * (0.6 if i else -0.4)
        wr = el + d * 0.8 + np.array([0, 0, 3.6])
        ua, fa = _n(el - sh), _n(wr - el)
        ops += [("add", Sphere(sh, 2.15), 0.8), ("add", Cone(sh, el, 1.8, 1.4), 0.4),
                ("add", Ellipsoid(sh + (el - sh) * 0.45 + _n(np.cross(ua, sd)) * 0.55, (1.25, 1.2, 1.6), np.stack([sd, _n(np.cross(ua, sd)), ua], 1)), 0.5),  # the upper-arm muscle
                ("add", Sphere(el, 1.5), 0.3), ("add", Cone(el, wr, 1.45, 1.1), 0.3),
                ("add", Ellipsoid(el + (wr - el) * 0.3 - d * 0.3, (1.3, 1.15, 1.35), np.stack([sd, _n(np.cross(fa, sd)), fa], 1)), 0.4),  # forearm muscle
                ("add", Sphere(wr, 1.15), 0.3)]
        for j in range(3):
            a = math.radians(-35 + 35 * j)
            fd = _n(fa * math.cos(a) + sd * math.sin(a) + d * 0.5)
            k1 = wr + fd * 1.3
            d1 = _n(fd + d * 0.5)
            k2 = k1 + d1 * 1.35
            tip = k2 + _n(d1 + d * 0.4 - up * 0.9) * 1.35  # hooked down and out
            r1, r2, r3, r4 = config.fdm_pick((0.66, 0.55, 0.52, 0.4), (0.76, 0.66, 0.64, 0.56))
            ops += [("add", Cone(wr, k1, r1, r2), 0.2), ("add", Sphere(k1, r2 + 0.01), 0.1),
                    ("add", Cone(k1, k2, r3, r4), 0.06), ("add", Cone(k2, tip, r4, config.fdm_pick(rf(0.18), 0.6)), 0.04)]
    for i in range(3):  # legs, between the arms: two out of the floor, heavier; the third still sunk
        a = math.radians(-30 + 120 * i)
        d = np.array([math.cos(a), math.sin(a), 0.0])
        sd = np.cross(up, d)
        if i == 1:  # its knee heaves the floor up in a hump of hide
            kq = np.array([0, 0.6, 0]) + d * 7.0
            ops += [("add", Ellipsoid(np.array([kq[0], kq[1], Z(0.2)]), (1.9, 1.7, 1.25), rot_matrix(0, 0, math.degrees(a))), 0.6)]
            continue
        hip = c + d * 4.2 + np.array([0, 0, -4.6])
        ft = np.array([0, 0.6, 0]) + d * 8.2
        ft = np.array([ft[0], ft[1], Z(1.0)])
        ops += [("add", Cone(hip, ft, 2.2, 1.7), 0.5), ("add", Ellipsoid(ft + d * 0.6 + np.array([0, 0, -0.3]), (2.1, 2.0, 1.1)), 0.4)]
        for j in (-1, 0, 1):
            b = ft + d * 1.7 + sd * j * 0.95 + np.array([0, 0, -0.2])
            ops.append(("add", Cone(b, b + d * 1.25 + np.array([0, 0, -0.55]), 0.62, _tip(0.15)), 0.08))
    top = c + np.array([0, 0, 7.0])
    ops.append(("add", Cyl(c + np.array([0, 0, 1.0]), top + np.array([0, 0, 0.1]), 5.0, 4.15), 1.0))  # the crown
    ops.append(("add", Torus(top + np.array([0, 0, 0.15]), (0, 0, 1), 3.5, 0.8), 0.35))  # the rolled lip
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(25.0)), h)
    f.apply_ops(ops)
    # ---- crown maw: a deep fleshy throat ringed with folds, rings of triangular fangs angled inward
    f.sub(Ellipsoid(top + np.array([0, 0, 0.9]), (2.65, 2.65, 3.4)), k=0.3)
    f.sub(Cone(top + np.array([0, 0, 0.5]), top + np.array([0, 0, -4.5]), 2.2, 0.8), k=0.4)
    # ---- stony hide: domed plates parted by fissures (not in the throat), a fine grit over all
    idx = np.nonzero(np.abs(f.d) < 0.4)
    P = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    rax = np.hypot(P[:, 0] - top[0], P[:, 1] - top[1])
    throat = ((rax < 2.95) & (P[:, 2] > top[2] - 5.0)) | ((rax > 4.6) & (P[:, 2] > Z(16.3)))  # the throat and the hands stay smooth
    cell = 1.35
    lo_, hi_ = P.min(0) - 1.0, P.max(0) + 1.0
    tree = cKDTree(lo_ + rng.random((int(np.prod((hi_ - lo_) / cell)), 3)) * (hi_ - lo_))
    dd, _ = tree.query(P, k=2)
    edge = dd[:, 1] - dd[:, 0]
    ss_ = lambda x: np.clip(x, 0, 1) ** 2 * (3 - 2 * np.clip(x, 0, 1))  # noqa: E731
    n1 = Noise3(0.9, seed)
    disp = (config.fdm_pick(0.09, 0.1) * ss_(1.0 - edge / config.fdm_pick(0.16, 0.26)) - 0.045 * ss_(edge / 0.7)) * (P[:, 2] > Z(0.6)) * ~throat  # grooved seams, domed plates
    disp = disp + 0.03 * np.abs(n1(P[:, 0], P[:, 1], P[:, 2]))
    f.d[idx] = (f.d[idx] + disp).astype(np.float32)
    for dz, rr in ((1.0, 2.2), (1.8, 1.62), (2.6, 1.34), (3.4, 1.12)):
        f.add(Torus(top - np.array([0, 0, dz]), (0, 0, 1), rr + 0.12, rf(0.24)), k=0.12)  # throat folds
    fops = []
    for ring, (rr, n, ln, w, dep, zb) in enumerate(((2.8, 9, 1.7, 0.9, 0.78, 0.35), (2.2, 7, 1.15, 0.7, 0.6, -0.55))):
        for j in range(n):
            a = 2 * math.pi * j / n + ring * 0.3
            d = np.array([math.cos(a), math.sin(a), 0.0])
            _fang(fops, top + d * rr + np.array([0, 0, zb]), -d, ln, w, dep)
    f.apply_ops(fops)
    # ---- three deep-set eyes between the arms, under heavy brow ridges
    for i in range(3):
        a = math.radians(-30 + 120 * i)
        d = np.array([math.cos(a), math.sin(a), 0.0])
        sd = np.cross(up, d)
        q = f.surface_point(c + np.array([0, 0, 4.0]), d, t_max=10.0)
        if q is not None:
            f.sub(Sphere(q + d * 0.05, 1.15), k=0.2)  # deep socket
            e = q - d * 0.6
            f.add(Sphere(e, 0.85), k=0.05)  # the eye, set deep
            if not config.FDM:
                f.sub(Cone(e + d * 0.86 + up * 0.42, e + d * 0.86 - up * 0.42, 0.12), k=0.02)  # slit pupil
            f.apply_ops(bezier_tube_ops(q - sd * 1.55 + up * 0.55 - d * 0.15, q + up * 1.45 + d * 0.45, q + sd * 1.55 + up * 0.55 - d * 0.15,
                                        rf(0.62), rf(0.5), n=8, k=0.3))  # heavy brow ridge
            f.apply_ops(bezier_tube_ops(q - sd * 1.0 - up * 0.55 - d * 0.1, q - up * 1.0 + d * 0.1, q + sd * 1.0 - up * 0.55 - d * 0.1,
                                        rf(0.34), rf(0.3), n=6, k=0.15))  # lower lid
    # ---- shingled ridge plates down between the arms, segmented plate bands round the barrel
    for i in range(3):
        a = math.radians(-30 + 120 * i)
        d = np.array([math.cos(a), math.sin(a), 0.0])
        sd = np.cross(up, d)
        for z in np.linspace(1.4, -4.6, 6):
            q = f.surface_point(c + np.array([0, 0, z]), d, t_max=10.0)
            if q is not None:
                Rr = np.stack([sd, d, up], 1) @ rot_matrix(-14, 0, 0)
                f.add(Box(q - d * 0.2, np.array([0.62, 0.7, 0.66]), 0.14, Rr), k=0.1)
    for z in (2.2, -0.8, -3.6):
        for j in range(16):
            a = 2 * math.pi * j / 16 + 0.1
            d = np.array([math.cos(a), math.sin(a), 0.0])
            q = f.surface_point(c + np.array([0, 0, z]), d, t_max=10.0)
            if q is not None and np.linalg.norm(q[:2] - c[:2]) < 6.6:
                f.add(Box(q - d * 0.4, np.array([0.86, 0.64, config.fdm_pick(0.42, 0.58)]), 0.1, np.stack([np.cross(up, d), d, up], 1)), k=0.08)
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(top[2] + 0.95 - H)  # the rolled lip
    m_fig = f.to_manifold()
    # ---- floor slabs broken and heaved up round the waist and over the sunk knee, angular rubble, a gem
    gops = []
    gw = config.fdm_pick(0.08, 0.14)

    def slab(cen, a, tilt, half=(1.85, 1.6, config.fdm_pick(0.5, 0.64))):
        Rr = rot_matrix(0, 0, math.degrees(a)) @ rot_matrix(0, tilt, 0)  # the inner edge (local -x) lifted
        hx, hy, hz = half
        gops.append(("add", Box(cen, np.array(half), 0.12, Rr), 0.06))
        for cx_, cy_ in [((1, 1), (1, -1), (-1, 1), (-1, -1))[i_] for i_ in rng.choice(4, 2, replace=False)]:  # broken-off corners
            ang = cx_ * cy_ * rng.uniform(30, 60)
            gops.append(("sub", Box(cen + Rr @ np.array([cx_ * (hx + 0.55), cy_ * (hy + 0.55), 0.0]), np.array([1.0, 1.0, 1.5]), 0.0,
                                    Rr @ rot_matrix(0, 0, ang)), 0.03))
        gops.append(("sub", Sphere(cen + Rr @ np.array([-hx - 0.35, rng.uniform(-0.5, 0.5) * hy, 0.0]), rng.uniform(0.7, 0.9)), 0.1))  # a bite broken out of the raised edge
        gops.append(("sub", Box(cen + Rr @ np.array([0.45, 0.0, hz]), np.array([gw, hy * 1.05, 0.18]), 0.0, Rr), 0.02))  # a cobble joint across it
    for adeg in (8, 33, 147, 172, 255, 285):  # in the arcs between the legs and the heave over the sunk knee
        a = math.radians(adeg + rng.uniform(-5, 5))
        d = np.array([math.cos(a), math.sin(a), 0.0])
        sc = np.array([0, 0.6, 0]) + d * 8.0  # the raised inner edge stands clear of the body
        slab(np.array([sc[0], sc[1], Z(0.75)]), a, rng.uniform(26, 40))
    a1 = math.radians(90)
    d1 = np.array([math.cos(a1), math.sin(a1), 0.0])
    s1 = np.cross(up, d1)
    kq = np.array([0, 0.6, 0]) + d1 * 7.0
    for sg in (-1, 1):  # slabs leaning off the hump, split along its crest
        q = np.array([kq[0], kq[1], Z(0.75)]) + s1 * sg * 2.5
        slab(q, a1 + sg * math.radians(90), 32.0, half=(1.3, 1.2, config.fdm_pick(0.5, 0.64)))
    for _ in range(11):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(9.0, 10.8)
        sz = rng.uniform(0.8, 1.2)
        gops.append(("add", Box((r * math.cos(a), 0.6 + r * math.sin(a), Z(0.2)), np.array(config.fdm_pick((0.65, 0.52, 0.45), (0.8, 0.68, 0.58))) * sz, 0.08,
                                rot_matrix(rng.uniform(-25, 25), rng.uniform(-25, 25), rng.uniform(0, 90))), 0.05))  # angular rubble
    gc = np.array([-7.6, -6.2, Z(0.7)])
    gops += [("add", Cone(gc + np.array([0, 0, -0.4]), gc + np.array([0, 0, 0.35]), 0.85, 0.85), 0.0),
             ("add", Cone(gc + np.array([0, 0, 0.35]), gc + np.array([0, 0, 0.95]), 0.85, rf(0.3)), 0.0)]  # cut gem
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "cobblestone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the crown rim above the base top (arms excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/xorn.py",
#  "items": [
#   {"id": "detail:xorn", "name": "Xorn", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/xorn.jpg", "hp": 73, "armor_class": 19, "challenge": 5.0, "stat_block": "Xorn (SRD 5.1)", "engraved": "HP 73",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["underdark"],
#     "features": ["crown mouth", "emerging from stone", "stony hide", "three arms", "three eyes"],
#     "gear": ["gem"],
#     "pose": ["rising from the floor, arms reaching"],
#     "race": ["xorn"],
#     "resistance": ["piercing", "slashing"],
#     "role": ["brute"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
