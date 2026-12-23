"""Twig Blight, Small, 25 mm base: a hunched dead-wood creature tearing its root-feet out of a forest floor.

The trunk and limbs are ropes of twisted, intertwined stems wound round a thinner core, with dark crevices
between the stems. Every stem is a tapering branch with furrowed bark (ridged-noise fissures laid out in the
stem's own cylindrical coordinates, so they run lengthwise and follow the twist), with knots with sunken eyes,
gnarled burls at the hips, shoulders, knees, elbows and wrists, and side twigs that fork off through a swollen
branch collar. Living twigs taper to points; dead ones end in snapped stubs, sawn off at a slant with a
splinter standing proud. Root tendrils wind diagonally over the belly, chest and small of the back. Each foot
flares into a root collar and splays into arched roots that fork and dive into heaped soil. The right arm is
raised and the left reaches low; each hand has five twig claws of straight internodes that kink at swollen
nodes and taper to hooked points. The head is a knotted burl on a split stump, its grain running up round
the skull: a heavy gnarled brow over two deep hollow knothole eye sockets with rolled lips, a jagged split of
a mouth with splinter teeth, a snapped stub of a nose, and a cleft crown whose two lobes sprout six forked,
swept-back twigs (two snapped). Roots wrap the back of the skull and the cheeks; dry leaves cling to the
crown and a shoulder; on the earth base lie fallen leaves, a forked broken twig with a splintered end, an
acorn and pebbles.

Conventions: millimetres, Z up, the blight faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, OpList, Prim, Sphere, frame, rot_matrix

META = {"name": "Twig Blight", "diam": 25.0, "size": "S", "height": 21.0, "color": (138, 112, 82)}
TAGS = {"category": "monster", "race": "twig blight", "creature_type": "plant", "role": "monster",
        "weapons": [], "gear": [], "armor": "none", "features": ["claws", "twigs", "bark", "hunched"], "pose": "tearing free"}


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _rf(r):
    return config.r_feature(r)


def _rmin():
    """Smallest stem radius away from a tip."""
    return config.fdm_pick(0.37, 0.62)


def _rtip():
    """Radius at the very point of a twig, thorn or splinter."""
    return config.fdm_pick(0.12, 0.51)


def _rend():
    """Radius a living twig thins to before its drawn-out point."""
    return config.fdm_pick(0.3, 0.62)


def _collar(ops, c, d, rp, r0, k=0.14, disp=None):
    """Branch collar: a short flare from inside the parent stem out along d, blending the child into it
    (instead of a ball knob)."""
    a = c - d * rp * 0.2
    b = c + d * (rp + r0 * 1.1)
    p = Cone(a, b, r0 * 1.55, r0 * 1.02)
    ops.add(Displace(p, disp, 0.03) if disp is not None else p, k)


def _basis(d):
    """Rotation whose local z is d."""
    return np.stack(frame(d), 1)


def _spline(pts, n_per=6):
    """Catmull-Rom spline through pts."""
    P = np.asarray(pts, float)
    P = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]])
    out = []
    for i in range(1, len(P) - 2):
        p0, p1, p2, p3 = P[i - 1], P[i], P[i + 1], P[i + 2]
        for t in np.linspace(0, 1, n_per, endpoint=False):
            out.append(0.5 * ((2 * p1) + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t
                              + (-p0 + 3 * p1 - 3 * p2 + p3) * t ** 3))
    out.append(P[-2])
    return np.array(out)


def _arc(path):
    L = np.concatenate([[0.0], np.cumsum(np.linalg.norm(np.diff(path, axis=0), axis=1))])
    return L / max(L[-1], 1e-9)


def _frames(path):
    """Parallel-transport frames (U, V, T) along a polyline."""
    T = np.gradient(path, axis=0)
    T /= np.linalg.norm(T, axis=1, keepdims=True)
    u, _v, _w = frame(T[0])
    us, vs = [], []
    for t in T:
        u = u - np.dot(u, t) * t
        u /= np.linalg.norm(u)
        us.append(u)
        vs.append(np.cross(t, u))
    return np.array(us), np.array(vs), T


def _first_surface(f, origin, direction, t_max=4.0):
    """First exit from the solid walking out from origin (inside) along direction (Field.surface_point gives
    the last one, which can land on a neighbouring limb)."""
    d = _n(direction)
    ts = np.arange(0.0, t_max, f.h * 0.5)
    vals = f.sample(np.asarray(origin, float) + ts[:, None] * d)
    idx = np.nonzero((vals[:-1] < 0) & (vals[1:] >= 0))[0]
    if len(idx) == 0:
        return None
    i = idx[0]
    t = ts[i] + (ts[i + 1] - ts[i]) * vals[i] / (vals[i] - vals[i + 1])
    return np.asarray(origin, float) + t * d


def _chain(ops, path, radii, k, disp=None, amp=0.0):
    for i in range(len(path) - 1):
        p = Cone(path[i], path[i + 1], radii[i], radii[i + 1])
        ops.add(Displace(p, disp, amp) if disp is not None else p, k)


class Inter(Prim):
    """Hard intersection of two primitives; bounded by the second."""

    def __init__(self, a, b):
        self.a, self.b = a, b

    def bbox(self):
        return self.b.bbox()

    def __call__(self, X, Y, Z):
        return np.maximum(self.a(X, Y, Z), self.b(X, Y, Z))


class BarkStem:
    """Furrowed bark on one segment of a stem: ridged noise sampled in the stem's own cylindrical coordinates
    (angle about the parallel-transported frame, arc length stretched along the axis), so the fissures run along
    the stem, follow its twist and carry on seamlessly from one segment to the next."""

    def __init__(self, noise, fine, a, U, V, T, s0, rho, amp, off):
        self.noise, self.fine, self.a = noise, fine, np.asarray(a, float)
        self.U, self.V, self.T = U, V, T
        self.s0, self.rho, self.amp, self.off = s0, rho, amp, off

    def __call__(self, X, Y, Z):
        dx, dy, dz = X - self.a[0], Y - self.a[1], Z - self.a[2]
        U, V, T = self.U, self.V, self.T
        x = dx * U[0] + dy * U[1] + dz * U[2]
        y = dx * V[0] + dy * V[1] + dz * V[2]
        z = dx * T[0] + dy * T[1] + dz * T[2]
        th = np.arctan2(y, x)
        o = self.off
        n = self.noise(np.cos(th) * self.rho + o[0], np.sin(th) * self.rho + o[1], (self.s0 + z) * 0.2 + o[2])
        fis = np.clip(1.0 - np.abs(n) / 0.22, 0.0, None) ** 2               # V-section fissures where n crosses 0
        return self.amp * (fis - 0.3 * n) + self.fine(X, Y, Z)


class Wood:
    """Collects the dead-wood parts of the figure in phases: `add` (stems, applied and cleared by flush),
    `cut` (the saw-cuts of snapped ends) and `fine` (splinters that must survive the cuts)."""

    def __init__(self, rng, bark, stem_noise):
        self.rng, self.bark, self.stem_noise = rng, bark, stem_noise
        self.add, self.cut, self.fine = OpList(), OpList(), OpList()

    def stem(self, path, radii, k):
        """Chain of tapered segments along path with furrowed bark."""
        U, V, T = _frames(path)
        L = np.concatenate([[0.0], np.cumsum(np.linalg.norm(np.diff(path, axis=0), axis=1))])
        off = self.rng.uniform(0, 30, 3)
        for i in range(len(path) - 1):
            r = 0.5 * (radii[i] + radii[i + 1])
            amp = float(np.clip(0.12 * r, 0.035, 0.1))
            fn = BarkStem(self.stem_noise, self.bark, path[i], U[i], V[i], T[i], L[i], 0.55 + 0.6 * r, amp, off)
            self.add.add(Displace(Cone(path[i], path[i + 1], radii[i], radii[i + 1]), fn, amp * 1.35 + 0.04), k)

    def flush(self, f):
        f.apply_ops(self.add.ops)
        self.add = OpList()

    def branch(self, pts, r0, r1=None, n_per=5, p=0.8, end="point", k=0.08, tip_len=None):
        """Tapering branch through pts, radius r0 -> r1, ending in a point, a snapped stub or nothing."""
        path = _spline(pts, n_per) if n_per > 1 else np.asarray(pts, float)
        s = _arc(path)
        rm = _rmin() if end != "point" else min(_rmin(), _rend())
        r1 = rm if r1 is None else max(r1, rm)
        r = np.maximum(r1 + (r0 - r1) * (1 - s) ** p, rm)
        self.stem(path, r, k)
        T = _n(path[-1] - path[-2])
        if end == "point":
            # the point is drawn out over several radii, bending slightly on, and ends sharp (not a ball)
            L = tip_len if tip_len is not None else max(2.6 * r[-1], 0.8)
            T2 = _n(T + (T - _n(path[-2] - path[-3])) * 1.5) if len(path) > 2 else T
            m = path[-1] + T * L * 0.6
            rmid = max(r[-1] * 0.92, config.fdm_pick(0.28, 0.56))
            self.add.add(Cone(path[-1], m, r[-1], rmid), 0.04)
            self.add.add(Cone(m, m + T2 * L * 0.4, rmid, _rtip()), 0.02)
        elif end == "snap":
            self.snap(path[-1], T, r[-1])
        return path, r

    def snap(self, e, T, r):
        """Broken-off end: the stem is sawn off by a slanted plane and splinters stand proud of the break."""
        rng = self.rng
        u, v, _ = frame(T)
        a = rng.uniform(0, 2 * math.pi)
        tilt = _n(T + (u * math.cos(a) + v * math.sin(a)) * rng.uniform(0.35, 0.75))
        # the slanted saw-cut, confined to a sleeve round this stem's end so it never shaves a neighbour
        self.cut.sub(Inter(Box(e + tilt * r * 0.8, (r * 2.2, r * 2.2, r * 0.8), 0.0, _basis(tilt)),
                           Cone(e - T * r * 1.2, e + T * r * 2.2, r * 1.45)), 0.1)
        ns = 1
        rs = max(config.fdm_pick(0.44, 0.62), r * 0.45)
        for j in range(ns):
            b = a + math.pi * 0.5 + 2 * math.pi * j / ns + rng.uniform(-0.4, 0.4)
            q = u * math.cos(b) + v * math.sin(b)
            rho = r - rs * 0.8
            t = -rho * np.dot(q, tilt) / np.dot(T, tilt)               # where the cut plane crosses this radius
            base = e + q * rho + T * (t - 0.55)
            tip = e + q * (rho + 0.05) + T * (t + rng.uniform(0.35, 0.6))
            self.fine.add(Cone(base, tip, rs, _rtip()), 0.03)

    def fork(self, path, r, t, d, L, ratio=0.68, end="point", bend=(0, 0, 0), n_per=4, p=0.85):
        """Side branch leaving the parent at fraction t through a swollen branch collar."""
        i = int(round(t * (len(path) - 1)))
        i = min(max(i, 1), len(path) - 2)
        c, rp = path[i], r[i]
        d = _n(d)
        bend = np.asarray(bend, float)
        r0 = max(rp * ratio, _rend() if end == "point" else _rmin())
        _collar(self.add, c, d, rp, r0, 0.12, self.bark)                              # branch collar
        pts = [c + d * rp * 0.3, c + d * (rp + L * 0.45) + bend * 0.35, c + d * (rp + L) + bend]
        return self.branch(pts, r0, None, n_per, p, end, 0.07)

    def bundle(self, pts, rc0, rc1, n_str, turns, phase, n_per=7, k=0.09, rs=0.5, off=0.74):
        """Rope of n_str stems twisted round a thinner core (radius rc0 -> rc1 overall)."""
        rng = self.rng
        path = _spline(pts, n_per)
        U, V, _T = _frames(path)
        s = _arc(path)
        rc = rc0 + (rc1 - rc0) * s
        core = np.maximum(rc * 0.62, _rmin())
        _chain(self.add, path, core, k, self.bark, 0.04)
        out = []
        for j in range(n_str):
            w = rng.uniform(0, 2 * math.pi)
            ph = phase + 2 * math.pi * j / n_str + 2 * math.pi * turns * s + 0.22 * np.sin(2 * math.pi * 1.5 * s + w)
            g = config.fdm_pick(1.0, 0.0)                                         # FDM: keep the strands packed
            o = rc * off * (1 + (0.1 + 0.06 * g) * np.sin(2 * math.pi * 2.0 * s + w * 1.7) + 0.08 * g * np.sin(2 * math.pi * 4.3 * s + w))
            sp = path + o[:, None] * (U * np.cos(ph)[:, None] + V * np.sin(ph)[:, None])
            swell = 1 + 0.14 * g * np.sin(2 * math.pi * 2.6 * s + w * 2.3) ** 2      # gnarled: stems swell and pinch
            r = np.maximum(rc * rs * rng.uniform(0.88, 1.1) * swell, _rmin())
            self.stem(sp, r, 0.05)
            out.append((sp, r))
        return path, rc, out


def _leaf(ops, c, normal, axis, size, curl, disp=None):
    """Withered leaf: three lobes either side of a midrib, curled about the midrib."""
    nrm = _n(normal)
    ax = _n(np.asarray(axis, float) - np.dot(axis, nrm) * nrm)
    side = np.cross(nrm, ax)
    t = config.fdm_pick(0.34, 0.55)
    ops.add(Cone(c - ax * size * 0.95, c + ax * size * 1.05, config.fdm_pick(0.3, 0.5), _rf(0.18)), 0.05)  # midrib / stem
    for j, (fa, w) in enumerate(((-0.45, 0.42), (0.05, 0.5), (0.55, 0.36))):
        for sx in (-1, 1):
            n2 = _n(nrm + side * sx * curl)
            s2 = _n(np.cross(n2, ax)) * sx
            if np.dot(s2, side * sx) < 0:
                s2 = -s2
            q = c + ax * size * fa + s2 * size * w * 0.75 + nrm * size * curl * 0.25
            R = np.stack([ax, s2, n2], 1)
            e = Ellipsoid(q, (size * 0.42, size * w * 0.85, t), R)
            ops.add(Displace(e, disp, 0.04) if disp is not None else e, 0.12)


def build(seed=61):
    rng = np.random.default_rng(seed)
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.076, 0.086))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 23.0), h)
    n1 = Noise3(0.5, seed + 1)
    n2 = Noise3(1.4, seed + 2)
    n3 = Noise3(0.25, seed + 3)
    n4 = Noise3(0.75, seed + 4)

    def bark(X, Y, Z):
        return 0.025 * n1(X, Y, Z) + 0.015 * n3(X, Y, Z)

    def knot(X, Y, Z):
        return 0.08 * n2(X, Y, Z) + 0.04 * n1(X, Y, Z)

    def burl(X, Y, Z):
        return 0.12 * n4(X, Y, Z) + 0.05 * n1(X, Y, Z) + 0.02 * n3(X, Y, Z)

    n5 = Noise3(0.3, seed + 5)
    W = Wood(rng, bark, n5)
    g = H + 0.15
    up = np.array([0.0, 0.0, 1.0])

    # --------------------------------------------------------------- skeleton points
    pelvis = np.array([0.0, 0.6, H + 8.6])
    chest = np.array([0.0, -1.3, H + 12.6])
    neck = np.array([0.0, -2.6, H + 14.4])
    hc = np.array([0.0, -4.0, H + 15.6])
    hdir = _n(np.array([0.0, -1.0, -0.25]))          # face direction: forward, slightly down
    hu = _n(up - hdir * hdir[2])
    hs = np.cross(hu, hdir)                            # head's left (+x)
    Rh = np.stack([hs, hu, hdir], 1)
    legs = {1: [(1.3, 0.4, H + 8.2), (2.6, -1.8, H + 5.2), (2.9, -3.4, g + 0.9)],
            -1: [(-1.3, 0.9, H + 8.2), (-2.5, 1.9, H + 4.6), (-2.9, 3.7, g + 0.9)]}
    arms = {-1: [(-2.2, -1.2, H + 12.8), (-4.6, -0.6, H + 15.0), (-5.6, -2.6, H + 17.4)],
            1: [(2.2, -1.1, H + 12.6), (4.4, -2.4, H + 10.8), (5.2, -5.2, H + 9.2)]}

    # =============================================================== phase A: stems, head burl, roots, crown
    trunk, trunk_rc, _ = W.bundle([pelvis + (0, 0.5, -0.6), pelvis, 0.5 * (pelvis + chest) + (0, 0.25, 0), chest, neck],
                                  1.85, 1.1, 5, 0.8, 0.3, 8, 0.12)
    W.add.add(Displace(Ellipsoid(pelvis + (0.25, -0.3, 0.1), (1.5, 1.2, 1.15)), knot, 0.1), 0.4)       # hip burl
    W.add.add(Displace(Ellipsoid(chest + (0, 0.35, 0.25), (2.1, 1.4, 1.4)), knot, 0.1), 0.5)           # shoulder burl
    limb_paths = []
    for sx, (hip, kn, ft) in legs.items():
        p, rc, _ = W.bundle([hip, kn, ft], 1.2, 0.66, 3, 1.1 * sx, 1.0 + sx, 7)
        limb_paths.append((p, rc))
        W.add.add(Displace(Ellipsoid(kn, (0.95, 0.9, 0.85)), knot, 0.1), 0.25)                         # knee burl
    for sx, (sh, el, wr) in arms.items():
        p, rc, _ = W.bundle([sh, el, wr], 0.98, config.fdm_pick(0.5, 0.6), 3, -1.0 * sx, 0.4 + sx, 7)
        limb_paths.append((p, rc))
        W.add.add(Displace(Ellipsoid(el, (0.72, 0.72, 0.68)), knot, 0.08), 0.2)                       # elbow burl
        W.add.add(Displace(Ellipsoid(wr, (0.66, 0.66, 0.62)), knot, 0.06), 0.15)                      # wrist burl
        W.add.add(Displace(Ellipsoid(sh, (1.0, 0.95, 0.95)), knot, 0.08), 0.3)                        # shoulder burl

    # head: a lumpy burl on a split stump, its grain running up round the skull
    def grain(X, Y, Z):
        dx, dy, dz = X - hc[0], Y - hc[1], Z - hc[2]
        th = np.arctan2(dx * hs[0] + dy * hs[1] + dz * hs[2], dx * hdir[0] + dy * hdir[1] + dz * hdir[2])
        lz = dx * hu[0] + dy * hu[1] + dz * hu[2]
        n = n5(np.cos(th) * 1.5 + 7.0, np.sin(th) * 1.5 + 3.0, lz * 0.22)
        fis = np.clip(1.0 - np.abs(n) / 0.22, 0.0, None) ** 2
        # cross-checks: shorter cracks running across the grain break the bark into plates
        m = n5(np.cos(th) * 3.2 + 1.0, np.sin(th) * 3.2 + 11.0, lz * 0.9 + 4.0)
        chk = np.clip(1.0 - np.abs(m) / 0.26, 0.0, None) ** 2 * np.clip(0.4 + n * 2.0, 0.0, 1.0)
        return config.fdm_pick(0.16, 0.15) * (fis + config.fdm_pick(0.6, 0.0) * chk - 0.35 * n) + burl(X, Y, Z)

    def gnarl(X, Y, Z):                                     # brow, cheeks, chin: bark plus knobbly burl growth
        return grain(X, Y, Z) + config.fdm_pick(0.1, 0.0) * n2(X, Y, Z)

    W.add.add(Displace(Ellipsoid(hc, (1.85, 2.0, 2.1), Rh), grain, 0.36), 0.7)
    W.add.add(Displace(Ellipsoid(hc - hdir * 0.9 + hu * 0.5, (1.7, 1.6, 1.5), Rh), grain, 0.32), 0.5)   # back of the stump
    for _ in range(7):                                                                                # burl lumps
        while True:
            d = _n(rng.normal(0, 1, 3))
            if np.dot(d, hdir) < 0.2 and np.dot(d, hu) > -0.5:
                break
        rr = rng.uniform(0.45, 0.7)
        W.add.add(Displace(Sphere(hc + d * (1.75 - rr * 0.35) * np.array([1.0, 1.05, 1.05]), rr), grain, 0.32), 0.3)
    for a in (-1.1, -0.35, 0.4, 1.15):                                                                # heavy gnarled brow
        q = hc + hdir * 1.45 + hs * a + hu * (0.98 + 0.1 * abs(a) + rng.uniform(-0.06, 0.06))
        W.add.add(Displace(Ellipsoid(q, (0.8, 0.34, 0.5), Rh @ rot_matrix(0, 0, 14 * a)), gnarl, 0.42), 0.28)
    for sx in (-1, 1):                                                                                # cheekbones
        W.add.add(Displace(Ellipsoid(hc + hdir * 1.2 + hs * sx * 1.15 - hu * 0.45, (0.5, 0.35, 0.4), Rh), gnarl, 0.42), 0.3)
    W.add.add(Displace(Ellipsoid(hc + hdir * 1.15 - hu * 1.55, (0.95, 0.55, 0.6), Rh), gnarl, 0.42), 0.3)  # chin
    # nose: a snapped stub of a branch between the eyes
    W.branch([hc + hdir * 1.2 + hu * 0.55, hc + hdir * 2.15 + hu * 0.2 + hs * 0.08, hc + hdir * 2.55 - hu * 0.05 + hs * 0.15],
             0.55, 0.42, 4, 0.9, config.fdm_pick("snap", "none"), 0.12)

    # crown: six twigs from the two lobes of the split stump top, sweeping up and back
    crown = [(1, 0.5, 0.1, 1.0, 4.5, "point"), (1, 1.25, 0.5, 0.6, 3.6, "point"), (1, 0.3, 0.85, 0.8, 2.4, "snap"),
             (-1, 0.6, 0.0, 1.0, 4.8, "point"), (-1, 1.3, 0.6, 0.5, 3.4, "point"), (-1, 0.2, 0.95, 0.7, 2.2, "snap")]
    crown_tips, crown_forks = [], []
    for j, (sx, lat, bk, upw, L, end) in enumerate(crown):
        base = hc + hu * 1.35 - hdir * (0.35 + 0.35 * bk) + hs * sx * (0.8 + 0.25 * lat)
        d = _n(hs * sx * lat * 0.55 - hdir * bk + hu * upw)
        bend = _n(d - hdir * 0.45 + hs * sx * 0.15)
        pts = [base, base + d * L * 0.4, base + d * L * 0.72 + bend * 0.25, base + bend * L]
        path, r = W.branch(pts, 0.82, None, 5, 1.0, end, 0.12)
        crown_tips.append(path[-1])
        if end == "point":
            fd = d + hs * sx * 0.9 + hdir * 0.25 + rng.normal(0, 0.15, 3)
            fp, fr = W.fork(path, r, 0.42, fd, 1.6 if j % 3 == 0 else 1.2, ratio=0.72, bend=hu * 0.35)
            crown_forks.append(fp[-1])
            if L > 4.0:                                                                               # a second, smaller fork
                W.fork(path, r, 0.7, d - hs * sx * 0.9 - hdir * 0.3, 0.9, ratio=0.7, bend=hu * 0.2)

    # shoulder spurs: dead branches snapped off behind the shoulders, and a living twig off the upper back
    for sx in (-1, 1):
        b = chest + np.array([sx * 1.0, 1.0, 0.3])
        W.branch([b, b + np.array([sx * 0.7, 0.8, 1.0]), b + np.array([sx * 1.3, 1.5, 1.9])], 0.6, 0.48, 4, 0.9, "snap", 0.1)
    b = chest + np.array([0.3, 1.3, -1.0])
    W.branch([b, b + np.array([0.5, 1.1, 0.6]), b + np.array([0.9, 2.1, 1.5])], 0.62, None, 4, 1.0, "point", 0.1)

    # root feet: a root collar flaring from the ankle into arched roots that fork and dive into the soil
    feet = {1: (np.array(legs[1][2]), (0.15, -1.0)), -1: (np.array(legs[-1][2]), (-0.25, -1.0))}
    for sx, (ft, fw) in feet.items():
        fw = _n(np.array([fw[0], fw[1], 0.0]))
        sd = np.array([-fw[1], fw[0], 0.0])
        W.add.add(Displace(Ellipsoid(ft - up * 0.35, (1.0, 1.0, 0.75)), knot, 0.08), 0.3)          # root collar
        for j, (a, L, arch) in enumerate(((-0.95, 2.6, 0.25), (-0.3, 3.2, 0.45), (0.3, 3.0, 0.3),
                                          (0.95, 2.4, 0.2), (3.1, 2.0, 0.15))):
            d = _n(fw * math.cos(a) + sd * math.sin(a))
            p1 = ft + d * L * 0.35 + up * (arch - 0.45)
            p2 = ft + d * L * 0.75 + up * (arch * 0.5 - 0.6)
            p3 = ft + d * L + rng.normal(0, 0.15, 3) * (1, 1, 0)
            p3[2] = H - 0.35                                                       # root tip goes into the soil
            p1[2] = max(p1[2], H + 0.45)
            p2[2] = max(p2[2], H + 0.3)
            path, r = W.branch([ft + d * 0.2 - up * 0.2, p1, p2, p3], 0.62, 0.36, 4, 0.8, "none", 0.12)
            W.add.add(Displace(Ellipsoid(np.array([p3[0], p3[1], H + 0.05]), (0.75, 0.65, 0.32),
                                         rot_matrix(0, 0, rng.uniform(0, 180))), knot, 0.08), 0.2)    # soil heap
            if j in (1, 2):                                                        # a rootlet forking off
                i = int(len(path) * 0.5)
                rd = _n(d + sd * (0.9 if j == 1 else -0.9))
                q0 = path[i]
                q1 = q0 + rd * 1.3
                q1[2] = H - 0.3
                W.add.add(Ellipsoid(q0 + rd * r[i] * 0.7, (0.45, 0.45, 0.35), _basis(rd)), 0.1)
                W.branch([q0, q0 + rd * 0.7 + up * 0.05, q1], max(r[i] * 0.7, _rmin()), None, 4, 0.8, "none", 0.07)
        # a torn-up root tendril trailing from the heel
        b = ft - fw * 0.4
        e = b - fw * 2.4 + sd * sx * 1.2
        e[2] = H - 0.3
        W.branch([b, b - fw * 1.0 + sd * sx * 0.4 + up * -0.4, e], 0.45, None, 5, 0.8, "none", 0.1)

    # twig claws: three segments kinking at swollen nodes, tapering to hooked points
    claw_dirs = {
        -1: [(-0.3, -0.6, 1.0), (-0.75, -0.4, 0.9), (0.3, -0.75, 0.8), (-1.1, -0.1, 0.6), (0.75, -0.9, 0.3)],
        1: [(0.05, -1.0, 0.1), (0.7, -0.9, 0.05), (-0.55, -0.95, 0.05), (1.1, -0.55, -0.1), (-0.8, -0.55, -0.45)],
    }
    curl_to = {-1: np.array([0.0, -1.0, 0.0]), 1: _n(np.array([0.0, -0.4, -0.7]))}
    rm = _rmin()
    for sx, dirs in claw_dirs.items():
        wr = np.array(arms[sx][2])
        for j, d in enumerate(dirs):
            d = _n(d)
            L = (3.8 if j < 4 else 2.6) * rng.uniform(0.9, 1.1)
            c = curl_to[sx]
            node = wr + d * 0.2
            pts = [node]
            for k_, frac in enumerate((0.3, 0.26, 0.2)):                           # straight internodes, kinked
                d = _n(d + c * (0.3 + 0.4 * k_) + rng.normal(0, 0.15, 3))
                node = node + d * L * frac
                pts.append(node)
            rads = np.maximum(np.array([0.5, 0.44, 0.38, 0.33]), min(rm, _rend()))
            W.stem(np.array(pts), rads, 0.05)
            for q, rq in zip(pts[1:3], rads[1:3]):
                W.add.add(Displace(Ellipsoid(q, (rq * 1.16, rq * 1.16, rq * 1.05)), knot, 0.04), 0.07)  # swollen node
            h1 = _n(d + c * 0.7)                                                     # hooked point: curls on as it thins
            h2 = _n(d + c * 1.8)
            q1 = node + h1 * L * 0.17
            rq1 = max(rads[-1] * 0.86, config.fdm_pick(0.28, 0.56))
            W.add.add(Cone(node, q1, rads[-1], rq1), 0.04)
            W.add.add(Cone(q1, q1 + h2 * L * 0.12, rq1, _rtip()), 0.02)

    W.flush(f)

    # =============================================================== phase B: surface details on the stems
    # eye sockets: knothole lips round two deep hollows
    eyes = []
    for sx in (-1, 1):
        ed = _n(hdir + hs * sx * 0.5 + hu * 0.18)
        sp = f.surface_point(hc, ed, 4.0)
        eyes.append((ed, sp))
        a1 = _n(np.cross(ed, hu))
        a2 = np.cross(a1, ed)
        ring = []
        jit = rng.uniform(-0.1, 0.12, 13)
        jit[-1] = jit[0]
        for t, jt in zip(np.linspace(0, 2 * math.pi, 13), jit):
            q = sp + (a1 * math.cos(t) * (0.86 + jt) + a2 * math.sin(t) * (0.96 + jt))
            p = f.surface_point(hc, q - hc, 4.0)
            if p is not None:
                ring.append((p - _n(q - hc) * config.fdm_pick(0.22, 0.2), config.fdm_pick(0.3, 0.56) + config.fdm_pick(0.5, 0.6) * jt))
        for (p0, r0), (p1, r1) in zip(ring[:-1], ring[1:]):
            W.add.add(Displace(Cone(p0, p1, r0, r1), knot, config.fdm_pick(0.08, 0.05)), config.fdm_pick(0.1, 0.12))  # knothole lip
    md = _n(hdir - hu * config.fdm_pick(0.62, 0.85))                # FDM: lower, leaving a thicker cheek wall
    mp = f.surface_point(hc, md, 4.0)

    # roots wrapping the back of the skull up to the crown lobes, and twigs over the cheeks to the jaw
    def wrap(dirs, r0, depth=0.12, end="none"):
        pts = []
        for j, d in enumerate(dirs):
            d = _n(d)
            p = f.surface_point(hc, d, 4.5)
            if p is not None and np.linalg.norm(p - hc) < 2.9:
                pts.append(p - d * (depth if j < len(dirs) - 1 else 0.35))   # the last end sinks into the burl
        if len(pts) >= 3:
            W.branch(pts, r0, None, 5, 0.8, end, 0.1)

    for sx in (-1, 1):
        wrap([-hdir * 0.6 - hu * 0.9 + hs * sx * 0.45, -hdir * 0.9 - hu * 0.1 + hs * sx * 0.7,
              -hdir * 0.5 + hu * 0.6 + hs * sx * 0.95, hdir * 0.15 + hu * 0.9 + hs * sx * 0.85], 0.42)
        wrap([-hdir * 0.4 + hu * 0.5 + hs * sx * 0.8, hs * sx * 1.0 + hu * 0.1, hdir * 0.55 + hs * sx * 0.85 - hu * 0.45,
              hdir * 0.75 + hs * sx * 0.35 - hu * 0.85], 0.38)

    # root tendrils winding diagonally round the trunk: two over the belly and chest, one across the small of the back
    for j, (t, slope, side) in enumerate(((0.42, 1.25, 1), (0.68, -1.05, 1), (0.2, 1.1, -1))):
        pts = []
        for a in np.linspace(-2.0, 2.0, 8):
            ti = np.clip(t + slope * a * 0.07, 0.03, 0.95)
            c = trunk[int(ti * (len(trunk) - 1))]
            d = _n(np.array([math.sin(a), -math.cos(a) * side, 0.0]))
            p = _first_surface(f, c, d)
            if p is not None:
                pts.append(p - d * 0.1)
        if len(pts) >= 4:
            pts[-1] = pts[-1] - _n(pts[-1] - trunk[int(t * (len(trunk) - 1))]) * 0.3      # end sunk into the trunk
            W.branch(pts, 0.42, None, 3, 0.7, "none", 0.1)

    # side twigs off the limbs and trunk: living ones forking to points, dead ones snapped
    limbs = limb_paths + [(trunk, trunk_rc)]
    kinds = ["point", "snap"]
    nk = 0
    for li, (path, rc) in enumerate(limbs):
        U, V, T = _frames(path)
        want = 3 if li == len(limbs) - 1 else 2
        got, tries = 0, 0
        while got < want and tries < 40:
            tries += 1
            i = int(rng.uniform(0.25, 0.8) * (len(path) - 1))
            a = rng.uniform(0, 2 * math.pi)
            dr = U[i] * math.cos(a) + V[i] * math.sin(a)
            kind = kinds[nk % 2]
            L = rng.uniform(1.8, 2.6) if kind == "point" else rng.uniform(0.9, 1.3)
            d = _n(dr + T[i] * 0.6)
            base = _first_surface(f, path[i], dr)
            if base is None:
                continue
            tip, mid = base + d * L, base + d * L * 0.5
            if min(f.sample(np.array([tip, mid]))) < 0.4 or tip[2] < H + 1.5:
                continue
            r0 = max(0.55 if kind == "snap" else 0.6, _rmin())
            _collar(W.add, base - d * 0.25, d, 0.25, r0, 0.12, bark)                       # branch collar
            if kind == "point":                                          # a living twig, crooked, forking once
                bv = _n(up * 0.6 + rng.normal(0, 0.5, 3)) * 0.55
                bp, br = W.branch([base - d * 0.3, base + d * L * 0.4 + bv * 0.25, base + d * L * 0.75 + bv * 0.75,
                                   base + d * L + bv * 1.3], r0, None, 4, 1.0, "point", 0.08)
                W.fork(bp, br, 0.45, d + dr * 0.8 - bv + up * 0.2, 1.0)
            else:                                                        # a dead one, snapped off short
                W.branch([base - d * 0.3, base + d * L * 0.5 + up * 0.08, base + d * L + up * 0.15], r0, r0 * 0.78,
                         4, 0.8, "snap", 0.08)
            got += 1
            nk += 1

    # knots with sunken eyes on the trunk, hips and thighs
    knots = []
    for path, t, d in ((trunk, 0.3, (-0.6, -1, 0.1)), (trunk, 0.55, (0.8, -0.5, 0)), (trunk, 0.4, (0.2, 1, 0)),
                       (trunk, 0.75, (-0.9, 0.4, 0)), (limb_paths[0][0], 0.3, (0.8, -0.4, 0)),
                       (limb_paths[1][0], 0.35, (-0.6, 0.6, 0)), (limb_paths[2][0], 0.45, (0, 0, 1))):
            c = path[int(t * (len(path) - 1))]
            d = _n(d)
            p = _first_surface(f, c, d)
            if p is None:
                continue
            knots.append((p, d))
            W.add.add(Displace(Ellipsoid(p, (0.6, 0.5, 0.3), _basis(d) @ rot_matrix(0, 0, rng.uniform(0, 180))),
                               knot, 0.05), 0.15)
    W.flush(f)

    # =============================================================== phase C: hollows and saw-cuts
    cut = OpList()
    # split stump top: a cleft between the two crown lobes
    cut.sub(Ellipsoid(hc + hu * 2.25 - hdir * 0.2, (0.42, 1.05, 2.6), Rh), 0.12)
    # hollow knothole eye sockets
    for ed, sp in eyes:
        Re = _basis(ed) @ rot_matrix(0, 0, 90)
        cut.sub(Ellipsoid(sp - ed * config.fdm_pick(0.45, 0.25), (config.fdm_pick(0.54, 0.5), config.fdm_pick(0.62, 0.5),
                                                                          config.fdm_pick(1.15, 1.05)), Re), 0.1)
        if not config.FDM:                                                      # deep hollow behind (resin only)
            eo = _n(ed + hs * np.sign(np.dot(ed, hs)) * 0.35)
            cut.sub(Ellipsoid(sp - eo * 1.1, (0.36, 0.42, 0.72), _basis(eo) @ rot_matrix(0, 0, 90)), 0.08)
    # jagged split of a mouth
    mu = _n(np.cross(md, hs))
    if np.dot(mu, hu) < 0:
        mu = -mu
    Rm = np.stack([hs, mu, md], 1)
    for j, a in enumerate(np.linspace(-1.0, 1.0, 8)):
        zig = 0.12 * (1 if j % 2 else -1) + 0.12 * a
        hh = 0.2 + 0.2 * (1 - abs(a)) + rng.uniform(-0.04, 0.06)
        cut.sub(Ellipsoid(mp + hs * a + mu * zig - md * 0.15, (config.fdm_pick(0.2, 0.24), hh, config.fdm_pick(0.62, 0.42)),
                          Rm @ rot_matrix(0, 0, rng.uniform(-25, 25))), 0.05)
    for p, d in knots:                                                             # knot eyes
        cut.sub(Sphere(p + d * 0.42, 0.3), 0.06)
    f.apply_ops(cut.ops + W.cut.ops)

    # =============================================================== phase D: splinters, teeth, leaves
    ops = W.fine
    for j, a in enumerate(np.linspace(-0.82, 0.82, 9)):                            # splinter teeth
        top = j % 2 == 0
        zig = 0.12 * (1 if j % 2 else -1) + 0.12 * a
        lip = mp + hs * (a + rng.uniform(-0.06, 0.06)) + mu * zig - md * 0.25
        sgn = 1 if top else -1
        p0 = lip + mu * sgn * 0.62 - md * 0.15
        ln = rng.uniform(0.0, 0.22) if j % 3 else -0.18                           # every third snapped short
        lean = hs * rng.uniform(-0.18, 0.18)
        p1 = lip - mu * sgn * ln + md * 0.05 + lean
        if not config.FDM:                                                         # too fine for FDM
            ops.add(Cone(p0, p1, _rmin() * rng.uniform(0.9, 1.1), _rtip() if ln > 0 else 0.22), 0.03)
    leafn = lambda X, Y, Z: 0.04 * n1(X, Y, Z)  # noqa: E731
    _leaf(ops, crown_forks[0] + hu * 0.1 + hs * 0.35, (0.4, 0.5, 0.75), (0.8, 0.3, 0.3), 1.0, 0.4, leafn)
    _leaf(ops, crown_tips[4] - _n(crown_tips[4] - hc) * 0.6 - hs * 0.3, (-0.7, 0.2, 0.7), (0.3, 0.8, -0.4), 0.95, 0.45, leafn)
    sh = np.array(arms[1][0])
    _leaf(ops, sh + np.array([0.3, 0.6, 1.0]), (0.3, 0.4, 0.85), (0.6, 0.7, -0.2), 1.0, 0.3, leafn)

    # forest floor: leaves, acorn, pebbles
    for c, ax_, s in (((6.4, 4.0), (1, 0.4), 1.35), ((-7.2, -3.4), (0.3, 1), 1.25), ((1.0, 7.8), (-1, 0.5), 1.2),
                      ((7.8, -4.6), (0.7, -0.6), 1.1)):
        cc = np.array([c[0], c[1], H + 0.28])
        _leaf(ops, cc, (rng.normal(0, 0.08), rng.normal(0, 0.08), 1.0), (ax_[0], ax_[1], 0.0), s, 0.25, leafn)
    ac = np.array([4.2, 5.4, H + 0.75])
    aax = _n(np.array([1.0, 0.6, 0.0]))
    Ra = np.stack([*frame(aax)], 1)
    ops.add(Ellipsoid(ac + aax * 0.35, (0.62, 0.62, 0.85), Ra), 0.1)
    ops.add(Displace(Ellipsoid(ac - aax * 0.35, (0.75, 0.75, 0.5), Ra), lambda X, Y, Z: 0.05 * n3(X, Y, Z), 0.05), 0.08)
    ops.add(Cone(ac - aax * 0.7, ac - aax * 1.05, config.r_haft(0.22), _rf(0.18)), 0.05)  # stalk
    ops.add(Sphere(ac + aax * 1.18, 0.3), 0.08)                                               # tip
    for c, r in (((-5.4, -6.6), 0.7), ((-4.6, -7.4), 0.45), ((8.6, 1.6), 0.6), ((0.6, -8.6), 0.55)):
        ops.add(Displace(Ellipsoid((c[0], c[1], H + 0.15), (r * 1.2, r, r * 0.7), rot_matrix(0, 0, rng.uniform(0, 180))),
                         lambda X, Y, Z: 0.05 * n2(X, Y, Z), 0.05), 0.15)
    f.apply_ops(ops.ops)

    # broken twig on the ground: forked, barked, splintered where it snapped
    G = Wood(rng, bark, n5)
    bt = [np.array([-8.0, 2.6, H + 0.5]), np.array([-6.0, 4.6, H + 0.55]), np.array([-4.3, 6.9, H + 0.48])]
    gp, gr = G.branch(bt, 0.58, 0.48, 5, 0.8, "snap", 0.1)
    G.fork(gp, gr, 0.3, (-0.3, 1.2, 0.03), 1.6)
    G.flush(f)
    f.apply_ops(G.cut.ops)
    f.apply_ops(G.fine.ops)

    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    fig = f.to_manifold()

    global FIG_TOP
    base, _ = textured_base(D, "earth", seed=seed)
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
