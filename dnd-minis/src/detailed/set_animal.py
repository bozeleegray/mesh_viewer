"""Set animal (sha), Medium, 25 mm base: the creature of Egyptian myth that stands for the god Set, a
black, canine-bodied beast with a long, downward-curving snout, tall erect ears with squared tops and
a stiff tail forked at the end. As it is usually shown, it sits at rest, here on a low temple plinth,
forelegs straight, head high on a slender neck.

Detail pass: a living beast rather than a smooth statue.
- Body: a lean sighthound build. Shoulder blades, upper arms and elbows, wrists, ribs, a tucked-up waist, a
  ridge of spine knobs, folded thighs and hocks; a short coat lies along the body, with a hackle mane down the nape.
- Head: turned a little to its left. The snout is one continuous downward curve with nostrils, a lip line and
  cheeks; browed almond eyes with a kohl line. The ears widen from a narrow stem to a squared top and are hollow
  in front (they were a block on a stick).
- Tail: stiff, swelling to a fletched, forked tip like an arrow's.
- Collar: a broad collar of four bead rows that follows the neck and spreads over the shoulders.
- Snake: Set fights the serpent Apep every night; a small snake is pinned under the right forepaw and hangs over
  the edge of the plinth.

Base (flagstone): a plinth with a fluted cavetto cornice and roll moulding, framed panels with raised signs (ankh,
was-sceptre, water, eye) and a chipped corner; a desert sand drift banked against it, over a snapped was-sceptre.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise3, Sphere, frame, rot_matrix, smax, smin
from detailed.bodyfur import LockFur
from detailed.canine import _n, fur_pass
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Set animal", "diam": 25.0, "size": "M", "height": 16.0, "color": (92, 86, 80)}
TAGS = {"category": "monster", "race": "set animal", "creature_type": "monstrosity", "role": "sacred beast",
        "weapons": ["bite"], "gear": ["plinth", "broad collar"], "armor": "none",
        "features": ["canine body", "long curved snout", "square-topped ears", "forked tail", "black"], "pose": "seated, snake underpaw"}
HEAD_TOP = None
PX, PY, PYC = 4.1, 6.8, 0.8  # plinth half sizes and centre


def _limb(pts, rs, n=6):
    Q = np.array(spline(pts, n))
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


def _ear(b, M, t):
    """Ear standing on b: columns of M are across the ear, its open face, and up. A narrow stem widens to a squared top."""
    ln = 5.0

    def fn(X, Y, Z):
        d = [X - b[0], Y - b[1], Z - b[2]]
        u, v, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        q = np.clip(w / ln, 0, 1)
        half = 0.46 + 0.62 * q ** 1.4 - 0.12 * np.clip((q - 0.9) / 0.1, 0, 1)
        cup = 0.34 * np.clip(1 - (u / (half + 1e-6)) ** 2, 0, 1) * np.clip((0.97 - q) / 0.1, 0, 1) * np.clip(q / 0.2, 0, 1)
        slab = np.maximum(v - t / 2 + cup * config.fdm_pick(1.0, 0.6), -v - t / 2 - config.fdm_pick(0.95, 0.8) * cup)
        return smax(smax(np.abs(u) - half, slab, 0.22), np.maximum(w - ln, -w - 0.6), 0.16) * 0.85
    return Func(fn, b - (2.2, 2.2, 1.0), b + (2.2, 2.2, ln + 0.7))


def _signs(H, zc, hz):
    """Raised signs on the plinth's framed panels: [(op, prim, k)]."""
    r = config.fdm_pick(0.17, 0.27)
    ops = []

    def line(pts, side, x=None):
        if side == "front":
            Q = [np.array([u, PYC - PY + 0.05, zc + w]) for u, w in pts]
        else:
            Q = [np.array([side * (PX - 0.05), PYC + u * -side, zc + w]) for u, w in pts]
        ops.append(("add", Tube(Q, [r] * len(Q)), 0.05))

    def ring(u, w, a, b, side, n=14):
        line([(u + a * math.cos(q), w + b * math.sin(q)) for q in np.linspace(0, 2 * math.pi, n)], side)

    def ankh(u, side):
        ring(u, 0.42, 0.24, 0.34, side)
        line([(u, 0.05), (u, -0.8)], side)
        line([(u - 0.42, -0.02), (u + 0.42, -0.02)], side)

    def was(u, side):
        line([(u - 0.22, -0.85), (u, -0.55), (u, 0.6), (u - 0.45, 0.42)], side)
        line([(u, 0.6), (u + 0.18, 0.82)], side)
        line([(u, -0.55), (u + 0.22, -0.85)], side)

    def water(u, side):
        for w in (-0.45, 0.35):
            line([(u - 0.9 + 0.3 * j, w + (0.16 if j % 2 else -0.16)) for j in range(7)], side)

    def eye(u, side):
        line([(u - 0.95, 0.1), (u - 0.3, 0.45), (u + 0.4, 0.4), (u + 0.95, 0.05), (u + 0.2, -0.15), (u - 0.45, -0.1), (u - 0.95, 0.1)], side)
        ops.append(("add", Sphere(ops[-1][1].segs[1].a * 0.5 + ops[-1][1].segs[4].b * 0.5, r * 1.25), 0.05))
        line([(u - 0.1, -0.2), (u - 0.3, -0.8)], side)
        line([(u + 0.3, -0.2), (u + 0.75, -0.7), (u + 1.0, -0.5)], side)
    was(-2.3, "front"); eye(0.0, "front"); ankh(2.3, "front")
    for sx in (-1, 1):
        for u, fn in ((-4.9, ankh), (-2.7, water), (-0.4, was), (1.9, eye), (4.6, ankh)):
            fn(u, sx)
    return ops


