"""Clothed human figure kit for the bandit detail passes (#56, #57, #58).

A figure is posed from a few frames and joint targets: a pelvis frame, a chest frame (relative to the
pelvis), a head frame (relative to the chest), foot (ankle) positions and hand targets. Elbows and knees
are placed by two-bone IK with a pole direction. The skin is the clothed silhouette (trousers, sleeves,
jerkin, boots); bare parts are the head, neck and hands. Clothing, faces and weapons are composed from
SDF primitives plus a few composite primitives defined here (smooth union / difference / intersection,
half-spaces, flat blades on a polyline, a flared coat skirt and a three-cornered hat brim).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side (its right hand is at -X).
Body lengths are for a figure standing 31.5 mm from sole to crown, multiplied by pose["scale"].
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Box, Cone, Ellipsoid, Prim, Sphere, rot_matrix, smax, smin
from detailed.canine import _basis, _n, _tip

BIG = 1.0e3


# ------------------------------------------------------------------ composite primitives
class Union(Prim):
    """Smooth union of prims with blend radius k, evaluated as one part."""

    def __init__(self, prims, k=0.0):
        self.prims, self.k = list(prims), float(k)

    def bbox(self):
        los, his = zip(*[p.bbox() for p in self.prims])
        m = 1.5 * self.k
        return np.min(los, 0) - m, np.max(his, 0) + m

    def __call__(self, X, Y, Z):
        d = self.prims[0](X, Y, Z)
        for p in self.prims[1:]:
            d = smin(d, p(X, Y, Z), self.k)
        return d


class Diff(Prim):
    """a minus b (smooth, radius k); the box is a's."""

    def __init__(self, a, b, k=0.0):
        self.a, self.b, self.k = a, b, float(k)

    def bbox(self):
        return self.a.bbox()

    def __call__(self, X, Y, Z):
        return smax(self.a(X, Y, Z), -self.b(X, Y, Z), self.k)


class Inter(Prim):
    """a intersected with b (smooth, radius k); the box is a's."""

    def __init__(self, a, b, k=0.0):
        self.a, self.b, self.k = a, b, float(k)

    def bbox(self):
        return self.a.bbox()

    def __call__(self, X, Y, Z):
        return smax(self.a(X, Y, Z), self.b(X, Y, Z), self.k)


class Plane(Prim):
    """Half-space: negative on the side opposite the normal n. Only for use inside Diff / Inter."""

    def __init__(self, p, n):
        self.p, self.n = np.asarray(p, float), _n(n)

    def bbox(self):
        return np.full(3, -BIG), np.full(3, BIG)

    def __call__(self, X, Y, Z):
        p, n = self.p, self.n
        return (X - p[0]) * n[0] + (Y - p[1]) * n[1] + (Z - p[2]) * n[2]


class Blade(Prim):
    """Flat blade: a 2-D round shape around the centreline polyline pts (in the plane with normal nrm),
    half width hw[i] at pts[i], thickness t, rounded edges. Straight or curved (scimitar)."""

    def __init__(self, pts, hw, t, nrm, rr=None):
        self.p = np.asarray(pts, float)
        self.n = _n(nrm)
        self.t = float(t)
        self.rr = 0.8 * min(0.5 * self.t, 0.25) if rr is None else float(rr)
        self.hw = np.maximum(np.asarray(hw, float), self.rr + 0.02)

    def bbox(self):
        m = max(float(self.hw.max()), self.t) + 0.05
        return self.p.min(0) - m, self.p.max(0) + m

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        n, p0, rr = self.n, self.p[0], self.rr
        dz = np.abs((X - p0[0]) * n[0] + (Y - p0[1]) * n[1] + (Z - p0[2]) * n[2]) - (0.5 * self.t - rr)
        d2 = np.full(X.shape, BIG)
        for i in range(len(self.p) - 1):
            a, b = self.p[i], self.p[i + 1]
            ab = (b - a) - n * ((b - a) @ n)
            L2 = float(ab @ ab) + 1e-12
            px, py, pz = X - a[0], Y - a[1], Z - a[2]
            tt = np.clip((px * ab[0] + py * ab[1] + pz * ab[2]) / L2, 0.0, 1.0)
            qx, qy, qz = px - ab[0] * tt, py - ab[1] * tt, pz - ab[2] * tt
            qn = qx * n[0] + qy * n[1] + qz * n[2]
            qx, qy, qz = qx - n[0] * qn, qy - n[1] * qn, qz - n[2] * qn
            w = self.hw[i] + (self.hw[i + 1] - self.hw[i]) * tt - rr
            d2 = np.minimum(d2, np.sqrt(qx * qx + qy * qy + qz * qz) - w)
        return np.sqrt(np.maximum(d2, 0) ** 2 + np.maximum(dz, 0) ** 2) + np.minimum(np.maximum(d2, dz), 0) - rr


