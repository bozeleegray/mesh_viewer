"""Iron Golem, Large, 50 mm base: a towering armoured giant of riveted iron plate advancing through a
smoking forge-hall, a long greatsword held point-down across its front in the right fist, the left fist
clenched, poison vapour billowing from the grille in its chest and pouring to the floor.

Body: plate armour laid along the human kit's joints (`human.solve_pose`, scaled to Large): a curved
breastplate with a medial ridge, a plackart with a pointed top edge, a gorget, pauldrons of overlapping lames,
tapered rerebraces and vambraces with flared cuffs, couters and poleyns with side wings, ridged greaves, lamed
sabatons, fauld lames, a culet and tassets, rivet rows along the plate edges (`_row`, `_ridge`). Head: a horned
great helm with a visor slit and a glowing bar in it, breaths and a low comb. Greatsword: a long fullered blade,
a broad crossguard with flared quillons, a wrapped grip and a pommel. Poison: cauliflower billows rolling out of
the grille, pouring down and pooling on the floor, with wisps.

Base (flagstone): a forge hearth heaped with coals, a big anvil on a stump, a quench barrel with tongs, slag.

Engraved HP 210 (SRD 5.1 Iron Golem).

Conventions: millimetres, Z up, the golem faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import FlatCone, _n
from detailed.folk import Torus
from detailed.human import solve_pose
from detailed.mummy import Band
from detailed.parts import bezier_tube_ops

META = {"name": "Iron Golem", "diam": 50.0, "size": "L", "height": 50.0, "color": (96, 98, 104)}
TAGS = {"category": "monster", "race": "iron golem", "creature_type": "construct", "role": "brute",
        "weapons": ["greatsword", "slam", "poison breath"], "gear": ["greatsword", "anvil", "forge", "quench barrel"], "armor": "plate",
        "features": ["iron plates", "rivets", "vent grille", "horned great helm", "glowing visor", "poison vapour"],
        "pose": "advancing, greatsword point down"}
HEAD_TOP = None


class TBox(Box):
    """Rounded box whose local x and y half extents taper linearly along local z: scaled by 1 + t * z / ez
    (t > 0 widens the +z end). An approximate distance, fine for tapers of a few tenths."""

    def __init__(self, c, e, r=0.0, R=None, t=(0.0, 0.0)):
        super().__init__(c, e, r, R)
        self.t = (float(t[0]), float(t[1]))

    def bbox(self):
        ext = np.abs(self.R) @ (self.e * np.array([1 + abs(self.t[0]), 1 + abs(self.t[1]), 1.0]))
        return self.c - ext, self.c + ext

    def __call__(self, X, Y, Z):
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        R = self.R
        lx, ly, lz = (R[0, i] * dx + R[1, i] * dy + R[2, i] * dz for i in range(3))
        g = np.clip(lz / self.e[2], -1.0, 1.0)
        ex = self.e[0] * (1 + self.t[0] * g)
        ey = self.e[1] * (1 + self.t[1] * g)
        q = [np.abs(lx) - (ex - self.r), np.abs(ly) - (ey - self.r), np.abs(lz) - (self.e[2] - self.r)]
        out = np.sqrt(sum(np.maximum(qi, 0.0) ** 2 for qi in q))
        inside = np.minimum(np.maximum(np.maximum(q[0], q[1]), q[2]), 0.0)
        return out + inside - self.r


def _frame(a, b, up):
    a, b = np.asarray(a, float), np.asarray(b, float)
    ax = _n(b - a)
    u = np.asarray(up, float)
    u = u - ax * (u @ ax)
    if np.linalg.norm(u) < 1e-6:
        u = np.array([0, 1.0, 0]) - ax * ax[1]
    u = _n(u)
    return ax, u, np.cross(u, ax)


def _sb(a, b, w, d, up=(0, 0, 1), r=0.4, pad=0.0, t=0.0):
    """Bevelled block from a to b, half-width w (across), half-depth d (along `up` projected), tapering by
    t towards b (t < 0 narrows it)."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    ax, u, s = _frame(a, b, up)
    half = 0.5 * np.linalg.norm(b - a) + pad
    return TBox(0.5 * (a + b), np.array([w, d, half]), r, np.stack([s, u, ax], 1), t=(t, t))


