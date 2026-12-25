"""Cerberus, Large, 50 mm base: the three-headed hound of Hades, planted on the threshold of the underworld in front
of its broken gate. Its serpent tail rears over its back and snakes stand up out of its mane.

Detail pass: sculpted at 50 mm in place of the Death Dog enlarged 1.85 times with a third head.
- Heads: three heavy mastiff-wolf heads on their own long necks, fanned well apart: the middle one high and roaring,
  its left one turned out and barking, its right one low, growling over a dead man who tried to crawl out.
- Body: broad chest with a shoulder mass for the three necks, ribs over a tucked belly, thighs, hocks and tendons,
  under a layered coat; pointed locks of mane round the neck roots and down the chest.
- Snakes: a scaled serpent for a tail (`_Snake`: diamond scales and belly plates measured in the frame of its spine),
  striking forward over the back, and small snakes along the napes and the spine.
- Iron: a studded collar on each neck; the chain on the left one is snapped, its end lying on the ground.

Base (rocky): a cracked marble threshold; the gate frame of two fluted Doric columns, the left one still carrying a
stump of the lintel and one barred leaf, the right one broken off, its drum rolled away and its leaf torn down; the
dead man, obols (the ferryman's fare) and the honey-cake with which the Sibyl got past.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix, smax
from detailed.biped import strap
from detailed.bodyfur import LockFur
from detailed.bugbear import first_hit
from detailed.canine import FurRegion, _basis, _n, fur_pass, surface_details
from detailed.chain_devil import chain
from detailed.dire_wolf import ear_ops, foreleg_ops, head_ops, hindleg_ops
from detailed.folk import Torus
from detailed.nemean_lion import _limb, _lock
from detailed.undead import skull_ops, spline
from detailed.wolf import paw_ops

META = {"name": "Cerberus", "diam": 50.0, "size": "L", "height": 30.7, "color": (128, 114, 108)}
TAGS = {"category": "monster", "race": "cerberus", "creature_type": "monstrosity", "role": "guardian",
        "weapons": ["bites", "serpent tail"], "gear": ["iron collars", "broken chain"], "armor": "none",
        "features": ["three heads", "serpent tail", "mane of snakes", "snarl", "claws", "broken gate", "honey-cake"],
        "pose": "planted before the gate, three heads fanned out and snarling"}
HEAD_TOP = None
SH = 1.6  # head scale
STEP = 1.9  # height of the threshold


class _Snake(Func):
    """Scaled snake body through the points `pts` with radii `rs` (interpolated along its length).

    The scales are laid out on the unrolled skin (length along the spine by angle round it), in a frame carried along
    the spine without twist, so the rows follow every bend. n: scales round the body; amp: relief (mm)."""

    def __init__(self, pts, rs, n, amp, up=(0, 0, 1), n_per=14):
        Q = np.array(spline(pts, n_per))
        s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))]
        self.rs = np.interp(s / s[-1], np.linspace(0, 1, len(rs)), rs)
        T = np.gradient(Q, axis=0)
        T /= np.linalg.norm(T, axis=1, keepdims=True)
        U = np.zeros_like(Q)
        u = np.asarray(up, float)
        for i in range(len(Q)):
            u = _n(u - T[i] * (u @ T[i]))
            U[i] = u
        self.Q, self.s, self.T, self.U, self.V = Q, s, T, U, np.cross(T, U)
        self.tree, self.n, self.amp = cKDTree(Q), n, amp
        self.pitch = 2 * math.pi * float(np.max(self.rs)) / n
        r = float(np.max(self.rs)) + amp
        super().__init__(self._d, Q.min(0) - r, Q.max(0) + r)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        P = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        _, i = self.tree.query(P)
        best = None
        for j0 in (np.maximum(i - 1, 0), np.minimum(i, len(self.Q) - 2)):  # the two segments that meet at i
            a, ab = self.Q[j0], self.Q[j0 + 1] - self.Q[j0]
            t = np.clip(((P - a) * ab).sum(1) / (ab * ab).sum(1), 0, 1)
            w = P - a - ab * t[:, None]
            d = np.linalg.norm(w, axis=1)
            cur = (d - (self.rs[j0] * (1 - t) + self.rs[j0 + 1] * t), j0, t, w)
            if best is None:
                best = cur
            else:
                m = cur[0] < best[0]
                best = tuple(np.where(m[:, None] if q.ndim == 2 else m, q, p) for p, q in zip(best, cur))
        d, j, t, w = best
        near = np.abs(d) < 0.6
        if self.amp > 0 and near.any():
            j, t, w = j[near], t[near], w[near]
            U = self.U[j] * (1 - t)[:, None] + self.U[j + 1] * t[:, None]
            V = self.V[j] * (1 - t)[:, None] + self.V[j + 1] * t[:, None]
            a = (self.s[j] * (1 - t) + self.s[j + 1] * t) / (self.pitch * 1.5)
            th = np.arctan2((w * V).sum(1), (w * U).sum(1))
            b = self.n * th / (2 * math.pi)
            fu, fv = (a + b) % 1.0, (a - b) % 1.0
            e = np.minimum(np.minimum(fu, 1 - fu), np.minimum(fv, 1 - fv))
            sc = np.clip(e / 0.22, 0, 1) - 0.3 * (fu + fv) / 2
            fb = (a * 1.6) % 1.0
            belly = np.clip(np.minimum(fb, 1 - fb) / 0.2, 0, 1) - 0.3 * fb
            k = np.clip((np.abs(th) - 2.25) / 0.2, 0, 1)
            d[near] -= self.amp * ((1 - k) * sc + k * belly)
        return d.reshape(X.shape) * 0.9


def _snake_head(f, p, d, up, s, gape=34.0, fangs=False):
    """A viper's head at p looking along d: wide jaws, brow ridges, eyes, open mouth, tongue. s: half length (mm)."""
    d = _n(d)
    M = _basis(d, up)  # columns: across, up, forward
    P = lambda x, y, z: p + s * (M @ np.array([x, y, z], float))  # noqa: E731
    rf = config.r_feature
    lo = M @ rot_matrix(gape, 0, 0)
    f.add(Ellipsoid(P(0, 0.05, 0.0), np.array([0.82, 0.55, 0.8]) * s, M), k=0.35 * s)
    f.add(Ellipsoid(P(0, 0.12, 0.75), np.array([0.6, 0.36, 0.85]) * s, M), k=0.25 * s)
    f.add(Ellipsoid(P(0, -0.12, 0.1) + lo @ np.array([0, -0.12, 0.65]) * s, np.array([0.5, 0.25, 0.8]) * s, lo), k=0.12 * s)
    for sx in (-1, 1):
        f.add(Ellipsoid(P(sx * 0.52, -0.02, -0.1), np.array([0.42, 0.36, 0.55]) * s, M), k=0.2 * s)  # venom glands
        f.add(Ellipsoid(P(sx * 0.4, 0.42, 0.55), np.array([0.2, 0.15, 0.42]) * s, M), k=0.1 * s)  # brow ridge
        f.add(Sphere(P(sx * 0.5, 0.26, 0.62), 0.19 * s), k=0.03 * s)  # eye
        if fangs:
            f.add(Cone(P(sx * 0.3, -0.05, 1.22), P(sx * 0.28, -0.62, 1.12), rf(0.26), rf(0.12) if config.FDM else 0.12), k=0.06)
            f.sub(Sphere(P(sx * 0.2, 0.3, 1.52), 0.1 * s), k=0.05)  # nostril
    if fangs:
        a, m = P(0, -0.3, 0.6), P(0, -0.45, 1.9)
        f.add(_limb([a, (a + m) / 2 + M[:, 1] * 0.1 * s, m], [rf(0.3)] * 3, 3), k=0.05)
        for sx in (-1, 1):
            f.add(_limb([m, m + s * (M @ np.array([sx * 0.22, 0.05, 0.42]))], [rf(0.3), rf(0.26)], 2), k=0.05)