class Skirt(Prim):
    """Flared coat skirt: a shell of thickness t around the vertical axis through c, from z_top down to a
    hem; radius rx/ry at the top growing by `flare` per mm downward; open at the front over the angle
    `opening(depth)`; folds: radial ripple (amp, count); hem: z_bot + hem_amp * ripple; a back vent."""

    def __init__(self, c, rx, ry, z_top, z_bot, t, flare=0.25, open0=0.35, open1=0.9, folds=(0.22, 9),
                 hem_amp=0.35, vent=0.12, yaw=0.0):
        self.c = np.asarray(c, float)
        self.rx, self.ry, self.zt, self.zb, self.t = float(rx), float(ry), float(z_top), float(z_bot), float(t)
        self.flare, self.o0, self.o1, self.folds, self.hem_amp, self.vent = flare, open0, open1, folds, hem_amp, vent
        self.yaw = math.radians(yaw)

    def bbox(self):
        r = max(self.rx, self.ry) + self.flare * (self.zt - self.zb) + self.folds[0] + self.t + 0.5
        return (np.array([self.c[0] - r, self.c[1] - r, self.zb - self.hem_amp - self.t]),
                np.array([self.c[0] + r, self.c[1] + r, self.zt + self.t]))

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X - self.c[0], Y - self.c[1]
        th = np.arctan2(x, -y) - self.yaw  # 0 at the front (-Y), positive toward +X
        th = (th + np.pi) % (2 * np.pi) - np.pi
        depth = np.clip(self.zt - Z, 0.0, None)
        amp, nf = self.folds
        ripple = np.sin(nf * th + 0.7) * np.clip(depth / 3.0, 0.0, 1.0)
        r0 = 1.0 / np.sqrt((np.sin(th) / self.rx) ** 2 + (np.cos(th) / self.ry) ** 2)
        rc = r0 + self.flare * depth + amp * ripple
        r = np.sqrt(x * x + y * y)
        d_shell = np.abs(r - rc) - 0.5 * self.t
        zb = self.zb + self.hem_amp * np.sin(round(nf / 2) * th + 1.3)  # integer frequency: no step at the back
        d_z = np.maximum(Z - self.zt, zb - Z)
        frac = np.clip(depth / max(self.zt - self.zb, 1e-6), 0.0, 1.0)
        half_open = self.o0 + (self.o1 - self.o0) * frac
        d_open = (half_open - np.abs(th)) * rc  # arc length into the opening
        vent = self.vent * np.clip((frac - 0.45) / 0.55, 0.0, 1.0)
        d_vent = (vent - (np.pi - np.abs(th))) * rc
        d = np.maximum(np.maximum(d_shell, d_z), np.maximum(d_open, d_vent))
        # rolled hem and front facings: a bead of radius 0.62 t along the free edges (a bare edge of a thin
        # shell is the thinnest part of it)
        rb = 0.62 * self.t
        bead_hem = np.maximum(np.sqrt((r - rc) ** 2 + (Z - zb - 0.3 * self.t) ** 2) - rb, np.maximum(d_open, d_vent))
        bead_open = np.maximum(np.sqrt((r - rc) ** 2 + (d_open + 0.3 * self.t) ** 2) - rb, d_z)
        return np.minimum(d, np.minimum(bead_hem, bead_open))


