"""Bakunawa, Large, 50 mm base: the moon-eating sea dragon of Philippine (Visayan) mythology, which rises from the
sea to swallow the moon and so causes eclipses. The tales give it a mouth the size of a lake, whiskers, gills and two
pairs of wings, a large one and a smaller one further down the body; villagers beat pots and gongs to make it spit
the moon out.

It has reared out of a heaving sea with the full moon wedged between its jaws, the teeth cracking the crust. The
wings are spread behind the head, three coils arch out of the water behind it, and the tail ends in a fluke. In front of
it two villagers in an outrigger boat (bangka) beat a gong at it.

Built as one signed-distance field in the 50 mm frame:
- `Body`: the neck and the coils are swept along splines and textured in the body's own frame (arc length along the
  spine, angle round it): lapped scale rows, a band of belly plates and a webbed dorsal sail with raked rays.
- `_wing`: jointed arm, finger rays and billowing membrane panels (`membrane.membrane_ops`).
- `_moon`: a sphere with raised-rim craters, low maria and cracks running from the tooth marks.
- `_sea_height`: a continuous swell over the whole base with ripple rings round every place the body breaks the surface.

Base: the sea covers it and rolls down to the rim. Mythological creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. `W` is the mean sea level.
"""
import math

import numpy as np
from scipy.ndimage import label, map_coordinates
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Noise2, Noise3, Sphere, frame, rot_matrix
from detailed.folk import Torus
from detailed.membrane import membrane_ops, polyline
from detailed.undead import Tube, spline

META = {"name": "Bakunawa", "diam": 50.0, "size": "L", "height": 30.0, "color": (40, 70, 80)}
TAGS = {"category": "monster", "race": "bakunawa", "creature_type": "dragon", "role": "devourer",
        "weapons": ["bite"], "gear": [], "armor": "scale",
        "features": ["sea serpent", "moon", "wings", "fins", "horns", "whiskers", "waves", "outrigger boat"],
        "pose": "reared out of the sea with the moon in its jaws"}
HEAD_TOP = None

R, H, R_TOP = base_dims(META["diam"])
W = H + 1.7
MOON, MOON_R = np.array([0.0, -10.4, W + 19.2]), 4.7
SKULL = np.array([0.0, -4.2, W + 22.6])
FDM_GROW = 0.16  # every surface moves out by this much in FDM mode
BOAT, BOAT_YAW = np.array([9.6, -14.6]), 28.0


def _v(*a):
    return np.array(a, float)


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _smooth(x):
    x = np.clip(x, 0.0, 1.0)
    return x * x * (3.0 - 2.0 * x)


