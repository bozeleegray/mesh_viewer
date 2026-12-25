"""Stone Golem, Large, 50 mm base: a towering construct of carved, fitted stone blocks striding forward
through a ruined temple, the right fist raised high to smash down, the left arm swinging forward, its
blank mask-like face cut with glowing rune slots.

Body: every part is a bevelled block (`TBox`, a `Box` whose cross-section tapers along its length) laid
along the human kit's joints (`human.solve_pose`, scaled to Large) in a low, wide stance: a massive,
hunched chest block broad at the top with a raised upper back, a waist block, a hip block, upper arms and
thighs narrowing to the joints, forearms and shins widening to the fists and feet, ball joints showing
between them, flared pauldron blocks, broad slab feet. Fists: finger grooves (two broad ones on FDM), a
knuckle ledge, a finger root line and a thumb folded across. Head: a small square helm-like block sunk
low between the shoulders, a heavy brow ledge over two deep eye slots, a straight nose ridge, no mouth, a
helm rim and a notched crest ridge with front volutes. Carving: six deep rune glyphs across the chest
(`GLYPHS`, cut as square-section strokes), a raised rune band round the belt block carved front and sides,
runes down the forearms, block seams across the chest, wandering cracks, chips knocked out of the block
edges, strata lines and a mason's chisel texture, moss clumps in the crevices round the joints.

Base (flagstone): the temple floor with a large toppled, fluted column (flat-ended `Cyl`, a moulded base
and a jagged break), a standing broken drum, a fallen capital and rubble.

Engraved HP 178 (SRD 5.1 Stone Golem).

Conventions: millimetres, Z up, the golem faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.human import solve_pose

META = {"name": "Stone Golem", "diam": 50.0, "size": "L", "height": 50.0, "color": (150, 146, 136)}
TAGS = {"category": "monster", "race": "stone golem", "creature_type": "construct", "role": "brute",
        "weapons": ["slam"], "gear": [], "armor": "none",
        "features": ["stone blocks", "runes", "eye slots", "pauldrons"], "pose": "striding, fist raised"}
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


def _frame(a, b, up):
    a, b = np.asarray(a, float), np.asarray(b, float)
    ax = _n(b - a)
    u = np.asarray(up, float)
    u = u - ax * (u @ ax)
    if np.linalg.norm(u) < 1e-6:
        u = np.array([0, 1.0, 0]) - ax * ax[1]
    u = _n(u)
    return ax, u, np.cross(u, ax)


def _seg_box(a, b, w, d, up=(0, 0, 1), r=0.4, pad=0.0, t=0.0):
    """Bevelled block from a to b, half-width w (across), half-depth d (along `up` projected), tapering by
    t towards b (t < 0 narrows it)."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    ax, u, s = _frame(a, b, up)
    half = 0.5 * np.linalg.norm(b - a) + pad
    return TBox(0.5 * (a + b), np.array([w, d, half]), r, np.stack([s, u, ax], 1), t=(t, t))


# rune glyphs: strokes in a cell u in [-0.35, 0.35] (across), v in [-0.6, 0.6] (up)
GLYPHS = [[((0, -0.6), (0, 0.6)), ((0, 0.6), (0.32, 0.28)), ((0, 0.15), (0.32, -0.15))],
          [((-0.32, -0.6), (0, 0.6)), ((0, 0.6), (0.32, -0.6)), ((-0.16, -0.05), (0.16, -0.05))],
          [((0, -0.6), (0, 0.6)), ((-0.32, 0.32), (0.32, -0.32)), ((-0.32, -0.32), (0.32, 0.32))],
          [((-0.32, 0.6), (0.32, 0.6)), ((0.32, 0.6), (-0.32, -0.6)), ((-0.32, -0.6), (0.32, -0.6))],
          [((-0.3, -0.6), (-0.3, 0.6)), ((-0.3, 0.6), (0.3, 0.0)), ((0.3, 0.0), (-0.3, -0.6))],
          [((0, -0.6), (0, 0.6)), ((0, 0.6), (-0.32, 0.25)), ((0, 0.6), (0.32, 0.25))],
          [((-0.3, 0.6), (-0.3, -0.6)), ((0.3, 0.6), (0.3, -0.6)), ((-0.3, 0.1), (0.3, -0.25))]]