class TricornBrim(Prim):
    """Hat brim turned up on three sides with three corners (one at the front). Local frame: centre c,
    rotation R (local z = hat axis, local -y = front). Thin shell of thickness t whose height rises from
    the crown radius rc outward, steeply mid-side, gently at the corners; outer radius R0 (corners
    reach R0 * (1 + corner))."""

    def __init__(self, c, R, rc, R0, t, up=1.9, corner=0.22):
        self.c, self.R = np.asarray(c, float), np.asarray(R, float)
        self.rc, self.R0, self.t, self.up, self.corner = float(rc), float(R0), float(t), float(up), float(corner)

    def bbox(self):
        r = self.R0 * (1 + self.corner) + self.t
        ext = np.abs(self.R) @ np.array([r, r, self.up + self.t + 0.5])
        return self.c - ext - 0.2, self.c + ext + 0.2

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        R = self.R
        lx = R[0, 0] * dx + R[1, 0] * dy + R[2, 0] * dz
        ly = R[0, 1] * dx + R[1, 1] * dy + R[2, 1] * dz
        lz = R[0, 2] * dx + R[1, 2] * dy + R[2, 2] * dz
        r = np.sqrt(lx * lx + ly * ly)
        th = np.arctan2(lx, -ly)

        def rout(t_):
            return self.R0 * (1 + self.corner * np.clip(np.cos(3 * t_), 0, 1) ** 2)

        def zb(r_, t_):
            side = 0.5 * (1 - np.cos(3 * t_))
            s_ = np.clip((r_ - self.rc) / np.maximum(rout(t_) - self.rc, 1e-3), 0.0, 1.0)
            return self.up * (0.18 + 0.82 * side) * s_ ** 1.6

        e = 0.02
        z0 = zb(r, th)
        g_r = (zb(r + e, th) - zb(r - e, th)) / (2 * e)
        g_t = (zb(r, th + e) - zb(r, th - e)) / (2 * e * np.maximum(r, 0.5))
        d_sheet = np.abs(lz - z0) / np.sqrt(1 + g_r ** 2 + g_t ** 2) - 0.5 * self.t
        # end the sheet at the rim with a cut perpendicular to it, plus a radial limit offset outward by
        # the thickness (a plain radial cut would slice the steep upturned sides lengthwise into slivers)
        Ro = rout(th)
        side = 0.5 * (1 - np.cos(3 * th))
        a_end = self.up * (0.18 + 0.82 * side)
        sl_end = a_end * 1.6 / np.maximum(Ro - self.rc, 1e-3)
        d_end = ((r - Ro) + (lz - a_end) * sl_end) / np.sqrt(1 + sl_end ** 2)
        d_r = np.maximum(np.maximum(d_end, r - Ro - 0.6 * self.t), self.rc - 0.4 - r)
        rr = 0.35 * self.t  # rounded rim: no knife edge for marching cubes to alias
        q0, q1 = d_sheet + rr, d_r + rr
        d = np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - rr
        # braid binding round the rim: a bead of radius ~0.68 t along the edge curve
        bead = np.sqrt((r - (Ro - 0.25 * self.t)) ** 2 + (lz - a_end) ** 2) - 0.68 * self.t
        return np.minimum(d, bead)


# ------------------------------------------------------------------ helpers
def two_bone(root, target, l1, l2, pole):
    """Middle joint of a two-bone chain from root to target (clamped to reach), bending toward pole."""
    r, t = np.asarray(root, float), np.asarray(target, float)
    d = t - r
    L = float(np.linalg.norm(d))
    dirv = d / L
    L = min(L, 0.999 * (l1 + l2))
    a = (l1 * l1 - l2 * l2 + L * L) / (2 * L)
    hgt = math.sqrt(max(l1 * l1 - a * a, 0.0))
    p = np.asarray(pole, float)
    p = _n(p - dirv * (p @ dirv))
    return r + dirv * a + p * hgt, r + dirv * L


def chain(a, b, n):
    return [np.asarray(a, float) + (np.asarray(b, float) - np.asarray(a, float)) * t for t in np.linspace(0, 1, n)]


def tube_ops(pts, r, k=0.05):
    """Cone chain through pts with radius r (scalar or per point)."""
    rs = np.broadcast_to(np.asarray(r, float), (len(pts),))
    return [("add", Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), k) for i in range(len(pts) - 1)]


def surface_ring(f, center, axis, ref, r_tube, n=36, out=0.0, t_max=12.0, arc=None, k=0.25):
    """Points on the field surface around `axis` through `center` (rays perpendicular to the axis,
    starting at angle `ref`), pushed out by `out`; returns the point list (closed if arc is None)."""
    ax = _n(axis)
    u = _n(np.asarray(ref, float) - ax * (np.asarray(ref, float) @ ax))
    v = np.cross(ax, u)
    a0, a1 = (0.0, 2 * math.pi) if arc is None else arc
    pts = []
    for a in np.linspace(a0, a1, n, endpoint=arc is not None):
        d = math.cos(a) * u + math.sin(a) * v
        p = f.surface_point(center, d, t_max=t_max)
        if p is not None:
            pts.append(p + d * out)
    return pts


