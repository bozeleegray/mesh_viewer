"""Giant Poisonous Snake, Medium, 25 mm base: a rattlesnake piled up in two coils on desert sand, its neck drawn back
in an S and its jaws wide open to strike, the rattle raised beside it.

Detail pass:
- Pose: two stacked coils instead of one flat loop round an empty middle, with a taller, cocked neck.
- Skin: larger, overlapping keeled scales with raised diamond blotches down the back, and broad belly plates
  (`_snake_body` measures every voxel in the frame of the spine, so the rows never drift).
- Head: brow horns, heavy cheeks, scaled crown and lips, fangs out and a forked tongue.
- Rattle: seven interlocking rings.
- Base: rippled sand pushed up round the coils, a prickly pear in fruit, layered rocks and a traveller's boot.

`head_ops` is also used by the Amphisbaena.

Engraved with the name and hit points. Conventions: millimetres, Z up, faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, OpList, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.imp import _Limb
from detailed.kobold import catmull
from detailed.undead import Tube, spline

META = {"name": "Giant Poisonous Snake", "diam": 25.0, "size": "M", "height": 17.7, "color": (128, 118, 70)}
TAGS = {"category": "monster", "race": "giant poisonous snake", "creature_type": "beast", "role": "ambusher",
        "weapons": ["bite"], "gear": ["prickly pear", "boot", "rocks"], "armor": "none",
        "features": ["open mouth", "fangs", "forked tongue", "rattle", "scales"], "pose": "coiled"}


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _ss(a, b, x):
    t = np.clip((x - a) / (b - a), 0.0, 1.0)
    return t * t * (3 - 2 * t)


# ------------------------------------------------------------------ head
def head_ops(c, fwd, up, side, gape):
    """Viper head at hinge point c. Returns (body ops, detail ops, info)."""
    rf = config.r_feature
    body, det = [], []
    ga = math.radians(gape * 0.42)           # upper jaw rotation (the skull tilts up a little)
    gb = math.radians(gape * 0.58)           # lower jaw rotation

    def rot(axis, ang, v):
        axis = _n(axis)
        return (v * math.cos(ang) + np.cross(axis, v) * math.sin(ang) + axis * np.dot(axis, v) * (1 - math.cos(ang)))
    uf, uu = rot(side, -ga, fwd), rot(side, -ga, up)     # upper jaw frame (pitched up)
    lf, lu = rot(side, gb, fwd), rot(side, gb, up)       # lower jaw frame (pitched down)
    Ru = np.stack([side, uu, uf], 1)
    Rl = np.stack([side, lu, lf], 1)
    U = lambda q: c + Ru @ np.asarray(q, float)          # (side, up, fwd) in the upper-jaw frame
    Lw = lambda q: c + Rl @ np.asarray(q, float)

    # upper head: one lofted section from the occiput to the snout tip, so the venom-gland cheeks, the
    # temples and the tapering snout are a single smooth spade (wide, flat-topped, broadest behind the eyes)
    # rather than a cranium with two ball cheeks stuck on
    a_h, b_h = U((0, 0.2, -1.0)), U((0, 0.18, 3.55))
    body.append(("add", _Limb(a_h, b_h, uu, [(0.0, 1.05, 0.62, -0.08), (0.16, 1.62, 0.74, -0.12),
                                               (0.32, 1.52, 0.68, -0.06), (0.55, 1.12, 0.56, 0.0),
                                               (0.8, 0.78, 0.46, 0.02), (1.0, 0.5, 0.36, 0.0)]), 0.0))
    body.append(("sub", Ellipsoid(U((0, 1.05, 1.0)), (0.75, 0.32, 1.9), Ru), 0.35))       # flat crown between the brows
    # palate: flatten the underside of the upper jaw
    body.append(("sub", Ellipsoid(U((0, -1.1, 2.0)), (0.85, 0.75, 2.2), Ru), 0.2))
    # lower jaw: two slender rami meeting at a narrow chin, with a thin skin floor
    for sx in (-1, 1):
        body.append(("add", _Limb(Lw((sx * 1.22, -0.25, -0.35)), Lw((sx * 0.16, -0.34, 3.0)), lu,
                                  [(0.0, 0.42, 0.36, 0.0), (0.5, 0.33, 0.3, 0.0), (1.0, 0.27, 0.27, 0.0)]), 0.15))
    body.append(("add", Ellipsoid(Lw((0, -0.34, 3.0)), (0.36, 0.27, 0.3), Rl), 0.15))    # chin
    body.append(("add", Ellipsoid(Lw((0, -0.5, 1.2)), (0.82, 0.2, 1.45), Rl), 0.25))     # floor of the mouth
    body.append(("add", Ellipsoid(Lw((0, -0.2, -0.6)), (1.25, 0.66, 1.0), Rl), 0.5))     # throat behind the hinge
    # jaw hinge (quadrate) bulge joining both jaws at the back of the head
    for sx in (-1, 1):
        body.append(("add", Ellipsoid(c + side * sx * 1.3 - fwd * 0.3, (0.42, 0.5, 0.55), np.stack([side, up, fwd], 1)), 0.4))
    # mouth cavity: keep the inside of the jaws open at the corners
    body.append(("sub", Ellipsoid(c + fwd * 0.9 + up * (-0.15), (0.7, 0.45, 0.9), np.stack([side, up, fwd], 1)), 0.25))

    # fangs: hinged forward from the front of the upper jaw, curving back into the mouth
    fangs = []
    for sx in (-1, 1):
        root = U((sx * 0.42, -0.36, 2.85))
        # erected for the strike: swung forward to stand nearly square to the palate, curving gently back
        # (about a quarter of the head length; a long fang reads as a tusk at this scale)
        pts = catmull([root, root - uu * 0.45 + uf * 0.14, root - uu * 0.85 + uf * 0.06, root - uu * 1.1 - uf * 0.1], 4)
        r0f = config.fdm_pick(0.36, 0.52)
        rs = r0f + (config.fdm_pick(0.13, 0.5) - r0f) * np.linspace(0, 1, len(pts)) ** 1.6   # needle tip on resin
        for i in range(len(pts) - 1):
            det.append(("add", Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), 0.12 if i == 0 else 0.03))
        det.append(("add", Ellipsoid(root + uu * 0.1, (0.36, 0.24, 0.4), Ru), 0.12))    # fang sheath
        fangs.append(pts)
    # forked tongue sheath and glottis on the floor of the mouth
    det.append(("add", Ellipsoid(Lw((0, -0.15, 1.9)), (0.32, 0.22, 0.95), Rl), 0.15))
    det.append(("add", Ellipsoid(Lw((0, -0.12, 0.6)), (0.28, 0.25, 0.35), Rl), 0.12))

    # supraocular plates, eyes, slit pupils, heat pits, nostrils
    for sx in (-1, 1):
        det.append(("add", Ellipsoid(U((sx * 0.8, 0.7, 1.25)), (0.46, 0.2, 0.72), Ru @ rot_matrix(0, 0, -sx * 12)), 0.15))
        eye = U((sx * 1.02, 0.42, 1.28))
        if not config.FDM:
            det.append(("sub", Sphere(eye, 0.44), 0.08))
        det.append(("add", Sphere(eye, config.fdm_pick(0.44, 0.46)), 0.05))
        if not config.FDM:
            n_out = _n(eye - U((0, 0.3, 1.28)))
            p = eye + n_out * 0.38
            det.append(("sub", Cone(p + uu * 0.24, p - uu * 0.24, 0.055), 0.02))       # vertical slit pupil
            det.append(("sub", Sphere(U((sx * 0.86, 0.18, 2.35)), 0.2), 0.05))          # heat pit (loreal)
            det.append(("sub", Sphere(U((sx * 0.5, 0.42, 3.45)), 0.13), 0.04))          # nostril
        # canthal ridge from the brow to the snout tip
        det.append(("add", Cone(U((sx * 0.7, 0.58, 1.9)), U((sx * 0.4, 0.42, 3.4)), config.fdm_pick(0.14, 0.45), config.fdm_pick(0.12, 0.42)), 0.12))
    info = {"fangs": fangs, "Ru": Ru, "Rl": Rl, "U": U, "L": Lw, "uu": uu, "uf": uf, "lu": lu, "lf": lf}
    return body, det, info


# ------------------------------------------------------------------ the Giant Poisonous Snake itself
FIG_TOP = None
CX, CY = 1.0, 1.3  # centre of the coils


def _limb(pts, rs, n=5):
    Q = np.array(spline([np.asarray(p, float) for p in pts], n))
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


class _Coils:
    """Centre line, frames and radius of the whole snake: tail up on the left, one turn on the ground, a second
    piled on it, then the neck drawn back in an S."""

    def __init__(self, H):
        pts = [((8.9, -4.8, 7.4), (1, 0, 0)), ((9.3, -4.2, 5.6), (1, 0, 0)), ((9.0, -3.0, 3.6), (0.9, 0, 0.4)), ((8.2, -0.9, 2.1), (0.4, 0, 1))]
        for a in np.arange(18, 800, 24.0):
            q = _ss(300, 400, a)  # climbs onto the first turn
            r = 6.7 - 2.7 * q - 0.5 * _ss(620, 790, a)
            z = 1.6 + 2.55 * q + 0.9 * _ss(690, 800, a)
            t = math.radians(a)
            pts.append(((CX + r * math.cos(t), CY + r * math.sin(t), z), (0.35 * math.cos(t), 0.35 * math.sin(t), 1)))
        pts += [((CX - 1.6, CY + 2.9, 7.4), (0, 0.9, 0.4)), ((CX - 1.5, CY + 2.5, 9.6), (0, 1, 0)), ((CX + 0.2, CY + 2.9, 12.0), (0, 1, 0.1)),
                ((CX + 0.3, CY + 1.9, 14.3), (0, 0.8, 0.7)), ((CX - 0.5, CY - 0.4, 15.4), (0, 0.2, 1)), ((CX - 1.0, CY - 2.4, 15.4), (0, 0, 1))]
        P = np.array(spline([np.array(p) + (0, 0, H) for p, _u in pts], 16))
        k = np.linspace(0, len(pts) - 1, len(P))
        s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
        self.L = L = s[-1]
        self.s = np.arange(0, L, 0.1)
        self.P = np.stack([np.interp(self.s, s, P[:, i]) for i in range(3)], 1)
        T = np.gradient(self.P, axis=0)
        self.T = T / np.linalg.norm(T, axis=1, keepdims=True)
        U = np.stack([np.interp(self.s, s, np.interp(k, np.arange(len(pts)), [u[i] for _p, u in pts])) for i in range(3)], 1)
        U -= self.T * np.einsum("ij,ij->i", U, self.T)[:, None]
        self.U = U / np.linalg.norm(U, axis=1, keepdims=True)
        self.S = np.cross(self.T, self.U)

    def r(self, s):
        """Radius: slim tail, heavy body, slender neck that widens into the head."""
        L = self.L
        return 0.62 + 1.06 * _ss(0, 24, s) - 0.62 * _ss(L - 24, L - 5, s) + 0.12 * _ss(L - 3, L, s)


def _snake_body(f, sp, seed):
    """Trunk and scales in one step: each voxel near the spine is measured in the spine's own frame."""
    tree = cKDTree(sp.P)
    q = 8
    cs = [f.lo[i] + f.h * (np.arange(0, f.n[i], q) + q / 2) for i in range(3)]
    G = np.stack(np.meshgrid(*cs, indexing="ij"), -1)
    near = tree.query(G.reshape(-1, 3), distance_upper_bound=2.6 + f.h * q)[0].reshape(G.shape[:3]) < 1e6
    idx = np.nonzero(np.repeat(np.repeat(np.repeat(near, q, 0), q, 1), q, 2)[:f.n[0], :f.n[1], :f.n[2]])
    X = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    _, j = tree.query(X)
    v = X - sp.P[j]
    along = np.einsum("ij,ij->i", v, sp.T[j])
    s = sp.s[j] + along
    a, b = np.einsum("ij,ij->i", v, sp.S[j]), np.einsum("ij,ij->i", v, sp.U[j])
    phi = np.arctan2(a, b)
    r = sp.r(s)
    # section: a little wider than tall, with a low ridge along the back
    d = np.sqrt((a / 1.05) ** 2 + (b / 0.97) ** 2) - r - 0.07 * np.exp(-(phi / 0.3) ** 2)
    band = np.abs(d) < 0.6
    s_, ph_, r_ = s[band], phi[band], r[band]
    # dorsal scales: keeled diamonds on an offset lattice, their free edges towards the tail
    ps = config.fdm_pick(1.02, 1.3)
    na = config.fdm_pick(13, 10)
    u, w = s_ / ps, ph_ / (2 * np.pi) * na
    best, second = np.full(len(u), 9.0), np.full(len(u), 9.0)
    lip, keel, cr, cc = (np.zeros(len(u)) for _ in range(4))
    r0 = np.floor(u)
    for dr in (-1, 0, 1, 2):
        row = r0 + dr
        off = 0.5 * (row % 2)
        col = np.round(w - off)
        for dc in (-1, 0, 1):
            du, dv = u - row - 0.5, w - (col + dc + off)
            e = np.abs(du) * 0.96 + np.abs(dv)
            m = e < best
            second = np.where(m, best, np.minimum(second, e))
            lip, keel = np.where(m, -du, lip), np.where(m, np.abs(dv), keel)
            cr, cc = np.where(m, row, cr), np.where(m, col + dc + off, cc)
            best = np.where(m, e, best)
    gap = np.clip((second - best) / 0.4, 0, 1)
    amp = 0.115 * np.clip(r_ / 1.3, 0.55, 1.0)
    dorsal = amp * (0.5 - gap ** 0.6) - 0.08 * np.clip(r_ / 1.5, 0.4, 1.0) * lip - 0.055 * np.clip(1 - keel / 0.17, 0, 1) * gap
    # raised diamond blotches down the back, scale by scale (so they follow the scale edges)
    sc, pc = (cr + 0.5) * ps, cc / na * 2 * np.pi
    blotch = np.abs(((sc / (ps * 6)) % 1.0) - 0.5) * 2 + np.abs((pc + np.pi) % (2 * np.pi) - np.pi) / 1.25
    dorsal -= 0.10 * (blotch < 0.95) * gap ** 0.5
    ph2 = (s_ / config.fdm_pick(0.85, 1.1)) % 1.0  # belly scutes
    scute = 0.13 * (0.5 - ph2) * -1 + 0.04
    scute = np.where(ph2 < 0.12, scute + 0.13 * (0.12 - ph2) / 0.12, scute)
    wb = _ss(2.05, 2.25, np.abs(ph_))
    fade = _ss(0.6, 2.0, s_) * (1 - _ss(sp.L - 1.4, sp.L - 0.3, s_))
    d[band] += (dorsal * (1 - wb) + scute * wb) * fade
    cap = np.where(j == 0, -along, np.where(j == len(sp.P) - 1, along - 0.0, -9.0))
    d = np.maximum(d, cap)
    f.d[idx] = np.minimum(f.d[idx], d * 0.92).astype(np.float32)


