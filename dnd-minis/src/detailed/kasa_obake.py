"""Kasa-obake, Small, 25 mm base: the haunted paper umbrella of Japanese folklore, a hundred-year-old
oil-paper parasol come to life, hopping on a single bare leg on a temple path, its one huge eye rolling
and a long tongue lolling out of a grinning mouth in its canopy, two little arms flung out for balance.

Detail pass:
- Canopy: a half-open umbrella, a bell of twelve oil-paper panels sagging between proud ribs, the hem scalloped
  from rib to rib, stitched thread rings, and a square patch on the back. It is hollow, so the shaft and the
  spreader struts show underneath (it was a closed cone).
- Face: a great bulging eye with an iris and lids that wrap it, a wide lipped grin with peg teeth, and a broad,
  grooved tongue that hangs over the hem and flips up at the tip.
- Arms: jointed, with palms, thumbs and three fingers each.
- Leg: a bent, muscular, hairy leg with an anatomical foot (`folk.bare_foot_ops`) in a high two-toothed geta
  with a V thong, landing from a hop in a puddle that splashes up round it.

Base (flagstone): a wet temple path: the puddle, a stone lantern (hexagonal foot, windowed light box, roof with
upturned corners, jewel), maple leaves and pebbles.

Folklore yokai (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Sphere, field_from_ops, frame, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus, bare_foot_ops
from detailed.undead import Tube

META = {"name": "Kasa-obake", "diam": 25.0, "size": "S", "height": 20.0, "color": (176, 80, 64)}
TAGS = {"category": "monster", "race": "kasa-obake", "creature_type": "fey", "role": "trickster",
        "weapons": ["tongue"], "gear": ["geta"], "armor": "none",
        "features": ["one eye", "long tongue", "umbrella", "one leg", "grin"], "pose": "landing from a hop"}
HEAD_TOP = None


NRIB, HC = 12, 11.6  # ribs; canopy height


def _curve(pts, n=5):
    P = np.asarray(pts, float)
    C = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]])
    out = []
    for i in range(1, len(C) - 2):
        p0, p1, p2, p3 = C[i - 1:i + 3]
        for t in np.linspace(0, 1, n, endpoint=False):
            out.append(0.5 * (2 * p1 + (p2 - p0) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t + (3 * p1 - p0 - 3 * p2 + p3) * t ** 3))
    return np.array(out + [P[-1]])


def _tube(pts, rs, n=5):
    Q = _curve(pts, n)
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


def _prof(w):
    """Canopy radius at height w above the hem: a bell, flaring at the hem."""
    t = np.clip(w / HC, 0.0, 1.0)
    return 0.7 + 3.5 * (1 - t) ** 0.8 + 1.1 * (1 - t) ** 4


def _canopy(c, M):
    wall = config.fdm_pick(1.0, 1.4)

    def fn(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        u, v, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        r, a = np.sqrt(u * u + v * v), np.arctan2(v, u)
        t = np.clip(w / HC, 0, 1)
        mid = np.abs(np.sin(NRIB * a / 2))  # 0 on a rib, 1 between ribs
        R = _prof(w) * (1 - (0.05 + 0.07 * (1 - t)) * mid)
        ring = 0.13 * np.clip(1 - np.minimum(np.abs(w - 1.5), np.abs(w - 9.4)) / 0.24, 0, 1)  # thread rings
        out = np.maximum(r - R - ring, w - HC)
        hem = 0.6 * mid ** 1.5 - w
        inn = np.maximum(r - R + wall, w - 4.6 + 0.5 * r)
        return smax(smax(out * 0.85, hem * 0.85, 0.12), -inn * 0.85, 0.1)
    return Func(fn, c - HC - 1.5, c + HC + 1.5)


def _lids(ec, r, fwd, up, sd, k=0.12):
    """Upper and lower lids as caps of a shell round the eyeball."""
    ops = []
    for n_, r_, cut in ((_n(up + fwd * 0.12 + sd * 0.12), r + 0.34, 0.72), (_n(-up + fwd * 0.05), r + 0.28, 1.02)):
        def lid(X, Y, Z, n_=n_, r_=r_, cut=cut):
            dx, dy, dz = X - ec[0], Y - ec[1], Z - ec[2]
            return smax(np.sqrt(dx * dx + dy * dy + dz * dz) - r_, cut - (dx * n_[0] + dy * n_[1] + dz * n_[2]), 0.18)
        ops.append(("add", Func(lid, ec - r_, ec + r_), k))
    return ops


def _hand(wr, d, back, thumb):
    """Small hand: palm, three spread fingers and a thumb."""
    d = _n(d)
    back = _n(np.asarray(back, float) - d * float(np.dot(back, d)))
    x = np.cross(d, back)
    x = x if float(np.dot(x, thumb)) > 0 else -x
    f1, f2 = config.fdm_pick((0.33, 0.3), (0.6, 0.55))
    pc = wr + d * 0.55
    ops = [("add", Ellipsoid(pc, (0.66, 0.78, 0.42), np.stack([x, d, back], 1)), 0.2)]
    for a in (-34, 0, 34):
        e = _n(d * math.cos(math.radians(a)) + x * math.sin(math.radians(a)))
        b = pc + e * 0.45
        ops.append(("add", _tube([b, b + e * 0.7 + back * 0.05, b + e * 1.3 - back * 0.25], [f1, f1, f2], 3), 0.1))
    e = _n(x + d * 0.15)
    ops.append(("add", _tube([pc + x * 0.25 - d * 0.2, pc + e * 0.95 - d * 0.1, pc + e * 1.25 + d * 0.3], [f1, f1, f2], 3), 0.1))
    return ops


def _lantern(lc):
    """Kasuga-style stone lantern."""
    P = lambda x, y, z: lc + np.array([x, y, z], float)  # noqa: E731

    def poly(n, r0, r1, z0, z1, rot=0.0, sweep=0.0):
        """A tapering n-sided prism; sweep lifts and spreads the corners (roof eaves)."""
        def fn(X, Y, Z):
            x, y, z = X - lc[0], Y - lc[1], Z - lc[2]
            a = np.arctan2(y, x) + rot
            q = np.mod(a + math.pi / n, 2 * math.pi / n) - math.pi / n
            r = np.sqrt(x * x + y * y)
            corner = (np.abs(q) / (math.pi / n)) ** 2
            z_ = z - sweep * corner * np.clip(r / r0, 0, 1.4) ** 2
            e = config.fdm_pick(0.6, 1.0) if sweep else 0.0  # a roof has a thick, square eave under the slope
            t = np.clip((z_ - z0 - e) / (z1 - z0 - e), 0, 1)
            if sweep:
                t = t ** 0.7
            return smax(r * np.cos(q) - (r0 + (r1 - r0) * t), np.maximum(z0 - z, z_ - z1), 0.2 if sweep else 0.08) * 0.7
        m = max(r0, r1) * 1.5 + 0.3
        return Func(fn, P(-m, -m, z0 - 0.3), P(m, m, z1 + sweep * 2 + 0.3))
    ops = [("add", poly(6, 1.75, 1.6, -0.3, 0.7), 0.0), ("add", poly(6, 1.25, 0.95, 0.6, 1.15), 0.05),
           ("add", Cone(P(0, 0, 0.8), P(0, 0, 3.7), 0.72, 0.66), 0.1), ("add", Torus(P(0, 0, 2.3), (0, 0, 1.0), 0.66, 0.26), 0.06),
           ("add", poly(6, 0.9, 1.5, 3.3, 4.1), 0.06),
           ("add", poly(4, 1.02, 1.02, 4.0, 5.9), 0.04)]
    for q in range(4):  # windows, crossed by a bar
        d = np.array([math.cos(q * math.pi / 2), math.sin(q * math.pi / 2), 0])
        ops.append(("sub", Box(P(*(d * config.fdm_pick(1.1, 1.42))[:2], 4.95), np.array([0.5, 0.5, 0.58]), 0.05), 0.04))
    ops += [("add", poly(4, 1.85, 0.42, 5.65, 7.2, sweep=0.26), 0.05), ("add", Sphere(P(0, 0, 7.4), 0.5), 0.1),
            ("add", Cone(P(0, 0, 7.6), P(0, 0, 8.15), 0.38, config.r_feature(0.22)), 0.1)]
    return ops


def _leaf(c, rot, s):
    """A maple leaf lying on the stones: five pointed lobes with midribs, and a stem."""
    ops = []
    t = config.fdm_pick(0.34, 0.5)
    for a, L in ((0, 1.0), (52, 0.85), (-52, 0.85), (108, 0.6), (-108, 0.6)):
        th = rot + math.radians(a)
        e = np.array([math.cos(th), math.sin(th), 0.06])
        ops.append(("add", Ellipsoid(c + e * 0.85 * L * s, (1.0 * L * s, 0.42 * L * s + 0.1, t), rot_matrix(0, -4, math.degrees(th))), 0.12))
        ops.append(("add", Tube([c + (0, 0, 0.18), c + e * 1.35 * L * s + (0, 0, 0.12)], [config.r_feature(0.2), config.r_feature(0.14)]), 0.05))
    e = np.array([-math.cos(rot), -math.sin(rot), 0])
    ops.append(("add", Tube([c, c + e * 1.5 * s], [config.r_feature(0.28)] * 2), 0.08))
    return ops


def build(seed=100):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    M = rot_matrix(-10, 9, 8) @ np.array([[1.0, 0, 0], [0, -1.0, 0], [0, 0, 1.0]])  # columns: left, forward, up
    sd, fwd, up = M[:, 0], M[:, 1], M[:, 2]
    c = np.array([0.3, 1.0, H + 8.6])  # centre of the hem
    P = lambda u, v, w: c + M @ np.array([u, v, w], float)  # noqa: E731
    f = Field((-12.4, -12.4, H - 0.7), (12.4, 12.4, H + 24.5), config.vox(0.078))
    ops = [("add", _canopy(c, M), 0.0)]
    # ---- ribs, struts, shaft, finial
    for j in range(NRIB):
        a = 2 * math.pi * j / NRIB
        w = np.array([-0.35, 0.8, 2.5, 5.0, 8.0, HC - 0.4])
        ops.append(("add", Tube([P(*(np.array([math.cos(a), math.sin(a)]) * (_prof(q) - 0.05)), q) for q in w], [rf(0.33)] * 3 + [rf(0.3)] * 3), 0.08))
        if j % 2 == 0:
            ops.append(("add", Tube([P(0, 0, 3.4), P(4.1 * math.cos(a), 4.1 * math.sin(a), 0.9)], [rf(0.38), rf(0.36)]), 0.1))  # spreader
    ops += [("add", Tube([P(0, 0, 4.5), P(0, 0, -0.4)], [0.85, 0.85]), 0.25), ("add", Torus(P(0, 0, 3.2), up, 0.75, 0.42), 0.1),
            ("add", Tube([P(0, 0, HC - 0.8), P(0, 0, HC + 0.3)], [1.0, 0.82]), 0.12), ("add", Tube([P(0, 0, HC), P(0, 0, HC + 1.7)], [0.62, rf(0.4)]), 0.1),
            ("add", Torus(P(0, 0, HC - 0.1), up, 0.8, 0.34), 0.06)]
    # ---- patch on the back, with stitches
    pw = 5.2
    pc, pn = P(-0.5, -(_prof(pw) + 0.02), pw), _n(-fwd + up * 0.36)
    pu = _n(np.cross(up, pn))
    PM = np.stack([pu, np.cross(pn, pu), pn], 1) @ rot_matrix(0, 0, 12)
    ops.append(("add", Box(pc, (1.15, 1.25, 0.36), 0.1, PM), 0.06))
    for x, y in ((-1.15, 0.6), (-1.15, -0.6), (1.15, 0.6), (1.15, -0.6), (0.5, 1.25), (-0.5, 1.25), (0.5, -1.25), (-0.5, -1.25)):
        e = np.array([0.42, 0, 0]) if abs(x) > 1 else np.array([0, 0.42, 0])
        q = np.array([x, y, 0.22])
        ops.append(("add", Tube([pc + PM @ (q - e), pc + PM @ (q + e)], [rf(0.2)] * 2), 0.04))
    # ---- a smooth face pressed out of the paper, for the eye and the grin to sit in
    ops.append(("add", Ellipsoid(P(0, _prof(3.6) - 1.05, 3.7), (2.75, 1.35, 2.3), M @ rot_matrix(17, 0, 0)), 0.5))
    ops.append(("add", Ellipsoid(P(0.1, _prof(7.0) - 0.9, 7.0), (2.0, 1.2, 2.2), M @ rot_matrix(17, 0, 0)), 0.5))
    # ---- eye
    ew, er = 7.1, 1.72
    ec = P(0.1, _prof(ew) - 0.72, ew)
    ops.append(("sub", Sphere(ec + fwd * 0.5, er + 0.2), 0.25))
    ops.append(("add", Sphere(ec, er), 0.05))
    look = _n(fwd + sd * 0.16 - up * 0.1)
    ops.append(("add", Torus(ec + look * er * 0.84, look, 0.86, rf(0.17)), 0.05))  # iris
    ops.append(("sub", Ellipsoid(ec + look * (er + 0.02), (0.44, 0.44, 0.34), np.stack(frame(look), 1)), 0.05))  # pupil
    ops += _lids(ec, er, fwd, up, sd)
    # ---- grin
    mw = 3.4
    mz = lambda x: mw + 0.42 * (x / 1.9) ** 2  # noqa: E731
    mf = lambda x, w: P(x, _prof(3.6) + 0.22 - 0.3 * (w - 3.6) - 0.16 * x * x, w)  # noqa: E731
    for x in np.linspace(-1.75, 1.75, 9):
        g = 0.72 * math.sqrt(max(1 - (x / 2.05) ** 2, 0.05))
        ops.append(("sub", Ellipsoid(mf(x, mz(x)), (0.55, 0.85, g), M), 0.1))
    for sg in (1, -1):  # lips
        xs = np.linspace(-2.05, 2.05, 9)
        ops.append(("add", _tube([mf(x, mz(x) + sg * 0.78 * math.sqrt(max(1 - (x / 2.1) ** 2, 0))) + fwd * 0.08 for x in xs], [rf(0.3), rf(0.42), rf(0.3)], 3), 0.18))
    for x in (-1.25, -0.62, 0.05, 0.7, 1.3):  # peg teeth
        q = mf(x, mz(x) + 0.62) - fwd * 0.12
        ops.append(("add", Tube([q, q - up * 0.55], [rf(0.32), rf(0.27)]), 0.04))
    t0 = mf(0.25, mz(0) - 0.35)
    for x in (-0.36, 0.36):  # tongue: two lobes with a groove between
        ops.append(("add", _tube([t0 - fwd * 0.9 + sd * x, t0 + fwd * 0.35 + up * 0.05 + sd * x, t0 + fwd * 1.05 - up * 1.5 + sd * (x + 0.1),
                                  t0 + fwd * 1.15 - up * 3.4 + sd * (x + 0.35), t0 + fwd * 1.75 - up * 4.7 + sd * (x * 0.85 + 0.65), t0 + fwd * 2.75 - up * 4.7 + sd * (x * 0.6 + 0.8)],
                                 [0.5, 0.58, 0.6, 0.6, 0.55, 0.42]), 0.22))
    # ---- arms
    for sx, el, wr, hd in ((1, (5.9, 0.9, 4.6), (7.3, 1.5, 7.2), (0.35, 0.1, 1.0)), (-1, (-6.0, 1.0, 4.4), (-7.9, 2.0, 3.6), (-0.9, 0.45, 0.35))):
        s0, el, wr = P(sx * 2.9, 0.7, 5.2), P(*el), P(*wr)
        ops.append(("add", _tube([s0, (s0 + el) / 2 + up * 0.15, el, (el + wr) / 2, wr], [0.55, 0.52, 0.5, 0.52, 0.4]), 0.25))
        ops += _hand(wr, M @ np.array(hd), -fwd, up if sx < 0 else -sd)
    # ---- the leg
    g = H + 0.3
    zb = g + 1.75  # top of the geta board
    an = np.array([0.3, 0.7, zb + 1.35])
    kn = np.array([0.5, -1.7, H + 6.5])
    hp = P(0, 0, 0.4)
    ops += [("add", _tube([hp, (hp + kn) / 2 + np.array([0, -0.2, 0.1]), kn, (kn + an) / 2 + np.array([0, 0.25, 0]), an], [0.95, 1.12, 0.88, 0.85, 0.66]), 0.3),
            ("add", Ellipsoid(kn + np.array([0, -0.3, 0]), (0.75, 0.6, 0.8)), 0.3),
            ("add", Ellipsoid(kn * 0.6 + an * 0.4 + np.array([0, 0.55, 0.1]), (0.85, 0.75, 1.35), rot_matrix(-28, 0, 0)), 0.4)]  # calf
    fb, fd = bare_foot_ops(an, (0.04, -1.0, 0), zb - 0.12, s=0.95)
    ops += fb + fd
    f.apply_ops(ops)
    for i in range(12):  # shin and calf hair, combed down
        t = 0.4 + 0.42 * (i % 3) / 2 + rng.uniform(-0.05, 0.05)
        a = 2 * math.pi * (i // 3) / 4 + 0.5 * (i % 2) + rng.uniform(-0.2, 0.2)
        q, d = kn + (an - kn) * t, np.array([math.cos(a), math.sin(a), 0])
        e = f.surface_point(q, d, t_max=2.2)
        if e is not None:
            f.add(Tube([e - d * 0.2, e - (0, 0, 0.3), e + d * 0.12 - (0, 0, 0.7)], [rf(0.24), rf(0.24), rf(0.2)]), k=0.08)
    # ---- geta: board, V thong, two high teeth
    gc = np.array([an[0], an[1] - 1.35, zb - 0.32])
    f.add(Box(gc, (1.2, 2.7, config.fdm_pick(0.36, 0.52)), 0.14), k=0.06)
    for y in (-1.25, 1.2):
        f.add(Box(gc + (0, y, -0.95), (1.12, config.fdm_pick(0.36, 0.56), 0.95), 0.06), k=0.08)
    tk = gc + (0.12, -1.75, 0.4)
    for sx in (-1, 1):
        f.add(_tube([tk + (0, 0, 0.35), gc + (sx * 0.72, -0.75, 1.08), gc + (sx * 1.0, 0.35, 0.55), gc + (sx * 0.95, 0.6, 0.1)], [config.fdm_pick(0.3, 0.55)] * 4), k=0.05)
    f.add(Cone(tk - (0, 0, 0.2), tk + (0, 0, 0.35), rf(0.26)), k=0.05)
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    HEAD_TOP = float(P(0, 0, HC + 1.7)[2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- wet path: puddle and splash, lantern, maple leaves, pebbles
    pd = np.array([gc[0], gc[1]])

    def puddle(X, Y, Z):
        x, y = X - pd[0], Y - pd[1]
        r, a = np.sqrt(x * x + (y * 0.86) ** 2), np.arctan2(y, x)
        edge = 5.0 + 0.4 * np.sin(2 * a + 0.5) + 0.28 * np.sin(5 * a)
        top = H + 0.36 + 0.13 * np.sin(5.2 * r) * np.clip(1.2 - r / 5.5, 0, 1)
        return smax(Z - top, (r - edge) * 0.7, 0.3)
    gops = [("add", Func(puddle, (pd[0] - 6.8, pd[1] - 7.0, H - 1.5), (pd[0] + 6.8, pd[1] + 7.0, H + 0.9)), 0.0)]
    for j in range(13):  # splash crown thrown out from under the clog
        a = 2 * math.pi * j / 13
        e = np.array([math.cos(a), math.sin(a), 0])
        b = np.array([pd[0] + e[0] * 2.3, pd[1] + e[1] * 3.0, H + 0.2])
        ln = 1.0 + 0.5 * math.sin(2.7 * j)
        gops.append(("add", _tube([b - e * 0.2, b + e * 0.35 + (0, 0, 0.6 * ln), b + e * 0.95 + (0, 0, 1.15 * ln)], [0.5, config.fdm_pick(0.36, 0.56), config.fdm_pick(0.33, 0.54)], 3), 0.35))
    gops += _lantern(np.array([-7.0, 5.0, H + 0.2]))
    gops += _leaf(np.array([7.0, -5.6, H + 0.42]), 0.9, 0.95) + _leaf(np.array([-7.4, -4.4, H + 0.42]), 2.6, 0.8) + _leaf(np.array([5.6, 7.6, H + 0.42]), -0.6, 0.8)
    for q, r in (((8.6, 2.6), 0.7), ((9.2, 0.9), 0.45), ((-2.2, 9.6), 0.6)):
        gops.append(("add", Ellipsoid((q[0], q[1], H + 0.2), (r * 1.2, r, r * 0.7)), 0.15))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    X, Y, Z = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Z, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(X ** 2 + Y ** 2) - (R_top + 0.1)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the canopy tip above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kasa_obake.py",
#  "items": [
#   {"id": "detail:kasa_obake", "name": "Kasa-obake", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/kasa_obake.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["temple"],
#     "features": ["grin", "long tongue", "one eye", "one leg", "umbrella"],
#     "gear": ["geta"],
#     "origin": ["japanese"],
#     "pose": ["landing from a hop"],
#     "race": ["kasa-obake"],
#     "role": ["trickster"],
#     "weapons": ["tongue"]}}
#  ]}
# ///