def add_strap(f, pts, center, width, thick, closed=True, k=0.12, max_gap=2.5):
    """Flat strap through surface points pts (from surface_ring), facing away from `center`."""
    seq = list(pts) + ([pts[0]] if closed and len(pts) > 2 else [])
    for a, b in zip(seq[:-1], seq[1:]):
        L = float(np.linalg.norm(b - a))
        if L < 1e-6 or L > max_gap:
            continue
        m = (a + b) / 2
        f.add(Box(m, np.array([0.5 * width, 0.5 * thick, 0.5 * L + 0.06]), min(0.12, 0.45 * thick), _basis(b - a, m - np.asarray(center, float))), k=k)


def sleeve_folds(f, a, b, r, n=3, s=1.0, side=(0, 0, 1)):
    """Fold grooves round a sleeve or trouser leg near the joint a, on the inner side of the bend."""
    ax = _n(np.asarray(b, float) - np.asarray(a, float))
    M = _basis(ax, side)
    for i in range(n):
        c = np.asarray(a, float) + ax * (0.45 + 0.42 * i) * s
        pts = [c + r * (math.cos(t) * M[:, 0] + math.sin(t) * M[:, 1]) + ax * 0.12 * math.sin(2 * t + i) * s
               for t in np.linspace(-1.0, 1.0, 6) + math.pi / 2 + (0.3 if i % 2 else -0.2)]
        for p0, p1 in zip(pts[:-1], pts[1:]):
            f.sub(Cone(p0, p1, 0.085 * s), k=0.06 * s)


def add_ring(f, pts, r, closed=True, k=0.2):
    seq = list(pts) + ([pts[0]] if closed and len(pts) > 2 else [])
    for a, b in zip(seq[:-1], seq[1:]):
        f.add(Cone(a, b, r), k=k)


# ------------------------------------------------------------------ pose and skin
def solve_pose(pose):
    """Frames and joints for a pose dict. Returns J."""
    s = pose.get("scale", 1.0)
    Rp = rot_matrix(*pose.get("pelvis_rot", (0, 0, 0)))
    Rc = Rp @ rot_matrix(*pose.get("chest_rot", (0, 0, 0)))
    Rh = Rc @ rot_matrix(*pose.get("head_rot", (0, 0, 0)))
    pel = np.asarray(pose["pelvis"], float)
    # optional proportion multipliers (default 1.0 = human): torso length, leg and arm length, shoulder/hip span
    tm, lm, am, sm = (pose.get(k, 1.0) for k in ("torso_mul", "leg_mul", "arm_mul", "span_mul"))
    chest = pel + Rp @ (np.array([0, 0, 3.0 * tm]) * s) + Rc @ (np.array([0, 0, 2.7 * tm]) * s)
    neck = chest + Rc @ (np.array([0, 0.15, 3.3 * tm]) * s)
    hs = s * pose.get("head_scale", 1.14)
    head = neck + Rh @ (np.array([0, -0.15, 0.55 * s + 2.05 * hs]))  # cranium centre
    J = {"s": s, "hs": hs, "Rp": Rp, "Rc": Rc, "Rh": Rh, "pelvis": pel, "chest": chest, "neck": neck, "head": head,
         "crown": head + Rh @ (np.array([0, 0.2, 2.35]) * hs)}
    for sx in (-1, 1):
        hip = pel + Rp @ (np.array([sx * 1.85 * sm, 0, -0.55]) * s)
        ankle = np.asarray(pose["ankle"][sx], float)
        pole = np.asarray(pose.get("knee_pole", {}).get(sx, (0.15 * sx, -1.0, 0.0)), float)
        knee, ankle2 = two_bone(hip, ankle, 7.3 * s * lm, 7.1 * s * lm, pole)
        sh = chest + Rc @ (np.array([sx * 4.05 * sm, 0.15, 2.35 * tm]) * s)
        hand = np.asarray(pose["hand"][sx], float)
        epole = np.asarray(pose.get("elbow_pole", {}).get(sx, (0.4 * sx, 0.6, -0.6)), float)
        elbow, hand2 = two_bone(sh, hand, 5.4 * s * am, 5.4 * s * am, epole)
        wrist = elbow + (hand2 - elbow) * (4.6 / 5.4)
        J.update({("hip", sx): hip, ("knee", sx): knee, ("ankle", sx): ankle2, ("sh", sx): sh,
                  ("elbow", sx): elbow, ("wrist", sx): wrist, ("hand", sx): hand2,
                  ("toe", sx): _n(np.asarray(pose.get("toe", {}).get(sx, (0.25 * sx, -1.0, 0.0)), float))})
    return J