def _column(c, height, r, top_n=(0, 0, 1), capital=False, crust=None):
    """Fluted Doric shaft standing at c; top_n tilts the broken top."""
    c, tn = np.asarray(c, float), _n(top_n)

    def fn(X, Y, Z):
        x, y, z = X - c[0], Y - c[1], Z - c[2]
        rr = np.sqrt(x * x + y * y)
        a = np.arctan2(y, x) * 12 / (2 * math.pi)
        rad = r * (1 - 0.012 * z)
        fl = config.fdm_pick(0.26, 0.22) * (1 - np.abs((a % 1.0) * 2 - 1) ** 2.2)  # flutes with sharp arrises
        d = rr - (rad - fl)
        cut = tn[0] * x + tn[1] * y + tn[2] * (z - height)
        if crust is not None:
            chips = crust(X, Y, Z)
            d = d + 0.3 * np.clip(chips - 0.35, 0, 1)
            cut = cut + (0 if capital else 0.55 * chips)
        return np.maximum(d, cut) * 0.85
    e = np.array([r + 0.3, r + 0.3, 0])
    return Func(fn, c - e - (0, 0, 1.0), c + e + (0, 0, height + 2.0))


def _gate_leaf(f, o, across, up, w, hgt, r, broken=()):
    """Barred gate leaf: frame, bars with spear points, a riveted cross rail and a ring. o: lower hinge corner."""
    across, up = _n(across), _n(up)
    n = np.cross(across, up)
    M = np.stack([across, up, n], 1)
    P = lambda x, y: o + across * x + up * y  # noqa: E731
    t = config.fdm_pick(0.5, 0.62)
    for y in (0.7, hgt * 0.52, hgt * 0.86):
        f.add(Box(P(w / 2, y), np.array([w / 2, 0.62, t]), 0.12, M), k=0.05)
    nb = 5
    for j in range(nb):
        x = 0.55 + (w - 1.1) * j / (nb - 1)
        top = hgt
        if j in broken:
            top = hgt * 0.52
        f.add(_limb([P(x, 0.2), P(x, top)], [r, r], 2), k=0.06)
        if j not in broken:  # leaf-shaped spear point
            q = P(x, top)
            f.add(Ellipsoid(q + up * 0.7, np.array([0.72, 1.35, max(0.42, r)]), M), k=0.08)
        for y in (0.7, hgt * 0.52, hgt * 0.86):
            if y < top:
                for sg in (-1, 1):
                    f.add(Sphere(P(x, y) + n * sg * t, config.r_feature(0.33)), k=0.04)  # rivets
    f.add(Torus(P(w * 0.62, hgt * 0.52 - 1.5) + n * 0.35, n, 1.05, config.r_feature(0.33)), k=0.05)