def _frame_z(ax, ref=(0.0, 0.0, 1.0)):
    """Rotation whose local Z axis is ax (local X kept near perpendicular to ref)."""
    z = _n(ax)
    r = np.asarray(ref, float)
    if abs(z @ _n(r)) > 0.95:
        r = np.array([1.0, 0.0, 0.0])
    x = _n(np.cross(r, z))
    return np.stack([x, np.cross(z, x), z], 1)


def _cyl(c, r, h):
    c = np.asarray(c, float)
    return Func(lambda X, Y, Z: np.maximum(np.sqrt((X - c[0]) ** 2 + (Y - c[1]) ** 2) - r, np.abs(Z - c[2] - h / 2) - h / 2),
                c - np.array([r, r, 0.1]), c + np.array([r, r, h + 0.1]))


def _row(f, origins, dirs, r, k=0.03, out=0.0):
    """Rivets (spheres) where rays from interior origins along dirs leave the surface."""
    for o, d in zip(origins, dirs):
        tp = f.surface_point(o, d, t_max=8.0)
        if tp is not None:
            f.add(Sphere(tp + _n(d) * out, r), k=k)


def _ridge(f, origins, dirs, r, k=0.2, lift=0.0):
    """A raised ridge through the surface points of rays from interior origins."""
    pts = []
    for o, d in zip(origins, dirs):
        tp = f.surface_point(o, d, t_max=8.0)
        if tp is not None:
            pts.append(tp + _n(d) * lift)
    for a, b in zip(pts[:-1], pts[1:]):
        f.add(Cone(a, b, r), k=k)
    return pts