def torso_ops(J, belly=0.0, chest_mul=1.0):
    """Clothed torso (shirt / jerkin silhouette), neck."""
    s = J["s"]
    Pp = lambda q: J["pelvis"] + J["Rp"] @ (np.asarray(q, float) * s)
    Pc = lambda q: J["chest"] + J["Rc"] @ (np.asarray(q, float) * s)
    Ep = lambda q, r, k: ("add", Ellipsoid(Pp(q), np.asarray(r, float) * s, J["Rp"]), k)
    Ec = lambda q, r, k: ("add", Ellipsoid(Pc(q), np.asarray(r, float) * s, J["Rc"]), k)
    cm = chest_mul
    ops = [Ep((0, 0.1, 0.1), (3.05, 2.15, 2.0), 0.0),  # hips
           Ep((0, 0.0, 2.6), (2.75 + 0.3 * belly, 2.0 + 0.6 * belly, 2.3), 1.2),  # abdomen
           Ec((0, 0.05, 0.0), (3.25 * cm, 2.25 * cm, 2.9), 1.4),  # ribcage
           Ec((0, 0.3, 1.9), (4.0 * cm, 1.95, 1.45), 1.0),  # shoulder girdle / trapezius
           Ec((0, 0.7, 0.6), (2.6, 1.7, 2.2), 1.0)]  # upper back
    for sx in (-1, 1):
        ops.append(Ec((sx * 1.45, -1.25, 0.6), (1.5 * cm, 1.05, 1.25), 0.8))  # pectorals
        ops.append(Ep((sx * 1.35, 1.1, -0.55), (1.55, 1.25, 1.5), 0.7))  # buttocks
        ops.append(("add", Sphere(J[("sh", sx)], 1.42 * s), 0.9))  # deltoids
    ops.append(("add", Cone(Pc((0, 0.35, 2.4)), J["neck"] + J["Rh"] @ (np.array([0, 0.05, 1.1]) * s), 1.12 * s, 1.0 * s), 0.6))
    return ops


def arm_ops(J, sx, sleeve=1.15, bare_forearm=False):
    s = J["s"]
    sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
    rf = 0.62 if bare_forearm else 0.74
    return [("add", Cone(sh, el, 1.13 * s * sleeve, 0.88 * s * sleeve), 0.5),
            ("add", Sphere(el, 0.9 * s * sleeve), 0.4),
            ("add", Ellipsoid(sh + (el - sh) * 0.42, np.array([1.05, 1.05, 1.6]) * s * sleeve,
                              _basis(el - sh, (0, 0, 1))), 0.4),  # biceps
            ("add", Cone(el, wr, 0.86 * s * sleeve, rf * s), 0.35),
            ("add", Ellipsoid(el + (wr - el) * 0.3, np.array([0.9, 0.9, 1.45]) * s * sleeve,
                              _basis(wr - el, (0, 0, 1))), 0.35)]  # forearm muscle


def leg_ops(J, sx, trouser=1.08):
    s = J["s"]
    hp, kn, an = J[("hip", sx)], J[("knee", sx)], J[("ankle", sx)]
    return [("add", Cone(hp, kn, 1.72 * s * trouser, 1.12 * s * trouser), 0.6),
            ("add", Ellipsoid(hp + (kn - hp) * 0.35, np.array([1.6, 1.6, 2.6]) * s * trouser,
                              _basis(kn - hp, (0, -1, 0))), 0.6),  # thigh
            ("add", Sphere(kn, 1.02 * s * trouser), 0.5),
            ("add", Cone(kn, an, 1.1 * s * trouser, 0.78 * s), 0.4),
            ("add", Ellipsoid(kn + (an - kn) * 0.3 + _n(J[("toe", sx)]) * 0.0 + np.array([0, 0.25, 0]) * s,
                              np.array([1.05, 1.1, 1.9]) * s * trouser, _basis(an - kn, (0, -1, 0))), 0.5)]  # calf