# ------------------------------------------------------------------ body
class Body:
    """Swept serpent body. Control points are (x, y, z above the sea, radius, heading in degrees, sail height), listed
    from tail to head. The back is the side facing away from the heading where the body climbs, and up where it runs
    level, so the sail stays on the outside of each coil."""

    def __init__(self, ctrl, around, row=1.45):
        c = np.asarray(ctrl, float)
        P = np.asarray(spline(np.c_[c[:, :2], c[:, 2] + W], 300))
        u = np.linspace(0, len(c) - 1, len(P))
        self.P = P
        self.s = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
        self.T = np.gradient(P, axis=0)
        self.T /= np.linalg.norm(self.T, axis=1, keepdims=True)
        k = np.arange(len(c))
        self.r, a, self.sail = (np.interp(u, k, c[:, j]) for j in (3, 4, 5))
        a = np.radians(a)
        side = np.c_[np.sin(a), -np.cos(a), np.zeros(len(a))]  # heading x Z: the right-hand side
        side -= (side * self.T).sum(1)[:, None] * self.T
        self.S = side / np.linalg.norm(side, axis=1, keepdims=True)
        self.U = np.cross(self.S, self.T)
        self.around, self.row = around, row
        self.tree = cKDTree(P)

    def _scales(self, s, th):
        """Lapped scales, free edges toward the tail; height in units of the relief."""
        u = s / self.row
        k0 = np.ceil(u)
        out = np.zeros_like(u)
        for j in (0, 1):
            k = k0 + j
            v = th * self.around / (2 * math.pi) + 0.5 * (k % 2)
            b = v - np.round(v)
            a = k - u                       # 0 at the root of the scale, toward the tail
            edge = 1.62 - 3.4 * b * b
            h = (0.25 + 0.75 * a / 1.62) * _smooth((edge - a) / 0.16) * (1.0 - 1.2 * b * b)
            out = np.maximum(out, h)
        return out

    def into(self, f):
        reach = self.r.max() + 1.0
        lo, hi = self.P.min(0) - reach - 4.0, self.P.max(0) + reach + 4.0
        i0, i1 = f._window(lo, hi)
        sl = tuple(slice(a, b) for a, b in zip(i0, i1))
        ax = f.axes(i0, i1)
        cur = f.d[sl]
        for i in range(0, cur.shape[0], 24):           # in slabs, to bound the memory
            X, Y, Z = np.meshgrid(ax[0][i:i + 24], ax[1], ax[2], indexing="ij")
            q = np.c_[X.ravel(), Y.ravel(), Z.ravel()]
            q_ok = np.nonzero(q[:, 2] > H - 1.0)[0]
            d, j = self.tree.query(q[q_ok], distance_upper_bound=reach + 3.6)
            hit = np.isfinite(d)
            if not hit.any():
                continue
            idx, j, p = q_ok[hit], j[hit], q[q_ok[hit]]
            e = p - self.P[j]
            along = (e * self.T[j]).sum(1)
            x, y = (e * self.S[j]).sum(1), (e * self.U[j]).sum(1)
            s = self.s[j] + np.clip(along, -0.3, 0.3)
            r, sail = np.interp(s, self.s, self.r), np.interp(s, self.s, self.sail)
            over = np.maximum(np.abs(along) - 0.3, 0.0)  # past an end of the spline
            rho = np.sqrt(x * x + y * y + over * over)
            th = np.arctan2(x, y)                         # 0 on the back, +-pi on the belly
            fit = np.clip(r / 2.6, 0.55, 1.0)
            skin = 0.30 * fit * self._scales(s, th)
            w = (s / (self.row * 1.05)) % 1.0             # belly plates: one lapped plate a row
            plate = 0.10 + 0.24 * fit * (1.0 - w) * _smooth(w / 0.14)
            belly = _smooth((np.abs(th) - 2.22) / 0.07)
            groove = 0.16 * np.exp(-((np.abs(th) - 2.2) * r / 0.16) ** 2)
            body = rho - r + 0.12 - (skin * (1 - belly) + plate * belly - groove)
            # sail: rays raked toward the tail, the web scalloped between them
            ht = y - r
            ray = np.abs(((s + 0.75 * np.maximum(ht, 0.0)) / 2.3) % 1.0 - 0.5) * 2.0  # 1 on a ray, 0 between
            top = sail * (0.62 + 0.38 * ray ** 2.0)
            half = config.fdm_min(0.68, 1.12) / 2 + 0.2 * _smooth((ray - 0.62) / 0.3) + 0.12 * np.clip(1 - ht, 0, 1)
            fin = np.maximum(np.maximum(np.abs(x) - half, (ht - top) * 0.8), -y)
            fin = np.where((sail > 0.15) & (over == 0), fin, 9.0)
            v = np.minimum(body, fin)
            flat = cur[i:i + 24].reshape(-1)
            flat[idx] = np.minimum(flat[idx], v)
            cur[i:i + 24] = flat.reshape(cur[i:i + 24].shape)


# x, y, z above the sea, radius, heading, sail
COILS = [(-15.2, -8.6, 8.4, 0.8, 100, 0.0), (-16.8, -6.2, 4.9, 1.05, 100, 0.0), (-17.3, -2.6, -2.4, 1.4, 90, 0.5),
         (-15.8, 3.8, 3.6, 1.8, 70, 1.7), (-12.2, 10.6, -3.4, 2.1, 50, 0.8), (-6.8, 15.2, 4.6, 2.4, 25, 2.2),
         (0.5, 17.0, 7.6, 2.65, 0, 2.7), (8.0, 15.2, 2.6, 2.8, -25, 2.2), (12.0, 11.6, -4.2, 2.9, -50, 0.8),
         (15.8, 5.4, 4.8, 2.9, -75, 2.5), (17.0, -1.6, -4.2, 2.8, -90, 0.8), (17.0, -5.0, -8.0, 2.6, -90, 0.0)]
NECK = [(-1.5, 10.0, -7.0, 3.7, -90, 0.0), (-0.6, 8.2, -2.0, 3.7, -90, 1.2), (0.9, 7.4, 3.0, 3.65, -90, 2.0),
        (1.3, 7.0, 8.0, 3.45, -90, 2.4), (0.6, 5.6, 13.0, 3.15, -90, 2.6), (0.0, 2.6, 18.0, 2.85, -90, 2.6),
        (0.0, -1.0, 21.4, 2.75, -90, 2.2), (0.0, -3.6, 22.4, 2.7, -90, 1.4)]


# ------------------------------------------------------------------ sea
def _crossings(body):
    z = body.P[:, 2] - W
    return [(body.P[i], body.r[i]) for i in np.nonzero(np.diff(np.sign(z)))[0]]