class _Scaled(Func):
    """A primitive enlarged by g about the point c."""

    def __init__(self, prim, c, g):
        lo, hi = prim.bbox()
        super().__init__(lambda X, Y, Z: prim(c[0] + (X - c[0]) / g, c[1] + (Y - c[1]) / g, c[2] + (Z - c[2]) / g) * g,
                         c + (lo - c) * g, c + (hi - c) * g)


HEAD = 1.27  # the head, enlarged from `head_ops`


def _snake_head(f, sp, gape, seed):
    end = sp.P[-1]
    fwd = _n(np.array([-0.16, -1.0, -0.16]))
    up = _n(np.array([0, 0, 1.0]) - fwd[2] * fwd)
    side = np.cross(up, fwd)
    c = end + fwd * 1.15
    fine = Noise3(0.5, seed + 2)
    hb, hd, info = head_ops(c, fwd, up, side, gape)
    f.apply_ops([("add", Sphere(end + fwd * 0.2, 1.15), 0.35)]
                + [(o, Displace(_Scaled(p, c, HEAD), lambda X, Y, Z: 0.04 * fine(X, Y, Z), 0.05) if o == "add" else _Scaled(p, c, HEAD),
                    max(k, 0.45) if i == 0 else k * HEAD) for i, (o, p, k) in enumerate(hb)])
    f.apply_ops([(o, _Scaled(p, c, HEAD), k * HEAD) for o, p, k in hd])
    uu, Ru = info["uu"], info["Ru"]
    Uq = lambda q: c + (info["U"](q) - c) * HEAD  # noqa: E731
    Lw = lambda q: c + (info["L"](q) - c) * HEAD  # noqa: E731
    ops = OpList()
    for sx in (-1, 1):  # brow horns, heavy cheeks
        ops.add(_limb([Uq((sx * 0.75, 0.62, 0.7)), Uq((sx * 0.98, 0.82, 1.3)), Uq((sx * 0.92, 0.72, 1.95))], [0.2, 0.3, 0.2]), 0.08)
        ops.add(Ellipsoid(Uq((sx * 1.18, -0.02, 0.0)), (0.62, 0.62, 1.05), Ru), 0.35)
    for j, b in enumerate(np.linspace(-1.2, 2.4, 9)):  # crown and temple scales
        n = 7 if j < 5 else 3
        for a in np.linspace(-1, 1, n) * (1.25 if j < 5 else 0.42) + (0.12 if j % 2 else 0):
            q = f.surface_point(Uq((a * 0.6, 0.0, b)), _n(uu + side * a * 0.55), 2.5)
            if q is not None:
                ops.add(Ellipsoid(q - uu * 0.05, config.fdm_pick(1.0, 1.4) * np.array([0.21, 0.15, 0.27]), Ru), 0.05)
    for sx in (-1, 1):  # lip scales
        for zz in np.linspace(0.2, 3.0, 7):
            q = f.surface_point(Uq((0, -0.12, zz)), side * sx, 2.5)
            if q is not None:
                ops.add(Ellipsoid(q - side * sx * 0.06, (0.13, 0.2, 0.23), Ru), 0.05)
    rt = config.fdm_pick(0.3, 0.54)  # tongue
    lf, lu = info["lf"], info["lu"]
    a, m = Lw((0, -0.05, 1.6)), Lw((0, 0.3, 4.0))
    ops.add(_limb([a, (a + m) / 2 + lu * 0.18, m], [rt * 1.25, rt * 1.1, rt]), 0.08)
    for sx in (-1, 1):
        ops.add(_limb([m, m + lf * 0.7 + side * sx * 0.2 + lu * 0.2, m + lf * 1.35 + side * sx * 0.62 + lu * 0.65], [rt, rt, rt * 0.9], 3), 0.05)
    f.apply_ops(ops.ops)