def boot_ops(J, sx, cuff=True, top=0.42, ground=None):
    """Boot: shaft from the ankle to `top` of the shin, turned-down cuff, foot with sole and heel.
    ground: Z of the sole bottom. Returns (body ops, detail ops)."""
    s = J["s"]
    kn, an = J[("knee", sx)], J[("ankle", sx)]
    f = J[("toe", sx)]
    f = _n(np.array([f[0], f[1], 0.0]))
    side = np.cross(f, (0, 0, 1))
    g = an[2] - 1.35 * s if ground is None else ground
    tp = an + (kn - an) * top
    body = [("add", Cone(an, tp, 0.92 * s, 1.08 * s), 0.25)]
    det = []
    if cuff:
        body.append(("add", Cone(tp - (tp - an) * 0.12, tp + (tp - an) * 0.06, 1.3 * s, 1.36 * s), 0.12))
    M = _basis((0, 0, 1), f)  # columns: side, forward, up
    foot_c = np.array([an[0], an[1], g]) + f * 1.05 * s
    body.append(("add", Ellipsoid(foot_c + np.array([0, 0, 0.75 * s]), np.array([0.98, 2.3, 0.85]) * s, M), 0.5))
    body.append(("add", Ellipsoid(foot_c + f * 1.55 * s + np.array([0, 0, 0.5 * s]), np.array([0.92, 0.95, 0.55]) * s, M), 0.4))  # toe box
    body.append(("add", Ellipsoid(an + np.array([0, 0, -0.3]) * s - f * 0.35 * s, np.array([0.95, 0.95, 0.9]) * s, M), 0.3))  # heel
    # sole and heel block: a slab below the foot
    sole_c = foot_c + np.array([0, 0, 0.18 * s])
    body.append(("add", Ellipsoid(sole_c + f * 0.2 * s, np.array([1.05, 2.55, 0.32]) * s, M), 0.1))
    # sole welt groove and heel line
    det.append(("sub", Cone(sole_c + f * 2.3 * s + np.array([0, 0, 0.32 * s]), sole_c - f * 1.6 * s + np.array([0, 0, 0.32 * s]), 0.07 * s), 0.05))
    for k in range(3):  # creases at the ankle
        c0 = an + (tp - an) * (0.08 + 0.12 * k)
        det.append(("sub", Cone(c0 - side * 0.9 * s - f * 0.1, c0 + f * 0.95 * s, 0.07 * s), 0.05))
    return body, det


# ------------------------------------------------------------------ head and face
def head_ops(J, ears=True, hair="short", jaw=1.0, masked=False):
    """Head in the head frame. Returns (body ops, detail ops, P) with P(local) -> world."""
    s = J["hs"]
    C, R = J["head"], J["Rh"]
    P = lambda q: C + R @ (np.asarray(q, float) * s)
    E = lambda q, r, rr=None: Ellipsoid(P(q), np.asarray(r, float) * s, R if rr is None else R @ rr)
    body = [("add", E((0, 0.2, 0.1), (1.95, 2.25, 2.25)), 0.0),  # cranium
            ("add", E((0, -0.7, -1.1), (1.55 * jaw, 1.5, 1.55)), 0.6),  # jaw / face
            ("add", Sphere(P((0, -1.72, -1.85)), 0.72 * s), 0.45),  # chin
            ("add", E((0, -1.95, 0.4), (1.3, 0.38, 0.3)), 0.35)]  # brow ridge
    for sx in (-1, 1):
        body.append(("add", E((sx * 0.95, -1.7, -0.4), (0.55, 0.5, 0.38)), 0.3))  # cheekbones
        body.append(("add", E((sx * 1.15, -0.9, -1.75), (0.45, 0.9, 0.5)), 0.4))  # jaw angle
    det = []
    det.append(("add", Cone(P((0, -2.18, 0.15)), P((0, -2.5 if masked else -2.62, -0.45 if masked else -0.75)),
                            0.24 * s, 0.33 * s), 0.18))  # nose (only its bridge shows above a mask)
    for sx in (-1, 1):
        if not masked:
            det.append(("add", Sphere(P((sx * 0.3, -2.38, -0.78)), 0.22 * s), 0.12))  # nostril wings
        det.append(("sub", Sphere(P((sx * 0.6, -2.22, -0.02)), 0.36 * s), 0.14))  # eye sockets
        det.append(("add", Sphere(P((sx * 0.6, -1.98, -0.06)), 0.26 * s), 0.04))  # eyeballs
        det.append(("add", E((sx * 0.6, -2.05, 0.13), (0.34, 0.18, 0.1)), 0.08))  # upper lids
        if ears:
            det.append(("add", E((sx * 1.98, 0.25, -0.35), (config.fdm_pick(0.3, 0.45), 0.52, 0.78), rot_matrix(0, 0, -sx * 18)), 0.15))
            det.append(("sub", Sphere(P((sx * 2.32, 0.15, -0.35)), 0.25 * s), 0.08))
    if not masked:
        det.append(("add", E((0, -2.17, -1.5), (0.56, 0.2, 0.17)), 0.1))  # lips
        det.append(("sub", Cone(P((-0.5, -2.36, -1.5)), P((0.5, -2.36, -1.5)), 0.08 * s), 0.05))  # mouth line
    if hair == "short":
        body.append(("add", E((0, 0.45, 0.55), (2.05, 2.25, 2.05)), 0.3))
    return body, det, P


