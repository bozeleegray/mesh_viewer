"""Nure-onna, Medium, 25 mm base: the wet woman of Japanese folklore, a sea serpent with the head and shoulders of a
woman, with long, dripping-wet hair, who appears on rocky shores and riverbanks washing her hair, sometimes asking
passers-by to hold her baby before she drains their blood with her long tongue. She rises from a coil of long
scaly serpent body on a wet shore rock at the water's edge, combing her long wet hair over one shoulder, looking
back over her shoulder at the viewer with her long forked tongue flicking out, a bundle like a swaddled baby set on
the rock beside her.

Built directly as one signed-distance field in the 25 mm frame: a broad, flat-topped shore rock in the middle that
the coils lie on, smaller rocks, a pool with ripples; a long serpent body (one parametric tube with an
along-body coordinate) in two stacked coils on the rock, with overlapping back scales, a small dorsal ridge and
belly scutes on the lower outer flank of the coils, the front of the rising body and the lifted tail tip (the
scutes fade out where the body touches the rock or the ground, so the contact stays solid), the tail draping
off the rock into the pool and flicking up out of the water; a woman's slender torso turned away, rising from the
coils, her right hand resting on the coil, her left hand drawing a comb through a clump of hair over her left
shoulder; her head turned back over her right shoulder to look at the viewer: almond eyes, brows, a nose and an
open mouth from which a long forked tongue flicks out and down; very long wet hair, a crown with a centre
parting and fourteen heavy clumps (three converging strands each) draped by a small gravity walk over the head,
shoulders, back and coils, plastered half-sunk to the surfaces, each clump ending in a swollen water drip; a
swaddled bundle on a rock.

Base (rocky): a wet rocky shore.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, the viewer is at -Y, x > 0 is the figure's left.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Nure-onna", "diam": 25.0, "size": "M", "height": 15.0, "color": (90, 110, 100)}
TAGS = {"category": "monster", "race": "nure_onna", "creature_type": "monstrosity", "role": "shore serpent",
        "weapons": [], "gear": ["comb", "bundle"], "armor": "none",
        "features": ["serpent body", "scale texture", "belly scutes", "woman's head and torso", "long wet clumped hair",
                     "dripping hair", "long forked tongue", "shore rock"],
        "pose": "coiled on a shore rock combing her hair, looking back over her shoulder"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _resample(P, step):
    """Points along the polyline P every `step` mm, with their arc length."""
    P = np.asarray(P, float)
    seg = np.linalg.norm(np.diff(P, axis=0), axis=1)
    s = np.concatenate([[0.0], np.cumsum(seg)])
    ss = np.append(np.arange(0.0, s[-1], step), s[-1])
    return np.stack([np.interp(ss, s, P[:, k]) for k in range(3)], 1), ss


class _Serpent(Func):
    """Tube along a dense centre line with an along-body coordinate s and an angle round the body measured from a
    ventral direction: overlapping back scales, a dorsal ridge and belly scutes as a small displacement, masked off
    near the rock (mask(X, Y, Z) in 0..1) and over the last `fade` mm before the waist."""

    def __init__(self, P, rad_of_s, vent_of, mask, fade=1.2):
        S, s = _resample(P, 0.04)
        T = np.gradient(S, axis=0)
        T /= np.linalg.norm(T, axis=1, keepdims=True)
        V = np.array([vent_of(p, t) for p, t in zip(S, T)])
        V -= (V * T).sum(1, keepdims=True) * T
        V /= np.linalg.norm(V, axis=1, keepdims=True)
        self.S, self.s, self.T, self.V, self.B = S, s, T, V, np.cross(T, V)
        self.r = np.array([rad_of_s(x / s[-1]) for x in s])
        self.mask, self.fade, self.L = mask, fade, s[-1]
        self.tree = cKDTree(S)
        pad = self.r.max() + 0.2
        super().__init__(self._d, S.min(0) - pad, S.max(0) + pad)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        shp = X.shape
        P = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        _, i = self.tree.query(P, workers=-1)
        q = P - self.S[i]
        r = self.r[i]
        d = np.linalg.norm(q, axis=1) - r
        s = self.s[i] + (q * self.T[i]).sum(1)
        qv, qb = (q * self.V[i]).sum(1), (q * self.B[i]).sum(1)
        phi = np.arctan2(qb, qv)
        c = np.cos(phi)
        # belly scutes: transverse plates over the ventral +-60 degrees, an edge groove at the band border
        wb = np.clip((c - 0.42) / 0.12, 0.0, 1.0)
        a = s / 0.5
        fr = a - np.floor(a)
        scute = 0.075 * np.clip(1.0 - np.minimum(fr, 1.0 - fr) / 0.16, 0.0, 1.0)
        edge = 0.05 * np.clip(1.0 - np.abs(c - 0.48) / 0.06, 0.0, 1.0)
        # back scales: offset rows of rounded scales
        u = phi * r
        a2 = s / 0.36
        row = np.floor(a2)
        fa = a2 - row
        b2 = u / 0.34 + 0.5 * (row % 2)
        fb = b2 - np.floor(b2) - 0.5
        e = (fb / 0.5) ** 2 + ((fa - 0.42) / 0.58) ** 2
        scale = 0.07 * np.sqrt(np.clip(1.0 - e, 0.0, 1.0)) - 0.03
        ridge = 0.1 * np.clip((-c - 0.93) / 0.05, 0.0, 1.0)
        tex = wb * (scute + 0.02) + (1.0 - wb) * (-scale) + edge - ridge
        w = self.mask(P[:, 0], P[:, 1], P[:, 2]) * np.clip((self.L - self.fade - s) / 0.6, 0.0, 1.0)
        return (d + w * tex).reshape(shp)


def _drape(f, root, u, length, rng, guide=(), steer=None, off=0.06, step=0.08, max_free=1.4):
    """Centre line of a wet hair clump: from root (through optional guide points) walk down under gravity with an
    outward drift u, pushed out of and plastered onto the surfaces already in the field; once below the height of
    `steer` it is drawn toward that point (on the coils), then falls freely again."""
    e = f.h
    ax = np.eye(3)

    def dg(p):
        d = float(f.sample(p[None])[0])
        g = np.array([float(f.sample((p + e * ax[k])[None])[0] - f.sample((p - e * ax[k])[None])[0]) for k in range(3)])
        return d, g / (np.linalg.norm(g) + 1e-9)

    pts = [np.asarray(root, float)]
    for gpt in guide:
        pts += list(np.linspace(pts[-1], gpt, 6)[1:])
    walked = 0.0
    p = pts[-1].copy()
    drift = 0.35 + 0.15 * rng.uniform()
    free = 0.0
    for _ in range(int(3 * length / step)):
        if walked >= length:
            break
        down = np.array([0, 0, -1.0])
        if steer is not None and np.linalg.norm(p - steer) < 0.4:
            steer = None
        if steer is not None and p[2] < steer[2] + 2.0:
            q = p + step * _n(_n(steer - p) + 0.3 * down)
        else:
            q = p + step * _n(down + drift * u)
        for _ in range(3):
            d, g = dg(q)
            if d < off + 0.3:
                q = q - (d - off) * g
        if len(pts) > 12 and np.linalg.norm(q - pts[-12]) < 0.25:  # caught in a crease: slip outward over the edge
            for _ in range(8):
                d, g = dg(q)
                q = q + 0.1 * _n(u + 0.6 * g + np.array([0, 0, 0.3]))
        walked += float(np.linalg.norm(q - p))
        free = free + float(np.linalg.norm(q - p)) if dg(q)[0] > off + 0.5 else 0.0
        p = q
        if free > max_free and steer is None:  # hanging free in the air: end in a drip
            pts.append(p.copy())
            break
        pts.append(p.copy())
    P = np.array(pts)
    for _ in range(3):
        P[1:-1] = 0.25 * P[:-2] + 0.5 * P[1:-1] + 0.25 * P[2:]
    Q, _ = _resample(P, 0.3)
    normals = [dg(q)[1] for q in Q]
    return Q, normals


def build(seed=8181):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 16.0), config.vox(config.fdm_pick(0.07, 0.09)))
    nz = Noise3(0.8, seed)
    nz2 = Noise3(2.2, seed + 1)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    Z = np.array([0, 0, 1.0])
    # ---- shore rocks: a broad, flat-topped, faceted rock in the middle for the coils, smaller rocks, a pool
    cc = np.array([0.3, 1.2])
    ra, rb, rc, rz0 = 5.0, 4.6, 2.5, G + 0.3
    cuts = []  # facet planes: the rock's broken, angular shoulders
    for j in range(9):
        th = 2 * math.pi * j / 9 + 0.4 * rng.uniform()
        al = math.radians(38 + 20 * rng.uniform())
        nrm = np.array([math.cos(th) * math.sin(al), math.sin(th) * math.sin(al), math.cos(al)])
        rim = np.array([cc[0] + 0.95 * ra * math.cos(th), cc[1] + 0.95 * rb * math.sin(th), rz0 + 0.55 * rc])
        cuts.append((nrm, float(nrm @ rim)))
    top_n = _n((0.04, -0.06, 1.0))
    top_o = float(top_n @ np.array([cc[0], cc[1], rz0 + 0.95 * rc]))

    def rock_core(X, Y, Z_):
        k0 = ((np.abs(X - cc[0]) / ra) ** 4 + (np.abs(Y - cc[1]) / rb) ** 4 + (np.abs(Z_ - rz0) / rc) ** 4) ** 0.25
        d = (k0 - 1.0) * min(ra, rb, rc)
        d = np.maximum(d, X * top_n[0] + Y * top_n[1] + Z_ * top_n[2] - top_o)
        for nrm, o in cuts:
            d = np.maximum(d, X * nrm[0] + Y * nrm[1] + Z_ * nrm[2] - o)
        return d

    rock = Displace(Func(rock_core, (cc[0] - ra, cc[1] - rb, rz0 - rc), (cc[0] + ra, cc[1] + rb, rz0 + rc)),
                    lambda X, Y, Z_: 0.08 * nz(X * 1.2, Y * 1.2, Z_ * 1.2) + 0.16 * nz2(X, Y, Z_), 0.25)
    rock_top = rz0 + 0.95 * rc
    f.add(rock, k=0.3)
    for (x, y, sx_, sy_, sz_) in ((-6.3, 4.8, 3.0, 2.6, 1.8), (6.4, 5.2, 2.4, 2.2, 1.4), (-6.5, -5.0, 2.0, 1.8, 1.0)):
        f.add(Displace(Ellipsoid(np.array([x, y, G]), (sx_, sy_, sz_)), lambda X, Y, Z_: 0.25 * nz(X * 1.2, Y * 1.2, Z_ * 1.2), 0.3), k=0.3)
    pc = np.array([5.6, -6.4, G + 0.1])
    for r in (1.2, 2.2):
        f.add(Torus(pc, (0, 0, 1), r, 0.35), k=0.05)  # ripples
    # ---- the serpent: tail in the pool, up over the rock edge, two stacked coils on the rock, rising to the waist
    zb = rock_top + 0.8
    a0 = math.radians(-60)
    turns = 1.9
    coil = []
    for i in range(48):
        t = i / 47
        a = a0 + 2 * math.pi * turns * t
        r = 3.5 - 1.9 * t
        coil.append(np.array([cc[0] + r * math.cos(a), cc[1] + r * math.sin(a), zb + 1.8 * t]))
    tail = [pc + np.array([0.6, -0.9, 1.7]), pc + np.array([0.1, -0.2, 0.75]), pc + np.array([-0.9, 1.0, 0.45]),
            np.array([3.7, -3.9, G + 1.0]), np.array([3.0, -3.0, rock_top - 0.3])]
    tc = np.array([cc[0], cc[1], zb + 5.6])  # torso centre
    rise = [np.array([cc[0] + 0.1, cc[1] - 0.6, zb + 2.3]), np.array([cc[0], cc[1] - 0.1, zb + 3.4])]
    ctrl = tail + coil[::3] + [coil[-1]] + rise
    path = np.array(spline(ctrl, 4))
    n_tail = len(tail) / len(ctrl)

    def rad(t):
        if t < n_tail:
            return 0.45 + 0.65 * (t / n_tail) ** 0.8
        return 1.15 - 0.15 * (t - n_tail) / (1 - n_tail)

    F = _n((0.95, 0.3, 0))  # the torso faces away from the viewer, to her right
    Rt = np.cross(F, Z)  # her right, toward the viewer

    def vent(p, t):
        out = np.array([p[0] - cc[0], p[1] - cc[1], 0.0])
        out = out / (np.linalg.norm(out) + 1e-9)
        v = _n(-0.75 * Z + 0.65 * out)
        if p[2] < rock_top and np.linalg.norm(p[:2] - cc) > 4.0:  # tail: belly down
            v = _n(-Z + 0.3 * out)
        w = float(np.clip((p[2] - (zb + 1.9)) / 1.2, 0, 1))
        return _n((1 - w) * v + w * F)

    def mask(X, Y, Z_):
        return np.clip((rock(X, Y, Z_) - 0.25) / 0.5, 0, 1) * np.clip((Z_ - (G + 0.3)) / 0.4, 0, 1)

    f.add(_Serpent(path, rad, vent, mask), k=0.3)
    # ---- the woman's torso, turned away, rising from the coils
    M = np.column_stack([Rt, F, Z])

    def L(x, y, z):
        return tc + x * Rt + y * F + z * Z

    f.add(Tube([path[-1], L(0, 0, -1.1)], [1.0, 0.92]), k=0.5)  # waist
    f.add(Ellipsoid(L(0, 0, 0), (1.15, 0.78, 1.55), M), k=0.5)  # slender torso
    f.add(Ellipsoid(L(0, 0.08, 0.45), (1.22, 0.82, 0.95), M), k=0.3)  # ribcage
    for sx in (-1, 1):
        f.add(Sphere(L(sx * 0.48, 0.62, 0.25), 0.4), k=0.25)  # breasts
        f.add(Ellipsoid(L(sx * 0.55, -0.62, 0.75), (0.5, 0.25, 0.45), M), k=0.25)  # shoulder blades
    f.add(Tube([L(-1.12, 0, 1.0), L(0, -0.05, 1.18), L(1.12, 0, 1.0)], [0.42, 0.45, 0.42]), k=0.3)  # shoulders
    f.add(Torus(L(0, 0, -1.25), (0, 0, 1), 1.0, 0.32), k=0.15)  # wet robe slipped down to the waist
    f.add(Displace(Ellipsoid(L(0.3, -0.1, -1.55), (1.5, 1.2, 0.45), M), lambda X, Y, Z_: 0.12 * nz(X * 2, Y * 2, Z_ * 2), 0.15), k=0.2)
    # right arm (toward the viewer) resting on the coil
    sh_r, el_r = L(1.2, 0, 1.0), L(1.6, 0.25, -0.4)
    hd_r = L(1.85, 0.75, -1.9)
    d_h = float(f.sample(hd_r[None])[0])
    if 0.25 < d_h < 3.0:
        hd_r = hd_r - (d_h - 0.25) * Z
    f.add(Tube([sh_r, el_r, hd_r], [0.4, 0.34, 0.3]), k=0.15)
    f.add(Ellipsoid(hd_r + 0.15 * F, (0.32, 0.45, 0.2), M), k=0.12)
    # left arm drawing a comb through a clump of hair over her left shoulder
    sh_l, el_l, hd_l = L(-1.2, 0, 1.0), L(-1.35, 0.95, -0.25), L(-0.7, 1.3, 0.95)
    f.add(Tube([sh_l, el_l, hd_l], [0.4, 0.34, 0.3]), k=0.15)
    f.add(Sphere(hd_l, 0.33), k=0.08)
    comb_c = hd_l + 0.12 * F + 0.38 * Z
    f.add(Box(comb_c, (0.62, config.fdm_pick(0.18, 0.3), 0.3), 0.08, M @ rot_matrix(0, 15, 0)), k=0.03)  # comb
    for j in range(5):  # comb teeth into the hair
        x = -0.45 + 0.225 * j
        f.add(Cone(comb_c + x * Rt - 0.2 * Z, comb_c + x * Rt - 0.62 * Z, rf(0.1), rf(0.1)), k=0.02)
    # ---- the head turned back over her right shoulder to look at the viewer
    hs = 1.15  # head scale (heroic proportions, so the face reads at 28 mm scale)
    hc = L(0.28, -0.05, 2.75)
    D = _n((0.12, -1.0, -0.16))
    HR = _n(np.cross(D, Z))
    HU = np.cross(HR, D)
    MH = np.column_stack([HR, D, HU])

    def Hl(x, y, z):
        return hc + hs * (x * HR + y * D + z * HU)

    def E(c, radii, R):
        return Ellipsoid(c, hs * np.asarray(radii, float), R)

    f.add(Tube([L(0, -0.05, 1.3), Hl(0, -0.15, -0.75)], [0.42, 0.36]), k=0.25)  # neck, twisted
    f.add(E(hc, (0.8, 0.9, 1.04), MH), k=0.2)  # head
    f.add(E(Hl(0, 0.42, -0.5), (0.55, 0.5, 0.52), MH), k=0.25)  # jaw and chin
    f.add(E(Hl(0, 0.68, 0.34), (0.52, 0.2, 0.12), MH), k=0.12)  # brow ridge
    for sx in (-1, 1):
        f.add(E(Hl(sx * 0.34, 0.7, -0.16), (0.2, 0.14, 0.14), MH), k=0.12)  # cheekbones
        f.sub(E(Hl(sx * 0.3, 0.84, 0.13), (0.2, 0.13, 0.1), MH @ rot_matrix(0, sx * 12, 0)), k=0.05)  # almond eye sockets
        f.add(Sphere(Hl(sx * 0.3, 0.67, 0.12), 0.13 * hs), k=0.03)  # eyeballs
    f.add(Cone(Hl(0, 0.9, 0.1), Hl(0, 0.98, -0.16), 0.08, 0.12), k=0.08)  # nose
    mo = Hl(0, 0.82, -0.52)
    f.sub(E(mo, (0.3, 0.24, 0.17), MH), k=0.04)  # open mouth
    f.add(E(Hl(0, 0.8, -0.7), (0.26, 0.12, 0.1), MH), k=0.05)  # lower lip
    # the long forked tongue flicking out and down toward the viewer
    rt = config.fdm_pick(0.3, 0.32)
    tq = spline([Hl(0, 0.6, -0.55), Hl(0.08, 1.15, -0.68), Hl(0.5, 1.45, -0.92), Hl(0.78, 1.5, -1.3)], 4)
    f.add(Tube(tq, np.linspace(0.32, rt, len(tq)).tolist()), k=0.06)
    tip = tq[-1]
    for sx in (-1, 1):  # forked tip flicking forward and up
        f.add(Cone(tip, tip + 0.25 * HR + 0.45 * HU + sx * 0.4 * D, rt, rt), k=0.03)
    # ---- very long wet hair: a crown with a centre parting, then heavy clumps draped over her and the coils
    def crown_tex(X, Y, Z_):
        dx, dy, dz = X - hc[0], Y - hc[1], Z_ - hc[2]
        lx = HR[0] * dx + HR[1] * dy + HR[2] * dz
        ly = D[0] * dx + D[1] * dy + D[2] * dz
        lz = HU[0] * dx + HU[1] * dy + HU[2] * dz
        lon = np.arctan2(lx, ly)
        part = 0.07 * np.exp(-(lx / 0.1) ** 2) * np.clip((lz - 0.5) / 0.3, 0, 1)
        return 0.045 * (0.5 + 0.5 * np.cos(20 * lon)) + part

    f.add(Displace(E(Hl(0, -0.25, 0.06), (0.86, 0.92, 1.0), MH), crown_tex, 0.12), k=0.12)  # wet crown, centre parting
    clumps = []
    face = math.atan2(D[1], D[0])
    for j in range(14):
        th = face + math.radians(82 + 196 * j / 13)
        u = np.array([math.cos(th), math.sin(th), 0.0])
        root = hc + hs * (0.72 * u - 0.3 * Z - 0.1 * D)
        guide = ()
        if j == 3:  # the clump she is combing, through the comb hand
            guide = (comb_c + 0.25 * u - 0.1 * Z,)
        xy = cc + (2.9 + 0.3 * rng.uniform()) * u[:2]
        hit = f.surface_point(np.array([xy[0], xy[1], zb - 0.3]), (0, 0, 1))
        steer = None if hit is None else hit + 0.1 * Z
        clumps.append(_drape(f, root, u, 11.5 + 2.5 * rng.uniform(), rng, guide, steer))
    rs = config.fdm_pick(0.3, 0.32)
    for Q, normals in clumps:
        n = len(Q)
        Nm = np.array(normals)
        Tg = np.gradient(Q, axis=0)
        Tg /= np.linalg.norm(Tg, axis=1, keepdims=True)
        W = np.cross(Tg, Nm)
        W /= np.linalg.norm(W, axis=1, keepdims=True) + 1e-9
        tt = np.linspace(0, 1, n)
        spread = 0.4 * (1 - tt) ** 0.7
        for o in (-1, 0, 1):
            radii = np.maximum((0.35 if o == 0 else 0.31) - 0.05 * np.abs(2 * tt - 0.6), rs)
            Qk = Q + (o * spread)[:, None] * W + (0.05 if o == 0 else 0.0) * Nm
            f.add(Tube(list(Qk), radii.tolist()), k=0.08)
        p, q = Q[-1], Q[-2]
        dr = _n(0.5 * _n(p - q) + np.array([0, 0, -1.0]))
        f.add(Cone(p, p + 0.3 * dr, rs, 0.34), k=0.05)  # swollen water drip at the clump tip
        f.add(Sphere(p + 0.36 * dr, 0.34), k=0.05)
    HEAD_TOP = float(hc[2] + 1.12 * hs - H)
    # ---- a swaddled bundle on the rock beside her
    bb = np.array([-5.8, 4.8, G + 2.1])
    f.add(Ellipsoid(bb, (1.1, 0.75, 0.7), rot_matrix(0, 0, 20)), k=0.1)
    f.add(Sphere(bb + np.array([-0.9, -0.3, 0.2]), 0.5), k=0.08)
    f.add(Torus(bb + np.array([0.1, 0, 0]), (1, 0.3, 0), 0.72, 0.14 if rf(0.14) == 0.14 else 0.18), k=0.02)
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
        big = [p for p in parts if p.volume() > 0.3]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of her head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nure_onna.py",
#  "items": [
#   {"id": "detail:nure_onna", "name": "Nure-onna", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/nure_onna.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["coast", "water"],
#     "features": ["belly scutes", "dripping hair", "long forked tongue", "long wet clumped hair", "scale texture", "serpent body", "shore rock", "woman's head and torso"],
#     "gear": ["bundle", "comb"],
#     "origin": ["japanese"],
#     "pose": ["coiled on a shore rock combing her hair, looking back over her shoulder"],
#     "race": ["nure_onna"],
#     "role": ["shore serpent"]}}
#  ]}
# ///