def _rattle_up(f, sp):
    """Rattle: seven interlocking rings, each with a waist and a flattened, lobed section, shrinking to a button."""
    ax, up = -sp.T[0], sp.U[0]
    side = np.cross(up, ax)
    R = np.stack([side, up, ax], 1)
    ops = OpList()
    p = sp.P[0] - ax * 0.35
    for i in range(7):
        w = 1.12 * (1 - 0.075 * i)
        ops.add(Ellipsoid(p + ax * 0.42, (w * 0.98, w * 0.66, 0.44), R), 0.1 if i else 0.25)
        ops.add(Cone(p, p + ax * 0.9, w * 0.56), 0.05)
        if not config.FDM:
            for sg in (-1, 1):
                ops.sub(Ellipsoid(p + ax * 0.42 + up * sg * w * 0.7, (0.1, 0.13, 0.5), R), 0.06)
        p = p + ax * 0.74
    ops.add(Ellipsoid(p + ax * 0.2, (0.5, 0.42, 0.42), R), 0.12)
    f.apply_ops(ops.ops)


def _desert(H, R_top, seed):
    nz, fine = Noise3(3.0, seed + 5), Noise3(0.5, seed + 6)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        n = nz(X, Y, Z * 0)
        ph = 3.0 * (0.8 * X + 0.6 * Y + 1.5 * n)
        h = 0.5 + 0.2 * n + 0.09 * np.sin(ph + 0.4 * np.sin(ph)) + 0.02 * fine(X, Y, Z * 0)
        # the sand is pushed up round the coils
        rr = np.sqrt((X - CX) ** 2 + (Y - CY) ** 2)
        h = h + 0.35 * np.exp(-((rr - 8.5) / 0.7) ** 2)
        return (Z - H - h * np.clip((R_top - 0.25 - np.sqrt(X * X + Y * Y)) / 1.1, 0, 1) ** 0.6) * 0.75
    return Func(fn, (-R_top, -R_top, H - 0.5), (R_top, R_top, H + 1.6))