def mask_ops(J, P, top=-0.2, folds=3):
    """Cloth mask over the lower face (use with head_ops(masked=True)): from just under the eyes, over
    the nose, round the jaw to the ears and down to the neck; a rolled top hem and draping folds."""
    s, R = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    up = R @ np.array([0, 0, 1.0])
    fwd = R @ np.array([0, -1.0, 0])
    cy, rr = -0.68, 1.9
    cloth = Union([E((0, cy, -1.15), (1.9, rr, 1.8)),
                   E((0, -2.4, -0.62), (0.62, 0.55, 0.62)),  # over the nose
                   E((0, -0.1, -2.6), (1.6, 1.6, 1.1))], k=0.45 * s)
    nrm = up + fwd * 0.1  # the hem dips toward the front, under the eyes
    top_p = P((0, 0, top))
    ops = [("add", Inter(cloth, Plane(top_p, nrm), 0.05 * s), 0.08 * s)]
    hem = Inter(Inter(Union([E((0, cy, -1.15), (2.0, rr + 0.12, 1.9)), E((0, -2.4, -0.62), (0.72, 0.66, 0.72))], k=0.45 * s),
                      Plane(top_p, nrm), 0.04 * s), Plane(top_p - _n(nrm) * 0.32 * s, -nrm), 0.04 * s)
    ops.append(("add", hem, 0.05 * s))
    det = []
    for k in range(folds):  # sagging folds under the nose, following the cloth round the face
        z = top - 0.75 - 0.5 * k
        pts = []
        for a in np.linspace(-1.05, 1.05, 9):
            sag = 0.18 * math.cos(a * 1.4) * (1 + 0.4 * k)
            pts.append(P((math.sin(a) * 1.92, cy - math.cos(a) * (rr + 0.04), z - sag)))
        det += tube_ops(pts, 0.09 * s, k=0.05 * s)
        det = [("sub",) + d[1:] for d in det]
    return ops, det


# ------------------------------------------------------------------ hands
def fist_ops(c, axis, back, s=1.0, rh=0.45):
    """Fist gripping a haft of radius rh along `axis` (thumb end toward +axis) at c; back of the hand
    toward `back`. Returns (body, detail) ops."""
    ax = _n(axis)
    bk = _n(np.asarray(back, float) - ax * (np.asarray(back, float) @ ax))
    fw = np.cross(ax, bk)  # finger-tip side
    c = np.asarray(c, float)
    body = [("add", Ellipsoid(c + bk * 0.35 * s, np.array([1.02, 0.78, 1.0]) * s, np.stack([fw, bk, ax], 1)), 0.25 * s)]
    det = []
    for i in range(4):
        z = (-0.68 + 0.45 * i) * s
        det.append(("add", Sphere(c + ax * z + bk * 0.78 * s + fw * 0.45 * s, config.r_feature(0.27 * s)), 0.12 * s))  # knuckles
        det.append(("add", Cone(c + ax * z + fw * 0.85 * s + bk * 0.2 * s, c + ax * z + fw * 0.55 * s - bk * 0.6 * s, config.r_feature(0.27 * s)), 0.1 * s))  # curled fingers
    for i in range(3):
        z = (-0.455 + 0.45 * i) * s
        det.append(("sub", Cone(c + ax * z + fw * 1.05 * s + bk * 0.5 * s, c + ax * z + fw * 0.8 * s - bk * 0.75 * s, 0.06 * s), 0.04 * s))
    det.append(("add", Cone(c + ax * 0.75 * s + bk * 0.4 * s - fw * 0.55 * s, c + ax * 0.75 * s - bk * 0.45 * s + fw * 0.35 * s,
                            config.r_feature(0.3 * s), config.r_feature(0.25 * s)), 0.12 * s))  # thumb wrapped over the fingers
    return body, det


