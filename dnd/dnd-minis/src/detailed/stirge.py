"""Stirge, Tiny, 25 mm base: a blood-drinking bat-mosquito perched on a boulder, feeding from a puddle.

A hunched, shaggy thorax (overlapping fur tufts over a fine streaked bristle texture) hangs between six thin,
jointed insect legs, each podomere a swept, laterally compressed section pinched at its joint (no ball knees):
the femur rises to a high knee, the tibia drops to a pair of spurs and two short tarsomeres, and two curved,
tapering claws bite into a lumpy boulder. Behind it an engorged abdomen curves up and back as one smooth swept
body (_Belly) that swells through the middle and tapers to a short drooping tip, its eight tergites
overlapping as low shingled steps that fade out under the belly. Two leathery bat wings are raised in a V:
humerus and forearm as one seamless bone swelling into the elbow and wrist, a curved thumb hook and four
slender finger bones tapering to points, standing proud of a billowed membrane whose trailing edge is deeply
scalloped and hemmed with a rolled rim that thins toward the bone tips; the inner panel runs back to the
abdomen. The small head is thrust forward and down: two large bulging compound eyes covered in faceted
ommatidia, pointed bat ears, and a seamless proboscis with faint annuli along the sheath, tapering from a
collared base to a fine, gently curved needle reaching into a puddle on the rocky base. Pebbles and a gnawed
bone lie on the ground.

Conventions: millimetres, Z up, the stirge faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Noise3, OpList, Sphere, rot_matrix
from detailed.imp import _Limb
from detailed.kobold import catmull
from detailed.membrane import Slab, bezier, polyline
from detailed.undead import Tube

META = {"name": "Stirge", "diam": 25.0, "size": "S", "height": 21.0, "color": (150, 104, 96)}
TAGS = {"category": "monster", "race": "stirge", "creature_type": "beast", "role": "monster",
        "weapons": [], "gear": ["boulder", "puddle", "bone"], "armor": "none", "features": ["fur", "wings", "claws",
        "many legs", "proboscis", "hunched"], "pose": "perched"}


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _rf(r):
    return config.r_feature(r)


def _tube(ops, pts, r0, r1, k=0.06, disp=None, amp=0.0):
    n = len(pts)
    for i in range(n - 1):
        ra = r0 + (r1 - r0) * i / (n - 1)
        rb = r0 + (r1 - r0) * (i + 1) / (n - 1)
        p = Cone(pts[i], pts[i + 1], ra, rb)
        ops.add(Displace(p, disp, amp) if disp is not None else p, k)


def _grad(f, p):
    """Outward unit normal of the field at p (central differences)."""
    e = f.h
    s = f.sample(np.concatenate([[p + d, p - d] for d in np.eye(3) * e]))
    g = s[0::2] - s[1::2]
    n = np.linalg.norm(g)
    return g / n if n > 1e-9 else None


def _fib(n):
    """n roughly uniform unit directions (Fibonacci sphere)."""
    i = np.arange(n) + 0.5
    phi = np.arccos(1 - 2 * i / n)
    th = math.pi * (1 + 5 ** 0.5) * i
    return np.stack([np.cos(th) * np.sin(phi), np.sin(th) * np.sin(phi), np.cos(phi)], 1)


# ------------------------------------------------------------------ abdomen
class _Belly(Func):
    """Soft abdomen swept along the dense centre line P: an ellipse of radius r(s) (flattened by `flat`)
    whose radius rises a little toward the rear edge of each of the segments ending at arc lengths
    `edges`, then drops back over a short ramp, so each tergite overlaps the next as a low step that
    fades under the belly (`belly_fade`). The hard union of the segment pieces: one smooth surface."""

    def __init__(self, P, rs, edges, step=0.05, ramp=0.22, flat=0.9, belly_fade=0.45):
        self.P, self.r = np.asarray(P, float), np.asarray(rs, float)
        seg = np.linalg.norm(np.diff(self.P, axis=0), axis=1)
        self.s = np.concatenate([[0.0], np.cumsum(seg)])
        self.edges = np.asarray(edges, float)
        self.step, self.ramp, self.flat, self.bf = step, ramp, flat, belly_fade
        m = float(self.r.max()) * (1 + step) + 0.2
        super().__init__(self._d, self.P.min(0) - m, self.P.max(0) + m)

    def _plates(self, sv):
        """Shingle factor in [0, 1]: rises across each segment, falls over `ramp` behind its rear edge."""
        e = self.edges
        j = np.searchsorted(e, sv)
        jp = np.clip(j - 1, 0, len(e) - 1)
        jn = np.clip(j, 0, len(e) - 1)
        prev = np.where(j > 0, e[jp], 0.0)
        nxt = e[jn]
        span = np.maximum(nxt - prev, 1e-6)
        rise = np.clip((sv - prev - self.ramp) / np.maximum(span - self.ramp, 1e-6), 0.0, 1.0)
        # the previous plate's rim rolls down over `ramp` (a smooth step, not a voxel-sharp ledge)
        drop = np.where(j > 0, np.clip(1.0 - (sv - prev) / self.ramp, 0.0, 1.0), 0.0)
        drop = drop * drop * (3 - 2 * drop)
        f = np.maximum(np.where(sv > e[-1], 0.0, rise ** 1.5), drop)
        return f

    def _d(self, X, Y, Z):
        # smooth body first (full round caps, no seam between pieces); the arc length and dorsal weight of
        # the nearest piece then raise each tergite toward its rear edge
        d = sv_best = dors_best = r_best = None
        up = np.array([0, 0, 1.0])
        for i in range(len(self.P) - 1):
            a, b = self.P[i], self.P[i + 1]
            ba = b - a
            L = float(np.linalg.norm(ba)) + 1e-12
            e = ba / L
            u = up - e * (up @ e)
            u = u / np.linalg.norm(u)
            sd = np.cross(e, u)
            px, py, pz = X - a[0], Y - a[1], Z - a[2]
            t0 = (px * e[0] + py * e[1] + pz * e[2])
            t = np.clip(t0, 0.0, L)
            ao = t0 - t
            r = self.r[i] + (self.r[i + 1] - self.r[i]) * (t / L)
            uu = px * sd[0] + py * sd[1] + pz * sd[2]
            vv = px * u[0] + py * u[1] + pz * u[2]
            hh = r * self.flat
            de = (np.sqrt((uu / r) ** 2 + (vv / hh) ** 2 + (ao / r) ** 2) - 1.0) * hh
            sv = self.s[i] + t0                    # unclamped: continuous across the piece caps
            dors = np.clip(0.5 + vv / (r * 1.6) + self.bf, 0.0, 1.0)
            if d is None:
                d, sv_best, dors_best, r_best = de, sv, dors, r
            else:
                m = de < d
                d = np.where(m, de, d)
                sv_best = np.where(m, sv, sv_best)
                dors_best = np.where(m, dors, dors_best)
                r_best = np.where(m, r, r_best)
        return d - self.step * r_best * self.flat * self._plates(sv_best) * dors_best


def _tube_ops(pts, rs, k=0.05):
    """Seamless tube (one primitive) through pts with per-point radii."""
    return ("add", Tube(np.asarray(pts, float), list(rs)), k)


# ------------------------------------------------------------------ wing membrane (local copy, with a hem)
def _membrane(A, B, t, nu=10, nv=5, scallop=0.0, sag=0.0, hint=(0, 0, 1), closed=False, k=0.04, hem=None):
    """Slab ops for the panel between edge curves A and B (both start at the same point).
    scallop: inward depth of the free edge u = 1 (fraction of u) between the two edges; the scallop is
    cusped at the edges and round in the middle. sag: billow (mm) along the panel normal toward `hint`,
    peaking toward the middle of the panel. hem: radius of a rolled rim along the free edge (or None)."""
    n = np.cross(A(0.6) - A(0.0), B(0.6) - A(0.0))
    n = _n(n) if np.linalg.norm(n) > 1e-9 else np.array([0, 0, 1.0])
    if n @ np.asarray(hint, float) < 0:
        n = -n
    Q = np.zeros((nu + 1, nv + 1, 3))
    for j in range(nv + 1):
        v = j / nv
        umax = 1.0 - scallop * math.sin(math.pi * v) ** 0.7
        for i in range(nu + 1):
            u = umax * i / nu
            prof = math.sin(math.pi * u) if closed else math.sin(0.5 * math.pi * min(1.0, u * 1.25))
            Q[i, j] = (1 - v) * A(u) + v * B(u) + n * sag * math.sin(math.pi * v) * prof
    ops = []
    for i in range(nu):
        for j in range(nv):
            for tri in ((Q[i, j], Q[i + 1, j], Q[i + 1, j + 1]), (Q[i, j], Q[i + 1, j + 1], Q[i, j + 1])):
                if np.linalg.norm(np.cross(tri[1] - tri[0], tri[2] - tri[0])) > 1e-4:
                    ops.append(("add", Slab(*tri, t), k))
    if hem is not None and not closed:
        # rolled rim, thinning toward the bone tips so it does not end in a knob there
        ops.append(_tube_ops(Q[nu, :], [_rf(hem * 0.62) + (hem - _rf(hem * 0.62)) * math.sin(math.pi * j / nv) ** 0.6
                                        for j in range(nv + 1)], 0.05))
    return ops


def _wing(sx, H, ab_anchor):
    """One wing (sx = +1 left, -1 right). Returns (bone ops, membrane ops)."""
    rh = config.r_haft
    z = lambda x, y, zz: np.array([sx * x, y, H + zz])  # noqa: E731
    sh, el, wr = z(1.2, 0.2, 12.3), z(4.0, 1.9, 15.0), z(6.2, 0.7, 17.7)
    tips = [z(8.2, -2.0, 21.2), z(10.4, 0.2, 19.9), z(10.7, 3.0, 17.0), z(8.6, 5.4, 13.9)]
    bends = [np.array([sx * 0.1, 0.35, 0.25]), np.array([sx * 0.2, 0.45, 0.1]),
             np.array([sx * 0.1, 0.45, -0.1]), np.array([sx * 0.0, 0.35, -0.25])]
    digits = [bezier(wr, (wr + tp) / 2 + bd, tp) for tp, bd in zip(tips, bends)]
    t_mem = config.fdm_pick(0.72, 1.1)
    hem = config.fdm_pick(0.38, 0.6)
    hint = (0, 1.0, 0.25)
    bones, mem = [], []
    # humerus and forearm: one seamless tapering bone each, swelling gently into the elbow and wrist
    # joints instead of ball knuckles
    arm_pts = catmull([sh, 0.5 * (sh + el) + np.array([0, 0, 0.15]), el, 0.5 * (el + wr) + np.array([0, 0.1, 0.1]), wr], 6)
    na = len(arm_pts)
    r_sh, r_el, r_wr = 0.7, rh(0.5), rh(0.47)
    ars = []
    for j in range(na):
        u = j / (na - 1)
        base = r_sh + (r_el - r_sh) * (u / 0.5) if u < 0.5 else r_el + (r_wr - r_el) * ((u - 0.5) / 0.5)
        knob = 0.1 * math.exp(-((u - 0.5) / 0.06) ** 2) + 0.12 * math.exp(-((u - 1.0) / 0.06) ** 2)
        mid = -0.06 * (math.sin(math.pi * u / 0.5) if u < 0.5 else math.sin(math.pi * (u - 0.5) / 0.5))
        ars.append(base + knob + config.fdm_pick(mid, 0.0))
    bones.append(_tube_ops(arm_pts, ars, 0.25))
    # hooked thumb claw: one curved, tapering hook
    th = wr + np.array([sx * 0.2, -0.9, 0.7])
    th2 = th + np.array([sx * 0.1, -0.5, 0.2])
    th3 = th2 + np.array([sx * 0.05, -0.3, -0.4])
    tq = catmull([wr, th, th2, th3], 5)
    nt = len(tq)
    bones.append(_tube_ops(tq, [0.42 + (config.fdm_pick(0.15, 0.5) - 0.42) * (j / (nt - 1)) ** 1.3 for j in range(nt)], 0.08))
    # finger bones: long, slender, tapering to a fine point, with a faint swelling at the first joint
    for i, dg in enumerate(digits):
        us = np.linspace(0, 1, 25)
        pts = [dg(u) for u in us] + [dg(1.0) + _n(dg(1.0) - dg(0.96)) * 0.45]
        r0 = config.fdm_pick(0.5 - 0.03 * i, 0.68)
        r1 = config.fdm_pick(0.33, 0.55)
        rs = [r0 + (r1 - r0) * u ** 0.8 + config.fdm_pick(0.05, 0.0) * math.exp(-((u - 0.33) / 0.05) ** 2) for u in us]
        rs.append(config.fdm_pick(0.22, 0.5))
        bones.append(_tube_ops(pts, rs, 0.06))
    # propatagium (shoulder to wrist, leading edge)
    mem += _membrane(polyline([sh, wr]), polyline([sh, el, wr]), t_mem, nu=6, nv=3, sag=0.2, hint=hint, closed=True)
    # hand panels between the fingers: billowed, deeply scalloped trailing edges
    for a, b in zip(digits[:-1], digits[1:]):
        mem += _membrane(a, b, t_mem, nu=14, nv=8, scallop=0.36, sag=0.85, hint=hint, hem=hem)
    # plagiopatagium: arm + last finger to the flank and abdomen
    flank = z(1.7, 1.8, 11.9)
    arm = [sh, el, wr] + [digits[-1](u) for u in np.linspace(0.1, 1.0, 6)]
    mem += _membrane(polyline(arm), polyline([sh, flank, ab_anchor(sx)]), t_mem,
                     nu=16, nv=8, scallop=0.26, sag=0.95, hint=hint, hem=hem)
    return bones, mem


def build(seed=73):
    rng = np.random.default_rng(seed)
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.085)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 22.5), h)
    n1 = Noise3(0.45, seed + 1)
    n2 = Noise3(1.6, seed + 2)
    n3 = Noise3(0.22, seed + 3)
    n4 = Noise3(0.2, seed + 4)

    def rock(X, Y, Z):
        return 0.35 * n2(X, Y, Z) + 0.08 * n1(X, Y, Z)

    def skin(X, Y, Z):
        return 0.03 * n3(X, Y, Z)

    # --------------------------------------------------------------- boulder
    ops = OpList()
    ops.add(Displace(Ellipsoid((0.4, 1.6, H + 1.8), (6.2, 5.4, 4.8), rot_matrix(0, 0, 18)), rock, 0.4), 0.0)
    ops.add(Displace(Ellipsoid((-2.2, 3.4, H + 3.6), (3.6, 3.0, 3.4), rot_matrix(8, -12, 0)), rock, 0.4), 0.8)
    ops.add(Displace(Ellipsoid((3.6, -1.6, H + 0.9), (2.6, 2.2, 1.9), rot_matrix(0, 0, 40)), rock, 0.3), 0.6)
    f.apply_ops(ops.ops)
    # a crack on the boulder
    ops = OpList()
    crack = [np.array(p) for p in ((-4.6, -1.2, H + 4.6), (-2.8, -2.6, H + 5.2), (-1.0, -3.2, H + 4.6), (0.6, -3.6, H + 3.2))]
    crack = [f.surface_point(np.array([p[0] * 0.3, 1.6 + (p[1] - 1.6) * 0.3, H + 2.5]), _n(p - np.array([p[0] * 0.3, 1.6 + (p[1] - 1.6) * 0.3, H + 2.5])), 8.0)
             for p in crack]
    crack = [p for p in crack if p is not None]
    if len(crack) >= 3:
        for p0, p1 in zip(crack[:-1], crack[1:]):
            ops.sub(Cone(p0, p1, config.fdm_pick(0.18, 0.3)), 0.05)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- hunched thorax, neck, head
    thorax = np.array([0.0, 0.4, H + 10.8])
    hump = thorax + np.array([0.0, 0.7, 1.0])
    hc = np.array([0.0, -2.1, H + 10.3])
    hdir = _n(np.array([0.0, -1.0, -0.45]))
    hu = _n(np.array([0, 0, 1.0]) - hdir * hdir[2])
    hs = np.cross(hu, hdir)
    Rh = np.stack([hs, hu, hdir], 1)

    ops = OpList()
    ops.add(Displace(Ellipsoid(thorax, (1.9, 2.1, 1.75)), skin, 0.03), 0.0)
    ops.add(Ellipsoid(hump, (1.6, 1.7, 1.25), rot_matrix(-20, 0, 0)), 0.7)                     # dorsal hump
    ops.add(Ellipsoid(thorax + (0, -1.2, 0.3), (1.35, 1.1, 1.2)), 0.5)                         # pronotum / shoulders
    ops.add(Ellipsoid(hc, (1.25, 1.3, 1.2), Rh), 0.0)
    ops.add(Ellipsoid(0.5 * (hc + thorax) + (0, 0.1, 0.0), (0.95, 1.0, 0.9)), 0.5)            # neck
    f.apply_ops(ops.ops)

    # fur: rows of flat, pointed locks combed back over the thorax and neck, each row overlapping the next
    ops = OpList()
    fur_c = thorax + np.array([0, 0.1, 0.3])
    lw, lt = config.fdm_pick(0.4, 0.6), config.fdm_pick(0.31, 0.5)
    L_lock = config.fdm_pick(1.5, 1.7)
    step = config.fdm_pick(0.3, 0.42)
    for ri, yy in enumerate(np.arange(-1.7, 2.05, config.fdm_pick(0.55, 0.75))):
        org = np.array([0.0, thorax[1] + yy, thorax[2] + 0.2])
        th_max = 2.05 if yy > -1.0 else 1.75
        for th in np.arange(-th_max + (ri % 2) * step / 2, th_max, step):
            d = np.array([math.sin(th), 0.0, math.cos(th)])
            p = f.surface_point(org, d, 4.0)
            if p is None:
                continue
            nrm = _grad(f, p)
            if nrm is None:
                continue
            flow = np.array([0.0, 1.0, -0.35 * abs(math.sin(th))]) + rng.normal(0, 0.12, 3)
            tng = flow - nrm * (flow @ nrm)
            if np.linalg.norm(tng) < 1e-3:
                continue
            tng = _n(tng)
            L = L_lock * rng.uniform(0.85, 1.15)
            bi = _n(np.cross(nrm, tng))
            lift = _n(tng + nrm * 0.22)
            nn = _n(np.cross(lift, bi))
            Rl = np.stack([bi, nn, lift], 1)
            ops.add(Ellipsoid(p + lift * L * 0.4 - nrm * 0.05, (lw, lt, L * 0.5), Rl), 0.06)
            ops.add(Cone(p + lift * L * 0.6, p + lift * L * 0.95 - nrm * 0.05, lt * 0.95, _rf(0.15)), 0.04)
    f.apply_ops(ops.ops)

    # fine bristle texture: streaks combed along the fur, faded out away from the thorax
    lo = fur_c - 4.2
    hi = fur_c + 4.2
    w = f._window(lo, hi)
    if w is not None:
        i0, i1 = w
        sl = tuple(slice(a, b) for a, b in zip(i0, i1))
        X, Y, Z = f.grid(i0, i1)
        r = np.sqrt((X - fur_c[0]) ** 2 + ((Y - fur_c[1]) / 1.1) ** 2 + (Z - fur_c[2]) ** 2)
        wt = np.clip((4.0 - r) / 1.0, 0.0, 1.0)
        amp = config.fdm_pick(0.07, 0.1)
        streak = n4(X * 1.0, Y * 0.28 + Z * 0.12, Z * 0.8)
        f.d[sl] = (f.d[sl] + amp * wt * streak).astype(np.float32)

    # --------------------------------------------------------------- engorged, segmented abdomen
    ab_pts = [thorax + np.array([0, 1.6, 0.35]), np.array([0, 3.3, H + 11.6]), np.array([0, 5.3, H + 12.7]),
              np.array([0, 7.0, H + 13.3]), np.array([0, 8.2, H + 13.2])]
    P = polyline(catmull(ab_pts, 8))
    # dense centre line from the waist to the base of the tip, a radius profile that swells smoothly
    # (engorged) and tapers to the tip, and eight segments whose tergites overlap as low steps
    sp = np.array([P(u) for u in np.linspace(0.0, 0.93, 48)])
    seg_len = np.linalg.norm(np.diff(sp, axis=0), axis=1)
    sl = np.concatenate([[0.0], np.cumsum(seg_len)])
    Lb = sl[-1]
    x = sl / Lb
    rs = np.interp(x, [0.0, 0.1, 0.3, 0.55, 0.75, 0.9, 1.0], [1.1, 1.4, 2.15, 2.55, 2.35, 1.6, 0.85])
    edges = Lb * np.array([0.13, 0.25, 0.37, 0.49, 0.61, 0.72, 0.82, 0.91])
    ops = OpList()
    ops.add(Displace(_Belly(sp, rs, edges, step=config.fdm_pick(0.09, 0.1), ramp=0.16), skin, 0.03), 0.3)
    rear = []
    for e in edges:
        j = int(np.searchsorted(sl, e))
        rear.append((sp[min(j, len(sp) - 1)], float(rs[min(j, len(rs) - 1)])))
    # short pointed tip (cerci), drooping slightly: one seamless taper out of the last segment
    t0 = sp[-1]
    tax = _n(sp[-1] - sp[-4])
    t1 = t0 + tax * 0.8
    t2 = t1 + _n(tax + np.array([0, 0, -0.4])) * 1.0
    tq = catmull([sp[-3], t0, t1, t2], 5)
    nq = len(tq)
    r_end = float(rs[-3])
    ops.add(Tube(tq, [r_end + (_rf(0.12) - r_end) * (j / (nq - 1)) ** 0.9 for j in range(nq)]), 0.2)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- wings
    ab_mid, ab_r = rear[1]

    def ab_anchor(sx):
        return ab_mid + np.array([sx * (ab_r * 0.82), 0.0, 0.25])
    for sx in (-1, 1):
        bones, mem = _wing(sx, H, ab_anchor)
        f.apply_ops(bones + mem)

    # --------------------------------------------------------------- six thin jointed legs gripping the boulder
    ops = OpList()
    rh = config.r_haft
    hips = [(0.75, -0.6), (0.95, 0.4), (0.8, 1.4)]
    feet_xy = [(3.0, -3.5), (4.1, 0.3), (3.3, 3.9)]
    knee_up = [2.0, 2.3, 2.1]
    for sx in (-1, 1):
        for (hx, hy), (fx, fy), ku, ky in zip(hips, feet_xy, knee_up, (-1.5, -0.2, 1.5)):
            hip = np.array([sx * hx, hy, thorax[2] - 1.35])
            fx_ = sx * fx + (0.3 if sx < 0 else 0.0)
            ft = f.surface_point(np.array([fx_ * 0.4, 1.6 + (fy - 1.6) * 0.4, H + 2.0]),
                                 _n(np.array([fx_ * 0.6, (fy - 1.6) * 0.6, 4.0])), 12.0)
            if ft is None:
                ft = np.array([fx_, fy, H + 0.3])
            gn = _grad(f, ft)
            if gn is None:
                gn = np.array([0, 0, 1.0])
            out = _n(np.array([ft[0] - hip[0], ft[1] - hip[1], 0.0]))
            # knee: high above and outboard of the hip (a mosquito's raised knees); ankle just above the stone
            knee = hip + out * 2.3 + np.array([0, ky, ku])
            ankle = ft + gn * 0.95 - out * 0.35
            fb = ft + gn * 0.3
            mid = 0.5 * (ankle + fb) + out * 0.08 + gn * 0.05
            W = lambda r: config.fdm_pick(r, max(r, 0.55))  # noqa: E731
            up = np.array([0, 0, 1.0])
            ops.add(Ellipsoid(hip, (0.55, 0.55, 0.45)), 0.25)                                   # coxa
            # femur: laterally compressed, deepest a third of the way out, pinched at the knee
            ops.add(_Limb(hip, knee, up, [(0.0, W(0.4), W(0.44), 0.0), (0.3, W(0.42), W(0.52), 0.0),
                                          (0.75, W(0.36), W(0.42), 0.0), (1.0, W(0.3), W(0.33), 0.0)]), 0.1)
            # tibia: slender, thickening slightly toward the distal end where the spurs sit
            ops.add(_Limb(knee, ankle, out, [(0.0, W(0.3), W(0.32), 0.0), (0.12, W(0.33), W(0.35), 0.0),
                                             (0.8, W(0.29), W(0.31), 0.0), (1.0, W(0.3), W(0.31), 0.0)]), 0.08)
            # tarsus: two short tarsomeres, each pinched at its joint
            ops.add(_Limb(ankle, mid, out, [(0.0, W(0.27), W(0.28), 0.0), (0.5, W(0.3), W(0.3), 0.0),
                                            (1.0, W(0.25), W(0.25), 0.0)]), 0.05)
            ops.add(_Limb(mid, fb, out, [(0.0, W(0.25), W(0.25), 0.0), (0.5, W(0.28), W(0.28), 0.0),
                                         (1.0, W(0.26), W(0.26), 0.0)]), 0.05)
            if not config.FDM:                                                                   # tibial spurs
                for o in (-1, 1):
                    sdir = _n(_n(ankle - knee) + np.array([-out[1], out[0], 0.0]) * 0.35 * o)
                    ops.add(Cone(ankle - _n(ankle - knee) * 0.15, ankle + sdir * 0.45, 0.2, 0.08), 0.03)
            # a pair of hooked claws curling down into the stone
            side = np.array([-out[1], out[0], 0.0])
            for a in (-0.3, 0.3):
                dd = _n(out * math.cos(a) + side * math.sin(a))
                c1 = fb + dd * 0.6 + gn * 0.1
                c2 = c1 + dd * 0.45 - gn * 0.12
                c3 = c2 + dd * 0.15 - gn * 0.42
                cq = catmull([fb - dd * 0.1, c1, c2, c3], 5)
                nc = len(cq)
                ops.add(Tube(cq, [_rf(0.3) + (_rf(0.12) - _rf(0.3)) * (j / (nc - 1)) ** 1.5 for j in range(nc)]), 0.03)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- head: big eyes, ears, proboscis, palps
    ops = OpList()
    eyes = []
    for sx in (-1, 1):
        e = hc + hs * sx * 1.05 + hdir * 0.45 + hu * 0.25
        eyes.append((sx, e))
        ops.add(Ellipsoid(e, (1.0, 1.08, 1.1), Rh), 0.1)                                     # big compound eye
        # pointed bat ear swept up, back and out
        eb = hc + hs * sx * 0.7 + hu * 1.0 - hdir * 0.45
        ed = _n(hu * 1.0 + hs * sx * 0.55 - hdir * 0.4)
        et = eb + ed * 2.0
        Re = np.stack([_n(np.cross(ed, hdir)), _n(np.cross(ed, np.cross(ed, hdir))), ed], 1)
        ops.add(Ellipsoid(0.5 * (eb + et), (config.fdm_pick(0.44, 0.58), 0.62, 1.1), Re), 0.15)
        ops.add(Cone(0.5 * (eb + et), et + ed * 0.25, 0.4, _rf(0.15)), 0.1)
    # proboscis: a thick collared sheath, then a fine needle curving down into the puddle
    pool = np.array([0.4, -8.1, H + 0.15])
    pb0 = hc + hdir * 0.9
    pts = [pb0, hc + hdir * 2.4, np.array([0.05, -5.0, H + 8.0]), np.array([0.2, -6.6, H + 5.6]),
           np.array([0.35, -7.7, H + 2.6]), pool + np.array([0, 0, -0.1])]
    prob = catmull(pts, 6)
    Pp = polyline(prob)
    # one seamless needle (no bead at every sample), with faint annuli along the sheath
    us = np.linspace(0, 1, 160)
    r_base, r_tip = config.fdm_pick(0.78, 0.85), rh(0.36)
    ann = config.fdm_pick(0.035, 0.0)
    prs = [(r_tip + (r_base - r_tip) * (1 - u) ** 2.2) * (1 - ann * (u < 0.6) * max(0.0, math.cos(2 * math.pi * u / 0.04)) ** 6)
           for u in us]
    ops.add(Tube([Pp(u) for u in us], prs), 0.03)
    ops.add(Cone(hc + hdir * 0.5, Pp(0.06), 0.95, 0.82), 0.25)                               # sheath root
    col = Pp(0.13)
    ops.add(Cone(col - _n(Pp(0.14) - Pp(0.12)) * 0.12, col + _n(Pp(0.14) - Pp(0.12)) * 0.12,
                 config.fdm_pick(0.82, 0.9)), 0.04)                                             # sheath collar
    for sx in (-1, 1):                                                                         # palps hugging the sheath
        a = hc + hdir * 1.1 + hs * sx * 0.55 - hu * 0.15
        b = Pp(0.07) + hs * sx * 0.55
        c = Pp(0.16) + hs * sx * 0.4 + hu * 0.1
        ops.add(Tube(catmull([a, b, c], 4), [_rf(0.3)] * len(catmull([a, b, c], 4))), 0.08)
    f.apply_ops(ops.ops)

    # compound eye facets and ear hollows (resin only: the dimples are under 1 mm)
    if not config.FDM:
        ops = OpList()
        for sx, e in eyes:
            ax = _n(hs * sx * 0.85 + hdir * 0.45 + hu * 0.15)
            for d in _fib(150):
                if d @ ax < 0.05:
                    continue
                p = f.surface_point(e, d, 2.0)
                if p is not None:
                    ops.sub(Sphere(p + d * 0.1, 0.16), 0.03)
        for sx in (-1, 1):
            eb = hc + hs * sx * 0.7 + hu * 1.0 - hdir * 0.45
            ed = _n(hu * 1.0 + hs * sx * 0.55 - hdir * 0.4)
            ops.sub(Cone(eb + ed * 0.5 + hdir * 0.35, eb + ed * 1.5 + hdir * 0.3, 0.18, 0.1), 0.05)
        f.apply_ops(ops.ops)

    # --------------------------------------------------------------- ground: puddle, ripple, pebbles, bone
    ops = OpList()
    ops.add(Ellipsoid(pool + np.array([0, 0, -0.05]), (2.4, 1.7, 0.22), rot_matrix(0, 0, 12)), 0.15)
    for r in (0.8, 1.4):
        ring = [pool + np.array([r * 1.35 * math.cos(a), r * math.sin(a), 0.12]) for a in np.linspace(0, 2 * math.pi, 17)]
        _tube(ops, ring, config.fdm_pick(0.12, 0.25), config.fdm_pick(0.12, 0.25), 0.05)
    for c, rr in (((-6.8, -4.6), 0.7), ((-7.6, -3.4), 0.45), ((7.2, 4.4), 0.65), ((5.6, -6.8), 0.5), ((-5.2, 7.2), 0.55)):
        ops.add(Displace(Ellipsoid((c[0], c[1], H + 0.15), (rr * 1.2, rr, rr * 0.7), rot_matrix(0, 0, rng.uniform(0, 180))),
                         lambda X, Y, Z: 0.05 * n2(X, Y, Z), 0.05), 0.15)
    b0, b1 = np.array([5.6, -2.8, H + 0.55]), np.array([8.4, -0.4, H + 0.55])
    ops.add(Cone(b0, b1, config.r_haft(0.42), config.r_haft(0.38)), 0.1)
    for e, s in ((b0, -1), (b1, 1)):
        ax = _n(b1 - b0) * s
        sd = np.array([-ax[1], ax[0], 0.0])
        for o in (-1, 1):
            ops.add(Sphere(e + sd * o * 0.38 + ax * 0.1, 0.48), 0.12)
    f.apply_ops(ops.ops)

    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    fig = f.to_manifold()

    global FIG_TOP
    base, _ = textured_base(D, "rocky", seed=seed)
    out = base + fig
    FIG_TOP = out.bounding_box()[5] - H
    return out


FIG_TOP = None


def measure_height(m):
    return FIG_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), time.time() - t)