def _cactus(ops, det, c, rng):
    """Prickly pear: flat pads budding off one another, spine tufts in rows, fruit along the top edge."""
    pads = [((0, 0, 1.5), 0, 0, 1.55, 1.9), ((-1.15, 0.15, 3.9), 34, 10, 1.15, 1.45), ((1.0, -0.15, 4.2), -24, -8, 1.25, 1.55), ((1.35, -0.4, 6.5), 10, -12, 0.85, 1.1)]
    th = config.fdm_pick(0.5, 0.66)
    for i, (q, roll, pit, w, h) in enumerate(pads):
        M = rot_matrix(0, 0, 38) @ rot_matrix(pit, roll * -1, 0)
        o = c + rot_matrix(0, 0, 38) @ np.array(q)
        ops.add(Ellipsoid(o, (w, th, h), M), 0.18)
        for x in np.arange(-0.8, 0.9, config.fdm_pick(0.4, 0.8)):
            for k, z in enumerate(np.arange(-0.75, 0.9, config.fdm_pick(0.35, 0.75))):
                xx = x + (0.2 if k % 2 else 0)
                g = 1 - xx * xx - z * z
                if g < 0.12:
                    continue
                for sg in (-1, 1):
                    det.add(Sphere(o + M @ np.array([xx * w, sg * (th * math.sqrt(g) + 0.02), z * h]), config.fdm_pick(0.14, 0.42)), 0.04)
        if i:
            for x in (-0.5, 0.05, 0.55):
                z = math.sqrt(1 - x * x)
                b = o + M @ np.array([x * w, 0, z * h])
                det.add(Ellipsoid(b + M @ np.array([x * 0.3, 0, 0.18]), config.fdm_pick(1.0, 1.35) * np.array([0.32, 0.32, 0.44]), M), 0.06)


