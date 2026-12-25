"""Bone Naga, Large, 50 mm base (#1107): the skeleton of a great naga, raised to go on guarding a serpent
temple that has long since fallen in, rearing over its last intruder with its jaws gaping.

Body: one chain of 83 vertebrae along a resampled spline (`body_path`): the tail tip, one and a half
turns of coil lying on the floor, and a reared S-curve neck. Each vertebra has a waisted body, wing-like
transverse processes and a raked neural spine, and carries a pair of ribs (`rib_curve`): half-hoops that
come round to the floor on the coil, so the ribs stand on their tips, close to a narrow basket on the reared
part and open out flat behind the head into a skeletal cobra's hood, webbed with dried, torn skin. More
scraps of hide hang between a few ribs of the coil. A seamless core runs through the whole column, so the
skeleton is one body.

Skull (`skull`): a long-snouted serpent skull with hooded brow ridges running back into a crown of spurs,
deep orbits with a point of light in each, nostrils, cheek arches, long hinged jaws dropped wide open,
hooked fangs and rows of small back-curved teeth. A corroded collar with a broken chain hangs on the neck: the
binding that made the naga a servant.

Base (flagstone): inside the coil, the relic it guards: an urn with a serpent on the lid, on a stepped round dais
with a skull and burnt-down candles. Outside it, a broken stele carved with a coiled serpent, two more candle
stubs and the skull of the last intruder.

No SRD stat block; size and type (Large undead) from the published monster listings, see the README entry.

Conventions: millimetres, Z up, the naga faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from manifold3d import Manifold, OpType

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Local, Noise3, Prim, Sphere, field_from_ops, rot_matrix
from detailed.canine import FlatCone, _basis, _n, _tip
from detailed.folk import Torus
from detailed.membrane import Slab
from detailed.parts import skull_ops as human_skull_ops
from detailed.undead import Tube, rf, spline, tube_chunks

META = {"name": "Bone Naga", "diam": 50.0, "size": "L", "height": 38.0, "color": (206, 196, 168)}
TAGS = {"category": "monster", "race": "naga", "creature_type": "undead", "role": "guardian",
        "weapons": ["bite", "spells"], "gear": ["binding collar", "chain", "stele", "candles"], "armor": "none",
        "features": ["bones", "serpent body", "ribs", "skeletal hood", "fangs", "coils"], "pose": "rearing from its coils, jaws open"}
HEAD_TOP = None
UP = np.array([0.0, 0.0, 1.0])


class Cylinder(Prim):
    """Upright drum: centre c, radius r, half height e, edges rounded by rr."""

    def __init__(self, c, r, e, rr=0.2):
        self.c, self.r, self.e, self.rr = np.asarray(c, float), float(r), float(e), float(rr)

    def bbox(self):
        b = np.array([self.r, self.r, self.e])
        return self.c - b, self.c + b

    def __call__(self, X, Y, Z):
        q0 = np.sqrt((X - self.c[0]) ** 2 + (Y - self.c[1]) ** 2) - self.r + self.rr
        q1 = np.abs(Z - self.c[2]) - self.e + self.rr
        return np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - self.rr


def _ss(x):
    x = min(1.0, max(0.0, x))
    return x * x * (3 - 2 * x)


# ------------------------------------------------------------------ the column
def body_path():
    """Control points of the column from the tail tip to the base of the skull (z above the base top) and the
    index where the reared part starts."""
    pts = []
    turns, a0 = 1.52, math.radians(-128)
    for t in np.linspace(0, 1, 34):
        a = a0 + 2 * math.pi * turns * t
        r = 19.6 - 9.6 * t ** 1.25 + 0.5 * math.sin(2.3 * a)
        pts.append((r * math.cos(a), r * math.sin(a), None))
    n_coil = len(pts)
    pts += [(0.6, 9.6, 9.5), (-2.4, 9.8, 14.0), (-3.0, 8.4, 19.5), (-1.8, 5.6, 25.0), (-0.3, 2.8, 30.0), (0.5, -0.4, 33.6), (0.4, -4.4, 34.8)]
    return pts, n_coil


class Column:
    """The spine resampled at a fixed step: position, tangent (toward the head), dorsal and left vectors, and the
    rib-cage half width and depth at arc length s."""

    def __init__(self, H, step=0.4):
        ctrl, nc = body_path()
        # coil heights follow the rib depth, so find them from the arc length first
        flat = [np.array([x, y, 0.0 if z is None else z]) for x, y, z in ctrl]
        L = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(flat, axis=0), axis=1))]
        self.total0 = L[-1]
        self.u_rear = L[nc - 1] / L[-1]
        pts = []
        for p, s in zip(flat, L):
            u = s / L[-1]
            z = p[2]
            if u <= self.u_rear:
                w, d = self.size(u)
                z = 1.72 * d + 0.25 + 1.1 * _ss((u / self.u_rear - 0.9) / 0.1)
            pts.append(np.array([p[0], p[1], H + z]))
        Q = np.array(spline(pts, 14))
        ln = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))]
        self.L = float(ln[-1])
        self.s = np.linspace(0, self.L, int(self.L / step) + 1)
        self.p = np.stack([np.interp(self.s, ln, Q[:, k]) for k in range(3)], 1)
        T = np.gradient(self.p, axis=0)
        self.t = T / np.linalg.norm(T, axis=1, keepdims=True)
        # dorsal side: up on the coil, swinging to the back of the neck as the column rears
        D = []
        for i, (t, s) in enumerate(zip(self.t, self.s)):
            w = _ss((s / self.L - self.u_rear + 0.02) / 0.1)
            hint = UP * (1 - w) + np.array([0.0, 0.75, 0.55]) * w
            D.append(_n(hint - t * (hint @ t)))
        D = np.array(D)
        for _ in range(6):  # smooth the frame, so the ribs do not jump from one vertebra to the next
            D[1:-1] = (D[:-2] + 2 * D[1:-1] + D[2:]) / 4
        D -= self.t * np.sum(D * self.t, 1, keepdims=True)
        self.d = D / np.linalg.norm(D, axis=1, keepdims=True)
        self.x = np.cross(self.d, self.t)  # with t toward the head and d up: the naga's left or right

    def size(self, u):
        """Rib half width and depth (centre of the hoop to the spine) at fraction u of the length."""
        ur = self.u_rear
        if u <= ur:
            g = _ss(u / ur / 0.72)
            return 0.75 + 2.35 * g, 0.62 + 1.6 * g
        q = (u - ur) / (1 - ur)
        w = np.interp(q, [0, 0.25, 0.5, 0.68, 0.84, 1.0], [3.1, 2.6, 2.7, 5.2, 5.0, 2.2])  # the hood
        d = np.interp(q, [0, 0.25, 0.5, 0.68, 0.84, 1.0], [2.2, 2.0, 1.8, 1.1, 0.9, 0.9])
        return float(w), float(d)

    def at(self, s):
        i = int(np.clip(round(s / self.L * (len(self.s) - 1)), 0, len(self.s) - 1))
        return self.p[i], self.t[i], self.d[i], self.x[i]

    def body_r(self, u):
        """Radius of the vertebral bodies."""
        return float(np.interp(u, [0, 0.12, 0.5, 0.75, 1.0], [0.42, 0.62, 1.02, 1.0, 0.82]))


def rib_curve(col, s, sx, n=9):
    """Centre line of one rib: a half-hoop from the vertebra out and round to the belly, raked toward the tail."""
    u = s / col.L
    p, t, d, x = col.at(s)
    w, dep = col.size(u)
    q = (u - col.u_rear) / (1 - col.u_rear)
    hood = _ss((q - 0.52) / 0.12) * _ss((1.0 - q) / 0.12) if q > 0 else 0.0
    end = math.radians((139 if q < 0 else 146) * (1 - hood) + 92 * hood)
    rake = 0.9 + 0.5 * hood
    pts = []
    for th in np.linspace(0.12, end, n):
        lat, down = w * math.sin(th), dep * (1 - math.cos(th))
        down -= hood * 0.9 * math.sin(th * 0.5)  # the hood ribs lift a little before they droop
        pts.append(p + x * sx * lat - d * down - t * rake * (th / end) ** 1.3)
    return pts, hood


# ------------------------------------------------------------------ skull
def skull(c, M, s):
    """Serpent skull at c in the frame M (local -Y forward, Z up), scale s. Returns (ops, cuts, late ops)."""
    L = Local(c, M, s)
    m = lambda r: rf(r) / s  # noqa: E731  (radius floor in local units)
    gape = math.radians(34)
    ca, sa = math.cos(gape), math.sin(gape)
    ops, cut, late = [], [], []
    A = lambda p, k: ops.append(("add", p, k))  # noqa: E731
    A(L.ell((0, 1.7, 0.35), (1.75, 1.95, 1.3)), 0.0)  # braincase
    A(L.ell((0, -0.4, 0.5), (1.5, 1.9, 0.85)), 0.5)  # frontal shield between the orbits
    A(L.ell((0, -3.0, 0.1), (1.15, 2.1, 0.72)), 0.5)  # snout
    A(L.ell((0, -4.55, -0.05), (0.95, 0.75, 0.62)), 0.35)  # rostral tip
    A(L.cone((0, -4.2, 0.55), (0, 2.6, 1.55), m(0.24), m(0.36)), 0.3)  # crest along the top
    for sx in (-1, 1):
        A(L.cone((sx * 0.95, -2.7, 0.55), (sx * 1.75, -0.1, 1.05), m(0.36), m(0.5)), 0.25)  # hooded brow
        A(L.cone((sx * 1.75, -0.1, 1.05), (sx * 1.75, 1.7, 1.15), m(0.5), m(0.42)), 0.25)
        for (b, e, r) in (((1.65, 1.5, 1.2), (2.35, 4.4, 2.5), 0.5), ((0.85, 2.6, 1.35), (1.15, 5.2, 2.6), 0.46),
                          ((1.75, 2.2, 0.3), (2.7, 4.4, 0.75), 0.44)):  # crown of backswept spurs
            b, e = np.array(b) * (sx, 1, 1), np.array(e) * (sx, 1, 1)
            mid = (b + e) / 2 + np.array([0, 0.1, -0.28])
            Q = [(1 - t) ** 2 * b + 2 * (1 - t) * t * mid + t * t * e for t in np.linspace(0, 1, 8)]
            tip = _tip(0.12) / s if not config.FDM else m(0.3)
            A(Tube([L.p(q) for q in Q], [s * (m(r) + (tip - m(r)) * (i / 7) ** 1.4) for i in range(8)]), 0.15)
        # maxilla: the tooth-bearing edge of the snout, and the cheek arch back to the jaw joint
        A(L.cone((sx * 0.8, -4.3, -0.45), (sx * 1.35, -1.2, -0.5), m(0.34), m(0.4)), 0.2)
        A(L.cone((sx * 1.35, -1.2, -0.5), (sx * 1.95, 1.7, -0.75), m(0.38), m(0.36)), 0.15)
        A(L.cone((sx * 1.6, 1.5, 0.5), (sx * 2.05, 2.7, -1.35), m(0.46), m(0.46)), 0.2)  # quadrate
        A(L.cone((sx * 1.95, 1.7, -0.75), (sx * 2.05, 2.7, -1.35), m(0.36), m(0.44)), 0.15)
        cut.append(("sub", L.ell((sx * 1.55, -0.85, 0.3), (0.78, 0.95, 0.66)), 0.12))  # orbit
        cut.append(("sub", L.ell((sx * 1.95, 1.0, 0.0), (0.4, 0.75, 0.42)), 0.15))  # temporal opening
        cut.append(("sub", L.ell((sx * 0.72, -4.45, 0.35), (0.26, 0.42, 0.24)), 0.08))  # nostril
        late.append(("add", L.sphere((sx * 0.92, -0.9, 0.3), m(0.4)), 0.05))  # the light in the orbit
    # lower jaw, hinged at the quadrates and dropped open
    hinge = np.array([0.0, 2.75, -1.5])
    Rj = np.array([[1, 0, 0], [0, ca, -sa], [0, sa, ca]])
    J = lambda q: tuple(hinge + Rj @ (np.asarray(q, float) - hinge))  # noqa: E731
    for sx in (-1, 1):
        Q = [J(q) for q in ((sx * 2.05, 2.9, -1.45), (sx * 1.9, 1.0, -1.75), (sx * 1.45, -1.6, -1.6), (sx * 0.5, -4.1, -1.4))]
        Qs = spline([L.p(q) for q in Q], 6)
        A(Tube(Qs, [s * m(r) for r in np.interp(np.linspace(0, 1, len(Qs)), [0, 0.3, 0.7, 1], [0.44, 0.56, 0.46, 0.42])]), 0.15)
        A(L.cone(J((sx * 1.92, 1.2, -1.6)), J((sx * 1.75, 0.5, -0.85)), m(0.38), m(0.28)), 0.15)  # coronoid process
    A(L.ell(J((0, -4.15, -1.4)), (0.72, 0.45, 0.42), Rj), 0.2)  # chin
    # teeth: a pair of long hooked fangs above, a shorter pair below, small back-curved ones along both jaws
    tip = 0.08 if not config.FDM else config.r_feature(0.0)

    def fang(b, drop, back, r):
        b = np.asarray(b, float)
        Q = [b, b + (0, -0.12, drop * 0.4), b + (0, back * 0.35, drop * 0.78), b + (0, back, drop)]
        Qs = spline([L.p(q) for q in Q], 5)
        nq = len(Qs) - 1
        r0 = max(r * s, config.r_feature(0.0) + 0.02)
        late.append(("add", Tube(Qs, [r0 + (tip - r0) * (i / nq) ** 1.8 for i in range(nq + 1)]), 0.08))
    for sx in (-1, 1):
        fang((sx * 0.82, -3.95, -0.6), -2.6, 0.75, 0.38)
        q = J((sx * 0.62, -3.75, -1.2))
        fang(q, 1.35, 0.1, 0.32)
        if not config.FDM:
            for i in range(4):
                t = i / 3
                fang((sx * (0.98 + 0.32 * t), -2.9 + 1.75 * t, -0.65), -0.85 + 0.15 * t, 0.3, 0.27)
                q = J((sx * (0.85 + 0.5 * t), -2.9 + 1.7 * t, -1.3))
                fang(q, 0.72, 0.3, 0.26)
        else:
            fang((sx * 1.15, -2.0, -0.6), -1.0, 0.3, 0.4)
    return ops, cut, late, L


# ------------------------------------------------------------------ model
def build(seed=1107):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.145, 0.152))
    rng = np.random.default_rng(seed)
    col = Column(H)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 43.0), h)

    # ---- the column: a seamless core, then the vertebrae with their processes
    core = [rf(col.body_r(s / col.L) * (0.6 + 0.12 * _ss((s / col.L - col.u_rear) / 0.05))) for s in col.s]
    for tb in tube_chunks(col.p, core, n=14):
        f.add(tb, k=0.05)
    sv, stations = 1.2, []
    while sv < col.L - 1.2:
        stations.append(sv)
        sv += 1.55 + 0.8 * col.body_r(sv / col.L)
    t_fl = config.fdm_pick(0.62, 1.04)
    for j, s in enumerate(stations):
        u = s / col.L
        p, t, d, x = col.at(s)
        r = col.body_r(u)
        M = np.stack([x, d, t], 1)
        f.add(Ellipsoid(p, (r * 1.12, r * 0.95, r * 0.78), M), k=0.12)  # vertebral body
        f.add(Ellipsoid(p + t * r * 0.72, (r * 0.86, r * 0.8, rf(0.3)), M), k=0.08)  # the ball that fits the next one
        hs = (0.55 + 0.95 * r) * (1.0 - 0.35 * _ss((u - 0.86) / 0.1))  # neural spine, raked back
        if u > 0.1:
            f.add(FlatCone(p + d * r * 0.5, p + d * (r + hs) - t * 0.55 * r, rf(0.42 * r + 0.1), rf(0.28), t_fl, side=t, rr=0.2), k=0.12)
        for sx in (-1, 1):  # transverse processes: a short wing at the root of each rib
            f.add(Cone(p + x * sx * r * 0.6 + d * 0.1, p + x * sx * (r + 0.35) + d * 0.35 * r + t * 0.35, rf(0.34), rf(0.27)), k=0.1)
    # ---- ribs
    ribs = {}
    for j, s in enumerate(stations):
        u = s / col.L
        if u < 0.07 or s > col.L - 2.4:
            continue
        w, _ = col.size(u)
        for sx in (-1, 1):
            pts, hood = rib_curve(col, s, sx)
            broken = hood == 0 and rng.uniform() < 0.05 and u > 0.2
            if broken:
                pts = pts[:5]
            r0 = rf(0.27 + 0.055 * w * (1 - 0.35 * hood))
            r1 = rf(0.25)
            Q = spline(pts, 3)
            m = len(Q) - 1
            f.add(Tube(Q, [r0 * (1 + 0.18 * math.exp(-((i / m - 0.12) / 0.1) ** 2)) + (r1 - r0) * (i / m) for i in range(m + 1)]), k=0.1)
            ribs[(j, sx)] = (Q, hood, broken)
    # ---- dried skin: webs between the hood ribs with torn edges, and scraps on the coil
    t_sk = config.fdm_pick(0.62, 1.05)

    def web(a, b, u0, u1, cut):
        na, nb = len(a) - 1, len(b) - 1
        N, K = 7, 2
        grid = []
        for k in range(K + 1):
            v = k / K
            e = u1 - cut * math.sin(math.pi * v)
            row = []
            for i in range(N + 1):
                q = u0 + (e - u0) * i / N
                pa = np.array([np.interp(q * na, range(na + 1), np.array(a)[:, i_]) for i_ in range(3)])
                pb = np.array([np.interp(q * nb, range(nb + 1), np.array(b)[:, i_]) for i_ in range(3)])
                row.append(pa * (1 - v) + pb * v)
            grid.append(row)
        for k in range(K):
            for i in range(N):
                A_, B_, C_, D_ = grid[k][i], grid[k][i + 1], grid[k + 1][i + 1], grid[k + 1][i]
                f.add(Slab(A_, B_, C_, t_sk), k=0.05)
                f.add(Slab(A_, C_, D_, t_sk), k=0.05)
    for j in range(len(stations) - 1):
        for sx in (-1, 1):
            if (j, sx) not in ribs or (j + 1, sx) not in ribs:
                continue
            (a, ha, ba), (b, hb, bb) = ribs[(j, sx)], ribs[(j + 1, sx)]
            if ba or bb:
                continue
            if min(ha, hb) > 0.25:
                web(a, b, 0.05, rng.uniform(0.74, 0.97), rng.uniform(0.08, 0.3))
            elif stations[j] / col.L < col.u_rear and rng.uniform() < 0.16:
                web(a, b, rng.uniform(0.0, 0.25), rng.uniform(0.5, 0.75), rng.uniform(0.1, 0.25))

    # ---- skull on the end of the neck
    p, t, d, x = col.at(col.L)
    fwd = _n(np.array([0.05, -1.0, -0.22]))
    up = _n(UP - fwd * fwd[2])
    M = np.stack([np.cross(-fwd, up), -fwd, up], 1)
    sc = 1.28
    c = p + fwd * 2.9 * sc + up * 0.1
    ops, cut, late, L = skull(c, M, sc)
    f.apply_ops(ops)
    f.add(Cone(p - t * 1.0, L.p((0, 2.9, 0.0)), 1.0, 1.1), k=0.3)  # occipital joint
    f.apply_ops(cut)
    f.apply_ops(late)
    HEAD_TOP = float(L.p((0, 1.7, 1.65))[2] - H)

    # ---- the binding collar on the neck and its broken chain
    s_c = col.L * (col.u_rear + (1 - col.u_rear) * 0.40)
    p, t, d, x = col.at(s_c)
    w, dep = col.size(s_c / col.L)
    cc = p - d * dep * 0.72
    Rc = max(w, dep) + 0.75
    f.add(Torus(cc, t, Rc, config.fdm_pick(0.62, 0.72)), k=0.12)
    for sg in (-1, 1):
        f.add(Torus(cc + t * sg * 0.55, t, Rc + 0.05, rf(0.32)), k=0.06)  # rolled edges
    for a in np.linspace(0, 2 * math.pi, 8, endpoint=False):
        f.add(Sphere(cc + (x * math.cos(a) + d * math.sin(a)) * (Rc + 0.55), rf(0.36)), k=0.05)  # studs
    front = _n(-d)
    q = cc + front * (Rc + 0.55)
    lr, lk = config.fdm_pick(0.34, 0.52), config.fdm_pick(0.72, 0.95)
    dn = _n(np.array([0.05, -0.12, -1.0]))
    for i in range(4):  # chain links, alternately turned, the last one snapped open
        nrm = np.array([1.0, 0, 0]) if i % 2 == 0 else np.array([0, 1.0, 0])
        cl = q + dn * (0.55 + 1.55 * lk * i)
        f.add(Torus(cl, nrm, lk, lr), k=0.03)
    fb = _basis(front, UP)
    f.add(Ellipsoid(q - front * 0.1, (0.7, 0.8, 0.4), fb), k=0.1)  # staple that holds the chain

    # ---- clip to the base disc and keep the main body
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.3)).astype(np.float32)
    m_fig = f.to_manifold()

    ground = temple(H, R_top, seed)
    base, _ = textured_base(D, "flagstone", seed=seed)
    m = base + ground + m_fig
    parts = m.decompose()
    if len(parts) > 1:  # drop specks only: a real loose piece must fail the single-body check
        print("bone_naga: loose pieces", sorted((round(q.volume(), 2), [round(float(v), 1) for v in q.bounding_box()]) for q in parts)[:-1])
        m = Manifold.batch_boolean([q for q in parts if q.volume() > 0.3], OpType.Add)
    return m


def temple(H, R_top, seed):
    """Dressing: the dais with the urn, the broken stele with its serpent, candle stubs and a skull."""
    rfe = config.r_feature
    n1 = Noise3(1.1, seed + 9)
    G = []
    # stele behind the coil on the naga's left, snapped across the top
    Ms = rot_matrix(-5, 0, 24)
    sc = np.array([16.4, 12.2, H + 5.6])
    S = lambda q: sc + Ms @ np.asarray(q, float)  # noqa: E731
    G.append(("add", Displace(Box(S((0, 0, 0)), (3.4, 1.15, 6.4), 0.35, Ms), lambda X, Y, Z: 0.1 * n1(X, Y, Z), 0.12), 0.0))
    G.append(("add", Box(S((0, 0, -5.2)), (4.0, 1.8, 0.9), 0.3, Ms), 0.1))  # plinth
    G.append(("sub", Box(S((1.9, 0, 7.4)), (3.6, 3.0, 2.0), 0.1, Ms @ rot_matrix(0, 32, 0)), 0.1))  # the break
    G.append(("sub", Box(S((-3.0, 0, 7.6)), (2.4, 3.0, 1.4), 0.1, Ms @ rot_matrix(8, -22, 0)), 0.1))
    Q = []
    for a in np.linspace(0, 2 * math.pi * 1.6, 26):  # the serpent carved on its face: a coil and a raised head
        r = 0.55 + 0.17 * a
        Q.append(S((r * math.cos(a + 0.6), -1.15, -1.3 + r * math.sin(a + 0.6))))
    Q += [S((1.9, -1.15, 1.6)), S((1.2, -1.15, 2.9)), S((0.1, -1.15, 3.3)), S((-1.0, -1.2, 2.8))]
    G.append(("add", Tube(spline(Q[::2] + [Q[-1]], 4), np.linspace(rfe(0.3), rfe(0.36), len(spline(Q[::2] + [Q[-1]], 4)))), 0.08))
    G.append(("add", Ellipsoid(S((-1.15, -1.25, 2.75)), (0.75, 0.42, 0.48), Ms), 0.08))
    # the piece broken off it, lying in front of the plinth
    Mr = rot_matrix(9, -14, 55)
    G.append(("add", Displace(Box((20.4, 4.9, H + 0.75), (1.9, 1.5, 0.95), 0.3, Mr), lambda X, Y, Z: 0.1 * n1(X, Y, Z), 0.12), 0.0))
    # candle stubs melted onto the flags
    for x, y, hh, rr in ((9.6, -17.3, 3.0, 0.95), (12.0, -16.4, 1.9, 1.05)):
        b = np.array([x, y, H + 0.1])
        G.append(("add", Ellipsoid(b, (rr * 1.9, rr * 1.7, 0.45)), 0.1))
        G.append(("add", Cone(b, b + UP * hh, rr, rr * 0.92), 0.25))
        G.append(("sub", Sphere(b + UP * (hh + rr * 1.15), rr * 0.75), 0.1))
        G.append(("add", Cone(b + UP * hh, b + UP * (hh + rr + 0.35), rfe(0.3), rfe(0.24)), 0.08))
        for a in (0.4, 2.3, 4.1):  # runs of wax
            o = np.array([math.cos(a), math.sin(a), 0]) * rr * 0.95
            G.append(("add", Cone(b + o + UP * (hh * 0.85), b + o * 1.25 + UP * 0.2, rfe(0.3), rfe(0.36)), 0.12))
    # a skull of the last intruder, rolled up against the coil
    G += human_skull_ops(np.array([-6.2, -21.0, H + 1.15]), yaw=-22.0, pitch=-6.0, roll=10.0, scale=0.8)
    # inside the coil: a stepped round dais with the relic it guards, an urn with a serpent on the lid
    dc = np.array([-0.4, -1.0, H])
    P = lambda x, y, z: dc + np.array([x, y, z], float)  # noqa: E731
    G.append(("add", Cylinder(P(0, 0, 0.9), 5.7, 1.1, 0.25), 0.0))
    G.append(("add", Cylinder(P(0, 0, 2.6), 4.7, 1.1, 0.25), 0.05))
    G.append(("add", Torus(P(0, 0, 3.3), UP, 4.65, rfe(0.36)), 0.08))
    for a in np.linspace(0, 2 * math.pi, 14, endpoint=False):  # carved arcade round the drum
        o = np.array([math.cos(a), math.sin(a), 0])
        G.append(("sub", Ellipsoid(P(*(o * 4.85)) + UP * 2.35, (0.62, 0.42, 0.55), _basis(UP, o)[:, [0, 1, 2]]), 0.08))
    u0 = P(-1.2, 1.0, 3.6)
    prof = [(0.0, 1.05), (0.35, 1.2), (0.8, 0.85), (1.6, 1.45), (2.8, 2.05), (3.9, 1.95), (4.8, 1.25), (5.2, 1.0), (5.6, 1.3)]
    Qp = np.array(spline([(0.0, z, r) for z, r in prof], 4))
    G.append(("add", Tube([u0 + UP * z for z in Qp[:, 1]], Qp[:, 2]), 0.1))
    for z, r in ((3.35, 2.03), (5.55, 1.25)):  # raised bands
        G.append(("add", Torus(u0 + UP * z, UP, r, rfe(0.3)), 0.06))
    for a in (0.5, 2.4, 3.9, 5.5):  # lugs on the shoulder
        G.append(("add", Sphere(u0 + UP * 4.25 + np.array([math.cos(a), math.sin(a), 0]) * 1.8, rfe(0.4)), 0.08))
    lid = u0 + UP * 5.9
    G.append(("add", Ellipsoid(lid, (1.35, 1.35, 0.6)), 0.05))
    G.append(("add", Tube(spline([lid + (0.75, 0.3, 0.45), lid + (-0.4, 0.85, 0.6), lid + (-0.75, -0.2, 0.75), lid + (0.1, -0.35, 1.1),
                                  lid + (0.2, 0.15, 1.8), lid + (0.05, -0.2, 2.4), lid + (0.0, -0.75, 2.45)], 5),
                          np.interp(np.linspace(0, 1, 31), [0, 0.3, 0.8, 0.95, 1.0], [rfe(0.3), rfe(0.42), rfe(0.38), rfe(0.44), rfe(0.32)])), 0.06))
    G += human_skull_ops(P(2.1, -2.3, 4.7), yaw=14.0, pitch=-4.0, scale=0.74)
    for x, y, hh, rr in ((-2.7, -2.4, 2.4, 0.72), (2.9, 1.9, 3.1, 0.78)):  # candles burnt down on the dais
        b = P(x, y, 3.6)
        G.append(("add", Ellipsoid(b, (rr * 1.6, rr * 1.5, 0.4)), 0.08))
        G.append(("add", Cone(b, b + UP * hh, rr, rr * 0.9), 0.2))
        G.append(("add", Cone(b + UP * hh, b + UP * (hh + rr + 0.45), rfe(0.3), rfe(0.24)), 0.08))
    g = field_from_ops(G, config.vox(0.12), pad=0.9)
    X, Y, Z = g.grid()
    g.d = np.maximum(g.d, (H - 0.6) - np.broadcast_to(Z, g.d.shape)).astype(np.float32)
    g.d = np.maximum(g.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.35)).astype(np.float32)
    return g.to_manifold()


def measure_height(m):
    """Top of the skull above the base top (spurs excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bone_naga.py",
#  "items": [
#   {"id": "detail:bone_naga", "name": "Bone Naga", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 38.0, "preview": "dnd-minis/previews/detail/bone_naga.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["ruins", "temple", "tomb"],
#     "features": ["bones", "coils", "fangs", "ribs", "serpent body", "skeletal hood"],
#     "gear": ["binding collar", "candles", "chain", "stele"],
#     "pose": ["rearing from its coils, jaws open"],
#     "race": ["naga"],
#     "role": ["guardian"],
#     "weapons": ["bite", "spells"]}}
#  ]}
# ///