def _sea_height(X, Y, holes, seed):
    n1, n2, n3 = Noise2(6.5, seed), Noise2(1.7, seed + 1), Noise2(3.2, seed + 2)
    warp = n1(X, Y)
    out = np.zeros(np.broadcast(X, Y).shape)
    # crossing trains of sharp-crested swell
    for deg, lam, amp in ((62.0, 6.4, 0.62), (28.0, 3.7, 0.26), (104.0, 2.3, 0.12)):
        a = math.radians(deg)
        ph = (X * math.cos(a) + Y * math.sin(a)) / lam + 0.45 * warp * 6.4 / lam
        out = out + amp * (1.0 - 1.7 * np.abs(np.sin(math.pi * ph)) ** 0.85) * (0.75 + 0.45 * n3(X, Y))
    calm = np.ones_like(out)
    ring = np.zeros_like(out)
    for p, r in holes:
        q = np.sqrt((X - p[0]) ** 2 + (Y - p[1]) ** 2) - r
        g = np.exp(-np.maximum(q, 0.0) / 1.9)
        calm = np.minimum(calm, 1.0 - 0.75 * g)
        ring = ring + 0.42 * g * np.cos(2 * math.pi * q / 1.75)
    out = out * calm + ring + 0.07 * n2(X, Y)
    rad = np.sqrt(X ** 2 + Y ** 2)
    t = _smooth((R_TOP - 0.35 - rad) / 2.6)
    return (H + 0.05) * (1 - t) + (W + out) * t


def _splash(f, p, r, rng):
    """Foam collar and a crown of thrown drops where the body breaks the surface."""
    n = max(9, int(r * 6.5))
    for i in range(n):
        a = 2 * math.pi * (i + rng.uniform(-0.3, 0.3)) / n
        o = _v(math.cos(a), math.sin(a), 0)
        q = _v(p[0], p[1], W) + o * (r + 0.35 + rng.uniform(-0.1, 0.35))
        if np.hypot(q[0], q[1]) > R_TOP - 1.6:
            continue
        f.add(Sphere(q + _v(0, 0, 0.15), rng.uniform(0.5, 0.78)), k=0.35)
        if i % 2 == 0:
            hgt = rng.uniform(1.0, 2.1)
            t = q + o * 0.75 * hgt + _v(0, 0, hgt)
            f.add(Tube([q, q + o * 0.18 * hgt + _v(0, 0, 0.6 * hgt), t], [0.8, 0.55, 0.36]), k=0.4)


# ------------------------------------------------------------------ wings
def _wing(f, s, root, arm, tips, rear, t, r0):
    """One wing: arm through root..wrist, finger rays from the wrist to the tips, membrane back to `rear` on the
    body. s = +1 left, -1 right; points are given for the left side."""
    m = _v(s, 1, 1)
    arm = [np.asarray(p, float) * m for p in [root] + arm]
    tips = [np.asarray(p, float) * m for p in tips]
    rear = np.asarray(rear, float) * m
    wrist = arm[-1]
    A = spline(arm, 6)
    f.add(Tube(A, np.linspace(r0, r0 * 0.62, len(A))), k=0.5)
    f.add(Sphere(wrist, r0 * 0.72), k=0.25)
    rays = []
    for i, tip in enumerate(tips):
        c = 0.5 * (wrist + tip) + _v(0, 0.9, 0.9 - 0.25 * i) * np.linalg.norm(tip - wrist) * 0.09
        Q = spline([wrist, c, tip], 6)
        rays.append(polyline(Q))
        f.add(Tube(Q, np.linspace(r0 * 0.6, config.r_feature(0.40), len(Q))), k=0.15)
    claw = wrist + _v(0.5 * s, -1.3, 1.3) * r0
    f.add(Tube([wrist, 0.5 * (wrist + claw) + _v(0.25 * s, 0, 0.35), claw], [r0 * 0.6, r0 * 0.5, 0.36]), k=0.15)
    hint = (0, 1, 0)
    for a, b in zip(rays[:-1], rays[1:]):
        for op in membrane_ops(a, b, t, nu=8, nv=4, scallop=0.2, sag=0.55, hint=hint):
            f.apply(op[1], op[0], op[2], reach=0.2)
    back = polyline([A[-1]] + A[::-1][1:] + [rear])
    # inner panel: last ray against the arm and the body
    for op in membrane_ops(rays[-1], back, t, nu=9, nv=5, scallop=0.16, sag=0.6, hint=hint):
        f.apply(op[1], op[0], op[2], reach=0.2)
    mid = polyline([A[-1], 0.5 * (tips[-1] + rear) * 0.92 + 0.08 * A[-1]])
    f.add(Tube([mid(u) + _v(0, 0.35, 0) for u in np.linspace(0, 0.9, 7)], np.linspace(r0 * 0.5, 0.36, 7)), k=0.15)