def _boot(ops, c, yaw):
    """A traveller's boot, lying on its side, with a turned-down cuff, a strap and a heel."""
    M = rot_matrix(0, 0, yaw) @ rot_matrix(0, 72, 0)
    W = lambda x, y, z: c + M @ np.array([x, y, z], float)  # noqa: E731
    ops.add(_limb([W(0, 0, 3.6), W(0, 0.05, 1.9), W(0, 0.0, 0.5)], [1.0, 0.86, 0.84]), 0.0)
    ops.add(Ellipsoid(W(0, -1.0, 0.05), (0.8, 1.35, 0.62), M), 0.35)
    ops.add(Ellipsoid(W(0, -1.85, -0.05), (0.78, 0.8, 0.5), M), 0.2)
    ops.add(Box(W(0, -1.0, -0.6), np.array([0.8, 1.75, 0.2]), 0.18, M), 0.04)  # sole
    ops.add(Box(W(0, 0.45, -0.85), np.array([0.68, 0.45, 0.36]), 0.12, M), 0.04)  # heel
    ops.add(Torus(W(0, 0, 3.5), M[:, 2], 0.92, 0.32), 0.08)  # cuff
    ops.sub(Cone(W(0, 0, 3.0), W(0, 0, 5.0), 0.55, 0.62), 0.05)
    ops.add(Torus(W(0, 0.0, 1.2), M @ _n((0, 0.35, 1.0)), 0.84, config.fdm_pick(0.18, 0.4)), 0.04)  # strap
    ops.add(Box(W(0.85, -0.1, 1.2), np.array([0.2, 0.32, 0.32]), 0.08, M), 0.03)  # buckle
    for z in (2.0, 2.5):  # creases
        ops.sub(Torus(W(0, 0, z), M @ _n((0.15, 0.3, 1.0)), 1.0, 0.13), 0.1)