def build(seed=1788):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.15)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    pose = {"scale": 1.75, "pelvis": (0.0, 1.5, Z(20.8)), "pelvis_rot": (4, 0, 8), "chest_rot": (16, 0, 10),
            "head_rot": (-12, 0, -6), "span_mul": 1.16, "head_scale": 0.8,
            "ankle": {-1: (-5.6, 8.2, Z(2.3)), 1: (5.2, -6.0, Z(2.3))},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.25, -1.0, 0.0)},
            "knee_pole": {-1: (-0.35, -1.0, 0.0), 1: (0.35, -1.0, 0.0)},
            "hand": {-1: (-12.0, 2.0, Z(45.0)), 1: (10.5, -10.0, Z(21.0))},
            "elbow_pole": {-1: (-1.0, 0.4, -0.3), 1: (0.6, 0.6, -0.8)}}
    J = solve_pose(pose)
    s = J["s"]
    Rp, Rc = J["Rp"], J["Rc"]
    Pp = lambda q: J["pelvis"] + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    ops = [("add", TBox(Pc((0, 0.2, 0.5)), np.array([4.4, 2.7, 3.0]) * s, 0.6, Rc, t=(0.16, 0.12)), 0.0),  # chest block, broad at the top
           ("add", Box(Pc((0, 1.7, 1.7)), np.array([3.4, 1.5, 1.6]) * s, 0.6, Rc @ rot_matrix(-15, 0, 0)), 0.4),  # the hunched upper back
           ("add", TBox(Pc((0, 0.3, -2.7)), np.array([2.9, 2.0, 1.4]) * s, 0.5, Rc, t=(0.1, 0.05)), 0.3),  # waist block
           ("add", TBox(Pp((0, 0, 0.2)), np.array([3.3, 2.2, 1.5]) * s, 0.5, Rp, t=(-0.08, 0.0)), 0.3)]  # hip block
    for sx in (-1, 1):
        sh, el, wr, hd = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)], J[("hand", sx)]
        ops += [("add", TBox(sh + Rc @ np.array([sx * 0.5, 0, 0.9]) * s, np.array([2.0, 2.0, 1.25]) * s, 0.5, Rc, t=(0.1, 0.1)), 0.2),  # pauldron
                ("add", Sphere(sh, 1.45 * s), 0.3),
                ("add", _seg_box(sh, el, 1.25 * s, 1.3 * s, up=(0, -1, 0), r=0.35, t=-0.12), 0.15),
                ("add", Sphere(el, 1.05 * s), 0.2),
                ("add", _seg_box(el, wr, 1.3 * s, 1.2 * s, up=(0, -1, 0), r=0.35, pad=0.3, t=0.14), 0.15)]
        hp, kn, an = J[("hip", sx)], J[("knee", sx)], J[("ankle", sx)]
        tf = J[("toe", sx)]
        ops += [("add", _seg_box(hp, kn, 2.05 * s, 2.0 * s, up=(0, -1, 0), r=0.4, t=-0.12), 0.2),
                ("add", Sphere(kn, 1.5 * s), 0.2),
                ("add", _seg_box(kn, an, 1.8 * s, 1.8 * s, up=(0, -1, 0), r=0.4, pad=0.3, t=0.12), 0.15),
                ("add", TBox(np.array([an[0], an[1], Z(1.05)]) + tf * 1.5, np.array([1.95, 3.25, 1.2]), 0.45,
                             rot_matrix(0, 0, math.degrees(math.atan2(tf[0], -tf[1]))), t=(-0.08, -0.04)), 0.3)]  # slab foot
    # head: a small square block sunk low between the hunched shoulders
    hc = J["head"] + Rc @ np.array([0, -0.1, -1.9])
    Rh = J["Rh"]
    ops.append(("add", Box(hc, np.array([1.8, 1.9, 2.0]) * s * 0.8, 0.45, Rh), 0.3))
    ops.append(("add", Cone(Pc((0, 0.3, 3.2)), hc - Rh @ np.array([0, 0, 1.0]), 1.6 * s, 1.4 * s), 0.4))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(56.0)), h)
    f.apply_ops(ops)
    hw, dep = config.fdm_pick(0.17, 0.24), config.fdm_pick(0.45, 0.32)

    def carve(tp, nw, vw, g, sc_):
        """Cut glyph g at surface point tp: nw the outward normal, vw the glyph's up, sc_ mm per cell unit."""
        nw = _n(nw)
        vw = _n(vw - nw * (vw @ nw))
        uw = np.cross(vw, nw)
        for (u0, v0), (u1, v1) in g:
            p0, p1 = tp + (uw * u0 + vw * v0) * sc_, tp + (uw * u1 + vw * v1) * sc_
            ex = _n(p1 - p0)
            Rg = np.stack([ex, nw, np.cross(ex, nw)], 1)
            f.sub(Box(0.5 * (p0 + p1), np.array([0.5 * np.linalg.norm(p1 - p0) + hw, dep, hw]), 0.0, Rg), k=0.02)

    # ---- fists: finger grooves and a knuckle ledge on the face towards the viewer, a thumb across the side
    view = np.array([0, -1.0, 0.35])
    for sx in (-1, 1):
        wr, hd = J[("wrist", sx)], J[("hand", sx)]
        a_, b_ = wr - (hd - wr) * 0.1, hd + (hd - wr) * 0.7
        ax, u, sv = _frame(a_, b_, (0, -1, 0))
        w_, d_ = 1.2 * s, 1.0 * s
        half = 0.5 * np.linalg.norm(b_ - a_)
        C = 0.5 * (a_ + b_)
        f.add(Box(C, np.array([w_, d_, half]), 0.4, np.stack([sv, u, ax], 1)), k=0.2)  # the fist block
        cand = [(u, d_, sv, w_), (-u, d_, sv, w_), (sv, w_, u, d_), (-sv, w_, u, d_)]
        nf, ef, lf, el_ = max(cand, key=lambda c_: c_[0] @ view)
        Rf = np.stack([lf, nf, ax], 1)
        f.add(Box(C + ax * (half - 0.3 * s) + nf * (ef - 0.1), np.array([el_ * 1.02, 0.3 * s, 0.32 * s]), 0.15, Rf), k=0.06)  # knuckle ledge
        for o in config.fdm_pick((-0.5, 0.0, 0.5), (-0.34, 0.34)):  # grooves part the curled fingers (FDM: three broad ones)
            f.sub(Box(C + lf * (o * el_) + nf * ef + ax * (half * 0.35), np.array([hw, dep, half * 0.65]), 0.0, Rf), k=0.02)
            if not config.FDM:  # and run on round the end
                f.sub(Box(C + lf * (o * el_) + ax * half, np.array([hw, ef * 1.05, dep]), 0.0, Rf), k=0.02)
        f.sub(Box(C + nf * ef - ax * (half * 0.35), np.array([el_ * 1.05, dep, hw]), 0.0, Rf), k=0.02)  # the fingers' root line
        f.add(Box(C + lf * (el_ + 0.1) - ax * (half * 0.15) + nf * (ef * 0.35), np.array([0.35 * s, 0.4 * s, half * 0.5]), 0.2,
                  np.stack([lf, nf, _n(ax + nf * 0.35)], 1)), k=0.1)  # the thumb, folded across
    Ph = lambda q: hc + Rh @ (np.asarray(q, float) * s * 0.8)  # noqa: E731
    f.add(Box(Ph((0, -1.95, 0.75)), np.array([1.9, 0.35, 0.3]) * s * 0.8, 0.15, Rh), k=0.1)  # brow ledge
    for sx in (-1, 1):
        f.sub(Box(Ph((sx * 0.75, -2.0, 0.15)), np.array([0.45, 0.6, 0.18]) * s * 0.8, 0.05, Rh), k=0.04)  # eye slot
    f.add(Box(Ph((0, -1.95, -0.35)), np.array([0.25, 0.3, 0.75]) * s * 0.8, 0.12, Rh), k=0.12)  # nose ridge
    # ---- the helm: a rim round the head block and a carved crest ridge front to back
    f.add(Box(Ph((0, 0, 1.3)), np.array([2.0, 2.1, 0.24]) * s * 0.8, 0.1, Rh), k=0.05)
    f.add(Box(Ph((0, 0.3, 2.2)), np.array([config.fdm_pick(0.34, 0.46), 1.8, 0.55]) * s * 0.8, 0.14, Rh), k=0.12)
    for yy in (-0.9, 0.0, 0.9):
        f.sub(Box(Ph((0, yy, 2.75)), np.array([0.5, 0.14, 0.24]) * s * 0.8, 0.0, Rh), k=0.02)
    for sx in (-1, 1):
        f.add(Box(Ph((sx * 0.55, -1.85, 1.9)), np.array([config.fdm_pick(0.2, 0.38), config.fdm_pick(0.2, 0.38), 0.42]) * s * 0.8, 0.1, Rh @ rot_matrix(0, sx * 30, 0)), k=0.08)  # the crest's front volutes
    # ---- block seams; deep legible runes across the chest, on a band round the belt block, down the forearms
    fw = Rc @ np.array([0, -1.0, 0])
    for z in (1.0, -0.6):
        tp = f.surface_point(Pc((0, 0, z)), fw, t_max=12.0)
        if tp is not None:
            f.sub(Box(tp, np.array([4.4 * s, 0.25, 0.1]), 0.0, Rc), k=0.03)
    tp = f.surface_point(Pc((0, 0, 0.2)), fw, t_max=12.0)
    if tp is not None:
        f.sub(Box(tp, np.array([0.1, 0.25, 1.6 * s]), 0.0, Rc), k=0.03)
    up_c = Rc @ np.array([0, 0, 1.0])
    for j in range(6):
        tp = f.surface_point(Pc((-2.75 + 1.1 * j, 0, 2.3)), fw, t_max=12.0)
        if tp is not None:
            carve(tp, fw, up_c, GLYPHS[j % len(GLYPHS)], 0.85 * s)
    f.add(TBox(Pc((0, 0.3, -2.7)), np.array([3.1, 2.2, 0.55]) * s, 0.2, Rc, t=(0.04, 0.02)), k=0.05)  # the rune band
    gi = 0
    for nrm, uax, offs in (((0, -1, 0), (1, 0, 0), (-2.2, -1.1, 0.0, 1.1, 2.2)), ((1, 0, 0), (0, 1, 0), (-0.8, 0.8)),
                           ((-1, 0, 0), (0, 1, 0), (-0.8, 0.8))):
        nw = Rc @ np.array(nrm, float)
        for o in offs:
            q = np.array([0.0, 0.3, -2.7]) + np.array(uax, float) * o
            tp = f.surface_point(Pc(q), nw, t_max=12.0)
            if tp is not None:
                carve(tp, nw, up_c, GLYPHS[gi % len(GLYPHS)], config.fdm_pick(0.42, 0.55) * s)
            gi += 1
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(wr - el)
        out = _n(np.cross(ax, (0, 0, 1)) * sx)
        for j in range(3):
            q = el + (wr - el) * (0.3 + 0.22 * j)
            tp = f.surface_point(q, out, t_max=5.0)
            if tp is not None:
                carve(tp, out, ax, GLYPHS[(j + 3 * (sx > 0)) % len(GLYPHS)], config.fdm_pick(0.5, 0.6) * s)
    # ---- cracks wandering over the chest, hip and thighs; chips knocked out of the block edges
    cr = config.fdm_pick(0.14, 0.25)
    sources = [J["chest"]] * 3 + [J["pelvis"]] + [0.5 * (J[("hip", sx)] + J[("knee", sx)]) for sx in (-1, 1)]
    for o in sources:
        d0 = _n(rng.normal(size=3) * np.array([1, 0.4, 1]) + np.array([0, -1.2, 0]))
        d1 = _n(rng.normal(size=3)) * 0.35
        prev = None
        for t_ in np.linspace(0, 1, 7):
            d = _n(d0 + d1 * t_ + rng.normal(size=3) * 0.05)
            tp = f.surface_point(o, d, t_max=12.0)
            if tp is not None and prev is not None and np.linalg.norm(tp - prev) < 2.5:
                f.sub(Cone(prev, tp, cr, cr * 0.6), k=0.02)
            prev = tp
    for _ in range(12):
        o = [J["chest"], J["pelvis"]][rng.integers(2)]
        d = _n(rng.normal(size=3))
        tp = f.surface_point(o, d, t_max=12.0)
        if tp is not None and tp[2] > Z(3.0):
            f.sub(Sphere(tp + d * 0.35, rng.uniform(0.4, 0.6)), k=0.08)
    # ---- moss in the crevices round the ball joints and the neck
    nm = Noise3(0.35, seed + 3)
    joints = [J[(k_, sx)] for k_ in ("sh", "elbow", "knee") for sx in (-1, 1)] + [hc - Rh @ np.array([0, 0, 1.6])]
    for jc in joints:
        for _ in range(4):
            d = _n(rng.normal(size=3))
            tp = f.surface_point(jc, d, t_max=4.5)
            if tp is not None and tp[2] > Z(3.0):
                r_ = rng.uniform(0.5, 0.75)
                f.add(Displace(Sphere(tp, r_), lambda X, Y, Z_, r_=r_: 0.35 * r_ * nm(X, Y, Z_), 0.35 * r_), k=0.15)
    # ---- surface: mason's chisel texture and strata lines running through the stone
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.5
    n1 = Noise3(0.5, seed)
    n2 = Noise3(3.0, seed + 1)
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    strata = np.clip((np.cos(2 * math.pi * (Zb + 0.6 * n2(Xb, Yb, Zb) + 0.08 * Xb) / 2.3) - 0.88) / 0.12, 0.0, 1.0)
    fade = np.clip((Zb - Z(0.4)) / 0.6, 0.0, 1.0)  # no texture where the feet meet the floor
    f.d[band] = (f.d[band] + fade * (0.04 * n1(Xb, Yb, Zb) + config.fdm_pick(0.08, 0.11) * strata)).astype(np.float32)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(hc, (0, 0, 1), t_max=6.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- ruined temple floor: a large toppled column, a standing broken drum, a fallen capital, rubble
    cc = np.array([-13.5, -9.5, Z(2.8)])
    ca = _n(np.array([1.0, -0.35, 0.0]))
    gops = [("add", Cyl(cc - ca * 4.5, cc + ca * 3.5, 3.0, 3.0), 0.0)]
    u = _n(np.cross(ca, (0, 0, 1)))
    v = np.cross(ca, u)
    nfl = config.fdm_pick(14, 10)
    for j in range(nfl):
        a = 2 * math.pi * j / nfl
        o = (u * math.cos(a) + v * math.sin(a)) * config.fdm_pick(3.05, 3.2)
        gops.append(("sub", Cone(cc - ca * 4.1 + o, cc + ca * 3.1 + o, config.fdm_pick(0.38, 0.42)), 0.05))  # flutes
    gops.append(("sub", Ellipsoid(cc + ca * 4.1, (2.2, 3.4, 3.4), rot_matrix(0, 0, 20)), 0.3))  # broken end
    for o_ in ((0, 1.6, 1.2), (0, -1.2, -0.4), (0, 0.4, -1.9)):
        gops.append(("sub", Sphere(cc + ca * 2.6 + u * o_[1] + v * o_[2], 1.1), 0.2))  # jagged bites out of the break
    gops.append(("add", Cyl(cc - ca * 4.9, cc - ca * 4.3, 3.3, 3.3), 0.1))  # its base moulding
    dc = np.array([14.0, 8.0, H])
    gops.append(("add", Cyl(dc + np.array([0, 0, -0.2]), dc + np.array([0, 0, 3.4]), 2.7, 2.6), 0.0))  # a standing drum
    nfl = config.fdm_pick(12, 9)
    for j in range(nfl):
        a = 2 * math.pi * j / nfl
        o = np.array([math.cos(a), math.sin(a), 0]) * config.fdm_pick(2.72, 2.85)
        gops.append(("sub", Cone(dc + o + np.array([0, 0, 0.3]), dc + o + np.array([0, 0, 3.6]), config.fdm_pick(0.34, 0.4)), 0.05))
    gops.append(("sub", Box(dc + np.array([0.6, 0.0, 4.4]), np.array([4.0, 4.0, 1.2]), 0.0, rot_matrix(14, -18, 0)), 0.2))  # broken top
    kc = np.array([-6.5, -15.5, Z(0.9)])
    gops += [("add", Box(kc, np.array([2.2, 2.2, 0.85]), 0.2, rot_matrix(0, 0, 15)), 0.0),  # a fallen capital's abacus
             ("add", Cyl(kc + np.array([0, 0, 0.7]), kc + np.array([0, 0, 1.5]), 1.9, 1.5), 0.1)]  # its echinus
    keep_out = [cc[:2], (cc - ca * 3.5)[:2], dc[:2], kc[:2], J[("ankle", -1)][:2], J[("ankle", 1)][:2]]
    n_ = 0
    while n_ < 18:
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(10.0, 21.5)
        q = np.array([r * math.cos(a), r * math.sin(a)])
        if min(np.linalg.norm(q - np.asarray(k_)) for k_ in keep_out) < 4.0:
            continue
        n_ += 1
        sz = rng.uniform(0.6, 1.4)
        gops.append(("add", Box(np.array([q[0], q[1], Z(0.45 * sz)]), np.array([1.0, 0.8, 0.6]) * sz, 0.25,
                                rot_matrix(rng.uniform(-20, 20), rng.uniform(-20, 20), rng.uniform(0, 90))), 0.1))
    ground = field_from_ops(gops, config.vox(0.12), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head block above the base top (raised fist excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/stone_golem.py",
#  "items": [
#   {"id": "detail:stone_golem", "name": "Stone Golem", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/stone_golem.jpg", "hp": 178, "armor_class": 17, "challenge": 10.0, "stat_block": "Stone Golem (SRD 5.1)", "engraved": "HP 178",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "damage": ["bludgeoning"],
#     "environment": ["any"],
#     "features": ["eye slots", "pauldrons", "runes", "stone blocks"],
#     "immunity": ["bludgeoning", "piercing", "poison", "psychic", "slashing"],
#     "pose": ["striding, fist raised"],
#     "race": ["stone golem"],
#     "role": ["brute"],
#     "weapons": ["slam"]}}
#  ]}
# ///
