"""Ghost (#65, realism pass), Medium, 25 mm base: a hooded spectre in a burial shroud gliding forward out
of a pool of grave mist, both clawed hands reaching out.

Body: a gaunt, stooped frame under the cloth, so the shroud hangs the way real cloth would: it tents over
the shoulder points and collarbones, sags between them, rides over the shoulder blades and the hunched upper
back, and gathers at a narrow waist.

Shroud: drape folds fall from the shoulder points to the waist in front and from the shoulder blades at
the back; below the waist the cloth hangs in deep pipe folds that widen toward the hem, the skirt trailing
behind as the ghost glides forward. The hem is torn: it rides higher in front and hangs lower at the fold
ridges in blunt tongues; on resin it is hollow just above the edge, so the edge shows the cloth thickness
(the FDM build is solid there). The four longest tongues continue as thin tatters that stream back onto the
floor. Under the skirt, three strands of mist twist round each other down to a low pool of mist on the
floor, swirled into spiral ridges; with the tatters they carry the figure.

Hood: a cowl shell with a soft brim and a rolled hem round the opening, a deep shadowed interior with a
skull-like face (hollow orbits with ember points, gaping jaw), and cloth bagging at the back of the head.
Catenary cowl folds hang across the chest below the face.

Sleeves: bell sleeves that hang open: the sleeve sags into a heavy droop under each forearm, the cuff is cut
across with a softly rounded edge and an open mouth, compression folds bunch at the elbow and a drape fold
runs along the forearm, and two tatters hang from the lowest point of each sleeve, drawn back a little. Bony hands with radius and ulna showing in the cuff, knuckled four-fingered hands with
the middle fingers longest and long hooked claws, splayed as if grasping.

Cloth surface: a soft crumple and a fine weave texture. Base: cracked flagstone (a crypt floor).

Conventions: millimetres, Z up, the ghost faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Noise2, Noise3, Sphere, rot_matrix, smax, smin
from detailed.bugbear import first_hit
from detailed.canine import FlatCone, _basis, _n, _smoothstep, _tip
from detailed.parts import skull_ops

META = {"name": "Ghost", "diam": 25.0, "size": "M", "height": 33.0, "color": (168, 176, 182)}
TAGS = {"category": "monster", "race": "ghost", "creature_type": "undead", "role": "spirit", "weapons": [],
        "gear": [], "armor": "none", "features": ["hood", "eyes glowing", "shroud", "claws", "bones", "ethereal"],
        "pose": "gliding"}
HEAD_TOP = None
Z_WAIST = 19.6  # top of the skirt shell (above the base top), hidden inside the chest


def axis_pt(z):
    """Centre of the figure at height z (above the base top): a gentle forward lean."""
    return np.array([0.25 * math.sin(z / 7.0), 0.9 - 0.075 * z, z])


def _axis_xy(z):
    """Vectorised axis_pt (x, y) for an array of heights."""
    return 0.25 * np.sin(z / 7.0), 0.9 - 0.075 * z


def cloth_t():
    return config.fdm_pick(1.15, 1.3)


# ------------------------------------------------------------------ skirt
class Skirt(Func):
    """Hanging skirt shell from Z_WAIST down to a torn hem, in n pipe folds whose depth grows toward the
    hem; it trails behind (+Y) as the ghost glides forward. Thickness t."""

    def __init__(self, H, n, t, seed):
        self.H, self.n, self.t = float(H), int(n), float(t)
        self.nw = Noise2(1.0, seed)
        self.nh = Noise2(1.0, seed + 1)
        self.nj = Noise2(1.0, seed + 2)
        self.phase = 0.35
        lo, hi = np.array([-8.5, -7.5, H + 1.0]), np.array([8.5, 9.0, H + Z_WAIST + 1.0])
        super().__init__(self._d, lo, hi)

    def warp(self, th):
        """Fold phase: irregular spacing round the skirt."""
        c, s = np.cos(th), np.sin(th)
        return th + 0.2 * np.sin(2 * th + 1.0) + 0.1 * np.sin(3 * th + 2.0) + 0.22 * self.nw(c * 1.3 + 4.0, s * 1.3 + 4.0)

    def frac(self, z):
        return np.clip((Z_WAIST - z) / (Z_WAIST - 4.0), 0.0, 1.3)

    def gather(self, z):
        """0 above the waist, 1 a little below it: the folds open out under the narrow waist."""
        return _smoothstep(Z_WAIST - 2.2, Z_WAIST - 4.5, z)

    def radius(self, z, th):
        s = self.frac(z)
        g = self.gather(z)
        base = 1.85 + 0.4 * g + 1.9 * s ** 1.4
        p = 0.5 + 0.5 * np.cos(self.n * self.warp(th) + self.phase)
        A = (0.1 + 0.85 * s ** 1.1) * (0.3 + 0.7 * g)
        return base + A * (p ** 0.6 - 0.45)  # rounded ridges, narrow valleys

    def centre(self, z):
        ax, ay = _axis_xy(z)
        s = self.frac(z)
        return ax, ay + 0.9 * s * s  # the skirt trails behind

    def hem(self, th):
        """Hem height (above the base top) round the skirt: higher in front, fold ridges hanging lower as
        tongues, torn edge."""
        c, s = np.cos(th), np.sin(th)
        p = 0.5 + 0.5 * np.cos(self.n * self.warp(th) + self.phase)
        tongue = (1.3 + 0.8 * self.nh(c * 2.0 + 9.0, s * 2.0 + 9.0)) * _smoothstep(0.2, 0.75, p)  # blunt, not pointed
        jag = config.fdm_pick(0.16, 0.0) * self.nj(c * 4.0, s * 4.0)  # FDM: the fine tear would only leave shards
        return 4.7 - 1.3 * s - tongue + 0.5 * self.nh(c * 1.5, s * 1.5) + jag

    def _d(self, X, Y, Z):
        z = Z - self.H
        cx, cy = self.centre(z)
        dx, dy = X - cx, Y - cy
        rho = np.sqrt(dx * dx + dy * dy)
        th = np.arctan2(dy, dx)
        d_out = (rho - self.radius(z, th)) / 1.5
        # the hem height changes steeply round the tongues: scale the cut by its slope so it stays a distance
        e = 0.01
        dh = (self.hem(th + e) - self.hem(th - e)) / (2 * e) / np.maximum(rho, 0.5)
        d_hem = (self.hem(th) - z) / np.sqrt(1.0 + dh * dh)
        d = np.maximum(np.maximum(d_out, d_hem), z - Z_WAIST)
        # hollow under the hem, so the edge shows the cloth thickness: the cavity follows the folds inside
        # the shell wall and has a smooth domed ceiling a little above the hem
        if config.FDM:  # the hollow's rim and ceiling are too thin to slice at 0.4 mm: solid under the hem
            return d
        zc = 5.6 - 1.3 * np.sin(th) - 0.06 * (dx * dx + dy * dy)
        cav = smax(d_out + self.t, z - zc, 0.45)
        return smax(d, -cav, 0.15)

    def ridges(self, m=720):
        """Angles of the fold ridges (local maxima of the fold profile)."""
        th = np.linspace(-math.pi, math.pi, m, endpoint=False)
        p = np.cos(self.n * self.warp(th) + self.phase)
        i = np.nonzero((p > np.roll(p, 1)) & (p >= np.roll(p, -1)) & (p > 0.8))[0]
        return th[i]


def tatter_ops(sk, H, seed):
    """Tatters continuing each skirt tongue: a tapering strip streaming back and down to the floor."""
    rng = np.random.default_rng(seed)
    t = config.fdm_pick(0.78, 1.3)
    ops = []
    ridges = sorted(sk.ridges(), key=lambda a: float(sk.hem(np.array(a))))
    for th in ridges[:4]:  # the longest tongues reach the floor; the rest end in the torn hem
        zh = float(sk.hem(np.array(th)))
        r0 = float(sk.radius(np.array(zh + 0.4), np.array(th))) - t - 0.2  # rooted inside the cloth, not laid flush on it
        cx, cy = sk.centre(np.array(zh + 0.4))
        rad = np.array([math.cos(th), math.sin(th), 0.0])
        p0 = np.array([float(cx) + r0 * rad[0], float(cy) + r0 * rad[1], H + zh + 0.6])
        trail = np.array([0.0, 1.0, 0.0])  # streaming back
        reach = rng.uniform(1.6, 2.4)
        end = p0 + rad * reach * 0.8 + trail * rng.uniform(1.6, 2.8) * (0.7 - 0.3 * rad[1])
        end[2] = H + 0.25
        r_end = math.hypot(end[0], end[1] - 0.9)
        if r_end > 9.4:  # keep the tips on the base top
            k = 9.4 / r_end
            end[0], end[1] = end[0] * k, 0.9 + (end[1] - 0.9) * k
        pts = []
        for u in np.linspace(0.0, 1.0, 7):
            q = p0 + (end - p0) * u
            q[2] = p0[2] + (end[2] - p0[2]) * (1 - (1 - u) ** 1.6)  # falls steeply, then lies on the floor
            q += np.array([-rad[1], rad[0], 0.0]) * 0.35 * math.sin(math.pi * u * 1.5)  # a twist as it streams
            pts.append(q)
        w0 = rng.uniform(1.5, 1.8)
        for j in range(len(pts) - 1):
            a, b = pts[j], pts[j + 1]
            u0, u1 = j / (len(pts) - 1), (j + 1) / (len(pts) - 1)
            radial = _n(np.array([a[0], a[1] - 0.9, 0.0]))
            side = np.cross(radial, _n(b - a)) if abs(_n(b - a)[2]) > 0.3 else np.cross((0, 0, 1.0), _n(b - a))
            wa = w0 * (1 - 0.6 * u0 ** 1.3)
            wb = w0 * (1 - 0.6 * u1 ** 1.3) if j < len(pts) - 2 else config.r_feature(0.28)
            ops.append(("add", FlatCone(a, b, wa, wb, t, side=side, rr=0.3 * t), config.fdm_pick(0.15, 0.45) if j < 2 else 0.15))
    return ops


def mist_ops(H):
    """Three strands of mist twisting round each other inside the skirt, down to a pool on the floor."""
    ops = []
    for j in range(3):
        pts, rs = [], []
        for u in np.linspace(0.0, 1.0, 22):
            z = 0.6 + 16.0 * u
            a = 2 * math.pi * j / 3 + 2 * math.pi * 1.15 * u
            c = axis_pt(z)
            rr = 0.6 + 1.6 * (1 - u) ** 4
            pts.append(np.array([c[0] + rr * math.cos(a), c[1] + rr * math.sin(a), H + z]))
            rs.append(1.0 + 1.0 * (1 - u) ** 3)
        for k in range(len(pts) - 1):
            ops.append(("add", Cone(pts[k], pts[k + 1], rs[k], rs[k + 1]), 0.35))
    c0 = axis_pt(0.0)
    ops.append(("add", Ellipsoid(np.array([c0[0], c0[1], H + 0.15]), (5.0, 4.8, 0.8)), 1.0))  # the pool
    for j in range(3):  # spiral ridges swirled into the pool
        prev = None
        for u in np.linspace(0.0, 1.0, 14):
            a = 2 * math.pi * j / 3 + 2.6 * u
            rr = 1.6 + 4.0 * u
            p = np.array([c0[0] + rr * math.cos(a), c0[1] + rr * math.sin(a), H + 0.35 - 0.2 * u])
            if prev is not None:
                ops.append(("add", Cone(prev, p, 0.5 - 0.15 * u, 0.5 - 0.15 * u), 0.3))
            prev = p
    return ops


class Grave(Func):
    """Broken grave marker standing on the crypt floor behind the ghost: a rounded-top slab
    (local x across, z up from the base top) with its upper right corner snapped off on a slant.
    The bottom sinks 0.6 mm into the base so it fuses with the flagstones."""

    def __init__(self, cx, cy, H, w=1.7, t=0.55, top=5.6):
        self.cx, self.cy, self.H = float(cx), float(cy), float(H)
        self.w, self.t, self.top = float(w), float(t), float(top)
        R = self.w + 0.6
        lo = np.array([self.cx - R, self.cy - self.t - 1.0, self.H - 1.2])
        hi = np.array([self.cx + R, self.cy + self.t + 1.0, self.H + self.top + self.w + 1.0])
        super().__init__(self._d, lo, hi)

    def _d(self, X, Y, Z):
        x = X - self.cx
        y = np.abs(Y - self.cy) - self.t  # thickness
        z = Z - self.H  # height above the base top
        zt = self.top
        slab = np.maximum(np.abs(x) - self.w, -0.6 - z)  # straight sides down to the flagstones
        arch = np.sqrt(x * x + (z - zt) ** 2) - self.w  # rounded shoulders
        d2 = np.where(z > zt, arch, slab)
        # snap the upper right corner off on a slant, leaving a jagged break
        corner = 0.7 * (x - self.w * 0.9) + 0.7 * (z - (zt - 0.4))
        d2 = np.maximum(d2, corner)
        return np.maximum(d2, y)


# ------------------------------------------------------------------ upper body
def torso_ops(H):
    """Gaunt, stooped frame under the shroud."""
    Z = lambda x, y, z: np.array([x, y, H + z])
    ops = [("add", Ellipsoid(Z(0, 0.0, Z_WAIST - 0.6), (2.45, 1.95, 2.0)), 0.0),  # waist
           ("add", Ellipsoid(Z(0, -0.45, 20.3), (2.85, 2.05, 3.2), rot_matrix(-12, 0, 0)), 1.0),  # chest
           ("add", Ellipsoid(Z(0, 0.75, 21.8), (2.7, 1.9, 2.6), rot_matrix(-10, 0, 0)), 0.9),  # hunched upper back
           ("add", Cone(Z(0, -0.9, 24.0), Z(0, -1.3, 25.6), 1.25, 1.05), 0.6)]  # neck
    for sx in (-1, 1):
        ops.append(("add", Cone(Z(sx * 0.6, -1.1, 23.9), Z(sx * 3.3, -0.55, 23.3), 0.75, 0.8), 0.6))  # collarbone line
        ops.append(("add", Ellipsoid(Z(sx * 3.3, -0.45, 23.0), (0.85, 0.95, 0.8)), 0.5))  # shoulder point
        ops.append(("add", Ellipsoid(Z(sx * 1.55, 1.95, 22.0), (1.2, 0.65, 1.5), rot_matrix(-10, 0, sx * 12)), 0.6))  # shoulder blades
    return ops


class Hood(Func):
    """Cowl shell (local -Y forward) opened at the front: a rolled hem along the opening's edge, a deep
    interior; c the head centre, R its frame."""

    def __init__(self, c, R, t):
        self.c, self.R, self.t = np.asarray(c, float), np.asarray(R, float), float(t)
        P = lambda q: self.c + self.R @ np.asarray(q, float)
        self.outer = Ellipsoid(P((0, 0.2, 0.0)), (2.75, 3.0, 3.3), self.R)
        self.brim = Ellipsoid(P((0, -1.5, 1.45)), (2.3, 1.75, 1.7), self.R)  # soft brim overhanging the face
        self.back = Ellipsoid(P((0, 1.3, 1.2)), (2.1, 2.3, 2.2), self.R)  # cloth bagging at the back of the head
        self.drape = Ellipsoid(P((0, 0.9, -2.9)), (3.6, 3.0, 2.3), self.R)  # falls onto the shoulders
        self.open_ = Ellipsoid(P((0, -3.2, -0.85)), (1.75, 2.5, 2.55), self.R)
        self.cave = Ellipsoid(P((0, -1.0, config.fdm_pick(-1.0, -1.2))), config.fdm_pick((1.75, 2.05, 1.85), (1.6, 1.95, 1.65)), self.R)  # deep shadowed interior
        self.r_hem = config.fdm_pick(0.36, 0.52)
        lo, hi = self.outer.bbox()
        lo2, hi2 = self.drape.bbox()
        super().__init__(self._d, np.minimum(lo, lo2) - 1.0, np.maximum(hi, hi2) + 1.0)

    def _d(self, X, Y, Z):
        o = smin(smin(self.outer(X, Y, Z), self.brim(X, Y, Z), 0.8), self.back(X, Y, Z), 0.9)
        o = smin(o, self.drape(X, Y, Z), 0.9)
        op = self.open_(X, Y, Z)
        d = np.maximum(o, -op)
        d = np.maximum(d, -np.maximum(self.cave(X, Y, Z), -self.open_(X, Y, Z) - 0.9))
        hem = np.sqrt(o * o + op * op) - self.r_hem  # rolled hem along the opening's edge
        hem = np.maximum(hem, -self.cave(X, Y, Z) - 0.25)
        return np.minimum(d, hem)


def hood_ops(H):
    """Cowl. Returns (ops, info)."""
    c = np.array([0.0, -1.15, H + 28.75])
    R = rot_matrix(-14, 0, 0)
    ops = [("add", Hood(c, R, cloth_t()), 0.6)]
    return ops, {"c": c, "R": R}


def face_ops(c_head, R):
    """Skull-like face sunk in the hood: hollow orbits with ember points, gaunt cheeks, a gaping jaw."""
    c = c_head + R @ np.array([0, -0.4, -0.5])
    ops = skull_ops(c, pitch=-14, scale=0.64, jaw=True, decay_seed=None)
    for sx in (-1, 1):  # ember eyes deep in the orbits
        ops.append(("add", Sphere(c + R @ np.array([sx * 0.48, -1.2, -0.22]), config.r_feature(0.22)), 0.05))
    return ops


class Sleeve(Func):
    """Bell sleeve from the shoulder through the elbow to an open cuff, sagging into a droop under the
    forearm; the cuff is cut across, its edge softly rounded, the mouth open."""

    def __init__(self, sh, el, cuff, t):
        self.sh, self.el, self.cuff = (np.asarray(p, float) for p in (sh, el, cuff))
        self.d = _n(self.cuff - self.el)
        self.t = float(t)
        self.parts = [Cone(self.sh, self.el, 1.3, 1.2), Sphere(self.el, 1.22), Cone(self.el, self.cuff, 1.2, 1.85)]
        fa = self.cuff - self.el
        self.droop = Ellipsoid(self.el + fa * 0.62 + np.array([0, 0.25, -1.05]), (1.35, 1.0, 1.9),
                               _basis(np.array([0, 0, -1.0]) - self.d * (-self.d[2]), self.d))
        self.mouth = Cone(self.cuff - self.d * 1.8, self.cuff + self.d * 1.2, 0.55, 1.95 - self.t - 0.45)
        los, his = zip(*[p.bbox() for p in self.parts + [self.droop]])
        super().__init__(self._d, np.min(los, 0) - 1.0, np.max(his, 0) + 1.0)

    def _d(self, X, Y, Z):
        o = None
        for p in self.parts:
            v = p(X, Y, Z)
            o = v if o is None else smin(o, v, 0.5)
        o = smin(o, self.droop(X, Y, Z), 0.7)
        # cut square across the cuff, the cut face tilted so the droop hangs lower than the top
        dx, dy, dz = X - self.cuff[0], Y - self.cuff[1], Z - self.cuff[2]
        nrm = _n(self.d + np.array([0, 0, 0.35]))
        cut = dx * nrm[0] + dy * nrm[1] + dz * nrm[2] - 0.25
        outer = smax(o, cut, 0.3)
        m = self.mouth(X, Y, Z)
        return smax(outer, -m, 0.25)


def sleeve_ops(sx, H):
    """Sleeve ops, tatter ops and cuff info for the arm on side sx."""
    Z = lambda x, y, z: np.array([sx * x, y, H + z])
    sh, el, cuff = Z(3.5, -0.4, 23.0), Z(4.95, -2.95, 21.65), Z(4.15, -5.55, 22.75)
    t = cloth_t()
    sl = Sleeve(sh, el, cuff, t)
    ops = [("add", sl, 0.6)]
    det = []
    low = sl.droop.c - np.array([0, 0, sl.droop.rad[1] * 0.9])  # lowest point of the droop
    for j, (dx, dy, L) in enumerate(((0.3, 0.9, 3.0), (-0.25, 1.3, 3.6))):  # hanging, drawn back a little
        a = low + np.array([sx * dx * 0.5, 0.2 * j, 0.25])
        b = a + np.array([sx * dx, dy, -L])  # streaming back and down
        mid = (a + b) / 2 + np.array([sx * 0.35, -0.35, 0.2])
        side = np.array([1.0, 0.0, 0.0])
        det.append(("add", FlatCone(a, mid, 0.85, 0.62, t, side=side, rr=0.3 * t), 0.25))
        det.append(("add", FlatCone(mid, b, 0.62, config.r_feature(0.22), t, side=side, rr=0.3 * t), 0.1))
    return ops, det, {"cuff": cuff, "d": sl.d, "el": el, "sh": sh}


def hand_ops(sx, cuff, d):
    """Bony hand reaching out of the cuff: radius and ulna, carpals, metacarpals with knuckles, four
    three-jointed fingers (middle ones longest) ending in hooked claws, and a thumb; splayed, grasping."""
    rf = config.r_feature
    M = _basis(d, (0, 0, 1))  # columns: side, up, forward
    P = lambda q: cuff + M @ np.asarray(q, float)
    ops = []
    for s_, r in ((-1, 0.3), (1, 0.27)):  # radius and ulna, out of the dark of the cuff
        ops.append(("add", Cone(P((s_ * 0.3, 0.0, -1.4)), P((s_ * 0.25, 0.05, 0.75)), rf(r), rf(r)), 0.06))
        ops.append(("add", Sphere(P((s_ * 0.3, 0.05, 0.75)), rf(r * 1.25)), 0.06))
    ops.append(("add", Ellipsoid(P((0, 0.05, 1.15)), (0.72, 0.36, 0.42), M), 0.15))  # carpals
    ops.append(("add", Ellipsoid(P((0, 0.08, 1.75)), (0.82, 0.24, 0.62), M), 0.2))  # back of the hand
    lens = {0: (1.05, 0.72, 0.55), 1: (1.2, 0.82, 0.6), 2: (1.15, 0.8, 0.58), 3: (0.92, 0.62, 0.48)}
    for j, x in enumerate((-0.6, -0.2, 0.2, 0.6)):
        xi = x * sx  # index finger on the inner side
        k0 = P((xi, 0.12, 2.3))
        ops.append(("add", Cone(P((xi * 0.6, 0.12, 1.25)), k0, rf(0.22), rf(0.25)), 0.06))  # metacarpal
        ops.append(("add", Sphere(k0, rf(0.31)), 0.06))  # knuckle
        spread = xi * 0.32
        l1, l2, l3 = lens[j if sx > 0 else 3 - j]
        k1 = k0 + M @ (np.array([spread, 0.3, 1.0]) / np.linalg.norm([spread, 0.3, 1.0]) * l1)
        k2 = k1 + M @ (np.array([spread * 0.5, -0.45, 1.0]) / np.linalg.norm([spread * 0.5, -0.45, 1.0]) * l2)
        k3 = k2 + M @ (np.array([spread * 0.2, -1.0, 0.75]) / np.linalg.norm([spread * 0.2, -1.0, 0.75]) * l3)
        for a, b, ra, rb in ((k0, k1, 0.28, 0.25), (k1, k2, 0.25, 0.23), (k2, k3, 0.23, 0.21)):
            ops += [("add", Cone(a, b, rf(ra), rf(rb)), 0.05), ("add", Sphere(b, rf(rb) * 1.12), 0.05)]
        tip = k3 + M @ np.array([0, -0.75, 0.3])
        ops.append(("add", Cone(k3, tip, rf(0.22), _tip(0.07)), 0.04))  # hooked claw
    th0 = P((-sx * 0.78, -0.08, 1.15))  # thumb on the inner side (the frame's side axis is world +X)
    th1 = th0 + M @ np.array([-sx * 0.55, -0.4, 0.85])
    th2 = th1 + M @ np.array([-sx * 0.1, -0.55, 0.55])
    ops += [("add", Cone(th0, th1, rf(0.28), rf(0.25)), 0.06), ("add", Sphere(th1, rf(0.28)), 0.05),
            ("add", Cone(th1, th2, rf(0.25), rf(0.22)), 0.05),
            ("add", Cone(th2, th2 + M @ np.array([0, -0.55, 0.35]), rf(0.21), _tip(0.07)), 0.04)]
    return ops


# ------------------------------------------------------------------ cloth folds
def ridge(f, origins, dirs, r=0.32, out=0.13, groove=None, gr=0.11, k=0.22):
    """Soft fold standing `out` proud of the surface along points traced from origins along dirs, with an
    optional narrow valley beside it (offset vector `groove`)."""
    pts = []
    for o, d in zip(origins, dirs):
        p = first_hit(f, o, d, t_max=7.0)
        if p is not None:
            pts.append((p, _n(d)))
    for (a, da), (b, db) in zip(pts[:-1], pts[1:]):
        if np.linalg.norm(b - a) > 2.6:
            continue
        f.add(Cone(a - da * (r - out), b - db * (r - out), r), k=k)
        if groove is not None and not config.FDM:
            g = np.asarray(groove, float)
            f.sub(Cone(a + g + da * (gr - 0.05), b + g + db * (gr - 0.05), gr), k=0.08)


def drape_folds(f, H, hinfo, cuffs):
    """Folds of the upper shroud: drape folds from the shoulder points, sag folds from the armpits,
    catenary cowl folds across the chest and compression folds at the elbows."""
    ctr = lambda z: np.array([axis_pt(z)[0], axis_pt(z)[1], H + z])
    lines = []  # (side, azimuth at the top, z top, azimuth at the bottom, z bottom); azimuth from the front
    for sx in (-1, 1):
        for a0, z0, a1, z1 in ((62, 22.6, 30, 17.4), (78, 22.2, 55, 17.6), (94, 21.0, 82, 17.8),  # front drape folds
                               (118, 22.4, 148, 17.6), (100, 21.8, 118, 17.8), (140, 22.8, 162, 18.0)):  # from the shoulder blades
            lines.append((sx, a0, z0, a1, z1))
    for sx, a0, z0, a1, z1 in lines:
        n = 7
        os_ = [ctr(z0 + (z1 - z0) * u) for u in np.linspace(0, 1, n)]
        ds = [(sx * math.sin(math.radians(a0 + (a1 - a0) * u)), -math.cos(math.radians(a0 + (a1 - a0) * u)), 0.0)
              for u in np.linspace(0, 1, n)]
        ridge(f, os_, ds, r=0.3, out=0.12)
    # catenary cowl folds hanging across the chest below the face
    for z0, sag, span in ((24.4, 0.9, 1.9), (23.4, 1.5, 2.3), (22.4, 2.0, 2.5)):
        os_, ds = [], []
        for u in np.linspace(-1, 1, 9):
            z = z0 - sag * (1 - u * u)
            c = ctr(z)
            os_.append(c)
            ds.append((u * span / 3.0, -1.0, 0.1))
        ridge(f, os_, ds, r=0.36, out=0.15)
    # compression folds at the elbows and over the forearm
    for sx, ci in cuffs:
        sh, el, cuff = ci["sh"], ci["el"], ci["cuff"]
        for (p, ax, a0, a1) in ((el + (sh - el) * 0.18, sh - el, 40, 200), (el + (cuff - el) * 0.2, cuff - el, -20, 160),
                                (el + (cuff - el) * 0.42, cuff - el, 10, 130)):
            ax = _n(ax)
            u = _n(np.cross(ax, (0, 0, 1)))
            v = np.cross(u, ax)
            os_ = [p - ax * 0.15 * (i - 2) for i in range(5)]
            ds = [math.cos(a) * v + math.sin(a) * u * sx for a in np.radians(np.linspace(a0, a1, 5))]
            ridge(f, [p] * 5, ds, r=0.28, out=0.11)
        # a long drape fold along the top of the forearm
        ax = _n(cuff - el)
        os_ = [el + (cuff - el) * u for u in np.linspace(0.15, 0.85, 5)]
        ridge(f, os_, [np.array([0, 0, 1.0]) - ax * ax[2]] * 5, r=0.3, out=0.12)


# ------------------------------------------------------------------ surface
def cloth_pass(f, H, seed, band=0.6):
    """Soft crumple and a fine weave over the cloth; the mist below the hem stays smooth and billowing."""
    idx = np.nonzero(np.abs(f.d) < band)
    X = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    n1, n2, n3 = Noise3(1.6, seed), Noise3(0.35, seed + 1), Noise3(2.4, seed + 2)
    crumple = 0.06 * n1(X[:, 0], X[:, 1], X[:, 2])
    weave = 0.018 * n2(X[:, 0], X[:, 1], X[:, 2])
    z = X[:, 2] - H
    ax, ay = _axis_xy(z)
    rho = np.hypot(X[:, 0] - ax, X[:, 1] - ay)
    mist = _smoothstep(7.5, 4.0, z) * _smoothstep(2.6, 1.4, rho) + _smoothstep(1.3, 0.4, z) * _smoothstep(3.2, 4.2, rho)
    billow = 0.14 * n3(X[:, 0] * 0.8, X[:, 1] * 0.8, X[:, 2] * 0.4)
    f.d[idx] = (f.d[idx] + (1 - mist) * (crumple + weave) + mist * billow).astype(np.float32)


# ------------------------------------------------------------------ model
def build(seed=65):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.11)
    ops = torso_ops(H)
    hood, hinfo = hood_ops(H)
    ops += hood
    tatters, cuffs = [], []
    for sx in (-1, 1):
        o, d, cinfo = sleeve_ops(sx, H)
        ops += o
        tatters += d
        cuffs.append((sx, cinfo))
    sk = Skirt(H, 9, cloth_t(), seed)
    ops.append(("add", sk, 0.5))
    tatters += tatter_ops(sk, H, seed + 3)
    mist = mist_ops(H)
    hands = []
    for sx, ci in cuffs:
        hands += hand_ops(sx, ci["cuff"], ci["d"])
    face = face_ops(hinfo["c"], hinfo["R"])
    grave = [("add", Grave(-7.0, -4.0, H), 0.3)]  # broken marker at the rear left of the crypt floor
    allops = ops + tatters + mist + hands + face + grave
    los, his = zip(*[p.bbox() for op, p, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.0, np.max(his, 0) + 1.0
    lo[2] = max(lo[2], H - 1.0)
    f = Field(lo, hi, h)
    f.apply_ops(mist + ops)
    drape_folds(f, H, hinfo, cuffs)
    f.apply_ops(tatters)
    cloth_pass(f, H, seed)
    for op, p, k in face + hands + grave:
        f.apply(p, op, k)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    global HEAD_TOP
    top = f.surface_point(hinfo["c"] + np.array([0, 0.3, 0]), (0, 0, 1), t_max=8.0)
    HEAD_TOP = float(top[2] - H) if top is not None else None
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + m_body


def measure_height(m):
    """Crown of the hood above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ghost.py",
#  "items": [
#   {"id": "detail:ghost", "name": "Ghost", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 33.0, "preview": "dnd-minis/previews/detail/ghost.jpg", "hp": 45, "armor_class": 11, "challenge": 4.0, "stat_block": "Ghost (SRD 5.1)", "engraved": "HP 45",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["necrotic"],
#     "environment": ["arctic", "desert", "ethereal-plane", "forest", "grassland", "hills", "jungle", "mountain", "ruins", "shadowfell", "swamp", "temple", "tomb", "underdark", "urban", "water"],
#     "features": ["bones", "claws", "ethereal", "eyes glowing", "hood", "shroud"],
#     "immunity": ["cold", "necrotic", "poison"],
#     "pose": ["gliding"],
#     "race": ["ghost"],
#     "resistance": ["acid", "bludgeoning", "fire", "lightning", "piercing", "slashing", "thunder"],
#     "role": ["spirit"]}}
#  ]}
# ///