def build(seed=47):
    global FIG_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 19.5), config.vox(0.094))
    sp = _Coils(H)
    _snake_body(f, sp, seed)
    _rattle_up(f, sp)
    _snake_head(f, sp, 78.0, seed)
    rng = np.random.default_rng(seed)
    ops, det = OpList(), OpList()
    ops.add(_desert(H, R_top, seed), 0.06)
    rough, fine = Noise3(1.5, seed + 1), Noise3(0.45, seed + 2)
    strata = lambda X, Y, Z: 0.22 * rough(X, Y, Z) + 0.1 * np.sin(5.5 * Z + 1.5 * rough(X, Y, Z)) + 0.04 * fine(X, Y, Z)  # noqa: E731
    for x, y, e, a in ((-7.8, 4.2, (1.6, 1.3, 1.5), (12, -8, 60)), (-6.0, 7.2, (1.4, 1.0, 0.9), (-8, 10, 45)), (7.0, 7.3, (1.2, 0.8, 0.9), (6, 14, -45))):
        ops.add(Displace(Box((x, y, H + 0.7), np.array(e), 0.3, rot_matrix(*a)), strata, 0.4), 0.08)
    _cactus(ops, det, np.array([-7.9, -3.4, H + 0.1]), rng)
    _boot(ops, np.array([1.8, -8.9, H + 1.25]), 78)
    for x, y, q in ((-4.6, -8.3, 0.7), (-3.4, -9.3, 0.45), (7.0, -7.0, 0.6), (-9.8, 0.6, 0.5)):
        ops.add(Ellipsoid((x, y, H + 0.55), (q * 1.25, q, q * 0.8), rot_matrix(0, 0, x * 25)), 0.06)
    f.apply_ops(ops.ops + det.ops)
    f.d -= config.fdm_pick(0.04, 0.07)  # grow thin edges over the minimum feature
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.5) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.where(Z < H + 1.0, np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2)), f.d).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    out = base + f.to_manifold()
    FIG_TOP = out.bounding_box()[5] - H
    return out


def measure_height(m):
    return FIG_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_snake.py",
#  "items": [
#   {"id": "detail:giant_snake", "name": "Giant Poisonous Snake", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.7, "preview": "dnd-minis/previews/detail/giant_snake.jpg", "hp": 11, "armor_class": 14, "challenge": 0.25, "stat_block": "Giant Poisonous Snake (SRD 5.1)", "engraved": "HP 11",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["caves", "desert", "forest", "grassland", "hills", "jungle", "mountain", "ruins", "sewer", "swamp", "tomb", "underdark", "urban", "water"],
#     "features": ["fangs", "forked tongue", "open mouth", "rattle", "scales"],
#     "gear": ["boot", "prickly pear", "rocks"],
#     "pose": ["coiled"],
#     "race": ["giant poisonous snake"],
#     "role": ["ambusher"],
#     "weapons": ["bite"]}}
#  ]}
# ///