def _plinth(f, H, pt, seed):
    zt = pt - 1.15  # underside of the cornice
    hz = (zt - H) / 2
    f.add(Box((0, PYC, H + hz - 0.3), np.array([PX, PY, hz + 0.3]), 0.1), k=0.0)
    zc = H + hz + 0.05

    def cornice(X, Y, Z):
        """Cavetto: flares outward towards a flat fillet, with upright flutes."""
        q = np.clip((Z - zt) / config.fdm_pick(0.5, 0.3), 0, 1)
        out = 0.62 * q ** 2.2
        ax, ay = np.abs(X) - PX, np.abs(Y - PYC) - PY
        along = np.where(ax > ay, Y - PYC, X)
        flute = 0.09 * np.clip(np.cos(2 * np.pi * along / 0.82) + 0.2, -1, 1) * np.clip(1 - np.abs(q - 0.45) / 0.5, 0, 1)
        return np.maximum(smax(ax, ay, 0.08) - out + flute, np.maximum(Z - pt, zt - 0.2 - Z)) * 0.8
    f.add(Func(cornice, (-PX - 0.8, PYC - PY - 0.8, zt - 0.2), (PX + 0.8, PYC + PY + 0.8, pt)), k=0.0)
    r = config.fdm_pick(0.24, 0.42)
    cs = [np.array([sx * PX, PYC + sy * PY, zt]) for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1), (-1, -1))]
    f.add(Tube(cs, [r] * 5), k=0.05)  # roll moulding
    # framed panels, then the signs standing in them
    dz = hz - 0.22
    f.sub(Box((0, PYC - PY, zc - 0.08), np.array([PX - 0.45, 0.16, dz]), 0.05), k=0.04)
    for sx in (-1, 1):
        f.sub(Box((sx * PX, PYC, zc - 0.08), np.array([0.16, PY - 0.45, dz]), 0.05), k=0.04)
    f.sub(Box((0, PYC + PY, zc - 0.08), np.array([PX - 0.45, 0.16, dz]), 0.05), k=0.04)
    f.apply_ops(_signs(H, zc - 0.06, hz))
    # chipped corner and edge
    nz = Noise3(0.7, seed + 5)
    for q, rad in (((PX + 0.5, PYC + PY + 0.4, pt + 0.1), 1.35), ((-PX - 0.7, PYC + 2.6, pt + 0.35), 0.95), ((PX + 0.7, PYC - 4.4, pt + 0.3), 0.7)):
        q = np.array(q)
        f.sub(Func(lambda X, Y, Z, q=q, rad=rad: (np.abs(X - q[0]) * 0.7 + np.abs(Y - q[1]) * 0.6 + np.abs(Z - q[2]) * 0.75) - rad + 0.16 * nz(X, Y, Z), q - 2.6, q + 2.6), k=0.03)