# ------------------------------------------------------------------ moon
def _moon(f, bites, seed):
    rng = np.random.default_rng(seed)
    n = 46
    i = np.arange(n) + 0.5
    ph, th = np.arccos(1 - 2 * i / n), math.pi * (1 + 5 ** 0.5) * i
    C = np.c_[np.cos(th) * np.sin(ph), np.sin(th) * np.sin(ph), np.cos(ph)] + rng.normal(0, 0.09, (n, 3))
    C /= np.linalg.norm(C, axis=1, keepdims=True)
    rad = rng.choice([0.34, 0.45, 0.6, 0.85, 1.15], n, p=[0.3, 0.28, 0.22, 0.13, 0.07])
    face = [(_n((-0.42, -0.86, 0.2)), 1.45), (_n((0.5, -0.8, -0.3)), 1.15), (_n((0.2, -0.95, 0.32)), 0.75),
            (_n((-0.9, -0.3, -0.25)), 1.2), (_n((0.93, -0.25, 0.22)), 1.3)]   # big ones where they are seen
    keep = [all(np.linalg.norm(c - d) * MOON_R > r + q + 0.1 for d, q in face) for c, r in zip(C, rad)]
    C, rad = C[keep], rad[keep]
    C, rad = np.r_[C, [c for c, _ in face]], np.r_[rad, [r for _, r in face]]
    maria, grain = Noise3(3.4, seed + 1), Noise3(0.5, seed + 2)
    cracks = []
    for b in bites:
        u = _n(b - MOON)
        a, c, _ = frame(u)
        for _ in range(3):
            g = rng.uniform(0, 2 * math.pi)
            pts, d = [u], math.cos(g) * a + math.sin(g) * c
            for _ in range(5):
                d = _n(d + rng.normal(0, 0.45, 3))
                pts.append(_n(pts[-1] + d * 0.085))
            cracks.append(np.asarray(pts) * MOON_R)
    crack_pts = np.concatenate([np.concatenate([np.linspace(a, b, 8) for a, b in zip(q[:-1], q[1:])]) for q in cracks])
    tree = cKDTree(crack_pts)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y, z = X - MOON[0], Y - MOON[1], Z - MOON[2]
        q = np.sqrt(x * x + y * y + z * z)
        d = q - MOON_R
        near = np.abs(d) < 0.9
        L = np.maximum(q[near], 1e-6)
        U = np.c_[x[near] / L, y[near] / L, z[near] / L]
        h = -0.16 * _smooth((maria(U[:, 0] * MOON_R + 9, U[:, 1] * MOON_R + 9, U[:, 2] * MOON_R + 9) - 0.05) / 0.12)
        h += 0.035 * grain(X[near], Y[near], Z[near])
        for c, r in zip(C, rad):
            g = np.linalg.norm(U - c, axis=1) * MOON_R / r
            m = g < 1.7
            dep = min(0.42, 0.42 * r + 0.08)
            gm = g[m]
            h[m] += np.where(gm < 1.0, -dep + (dep + 0.17) * gm ** 3.0, 0.17 * np.exp(-((gm - 1.0) / 0.26) ** 2))
        k, _ = tree.query(U * MOON_R, distance_upper_bound=0.5)
        h -= 0.34 * np.clip(1.0 - np.minimum(k, 1.0) / 0.24, 0.0, 1.0)
        out = d.copy()
        out[near] = d[near] - h
        return out
    f.add(Func(fn, MOON - MOON_R - 0.6, MOON + MOON_R + 0.6), k=0.0)


# ------------------------------------------------------------------ head
def _pebbles(cell, seed):
    """Rounded skin plates: distance to the cell walls of a jittered lattice."""
    rng = np.random.default_rng(seed)
    g = np.arange(-8.0, 8.0, cell)
    pts = np.stack(np.meshgrid(g, g, g, indexing="ij"), -1).reshape(-1, 3)
    pts = pts + rng.uniform(-0.33, 0.33, pts.shape) * cell + SKULL
    tree = cKDTree(pts)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d, _ = tree.query(np.c_[X.ravel(), Y.ravel(), Z.ravel()], k=2)
        return -0.2 * _smooth((d[:, 1] - d[:, 0]) / (0.42 * cell)).reshape(X.shape)
    return fn


def _jaws():
    """Centre lines of the jaw rails (left side) hugging the moon, and the tooth anchors on them."""
    up = [_v(2.5, -4.6, 1.6), _v(2.75, -7.4, 2.55), _v(2.35, -10.4, 2.45), _v(1.35, -13.4, 1.3), _v(0.55, -15.0, -0.1)]
    lo = [_v(2.7, -3.6, -2.6), _v(2.75, -5.9, -6.4), _v(2.35, -8.7, -8.7), _v(1.45, -11.7, -9.35), _v(0.6, -13.7, -8.7)]
    off = _v(0, 0, SKULL[2])
    # stand the rails off the crust, so the teeth show between lip and moon
    out = lambda q: [MOON + (p + off - MOON) * (1.03 if i == 0 else 1.14) for i, p in enumerate(q)]
    return out(up), out(lo)