def build(seed=2100):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.15)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    tip = np.array([-9.2, -7.4, Z(0.25)])  # the greatsword's point rests on the floor
    dsw = _n(np.array([0.25, 0.12, 0.96]))  # from the point towards the pommel
    blade = 19.0
    guard = tip + dsw * blade
    hR = guard + dsw * 2.4
    pose = {"scale": 1.75, "pelvis": (0.0, 1.5, Z(22.0)), "pelvis_rot": (4, 0, 8), "chest_rot": (8, 0, 10),
            "head_rot": (-4, 0, -6), "span_mul": 1.12, "head_scale": 0.8,
            "ankle": {-1: (-4.4, 8.6, Z(2.4)), 1: (4.0, -6.4, Z(2.4))},
            "toe": {-1: (-0.2, -1.0, 0.0), 1: (0.1, -1.0, 0.0)},
            "knee_pole": {-1: (-0.2, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "hand": {-1: tuple(hR), 1: (8.8, -3.2, Z(19.5))},
            "elbow_pole": {-1: (-1.0, 0.6, -0.4), 1: (0.8, 0.6, -0.8)}}
    J = solve_pose(pose)
    s = J["s"]
    Rp, Rc = J["Rp"], J["Rc"]
    Pp = lambda q: J["pelvis"] + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    # ---- cuirass: a curved breastplate over a broad back, a plackart over the belly, the hips
    ops = [("add", Ellipsoid(Pc((0, 0.15, 0.7)), np.array([3.55, 2.45, 2.95]) * s, Rc), 0.0),
           ("add", Ellipsoid(Pc((0, 0.55, 1.6)), np.array([3.95, 2.0, 1.6]) * s, Rc), 0.8),
           ("add", Ellipsoid(Pc((0, -0.1, -1.7)), np.array([2.85, 2.15, 1.9]) * s, Rc), 0.9),
           ("add", Ellipsoid(Pp((0, 0.1, 0.4)), np.array([3.0, 2.2, 1.6]) * s, Rp), 0.7),
           ("add", Cone(Pc((0, 0.1, -2.2)), Pp((0, 0.1, 1.0)), 2.5 * s, 2.7 * s), 0.8)]  # waist
    ux = Rc @ np.array([1.0, 0, 0])
    for sx in (-1, 1):
        sh, el, wr, hd = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)], J[("hand", sx)]
        out = _n(ux * sx)
        ops += [("add", Cone(sh, el, 1.45 * s, 1.15 * s), 0.3),  # rerebrace
                ("add", Sphere(el, 1.2 * s), 0.25),  # couter
                ("add", Cone(el, wr, 1.22 * s, 0.98 * s), 0.25),  # vambrace
                ("add", Cone(wr - _n(wr - el) * 1.1, wr + _n(wr - el) * 0.3, 1.0 * s, 1.22 * s), 0.15),  # flared cuff
                ("add", _sb(wr, hd + (hd - wr) * 0.55, 1.15 * s, 1.0 * s, up=(0, -1, 0), r=0.6), 0.2)]  # gauntlet fist
        ax_ = _n(el - sh)
        ops.append(("add", Ellipsoid(el + _n(out - ax_ * (out @ ax_)) * 0.95 * s, np.array([1.15, 1.15, 0.3]) * s,
                                     _frame_z(_n(out - ax_ * (out @ ax_)))), 0.2))  # couter wing
        hp, kn, an = J[("hip", sx)], J[("knee", sx)], J[("ankle", sx)]
        tf = J[("toe", sx)]
        ops += [("add", Cone(hp, kn, 2.15 * s, 1.55 * s), 0.4),  # cuisse
                ("add", Sphere(kn, 1.35 * s), 0.3),  # poleyn
                ("add", Cone(kn, an, 1.55 * s, 1.12 * s), 0.3),  # greave
                ("add", Ellipsoid(kn + (an - kn) * 0.3 + np.array([0, 0.5, 0]) * s, np.array([1.35, 1.25, 2.1]) * s,
                                  _frame_z(an - kn)), 0.5)]  # calf of the greave
        lax = _n(an - hp)
        lo_ = _n(out - lax * (out @ lax))
        ops.append(("add", Ellipsoid(kn + lo_ * 1.15 * s, np.array([1.3, 1.3, 0.32]) * s, _frame_z(lo_)), 0.2))  # poleyn wing
        # sabaton: lames stepping forward from the ankle to a pointed toe cap
        base_ = np.array([an[0], an[1], Z(0.9)])
        for j in range(4):
            c_ = base_ + tf * (0.2 + 1.05 * j)
            ops.append(("add", Ellipsoid(c_ + np.array([0, 0, 0.35 - 0.12 * j]), np.array([1.9 - 0.15 * j, 1.25, 1.1 - 0.15 * j]),
                                         rot_matrix(0, 0, math.degrees(math.atan2(tf[0], -tf[1])))), 0.12))
        ops.append(("add", Cone(base_ + tf * 3.6 + np.array([0, 0, -0.2]), base_ + tf * 4.6 + np.array([0, 0, -0.45]), 0.75, 0.35), 0.2))
        ops.append(("add", Cone(an, base_ + np.array([0, 0, 0.4]), 1.12 * s, 1.15 * s), 0.3))
    # neck and the horned great helm
    hc = J["head"] + Rc @ np.array([0, 0.2, -1.2])
    Rh = J["Rh"]
    hs_ = s * 0.82
    Ph = lambda q: hc + Rh @ (np.asarray(q, float) * hs_)  # noqa: E731
    ops += [("add", Cone(Pc((0, 0.3, 3.0)), Ph((0, 0.1, -1.6)), 1.45 * s, 1.25 * s), 0.4),
            ("add", Ellipsoid(Ph((0, 0.1, 0.1)), np.array([1.65, 1.8, 2.0]) * hs_, Rh), 0.4),  # helm bowl
            ("add", Ellipsoid(Ph((0, -0.75, -0.1)), np.array([1.5, 1.2, 1.75]) * hs_, Rh), 0.4)]  # flat-faced visor plate
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(56.0)), h)
    f.apply_ops(ops)
    fwd_c = Rc @ np.array([0, -1.0, 0])
    # ---- the breastplate's medial ridge, the plackart's pointed top edge, the gorget
    _ridge(f, [Pc((0, 0, z)) for z in np.linspace(2.7, -2.9, 12)], [fwd_c] * 12, 0.3 * s * 0.6, k=0.35)
    vpts = []
    for t in np.linspace(-1, 1, 13):
        a = math.radians(70 * t)
        vpts.append((Pc((0, 0, -0.55 - 0.9 * abs(t))), Rc @ np.array([math.sin(a), -math.cos(a), 0.0])))
    _ridge(f, [o for o, _ in vpts], [d for _, d in vpts], 0.26, k=0.15, lift=0.05)  # plackart edge
    _row(f, [o + Rc @ np.array([0, 0, -0.45]) for o, _ in vpts[1:-1]], [d for _, d in vpts[1:-1]], rf(0.32))  # rivets under it
    for j in range(3):
        f.add(Torus(Pc((0, 0.25, 3.05 + 0.42 * j)), Rc @ np.array([0, 0, 1.0]), (1.75 - 0.12 * j) * s, 0.3 * s), k=0.12)  # gorget lames
    for sx in (-1, 1):  # rivets beside the medial ridge
        _row(f, [Pc((sx * 0.7, 0, z)) for z in np.linspace(2.2, 0.0, 5)], [_n(fwd_c + ux * sx * 0.25)] * 5, rf(0.32))
    # ---- pauldrons of overlapping lames, rivets on their rims
    for sx in (-1, 1):
        sh = J[("sh", sx)]
        for j in range(4):
            c_ = sh + Rc @ np.array([sx * (0.25 + 0.28 * j), 0.1, 0.55 - 0.6 * j]) * s
            Rl = Rc @ rot_matrix(0, sx * (16 + 9 * j), 0)
            f.add(Ellipsoid(c_, np.array([2.0 - 0.12 * j, 1.95 - 0.1 * j, 1.2 - 0.08 * j]) * s, Rl), k=0.12)
        c3 = sh + Rc @ np.array([sx * 1.1, 0.1, -1.25]) * s
        _row(f, [c3] * 5, [Rc @ _n(np.array([sx * 1.0, -0.9 + 0.45 * i, -0.35])) for i in range(5)], rf(0.32))
    # ---- fauld lames round the hips and tassets over the thighs
    for j in range(3):
        f.add(Ellipsoid(Pp((0, -0.1, 1.25 - 0.62 * j)), np.array([3.15 + 0.14 * j, 2.35 + 0.12 * j, 0.42]) * s, Rp), k=0.08)
    for j in range(2):  # culet lames over the seat
        f.add(Ellipsoid(Pp((0, 1.7 + 0.1 * j, -0.6 - 0.75 * j)), np.array([2.7 - 0.2 * j, 0.45, 0.95]) * s, Rp @ rot_matrix(-15, 0, 0)), k=0.12)
    for sx in (-1, 1):
        f.add(Ellipsoid(Pp((sx * 1.6, -1.65, -1.0)), np.array([1.55, 0.35, 1.5]) * s, Rp @ rot_matrix(14, sx * 10, 0)), k=0.15)  # tasset
        f.add(Ellipsoid(Pp((sx * 1.65, -1.85, -1.9)), np.array([1.4, 0.32, 0.9]) * s, Rp @ rot_matrix(14, sx * 10, 0)), k=0.1)  # its lower lame
    # ---- greave ridges and rim rivets, cuff rivets
    for sx in (-1, 1):
        kn, an = J[("knee", sx)], J[("ankle", sx)]
        fwdl = _n(np.cross(an - kn, (1, 0, 0)))
        if fwdl[1] > 0:
            fwdl = -fwdl
        _ridge(f, [kn + (an - kn) * t for t in np.linspace(0.22, 0.92, 7)], [fwdl] * 7, 0.28, k=0.2)
        top_ = kn + (an - kn) * 0.18
        _row(f, [top_] * 5, [_n(fwdl + np.cross(an - kn, fwdl) * 0.12 * (i - 2)) for i in range(5)], rf(0.32))
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        cuf = wr - _n(wr - el) * 0.5
        sdc = _n(np.cross(wr - el, (0, 0, 1)))
        _row(f, [cuf] * 4, [_n(np.cross(wr - el, sdc) * math.cos(a) + sdc * math.sin(a)) for a in np.linspace(-1.2, 1.2, 4)], rf(0.32))
    # ---- helm: visor slit with a glowing bar sunk in it, breaths, a face ridge, horns, a low comb
    f.sub(Box(Ph((0, -1.95, 0.25)), np.array([1.25, 0.5, 0.17]) * hs_, 0.04, Rh), k=0.03)  # visor slit
    f.add(Ellipsoid(Ph((0, -1.62, 0.25)), np.array([1.05, 0.25, 0.1]) * hs_, Rh), k=0.02)  # the glow behind it
    _ridge(f, [Ph((0, 0, z)) for z in np.linspace(1.6, -1.5, 8)], [Rh @ np.array([0, -1.0, 0])] * 8, 0.24, k=0.12)
    for i in range(3):
        for j in range(2):
            o = Ph((0.45 + 0.28 * i, -0.3, -0.55 - 0.35 * j))
            tp = f.surface_point(o, Rh @ np.array([0.25, -1.0, 0]), t_max=4.0)
            if tp is not None:
                f.sub(Sphere(tp, 0.2), k=0.02)  # breaths
    for sx in (-1, 1):  # horns sweeping out and forward
        hb = [Ph((sx * 1.3, 0.25, 0.9)), Ph((sx * 2.6, -0.1, 1.5)), Ph((sx * 2.9, -1.2, 2.9))]
        f.apply_ops(bezier_tube_ops(hb[0], hb[1], hb[2], 0.62 * hs_, rf(0.3), n=9, k=0.15))
        for t in (0.2, 0.38, 0.56):
            q = (1 - t) ** 2 * hb[0] + 2 * (1 - t) * t * hb[1] + t * t * hb[2]
            tg = 2 * (1 - t) * (hb[1] - hb[0]) + 2 * t * (hb[2] - hb[1])
            f.sub(Torus(q, tg, (0.62 - 0.4 * t) * hs_, 0.07), k=0.03)  # growth rings
    f.add(Band(Ph((0, 0.35, 1.95)), Rh @ np.array([1.0, 0, 0]), 1.2 * hs_, 0.45 * hs_, 0.22 * hs_, side=Rh @ np.array([0, 1.0, 0])), k=0.2)  # comb
    # ---- vent grille in the breastplate and poison vapour billowing out, rolling down and spreading on the floor
    for j in range(5):
        o = Pc((0, 0, 1.25 - 0.42 * j))
        tp = f.surface_point(o, fwd_c, t_max=8.0)
        if tp is not None:
            f.sub(Box(tp, np.array([1.3, 0.3, 0.1]) * s, 0.04, Rc), k=0.03)
    gv = f.surface_point(Pc((0, 0, 0.4)), fwd_c, t_max=8.0)
    fh = _n(np.array([fwd_c[0], fwd_c[1], 0.0]))
    land = np.array([gv[0], gv[1], Z(0.6)]) + fh * 10.5 + np.array([6.5, 0, 0])
    c1, c2 = gv + fh * 6.5 + np.array([2.0, 0, 1.5]), gv + fh * 10.5 + np.array([6.0, 0, -5.0])
    nb = Noise3(1.3, seed + 3)
    puff = lambda c, r: Displace(Ellipsoid(c, (r * 1.15, r, r * 0.9)), lambda X, Y, Z_: 0.22 * r * nb(X, Y, Z_), 0.22 * r)  # noqa: E731
    path = [(1 - t) ** 3 * gv + 3 * (1 - t) ** 2 * t * c1 + 3 * (1 - t) * t * t * c2 + t ** 3 * land for t in np.linspace(0.0, 1, 18)]
    for i, q in enumerate(path):  # a jet billowing out of the grille, rolling over and pouring down: cauliflower lobes
        r = 0.9 + 2.5 * (i / 17) ** 0.8
        f.add(puff(q, r), k=0.5)
        for _ in range(5):
            d = _n(rng.normal(size=3) * np.array([1.0, 1.0, 0.7]) + np.array([0, 0, 0.3]))
            f.add(puff(q + d * r * 0.85, r * rng.uniform(0.5, 0.75)), k=0.4)
    for _ in range(14):  # the pool of vapour spreading over the flagstones
        a, rr = rng.uniform(0, 2 * math.pi), rng.uniform(0.5, 6.0)
        c_ = land + np.array([rr * math.cos(a) * 1.4, rr * math.sin(a) * 0.9, -0.2])
        f.add(Displace(Ellipsoid(c_, np.array([1.5, 1.4, 0.75]) * rng.uniform(1.0, 1.5)), lambda X, Y, Z_: 0.25 * nb(X, Y, Z_), 0.25), k=0.6)
    for j in range(6):  # wisps curling off the cloud
        q = path[3 + 2 * j]
        d = _n(rng.normal(size=3) + np.array([0, -0.4, 0.6]))
        f.apply_ops(bezier_tube_ops(q, q + d * 2.2 + np.array([0, 0, 0.6]), q + d * 3.4 + np.cross(d, (0, 0, 1)) * 1.2,
                                    rf(0.5), rf(0.32), n=7, k=0.2))
    # ---- the greatsword: a long fullered blade, a broad crossguard with flared quillons, a wrapped grip, a pommel
    sd = _n(np.cross(dsw, fwd_c))
    nb_ = np.cross(dsw, sd)
    Rs = np.stack([sd, nb_, dsw], 1)
    bt = config.fdm_pick(0.42, 0.55)
    f.add(Box(guard - dsw * (blade * 0.5 - 1.0), np.array([1.25, bt, blade * 0.5 - 1.0]), 0.2, Rs), k=0.05)  # blade
    f.add(FlatCone(tip + dsw * 2.2, tip, 1.22, rf(0.3), bt * 2, side=sd, rr=0.15), k=0.15)  # point
    if not config.FDM:
        for sg in (-1, 1):
            f.sub(Box(guard - dsw * (blade * 0.42) + nb_ * sg * bt, np.array([0.3, 0.12, blade * 0.38]), 0.1, Rs), k=0.05)  # fuller
    f.add(Box(guard - dsw * 0.6, np.array([1.45, bt + 0.15, 0.6]), 0.2, Rs), k=0.1)  # ricasso
    f.add(Box(guard, np.array([4.6, 0.65, 0.55]), 0.3, Rs), k=0.1)  # crossguard
    for sg in (-1, 1):
        f.add(Cone(guard + sd * sg * 4.4, guard + sd * sg * 5.4 - dsw * 0.6, 0.7, 0.55), k=0.15)  # flared, down-swept quillon ends
        f.add(Sphere(guard + sd * sg * 5.5 - dsw * 0.7, 0.75), k=0.1)
    f.add(Cone(guard + dsw * 0.4, hR + dsw * 3.4, 0.7, 0.65), k=0.1)  # grip
    for j in range(5):
        f.add(Torus(hR + dsw * (2.0 + 0.32 * j), dsw, 0.68, 0.14), k=0.03)  # wraps above the fist
    f.add(Ellipsoid(hR + dsw * 4.3, (1.0, 1.0, 0.75), Rs), k=0.2)  # pommel
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.5
    n1 = Noise3(0.5, seed)
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + config.fdm_pick(0.03, 0.02) * n1(Xb, Yb, Zb)).astype(np.float32)  # hammered texture
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(hc, (0, 0, 1), t_max=8.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:  # drop specks the hammered texture can leave off the comb's edge
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- forge-hall floor: a forge hearth heaped with coals, a big anvil on its block, a quench barrel, slag
    gops = []
    fc = np.array([-13.5, 11.0, Z(0.0)])
    Rf = rot_matrix(0, 0, 35)
    gops += [("add", Box(fc + np.array([0, 0, 1.7]), np.array([4.2, 2.8, 1.7]), 0.35, Rf), 0.0),  # the hearth
             ("sub", Box(fc + np.array([0, 0, 3.4]), np.array([3.3, 2.0, 0.9]), 0.3, Rf), 0.15)]  # its fire-pit
    for j in range(10):
        for i in range(2):
            q = fc + Rf @ np.array([-3.4 + 0.75 * j, -2.85, 0.6 + 1.1 * i])
            gops.append(("sub", Box(q, np.array([0.05, 0.1, 0.48]) if (j + i) % 2 else np.array([0.36, 0.1, 0.05]), 0.0, Rf), 0.02))  # brick joints
    for _ in range(26):  # coals heaped in the pit
        q = fc + Rf @ np.array([rng.uniform(-2.7, 2.7), rng.uniform(-1.5, 1.5), 2.55 + rng.uniform(0, 0.55)])
        gops.append(("add", Ellipsoid(q, np.array([0.55, 0.5, 0.42]) * rng.uniform(0.8, 1.3), rot_matrix(0, 0, rng.uniform(0, 180))), 0.12))
    ac = np.array([13.2, 6.5, Z(0.0)])
    Ra = rot_matrix(0, 0, -30)
    gops += [("add", _cyl(ac, 2.4, 2.6), 0.0),  # the anvil block, a sawn stump
             ("add", Box(ac + np.array([0, 0, 3.3]), np.array([1.0, 0.75, 0.75]), 0.15, Ra), 0.3),  # waist
             ("add", Box(ac + np.array([0, 0, 2.85]), np.array([1.7, 1.2, 0.3]), 0.12, Ra), 0.2),  # foot
             ("add", Box(ac + np.array([0, 0, 4.55]), np.array([3.0, 1.25, 0.6]), 0.2, Ra), 0.3),  # face
             ("add", Cone(ac + Ra @ np.array([2.8, 0, 4.65]), ac + Ra @ np.array([5.6, 0, 4.85]), 1.0, rf(0.4)), 0.2),  # horn
             ("sub", Box(ac + Ra @ np.array([-2.2, 0, 5.15]), np.array([0.25, 0.25, 0.4]), 0.0, Ra), 0.03)]  # hardy hole
    for j in range(8):
        a = 2 * math.pi * j / 8
        gops.append(("sub", Cone(ac + np.array([2.45 * math.cos(a), 2.45 * math.sin(a), 0.2]), ac + np.array([2.45 * math.cos(a), 2.45 * math.sin(a), 2.4]), 0.12), 0.04))  # bark
    qb = np.array([15.0, -8.5, Z(0.0)])
    gops += [("add", Displace(_cyl(qb, 2.5, 4.4), lambda X, Y, Z_: -0.12 * np.sin(np.pi * np.clip((Z_ - qb[2]) / 4.4, 0, 1)), 0.13), 0.0),  # bellied barrel
             ("sub", _cyl(qb + np.array([0, 0, 3.7]), 2.05, 1.0), 0.1)]  # its water, below the rim
    for z in (0.7, 2.2, 3.7):
        gops.append(("add", Torus(qb + np.array([0, 0, z]), (0, 0, 1), 2.52 if z != 2.2 else 2.64, 0.22), 0.05))  # hoops
    for j in range(14):
        a = 2 * math.pi * j / 14
        e = np.array([math.cos(a), math.sin(a), 0.0])
        gops.append(("sub", Cone(qb + e * 2.6 + np.array([0, 0, 0.1]), qb + e * 2.6 + np.array([0, 0, 4.3]), 0.07), 0.02))  # staves
    gops.append(("add", Torus(qb + np.array([0, 0, 3.72]), (0, 0, 1), 1.0, 0.1), 0.05))  # a ripple on the water
    gops += bezier_tube_ops(qb + np.array([-1.6, 0.6, 4.2]), qb + np.array([-2.8, 1.4, 2.8]), qb + np.array([-3.4, 2.0, 0.3]), rf(0.4), rf(0.36), n=6, k=0.05)  # tongs
    gops += bezier_tube_ops(qb + np.array([-1.3, 0.9, 4.2]), qb + np.array([-2.5, 1.8, 2.7]), qb + np.array([-3.0, 2.5, 0.3]), rf(0.4), rf(0.36), n=6, k=0.05)
    for _ in range(14):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(16.0, 21.0)
        gops.append(("add", Ellipsoid(np.array([r * math.cos(a), r * math.sin(a), Z(0.2)]), np.array([0.9, 0.7, 0.45]) * rng.uniform(0.6, 1.3)), 0.2))
    ground = field_from_ops(gops, config.vox(0.12), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the helm above the base top (crest included)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/iron_golem.py",
#  "items": [
#   {"id": "detail:iron_golem", "name": "Iron Golem", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/iron_golem.jpg", "hp": 210, "armor_class": 20, "challenge": 16.0, "stat_block": "Iron Golem (SRD 5.1)", "engraved": "HP 210",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["construct"],
#     "damage": ["bludgeoning", "poison", "slashing"],
#     "environment": ["any"],
#     "features": ["glowing visor", "horned great helm", "iron plates", "poison vapour", "rivets", "vent grille"],
#     "gear": ["anvil", "forge", "greatsword", "quench barrel"],
#     "immunity": ["bludgeoning", "fire", "piercing", "poison", "psychic", "slashing"],
#     "pose": ["advancing, greatsword point down"],
#     "race": ["iron golem"],
#     "role": ["brute"],
#     "weapons": ["greatsword", "poison breath", "slam"]}}
#  ]}
# ///