def open_hand_ops(c, fwd, palm, s=1.0, spread=1.0):
    """Open hand (fingers along fwd, palm facing `palm`)."""
    f = _n(fwd)
    pn = _n(np.asarray(palm, float) - f * (np.asarray(palm, float) @ f))
    sd = np.cross(pn, f)
    c = np.asarray(c, float)
    ops = [("add", Ellipsoid(c, np.array([0.95, 0.42, 0.9]) * s, np.stack([sd, pn, f], 1)), 0.2 * s)]
    for i in range(4):
        x = (-0.6 + 0.4 * i) * s
        a = c + sd * x + f * 0.75 * s
        ops.append(("add", Cone(a, a + f * 1.05 * s + sd * x * 0.15 * spread + pn * 0.25 * s, config.r_feature(0.22 * s), config.r_feature(0.18 * s)), 0.1 * s))
    ops.append(("add", Cone(c - sd * 0.75 * s, c - sd * 1.35 * s + f * 0.6 * s + pn * 0.3 * s, 0.26 * s, 0.2 * s), 0.12 * s))
    return ops


# ------------------------------------------------------------------ weapons
def dagger_ops(c, axis, flat, blade=3.9, s=1.0, guard=True):
    """Dagger whose grip centre is c; blade along +axis; `flat`: blade face normal. Returns ops."""
    ax = _n(axis)
    nn = _n(np.asarray(flat, float) - ax * (np.asarray(flat, float) @ ax))
    wd = np.cross(nn, ax)
    c = np.asarray(c, float)
    rh = config.r_haft(0.45)
    t = config.fdm_pick(0.66, 1.15)
    g0 = c + ax * 1.0 * s
    tip = g0 + ax * blade * s
    pts = [g0 + ax * 0.1, g0 + ax * blade * 0.35 * s, g0 + ax * blade * 0.75 * s, tip]
    wmin = config.fdm_pick(0.0, 0.55)  # FDM: blade at least 1.1 mm wide
    hw = [max(0.42 * s, wmin), max(0.4 * s, wmin), max(0.3 * s, wmin), 0.0]
    ops = [("add", Cone(c - ax * 1.0 * s, g0, rh * 0.95, rh), 0.0),  # grip
           ("add", Blade(pts, hw, t, nn), 0.05)]
    if guard:
        ops.append(("add", Cone(g0 - wd * 0.95 * s, g0 + wd * 0.95 * s, config.r_feature(0.3) * s), 0.08))
        for sgn in (-1, 1):
            ops.append(("add", Sphere(g0 + wd * sgn * 0.98 * s, config.r_feature(0.36) * s), 0.06))
    ops.append(("add", Sphere(c - ax * 1.15 * s, 0.5 * s), 0.08))  # pommel
    # central ridge on both faces
    for sg in (-1, 1):
        ops.append(("add", Cone(g0 + ax * 0.2 * s + nn * sg * (t * 0.5 - 0.05), g0 + ax * blade * 0.8 * s + nn * sg * (t * 0.5 - 0.05),
                                0.09 * s, 0.05 * s), 0.05))
    return ops


def grip_wrap(f, c, axis, length, rh, turns=4, s=1.0):
    """Helical leather wrap on a grip (applied directly to the field)."""
    ax = _n(axis)
    u = _n(np.cross(ax, (0.3, 0.5, 0.8)))
    v = np.cross(ax, u)
    n = 40
    for i in range(n):
        t = i / (n - 1)
        a = t * 2 * math.pi * turns
        p = np.asarray(c, float) + ax * (t - 0.5) * length + rh * (math.cos(a) * u + math.sin(a) * v)
        f.add(Sphere(p, 0.13 * s), k=0.05)