def _head(f, seed):
    bites = []
    up, lo = _jaws()
    peb = _pebbles(0.95, seed)
    skin = Field(SKULL - _v(5.5, 15.0, 14.0), SKULL + _v(5.5, 5.5, 8.0), f.h)
    skin.add(Ellipsoid(SKULL + _v(0, 0.2, 0.0), (3.1, 3.7, 2.7), rot_matrix(-8, 0, 0)))
    skin.add(Ellipsoid(SKULL + _v(0, -3.0, 1.6), (2.3, 3.4, 1.7), rot_matrix(6, 0, 0)), k=1.0)       # forehead to snout
    for s in (-1, 1):
        m = _v(s, 1, 1)
        U, L = np.asarray(spline([p * m for p in up], 7)), np.asarray(spline([p * m for p in lo], 7))
        skin.add(Tube(U, np.linspace(1.2, 0.85, len(U))), k=0.7)
        skin.add(Tube(L, np.linspace(1.25, 0.8, len(L))), k=0.7)
        skin.add(Ellipsoid(SKULL + _v(s * 2.5, 0.3, -1.6), (1.25, 2.1, 2.3)), k=0.7)                 # jaw muscle
    U0, L0 = spline([p * _v(0, 1, 1) + _v(0, 0, 0.55) for p in up], 7), spline([p * _v(0, 1, 1) + _v(0, 0.1, -0.35) for p in lo], 7)
    skin.add(Tube(U0, np.linspace(2.0, 0.95, len(U0))), k=0.9)      # roof of the snout
    skin.add(Tube(L0, np.linspace(1.5, 0.8, len(L0))), k=0.9)      # floor of the lower jaw
    for i, rad in ((3, 0.75), (8, 0.75), (13, 0.68), (18, 0.55)):                                  # knobs down the snout
        c = U0[i] + _v(0, 0.2, 1.75 - 0.045 * i)
        skin.add(Cone(c - _v(0, 0, 0.6), c + _v(0, 0.6, 0.75), rad, 0.38), k=0.3)
    # skin plates over the whole head, faded out toward the lips
    g = skin.grid()
    near = np.abs(skin.d) < 0.7
    X, Y, Z = (np.broadcast_to(a, skin.d.shape)[near] for a in g)
    lips = cKDTree(np.concatenate([np.asarray(spline([p * _v(s, 1, 1) for p in q], 12)) for s in (-1, 1) for q in (up, lo)]))
    fade = _smooth((lips.query(np.c_[X, Y, Z])[0] - 1.1) / 0.7)
    skin.d[near] += (peb(X, Y, Z) * (0.25 + 0.75 * fade)).astype(np.float32)
    f.add(Func(lambda X, Y, Z: _resample(skin, X, Y, Z), skin.lo + 0.3, skin.lo + skin.h * (skin.n - 1) - 0.3), k=0.35)

    for s in (-1, 1):
        m = _v(s, 1, 1)
        U, L = polyline(spline([p * m for p in up], 8)), polyline(spline([p * m for p in lo], 8))
        # teeth: the front pairs longest, every one aimed at the moon
        for rail, us, ln in ((U, (0.36, 0.5, 0.64, 0.78, 0.93), (1.2, 1.35, 1.5, 1.8, 2.2)),
                             (L, (0.40, 0.53, 0.66, 0.79, 0.93), (1.2, 1.3, 1.5, 1.8, 2.1))):
            for u, l in zip(us, ln):
                p = rail(u)
                inward = _n(MOON - p)
                q = p + inward * 0.45 + _v(0.35 * s, 0, 0)
                tip = MOON - _n(MOON - q) * min(MOON_R - 0.25, np.linalg.norm(MOON - q) - l * 0.6)
                f.add(Tube([q, 0.5 * (q + tip) + _v(0.12 * s, -0.12, 0), tip], [0.62, 0.52, 0.34]), k=0.12)
                if u > 0.6:
                    bites.append(tip)
        # nostril, brow, eye
        n = U(0.93) + _v(0.62 * s, -0.25, 0.75)
        f.add(Sphere(n, 0.62), k=0.25)
        f.sub(Sphere(n + _v(0.32 * s, -0.42, 0.18), 0.32), k=0.08)
        e = SKULL + _v(2.75 * s, -2.3, 1.45)
        f.sub(Sphere(e + _v(0.75 * s, -0.35, 0), 1.25), k=0.2)
        f.add(Sphere(e, 1.0), k=0.0)
        f.sub(Ellipsoid(e + _v(0.95 * s, -0.3, 0.05), (0.32, 0.17, 0.62), rot_matrix(0, 0, -15 * s)), k=0.05)  # slit pupil
        f.add(Tube([e + _v(-0.5 * s, -1.75, 0.35), e + _v(0.25 * s, -0.85, 0.95), e + _v(0.55 * s, 0.4, 1.15),
                    e + _v(0.75 * s, 1.9, 1.5)], [0.45, 0.6, 0.6, 0.38]), k=0.2)                    # brow
        f.add(Tube([e + _v(0.1 * s, -1.1, -0.75), e + _v(0.45 * s, 0, -1.05), e + _v(0.2 * s, 1.1, -0.6)], [0.38, 0.42, 0.38]), k=0.15)
        # ringed horn sweeping back and up
        h0 = SKULL + _v(1.55 * s, 0.6, 2.0)
        Q = np.asarray(spline([h0, h0 + _v(0.9 * s, 1.7, 1.7), h0 + _v(1.7 * s, 4.1, 2.4), h0 + _v(1.9 * s, 6.3, 4.1)], 9))
        t = np.linspace(0, 1, len(Q))
        f.add(Tube(Q, 1.02 - 0.62 * t), k=0.3)
        for i in range(2, len(Q) - 7, 3):
            f.add(Torus(Q[i], _n(Q[i + 1] - Q[i - 1]), 0.98 - 0.62 * t[i], 0.2), k=0.12)
        h1 = SKULL + _v(2.3 * s, 0.7, 0.9)
        f.add(Tube([h1, h1 + _v(1.1 * s, 1.3, 0.7), h1 + _v(1.7 * s, 3.0, 1.7)], [0.72, 0.55, 0.36]), k=0.25)  # side horn
        # gill frill: a webbed fan behind the jaw
        g0 = SKULL + _v(2.7 * s, 1.0, -1.7)
        ends = [g0 + _v(x * s, y, z) for x, y, z in ((3.7, 2.4, 1.9), (4.3, 2.3, -0.4), (3.9, 2.0, -2.6), (2.6, 1.6, -4.3))]
        rays = []
        for q in ends:
            rays.append(polyline([g0, 0.5 * (g0 + q) + _v(0.25 * s, -0.3, 0), q]))
            f.add(Tube([rays[-1](u) for u in np.linspace(0, 1, 6)], np.linspace(0.6, 0.4, 6)), k=0.15)
        for a, b in zip(rays[:-1], rays[1:]):
            for op in membrane_ops(a, b, config.fdm_min(0.72, 1.1), nu=5, nv=3, scallop=0.24, sag=0.15, hint=(0, 1, 0)):
                f.apply(op[1], op[0], op[2], reach=0.2)
        # the long whiskers ("wires" at the sides of the mouth), curling back
        w0 = U(0.84) + _v(0.7 * s, 0, 0.1)
        Q = spline([w0, w0 + _v(2.4 * s, -0.5, 0.9), w0 + _v(4.4 * s, 1.0, 0.0), w0 + _v(5.0 * s, 3.4, -2.0),
                    w0 + _v(6.4 * s, 4.6, -3.2), w0 + _v(7.4 * s, 4.0, -2.2)], 7)
        f.add(Tube(Q, np.linspace(0.62, config.r_haft(0.46), len(Q))), k=0.2)
        c0 = L(0.8) + _v(0.2 * s, 0.2, -0.6)
        Q = spline([c0, c0 + _v(0.5 * s, 0.2, -1.6), c0 + _v(0.9 * s, 0.9, -2.9), c0 + _v(1.7 * s, 0.9, -3.7)], 6)
        f.add(Tube(Q, np.linspace(0.6, config.r_haft(0.45), len(Q))), k=0.2)                          # chin barbel
        for u, l in ((0.12, 1.5), (0.3, 1.25), (0.48, 1.0)):                                          # spines under the jaw
            p = L(u) + _v(0.7 * s, 0.4, -0.4)
            f.add(Cone(p, p + _n((0.7 * s, 0.9, -0.5)) * l, 0.55, 0.36), k=0.2)
    # tongue lapping up the side of the moon
    tg = [MOON + _n(q) * (MOON_R + 0.12) for q in ((0.15, 0.2, -1.0), (0.55, -0.35, -0.85), (0.9, -0.6, -0.4),
                                                   (0.95, -0.75, 0.15), (0.72, -0.95, 0.55))]
    Q = spline(tg, 7)
    f.add(Tube(Q, np.r_[np.linspace(0.95, 0.75, len(Q) - 5), np.linspace(0.7, 0.4, 5)]), k=0.1)
    return bites