def _sand(H, R_top, seed):
    """A drift banked against the plinth's left and back, rippled across the wind."""
    nz = Noise3(3.0, seed + 8)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        a = np.arctan2(Y - 1.0, X - 0.5)
        r = np.sqrt(X * X + Y * Y)
        side = np.clip(0.55 + 0.6 * np.cos(a - 0.75), 0, 1)
        dist = np.maximum(np.maximum(np.abs(X) - PX, np.abs(Y - PYC) - PY), 0)
        h = side * (2.05 * np.exp(-(dist / 2.6) ** 1.6) + 0.55) + 0.18 * nz(X, Y, Z * 0) - 0.12
        h = h + 0.11 * np.sin(5.2 * (0.35 * X + Y + 0.5 * nz(X, Y, Z * 0 + 7))) * np.clip(h * 2, 0, 1)
        h = h * np.clip((R_top - 0.3 - r) / 1.6, 0, 1) ** 0.6
        return (Z - (H + 0.32 * np.clip(h * 3, 0, 1) + h - 0.1)) * 0.75
    return Func(fn, (-R_top, -R_top, H - 0.5), (R_top, R_top, H + 2.9))


def build(seed=6161):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rf = config.r_feature
    pt = H + 4.0  # plinth top
    P = lambda x, y, z: np.array([x, y, pt + z])  # noqa: E731
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, pt + 20.5), config.vox(0.08))
    # ---- body
    ops = [("add", Ellipsoid(P(0, 3.6, 2.2), (2.0, 2.5, 2.15)), 0.0),  # rump
           ("add", _limb([P(0, 4.4, 3.1), P(0, 3.0, 5.2), P(0, 1.2, 7.3), P(0, -0.4, 8.8)], [1.6, 1.45, 1.6, 1.4]), 0.8),  # back
           ("add", _limb([P(0, 2.6, 3.4), P(0, 0.8, 5.4)], [1.35, 1.5]), 0.8),  # tucked-up belly
           ("add", Ellipsoid(P(0, -0.35, 6.9), (1.75, 1.9, 2.45), rot_matrix(24, 0, 0)), 0.7),  # rib cage
           ("add", Ellipsoid(P(0, -1.75, 7.3), (0.85, 0.7, 1.4), rot_matrix(16, 0, 0)), 0.6),  # keel of the breast
           ("add", _limb([P(0, -0.3, 8.2), P(0, -0.75, 10.2), P(0, -1.35, 12.2), P(0.1, -1.55, 13.3)], [1.55, 1.12, 0.92, 0.9]), 0.7)]  # neck
    for sx in (-1, 1):
        out = 0.5 if sx < 0 else 0.0  # the right forepaw reaches forward onto the snake
        el, wr, pw = P(sx * 1.55, -0.55, 4.7), P(sx * 1.3, -1.6 - 0.6 * out, 1.55 + 0.4 * out), P(sx * 1.3, -2.3 - 0.9 * out, 0.42 + 0.75 * out)
        ops += [("add", Ellipsoid(P(sx * 1.35, 0.0, 8.0), (0.55, 1.05, 1.75), rot_matrix(-22, 0, 0)), 0.45),  # shoulder blade
                ("add", _limb([P(sx * 1.5, -1.3, 7.0), P(sx * 1.6, -0.9, 5.8), el], [0.95, 0.85, 0.62]), 0.4),  # upper arm
                ("add", Sphere(el + (0, 0.28, 0.05), 0.46), 0.25),  # point of the elbow
                ("add", _limb([el, (el + wr) / 2 + (0, -0.1, 0.35), wr], [0.62, 0.6, 0.45]), 0.25),  # forearm
                ("add", Sphere(wr + (0, -0.1, 0), 0.52), 0.2),  # wrist
                ("add", _limb([wr, pw + (0, 0.3, 0.2)], [0.45, 0.45]), 0.15),
                ("add", Ellipsoid(pw + (0, -0.15, 0.05), (0.72, 0.85, 0.46)), 0.2),
                ("add", Ellipsoid(P(sx * 1.75, 2.9, 2.75), (0.95, 2.35, 1.75), rot_matrix(-28, 0, 0)), 0.45),  # thigh
                ("add", Sphere(P(sx * 2.0, 1.1, 3.2), 0.72), 0.4),  # knee
                ("add", _limb([P(sx * 2.05, 1.2, 3.0), P(sx * 2.1, 2.9, 1.5), P(sx * 2.05, 4.7, 0.95)], [0.72, 0.62, 0.42]), 0.25),  # gaskin
                ("add", Sphere(P(sx * 2.05, 4.95, 0.85), 0.5), 0.2),  # hock
                ("add", _limb([P(sx * 2.05, 4.8, 0.6), P(sx * 2.15, 2.4, 0.46), P(sx * 2.2, 0.9, 0.45)], [0.46, 0.42, 0.48]), 0.15),  # metatarsus
                ("add", Ellipsoid(P(sx * 2.2, 0.45, 0.42), (0.7, 0.95, 0.42)), 0.2)]
        for j in (-1.5, -0.5, 0.5, 1.5):  # toes
            ops.append(("add", Ellipsoid(pw + (j * 0.35, -0.85 + 0.09 * abs(j), -0.1), (0.21, 0.42, 0.27)), 0.07))
            ops.append(("add", Ellipsoid(P(sx * 2.2 + j * 0.34, -0.45 + 0.09 * abs(j), 0.28), (0.21, 0.42, 0.27)), 0.07))
    f.apply_ops(ops)
    # ribs, breast bone, spine knobs
    for sx in (-1, 1):
        for j in range(5):
            z0 = 8.3 - 0.78 * j
            pts = []
            for q in np.linspace(0, 1, 9):
                o = P(0, 0.5 - 1.2 * q + 0.32 * j, z0 - 1.3 * q)
                tp = f.surface_point(o, (sx, 0.35 - 0.7 * q, -0.1), t_max=3.0)
                if tp is not None:
                    pts.append(tp + np.array([sx * 0.07, 0, 0]))
            if len(pts) > 2:
                f.sub(Tube(pts, [0.1] * len(pts)), k=0.3)
    spine = np.array(spline([P(0, 4.9, 3.6), P(0, 3.6, 5.6), P(0, 1.9, 7.7), P(0, 0.6, 9.2)], 7))
    for i in range(1, len(spine) - 1, 2):
        d = _n(np.cross(spine[i + 1] - spine[i - 1], (1.0, 0, 0)))
        d = d if d[1] > 0 else -d
        tp = f.surface_point(spine[i] - d * 0.8, d, t_max=4)
        if tp is not None:
            f.add(Ellipsoid(tp - d * 0.12, (0.26, 0.3, 0.3)), k=0.25)
    # ---- coat: short, lying back and down
    side = [LockFur([(P(0, 3.8, 3.6), P(0, 0.2, 8.2), 2.6)], (0, 0.62, -0.78), 0.42, 1.35, 0.075, seed),
            LockFur([(P(sx * 1.9, 3.0, 2.8), P(sx * 1.9, 1.4, 3.0), 1.4) for sx in (-1, 1)], (0, 0.75, -0.66), 0.42, 1.3, 0.075, seed + 1),
            LockFur([(P(0, -1.6, 7.6), P(0, -1.5, 6.0), 1.1)], (0, 0.1, -1.0), 0.5, 1.5, 0.12, seed + 2)]
    legs = LockFur([], (0, 0.1, -1.0), 0.38, 1.1, 0.045, seed + 3)
    quiet = [(P(sx * 1.3, -2.6, 0.5), P(sx * 1.3, -3.6, 0.3), 1.1) for sx in (-1, 1)] + [(P(sx * 2.2, 0.9, 0.4), P(sx * 2.2, -0.7, 0.3), 0.9) for sx in (-1, 1)]
    fur_pass(f, side, legs, quiet=quiet, band=0.5)
    # ---- head, turned to its left
    c = P(0.15, -1.75, 14.0)
    M = rot_matrix(4, 0, 17)
    L = lambda x, y, z: c + M @ np.array([x, y, z])  # noqa: E731
    sn = [L(0, -0.5, 0.15), L(0, -1.7, 0.1), L(0, -3.0, -0.35), L(0, -4.1, -1.2), L(0, -4.75, -2.3)]
    h_ops = [("add", Ellipsoid(c, (1.08, 1.4, 1.05), M), 0.45),
             ("add", _limb(sn, [0.98, 0.78, 0.6, 0.5, 0.42]), 0.35)]
    for sx in (-1, 1):
        h_ops += [("add", Ellipsoid(L(sx * 0.68, -0.15, -0.35), (0.5, 0.85, 0.65), M), 0.25),  # cheek
                  ("add", _limb([L(sx * 0.3, -1.35, 0.72), L(sx * 0.75, -0.9, 0.72), L(sx * 1.02, -0.3, 0.5)], [0.2, 0.26, 0.18]), 0.15)]  # brow
    f.apply_ops(h_ops)
    # hackle mane down the nape
    rng = np.random.default_rng(seed)
    nape = np.array(spline([L(0, 0.75, 0.75), P(0.05, -0.55, 13.2), P(0, 0.25, 11.6), P(0, 0.95, 10.0), P(0, 1.6, 8.7)], 5))
    for i in range(0, len(nape) - 1):
        t = _n(nape[min(i + 1, len(nape) - 1)] - nape[i])
        for sx in (-1, 0, 1):
            q = nape[i] + np.array([sx * (0.42 + 0.1 * rng.uniform()), -0.25 - 0.18 * abs(sx), 0.0])
            d = _n(t + np.array([sx * 0.22, 0.75 - 0.3 * abs(sx), 0.1 * rng.uniform(-1, 1)]))
            ln = 0.95 + 0.35 * rng.uniform()
            f.add(_limb([q, q + d * ln * 0.55, q + d * ln + t * 0.25], [0.36, 0.32, rf(0.16) if config.FDM else 0.2], 3), k=0.12)
    sq = np.array(spline(sn, 6))
    for sx in (-1, 1):  # eyes, kohl, nostrils
        e = L(sx * 0.86, -0.92, 0.36)
        f.sub(Ellipsoid(e + M @ np.array([sx * 0.14, 0, 0]), (0.24, 0.5, 0.3), M @ rot_matrix(8, 0, -sx * 20)), k=0.1)
        f.add(Ellipsoid(e - M @ np.array([sx * 0.06, 0, 0]), (0.24, 0.34, 0.2), M @ rot_matrix(8, 0, -sx * 20)), k=0.02)
        f.add(_limb([e + M @ np.array([sx * 0.12, 0.35, -0.02]), e + M @ np.array([sx * 0.3, 0.8, -0.12]), e + M @ np.array([sx * 0.32, 1.15, 0.0])], [0.12, 0.12, 0.08], 3), k=0.06)
        f.sub(Ellipsoid(L(sx * 0.3, -4.62, -1.85), (0.14, 0.12, 0.2), M), k=0.05)
        # lip line, running with the curve of the snout
        lip = []
        for i in range(2, 22):
            q0, q1 = sq[i], sq[min(i + 1, len(sq) - 1)]
            dn = _n(np.cross(M[:, 0], q1 - sq[i - 1]))
            dn = dn if dn[2] < 0 else -dn
            tp = f.surface_point(q0, _n(sx * M[:, 0] + 0.45 * dn), t_max=2.0)
            if tp is not None:
                lip.append(tp)
        f.sub(Tube(lip, [0.085] * len(lip), exact=True), k=0.08)
        # ears
        EM = M @ rot_matrix(-3, sx * 9, 0) @ rot_matrix(0, 0, sx * 32)
        f.add(_ear(L(sx * 0.62, 0.25, 0.62), EM @ np.diag([1.0, -1.0, 1.0]), config.fdm_pick(0.86, 1.25)), k=0.3)
    # ---- broad collar: the surface raised in bead rows between two planes across the neck
    ax = _n(np.array([0, -0.42, 1.0]))
    o = P(0, -0.62, 9.6)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.9
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    q = np.stack([Xb - o[0], Yb - o[1], Zb - o[2]], 1)
    w = q @ ax
    u1 = q @ np.array([1.0, 0, 0])
    u2 = q @ np.cross(ax, (1.0, 0, 0))
    ang = np.arctan2(u1, -u2)
    rho = np.sqrt(u1 ** 2 + u2 ** 2)
    near = rho < 3.4
    w = w - 0.55 * (rho - 1.35)  # the rows lie on a cone, so the lower ones spread over the chest and shoulders
    lift = np.zeros_like(w)
    for j, (w0, n, hw) in enumerate(((0.95, 22, 0.24), (0.32, 26, 0.3), (-0.42, 28, 0.34), (-1.12, 24, 0.3))):
        prof = np.sqrt(np.clip(1 - ((w - w0) / hw) ** 2, 0, 1))
        bead = 0.62 + 0.38 * np.abs(np.cos(ang * n / 2.0))
        lift = np.maximum(lift, (0.15 + 0.02 * j) * prof * bead)
    plate = 0.07 * np.clip((1.3 - np.abs(w - 0.0)) / 0.12, 0, 1)
    lift = np.where(near, np.maximum(lift, plate), 0)
    f.d[band] = (f.d[band] - lift).astype(np.float32)
    # ---- stiff tail with a fletched fork
    tl = [P(0, 5.6, 1.7), P(0, 6.4, 3.2), P(0, 6.75, 6.0), P(0, 7.0, 9.4)]
    f.add(_limb(tl, [0.72, 0.5, 0.42, 0.42]), k=0.5)
    te = tl[-1]
    for sx in (-1, 1):
        f.add(_limb([te + (0, 0, -0.5), te + (sx * 0.5, 0.05, 0.75), te + (sx * 1.15, 0.12, 2.1)], [0.42, 0.42, rf(0.34)], 4), k=0.12)
        for j in range(4):  # barbs
            b = te + np.array([sx * 0.2, 0, -1.9 + 0.55 * j])
            f.add(_limb([b, b + (sx * 0.4, 0.05, 0.2), b + (sx * 0.72, 0.1, 0.62)], [0.34, rf(0.28), rf(0.2)], 3), k=0.1)
    f.d = np.maximum(f.d, np.broadcast_to(pt - 0.35 - Zg, f.d.shape)).astype(np.float32)
    # ---- plinth
    pl = Field((-6.0, -7.2, H - 0.7), (6.0, 9.0, pt + 0.4), f.h)
    _plinth(pl, H, pt, seed)
    # ---- snake under the right forepaw, hanging over the front edge
    sp = spline([P(1.2, -4.7, 0.35), P(0.1, -4.0, 0.36), P(-0.4, -3.1, 0.4), P(-1.3, -2.9, 0.42), P(-2.4, -3.2, 0.4), P(-3.2, -4.2, 0.4), P(-2.9, -5.6, 0.36),
                 P(-2.5, -6.5, 0.25), P(-2.6, -6.95, -0.6), P(-3.0, -6.95, -1.7), P(-2.6, -6.85, -2.6)], 6)
    rs = np.interp(np.linspace(0, 1, len(sp)), [0, 0.12, 0.45, 0.8, 1], [0.4, 0.45, 0.52, 0.46, rf(0.34)])
    f.add(Tube(np.array(sp), rs, exact=True), k=0.04)
    for i in range(3, len(sp) - 2, 2):  # belly-band rings
        t = _n(sp[i + 1] - sp[i - 1])
        f.add(Torus(sp[i], t, rs[i] * 0.95, 0.09), k=0.05)
    hd = np.array(sp[0])
    dn = _n(hd - np.array(sp[2]))
    uu, vv, ww = frame(dn)
    SM = np.stack([uu, vv, ww], 1)
    f.add(Ellipsoid(hd + dn * 0.45 + (0, 0, 0.12), (0.62, 0.36, 0.85), SM), k=0.12)
    f.sub(Cone(hd + dn * 1.4 + (0, 0, 0.1), hd + dn * 0.55 + (0, 0, 0.1), 0.12, 0.05), k=0.04)
    if config.FDM:  # toes, snout tip, tail and snake to 1 mm and over
        f.d -= 0.11
    m = f.to_manifold() + pl.to_manifold()
    # ---- sand and a snapped was-sceptre
    g = Field((-R_top, -R_top, H - 0.6), (R_top, R_top, H + 4.0), config.vox(0.09))
    g.add(_sand(H, R_top, seed))
    r0 = config.r_haft(0.42)
    a0, a1 = np.array([6.0, -6.0, H + 0.75]), np.array([7.9, -1.0, H + 1.35])
    g.add(Tube([a0, a1], [r0, r0]), k=0.08)
    d = _n(a1 - a0)
    sd = _n(np.cross(d, (0, 0, 1.0)))
    g.add(_limb([a0 + d * 0.1, a0 - d * 0.35 - sd * 0.7, a0 + d * 0.15 - sd * 1.6 - (0, 0, 0.15)], [0.5, 0.52, rf(0.32)], 4), k=0.1)  # the animal head of the sceptre
    g.add(_limb([a0, a0 - d * 0.7 + sd * 0.25, a0 - d * 1.35 + sd * 0.35], [0.36, rf(0.32), rf(0.28)], 3), k=0.08)
    for j in range(3):
        g.add(Torus(a0 + d * (0.7 + 0.45 * j), d, r0, 0.13), k=0.03)
    b0 = np.array([-6.9, -5.0, H + 0.55])
    bd = _n(np.array([0.55, -0.9, 0.0]))
    g.add(Tube([b0, b0 + bd * 3.0], [r0, r0]), k=0.08)  # the broken-off butt, with its two-pronged foot
    for s_ in (-1, 1):
        g.add(Cone(b0 + bd * 2.9, b0 + bd * 3.7 + np.cross(bd, (0, 0, 1.0)) * s_ * 0.5, r0, rf(0.3)), k=0.06)
    for x, y, r in ((-8.8, 0.8, 0.8), (-7.4, 4.9, 0.6), (-9.0, 2.5, 0.45), (3.0, -9.3, 0.6)):  # chips from the plinth
        g.add(Box((x, y, H + 0.45), np.array([r, r * 0.75, r * 0.6]), 0.08, rot_matrix(18, 14, 40 * x)), k=0.05)
    Xg, Yg, Zg2 = g.grid()
    g.d = np.maximum(g.d, (H - 0.5) - np.broadcast_to(Zg2, g.d.shape)).astype(np.float32)
    g.d = np.maximum(g.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.2)).astype(np.float32)
    HEAD_TOP = float(c[2] + 1.05 - H)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + g.to_manifold() + m


def measure_height(m):
    """Top of the skull above the base top (ears excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/set_animal.py",
#  "items": [
#   {"id": "detail:set_animal", "name": "Set animal", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 16.0, "preview": "dnd-minis/previews/detail/set_animal.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["desert", "temple"],
#     "features": ["black", "canine body", "forked tail", "long curved snout", "square-topped ears"],
#     "gear": ["broad collar", "plinth"],
#     "origin": ["egyptian"],
#     "pose": ["seated, snake underpaw"],
#     "race": ["set animal"],
#     "role": ["sacred beast"],
#     "weapons": ["bite"]}}
#  ]}
# ///
