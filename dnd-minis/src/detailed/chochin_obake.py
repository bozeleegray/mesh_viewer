"""Chochin-obake, Medium, 25 mm base: the paper-lantern ghost of Japanese folklore, one of the tsukumogami
(household things that come alive after a hundred years). An old paper lantern hangs from a bent bamboo pole
on a night street; its paper has split along the ribs into a wide grinning mouth, one great eye has opened
above the split while a second, small one stays squeezed shut, and a long tongue lolls out of the tear and
down to lick the cobbles. The candle still burns inside the mouth.

Built directly as one signed-distance field in the 25 mm frame: the barrel-shaped lantern body with raised
bamboo ribs, the paper sagging slightly between them with a fibrous grain, pasted repair patches and a small
tear; flat lacquered hoop bands top and bottom, closed by a flat lid with a handle boss and a base board; a
ragged mouth cut through the paper with torn corners curling outward, torn strips hanging from the upper lip
and a candle flame inside; one bulging eye with a lid, a crease, veins and a pupil, and a second small eye
squeezed shut; the tongue, a smooth tapered sweep that reaches the ground and carries the lantern's weight for
printing; and a node-ringed bamboo pole with branch stubs and fibre grooves, planted behind and bent over with
a hook.

Base (cobblestone): a night street with a dropped straw sandal (plaited sole, thong post, straps).

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Chochin-obake", "diam": 25.0, "size": "M", "height": 19.0, "color": (222, 176, 112)}
TAGS = {"category": "monster", "race": "chochin-obake", "creature_type": "undead", "role": "haunt",
        "weapons": [], "gear": ["bamboo pole", "candle"], "armor": "none",
        "features": ["paper lantern", "one great eye", "squinting eye", "split mouth", "long tongue", "tsukumogami"],
        "pose": "hanging from a bent pole, tongue lolling to the ground"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


class _Cyl(Func):
    """Flat-capped cylinder round the vertical axis through c: radius r, half-height h, edge rounding e."""

    def __init__(self, c, r, h, e=0.06):
        c = np.asarray(c, float)

        def fn(X, Y, Z):
            dr = np.sqrt((X - c[0]) ** 2 + (Y - c[1]) ** 2) - (r - e)
            dz = np.abs(Z - c[2]) - (h - e)
            return (np.minimum(np.maximum(dr, dz), 0.0)
                    + np.sqrt(np.maximum(dr, 0.0) ** 2 + np.maximum(dz, 0.0) ** 2) - e)
        super().__init__(fn, c - np.array([r, r, h]) - 0.1, c + np.array([r, r, h]) + 0.1)


class _Slab(Func):
    """Flat stadium slab (a sandal sole): straight half-length L along local y, half-width w, half-thickness h,
    edge rounding e, centre c, local-to-world rotation R."""

    def __init__(self, c, R, L, w, h, e=0.1):
        c, R = np.asarray(c, float), np.asarray(R, float)

        def fn(X, Y, Z):
            dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
            u = R[0, 0] * dx + R[1, 0] * dy + R[2, 0] * dz
            v = R[0, 1] * dx + R[1, 1] * dy + R[2, 1] * dz
            q = R[0, 2] * dx + R[1, 2] * dy + R[2, 2] * dz
            dr = np.sqrt(u * u + np.maximum(np.abs(v) - L, 0.0) ** 2) - (w - e)
            dq = np.abs(q) - (h - e)
            return (np.minimum(np.maximum(dr, dq), 0.0)
                    + np.sqrt(np.maximum(dr, 0.0) ** 2 + np.maximum(dq, 0.0) ** 2) - e)
        m = L + w + h + 0.2
        super().__init__(fn, c - m, c + m)


class _Sweep(Func):
    """Smooth flat sweep through the points Q: a section of half-width W[i] along the unit side vector S[i]
    and half-thickness T[i] along N[i], interpolated linearly along each segment so the joints are seamless.
    The section is an ellipse, or with box=True a rounded rectangle (even thickness to the edges, as paper).
    ragged=(amp, noise) wobbles the half-width by amp * noise for a torn edge. The ends are rounded caps."""

    def __init__(self, Q, S, N, W, T, box=False, ragged=None):
        self.Q = [np.asarray(q, float) for q in Q]
        self.S = [np.asarray(v, float) for v in S]
        self.N = [np.asarray(v, float) for v in N]
        self.W, self.T, self.box, self.ragged = list(W), list(T), box, ragged
        m = max(self.W) * (1.0 + (ragged[0] if ragged else 0.0)) + max(self.T) + 0.3
        super().__init__(self._d, np.min(self.Q, 0) - m, np.max(self.Q, 0) + m)

    def _d(self, X, Y, Z):
        d = None
        wob = 1.0 + self.ragged[0] * self.ragged[1](X, Y, Z) if self.ragged else 1.0
        for i in range(len(self.Q) - 1):
            a, b = self.Q[i], self.Q[i + 1]
            ba = b - a
            L2 = float(ba @ ba) + 1e-12
            px, py, pz = X - a[0], Y - a[1], Z - a[2]
            s_raw = (px * ba[0] + py * ba[1] + pz * ba[2]) / L2
            s = np.clip(s_raw, 0.0, 1.0)
            qx, qy, qz = px - ba[0] * s, py - ba[1] * s, pz - ba[2] * s
            sd = np.multiply.outer(self.S[i], 1 - s) + np.multiply.outer(self.S[i + 1], s)
            nd = np.multiply.outer(self.N[i], 1 - s) + np.multiply.outer(self.N[i + 1], s)
            w = (self.W[i] * (1 - s) + self.W[i + 1] * s) * wob
            t = self.T[i] * (1 - s) + self.T[i + 1] * s
            u = qx * sd[0] + qy * sd[1] + qz * sd[2]
            v = qx * nd[0] + qy * nd[1] + qz * nd[2]
            if self.box:
                rr = 0.85 * t
                eu, ev = np.abs(u) - (w - rr), np.abs(v) - (t - rr)
                e = np.sqrt(np.maximum(eu, 0.0) ** 2 + np.maximum(ev, 0.0) ** 2) + np.minimum(np.maximum(eu, ev), 0.0) - rr
            else:
                e = (np.sqrt((u / w) ** 2 + (v / t) ** 2) - 1.0) * np.minimum(w, t)
            over = np.abs(s_raw - s) * math.sqrt(L2)  # past the segment's ends: a rounded cap as deep as the section
            dd = np.sqrt(np.maximum(e, 0.0) ** 2 + over ** 2) + np.minimum(e, 0.0)
            d = dd if d is None else np.minimum(d, dd)
        return d


def _frames(Q, hint):
    """Side and normal vectors along Q: the side is the hint (a vector or a function of the tangent)
    orthogonalised against the tangent, kept continuous in sign; the normal is side x tangent."""
    n = len(Q)
    S, N = [], []
    for i in range(n):
        tg = _n(np.asarray(Q[min(i + 1, n - 1)], float) - np.asarray(Q[max(i - 1, 0)], float))
        h = np.asarray(hint(tg) if callable(hint) else hint, float)
        h = h - (h @ tg) * tg
        if np.linalg.norm(h) < 1e-3:
            h = S[-1] - (S[-1] @ tg) * tg
        sd = _n(h)
        if S and sd @ S[-1] < 0:
            sd = -sd
        S.append(sd)
        N.append(_n(np.cross(sd, tg)))
    return S, N


def sweep(Q, S, N, W, T, box=False, ragged=None, n=6):
    """_Sweep in overlapping chunks of n points, so each chunk is evaluated only near itself."""
    out = []
    for j in range(0, len(Q) - 1, n - 1):
        sl = slice(j, j + n)
        out.append(_Sweep(Q[sl], S[sl], N[sl], W[sl], T[sl], box=box, ragged=ragged))
    return out


def build(seed=4417):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 21.0), config.vox(0.07))
    nz = Noise3(0.5, seed)
    rag = Noise3(0.35, seed + 1)
    tear = Noise3(0.18, seed + 2)
    rng = np.random.default_rng(seed + 3)
    G = H + 0.2
    # ---- lantern body: a barrel of paper over bamboo ribs, sagging a little between them, with a fibrous grain
    lc = np.array([0.0, -0.6, G + 10.6])
    RX, RZ = 3.7, 4.5
    z_r0, pitch = lc[2] - 3.9, 0.78  # the 11 ribs
    paper = Noise3(0.2, seed + 7)
    sag_a, tex_a = fp(0.09, 0.06), fp(0.035, 0.0)

    def skin(X, Y, Z):
        s = sag_a * (0.5 - 0.5 * np.cos(2.0 * math.pi * (Z - z_r0) / pitch))
        return s + tex_a * paper(X, Y, Z) if tex_a else s
    f.add(Displace(Ellipsoid(lc, (RX, RX, RZ)), skin, sag_a + tex_a), k=0.1)
    for dz in np.linspace(-3.9, 3.9, 11):
        r = RX * math.sqrt(max(1.0 - (dz / RZ) ** 2, 0.0))
        f.add(Torus(lc + np.array([0, 0, dz]), (0, 0, 1.0), r - 0.02, fp(0.15, 0.2)), k=0.05)  # bamboo ribs

    def surf(az, dz, lift=0.0):
        """Point on the paper at azimuth az (degrees from -Y toward +X) and height dz, and its outward normal."""
        r = RX * math.sqrt(max(1.0 - (dz / RZ) ** 2, 0.0))
        a = math.radians(az)
        p = lc + np.array([r * math.sin(a), -r * math.cos(a), dz])
        nrm = _n(np.array([(p[0] - lc[0]) / RX ** 2, (p[1] - lc[1]) / RX ** 2, (p[2] - lc[2]) / RZ ** 2]))
        return p + nrm * lift, nrm

    def surf_y(x, z):
        return lc[1] - RX * math.sqrt(max(1.0 - (x / RX) ** 2 - ((z - lc[2]) / RZ) ** 2, 0.0))

    def tangent_frame(nrm, rho=0.0):
        t1 = _n(np.cross(np.array([0, 0, 1.0]), nrm))
        t2 = np.cross(nrm, t1)
        c, s = math.cos(math.radians(rho)), math.sin(math.radians(rho))
        return c * t1 + s * t2, -s * t1 + c * t2

    def patch(az, dz, hx, hy, rho, lift):
        """A piece of paper pasted over the ribs: the body raised by `lift` inside a rectangle."""
        p, nrm = surf(az, dz)
        t1, t2 = tangent_frame(nrm, rho)
        shell = Ellipsoid(lc, (RX + lift, RX + lift, RZ + lift))
        prism = Box(p, np.array([hx, hy, 1.2]), 0.12, np.column_stack([t1, t2, nrm]))
        return Func(lambda X, Y, Z: np.maximum(shell(X, Y, Z), prism(X, Y, Z)), *prism.bbox())
    for az, dz, hx, hy, rho in ((160, 1.4, 0.95, 0.75, 8), (-150, -1.9, 0.7, 0.85, -12), (75, -2.2, 0.6, 0.5, 20)):
        f.add(patch(az, dz, hx, hy, rho, fp(0.09, 0.12)), k=0.03)  # pasted repair patches
    # a small tear on its right side: a jagged split in the paper
    if not config.FDM:
        zz = [surf(az, dz)[0] for az, dz in ((-123, 1.2), (-116, 0.95), (-109, 1.22), (-102, 0.97), (-96, 1.15))]
        f.sub(Tube(zz, [0.1] * len(zz)), k=0.03)
    # ---- lacquered rims: flat hoop bands with a bead at each edge, a flat lid on top and a base board below
    for sz in (-1, 1):
        zc = lc[2] + sz * 4.25
        f.add(_Cyl((lc[0], lc[1], zc), 2.15, 0.5, 0.08), k=0.08)
        for e in (() if config.FDM else (-1, 1)):  # edge beads (too fine for FDM)
            f.add(Torus(np.array([lc[0], lc[1], zc + e * 0.3]), (0, 0, 1.0), 2.13, 0.1), k=0.05)
        f.add(_Cyl((lc[0], lc[1], zc + sz * 0.62), 1.8, 0.16, 0.05), k=0.04)
    top = lc[2] + 5.03
    f.add(_Cyl((lc[0], lc[1], top + 0.08), 0.55, 0.12, 0.04), k=0.04)  # boss in the middle of the lid
    for sx in (-1, 1):
        f.add(Box(np.array([lc[0] + sx * 0.75, lc[1], top + 0.12]), np.array([0.3, 0.32, 0.22]), 0.08), k=0.04)  # lugs
    f.add(Torus(np.array([lc[0], lc[1], top + 0.62]), (1.0, 0, 0), 0.75, rf(0.2)), k=0.05)  # wire handle loop
    # ---- the split mouth: a ragged tear across the front of the paper
    mc = lc + np.array([0.0, -RX + 0.3, -1.3])
    f.sub(Displace(Ellipsoid(mc, (2.9, 2.3, 1.05), rot_matrix(0, 4, 0)), lambda X, Y, Z: 0.22 * rag(X, Y, Z), 0.25), k=0.15)
    f.sub(Ellipsoid(mc + np.array([0, 0.9, 0.0]), (2.1, 2.0, 0.8)), k=0.1)  # deep throat
    tp = fp(0.33, 0.5)  # paper half-thickness
    for sx in (-1, 1):  # torn paper peeling back from the corners of the grin and curling over
        c0 = np.array([sx * 2.5, surf_y(sx * 2.5, mc[2] + 0.1) + 0.12, mc[2] + 0.1])
        Q = spline([c0, c0 + np.array([sx * 0.3, -0.4, 0.15]), c0 + np.array([sx * 0.65, -0.55, 0.05]),
                    c0 + np.array([sx * 0.85, -0.45, -0.25])], 3)
        S, N = _frames(Q, np.array([0, 0, 1.0]))
        W = list(np.linspace(fp(0.5, 0.6), fp(0.36, 0.52), len(Q)))
        for pr in sweep(Q, S, N, W, [tp] * len(Q), box=True, ragged=(0.22, tear)):
            f.add(pr, k=fp(0.04, 0.12))
    # ragged paper strips hanging from the torn upper lip, tapering to torn points
    for x in fp((-1.85, -0.95, -0.1, 0.8, 1.65), (-1.6, -0.1, 1.45)):
        x += rng.uniform(-0.15, 0.15)
        zl = mc[2] + 1.04 * math.sqrt(max(1.0 - (x / 2.9) ** 2, 0.0)) + rng.uniform(0.05, 0.3)
        ys = surf_y(x, zl)
        nx = _n(np.array([x - lc[0], ys - lc[1], 0.0]))
        e1 = _n(np.cross(np.array([0, 0, 1.0]), nx))
        L = rng.uniform(0.7, 1.6)
        top_pt = np.array([x, ys, zl]) - nx * (tp - 0.1)
        dx = rng.uniform(-0.35, 0.35)
        Q = spline([top_pt, top_pt + nx * 0.1 + e1 * dx * 0.3 - np.array([0, 0, L * 0.5]),
                    top_pt + nx * rng.uniform(0.25, 0.6) + e1 * dx - np.array([0, 0, L])], 3)
        S, N = _frames(Q, e1)
        w0 = rng.uniform(*fp((0.4, 0.55), (0.6, 0.7)))
        W = list(np.linspace(w0, fp(0.38, 0.56), len(Q)))
        for pr in sweep(Q, S, N, W, [tp] * len(Q), box=True, ragged=(0.25, tear)):
            f.add(pr, k=0.04)
    # candle flame burning in the throat
    fc = mc + np.array([0.0, 1.4, -0.75])
    f.add(Cone(fc + np.array([0, 0, -0.5]), fc, fp(0.38, 0.5), fp(0.38, 0.5)), k=0.05)  # candle stub
    f.add(Sphere(fc + np.array([0, 0, 0.38]), fp(0.42, 0.58)), k=0.05)
    f.add(Cone(fc + np.array([0, 0, 0.38]), fc + np.array([0.05, -0.1, 1.05]), fp(0.42, 0.58), fp(0.28, 0.52)), k=0.1)
    # ---- one great eye above the tear, with a crease over its lid and veins in the white
    ec = lc + np.array([0.0, -RX + 0.05, 1.75])
    f.sub(Ellipsoid(ec + np.array([0, -0.2, 0]), (1.95, 1.0, 1.4)), k=0.12)  # socket torn in the paper
    eb, RE = ec + np.array([0, 0.5, 0]), 1.45
    f.add(Sphere(eb, RE), k=0.05)  # eyeball
    if not config.FDM:
        for th0 in (150, 198, 240, 300, 338, 25):  # veins, round the white below and beside the lid
            pts = []
            for al in np.linspace(60, 35, 5):
                th, a = math.radians(th0) + rng.uniform(-0.12, 0.12), math.radians(al)
                pts.append(eb + (RE + 0.02) * np.array([math.sin(a) * math.cos(th), -math.cos(a), math.sin(a) * math.sin(th)]))
            f.add(Tube(pts, [0.1, 0.095, 0.09, 0.08, 0.075]), k=0.03)
    f.add(Sphere(ec + np.array([0.2, -0.75, -0.1]), 0.6), k=0.05)  # pupil boss
    f.sub(Sphere(ec + np.array([0.22, fp(-1.32, -1.5), -0.1]), 0.32), k=0.04)  # pupil pit
    f.add(Displace(Ellipsoid(ec + np.array([0, -0.15, 1.15]), (2.0, fp(0.6, 0.8), fp(0.38, 0.62)), rot_matrix(-15, 0, 0)),
                   lambda X, Y, Z: 0.08 * nz(X, Y, Z), 0.1), k=0.1)  # heavy paper lid
    cr = [np.array([x, 0.0, ec[2] + dz]) for x, dz in ((-1.95, 1.52), (-1.0, 1.83), (0.0, 1.94), (1.0, 1.83), (1.95, 1.52))]
    cr = [np.array([p[0], surf_y(p[0], p[2]) + 0.02, p[2]]) for p in cr]
    f.sub(Tube(spline(cr, 3), [fp(0.11, 0.17)] * 13), k=0.04)  # crease over the lid
    # ---- a second, small eye squeezed shut on its right, with crow's feet
    p, nrm = surf(-58, 2.5)
    t1, t2 = tangent_frame(nrm, -10)
    Mq = np.column_stack([t1, t2, nrm])
    f.add(Ellipsoid(p + t2 * fp(0.2, 0.26) + nrm * 0.04, (0.75, fp(0.26, 0.34), fp(0.22, 0.3)), Mq), k=0.1)  # upper lid
    f.add(Ellipsoid(p - t2 * fp(0.2, 0.26) + nrm * 0.03, (0.62, fp(0.22, 0.32), fp(0.19, 0.28)), Mq), k=0.1)  # lower lid
    f.sub(Tube([p - t1 * 0.68 + nrm * 0.13 + t2 * 0.03, p + nrm * 0.17, p + t1 * 0.68 + nrm * 0.13 + t2 * 0.03],
               [fp(0.09, 0.14)] * 3), k=0.03)  # the shut slit
    for a in (() if config.FDM else (-30, 0, 28)):  # crow's feet from its outer corner
        d = math.cos(math.radians(a)) * -t1 + math.sin(math.radians(a)) * t2
        o = p - t1 * 0.78
        f.sub(Cone(o + nrm * 0.02, o + d * fp(0.55, 0.5) + nrm * 0.02, fp(0.09, 0.17), fp(0.07, 0.15)), k=0.02)
    # ---- the tongue: out of the mouth, over the lower lip and down to lick the cobbles
    T = spline([mc + np.array([0.0, 1.0, -0.55]), mc + np.array([0.1, -1.0, -0.75]), mc + np.array([0.35, -2.3, -1.4]),
                np.array([0.75, -6.5, G + 6.0]), np.array([1.25, -6.2, G + 2.2]), np.array([1.9, -6.9, G + 0.4]),
                np.array([2.6, -7.9, G + 0.25])], 5)
    nT = len(T)
    S, N = _frames(T, np.array([-1.0, 0, 0]))  # width kept across X: no twist where it hangs straight down
    if N[0][2] < 0:
        N = [-v for v in N]
    W = [float(np.interp(i / (nT - 1), [0, 0.5, 0.85, 1.0], [1.1, 0.8, 0.88, 0.8])) for i in range(nT)]  # spreading as it licks
    TT = [fp(0.43, 0.55) - fp(0.07, 0.03) * i / (nT - 1) for i in range(nT)]
    for pr in sweep(T, S, N, W, TT):
        f.add(pr, k=0.08)
    f.add(Ellipsoid(mc + np.array([0.05, -0.55, -0.98]), (1.25, 0.95, 0.4)), k=0.2)  # root of the tongue over the lower lip
    tgE = _n(T[-1] - T[-2])
    f.add(Ellipsoid(T[-1], (W[-1], W[-1] * 0.85, TT[-1]), np.column_stack([S[-1], tgE, N[-1]])), k=0.12)  # rounded tip
    if not config.FDM:
        f.sub(Tube([T[i] + N[i] * (TT[i] + 0.04) for i in range(2, nT - 3)], [0.13] * (nT - 5)), k=0.05)  # central groove
    # ---- bent bamboo pole planted behind, a hook down to the handle
    P = spline([np.array([4.6, 5.6, G - 0.6]), np.array([4.7, 5.5, G + 9.0]), np.array([4.3, 4.6, G + 16.5]),
                np.array([2.6, 2.2, G + 19.4]), np.array([0.6, 0.1, G + 19.0])], 6)
    nP = len(P)
    prad = [fp(0.75, 0.8) - 0.2 * i / (nP - 1) for i in range(nP)]
    f.add(Displace(Tube(P, prad), lambda X, Y, Z: 0.04 * nz(X, Y, Z), 0.05), k=0.1)
    Us, Vs = [], []  # rotation-minimising frame along the pole
    for i in range(nP):
        tg = _n(P[min(i + 1, nP - 1)] - P[max(i - 1, 0)])
        u = _n(np.cross(tg, np.array([1.0, 0, 0]))) if not Us else _n(Us[-1] - (Us[-1] @ tg) * tg)
        Us.append(u)
        Vs.append(np.cross(tg, u))
    if not config.FDM:
        for j in range(9):  # split-bamboo fibre grooves running down the culm
            th = 2 * math.pi * j / 9 + rng.uniform(-0.15, 0.15)
            Qg = [P[i] + (prad[i] + 0.02) * (math.cos(th) * Us[i] + math.sin(th) * Vs[i]) for i in range(1, nP - 2)]
            f.sub(Tube(Qg, [0.085] * len(Qg)), k=0.02)
    for n_i, i in enumerate(range(3, nP - 4, 4)):  # nodes: a raised ring and a sheath scar; branch stubs on alternate sides
        tg = _n(P[i + 1] - P[i - 1])
        f.add(Torus(P[i], tg, prad[i] - 0.02, fp(0.2, 0.25)), k=0.06)
        if not config.FDM:
            f.add(Torus(P[i] - tg * 0.28, tg, prad[i] + 0.01, 0.09), k=0.03)
        if 1 <= n_i <= 3:
            ph = math.pi * (n_i % 2) + 0.6
            d = _n(0.8 * (math.cos(ph) * Us[i] + math.sin(ph) * Vs[i]) + 0.6 * tg)
            f.add(Cone(P[i] + d * prad[i] * 0.5, P[i] + d * (prad[i] + fp(0.65, 0.75)), fp(0.3, 0.56), fp(0.27, 0.53)), k=0.08)
    hk = P[-1]
    f.add(Tube([hk, hk + np.array([-0.2, -0.3, -0.9]), np.array([lc[0], lc[1], top + 1.6])], [rf(0.24)] * 3), k=0.05)  # cord
    f.add(Torus(np.array([lc[0], lc[1], top + 1.45]), (0, 1.0, 0), 0.32, rf(0.16)), k=0.03)  # hook
    for sx in (-1, 1):  # a split-bamboo stake bracing the foot of the pole
        f.add(Cone(np.array([4.6 + sx * 0.7, 5.6, G + 2.2]), np.array([4.6 + sx * 2.0, 5.6 + 0.8, G - 0.3]),
                   fp(0.3, 0.5), fp(0.32, 0.52)), k=0.15)
    HEAD_TOP = float(max(p[2] for p in P) + 0.6 - H)
    # ---- a dropped straw sandal (zori) on the street: plaited sole, thong post and padded straps
    zc = np.array([-5.7, -2.9, G + fp(-0.05, -0.12)])
    zr = rot_matrix(0, 0, 32)
    hs = fp(0.3, 0.45)
    f.add(_Slab(zc, zr, 1.65, 1.35, hs, 0.12), k=0.12)
    if config.FDM:
        for j in range(-3, 4):
            f.sub(Box(zc + zr @ np.array([0, j * 0.8, hs]), np.array([1.5, 0.13, 0.13]), 0.0, zr), k=0.03)
    else:
        for j in range(-6, 7):  # plaited straw
            f.sub(Box(zc + zr @ np.array([0, j * 0.45, hs]), np.array([1.5, 0.065, 0.08]), 0.0, zr), k=0.02)
        f.sub(Box(zc + zr @ np.array([0, 0, hs]), np.array([0.06, 2.9, 0.06]), 0.0, zr), k=0.02)
    post = zc + zr @ np.array([0, -2.25, hs])
    f.add(Cone(post, post + np.array([0, 0, 0.5]), fp(0.24, 0.5)), k=0.06)  # thong post
    f.add(Sphere(post + np.array([0, 0, 0.55]), fp(0.33, 0.55)), k=0.06)  # knot
    for sx in (-1, 1):
        f.add(Tube(spline([post + np.array([0, 0, 0.5]), zc + zr @ np.array([sx * 0.75, -1.05, hs + 0.75]),
                           zc + zr @ np.array([sx * 1.18, 0.35, hs + 0.05])], 3), [fp(0.3, 0.5)] * 7), k=0.06)  # strap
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
    base, _ = textured_base(META["diam"], "cobblestone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the bent bamboo pole above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/chochin_obake.py",
#  "items": [
#   {"id": "detail:chochin_obake", "name": "Chochin-obake", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/chochin_obake.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["urban"],
#     "features": ["long tongue", "one great eye", "paper lantern", "split mouth", "squinting eye", "tsukumogami"],
#     "gear": ["bamboo pole", "candle"],
#     "origin": ["japanese"],
#     "pose": ["hanging from a bent pole, tongue lolling to the ground"],
#     "race": ["chochin-obake"],
#     "role": ["haunt"]}}
#  ]}
# ///
