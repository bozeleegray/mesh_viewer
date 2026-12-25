"""Mimic: an iron-bound plank chest whose lid gapes open as a mouth.

Realism pass: the planks carry real wood grain (flowing growth lines that swerve round knots, stretched fibre
streaks), knots with growth rings, plank seams laid in by displacement that wander, open into uneven gaps and
let neighbouring planks sit proud or warp, cupped and worn plank edges and chipped corners; the iron straps are
dented, and their rivets vary in size and seat. The teeth are irregular, curved, raked tubes of varied length
and spacing (a few broken stubs with chipped tops, curved corner fangs), set in lumpy gum linings that swell
round each root and blend into the wood rim. The palate is a fleshy lining with curved transverse rugae and a
median raphe; the mouth floor folds down into a throat with ridges converging on it, and a lip roll lines the
back rim. The tongue is one seamless swept, flattened, tapering muscle with a median groove, paired lateral
ridges and papillae, lolling over the front rim and curling up off the floor. Four pseudopods emerge from
flesh collars squeezed out under the chest: seamless, muscular tubes with creased skin and raised veins,
spreading into flat, lobed gripping pads with a couple of hooked spurs. Saliva strands, mouth-corner flesh,
a lock plate with keyhole, a hanging hasp and spilled coins on a flagstone base.

The lid is modelled closed in its own frame (hinge at the origin, front edge at -Y), meshed, then swung open
about the hinge axis and joined to the body."""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, OpList, Sphere, frame, rot_matrix

META = {"name": "Mimic", "diam": 25.0, "size": "M", "height": 17.5, "color": (168, 132, 96)}
TAGS = {"category": "monster", "race": "mimic", "creature_type": "monstrosity", "role": "monster",
        "weapons": [], "gear": [], "armor": "none", "features": ["open mouth", "teeth", "claws", "tongue",
        "spilled coins"], "pose": "gaping"}

EX, EY, HZ = 7.0, 4.6, 3.4   # body half extents (x, y) and half height
YC = 0.4                     # body center y (pushed back so the tongue has room in front)
LIFT = 1.5                   # body bottom above the base top (on its pseudopods)
WALL = 1.3                   # plank wall thickness
DOME = 2.4                   # lid vault height above its straight skirt
SKIRT = 1.3                  # lid straight part
OPEN = 68.0                  # lid opening angle (degrees)


def _rf(r):
    return config.r_feature(r)


def _smooth(e0, e1, x):
    t = np.clip((x - e0) / (e1 - e0), 0.0, 1.0)
    return t * t * (3 - 2 * t)


class Disc(Func):
    """Flat coin: radius r, half thickness t, centered at c with its axis along n."""

    def __init__(self, c, n, r, t):
        u, v, w = frame(n)
        c = np.asarray(c, float)

        def fn(X, Y, Z):
            dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
            a = dx * u[0] + dy * u[1] + dz * u[2]
            b = dx * v[0] + dy * v[1] + dz * v[2]
            h = dx * w[0] + dy * w[1] + dz * w[2]
            q0 = np.sqrt(a * a + b * b) - (r - 0.1)
            q1 = np.abs(h) - (t - 0.1)
            return np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - 0.1
        e = r + t
        super().__init__(fn, c - e, c + e)


class Tube(Func):
    """Seamless tapering tube through the points Q with radii rs: the hard union of the round cones between
    consecutive points, blended into the field once (no ring at every joint)."""

    def __init__(self, Q, rs):
        self.segs = [Cone(Q[i], Q[i + 1], rs[i], rs[i + 1]) for i in range(len(Q) - 1)]
        los, his = zip(*[c.bbox() for c in self.segs])
        super().__init__(self._d, np.min(los, 0), np.max(his, 0))

    def _d(self, X, Y, Z):
        d = None
        for c in self.segs:
            v = c(X, Y, Z)
            d = v if d is None else np.minimum(d, v)
        return d