def _resample(fld, X, Y, Z):
    X, Y, Z = np.broadcast_arrays(X, Y, Z)
    c = np.stack([(X - fld.lo[0]) / fld.h, (Y - fld.lo[1]) / fld.h, (Z - fld.lo[2]) / fld.h]).reshape(3, -1)
    return map_coordinates(fld.d, c, order=1, mode="nearest").reshape(X.shape)


# ------------------------------------------------------------------ tail fluke, boat
def _fluke(f, body):
    p, back = body.P[0], -body.T[0]
    side = body.S[0]
    for s in (-1, 1):
        tips = [p + back * 1.6 + side * s * 6.0 + _v(0, 0, 1.4), p + back * 2.9 + side * s * 4.5 + _v(0, 0, 0.6),
                p + back * 2.7 + side * s * 2.5, p + back * 1.9 + side * s * 0.5]
        a0 = p - back * 0.8
        rays = []
        for i, q in enumerate(tips):
            Q = spline([a0, 0.5 * (a0 + q) - back * (0.5 - 0.15 * i), q], 6)
            rays.append(polyline(Q))
            f.add(Tube(Q, np.linspace(0.72 if i == 0 else 0.55, 0.4, len(Q))), k=0.2)
        for a, b in zip(rays[:-1], rays[1:]):
            for op in membrane_ops(a, b, config.fdm_min(0.75, 1.1), nu=6, nv=3, scallop=0.12, sag=0.1, hint=back):
                f.apply(op[1], op[0], op[2], reach=0.2)


