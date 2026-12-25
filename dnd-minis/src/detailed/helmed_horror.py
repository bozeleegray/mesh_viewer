"""Helmed Horror, Medium, 25 mm base (#1137): a suit of enchanted plate with nobody inside it, risen off the
floor of the workshop that made it and hanging in the air on a rising coil of magic, shield up, a rune-cut
sword upright in its right gauntlet.

The armour is separate pieces held round a thin, twisted core of force (`core_ops`), so there is daylight at the
waist, elbows, knees and wrists and the pieces visibly float: a keeled breastplate with a plackart, a flared
fauld of four lames and a pair of tassets, a stacked gorget, big four-lame pauldrons with standing neck guards,
rerebraces, winged couters, flared vambraces, cuisses, fan-winged poleyns, keeled greaves and pointed sabatons
hanging toes down (`lame` gives each piece its rolled rims and dished, empty ends). Helm (`helm`): a
tall sugarloaf with a deep T-shaped sight, points of light inside it, breaths on the right side, a riveted cross
band and three steel feathers swept back on each side; a plume of arcane fire streams from its crown. Shield: a
curved heater (`Heater`) with a raised border and an eight-pointed star. A torn cape (`sheet`) streams out behind.

Base (flagstone): the binding circle it was called up in, two raised rings with runes between them, and three
standing glyph stones, one for each of the spells its maker proofed it against. Three strands of force rise from
the circle, wind together and carry the figure by its feet.

No SRD stat block; size, flight, sword, shield and spell immunity from the published monster listings, see the
README entry. Distinct from the Animated Armor (`animated_armor.py`), which walks and shares no parts with it.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from manifold3d import Manifold, OpType

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Sphere, field_from_ops, rot_matrix
from detailed.arms import Plate
from detailed.canine import FlatCone, _basis, _n
from detailed.folk import Torus
from detailed.human import fist_ops, solve_pose
from detailed.membrane import Slab
from detailed.undead import Tube, rf, spline

META = {"name": "Helmed Horror", "diam": 25.0, "size": "M", "height": 33.0, "color": (116, 126, 146)}
TAGS = {"category": "monster", "race": "helmed horror", "creature_type": "construct", "role": "guardian",
        "weapons": ["longsword"], "gear": ["heater shield", "cape", "glyph stones"], "armor": "plate",
        "features": ["helm", "magic effect", "runes", "flying"], "pose": "hovering, sword raised, shield up"}
HEAD_TOP = None
UP = np.array([0.0, 0.0, 1.0])


def lerp(a, b, t):
    return a + (b - a) * t


class Heater(Func):
    """Heater shield at c, frame M (columns: across, up, front normal): half width w, height from -lo to hi,
    bent round a vertical cylinder of radius rc, thickness t. grow < 0 gives the field inside the border."""

    def __init__(self, c, M, w, hi, lo, rc, t, grow=0.0, off=0.0):
        self.c, self.M, self.w, self.hi_, self.lo_, self.rc, self.t = np.asarray(c, float), M, w, hi, lo, rc, t
        self.grow, self.off = grow, off
        r = max(hi, lo) + w * 0.6
        super().__init__(self._d, self.c - r, self.c + r)

    def _d(self, X, Y, Z):
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        M = self.M
        a, b, n = (M[0, i] * dx + M[1, i] * dy + M[2, i] * dz for i in range(3))
        n = n + a * a / (2 * self.rc) - self.off  # bent back toward the arm at the sides
        q = np.clip(-(b - 0.15 * self.hi_) / (self.lo_ + 0.15 * self.hi_), 0.0, 1.0)
        hw = self.w * np.sqrt(np.maximum(1.0 - q ** 1.9, 0.0)) + 1e-3
        side = (np.abs(a) - hw) * (1.0 - 0.45 * q)
        d2 = np.maximum(side, b - self.hi_ - 0.35 * np.cos(np.clip(a / self.w, -1, 1) * math.pi)) - self.grow
        d2 = np.maximum(d2, -b - self.lo_ - self.grow)
        rr = 0.15
        q0, q1 = d2 + rr, np.abs(n) - self.t / 2 + rr
        return np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - rr


def sheet(Q, t, k=0.05):
    """Ops for a sheet of thickness t over the point grid Q[i][j]."""
    ops = []
    for i in range(len(Q) - 1):
        for j in range(len(Q[0]) - 1):
            a, b, c, d = Q[i][j], Q[i + 1][j], Q[i + 1][j + 1], Q[i][j + 1]
            for tri in ((a, b, c), (a, c, d)):
                if np.linalg.norm(np.cross(tri[1] - tri[0], tri[2] - tri[0])) > 1e-3:
                    ops.append(("add", Slab(*tri, t), k))
    return ops


def lame(a, b, r0, r1, rim=0.3, dish=0.35, k=0.0):
    """One plate of a limb: a tapered drum from a to b with rolled rims and hollowed ends. The dish is cut
    before the core is added, so the core comes out of an empty socket."""
    ax = _n(b - a)
    ops = [("add", FlatDrum(a, b, r0, r1), k)]
    for p, r in ((a, r0), (b, r1)):
        ops.append(("add", Torus(p, ax, r, rf(rim)), 0.08))
    for p, r, sg in ((a, r0, -1), (b, r1, 1)):
        ops.append(("sub", Ellipsoid(p + ax * sg * rf(rim) * 0.6, (max(r - 0.45, 0.3), max(r - 0.45, 0.3), dish + rf(rim) * 0.6), _basis(ax, _side(ax))), 0.06))
    return ops


def _side(ax):
    return np.array([1.0, 0, 0]) if abs(ax[0]) < 0.8 else np.array([0, 1.0, 0])


class FlatDrum(Func):
    """Tapered cylinder with flat ends."""

    def __init__(self, a, b, r0, r1):
        self.a, self.b, self.r0, self.r1 = np.asarray(a, float), np.asarray(b, float), float(r0), float(r1)
        r = max(r0, r1)
        super().__init__(self._d, np.minimum(self.a, self.b) - r, np.maximum(self.a, self.b) + r)

    def _d(self, X, Y, Z):
        ax = self.b - self.a
        L = float(np.linalg.norm(ax))
        ax = ax / L
        px, py, pz = X - self.a[0], Y - self.a[1], Z - self.a[2]
        s = px * ax[0] + py * ax[1] + pz * ax[2]
        rho = np.sqrt(np.maximum(px * px + py * py + pz * pz - s * s, 0.0))
        t = np.clip(s / L, 0.0, 1.0)
        q0 = rho - (self.r0 + (self.r1 - self.r0) * t)
        q1 = np.abs(s - L / 2) - L / 2
        return np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0)


def core_ops(pts, r, twist=2.6, k=0.1):
    """Twisted rope of force along pts: a core and two strands wound round it."""
    Q = np.array(spline(pts, 8))
    L = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))]
    ops = [("add", Tube(Q, [r] * len(Q)), k)]
    if config.FDM:
        return ops
    for ph in (0.0, math.pi):
        P = []
        for i, q in enumerate(Q):
            tg = _n(Q[min(i + 1, len(Q) - 1)] - Q[max(i - 1, 0)])
            u = _n(np.cross(tg, _side(tg)))
            v = np.cross(tg, u)
            a = ph + 2 * math.pi * L[i] / twist
            P.append(q + (u * math.cos(a) + v * math.sin(a)) * r * 0.62)
        ops.append(("add", Tube(P, [r * 0.58] * len(P)), 0.06))
    return ops


def tongue(pts, r0, tip=0.12, k=0.12, ease=1.3):
    """Lick of fire: a seamless tube tapering to a point."""
    Q = spline(pts, 6)
    m = len(Q) - 1
    r1 = tip if not config.FDM else 0.5
    return ("add", Tube(Q, [r1 + (max(r0, r1) - r1) * (1 - (i / m) ** ease) for i in range(m + 1)]), k)


# ------------------------------------------------------------------ pose
def pose(H):
    s = 1.02
    return {"scale": s, "pelvis": (0.2, 0.7, H + 20.0), "pelvis_rot": (6, 0, 12), "chest_rot": (6, 0, 6), "head_rot": (4, 0, -14),
            "span_mul": 1.12, "head_scale": 1.0,
            "ankle": {1: (1.7, 0.6, H + 7.0), -1: (-1.9, 5.6, H + 10.3)},
            "toe": {1: (0.2, -1.0, 0), -1: (-0.25, -1.0, 0)},
            "knee_pole": {1: (0.35, -1.0, 0.0), -1: (-0.35, -1.0, 0.1)},
            "hand": {-1: (-6.4, -4.2, H + 25.4), 1: (4.1, -5.4, H + 24.4)},
            "elbow_pole": {-1: (-1.0, 0.7, -0.9), 1: (1.0, 0.7, -0.7)}}


# ------------------------------------------------------------------ helm
def helm(J):
    """Sugarloaf great helm. Returns (add, cut, late ops, P)."""
    s, R, C = J["hs"], J["Rh"], J["head"]
    P = lambda q: C + R @ (np.asarray(q, float) * s)  # noqa: E731
    E = lambda q, r, k: ("add", Ellipsoid(P(q), np.asarray(r, float) * s, R), k)  # noqa: E731
    up = R @ UP
    ops = [("add", FlatDrum(P((0, -0.1, -2.9)), P((0, 0, 0.9)), 2.42 * s, 2.3 * s), 0.0),  # barrel
           E((0, 0.0, 0.9), (2.3, 2.3, 2.75), 0.12),  # pointed crown
           ("add", Cone(P((0, 0, 2.9)), P((0, 0.05, 3.9)), 0.95 * s, 0.4 * s), 0.5),
           E((0, -1.55, -1.2), (1.35, 1.35, 1.75), 0.35)]  # the face stands forward in a keel
    ops.append(("add", Cone(P((0, -2.72, 1.6)), P((0, -2.95, -2.7)), rf(0.34), rf(0.34)), 0.15))
    ops.append(("add", Torus(P((0, -0.1, -2.85)), up, 2.42 * s, rf(0.36)), 0.08))
    band = []
    for a in np.linspace(-1.9, 1.9, 19):  # brow band over the sight
        band.append(P((2.36 * math.sin(a), -2.36 * math.cos(a) - 0.42 * math.cos(a) ** 6, 0.95)))
    ops.append(("add", Tube(band, [rf(0.34)] * len(band)), 0.1))
    crest = [P((0, -2.35 * math.cos(a), 0.9 + 2.85 * math.sin(a))) for a in np.linspace(0.05, math.pi - 0.35, 17)]
    ops.append(("add", Tube(crest, [rf(0.36)] * len(crest)), 0.12))  # keel over the crown
    ops.append(("add", Cone(P((0, 2.3, 0.9)), P((0, 2.35, -2.7)), rf(0.36), rf(0.34)), 0.12))
    cut = []
    zs = config.fdm_pick(0.27, 0.4)
    for sx in (-1, 1):  # the sight: a slit on each side of the keel, angled down to the nose
        Mb = R @ rot_matrix(0, sx * 9, sx * 32)
        cut.append(("sub", Box(P((sx * 1.05, -2.2, 0.32)), np.array([0.82, 1.15, zs]) * s, 0.08, Mb), 0.05))
        cut.append(("sub", Box(P((sx * config.fdm_pick(0.6, 0.95), -2.75, -1.0)), np.array([config.fdm_pick(0.18, 0.26), 0.85, 1.3]) * s, 0.06, R), 0.05))
    if not config.FDM:
        for i, (x, z) in enumerate(((1.5, -0.95), (1.5, -1.6), (1.5, -2.25))):  # breaths on the right side
            o = P((-x, -1.95, z))
            cut.append(("sub", Cone(o + R @ np.array([0, -1.2, 0]), o + R @ np.array([0, 0.6, 0]), 0.17 * s), 0.03))
    late = []
    for sx in (-1, 1):  # points of light behind the sight
        late.append(("add", Sphere(P((sx * 0.95, -1.5, 0.3)), config.fdm_pick(0.34, 0.45) * s), 0.04))
    for a in (-1.55, -1.0, -0.5, 0.5, 1.0, 1.55):  # rivets on the band
        late.append(("add", Sphere(P((2.5 * math.sin(a), -2.5 * math.cos(a) - 0.4 * math.cos(a) ** 6, 0.95)), rf(0.27)), 0.04))
    # steel feathers swept back from a boss on each side
    tf = config.fdm_pick(0.74, 1.1)
    for sx in (-1, 1):
        b = P((sx * 2.35, -0.1, 0.35))
        late.append(("add", Ellipsoid(b, np.array([0.5, 0.95, 0.95]) * s, R), 0.1))
        late.append(("add", Sphere(P((sx * 2.8, -0.1, 0.35)), rf(0.4)), 0.06))
        for i, (dy, dz, ln, w) in enumerate(((2.6, 3.6, 1.0, 0.62), (3.4, 2.1, 0.92, 0.58), (3.6, 0.7, 0.8, 0.52))):
            e = P((sx * (2.65 + 0.25 * i), -0.1 + dy * ln, 0.35 + dz * ln))
            wd = _n(R @ np.array([0, -dz, dy]))
            late.append(("add", FlatCone(b + R @ np.array([sx * 0.15 * i, 0.2, 0.1]), e, w * s, config.fdm_pick(0.34, 0.5), tf, side=wd, rr=0.15), 0.08))
            if not config.FDM:
                late.append(("add", Cone(b, lerp(b, e, 0.85) + R @ np.array([sx * tf * 0.3, 0, 0]), 0.2, 0.14), 0.05))  # quill
    return ops, cut, late, P


# ------------------------------------------------------------------ model
def build(seed=1137):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.13, 0.136))
    rng = np.random.default_rng(seed)
    J = solve_pose(pose(H))
    s, Rc, Rp = J["s"], J["Rc"], J["Rp"]
    chest, pel = J["chest"], J["pelvis"]
    Pc = lambda q: chest + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    Pp = lambda q: pel + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    up_c, fwd_c, sd_c = Rc @ UP, Rc @ np.array([0, -1.0, 0]), Rc @ np.array([1.0, 0, 0])
    up_p = Rp @ UP
    rc = config.fdm_pick(0.62, 0.8)  # radius of the core of force
    ops, core = [], []
    A = lambda p, k=0.0: ops.append(("add", p, k))  # noqa: E731
    S = lambda p, k=0.05: ops.append(("sub", p, k))  # noqa: E731

    # ---- breastplate: deep-chested, keeled, cut off clean at the waist
    A(Ellipsoid(Pc((0, 0.0, 0.2)), np.array([3.85, 2.85, 3.5]) * s, Rc))
    A(Ellipsoid(Pc((0, 0.35, 1.7)), np.array([3.9, 2.35, 1.8]) * s, Rc), 0.6)
    A(Cone(Pc((0, -2.75, 1.6)), Pc((0, -2.6, -2.2)), rf(0.42), rf(0.42)), 0.35)
    for sx in (-1, 1):  # fluting fanned from the waist
        for i, x in enumerate((0.85, 1.75)):
            p0, p1 = Pc((sx * x * 0.45, -2.55, -2.1)), Pc((sx * x * 1.25, -2.55 + 0.35 * i, 1.1 - 0.3 * i))
            if not config.FDM:
                A(Cone(p0, p1, 0.24, 0.3), 0.2)
    S(Box(Pc((0, 0, -4.6)), np.array([5, 5, 2.0]) * s, 0.05, Rc), 0.1)
    A(EllDrum(Pc((0, 0, -1.7)), Pc((0, 0, -2.6)), 2.5 * s, 3.05 * s, 0.75, Rc), 0.25)  # the skirt of the shell turns out
    S(Ellipsoid(Pc((0, 0, -2.7)), np.array([2.15, 1.45, 0.85]) * s, Rc), 0.1)  # hollow inside
    # rolled waist edge following the shell
    ring = [Pc((3.0 * math.sin(a), -2.22 * math.cos(a), -2.55)) for a in np.linspace(0, 2 * math.pi, 40)]
    A(Tube(ring, [rf(0.38)] * 40), 0.12)
    # gorget: three stacked rings under the helm, open at the top
    nk = J["neck"]
    for i, r in enumerate((2.35, 2.1, 1.9)):
        p = nk + up_c * (-0.75 + 0.62 * i) * s
        A(FlatDrum(p - up_c * 0.35 * s, p + up_c * 0.3 * s, (r + 0.12) * s, (r - 0.05) * s), 0.06)
        A(Torus(p + up_c * 0.3 * s, up_c, (r - 0.05) * s, rf(0.3)), 0.05)
    S(Ellipsoid(nk + up_c * 1.1 * s, np.array([1.35, 1.35, 0.8]) * s, Rc), 0.06)

    # ---- fauld: four flaring lames, hollow above and below, two tassets
    for i in range(4):
        z = 1.55 - 0.85 * i
        r0, r1 = 2.35 + 0.28 * i, 2.62 + 0.3 * i
        A(EllDrum(Pp((0, 0.05, z)), Pp((0, 0.05, z - 0.95)), r0 * s, r1 * s, 0.8, Rp), 0.05)
        rg = [Pp((r1 * math.sin(a), 0.05 - r1 * 0.8 * math.cos(a), z - 0.92)) for a in np.linspace(0, 2 * math.pi, 40)]
        A(Tube(rg, [rf(0.3)] * 40), 0.06)
    S(Ellipsoid(Pp((0, 0.05, 1.75)), np.array([1.75, 1.3, 0.8]) * s, Rp), 0.08)
    S(Ellipsoid(Pp((0, 0.05, -2.2)), np.array([2.6, 2.0, 1.2]) * s, Rp), 0.12)
    tp = config.fdm_pick(0.7, 1.05)
    for sx in (-1, 1):
        hp, kn = J[("hip", sx)], J[("knee", sx)]
        ax = _n(kn - hp)
        nq = _n(_n(np.array([sx * 0.45, -1.0, 0])) - ax * (ax @ _n(np.array([sx * 0.45, -1.0, 0]))))
        uu = np.cross(ax, nq)
        for i in range(3):
            c = hp + nq * (2.25 + 0.12 * i) * s + ax * (0.9 + 1.15 * i) * s
            A(Box(c, (1.5 * s - 0.14 * i, 0.72 * s, tp / 2), 0.2, np.stack([uu, ax, nq], 1)), 0.1)
            A(Cone(c + ax * 0.62 * s - uu * (1.15 - 0.14 * i) * s, c + ax * 0.62 * s + uu * (1.15 - 0.14 * i) * s, rf(0.3)), 0.08)

    # ---- legs
    for sx in (-1, 1):
        hp, kn, an = J[("hip", sx)], J[("knee", sx)], J[("ankle", sx)]
        axt, axs = _n(kn - hp), _n(an - kn)
        ops += lame(lerp(hp, kn, 0.2), lerp(hp, kn, 0.78), 1.72 * s, 1.34 * s)  # cuisse
        kf = np.asarray(_n(_n(kn - hp) - _n(an - kn)))  # toward the outside of the bend
        A(Ellipsoid(kn + kf * 0.35 * s, np.array([1.2, 1.2, 1.25]) * s, _basis(axt, kf)), 0.0)  # poleyn
        A(Cone(kn + kf * 1.1 * s - axs * 0.7 * s, kn + kf * 1.75 * s + axs * 0.1, rf(0.34), rf(0.42)), 0.15)
        lat = _n(np.cross(axt, kf)) * 1.0
        if lat[0] * sx < 0:
            lat = -lat
        for i, a in enumerate((-0.55, 0.0, 0.55)):  # fan wing
            d = _n(lat * 0.55 - kf * 0.8 + axs * a * 1.3)
            A(FlatCone(kn + lat * 0.8 * s, kn + lat * 1.15 * s + d * 1.35 * s, rf(0.42), rf(0.3), config.fdm_pick(0.62, 1.05), side=np.cross(d, lat), rr=0.15), 0.1)
        S(Ellipsoid(kn - kf * 1.1 * s, np.array([0.95, 0.8, 0.95]) * s, _basis(axt, kf)), 0.1)  # open behind the knee
        ops += lame(lerp(kn, an, 0.2), lerp(kn, an, 0.93), 1.4 * s, 1.0 * s)  # greave
        fr = _n(kf - axs * (kf @ axs))
        A(Cone(lerp(kn, an, 0.24) + fr * 1.35 * s, lerp(kn, an, 0.88) + fr * 1.0 * s, rf(0.34), rf(0.3)), 0.2)
        A(Ellipsoid(lerp(kn, an, 0.42) - fr * 0.45 * s, np.array([1.1, 1.0, 1.9]) * s, _basis(axs, fr)), 0.25)  # calf
        # sabaton hanging toes down: overlapping lames to a long point
        td = _n(fr * 0.62 + axs * 0.8)
        nf = _n(fr - td * (fr @ td))
        a0 = an + axs * 0.55 * s
        A(Ellipsoid(a0 - fr * 0.4 * s, np.array([1.05, 1.0, 1.05]) * s, _basis(td, nf)), 0.1)  # heel
        A(Cone(a0 + td * 0.2 * s, a0 + td * 2.9 * s - nf * 0.3 * s, 0.85 * s, 0.62 * s), 0.1)
        for i in range(5):
            r = (1.3 - 0.13 * i) * s
            c = a0 + td * (0.3 + 0.66 * i) * s + nf * (0.12 - 0.05 * i)
            A(Ellipsoid(c, (r, r * 0.86, 0.6 * s), _basis(_n(td + nf * 0.25), nf)), 0.05)
        A(Cone(a0 + td * 2.9 * s - nf * 0.2, a0 + td * 4.9 * s + nf * 0.05, 0.7 * s, rf(0.28)), 0.15)
        J[("toe_tip", sx)] = a0 + td * 4.4 * s
        J[("sole", sx)] = a0 + td * 1.4 * s - nf * 0.4 * s
        core += core_ops([lerp(hp, kn, -0.05), lerp(hp, kn, 0.55), kn, lerp(kn, an, 0.5), an + axs * 0.4], rc)

    # ---- arms
    for sx in (-1, 1):
        sh, el, wr, hd = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)], J[("hand", sx)]
        ax, axf = _n(el - sh), _n(wr - el)
        ops += lame(lerp(sh, el, 0.42), lerp(sh, el, 0.83), 1.2 * s, 1.06 * s, rim=0.28)  # rerebrace
        be = _n(ax - axf) if np.linalg.norm(ax - axf) > 0.1 else -fwd_c
        A(Ellipsoid(el + be * 0.25 * s, np.array([1.05, 1.05, 1.05]) * s), 0.0)  # couter
        A(Cone(el + be * 0.9 * s, el + be * 1.75 * s, 0.6 * s, rf(0.3)), 0.2)
        wn = _n(np.cross(ax, axf)) if np.linalg.norm(np.cross(ax, axf)) > 0.15 else sd_c * sx
        if wn[0] * sx < 0:
            wn = -wn
        A(Ellipsoid(el + wn * 0.75 * s, np.array([1.35, 1.35, config.fdm_pick(0.42, 0.58)]) * s, _basis(wn, be)), 0.12)
        A(Sphere(el + wn * 1.05 * s, rf(0.42)), 0.08)
        S(Ellipsoid(el - be * 1.0 * s, np.array([0.8, 0.8, 0.8]) * s), 0.1)
        ops += lame(lerp(el, wr, 0.3), lerp(el, wr, 0.95), 1.0 * s, 1.12 * s, rim=0.28)  # vambrace flaring to the wrist
        core += core_ops([lerp(sh, el, 0.1), lerp(sh, el, 0.6), el, lerp(el, wr, 0.5), wr, hd], rc * 0.92)
        # pauldron: four lames fanned down the arm, a standing guard at the neck
        out = _n(Rc @ np.array([sx * 1.0, -0.05, 0.75]))
        pc = sh + out * 0.45 * s
        for i in range(4):
            d = _n(lerp(out, ax, 0.08 + 0.27 * i))
            c = sh + d * (0.35 + 0.28 * i) * s
            r = (2.2 - 0.17 * i) * s
            A(Ellipsoid(c, np.array([r, r * 1.02, 0.95 * s]), _basis(d, fwd_c)), 0.05)
            u, v = _side(d), None
            u = _n(np.cross(d, u))
            v = np.cross(d, u)
            rg = [c + (u * math.cos(a) + v * math.sin(a)) * r * 0.98 for a in np.linspace(0, 2 * math.pi, 28)]
            A(Tube(rg, [rf(0.27)] * 28), 0.05)
        A(Ellipsoid(pc + out * 0.45 * s, np.array([1.75, 1.8, 1.0]) * s, _basis(out, fwd_c)), 0.1)
        A(Sphere(pc + out * 1.4 * s, rf(0.55)), 0.12)
        g0 = Pc((sx * 2.75, 0, 3.55))
        gu = [g0 + Rc @ np.array([-sx * 0.35 * (1 - abs(t)), 1.75 * t, 0.55 * (1 - t * t)]) * s for t in np.linspace(-1, 1, 7)]
        gd = [q - up_c * 1.4 * s + sd_c * sx * 0.25 for q in gu]
        ops.extend(sheet([gd, gu], config.fdm_pick(0.66, 1.05), k=0.08))
        A(Tube(gu, [rf(0.34)] * 7), 0.06)

    hop, hcut, hlate, Ph = helm(J)

    # ---- sword: upright in the right gauntlet, leaning a little out and back
    hr = J[("hand", -1)]
    u = _n(np.array([-0.16, 0.1, 1.0]))
    wd = _n(np.array([1.0, -0.6, 0.0]) - u * (np.array([1.0, -0.6, 0.0]) @ u))
    nb = np.cross(u, wd)
    g = hr + u * 1.55
    Lb = 12.4
    hw = 1.02
    sw = [("add", Plate(g, u, wd, [(0, -hw * 0.95), (Lb * 0.55, -hw * 0.82), (Lb * 0.8, -hw * 0.9), (Lb, -config.fdm_pick(0.05, 0.4)), (Lb, config.fdm_pick(0.05, 0.4)),
                                   (Lb * 0.8, hw * 0.9), (Lb * 0.55, hw * 0.82), (0, hw * 0.95)], config.fdm_pick(0.8, 1.2), te=config.fdm_pick(0.28, 0.8),
                        bevel=0.6, edge_mask=[True] * 7 + [False], rr=0.05), 0.0)]
    if not config.FDM:
        for i in range(6):  # runes cut down both faces
            for sg in (-1, 1):
                c = g + u * (1.4 + 1.35 * i) + nb * sg * 0.44
                for (x0, y0, x1, y1) in RUNES[i % len(RUNES)]:
                    sw.append(("sub", Cone(c + wd * x0 * 0.62 + u * y0 * 0.8, c + wd * x1 * 0.62 + u * y1 * 0.8, 0.11), 0.02))
    q = [g + wd * x + u * (0.1 + 0.13 * x * x - 0.15) for x in np.linspace(-2.3, 2.3, 9)]
    sw.append(("add", Tube(q, [rf(0.42)] + [rf(0.36)] * 7 + [rf(0.42)]), 0.05))
    for e in (q[0], q[-1]):
        sw.append(("add", Sphere(e, rf(0.5)), 0.05))
    sw.append(("add", Ellipsoid(g, np.array([0.75, 0.55, 0.55]), np.stack([wd, nb, u], 1)), 0.08))
    sw.append(("add", Cone(g, hr - u * 1.6, config.r_haft(0.46)), 0.04))
    sw.append(("add", Ellipsoid(hr - u * 2.1, (0.78, 0.6, 0.72), np.stack([wd, nb, u], 1)), 0.08))
    fr_b, fr_d = fist_ops(hr, u, (-1.0, 0.25, 0.0), s=s * 1.14, rh=config.r_haft(0.46))
    # ---- shield on the left forearm
    el, wr, hl = J[("elbow", 1)], J[("wrist", 1)], J[("hand", 1)]
    nsh = _n(np.array([0.42, -1.0, 0.1]))
    ush = _n(UP + np.array([0.1, 0, 0]) - nsh * ((UP + np.array([0.1, 0, 0])) @ nsh))
    Ms = np.stack([np.cross(ush, nsh), ush, nsh], 1)
    cs = lerp(wr, hl, 0.6) + nsh * 1.65 + ush * 0.1 + Ms[:, 0] * 0.5
    t = config.fdm_pick(0.72, 1.1)
    shd = [("add", Heater(cs, Ms, 3.55, 3.6, 5.6, 7.0, t + 0.42), 0.0),
           ("sub", Heater(cs, Ms, 3.55, 3.6, 5.6, 7.0, 0.6, grow=-0.62, off=t / 2 + 0.42), 0.04)]  # sunk field: leaves a raised border
    star = cs + ush * 0.35 + nsh * (t / 2 - 0.02)
    for i in range(8):
        a = math.pi * i / 4 + math.pi / 2
        d = Ms[:, 0] * math.cos(a) + ush * math.sin(a)
        ln = 2.5 if i % 2 == 0 else 1.7
        shd.append(("add", FlatCone(star, star + d * ln - nsh * (d @ Ms[:, 0] * ln) ** 2 / 14.0, 0.62, config.fdm_pick(0.12, 0.5), config.fdm_pick(0.5, 0.7),
                                    side=np.cross(d, nsh), rr=0.12), 0.05))
    shd.append(("add", Ellipsoid(star, (0.85, 0.85, 0.62), Ms), 0.1))
    shd.append(("add", Cone(cs - nsh * 0.3, hl, 0.7, 0.6), 0.1))  # grip and enarme behind the board
    shd.append(("add", Cone(lerp(el, wr, 0.75), cs - nsh * 0.2 + Ms[:, 0] * 0.9, 0.6, 0.6), 0.1))
    fl_b, fl_d = fist_ops(hl, ush, -nsh * 0.2 + np.array([1.0, 0, 0]), s=s * 1.05, rh=0.5)

    # ---- cape: streaming back and to its right, folds deepening to a torn hem
    nu, nv = 13, 12
    dirs = _n(np.array([-0.12, 0.52, -0.85]))
    Q = []
    tear = [rng.uniform(0.72, 1.0) for _ in range(nu + 1)]
    for i in range(nu + 1):
        a = -1 + 2 * i / nu
        top = Pc((3.1 * a, 2.05 - 0.55 * a * a, 2.75 - 0.25 * a * a))
        row = []
        for j in range(nv + 1):
            v = j / nv * tear[i]
            lift = np.array([0, 1.0, 0.75]) * 2.3 * v * v  # the wind of the spell gets under the hem
            fold = 0.75 * v ** 0.8 * math.sin(a * 7.2 + 2.2 * v)
            row.append(top + dirs * 14.4 * v + lift + np.array([a * 1.7 * v - 1.5 * v * v, 0.0, 0.0]) + np.array([0.15, 0.75, 0.62]) * fold)
        Q.append(row)
    tc = config.fdm_pick(0.66, 1.05)
    cape = sheet(Q, tc, k=0.12)
    hem = [r[-1] for r in Q]
    cape.append(("add", Tube(hem, [tc * 0.5 + 0.06] * len(hem)), 0.05))
    for sx in (-1, 1):  # clasps
        cape.append(("add", Ellipsoid(Pc((sx * 2.7, 1.6, 2.75)), np.array([0.6, 0.6, 0.55]), Rc), 0.1))

    # ---- the core inside the trunk, and the force that lifts it
    core += core_ops([Pp((0, 0, -0.6)), Pp((0, 0, 1.2)), Pc((0, 0.0, -3.0)), Pc((0, 0, -1.0))], rc * 1.75, twist=3.4)
    core += core_ops([Pc((0, 0.1, 1.5)), nk, Ph((0, 0, -1.5))], rc * 1.5)
    for i in range(5):  # licks of it escaping at the waist and neck
        a = 2 * math.pi * i / 5 + 0.4
        o = Rp @ np.array([math.cos(a), 0.75 * math.sin(a), 0])
        b = Pp((0, 0, 1.5)) + o * 1.1 * s
        core.append(tongue([b, b + o * 0.9 + up_p * 0.6, b + o * 1.5 + up_p * 1.7 - np.cross(UP, o) * 0.5], 0.5, tip=0.25))
    sole = J[("sole", 1)]
    g0 = np.array([sole[0] * 0.4, 0.6, H - 0.2])
    core += core_ops([g0, g0 + (0.5, -0.5, 1.6), lerp(g0, sole, 0.72) + (-0.3, 0.3, 0.0), sole], config.fdm_pick(0.95, 1.05), twist=3.4)
    rt = J[("toe_tip", -1)]
    core += core_ops([g0 + (-0.4, 0.4, 0.3), g0 + (-1.9, 0.8, 1.6), rt + (0.3, 0.3, -1.2), rt - (0, 0, 0.0)], config.fdm_pick(0.72, 0.85), twist=3.0)
    for i in range(3):  # strands spiralling in from the circle and up round the feet
        a0 = 2 * math.pi * i / 3 + 0.9
        P = []
        for t_ in np.linspace(0, 1, 13):
            a = a0 + 5.0 * t_
            r = 6.6 * (1 - t_) ** 1.5 + 1.7 + 0.5 * t_
            P.append(np.array([g0[0] + r * math.cos(a), g0[1] + r * math.sin(a), H + 0.05 + 8.6 * t_ ** 1.7]))
        core.append(tongue(P, config.fdm_pick(0.62, 0.75), tip=0.3, ease=2.6))
    for i in range(7):  # low flames standing on the floor round the foot of the column
        a = 2 * math.pi * i / 7
        o = np.array([math.cos(a), math.sin(a), 0])
        b = g0 + o * 1.5
        core.append(tongue([b, b + o * 0.9 + UP * 0.7, b + o * 1.25 + np.cross(UP, o) * 0.6 + UP * (1.7 + 0.5 * (i % 2))], 0.62, tip=0.25))

    # ---- plume of fire from the crown
    pl = []
    bk, uh = J["Rh"] @ np.array([0, 1.0, 0]), J["Rh"] @ UP
    sdh = J["Rh"] @ np.array([1.0, 0, 0])
    for i, a in enumerate(np.radians([58, 78, 98, 118, 138, 156])):  # a mane of tongues along the crest, longest at the back
        b = Ph((0, -2.1 * math.cos(a), 0.9 + 2.6 * math.sin(a)))
        o = _n(-bk * math.cos(a) + uh * math.sin(a))
        ln, sw_ = 2.6 + 0.62 * i, 0.55 * (-1) ** i
        pl.append(tongue([b - o * 0.3, b + o * ln * 0.36 + sdh * sw_ * 0.4, b + o * ln * 0.55 + bk * ln * 0.32 + uh * 0.35 + sdh * sw_,
                          b + o * ln * 0.62 + bk * ln * 0.78 + uh * 1.2 - sdh * sw_ * 0.5], 0.78 - 0.02 * i, tip=0.27, k=0.22))
    for i, (a, x) in enumerate(((70, 0.8), (100, -0.9), (128, 0.85), (112, 0.7), (84, -0.75))):  # shorter licks at the sides
        a = math.radians(a)
        b = Ph((x, -1.9 * math.cos(a), 0.9 + 2.35 * math.sin(a)))
        o = _n(-bk * math.cos(a) + uh * math.sin(a) + sdh * x * 0.7)
        pl.append(tongue([b - o * 0.3, b + o * 0.9 + bk * 0.2, b + o * 1.3 + bk * 1.0 + uh * 0.3, b + o * 1.2 + bk * 1.9 + uh * 1.0], 0.55, tip=0.27, k=0.2))

    # ---- one field: plates first with their hollows, then everything that passes through or lies over them
    f = Field((-R_top - 0.8, -R_top - 0.8, H - 0.7), (R_top + 0.8, R_top + 0.8, max(Ph((0, 0, 4))[2] + 6.5, (g + u * Lb)[2] + 1.0)), h)
    f.apply_ops(ops)
    f.apply_ops(cape)
    f.apply_ops(hop)
    f.apply_ops(hcut)
    f.apply_ops(core)
    f.apply_ops(hlate + pl)
    f.apply_ops(fr_b + fl_b)
    for op, p, k in fr_d + fl_d:
        f.apply(p, op, k)
    f.apply_ops(sw)
    fs = field_from_ops(shd, h, pad=0.6)  # the shield is cut in a field of its own
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_b - 0.1)).astype(np.float32)
    HEAD_TOP = float(Ph((0, 0, 3.9))[2] - H)
    base, _ = textured_base(D, "flagstone", seed=seed)
    m = base + circle(H, R_top) + f.to_manifold() + fs.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:  # drop specks only: a real loose piece must fail the single-body check
        print("helmed_horror: loose pieces", sorted((round(q.volume(), 2), [round(float(v), 1) for v in q.bounding_box()]) for q in parts)[:-1])
        m = Manifold.batch_boolean([q for q in parts if q.volume() > 0.3], OpType.Add)
    return m


class EllDrum(Func):
    """Tapered elliptic drum from a down to b: half widths r0 -> r1 across, depth * ratio."""

    def __init__(self, a, b, r0, r1, ratio, R):
        self.a, self.b, self.r0, self.r1, self.q, self.R = np.asarray(a, float), np.asarray(b, float), r0, r1, ratio, R
        r = max(r0, r1)
        super().__init__(self._d, np.minimum(self.a, self.b) - r, np.maximum(self.a, self.b) + r)

    def _d(self, X, Y, Z):
        R, L = self.R, float(np.linalg.norm(self.b - self.a))
        dx, dy, dz = X - self.a[0], Y - self.a[1], Z - self.a[2]
        lx, ly, lz = (R[0, i] * dx + R[1, i] * dy + R[2, i] * dz for i in range(3))
        t = np.clip(-lz / L, 0, 1)
        r = self.r0 + (self.r1 - self.r0) * t
        rho = np.sqrt(lx ** 2 + (ly / self.q) ** 2)
        q0 = (rho - r) * self.q
        q1 = np.abs(lz + L / 2) - L / 2
        return np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0)


# strokes (x0, y0, x1, y1) of the runes on the blade, circle and stones
RUNES = [[(0, -0.5, 0, 0.5), (0, 0.5, 0.45, 0.1)], [(-0.4, -0.5, 0.4, 0.5), (-0.4, 0.5, 0.4, -0.5)],
         [(-0.3, -0.5, -0.3, 0.5), (-0.3, 0.2, 0.4, 0.5), (-0.3, -0.2, 0.4, 0.1)], [(-0.4, -0.5, 0, 0.5), (0, 0.5, 0.4, -0.5)],
         [(0, -0.5, 0, 0.5), (-0.4, 0.1, 0.4, -0.2)], [(-0.4, 0.5, 0.35, 0.0), (0.35, 0.0, -0.4, -0.5)]]


def circle(H, R_top):
    """The binding circle: two raised rings, runes between them, three glyph stones."""
    z = H + 0.32
    G = [("add", Torus((0, 0, z), UP, 10.6, config.fdm_pick(0.42, 0.52)), 0.0), ("add", Torus((0, 0, z), UP, 7.9, config.fdm_pick(0.42, 0.52)), 0.0)]
    n = config.fdm_pick(15, 12)
    r = config.fdm_pick(0.3, 0.42)
    stones = [math.radians(a) for a in (-128, -14, 112)]
    for i in range(n):
        a = 2 * math.pi * i / n + 0.12
        if min(abs((a - b + math.pi) % (2 * math.pi) - math.pi) for b in stones) < 0.24:
            continue
        o = np.array([math.cos(a), math.sin(a), 0])
        tg = np.cross(UP, o)
        c = o * 9.25 + UP * (z + 0.02)
        for (x0, y0, x1, y1) in RUNES[i % len(RUNES)]:
            G.append(("add", Cone(c + tg * x0 * 1.5 + o * y0 * 1.6, c + tg * x1 * 1.5 + o * y1 * 1.6, r), 0.03))
    cut = []
    for i, a in enumerate(stones):
        o = np.array([math.cos(a), math.sin(a), 0])
        M = np.stack([np.cross(UP, o), -o, UP], 1) @ rot_matrix(-7, 0, (-6, 5, 9)[i])  # the glyph faces the middle or the viewer
        if o[1] > 0:
            M = np.stack([np.cross(UP, -o), o, UP], 1) @ rot_matrix(7, 0, 5)
        c = o * 9.3 + UP * (H + 1.75)
        G.append(("add", Box(c, (1.35, 0.55, 2.0), 0.22, M), 0.05))
        G.append(("add", Ellipsoid(c + M @ np.array([0, 0, 1.8]), (1.3, 0.55, 0.85), M), 0.1))
        G.append(("add", Box(c - UP * 1.6, (1.7, 0.95, 0.4), 0.15, M), 0.08))
        for sg in (-1, 1):
            f0 = c + M @ np.array([0, sg * 0.56, 0.35])
            for (x0, y0, x1, y1) in RUNES[2 * i + 1 if 2 * i + 1 < 6 else 0]:
                cut.append(("sub", Cone(f0 + M @ np.array([x0 * 1.5, 0, y0 * 2.0]), f0 + M @ np.array([x1 * 1.5, 0, y1 * 2.0]), config.fdm_pick(0.17, 0.25)), 0.03))
    g = field_from_ops(G + cut, config.vox(0.11), pad=0.6)
    X, Y, Z = g.grid()
    g.d = np.maximum(g.d, (H - 0.6) - np.broadcast_to(Z, g.d.shape)).astype(np.float32)
    g.d = np.maximum(g.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    return g.to_manifold()


def measure_height(m):
    """Point of the helm above the base top (plume and sword are higher)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/helmed_horror.py",
#  "items": [
#   {"id": "detail:helmed_horror", "name": "Helmed Horror", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 33.0, "preview": "dnd-minis/previews/detail/helmed_horror.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["construct"],
#     "environment": ["laboratory", "ruins"],
#     "features": ["flying", "helm", "magic effect", "runes"],
#     "gear": ["cape", "glyph stones", "heater shield"],
#     "pose": ["hovering, sword raised, shield up"],
#     "race": ["helmed horror"],
#     "role": ["guardian"],
#     "weapons": ["longsword"]}}
#  ]}
# ///