class Tongue(Func):
    """Seamless swept tongue along the polyline Q: a flattened elliptical section (half width W, half thickness
    T) whose flat faces the local 'up', with a median groove, paired lateral muscle ridges and papillae on the
    upper face. Each segment is evaluated only over its own block of the (sparse) grid."""

    def __init__(self, Q, W, T, groove, papillae, seed):
        Q = np.asarray(Q, float)
        L = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))]
        S = L / L[-1]
        self.gd, self.gw = groove
        self.pap = papillae
        self.noise = Noise3(0.24, seed)
        self.segs = []
        for i in range(len(Q) - 1):
            a, b = Q[i], Q[i + 1]
            w = (b - a) / np.linalg.norm(b - a)
            hint = np.array([0.0, -1.3 * float(np.clip(-w[2], 0, 1)), 1.0])
            v = hint - (hint @ w) * w
            v /= np.linalg.norm(v)
            u = np.cross(v, w)
            m = max(W[i], W[i + 1]) + 0.5
            self.segs.append((a, b - a, float((b - a) @ (b - a)), u, v, w, W[i], W[i + 1], T[i], T[i + 1],
                              S[i], S[i + 1], np.minimum(a, b) - m, np.maximum(a, b) + m))
        lo = np.min([s[12] for s in self.segs], 0)
        hi = np.max([s[13] for s in self.segs], 0)
        super().__init__(self._d, lo, hi)

    def _d(self, X, Y, Z):
        x, y, z = np.ravel(X), np.ravel(Y), np.ravel(Z)
        out = np.full((len(x), len(y), len(z)), 1.0e3)
        for a, ba, L2, u, v, w, w0, w1, t0, t1, s0, s1, lo, hi in self.segs:
            i0, i1 = np.searchsorted(x, lo[0]), np.searchsorted(x, hi[0], "right")
            j0, j1 = np.searchsorted(y, lo[1]), np.searchsorted(y, hi[1], "right")
            k0_, k1_ = np.searchsorted(z, lo[2]), np.searchsorted(z, hi[2], "right")
            if i1 <= i0 or j1 <= j0 or k1_ <= k0_:
                continue
            xs, ys, zs = x[i0:i1, None, None], y[None, j0:j1, None], z[None, None, k0_:k1_]
            px, py, pz = xs - a[0], ys - a[1], zs - a[2]
            t = np.clip((px * ba[0] + py * ba[1] + pz * ba[2]) / L2, 0.0, 1.0)
            qx, qy, qz = px - ba[0] * t, py - ba[1] * t, pz - ba[2] * t
            la = qx * u[0] + qy * u[1] + qz * u[2]
            lb = qx * v[0] + qy * v[1] + qz * v[2]
            lw = qx * w[0] + qy * w[1] + qz * w[2]
            ww, hh = w0 + (w1 - w0) * t, t0 + (t1 - t0) * t
            k0 = np.sqrt((la / ww) ** 2 + (lb / hh) ** 2 + (lw / hh) ** 2)
            k1 = np.sqrt((la / ww ** 2) ** 2 + (lb / hh ** 2) ** 2 + (lw / hh ** 2) ** 2) + 1e-9
            d = k0 * (k0 - 1.0) / k1
            s = s0 + (s1 - s0) * t
            top = np.clip(lb / (0.45 * hh), 0.0, 1.0)
            fade = _smooth(0.04, 0.14, s) * (1.0 - _smooth(0.8, 0.94, s))
            d = d + self.gd * fade * top * np.exp(-(la / (self.gw * ww)) ** 2)
            d = d - 0.045 * fade * top * np.exp(-((np.abs(la) / ww - 0.55) / 0.18) ** 2)
            if self.pap > 0:
                d = d - self.pap * top * _smooth(0.1, 0.3, s) * np.maximum(self.noise(xs, ys, zs), 0.0)
            blk = out[i0:i1, j0:j1, k0_:k1_]
            np.minimum(blk, d, out=blk)
        return out


def _vault(ex, d, skirt, dome, grow=0.0):
    """Closed-lid outer shape in lid space: x in [-ex, ex], y in [-d, 0], straight skirt then an
    elliptical vault along X. grow offsets the surface outward (approximately)."""
    yc, a, b = -d / 2.0, d / 2.0 + grow, dome + grow

    def fn(X, Y, Z):
        ly, lz = Y - yc, np.maximum(Z - skirt, 0.0)
        k0 = np.sqrt((ly / a) ** 2 + (lz / b) ** 2)
        k1 = np.sqrt((ly / a ** 2) ** 2 + (lz / b ** 2) ** 2) + 1e-9
        e = k0 * (k0 - 1.0) / k1
        return np.maximum(np.maximum(e, np.abs(X) - (ex + grow)), -Z - grow)
    lo = (-ex - grow - 0.2, -d - grow - 0.2, -grow - 0.2)
    hi = (ex + grow + 0.2, grow + 0.2, skirt + dome + grow + 0.2)
    return Func(fn, lo, hi)


def _catmull(pts, n):
    P = [np.asarray(p, float) for p in pts]
    P = [2 * P[0] - P[1]] + P + [2 * P[-1] - P[-2]]
    out = []
    for i in range(1, len(P) - 2):
        p0, p1, p2, p3 = P[i - 1], P[i], P[i + 1], P[i + 2]
        for t in np.linspace(0, 1, n, endpoint=False):
            out.append(0.5 * (2 * p1 + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t
                              + (-p0 + 3 * p1 - 3 * p2 + p3) * t ** 3))
    out.append(P[-2])
    return out