def _boat(f):
    """Bangka with two outriggers: a paddler in the stern and a villager standing to beat a gong at the dragon."""
    z = W + 0.75
    M = rot_matrix(0, 0, BOAT_YAW) @ rot_matrix(0, -5, 0)     # bow (+x) up on the swell
    c = _v(BOAT[0], BOAT[1], z)
    w = lambda *q: c + M @ _v(*q)
    L = 5.6

    def hull(X, Y, Z, grow=0.0):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        x, y, h = (M[0, i] * dx + M[1, i] * dy + M[2, i] * dz for i in range(3))
        t = np.clip(np.abs(x) / L, 0, 1.2)
        beam = 1.45 * np.sqrt(np.maximum(1 - t ** 2.4, 0.0)) + 0.02
        sheer = 0.9 + 1.0 * t ** 2.5
        keel = -1.0 + 0.9 * t ** 3
        e = np.clip((h - keel) / (sheer - keel), 0.02, 1.0) ** 0.45
        side = (np.abs(y) - beam * e + grow) * 0.8
        if grow:  # the hollow: open at the top, bow and stern left solid
            return np.maximum(np.maximum(side, np.abs(x) - 3.9), np.maximum(h - 9.0, (keel + grow - h) * 0.8))
        return np.maximum(np.maximum(side, np.abs(x) - 5.3), np.maximum(h - sheer, (keel - h) * 0.8))
    lo, hi = c - 6.6, c + 6.6
    f.add(Func(hull, lo, hi), k=0.0)
    f.sub(Func(lambda X, Y, Z: np.maximum(hull(X, Y, Z, config.fdm_min(0.62, 0.8)), c[2] - 0.25 - Z), lo, hi), k=0.05)
    for sg in (-1, 1):
        f.add(Cone(w(5.0 * sg, 0, -0.1), w(5.35 * sg, 0, 1.75), 0.55, 0.5), k=0.15)                     # stem posts
    for x in (-2.7, 0.2, 2.6):
        f.add(Cone(w(x, -1.3, 0.8), w(x, 1.3, 0.8), 0.4), k=0.08)                                      # thwarts
    for sg in (-1, 1):
        for x in (-2.0, 2.1):
            f.add(Tube(spline([w(x, 0.9 * sg, 0.95), w(x, 2.3 * sg, 1.35), w(x, 3.5 * sg, 0.1)], 5), [0.42] * 11), k=0.1)
        f.add(Tube(spline([w(-3.7, 3.5 * sg, 0.0), w(0, 3.5 * sg, -0.05), w(3.4, 3.5 * sg, 0.1), w(4.4, 3.4 * sg, 0.6)], 5),
                   [0.48] * 16), k=0.1)                                                                 # outrigger float

    up = _v(0, 0, 1.0)
    fw = M @ _v(1, 0, 0)
    # paddler, sitting in the stern
    b = w(-2.7, 0, 1.0)
    f.add(Cone(b, b + up * 1.7 + fw * 0.25, 0.78, 0.66), k=0.15)
    hd = b + up * 2.75 + fw * 0.35
    f.add(Sphere(hd, 0.62), k=0.12)
    f.add(Cone(hd + up * 0.35, hd + up * 1.0, 1.15, 0.36), k=0.05)                                     # salakot hat
    grip, blade = w(-2.2, -0.8, 2.7), w(-3.2, -2.3, -0.5)
    f.add(Cone(grip + (grip - blade) * 0.12, blade, 0.40), k=0.05)
    f.add(Ellipsoid(blade + _v(0, 0, 0.4), (0.7, 0.45, 1.1), M), k=0.1)
    for q in (grip, 0.6 * grip + 0.4 * blade):
        f.add(Tube([b + up * 1.6, 0.5 * (b + up * 1.6 + q) + fw * 0.35, q], [0.42, 0.4, 0.42]), k=0.12)
    # gong beater, standing amidships and turned to the dragon
    b = w(1.2, 0, -0.1)
    to = _n(_v(MOON[0] - b[0], MOON[1] + 6 - b[1], 0))
    rt = _v(to[1], -to[0], 0)
    hip = b + up * 2.5
    for sg in (-1, 1):
        f.add(Tube([b + rt * 0.55 * sg, b + rt * 0.6 * sg + up * 1.3 + to * 0.2, hip + rt * 0.3 * sg], [0.5, 0.47, 0.55]), k=0.15)
    ch = hip + up * 1.75 - to * 0.15
    f.add(Cone(hip, ch, 0.72, 0.85), k=0.2)
    f.add(Torus(hip + up * 0.1, up, 0.72, 0.24), k=0.08)
    hd = ch + up * 1.4 - to * 0.05
    f.add(Sphere(hd, 0.64), k=0.12)
    f.add(Sphere(hd - to * 0.2 + up * 0.18, 0.68), k=0.08)                                             # hair
    f.add(Torus(hd + up * 0.15, up, 0.62, 0.2), k=0.05)                                                # headcloth
    g = ch + up * 1.5 - rt * 1.9 + to * 0.7
    f.add(Tube([ch - rt * 0.7 + up * 0.2, ch - rt * 1.45 + up * 0.5 + to * 0.2, g + up * 0.7], [0.45, 0.42, 0.42]), k=0.12)
    gu = _n(rt * 0.75 + to * 0.65)
    f.add(Cone(g - gu * 0.12, g + gu * 0.12, 0.6), k=0.0)
    f.add(Ellipsoid(g, (1.35, 1.35, 0.45), np.stack(frame(gu), 1)), k=0.05)
    f.add(Torus(g + gu * 0.35, gu, 1.2, 0.36), k=0.08)
    f.add(Sphere(g + gu * 1.2, 0.5), k=0.1)
    m = ch + rt * 1.9 + up * 1.7 + to * 0.3
    f.add(Tube([ch + rt * 0.7 + up * 0.2, ch + rt * 1.6 + up * 0.5, m], [0.45, 0.42, 0.42]), k=0.12)
    f.add(Cone(m, m + up * 1.4 - rt * 0.5, 0.38), k=0.05)
    f.add(Sphere(m + up * 1.5 - rt * 0.55, 0.62), k=0.05)