def _ground(H, R_top, seed):
    """Threshold, gate, dead man, cake, coins."""
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    n1, n2 = Noise3(2.2, seed), Noise3(0.8, seed + 1)
    rf = config.r_feature
    crust = lambda X, Y, Z: n1(X, Y, Z) + 0.35 * n2(X, Y, Z)  # noqa: E731
    g = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 27.5), config.vox(0.158))

    def slab(X, Y, Z):
        c = crust(X, Y, Z)
        edge = 5.4 + 0.5 * np.sin(X * 0.35 + 1.0) + 0.5 * n1(X, Y, Z)  # worn front edge
        d = np.maximum(Z - (H + STEP) + 0.1 * np.clip(c, 0, 1), edge - Y)
        d = np.maximum(d, (Z - (H + STEP) + edge - Y + 0.45) * 0.707)  # nosing worn round
        for x0, sl in ((-6.6, 0.03), (0.4, -0.05), (7.4, 0.02)):  # paving joints
            d = np.maximum(d, 0.22 - np.hypot(X - x0 - sl * (Y - 12), Z - (H + STEP + 0.02)))
        ck = np.abs(X - 3.2 + 0.55 * (Y - 12) + 1.1 * n1(X, Y, 0 * Z))  # a crack across the stones
        return np.maximum(d, 0.2 - np.hypot(ck, Z - (H + STEP + 0.02))) * 0.8
    g.add(Func(slab, P(-R_top, 3.6, -0.7), P(R_top, R_top, STEP + 0.4)))
    # ---- gate frame
    cl, cr = P(10.6, 16.9, STEP - 0.3), P(-10.6, 16.9, STEP - 0.3)
    for c in (cl, cr):
        g.add(Box(c + (0, 0, 0.5), (2.9, 2.9, 0.75), 0.15), k=0.05)  # plinth
        g.add(Torus(c + (0, 0, 1.6), (0, 0, 1), 1.95, 0.6), k=0.1)
    g.add(_column(cl, 20.4, 2.15, capital=True, crust=crust), k=0.08)
    g.add(_column(cr, 9.6, 2.15, top_n=(0.55, -0.3, 1.0), crust=crust), k=0.08)
    g.add(Cone(cl + (0, 0, 19.0), cl + (0, 0, 20.4), 1.5, 2.55), k=0.15)  # echinus
    g.add(Box(cl + (0, 0, 21.3), (2.9, 2.9, 0.6), 0.12), k=0.04)  # abacus
    lx = cl + np.array([-1.7, 0, 23.3])

    def lintel(X, Y, Z):  # stump of the lintel, broken off toward the middle, a taenia along the top
        x, y, z = X - lx[0], Y - lx[1], Z - lx[2]
        band = config.fdm_pick(0.3, 0.2) * (np.abs(z - 1.05) < config.fdm_pick(0.3, 0.5))
        d = np.maximum(np.maximum(np.abs(y) - 2.1 - band, np.abs(z) - 1.55), x - 4.3)
        d = smax(d, (-x - 3.4 - config.fdm_pick(0.8, 0.25) * z + config.fdm_pick(0.9, 0.45) * crust(X, Y, Z)) * 0.7, config.fdm_pick(0.0, 0.8))
        return d * 0.8
    g.add(Func(lintel, lx - (6.2, 2.6, 1.8), lx + (4.6, 2.6, 1.8)), k=0.03)
    # leaf still hanging on the left column; the other torn down, lying across the step on the left
    r = config.fdm_pick(0.46, 0.6)
    g_l = P(8.9, 16.9, STEP - 0.1)
    _gate_leaf(g, g_l, (-1, 0, 0), (0, 0, 1), 7.6, 14.6, r, broken=(3,))
    for z in (3.2, 12.4):  # hinges
        g.add(_limb([P(8.4, 16.9, STEP + z), P(9.4, 16.9, STEP + z)], [0.85, 0.85], 2), k=0.08)
    up = _n(np.array([0.12, -1.0, -0.10]))
    _gate_leaf(g, P(18.6, 7.6, STEP + 0.05), (-0.99, -0.12, 0.0), up, 6.6, 13.0, r, broken=(1,))
    # the drum of the broken column
    dc, dax = P(-15.6, 1.4, 1.65), _n(np.array([0.35, 1.0, 0.0]))
    Md = _basis(dax, (0, 0, 1))
    col = _column((0, 0, 0), 5.4, 2.1, top_n=(0.25, 0.2, 1.0), crust=None)

    def drum(X, Y, Z):
        d = [X - dc[0], Y - dc[1], Z - dc[2]]
        u, v, w = (Md[0, i] * d[0] + Md[1, i] * d[1] + Md[2, i] * d[2] for i in range(3))
        return np.maximum(col(u, v, w + 2.7), -(w + 2.7)) + 0.12 * np.clip(crust(X, Y, Z), 0, 1)
    g.add(Func(drum, dc - 4.6, dc + 4.6), k=0.08)
    # rubble
    rng = np.random.default_rng(seed)
    for x, y, s in ((-9.6, 3.4, 1.1), (-19.0, 7.4, 1.3), (-12.0, 7.6, 1.0), (-19.5, -5.6, 0.9), (18.6, -8.6, 1.0), (4.4, 3.6, 0.8), (-4.0, 18.6, 1.3), (20.4, -4.6, 0.7), (-15.6, -8.6, 0.8), (-7.0, 21.0, 1.0)):
        zz = STEP if y > 6.5 else 0.0
        g.add(Box(P(x, y, zz + s * 0.35), np.array([s, s * 0.8, s * 0.7]), 0.12, rot_matrix(*rng.uniform(-25, 25, 2), rng.uniform(0, 180))), k=0.08)
    # ---- the dead man: head and arms out of a broken hole in the ground, under the low head
    hc = P(-9.4, -15.6, 0.2)
    for j in range(9):  # slabs heaved up round the hole
        a = 2 * math.pi * j / 9 + 0.3
        q = hc + np.array([4.0 * math.cos(a), 3.6 * math.sin(a), 0.15])
        if math.hypot(q[0], q[1]) < R_top - 1.2:
            g.add(Box(q, np.array([1.2, 0.95, 0.42]), 0.12, rot_matrix(0, 0, math.degrees(a)) @ rot_matrix(0, -24, 0)), k=0.06)
    g.add(_limb([hc + (0.2, 1.4, -0.3), hc + (0, 0.2, 0.9)], [1.1, 0.8], 2), k=0.2)
    g.apply_ops(skull_ops(hc + (0, -0.3, 2.5), rot_matrix(-24, 0, -10), s=0.88, jaw_open=24.0, teeth=not config.FDM)[0])
    for wr, el, fan in ((P(-5.4, -19.4, 0.85), P(-6.2, -15.8, 2.7), -0.15), (P(-13.4, -17.4, 0.85), P(-12.4, -14.2, 2.8), 0.2)):
        sh = hc + (0.9 if wr[0] > hc[0] else -0.9, 1.0, 0.1)
        g.add(_limb([sh, el], [0.55, 0.5], 2), k=0.12)
        g.add(Sphere(el, 0.66), k=0.12)
        g.add(_limb([el, wr], [0.52, 0.42], 2), k=0.12)
        d = _n((wr - el) * (1, 1, 0))
        sd = np.cross(d, (0, 0, 1.0))
        g.add(Ellipsoid(wr + d * 0.7, (0.85, 0.85, 0.45)), k=0.15)
        for i in range(4):  # clawing fingers
            u = _n(d + sd * (fan + 0.32 * (i - 1.5)))
            b = wr + d * 0.8 + sd * 0.42 * (i - 1.5)
            g.add(_limb([b, b + u * 0.95 + (0, 0, 0.35), b + u * 1.8 + (0, 0, -0.55)], [rf(0.3), rf(0.3), rf(0.24)], 3), k=0.05)
    # ---- honey-cake with a bite out of it, obols
    ck = P(5.6, -19.2, 0.5)
    def cake(X, Y, Z):
        a, b = np.hypot(X - ck[0], Y - ck[1]) - 2.0, np.abs(Z - ck[2]) - 0.95
        return smax(a, b, 0.5)
    g.add(Func(cake, ck - 2.1, ck + 2.1), k=0.0)
    for j in range(8):
        a = 2 * math.pi * j / 8
        g.sub(Cone(ck + (0.55 * math.cos(a), 0.55 * math.sin(a), 1.05), ck + (2.2 * math.cos(a), 2.2 * math.sin(a), 1.0), 0.22), k=0.1)
    for a in (-0.5, 0.1, 0.7):
        g.sub(Sphere(ck + (2.05 * math.cos(a), 2.05 * math.sin(a), 0.5), 0.78), k=0.05)
    for x, y, tl in ((0.6, -20.6, 0), (-0.9, -19.4, 12), (1.6, -18.6, -10), (14.4, -14.4, 6)):
        M = rot_matrix(tl, tl * 0.6, 0)
        c = P(x, y, 0.38)
        g.add(Func(lambda X, Y, Z, c=c, M=M: _coin(X, Y, Z, c, M), c - 1.3, c + 1.3), k=0.03)
    if config.FDM:
        g.d -= 0.05
    X, Y, Z = g.grid()
    rim = np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.45)
    edge = np.nonzero(np.broadcast_to(np.abs(rim) < 1.0, g.d.shape) & (g.d < 1.0))  # broken stone, not a sawn edge
    XYZ = [g.lo[k] + g.h * edge[k] for k in range(3)]
    rim = np.broadcast_to(rim, g.d.shape).astype(np.float32).copy()
    rim[edge] += 0.22 * n1(*XYZ) + 0.12 * n2(*XYZ)
    g.d = np.maximum(smax(g.d, rim, 0.45), (H - 0.6) - np.broadcast_to(Z, g.d.shape)).astype(np.float32)
    return g