def _unit(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


# ------------------------------------------------------------------ wood
def _grain_lines(phase, warp, fibre, knots, X, Y, Z):
    """Growth lines (sin of a warped phase), fibre streaks and knots with rings; returns (displacement, phase)."""
    k_d = 0.0
    for c, r in knots:
        dk = np.sqrt((X - c[0]) ** 2 + (Y - c[1]) ** 2 + (Z - c[2]) ** 2)
        g = np.exp(-(dk / r) ** 2)
        phase = phase + 0.9 * np.exp(-(dk / (2.3 * r)) ** 2)
        k_d = k_d - 0.05 * g + 0.035 * np.sin(2 * np.pi * dk / 0.3) * g
    amp = config.fdm_pick(0.028, 0.02)
    return amp * np.sin(2 * np.pi * (phase + warp)) + 0.03 * fibre + k_d


def _body_wood(z0, seed, rng):
    """Displacement for the chest body: three horizontal planks on every face."""
    z1 = z0 + 2 * HZ
    nw, nf, ns, nc = Noise3(1.6, seed + 20), Noise3(0.35, seed + 21), Noise3(1.3, seed + 22), Noise3(0.6, seed + 23)
    seams = np.array([z0 + 2.3, z0 + 4.6])
    edges = np.array([z0, seams[0], seams[1], z1])
    A = rng.uniform(-0.05, 0.06, 3)       # planks standing proud or sunk
    Bx = rng.uniform(-0.05, 0.05, 3)      # warp along the chest
    By = rng.uniform(-0.04, 0.04, 3)
    gd, gw = config.fdm_pick((0.11, 0.12), (0.14, 0.22))
    knots = [((1.5, YC - EY, z0 + 3.45), 0.55), ((-1.3, YC - EY, z0 + 1.1), 0.42), ((2.5, YC + EY, z0 + 5.7), 0.5),
             ((-2.0, YC + EY, z0 + 3.0), 0.45), ((EX, YC + 1.5, z0 + 1.3), 0.5), ((-EX, YC - 1.8, z0 + 5.6), 0.48)]

    def fn(X, Y, Z):
        s = [sz + 0.07 * ns(X * 0.6, Y * 0.6, 10.0 * k) for k, sz in enumerate(seams)]
        idx = (Z > s[0]).astype(int) + (Z > s[1]).astype(int)
        lo, hi = edges[idx], edges[idx + 1]
        rel = 2 * (Z - lo) / (hi - lo) - 1
        d = -(A[idx] + Bx[idx] * X / EX + By[idx] * (Y - YC) / EY) + 0.06 * rel ** 4
        for k in range(2):  # seams: uneven gaps
            d = d + gd * (0.65 + 0.6 * np.abs(ns(X * 0.3, Y * 0.3, 20.0 + k))) * np.exp(-((Z - s[k]) / gw) ** 2)
        ex = _smooth(EX - 0.7, EX, np.abs(X)) * _smooth(EY - 0.7, EY, np.abs(Y - YC))
        d = d + 0.14 * ex * (0.4 + 0.6 * np.abs(nc(X, Y, Z)))  # worn, chipped vertical corners
        g = _grain_lines(Z / 0.42, 0.9 * nw(X * 0.5, Y * 0.5, Z * 0.5), nf(X * 0.15, Y * 0.15, Z), knots, X, Y, Z)
        return d + g
    return fn


def _lid_wood(D, seed, rng):
    """Displacement for the lid: staves along X round the vault, the front skirt as one more plank."""
    yc, a, b = -D / 2.0, D / 2.0, DOME
    Rarc = 0.5 * (a + b)
    nw, nf, ns = Noise3(1.6, seed + 30), Noise3(0.35, seed + 31), Noise3(1.3, seed + 32)
    seams = np.radians([-62, -34, -8, 18, 44])
    A = rng.uniform(-0.05, 0.06, 6)
    Bx = rng.uniform(-0.05, 0.05, 6)
    gd, gw = config.fdm_pick((0.11, 0.12), (0.14, 0.22))
    knots = [((2.2, yc + a * math.sin(-0.4), SKIRT + b * math.cos(-0.4)), 0.5),
             ((-3.0, yc + a * math.sin(0.6), SKIRT + b * math.cos(0.6)), 0.42),
             ((1.0, -D, 0.6), 0.4)]

    def fn(X, Y, Z):
        ly, lz = Y - yc, Z - SKIRT
        tt = np.arctan2(ly / a, np.maximum(lz, 0.0) / b)
        tt = tt + np.sign(ly) * np.maximum(-lz, 0.0) / Rarc
        idx = np.zeros(np.broadcast_shapes(np.shape(X), np.shape(Y), np.shape(Z)), int)
        we = _smooth(EX - 0.6, EX - 0.1, np.abs(X))  # end panels: boards running along Y, no stave seams
        d = 0.0
        for k, sk in enumerate(seams):
            skw = sk + 0.025 * ns(X * 0.6, 3.0 * k, 0.0)
            idx = idx + (tt > skw)
            d = d + (1 - we) * gd * (0.65 + 0.6 * np.abs(ns(X * 0.3, 7.0 + k, 1.0))) * np.exp(-((tt - skw) * Rarc / gw) ** 2)
        d = d - (A[idx] + Bx[idx] * X / EX)
        ph = (1 - we) * tt * Rarc / 0.42 + we * (Z / 0.42 + 0.15 * Y)
        g = _grain_lines(ph, 0.9 * nw(X * 0.5, Y * 0.5, Z * 0.5), nf(X * 0.15, Y, Z), knots, X, Y, Z)
        return d + g
    return fn


# ------------------------------------------------------------------ iron
def _rivet(ops, c, n, rng, r=0.3):
    """Dome-head rivet seated on a surface with normal n: size and seat vary a little."""
    c = np.asarray(c, float) + rng.uniform(-0.07, 0.07, 3) * (1 - np.abs(_unit(n)))
    rr = _rf(r * rng.uniform(0.85, 1.12))
    ops.add(Sphere(c - _unit(n) * rr * rng.uniform(0.15, 0.35), rr), 0.05)


def _dented(prim, seed):
    nd = Noise3(1.1, seed)
    return Displace(prim, lambda X, Y, Z: 0.035 * nd(X, Y, Z) + 0.03 * np.maximum(nd(X * 1.7, Y * 1.7, Z * 1.7), 0.0),
                    0.07)


# ------------------------------------------------------------------ teeth and gums
def _gum(pts, r, seed, n=6):
    """Lumpy gum lining along pts: one seamless tube whose radius swells irregularly."""
    Q = _catmull(pts, n)
    nz = Noise3(0.9, seed)
    rs = [r * (1.0 + 0.22 * float(nz(q[0], q[1], q[2]))) for q in Q]
    return Displace(Tube(Q, rs), lambda X, Y, Z, nn=Noise3(0.5, seed + 1): 0.05 * nn(X, Y, Z), 0.06)


def _tooth(root, out, inward, along, L, r0, rng, broken=False, fang=False):
    """Curved, raked tooth tube from a root sunk in the gum; broken stubs get a chipped, slanted top."""
    out, inward, along = _unit(out), _unit(inward), _unit(along)
    rake = rng.uniform(-0.28, 0.28)
    curv = rng.uniform(0.15, 0.4) * (1.6 if fang else 1.0)
    rt = _rf(0.12) if not broken else max(_rf(0.12), 0.7 * r0)
    start = np.asarray(root, float) - out * 0.45
    Q, rs = [], []
    for s in np.linspace(0.0, 1.0, 8):
        Q.append(start + out * (L + 0.45) * s + inward * curv * L * s * s + along * rake * L * s)
        rs.append(rt + (r0 - rt) * (1 - s) ** (1.0 if broken else 1.25))
    ops = [("add", Tube(Q, rs), 0.12)]
    if broken and not config.FDM:
        tip = Q[-1]
        n = _unit(out + along * rng.choice([-0.7, 0.7]) + inward * 0.3)
        u, v, w = frame(n)
        e = 1.05 * r0
        ops.append(("sub", Box(tip - out * 0.12 + n * 0.5, (e, e, 0.5), 0.0, np.stack([u, v, w], 1)), 0.04))
    return ops


def _tooth_row(a, b, out, inward, rng, skip=None, scale=1.0):
    """Irregular row of teeth from a to b: uneven spacing, length and girth, a few broken stubs."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    along = _unit(b - a)
    total = float(np.linalg.norm(b - a))
    broken_ops, ops = [], []
    s = rng.uniform(0.2, 0.6)
    while s < total - 0.2:
        p = a + along * s + _unit(inward) * rng.uniform(-0.08, 0.12)
        if skip is None or not skip(p):
            roll = rng.uniform()
            broken = roll < 0.12
            L = rng.uniform(1.0, 1.3) if broken else (rng.uniform(1.9, 2.4) if roll > 0.82 else rng.uniform(1.0, 1.85))
            L *= scale
            r0 = float(np.clip(0.3 + 0.12 * L + rng.uniform(-0.05, 0.06), config.fdm_pick(0.38, 0.55), 0.62))
            gum = Ellipsoid(p + _unit(out) * 0.1, (r0 + 0.25, r0 + 0.25, r0 + 0.2))
            t_ops = [("add", gum, 0.2)] + _tooth(p, out, inward, along, L, r0, rng, broken)
            (broken_ops if broken else ops).extend(t_ops)
        s += rng.uniform(0.75, 1.45)
    return broken_ops + ops


# ------------------------------------------------------------------ lid
def _lid(rng, seed):
    """Lid in closed position, lid space (hinge axis = X axis through the origin)."""
    D = 2 * EY
    h = config.vox(0.095)
    f = Field((-EX - 1.5, -D - 1.5, -3.6), (EX + 1.5, 1.5, SKIRT + DOME + 1.2), h)
    ops = OpList()
    yc = -D / 2
    ops.add(Displace(_vault(EX, D, SKIRT, DOME), _lid_wood(D, seed, rng), 0.45))
    # dented iron bands over the vault, rivets
    T = config.fdm_min(0.28, 0.4)
    for j, bx in enumerate((-4.3, 4.3)):
        band = _vault(EX, D, SKIRT, DOME, grow=T)
        slab = Box((bx, yc, 2.0), (0.48, D, 4.0), 0.12)
        ops.add(_dented(Func(lambda X, Y, Z, b=band, s=slab: np.maximum(np.maximum(b(X, Y, Z), s(X, Y, Z)), -Z),
                             (bx - 0.6, -D - 0.6, -0.4), (bx + 0.6, 0.6, SKIRT + DOME + 0.6)), seed + 40 + j), 0.0)
        for ang in (-80, -50, -20, 10, 40, 70):
            t = math.radians(ang + rng.uniform(-4, 4))
            y, z = yc + (D / 2 + T) * math.sin(t), SKIRT + (DOME + T) * math.cos(t)
            _rivet(ops, (bx, y, z), (0, math.sin(t), math.cos(t)), rng)
        _rivet(ops, (bx, -D - T, 0.6), (0, -1, 0), rng)
    # corner caps on the four lower corners of the lid
    for sx in (-1, 1):
        for y0 in (-D, 0.0):
            ops.add(_dented(Box((sx * (EX - 0.6), y0 + (0.6 if y0 < 0 else -0.6), 0.65), (0.85, 0.85, 0.85), 0.15),
                            seed + 44), 0.0)
            _rivet(ops, (sx * (EX - 0.5), y0 + (-0.25 if y0 < 0 else 0.25), 0.65), (0, -1 if y0 < 0 else 1, 0), rng, 0.28)
    # hasp hanging from the front edge
    ops.add(Box((0, -D - 0.22, 0.3), (0.8, config.fdm_pick(0.3, 0.55), 1.5), 0.2), 0.0)
    ops.sub(Box((0, -D - 0.5, -0.65), (0.25, 0.6, 0.38), 0.1), 0.0)
    ops.add(Cone((-0.55, -D - 0.3, 1.3), (0.55, -D - 0.3, 1.3), _rf(0.32)), 0.05)
    # hollow: the inside of the lid is the upper jaw
    inner = _vault(EX - WALL, D - 2 * WALL, SKIRT - 0.2, DOME - 1.0)
    ops.sub(Func(lambda X, Y, Z: inner(X, Y + WALL, Z + 0.01), (-EX, -D, -1.0), (EX, 0.2, SKIRT + DOME)), 0.15)
    # palate: fleshy lining with curved transverse rugae and a median raphe
    pal, pw = Noise3(1.2, seed + 7), Noise3(0.9, seed + 8)
    per, ra, rw = config.fdm_pick((0.95, 0.15, 0.3), (1.3, 0.17, 0.5))

    def rugae(X, Y, Z):
        ph = (Y - yc) / per + 0.09 * X ** 2 + 0.3 * pw(X, Y, Z)
        ridge = (0.5 + 0.5 * np.cos(2 * np.pi * ph)) ** 3 * _smooth(EX - WALL - 0.3, 1.5, np.abs(X))
        return 0.1 * pal(X, Y, Z) - ra * ridge - 0.1 * np.exp(-(X / rw) ** 2)
    ops.add(Displace(Ellipsoid((0, yc, SKIRT + DOME - 1.6), (EX - WALL - 0.2, D / 2 - WALL - 0.3, 0.9)), rugae, 0.3),
            0.5)
    # fleshy lining over the inner back skirt (by the hinge), in folds running toward the throat
    bf = Noise3(0.8, seed + 9)
    ops.add(Displace(Ellipsoid((0.0, -WALL - 0.05, SKIRT * 0.55), (EX - WALL - 0.3, 0.5, 1.15)),
                     lambda X, Y, Z: 0.1 * bf(X, Y, Z) - 0.12 * (0.5 + 0.5 * np.sin(2.2 * X + 1.4 * bf(X * 0.4, Y, Z))) ** 2,
                     0.25), 0.45)
    # lumpy gum linings just inside the rim, teeth pointing down (toward the closed body)
    gz = 0.15
    xi = EX - WALL + 0.1
    ops.add(_gum([(-xi, -D + WALL - 0.1, gz), (0, -D + WALL - 0.2, gz + 0.05), (xi, -D + WALL - 0.1, gz)], 0.6,
                 seed + 50), 0.35)
    for sx in (-1, 1):
        ops.add(_gum([(sx * xi, -D + WALL, gz), (sx * xi, -D / 2, gz), (sx * xi, -1.6, gz)], 0.6, seed + 51 + sx), 0.35)
    down = (0, 0, -1)
    ops.ops += _tooth_row((-EX + WALL + 0.9, -D + WALL - 0.1, gz), (EX - WALL - 0.9, -D + WALL - 0.1, gz), down,
                          (0, 1, 0), rng)
    for sx in (-1, 1):
        ops.ops += _tooth_row((sx * xi, -D + WALL + 1.2, gz), (sx * xi, -2.0, gz), down, (-sx, 0, 0), rng, scale=0.9)
    for sx in (-1, 1):  # long curved fangs at the front corners
        ops.ops += _tooth((sx * (EX - WALL - 0.4), -D + WALL + 0.3, gz), down, (-sx * 0.4, 1, 0), (sx, 0, 0),
                          rng.uniform(2.5, 2.8), 0.7, rng, fang=True)
    f.apply_ops(ops.ops)
    return f.to_manifold()


# ------------------------------------------------------------------ body
def build(seed=11):
    rng = np.random.default_rng(seed)
    D = META["diam"]
    R, H, R_top = base_dims(D)
    z0 = H + LIFT
    z1 = z0 + 2 * HZ
    hinge = np.array([0.0, YC + EY, z1])
    Rl = rot_matrix(-OPEN, 0, 0)

    def to_world(p):
        return hinge + Rl @ np.asarray(p, float)

    # --------------------------------------------------------------- lid
    lid = _lid(rng, seed)
    A = np.hstack([Rl, hinge[:, None]])
    lid = lid.transform(A.tolist())

    # --------------------------------------------------------------- body
    h = config.vox(config.fdm_pick(0.1, 0.105))
    f = Field((-R, -R, H - 0.8), (R, R, z1 + 3.0), h)
    ops = OpList()
    T = config.fdm_min(0.28, 0.4)
    ops.add(Displace(Box((0, YC, z0 + HZ), (EX, EY, HZ), 0.35), _body_wood(z0, seed, rng), 0.5))
    # plank end butt joints, staggered, of uneven width
    for x, zz, sy in ((-2.2, z0 + 1.15, -1), (3.1, z0 + 3.45, -1), (-0.6, z0 + 5.75, -1), (0.9, z0 + 1.15, 1),
                      (-3.0, z0 + 5.75, 1)):
        ops.sub(Cone((x, YC + sy * (EY + 0.08), zz - 0.95), (x + rng.uniform(-0.1, 0.1), YC + sy * (EY + 0.08), zz + 0.95),
                     config.fdm_min(rng.uniform(0.12, 0.18), 0.35)), 0.04)
    # dented iron bands wrapping the body (front, bottom, back), with rivets
    for j, bx in enumerate((-4.3, 4.3)):
        ops.add(_dented(Box((bx, YC, z0 + HZ), (0.48, EY + T, HZ + T), 0.12), seed + 60 + j), 0.0)
        for zz in np.linspace(z0 + 0.7, z1 - 0.7, 4):
            for sy in (-1, 1):
                _rivet(ops, (bx, YC + sy * (EY + T), zz + rng.uniform(-0.12, 0.12)), (0, sy, 0), rng)
    # corner caps
    for sx in (-1, 1):
        for sy in (-1, 1):
            for zz in (z0 + 0.85, z1 - 0.85):
                ops.add(_dented(Box((sx * (EX - 0.6), YC + sy * (EY - 0.6), zz), (0.85 + T, 0.85 + T, 0.85 + T), 0.15),
                                seed + 64), 0.0)
                _rivet(ops, (sx * (EX + T), YC + sy * (EY - 0.4), zz), (sx, 0, 0), rng, 0.28)
                _rivet(ops, (sx * (EX - 0.4), YC + sy * (EY + T), zz), (0, sy, 0), rng, 0.28)
    # lock plate with keyhole
    lp = (0, YC - EY - T, z1 - 1.5)
    ops.add(_dented(Box(lp, (1.15, 0.32, 1.25), 0.25), seed + 66), 0.0)
    ops.sub(Sphere((0, lp[1] - 0.25, lp[2] + 0.3), 0.32), 0.0)
    ops.sub(Box((0, lp[1] - 0.25, lp[2] - 0.25), (0.15, 0.4, 0.45), 0.05), 0.0)
    for sx in (-1, 1):
        for sz in (-1, 1):
            _rivet(ops, (sx * 0.8, lp[1] - 0.3, lp[2] + sz * 0.9), (0, -1, 0), rng, 0.22)
    # hinge knuckles at the back edge
    for x0, x1 in ((-5.6, -3.2), (3.2, 5.6)):
        ops.add(Cone((x0, hinge[1], z1), (x1, hinge[1], z1), 0.85), 0.1)
    # the mouth: hollow the top of the body
    ops.sub(Box((0, YC, z1 + 0.5), (EX - WALL, EY - WALL, 3.6), 0.4), 0.0)
    # flesh floor of the mouth folding down into a throat at the back, ridges converging on it
    fl = Noise3(1.1, seed + 3)
    th = np.array([0.5, YC + 1.7, z1 - 2.2])

    def floor(X, Y, Z):
        dx, dy = X - th[0], Y - th[1]
        r, ang = np.sqrt(dx * dx + dy * dy), np.arctan2(dy, dx)
        ridges = (0.5 + 0.5 * np.sin(ang * 9 + 1.5 * fl(X * 0.5, Y * 0.5, Z))) ** 2
        return 0.12 * fl(X, Y, Z) - 0.16 * ridges * _smooth(1.1, 2.0, r) * np.exp(-r / 4.0)
    ops.add(Displace(Ellipsoid((0, YC + 0.2, z1 - 3.4), (EX - WALL + 0.1, EY - WALL + 0.1, 1.7)), floor, 0.3), 0.4)
    ops.sub(Ellipsoid(th, (1.6, 1.1, 1.6)), 0.5)
    # lumpy gum linings along the body rim, teeth pointing up
    gz = z1 - 0.15
    xi = EX - WALL + 0.1
    yf = YC - EY + WALL - 0.1
    ops.add(_gum([(-xi, yf, gz), (-2.5, yf - 0.05, gz + 0.1), (0.5, yf, gz), (xi, yf, gz)], 0.62, seed + 71), 0.35)
    for sx in (-1, 1):
        ops.add(_gum([(sx * xi, yf + 0.1, gz), (sx * xi, YC, gz + 0.05), (sx * xi, YC + EY - 1.4, gz)], 0.62,
                     seed + 72 + sx), 0.35)
    # fleshy lining over the inner back wall, in folds running down into the throat
    bw = Noise3(0.8, seed + 75)

    def back_folds(X, Y, Z):
        return 0.1 * bw(X, Y, Z) - 0.12 * (0.5 + 0.5 * np.sin(2.2 * X + 1.4 * bw(X * 0.4, Y, Z * 0.4))) ** 2
    ops.add(Displace(Ellipsoid((0.2, YC + EY - WALL + 0.1, z1 - 1.9), (EX - WALL - 0.2, 0.55, 1.75)), back_folds, 0.25),
            0.45)
    gap = (-3.4, -1.5)  # the tongue leaves the mouth here: no teeth
    up = (0, 0, 1)
    ops.ops += _tooth_row((-EX + WALL + 0.9, yf, gz), (EX - WALL - 0.9, yf, gz), up, (0, 1, 0), rng,
                          skip=lambda p: gap[0] - 0.5 < p[0] < gap[1] + 0.5)
    for sx in (-1, 1):
        ops.ops += _tooth_row((sx * xi, yf + 1.9, gz), (sx * xi, YC + EY - 1.6, gz), up, (-sx, 0, 0), rng, scale=0.9)
    for sx in (-1, 1):  # lower fangs near the corners
        ops.ops += _tooth((sx * (EX - WALL - 0.4), YC - EY + WALL + 1.1, gz), up, (-sx * 0.3, 1, 0), (0, 1, 0),
                          rng.uniform(2.4, 2.7), 0.68, rng, fang=True)
    # tongue: one seamless swept muscle, out over the front rim and curling up off the flagstones
    tp = [(-1.6, YC + 1.0, z1 - 1.9), (-2.4, YC - EY + 1.4, z1 + 0.3), (-2.6, YC - EY - 0.6, z1 + 0.55),
          (-2.9, YC - EY - 2.4, z1 - 1.0), (-3.2, YC - EY - 3.8, z0 - 0.6), (-2.8, YC - EY - 4.9, H + 0.5),
          (-1.2, YC - EY - 5.5, H + 0.45), (0.5, YC - EY - 5.2, H + 0.55), (1.3, YC - EY - 4.3, H + 0.95),
          (1.2, YC - EY - 3.6, H + 1.6)]
    Q = _catmull(tp, 9)
    n = len(Q)
    Wt, Tt = [], []
    for i in range(n):
        s = i / (n - 1)
        tip = math.cos(0.5 * math.pi * min(max((s - 0.82) / 0.18, 0.0), 1.0))
        Wt.append((1.5 - 0.3 * s + 0.08 * math.sin(math.pi * s)) * (0.4 + 0.6 * tip))
        Tt.append(max((0.62 - 0.12 * s) * (0.62 + 0.38 * tip), config.fdm_pick(0.3, 0.5)))
    ops.add(Tongue(Q, Wt, Tt, config.fdm_pick((0.13, 0.2), (0.15, 0.3)), config.fdm_pick(0.05, 0.0), seed + 80), 0.45)
    # pseudopods: muscular flesh tubes squeezed out from under the planks, spreading into lobed gripping pads
    wr = Noise3(0.5, seed + 90)
    for li, (sx, sy) in enumerate(((-1, -1), (1, -1), (-1, 1), (1, 1))):
        j = rng.uniform(-0.2, 0.2, 3)
        p0 = np.array([sx * (EX - 2.0), YC + sy * (EY - 1.6), z0 + 0.8])
        p1 = np.array([sx * (EX - 0.7), YC + sy * (EY - 0.5), z0 - 0.15])
        p2 = np.array([sx * (EX + 0.7 + j[0]), YC + sy * (EY + 0.4 + j[1]), z0 - 0.6 + 0.5 * j[2]])
        p3 = np.array([sx * (EX + 1.2), YC + sy * (EY + 0.7), H + 0.8])
        p4 = np.array([sx * (EX + 1.4), YC + sy * (EY + 0.85), H + 0.45])
        LQ = _catmull([p0, p1, p2, p3, p4], 6)
        m = len(LQ) - 1
        rs = []
        for i in range(m + 1):
            s = i / m
            rs.append(1.2 - 0.5 * s + 0.12 * math.exp(-((s - 0.42) / 0.15) ** 2) + 0.04 * math.sin(7 * s + li))
        ops.add(Displace(Tube(LQ, rs), lambda X, Y, Z: 0.06 * wr(X * 0.45, Y * 0.45, Z * 1.8), 0.07), 0.4)
        # flesh collar bulging out where the limb leaves the wood
        ops.add(Displace(Ellipsoid(p1 + (0, 0, 0.1), (1.55, 1.35, 0.55)),
                         lambda X, Y, Z, nn=Noise3(0.7, seed + 91 + li): 0.09 * nn(X, Y, Z), 0.1), 0.45)
        if not config.FDM:  # raised veins down the outer face
            phi0 = rng.uniform(0, 2 * math.pi)
            VQ, vr = [], []
            for i in range(int(0.22 * m), int(0.85 * m)):
                tng = _unit(LQ[i + 1] - LQ[i - 1])
                u, v, _ = frame(tng)
                phi = phi0 + 1.2 * math.sin(3.0 * i / m)
                VQ.append(LQ[i] + (u * math.cos(phi) + v * math.sin(phi)) * (rs[i] - 0.1))
                vr.append(_rf(0.3))
            ops.add(Tube(VQ, vr), 0.15)
        # flat spreading pad with irregular lobes, hugging the flagstones
        yaw = math.atan2(sy * 0.75, sx)
        foot = np.array([p4[0], p4[1], H + 0.3])
        ops.add(Ellipsoid(foot, (1.3, 1.05, 0.42), rot_matrix(0, 0, math.degrees(yaw))), 0.45)
        offs = sorted(rng.choice([-1.05, -0.45, 0.2, 0.8, 1.3], size=int(rng.integers(3, 5)), replace=False))
        for k, off in enumerate(offs):
            ang = yaw + off + rng.uniform(-0.15, 0.15)
            dvec = np.array([math.cos(ang), math.sin(ang), 0.0])
            ln = rng.uniform(0.8, 1.45)
            c = foot + dvec * (0.6 + 0.5 * ln)
            rr = np.hypot(c[0], c[1]) + 0.55 * ln
            if rr > R_top - 0.5:
                c[:2] *= (R_top - 0.5 - 0.55 * ln) / np.hypot(c[0], c[1])
            c[2] = H + 0.26
            lobe = (0.55 * ln, config.fdm_pick(0.42, 0.55), config.fdm_pick(0.28, 0.42))
            ops.add(Ellipsoid(c, lobe, rot_matrix(0, 0, math.degrees(ang))), 0.35)
            if k in (0, len(offs) - 1):  # hooked spurs on the outer lobes
                tipp = c + dvec * 0.55 * ln
                if np.hypot(tipp[0], tipp[1]) > R_top - 0.4:
                    tipp[:2] *= (R_top - 0.4) / np.hypot(tipp[0], tipp[1])
                CQ = [c + (0, 0, 0.15), 0.5 * (c + tipp) + (0, 0, 0.42), tipp + (0, 0, 0.05 - (tipp[2] - H))]
                ops.add(Tube(_catmull(CQ, 3), np.linspace(0.36, _rf(0.15), 7)), 0.12)
    pad = Noise3(1.4, seed + 9)
    ops.add(Displace(Ellipsoid((0, YC, H + 0.5), (EX - 0.8, EY - 0.6, 1.0)), lambda X, Y, Z: 0.12 * pad(X, Y, Z), 0.13), 0.6)
    for sx in (-1, 1):  # flesh bulging from under the bottom planks
        ops.add(Displace(Ellipsoid((sx * 2.2, YC - EY + 0.6, z0 + 0.25), (1.7, 0.9, 0.7)),
                         lambda X, Y, Z, nn=Noise3(0.6, seed + 96 + sx): 0.1 * nn(X, Y, Z), 0.11), 0.5)
    # saliva strands from the upper (lid) teeth down to the lower jaw
    for x, zl, yb in ((3.6, -1.5, YC - EY + WALL + 0.2), (-4.6, -1.3, YC - EY + WALL + 0.6)):
        top = to_world((x, -2 * EY + WALL + 0.3, zl))
        bot = np.array([x + 0.1, yb, z1 + 0.2])
        mid = 0.5 * (top + bot) + np.array([0, -0.35, -0.6])
        r = config.r_haft(0.42)
        ops.add(Cone(top, mid, r, r * 1.05), 0.1)
        ops.add(Cone(mid, bot, r * 1.05, r * 1.2), 0.2)
        ops.add(Sphere(mid + np.array([0, 0, -0.25]), r * 1.45), 0.25)
    # mouth-corner flesh joining the jaws at the back of each side
    for sx in (-1, 1):
        a = np.array([sx * (EX - WALL + 0.2), YC + EY - 1.3, z1 - 0.2])
        b = to_world((sx * (EX - WALL + 0.2), -2.2, 0.4))
        mq = 0.5 * (a + b) + np.array([-sx * 0.25, 0.1, 0.0])
        MQ = _catmull([a, mq, b], 5)
        ops.add(Displace(Tube(MQ, np.linspace(0.95, 0.75, len(MQ))),
                         lambda X, Y, Z, nn=Noise3(0.6, seed + 98 + sx): 0.07 * nn(X, Y, Z), 0.08), 0.5)
    # coins spilled on the floor
    coin_t = config.fdm_pick(0.32, 0.5)
    coins = [((4.6, -7.4), 0.0, 0), ((5.7, -6.1), 8.0, 0), ((5.2, -7.0), 0.0, 1), ((3.4, -8.6), 12.0, 0),
             ((-5.6, -6.6), 5.0, 0), ((-4.6, -8.2), 0.0, 0), ((-4.6, -8.2), 0.0, 1), ((-4.4, -8.1), 0.0, 2),
             ((6.6, -3.6), 18.0, 0), ((6.2, -8.0), 0.0, 0)]
    for (x, y), tilt, lev in coins:
        n_ = (math.sin(math.radians(tilt)), 0.0, math.cos(math.radians(tilt)))
        c = (x, y, H + 0.1 + coin_t + lev * (2 * coin_t - 0.02))
        ops.add(Disc(c, n_, 0.95, coin_t), 0.0)
        ops.sub(Disc((c[0], c[1], c[2] + coin_t + 0.02), (0, 0, 1), 0.55, 0.06), 0.0) if not config.FDM else None
    f.apply_ops(ops.ops)
    body = f.to_manifold()

    global FIG_TOP
    m = body + lid
    base, _ = textured_base(D, "flagstone", seed=seed)
    out = base + m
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


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mimic.py",
#  "items": [
#   {"id": "detail:mimic", "name": "Mimic", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.5, "preview": "dnd-minis/previews/detail/mimic.jpg", "hp": 58, "armor_class": 12, "challenge": 2.0, "stat_block": "Mimic (SRD 5.1)", "engraved": "HP 58",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["acid", "bludgeoning", "piercing"],
#     "environment": ["caves", "desert", "laboratory", "ruins", "underdark", "urban"],
#     "features": ["claws", "open mouth", "spilled coins", "teeth", "tongue"],
#     "immunity": ["acid"],
#     "pose": ["gaping"],
#     "race": ["mimic"],
#     "role": ["monster"]}}
#  ]}
# ///
