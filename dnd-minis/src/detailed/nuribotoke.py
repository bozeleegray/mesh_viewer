"""Nuribotoke, Medium, 25 mm base: the lacquered buddha of Japanese folklore (Sawaki Suushi), a yokai that bursts out
of a family's neglected household Buddhist altar at night: a pot-bellied figure the colour of black lacquer, with a
catfish-like tail, whose eyeballs dangle out of their sockets on long stalks, swinging as it moves. It leans far out
of the open doors of a butsudan altar cabinet, arms spread (its left hand gripping a pillar), eyes dangling to its
belly, a scaled catfish tail spilling out over the stand onto the floor, the altar's offerings knocked askew.

Built directly as one signed-distance field in the 25 mm frame: a butsudan cabinet on a moulded stand, with fielded
lacquer panels on its sides and back, round front pillars with ring mouldings, a carved transom of cloud scrolls and
a flaming jewel over the opening, an arched roof, and two open doors with fielded panels, carved lotus panels and
corner fittings; inside, stepped altar tiers with lipped fronts and, on the top tier, a small seated Buddha on a
lotus pedestal before a mandorla and halo. The nuribotoke: a smooth, pot-bellied black body with a navel and
haunches resting on the stand, leaning far out of the cabinet, short arms spread with stubby fingers, a bald round head
with empty sockets and two eyeballs hanging on long, sagging, swaying optic stalks with veins, a wide grin, and a
tapering catfish tail in overlapping scales with a dorsal and an anal fin, ending in a rayed fin fan; a candle
stand, an incense burner, a rice offering bowl and a bell knocked over.

Base (flagstone): a tatami room.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Sphere, frame, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Nuribotoke", "diam": 25.0, "size": "M", "height": 17.0, "color": (40, 40, 45)}
TAGS = {"category": "monster", "race": "nuribotoke", "creature_type": "undead", "role": "altar yokai",
        "weapons": [], "gear": ["butsudan altar", "lotus pedestal buddha", "offerings"], "armor": "none",
        "features": ["black lacquer body", "pot belly", "dangling eyeballs", "veined optic stalks",
                     "scaled catfish tail", "tail fin fan", "butsudan altar", "gilded carvings"],
        "pose": "leaning far out of a household altar, eyes dangling"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _densify(P, step=0.08):
    P = [np.asarray(p, float) for p in P]
    out = [P[0]]
    for a, b in zip(P[:-1], P[1:]):
        n = max(1, int(np.ceil(np.linalg.norm(b - a) / step)))
        out += [a + (b - a) * t for t in np.linspace(0, 1, n + 1)[1:]]
    return np.array(out)


class ScaledTail(Func):
    """Tapering tube along the polyline P (radii r0 -> r1) covered in overlapping scales: rows of scallops around
    the tube, staggered row to row, each rising towards its free edge on the tip side. amp = 0: plain tube."""

    def __init__(self, P, r0, r1, amp=0.1, pitch=0.55, nrow=11, fade=1.0):
        self.Q = _densify(P)
        seg = np.linalg.norm(np.diff(self.Q, axis=0), axis=1)
        self.s = np.concatenate([[0.0], np.cumsum(seg)])
        self.L = self.s[-1]
        T = np.gradient(self.Q, axis=0)
        self.T = T / np.linalg.norm(T, axis=1, keepdims=True)
        U = np.cross(self.T, [0, 0, 1.0])
        U /= np.maximum(np.linalg.norm(U, axis=1, keepdims=True), 1e-6)
        self.U, self.V = U, np.cross(self.T, U)
        self.r = np.linspace(r0, r1, len(self.Q))
        self.tree = cKDTree(self.Q)
        self.amp, self.pitch, self.nrow, self.fade = amp, pitch, nrow, fade
        pad = max(r0, r1) + amp + 0.2
        super().__init__(self._d, self.Q.min(0) - pad, self.Q.max(0) + pad)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        p = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        _, i = self.tree.query(p)
        q = p - self.Q[i]
        a = np.einsum("ij,ij->i", q, self.T[i])
        rad = q - a[:, None] * self.T[i]
        rho = np.linalg.norm(rad, axis=1)
        end = ((i == 0) & (a < 0)) | ((i == len(self.Q) - 1) & (a > 0))
        d = np.where(end, np.sqrt(rho ** 2 + a ** 2), rho) - self.r[i]
        if self.amp > 0:
            s = self.s[i] + a
            phi = np.arctan2(np.einsum("ij,ij->i", rad, self.V[i]), np.einsum("ij,ij->i", rad, self.U[i]))
            g = phi / (2 * np.pi) * self.nrow
            row = np.floor(g)
            v = g - row - 0.5
            u = s / self.pitch + 0.5 * (row % 2) + 1.4 * v * v
            w = u - np.floor(u)
            fade = np.clip(s / self.fade, 0, 1) * np.clip((self.L - s) / 0.6, 0, 1)
            near = np.abs(d) < 0.6
            d = d - np.where(near, self.amp * w * fade, 0.0)
        return d.reshape(X.shape)


class FinFan(Func):
    """Rayed fin fan: a sector of a disc in the plane spanned by t (along the fin) and b, half-thickness th,
    with radial rays raised by ray, a scalloped rim and a slight notch at its middle (a catfish caudal fan)."""

    def __init__(self, o, t, b, Rf, th, ray, half_angle=70.0, nray=9, notch=0.12):
        self.o, self.t = np.asarray(o, float), _n(t)
        b = np.asarray(b, float)
        self.b = _n(b - np.dot(b, self.t) * self.t)
        self.c = np.cross(self.t, self.b)
        self.Rf, self.th, self.ray, self.ha, self.nray, self.notch = Rf, th, ray, math.radians(half_angle), nray, notch
        e = Rf + 0.6
        super().__init__(self._d, self.o - e, self.o + e)

    def _d(self, X, Y, Z):
        dx, dy, dz = X - self.o[0], Y - self.o[1], Z - self.o[2]
        a = dx * self.t[0] + dy * self.t[1] + dz * self.t[2]
        b = dx * self.b[0] + dy * self.b[1] + dz * self.b[2]
        c = dx * self.c[0] + dy * self.c[1] + dz * self.c[2]
        rho = np.sqrt(a * a + b * b) + 1e-6
        th = np.arctan2(b, a)
        k = math.pi / self.ha * (self.nray - 1) / 2
        rim = self.Rf * (1.0 - self.notch * np.exp(-(th / 0.25) ** 2) + 0.05 * np.cos(2 * k * th))
        d2 = np.maximum(rho - rim, (np.abs(th) - self.ha) * rho)
        thick = self.th * (1.0 - 0.25 * np.clip(rho / self.Rf, 0, 1)) + self.ray * np.maximum(np.cos(k * th), 0) ** 4
        return np.maximum(d2, np.abs(c) - thick)


def build(seed=10707):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    resin = not config.FDM
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 18.0), config.vox(0.07))
    G = H + 0.2
    up = np.array([0, 0, 1.0])
    # ---- butsudan cabinet on a moulded stand
    bc = np.array([0.0, 3.5])
    S0 = G + 1.2
    f.add(Box(np.array([bc[0], bc[1] - 0.6, G + 0.6]), (4.6, 3.6, 0.6), 0.1), k=0.03)  # stand (deep, so it reaches the front)
    f.add(Box(np.array([bc[0], bc[1] - 0.6, S0 - 0.3]), (4.8, 3.8, 0.32), 0.15), k=0.01)  # stand top moulding
    for sx in (-1, 0, 1):  # raised panels on the stand front
        f.add(Box(np.array([bc[0] + sx * 2.9, bc[1] - 4.2, G + 0.45]), (1.2, 0.25, 0.3), 0.15), k=0.03)
    yf = bc[1] + 0.5 - 2.4  # cabinet front face (y = 1.6)
    yb = bc[1] + 0.5 + 2.4  # back face
    f.add(Box(np.array([bc[0], bc[1] + 0.5, S0 + 6.0]), (4.0, 2.4, 6.0), 0.1), k=0.03)  # cabinet
    f.sub(Box(np.array([bc[0], bc[1] - 0.4, S0 + 6.3]), (3.3, 2.0, 5.3), 0.1), k=0.05)  # open interior (y 1.1..5.1)
    yi = bc[1] - 0.4 + 2.0  # interior back wall
    # fielded lacquer panels on the sides and the back: raised fields with bevelled edges (proud of the wall,
    # since the 0.7 mm side walls cannot take a recess)
    for z0, hz in ((S0 + 3.2, 2.3), (S0 + 8.4, 2.4)):
        for sx in (-1, 1):
            c = np.array([sx * 4.0, bc[1] + 0.5, z0])
            f.add(Box(c, (0.25, 1.75, hz), 0.18), k=0.04)
            f.add(Box(c, (0.32, 1.35, hz - 0.45), 0.2), k=0.04)  # the field's raised centre
            c = np.array([sx * 1.95, yb, z0])
            f.add(Box(c, (1.55, 0.25, hz), 0.18), k=0.04)
            f.add(Box(c, (1.15, 0.32, hz - 0.45), 0.2), k=0.04)
    # round front pillars with gilt ring mouldings
    for sx in (-1, 1):
        px = np.array([sx * 3.65, yf - 0.25, 0])
        f.add(Tube([px + np.array([0, 0, S0 + 0.1]), px + np.array([0, 0, S0 + 11.4])], [0.5, 0.5]), k=0.03)
        for zr in (S0 + 0.5, S0 + 4.0, S0 + 7.5, S0 + 10.9):
            f.add(Torus(px + np.array([0, 0, zr]), (0, 0, 1), 0.5, 0.17), k=0.03)
        f.add(Box(px + np.array([-sx * 0.3, 0, S0 + 11.2]), (0.8, 0.55, 0.4), 0.15), k=0.05)  # capital bracket
    # carved transom (ranma) over the opening: cloud scrolls round a flaming jewel
    tz = S0 + 10.9
    f.add(Box(np.array([bc[0], yf - 0.05, tz]), (3.4, 0.4, 0.75), 0.08), k=0.03)
    yr = yf - 0.45
    for sx in (-1, 1):
        for xx, zz, rr in ((0.95, 0.15, 0.36), (1.85, -0.15, 0.32), (2.7, 0.12, 0.3)):
            c = np.array([sx * xx, yr, tz + zz])
            f.add(Torus(c, (0, 1, 0), rr, 0.14), k=0.03)
            f.add(Sphere(c + np.array([0, 0.05, 0]), 0.16), k=0.03)
            tail = [c + np.array([sx * rr, 0, -0.05]), c + np.array([sx * (rr + 0.3), 0, -0.3]),
                    c + np.array([sx * (rr + 0.55), 0.03, -0.15])]
            f.add(Tube(spline(tail, 3), [0.13] * 7), k=0.03)
    f.add(Ellipsoid(np.array([0, yr, tz - 0.05]), (0.38, 0.22, 0.5)), k=0.04)  # jewel
    for a in (-35, 0, 35):  # flame tongues
        d = np.array([math.sin(math.radians(a)), 0, math.cos(math.radians(a))])
        f.add(Cone(np.array([0, yr, tz + 0.1]) + d * 0.3, np.array([0, yr, tz + 0.1]) + d * 0.75, 0.16, 0.08), k=0.04)
    # arched roof with a projecting eave and a ridge
    Rr = 12.0
    rz = S0 + 13.5
    yc0, ye = bc[1] + 0.3, 3.0

    def roof(X, Y, Z, rz=rz, e=4.9, yh=ye):
        cyl = np.sqrt(X ** 2 + (Z - (rz - Rr)) ** 2) - Rr
        box = np.maximum(np.maximum(np.abs(X) - e, np.abs(Y - yc0) - yh), (S0 + 12.0) - Z)
        return np.maximum(cyl, box)
    f.add(Func(roof, np.array([-5.0, yc0 - 3.1, S0 + 11.9]), np.array([5.0, yc0 + 3.1, rz + 0.1])), k=0.03)
    f.add(Box(np.array([bc[0], yc0, S0 + 12.0]), (4.4, 2.7, 0.2), 0.06), k=0.02)  # cornice band under the eave
    f.add(Func(lambda X, Y, Z: roof(X, Y, Z, rz + 0.35, 2.2, 0.35), np.array([-2.4, yc0 - 0.5, rz - 0.5]),
               np.array([2.4, yc0 + 0.5, rz + 0.5])), k=0.03)  # ridge
    HEAD_TOP = float(rz + 0.35 - H)
    # stepped altar tiers inside (rising to the back), each with a lipped front
    for z_top, y0 in ((S0 + 1.6, 1.15), (S0 + 3.6, 2.6), (S0 + 6.0, 3.7)):
        f.add(Box(np.array([0, (y0 + yi) / 2, (S0 + 1.0 + z_top) / 2]), (3.3, (yi - y0) / 2 + 0.05, (z_top - S0 - 1.0) / 2 + 0.05), 0.05), k=0.02)
        f.add(Box(np.array([0, y0 - 0.05, z_top - 0.2]), (3.3, 0.2, 0.3), 0.1), k=0.02)
    # a small seated Buddha on a lotus pedestal on the top tier, before a mandorla and halo
    bp = np.array([2.1, 4.35, S0 + 6.0])
    f.add(Cone(bp, bp + np.array([0, 0, 0.35]), 0.85, 0.75), k=0.03)  # pedestal base
    f.add(Tube([bp + np.array([0, 0, 0.3]), bp + np.array([0, 0, 0.65])], [0.45, 0.45]), k=0.05)
    f.add(Ellipsoid(bp + np.array([0, 0, 0.85]), (0.65, 0.5, 0.3)), k=0.05)
    for j in range(9):  # lotus petals, tilted outward
        a = 2 * math.pi * j / 9 + 0.2
        d = np.array([math.cos(a), math.sin(a) * 0.75, 0])
        f.add(Ellipsoid(bp + np.array([0, 0, 1.0]) + d * 0.55, (0.32, 0.32, 0.38), rot_matrix(0, 0, math.degrees(a)) @ rot_matrix(0, 35, 0)), k=0.04)
    bz = bp[2] + 1.25
    f.add(Ellipsoid(np.array([bp[0], bp[1] + 0.05, bz + 0.15]), (0.7, 0.5, 0.3)), k=0.08)  # crossed legs
    f.add(Ellipsoid(np.array([bp[0], bp[1] + 0.1, bz + 0.75]), (0.48, 0.36, 0.62)), k=0.12)  # torso
    f.add(Sphere(np.array([bp[0], bp[1] - 0.3, bz + 0.35]), 0.24), k=0.08)  # hands in the lap
    hb = np.array([bp[0], bp[1] + 0.05, bz + 1.6])
    f.add(Tube([hb - np.array([0, 0, 0.5]), hb - np.array([0, 0, 0.2])], [0.2, 0.22]), k=0.06)
    f.add(Sphere(hb, 0.34), k=0.06)  # head
    f.add(Sphere(hb + np.array([0, 0.03, 0.32]), 0.18), k=0.05)  # ushnisha
    f.add(Ellipsoid(np.array([bp[0], yi - 0.1, bz + 1.0]), (0.95, 0.3, 1.45)), k=0.05)  # mandorla on the back wall
    f.add(Torus(np.array([bp[0], yi - 0.35, hb[2]]), (0, 1, 0), 0.62, 0.17), k=0.03)  # halo ring
    for j in range(7):  # flame points round the mandorla
        a = math.radians(-60 + 20 * j)
        c = np.array([bp[0], yi - 0.25, bz + 1.0]) + np.array([0.95 * math.sin(a), 0, 1.45 * math.cos(a)])
        f.add(Cone(c, c + np.array([0.3 * math.sin(a), 0, 0.3 * math.cos(a)]), 0.26, 0.17), k=0.05)
    # open doors (swung back 150 degrees), fielded panels on both faces, a carved lotus in the upper panel, gilt fittings
    th = 0.5 if resin else 0.55
    for sx in (-1, 1):
        hinge = np.array([sx * 4.0, yf - 0.1, S0 + 6.0])
        ang = math.radians(150)
        dr = np.array([-sx * math.cos(ang), -math.sin(ang), 0])
        nn = np.cross(up, dr)
        Rd = np.column_stack([dr, nn, up])
        dc = hinge + dr * 1.75
        f.add(Box(dc, (1.75, th, 5.4), 0.08, Rd), k=0.02)
        for side in (-1, 1):
            face = dc + nn * side * th
            for zz, hz in ((2.2, 2.7), (-2.85, 2.0)):  # fielded panels: a bevelled field raised in two steps
                pc = face + np.array([0, 0, zz])
                f.add(Box(pc, (1.4, 0.15, hz + 0.1), 0.12, Rd), k=0.03)
                f.add(Box(pc, (1.0, 0.22, hz - 0.3), 0.15, Rd), k=0.03)
            # carved lotus on the upper field: petals fanning from a base
            lc = face + np.array([0, 0, 1.6]) + nn * side * 0.06
            for j in range(5):
                a = math.radians(-60 + 30 * j)
                pd = dr * math.sin(a) + up * math.cos(a)
                f.add(Ellipsoid(lc + pd * 0.55, (0.22, 0.16, 0.42), np.column_stack([np.cross(nn, pd), nn, pd])), k=0.03)
            f.add(Ellipsoid(lc - np.array([0, 0, 0.1]), (0.5, 0.16, 0.18), Rd), k=0.03)
            f.add(Tube([lc - np.array([0, 0, 0.2]), lc - np.array([0, 0, 1.6])], [0.13, 0.13]), k=0.03)  # stem
            for zz in (4.8, -4.8):  # gilt corner fittings at the hinge edge
                f.add(Box(hinge + dr * 0.55 + np.array([0, 0, zz]) + nn * side * th, (0.5, 0.12, 0.45), 0.08, Rd), k=0.02)
        f.add(Tube([hinge + np.array([0, 0, -5.3]), hinge + np.array([0, 0, 5.3])], [0.32, 0.32]), k=0.03)  # hinge stile
    # ---- the nuribotoke, leaning far out of the altar
    tc = np.array([-0.4, -1.6, S0 + 3.6])
    f.add(Ellipsoid(tc, (2.5, 2.1, 2.5), rot_matrix(-22, 0, 0)), k=0.6)  # pot belly
    f.add(Ellipsoid(tc + np.array([0, -0.9, -0.9]), (2.05, 1.5, 1.7)), k=0.5)  # sagging belly front
    f.add(Ellipsoid(tc + np.array([0, 1.6, -2.2]), (2.1, 1.9, 1.3)), k=0.6)  # haunches on the stand
    f.add(Ellipsoid(tc + np.array([0, 3.0, 0.3]), (1.8, 1.6, 2.0)), k=0.6)  # back, still in the cabinet
    f.sub(Sphere(tc + np.array([0, -2.75, -0.7]), 0.28), k=0.08)  # navel
    f.sub(Torus(tc + np.array([0, -0.6, 1.25]), _n([0, -0.5, 1.0]), 2.0, 0.14), k=0.12)  # fat crease under the chest
    for sx in (-1, 1):  # short arms spread, stubby fingers; the left hand grips the altar's pillar
        sh = tc + np.array([sx * 2.0, -0.6, 1.4])
        hd = (np.array([3.45, yf - 1.0, S0 + 5.4]) if sx > 0 else sh + np.array([-2.0, -1.9, 1.3]))
        f.add(Tube([sh, sh + (hd - sh) * 0.5 + np.array([0, 0, -0.35]), hd], [0.85, 0.65, 0.55]), k=0.3)
        f.add(Sphere(hd, 0.6), k=0.12)
        for k_ in range(3):
            d = _n(np.array([sx * 0.6, -1.0, 0.35 * (k_ - 1)])) if sx < 0 else _n(np.array([0.2, 1.0, 0.45 * (k_ - 1)]))
            f.add(Cone(hd, hd + d * 0.8, 0.3, rf(0.22)), k=0.04)
    hc = tc + np.array([0, -1.8, 3.3])
    f.add(Tube([tc + np.array([0, -0.5, 2.0]), hc + np.array([0, 0.3, -0.8])], [1.1, 1.0]), k=0.4)
    f.add(Sphere(hc, 1.5), k=0.3)  # bald round head
    f.add(Ellipsoid(hc + np.array([0, -1.0, 0.55]), (1.05, 0.45, 0.25)), k=0.2)  # heavy brow
    f.add(Ellipsoid(hc + np.array([0, -1.45, -0.05]), (0.25, 0.2, 0.3)), k=0.1)  # nose
    stalk_r = rf(0.34) + (0.0 if resin else 0.05)
    eyes = {-1: np.array([-2.45, -4.95, S0 + 3.0]), 1: np.array([0.95, -5.0, S0 + 2.3])}  # right eye swung out
    sways = {-1: np.array([-0.9, -0.2, 0.0]), 1: np.array([0.35, -0.25, 0.0])}
    for sx in (-1, 1):
        so = hc + np.array([sx * 0.6, -1.25, 0.3])
        f.sub(Sphere(so, 0.42), k=0.05)  # empty sockets
        eye = eyes[sx]
        out = so + np.array([sx * 0.2, -0.95, -0.05])
        mid = (out + eye) / 2 + np.array([0, -0.35, 0.5]) + sways[sx]
        low = eye + np.array([0, 0.05, 0.5]) + (out - eye) * 0.25 - sways[sx] * 0.35  # sway: an S along the stalk
        S = spline([so, out, mid, low, eye + np.array([0, 0.05, 0.5])], 4)
        rs = np.linspace(0.42, stalk_r, len(S))
        rs[-3:] = stalk_r * np.array([1.1, 1.2, 1.3])
        f.add(Tube(S, rs.tolist()), k=0.05)  # sagging optic stalk
        f.add(Sphere(eye, 0.62), k=0.06)  # dangling eyeball
        look = _n(np.array([sx * 0.3, -1.0, -0.15]))
        f.sub(Sphere(eye + look * 0.62, 0.27), k=0.04)  # iris
        f.sub(Sphere(eye + look * 0.6, 0.12), k=0.01)  # pupil
        if resin:  # veins: one spiralling down each stalk, a few branching over the eyeball
            S = np.array(S)
            pts = []
            for i in range(1, len(S) - 1):
                t = _n(S[i + 1] - S[i - 1])
                u, v, _ = frame(t)
                a = 1.3 * i + sx
                pts.append(S[i] + (u * math.cos(a) + v * math.sin(a)) * (rs[i] - 0.03))
            f.add(Tube(pts, [0.09] * len(pts)), k=0.03)
            for j in range(4):
                a = 2 * math.pi * j / 4 + 0.4
                p0 = eye + np.array([0.25 * math.cos(a), 0.25 * math.sin(a), 0.56])
                p1 = eye + 0.6 * _n(np.array([0.8 * math.cos(a), 0.8 * math.sin(a), 0.2]))
                p2 = eye + 0.6 * _n(np.array([math.cos(a + 0.4), math.sin(a + 0.4), -0.35]))
                f.add(Tube(spline([p0, p1, p2], 3), [0.08] * 7), k=0.03)
    gr = [hc + np.array([1.0 * math.sin(t), -1.35 * math.cos(t), -0.6 + 0.25 * abs(math.sin(t))]) for t in np.linspace(-1.1, 1.1, 7)]
    f.sub(Tube(gr, [0.16 if rf(0.16) == 0.16 else 0.18] * 7), k=0.02)  # wide grin
    # scaled catfish tail: out of the lower back, over the stand's edge and curling over the floor
    r0, r1 = 1.2, 0.55
    T = spline([tc + np.array([1.3, 1.6, -2.4]), np.array([2.9, -2.2, S0 - 0.2]), np.array([4.0, -4.0, G + 0.95]),
                np.array([6.2, -4.9, G + 0.85]), np.array([7.6, -3.6, G + 1.5])], 5)
    f.add(ScaledTail(T, r0, r1, amp=0.11 if resin else 0.0, fade=1.6), k=0.3)
    Tn = np.array(T)
    td = _n(Tn[-1] - Tn[-3])
    f.add(FinFan(Tn[-1] - td * 0.2, td, up, 2.3, 0.33 if resin else 0.42, 0.12 if resin else 0.0), k=0.12)  # caudal fan
    nT = len(Tn)
    for i in range(int(nT * 0.45), int(nT * 0.62), 2):  # dorsal fin: overlapping lobes along the top
        t = _n(Tn[i + 1] - Tn[i - 1])
        r = r0 + (r1 - r0) * i / (nT - 1)
        f.add(Ellipsoid(Tn[i] + np.array([0, 0, r + 0.15]), (0.55, 0.33 if resin else 0.42, 0.45),
                        np.column_stack([t, np.cross(up, t), up])), k=0.12)
    for i in range(int(nT * 0.68), int(nT * 0.88), 2):  # anal fin: a fringe along the outer flank
        t = _n(Tn[i + 1] - Tn[i - 1])
        side = -_n(np.cross(t, up))
        r = r0 + (r1 - r0) * i / (nT - 1)
        f.add(Ellipsoid(Tn[i] + side * (r + 0.15) + np.array([0, 0, -0.15]), (0.42, 0.35, 0.28),
                        np.column_stack([t, side, np.cross(t, side)])), k=0.12)
    # ---- knocked-over offerings
    cs = np.array([-6.5, -2.5, G])
    f.add(Cone(cs, cs + np.array([0, 0, 0.5]), 0.9, 0.6), k=0.03)
    f.add(Tube([cs + np.array([0, 0, 0.4]), cs + np.array([0, 0, 2.6])], [0.32, 0.32]), k=0.02)  # candle stand
    f.add(Cone(cs + np.array([0, 0, 2.5]), cs + np.array([0, 0, 2.75]), 0.45, 0.6), k=0.02)  # drip pan
    f.add(Tube([cs + np.array([0, 0, 2.7]), cs + np.array([0, 0, 3.6])], [0.42, 0.42]), k=0.02)
    ib = np.array([-4.0, -6.5, G])
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - ib[0]) ** 2 + (Y - ib[1]) ** 2 + (Z - ib[2] - 0.7) ** 2) - 1.0, Z - (ib[2] + 1.2)), ib - 1.4, ib + 1.6), k=0.05)  # incense burner
    f.add(Torus(ib + np.array([0, 0, 1.15]), (0, 0, 1), 0.85, 0.3), k=0.03)  # rim
    for k_ in range(3):
        f.add(Tube([ib + np.array([-0.3 + 0.3 * k_, 0, 1.0]), ib + np.array([-0.45 + 0.4 * k_, 0.1, 2.8])], [rf(0.32)] * 2), k=0.02)  # incense sticks
    rb = np.array([2.6, -8.2, G + 0.6])
    f.add(Ellipsoid(rb, (1.0, 1.0, 0.6), rot_matrix(0, 60, 20)), k=0.05)  # toppled rice bowl
    f.add(Ellipsoid(rb + np.array([0.8, -0.6, -0.4]), (0.9, 0.7, 0.25)), k=0.1)  # spilt rice
    bl = np.array([-1.6, -8.4, G + 0.7])
    f.add(Ellipsoid(bl, (0.9, 0.9, 0.7)), k=0.05)  # rin bell
    f.add(Torus(bl + np.array([0, 0, 0.4]), (0, 0, 1), 0.7, 0.18 if rf(0.18) == 0.18 else 0.22), k=0.02)
    if config.FDM:
        f.d = (f.d - 0.2).astype(np.float32)
    # ---- clip to the base
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 1.0]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "flagstone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the altar cabinet above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nuribotoke.py",
#  "items": [
#   {"id": "detail:nuribotoke", "name": "Nuribotoke", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/nuribotoke.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["urban"],
#     "features": ["black lacquer body", "butsudan altar", "dangling eyeballs", "gilded carvings", "pot belly", "scaled catfish tail", "tail fin fan", "veined optic stalks"],
#     "gear": ["butsudan altar", "lotus pedestal buddha", "offerings"],
#     "origin": ["japanese"],
#     "pose": ["leaning far out of a household altar, eyes dangling"],
#     "race": ["nuribotoke"],
#     "role": ["altar yokai"]}}
#  ]}
# ///