def _coin(X, Y, Z, c, M):
    d = [X - c[0], Y - c[1], Z - c[2]]
    u, v, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
    r = np.sqrt(u * u + v * v)
    return np.maximum(r - 0.95, np.abs(w) - 0.33 - 0.1 * (np.abs(r - 0.78) < 0.14) - 0.12 * (r < 0.38))


def _fewer_teeth(ops):
    """FDM: at the 1 mm minimum the small teeth merge into a clot, so only the fangs and every other cheek tooth stay."""
    out, n = [], 0
    for op, p, k in ops:
        if op == "add" and isinstance(p, Sphere) and p.r <= 0.5:
            continue  # incisors
        if op == "add" and isinstance(p, Cone) and p.ra >= 0.5 and np.linalg.norm(p.b - p.a) < 0.9:
            n += 1
            if n % 6 not in (1, 0):  # upper and lower of each side alternate; keep the rearmost and foremost
                continue
        out.append((op, p, k))
    return out


def build(seed=1773):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    rng = np.random.default_rng(seed)
    f = Field((-17.5, -23.5, H - 0.4), (17.5, 17.5, H + 38.0), config.vox(config.fdm_pick(0.145, 0.15)))
    # ---- trunk
    ops = [("add", _limb([P(0, 10.6, 16.4), P(0, 6.0, 16.6), P(0, 1.0, 17.0), P(0, -4.0, 18.4)], [3.5, 3.2, 3.9, 4.6], 4), 0.0),
           ("add", Ellipsoid(P(0, -2.2, 16.4), (4.5, 6.2, 5.3), rot_matrix(-10, 0, 0)), 1.6),  # rib cage
           ("add", Ellipsoid(P(0, -6.6, 17.0), (4.9, 3.2, 4.9)), 1.5),  # chest
           ("add", Ellipsoid(P(0, -5.0, 20.4), (5.6, 3.6, 2.8)), 1.5),  # shoulder mass under the three necks
           ("add", Ellipsoid(P(0, 10.0, 16.2), (3.7, 3.6, 3.4)), 1.4)]  # croup
    det, paws, legs = [], [], []
    for sx, wx, wy in ((-1, -5.4, -7.6), (1, 5.9, -11.2)):
        J = [P(sx * 4.4, -5.6, 17.6), P(sx * 5.3, -4.2 + 0.3 * (wy + 7.6), 11.4), P(wx, wy + 1.0, 4.3), P(wx, wy + 0.2, 1.7)]
        ops += [("add", Ellipsoid(P(sx * 4.2, -4.0, 18.6), (1.7, 3.0, 4.4), rot_matrix(-20, sx * 8, 0)), 1.0)]
        ops += foreleg_ops(J, 2.15)
        paws.append((P(wx, wy - 0.5, 0.05), True, sx, 2.25))
        legs.append(J)
    for sx, wx, wy in ((-1, -4.9, 9.4), (1, 5.2, 12.6)):
        J = [P(sx * 3.0, 10.0, 15.8), P(sx * 4.6, wy - 5.0, 10.6), P(wx, wy + 2.3, STEP + 5.2), P(wx, wy + 0.6, STEP + 1.6)]
        ops += hindleg_ops(J, 2.15)
        ops += [("add", Ellipsoid((J[0] + J[1]) / 2 + (sx * 0.1, 0.5, 0.6), (2.1, 3.5, 4.2), rot_matrix(32, 0, 0)), 1.0)]
        paws.append((P(wx, wy, STEP - 0.1), False, sx, 2.1))
        legs.append(J)
    # ---- three necks and heads
    heads = [  # head centre, rotation, jaw, neck points
        (P(0.0, -11.6, 28.0), rot_matrix(-4, 0, 0), 48.0, [P(0, -3.6, 19.0), P(0, -6.6, 23.8), P(0.0, -10.2, 27.2)]),
        (P(9.4, -9.6, 23.2), rot_matrix(-12, 0, 50), 40.0, [P(2.6, -3.8, 18.8), P(5.8, -5.8, 21.4), P(8.4, -8.4, 22.6)]),
        (P(-9.0, -11.2, 17.6), rot_matrix(14, 0, -30), 30.0, [P(-2.6, -4.4, 18.6), P(-6.0, -6.6, 19.6), P(-8.3, -9.8, 18.0)])]
    infos, nk = [], []
    for i, (hc, hR, jaw, N) in enumerate(heads):
        ops.append(("add", _limb(N, [4.0, 3.5, 3.0], 5), 0.9))
        hb, hd, info = head_ops(hc, hR, SH, jaw_open=jaw)
        if i != 1:
            info["scar"] = []
        ops += hb
        if config.FDM:  # close the thin web of the palate at the back of the mouth
            ops.append(("add", Ellipsoid(hc + SH * (hR @ np.array([0, -2.3, -1.05])), np.array([0.65, 1.1, 0.5]) * SH, hR), 0.25 * SH))
        det += _fewer_teeth(hd) if config.FDM else hd
        infos.append(info)
        nk.append(N)
    for c, front, sx, s in paws:
        b, d = paw_ops(c, (0, -1, 0), (0, 0, 1), s=s, front=front, side=sx)
        ops += b
        det += d
    f.apply_ops(ops)
    # ---- coat
    regs = [LockFur([(P(0, 9.0, 16.5), P(0, -1.0, 17.0), 4.6)], (0, 0.85, -0.52), 0.85, 2.2, 0.24, seed)]
    quiet = []
    for i, ((hc, hR, _jaw, N), info) in enumerate(zip(heads, infos)):
        regs += [LockFur([(info["muzzle0"], info["muzzle1"], 1.8)], hR @ np.array([0, 1.0, 0.3]), 0.34, 0.6, 0.04, seed + 10 * i + 1),
                 LockFur([(hc, info["skull"], 2.6)], hR @ np.array([0, 1.0, 0.1]), 0.45, 1.0, 0.11, seed + 10 * i + 2),
                 LockFur([(N[0], N[2], 4.2)], _n(N[0] - N[2]) + np.array([0, 0.1, -0.35]), 0.85, 2.5, 0.34, seed + 10 * i + 3)]
        quiet += [(info["muzzle1"], info["nose"], 1.3), (info["jaw0"], info["jaw1"], 1.3), (info["muzzle0"], info["muzzle1"], 0.8)]
    for i, J in enumerate(legs):
        regs += [LockFur([(J[0], J[1], 2.6)], (0, 0.35, -1.0), 0.75, 1.9, 0.2, seed + 50 + i),
                 LockFur([(J[1], J[3], 1.6)], (0, 0.1, -1.0), 0.42, 1.0, 0.07, seed + 60 + i)]
    fur_pass(f, regs, LockFur([], (0, 0.4, -0.9), 0.8, 2.0, 0.2, seed + 70), quiet=quiet, band=1.0)
    for sx in (-1, 1):  # ribs showing through
        for j in range(5):
            pts = [f.surface_point(P(0, 3.4 - 1.7 * j - 1.5 * q, 18.6 - 4.2 * q), (sx, 0, -0.3 * q), t_max=7) for q in np.linspace(0, 1, 7)]
            pts = [p + (sx * 0.1, 0, 0) for p in pts if p is not None]
            if j < 4 and len(pts) > 3:
                f.sub(_limb(pts, [0.26, 0.34, 0.26], 2), k=0.6)
    # ---- mane: locks round the neck roots, down the nape and the chest; roots are found on the bare mass first
    locks = []
    for i, N in enumerate(nk):
        ax = _n(N[0] - N[2])
        uu = _n(np.cross((0, 0, 1.0), ax))
        vv = np.cross(ax, uu)
        for q in (0.95, 0.72, 0.5, 0.3):
            o = N[2] + (N[0] - N[2]) * q
            for j in range(13):
                a = 2 * math.pi * (j + 5 * q) / 13 + rng.uniform(-0.1, 0.1)
                rd = uu * math.cos(a) + vv * math.sin(a)
                p = first_hit(f, o, rd, t_max=5.4)
                if p is None:
                    continue
                locks.append(_lock(p - rd * 0.55, ax + rd * 0.3 + np.array([0, 0, -0.25]), np.array([rng.uniform(-0.3, 0.3), 0.2, -0.5]), rng.uniform(2.6, 4.2), rng.uniform(0.52, 0.76)))
    for i, z in enumerate(np.linspace(12.6, 20.6, 8)):  # chest
        for x in np.linspace(-3.9, 3.9, 8) + (0.28 if i % 2 else -0.28):
            x += rng.uniform(-0.35, 0.35)
            p = first_hit(f, P(0.6 * x, -5.0, z + rng.uniform(-0.6, 0.6)), (0.1 * x, -1.0, 0), t_max=8.0)
            if p is not None:
                locks.append(_lock(p + (0, 0.4, 0), (0.08 * x + rng.uniform(-0.22, 0.22), -0.05, -1.0), (rng.uniform(-0.9, 0.9), rng.uniform(0.3, 0.8), -0.2), rng.uniform(2.6, 4.6), rng.uniform(0.5, 0.74)))
    for q in locks:
        f.add(q, k=0.16)
    if not config.FDM:  # hair: fine strands drawn over coat and locks alike
        strands = [FurRegion([(N[0], N[2], 4.8)], _n(N[0] - N[2]) + np.array([0, 0.1, -0.45]), 0.36, 9.0, 0.17, seed + 80 + i) for i, N in enumerate(nk)]
        strands += [FurRegion([(P(0, 9.5, 16.0), P(0, 0.5, 17.0), 5.0)], (0, 0.85, -0.52), 0.36, 9.0, 0.17, seed + 84),
                    FurRegion([(P(0, -7.0, 18.0), P(0, -7.0, 10.0), 4.6)], (0, 0.05, -1.0), 0.36, 9.0, 0.17, seed + 85)]
        fur_pass(f, strands, FurRegion([], (0, 0.25, -1.0), 0.34, 7.0, 0.13, seed + 86), quiet=quiet + [(hc, info["skull"], 1.2) for (hc, *_), info in zip(heads, infos)]
                 + [(c, c + (0, -1.8, 0.6), 1.5) for c, *_ in paws], band=0.6)
    f.apply_ops(det)
    for (hc, hR, _jaw, _N), info in zip(heads, infos):
        surface_details(f, info)
        f.apply_ops(ear_ops(hc, hR, SH))
    # ---- iron collars with studs
    chain0 = None
    for i, N in enumerate(nk):
        ax = _n(N[2] - N[1])
        o = N[1] + (N[2] - N[1]) * 0.35
        uu = _n(np.cross((0, 0, 1.0), ax))
        vv = np.cross(ax, uu)
        f.add(Ellipsoid(o, (3.3, 3.3, 1.9), _basis(ax, uu)), k=0.5)  # the neck fills its collar
        ring = []
        for a in np.linspace(0, 2 * math.pi, 36, endpoint=False):
            rd = uu * math.cos(a) + vv * math.sin(a)
            p = first_hit(f, o, rd, t_max=7.0)
            if p is not None:
                ring.append((p, rd))
        rr = np.minimum([np.linalg.norm(p - o) for p, _ in ring], 3.2)  # no wider than the neck, even where it meets the shoulders
        lo = np.array([min(rr[(j + q) % len(rr)] for q in range(-2, 3)) for j in range(len(rr))])  # ignore locks standing out
        rr = np.array([np.mean([lo[(j + q) % len(rr)] for q in range(-3, 4)]) for j in range(len(rr))]) + 0.25  # hammered round
        ring = [(o + rd * (r + 0.1), rd) for (_p, rd), r in zip(ring, rr)]
        for (a, na), (b, _nb) in zip(ring, ring[1:] + ring[:1]):  # leather lining, so the iron never stands off the neck
            f.add(Box((a + b) / 2 - na * 1.6, (0.7, 1.7, np.linalg.norm(b - a) * 0.7), 0.1, _basis(b - a, na)), k=0.12)
        strap(f, ring, 1.7, config.fdm_pick(0.75, 1.0), closed=True, k=0.05)
        for p, rd in ring[::4]:
            f.add(Cone(p + rd * 0.3, p + rd * 1.45, 0.62, config.fdm_pick(0.2, 0.5)), k=0.06)  # spikes
        if i == 1:
            p, rd = min(ring, key=lambda q: q[0][2] - 0.5 * q[0][0])
            chain0 = p + rd * 0.9
            f.add(Torus(chain0 + (0, 0, -0.3), _n(np.cross(rd, ax)), 0.95, config.r_feature(0.36)), k=0.08)
    # ---- serpent tail
    tail = [P(0, 10.8, 17.6), P(0.2, 14.0, 18.4), P(1.4, 15.0, 22.0), P(3.4, 12.6, 25.6), P(3.4, 8.6, 25.0), P(1.6, 5.8, 26.4), P(2.2, 3.6, 30.0), P(4.6, 1.8, 31.4)]
    f.add(_Snake(tail, [2.1, 1.7, 1.45, 1.4, 1.35, 1.25, 1.1, 1.05], 14, config.fdm_pick(0.17, 0.12), up=(0, 0, -1)), k=0.6)
    _snake_head(f, tail[-1] + (0.5, -0.5, 0.1), (0.75, -0.75, -0.1), (0, 0, 1), 1.75, gape=40.0, fangs=True)
    # ---- small snakes out of the mane and down the spine
    rs = config.fdm_pick(0.5, 0.62)
    spots = []
    for i, N in enumerate(nk):
        side = _n(np.cross(N[2] - N[0], (0, 0, 1.0)))
        for q, off, ln in ((0.72, 0.5, 5.0), (0.4, -0.6, 5.6)):
            spots.append((N[0] + (N[2] - N[0]) * q, _n(np.array([0, 0.45, 1.0]) + side * off + (0.5 * (i == 1) - 0.5 * (i == 2), 0, 0)), ln))
    for y, x in ((-1.0, -0.9), (1.6, 1.0), (4.0, -1.0)):
        spots.append((P(x * 0.6, y, 17.5), _n(np.array([0.5 * x, 0.1, 1.0])), 4.8))
    for i, (o, d, ln) in enumerate(spots):
        p = first_hit(f, o, d, t_max=8.0)
        if p is None:
            continue
        sd = _n(np.cross(d, (0.2, 1.0, 0.1))) * (1 if i % 2 else -1)
        fw = _n(np.array([0.35 * np.sign(p[0]) if abs(p[0]) > 2 else 0.25 * sd[0], -1.0, 0.1]))
        pts = [p - d * 1.0, p + d * ln * 0.22 + sd * 0.65, p + d * ln * 0.5 - sd * 0.55, p + d * ln * 0.8 + sd * 0.25, p + d * ln * 0.98 + fw * 0.75, p + d * ln * 0.96 + fw * 1.5]
        f.add(_Snake(pts, [rs * 1.35, rs * 1.25, rs * 1.1, rs, rs], 8, config.fdm_pick(0.07, 0.0), up=-fw, n_per=8), k=0.25)
        _snake_head(f, pts[-1] + fw * 0.2, fw + np.array([0, 0, -0.15]), (0, 0, 1), config.fdm_pick(0.98, 1.1), gape=30.0)
    # ---- the snapped chain
    land = P(12.4, -9.4, 0.75)
    top = chain0 + (0.1, 0, -1.2)
    mid = (top + land) / 2 + (0.5, 0.3, -0.6)
    size = config.fdm_pick(1.75, 1.95)
    path = spline([top, mid, land, P(14.4, -11.2, 0.6), P(12.6, -14.2, 0.6), P(9.6, -14.8, 0.6)], 6)
    chain(f, path, size=size, k=0.04)
    if config.FDM:
        f.d -= 0.05
    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.3) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    hc = heads[0][0]
    HEAD_TOP = float(first_hit(f, hc, (0, 0, 1.0))[2] - H)
    base, _ = textured_base(D, "rocky", seed=seed)
    m = base + _ground(H, R_top, seed).to_manifold() + f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", [(round(q.volume(), 2), [round(b, 1) for b in q.bounding_box()]) for q in parts])
        m = max(parts, key=lambda q: q.volume())
    return m


def measure_height(m):
    """Crown of the middle head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cerberus.py",
#  "items": [
#   {"id": "detail:cerberus", "name": "Cerberus", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.7, "preview": "dnd-minis/previews/detail/cerberus.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["nine-hells", "tomb"],
#     "features": ["broken gate", "claws", "honey-cake", "mane of snakes", "serpent tail", "snarl", "three heads"],
#     "gear": ["broken chain", "iron collars"],
#     "origin": ["greek", "roman"],
#     "pose": ["planted before the gate, three heads fanned out and snarling"],
#     "race": ["cerberus"],
#     "role": ["guardian"],
#     "weapons": ["bites", "serpent tail"]}}
#  ]}
# ///