def _fill_voids(f):
    """Make air pockets sealed inside the figure solid (they would trap resin)."""
    air, n = label(f.d >= 0)
    outside = air[0, 0, -1]
    f.d[(air > 0) & (air != outside)] = -f.h


def build(seed=2043):
    global HEAD_TOP
    rng = np.random.default_rng(seed)
    f = Field((-24.8, -R_TOP, H - 0.8), (24.8, R_TOP, H + 37.0), config.vox(0.115))
    coils, neck = Body(COILS, 15), Body(NECK, 18)
    holes = _crossings(coils) + _crossings(neck)
    # sea
    X, Y, Z = f.grid()
    top = _sea_height(X[:, :, :1], Y[:, :, :1], holes, seed)
    f.d = np.maximum(np.maximum((Z - top) * 0.8, (H - 0.6) - Z), np.sqrt(X ** 2 + Y ** 2) - (R_TOP - 0.3)).astype(np.float32)
    for p, r in holes:
        _splash(f, p, r, rng)
    coils.into(f)
    neck.into(f)
    _fluke(f, coils)
    t = config.fdm_min(0.72, 1.1)
    for s in (-1, 1):
        _wing(f, s, (2.0, 6.0, W + 12.6), [(5.8, 8.2, W + 14.0), (10.2, 8.8, W + 20.6)],
              [(14.6, 9.6, W + 30.0), (20.2, 9.6, W + 26.0), (21.6, 8.8, W + 19.4), (17.6, 7.8, W + 13.6)],
              (3.0, 7.0, W + 8.4), t, 1.25)
        _wing(f, s, (3.2, 6.6, W + 5.0), [(5.4, 5.4, W + 5.4), (7.4, 4.2, W + 7.6)],
              [(10.0, 3.4, W + 11.0), (11.8, 2.6, W + 8.0), (10.6, 2.2, W + 4.6)],
              (3.4, 6.2, W + 2.2), t, 0.9)
    bites = _head(f, seed)
    _moon(f, bites, seed + 7)  # after the head: its cracks start at the tooth marks
    _boat(f)
    HEAD_TOP = float(SKULL[2] + 3.6 - H)
    if config.FDM:
        f.d -= FDM_GROW
    f.d = np.maximum(f.d, (H - 0.6) - Z).astype(np.float32)
    _fill_voids(f)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold().simplify(config.vox(0.008))
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(x, 1) for x in p.bounding_box()]) for p in parts])
        m = max(parts, key=lambda p: p.volume())
    return bevel_base(META["diam"]) + m


def measure_height(m):
    """Crown of the head above the base top (horns and wings excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bakunawa.py",
#  "items": [
#   {"id": "detail:bakunawa", "name": "Bakunawa", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/bakunawa.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["dragon"],
#     "environment": ["water"],
#     "features": ["fins", "horns", "moon", "outrigger boat", "sea serpent", "waves", "whiskers", "wings"],
#     "origin": ["philippine"],
#     "pose": ["reared out of the sea with the moon in its jaws"],
#     "race": ["bakunawa"],
#     "role": ["devourer"],
#     "weapons": ["bite"]}}
#  ]}
# ///
