"""Jinni of the Brass Jar, Large, 50 mm base: the jinni of Arabian folklore that a fisherman hauls up in his net, sealed in
a brass jar, in the One Thousand and One Nights; here a sea-jinni, loosed with the water he was sunk in.

The jar lies on a rock with the net still round it and its lead stopper, stamped with the seal of Solomon, beside it;
the sea it held pours out of the mouth, turns upward in a waterspout and becomes the jinni from the hips up.
- Head: scowling brow, broad flat nose, webbed ears, a rayed fin from the brow to the nape, a circlet with a pearl, a
  beard and moustache of running water in locks with curled ends.
- Body: heavy chest and belly, overlapping scales on the back, flanks and upper arms, a finned spine, scallop shells
  on the shoulders, a twisted cord with a shell clasp at the waist, bracers with a fin on each forearm.
- Right hand on a ship's anchor carried flukes up as a weapon, a broken chain on its ring; the left holds up a globe of
  water with a fish leaping out of it.
- Below the hips: breaking claws of foam, then a twisting column of ridged water with a fish riding up the back.

FDM: thicker fins, claws, lock tips, chain and net, surfaces grown by 0.12 mm; no strand grooves or pupils.

In the tale he rises as smoke; the water body, fins and anchor are this sculpt's own. No SRD stat block.

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Noise2, Noise3, OpList, Sphere, rot_matrix, smax
from detailed.canine import _basis, _n
from detailed.folk import Torus
from detailed.frost_giant import _hull
from detailed.human import arm_ops, fist_ops, solve_pose, torso_ops
from detailed.mezzoloth import _local
from detailed.undead import Tube, spline

META = {"name": "Jinni of the Brass Jar", "diam": 50.0, "size": "L", "height": 48.0, "color": (72, 138, 158)}
TAGS = {"category": "monster", "race": "jinni", "creature_type": "elemental", "role": "freed prisoner",
        "weapons": ["anchor"], "gear": ["circlet", "shell clasp", "shell shoulder plates", "bracers", "brass jar", "fishing net"],
        "armor": "none",
        "features": ["waterspout body", "webbed ears", "head fin", "scales", "water beard", "globe of water", "fish"],
        "pose": "rising from an unsealed jar, right hand on an anchor held flukes up, left hand holding up a globe of water"}
HEAD_TOP = None
UP = np.array([0, 0, 1.0])


def _scales(u, v, w):
    """Overlapping fish scales, width w, rows running down -v: height 0..1, highest at each scale's free edge."""
    best = None
    rh = w * 0.62
    row = np.floor(v / rh)
    for dr in (0, 1):  # this row, then the row above, whose free edges overlap this one
        r_ = row + dr
        x = u / w + 0.5 * (r_ % 2)
        x = (x - np.floor(x) - 0.5) * w
        y = v - (r_ + 0.5) * rh
        rad = np.sqrt(x * x + (y - 0.12 * w) ** 2) / (0.62 * w)
        hgt = np.where(rad < 1, 0.45 + 0.55 * np.clip(rad, 0, 1) ** 2, 0.0) * np.clip((1 - rad) / 0.14, 0, 1)
        best = hgt if best is None else np.maximum(best, hgt)
    return best


def _fin(c, spread, ray, L, a0, a1, n, t, notch=0.2, inner=0.0):
    """Webbed fin: a flat fan at c in the plane of `ray` (angle 0) and `spread` (90 degrees); n rays stand proud of
    the web and out of its rim. L: length, or a function of the angle's fraction 0..1."""
    x = _n(ray)
    y = _n(np.asarray(spread, float) - x * float(np.dot(spread, x)))
    M = np.stack([x, y, np.cross(x, y)], 1)
    Lf = L if callable(L) else (lambda q: L + 0 * q)
    a0, a1 = math.radians(a0), math.radians(a1)
    if config.FDM:
        t, notch = t * 1.15, notch * 0.55
    ray_h = config.fdm_pick(0.26, 0.28)
    fp_edge = config.fdm_pick(0.5, 0.65)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        r, a = np.sqrt(X * X + Y * Y) + 1e-6, np.arctan2(Y, X)
        q = np.clip((a - a0) / (a1 - a0), 0, 1)
        g = q * (n - 1)
        near = np.abs(g - np.round(g)) * abs(a1 - a0) / (n - 1) * r
        rim = Lf(q) * (1 - notch * np.sin(math.pi * (g - np.floor(g))) ** 0.8)
        th = 0.5 * t * (1.25 - 0.3 * np.clip(r / Lf(q), 0, 1)) + ray_h * np.clip(1 - (near / 0.42) ** 2, 0, 1)
        off = np.maximum(a0 - a, a - a1) * r
        e_ = fp_edge
        th = th * np.sqrt(np.clip(1 - (np.maximum(off, 0) / e_) ** 2, 0.05, 1))
        d = np.maximum(np.abs(Z) - th, np.maximum(np.maximum(r - rim, off - e_), inner - r))
        return d * 0.75
    Lm = float(np.max(Lf(np.linspace(0, 1, 30)))) + 0.8
    c = np.asarray(c, float)
    return Func(_local(c, M, fn), c - Lm, c + Lm)


def _fish(f, c, d, up, L, bend=0.0, k=0.12):
    """Small fish at c swimming along d, curved sideways by `bend`."""
    d = _n(d)
    up = _n(np.asarray(up, float) - d * float(np.dot(up, d)))
    s = np.cross(d, up)
    at = lambda t: np.asarray(c, float) + d * L * t + s * bend * L * (t * t - 0.1)  # noqa: E731
    Q = [at(t) for t in np.linspace(0.5, -0.36, 9)]
    w = np.array([0.05, 0.115, 0.165, 0.185, 0.18, 0.155, 0.12, 0.085, 0.065]) * L
    f.add(Tube(Q, np.maximum(w, config.fdm_pick(0.34, 0.52)).tolist(), exact=True), k)
    t = config.fdm_pick(0.62, 1.05)
    back = _n(at(-0.4) - at(-0.3))
    f.add(_fin(at(-0.33), up, back, lambda q: L * (0.2 + 0.17 * np.abs(2 * q - 1)), -48, 48, 5, t, 0.1), 0.08)
    f.add(_fin(at(0.1), back, up, lambda q: L * (0.33 - 0.1 * q), -10, 62, 4, t, 0.12), 0.08)
    for sg in (-1, 1):
        f.add(Sphere(at(0.36) + s * sg * 0.105 * L + up * 0.045 * L, 0.05 * L + 0.05), 0.02)


def build(seed=1001):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp, fdm = config.fdm_pick, config.FDM
    h = config.vox(0.165)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    nz, n1, n2 = Noise3(1.0, seed), Noise2(7.0, seed + 1), Noise2(2.2, seed + 2)
    pose = dict(scale=1.8, pelvis=(0.6, 2.0, Z(22.0)), pelvis_rot=(3, 0, 6), chest_rot=(-5, 3, -10), head_rot=(9, -3, 8),
                head_scale=1.02, span_mul=1.16, ankle={-1: (-2.0, 2.0, Z(8.0)), 1: (2.0, 2.0, Z(8.0))},
                hand={-1: (-16.2, -6.2, Z(31.0)), 1: (15.6, -7.6, Z(37.2))},
                elbow_pole={-1: (-0.9, 0.7, -0.5), 1: (0.7, 0.5, -1.0)})
    J = solve_pose(pose)
    s, hs, Rc, Rp, Rh = J["s"], J["hs"], J["Rc"], J["Rp"], J["Rh"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    Pp = lambda q: J["pelvis"] + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    P = lambda q: J["head"] + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    E = lambda q, r, M=None: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh if M is None else Rh @ M)  # noqa: E731
    Ec = lambda q, r, M=None: Ellipsoid(Pc(q), np.asarray(r, float) * s, Rc if M is None else Rc @ M)  # noqa: E731
    f = Field((-R - 0.5, -R - 0.5, H - 0.7), (R + 0.5, R + 0.5, Z(61.0)), h)
    X, Y, Zg = f.grid()

    # ---- torso: a heavy chest over a solid belly
    ops = torso_ops(J, belly=0.55, chest_mul=1.2)
    ops.append(("add", Ec((0, 0.9, 2.6), (2.6, 1.6, 1.6)), 1.0))
    for sx in (-1, 1):
        ops += [("add", Ec((sx * 1.62, -1.62, 0.9), (1.8, 0.95, 1.3), rot_matrix(0, sx * 12, 0)), 0.5),
                ("add", Ec((sx * 3.1, 0.0, -0.4), (0.95, 1.6, 2.3)), 0.6)]
        for i in range(3):  # serratus
            ops.append(("add", Ec((sx * (2.75 - 0.08 * i), -1.4, -0.75 - 0.8 * i), (0.75, 0.5, 0.36), rot_matrix(0, sx * 28, 0)), 0.35))
    ops.append(("add", Ellipsoid(Pp((0, -0.75, 2.5)), np.array([2.45, 1.95, 2.0]) * s, Rp), 0.8))  # belly
    f.apply_ops(ops)
    f.sub(Tube([Pc((0, -3.3, 2.1)), Pc((0, -3.1, 0.6)), Pc((0, -2.75, -0.8))], [0.45, 0.55, 0.3]), k=0.4)
    nv = f.surface_point(Pp((0, 0, 2.0)), Rp @ np.array([0, -1.0, 0]), t_max=9.0)
    f.sub(Sphere(nv - UP * 0.1, 0.5), k=0.25)
    # bare arms
    ao = OpList()
    ao.ops += arm_ops(J, -1, sleeve=1.16) + arm_ops(J, 1, sleeve=1.16)
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(el - sh)
        fr = _n(np.cross(np.cross(ax, _n(wr - el)), ax))
        M = np.stack([np.cross(fr, ax), fr, ax], 1)
        ln = float(np.linalg.norm(el - sh))
        ao.add(Ellipsoid(sh + ax * ln * 0.55 + fr * 1.05, (1.6, 1.55, 3.0), M), 0.25)
        for o in (-0.7, 0.7):
            ao.add(Ellipsoid(sh + ax * ln * 0.5 - fr * 1.1 + M[:, 0] * o, (1.25, 1.3, 3.2), M), 0.25)
        ao.add(Ellipsoid(sh + ax * 0.6 + np.array([sx * 0.4, 0, 0.3]), (2.7, 2.6, 3.0), M), 0.4)
        fa = _n(wr - el)
        Mf = np.stack([_n(np.cross(fr, fa)), _n(fr - fa * (fr @ fa)), fa], 1)
        for o in (-0.8, 0.8):
            ao.add(Ellipsoid(el + fa * 2.7 + Mf[:, 0] * o, (1.2, 1.5, 2.8), Mf), 0.25)
    f.apply_ops(ao.ops)

    # ---- scales on the back, the flanks and the outside of the upper arms
    amp = fp(0.3, 0.34)
    Xb, Yb, Zb = np.broadcast_arrays(X, Y, Zg)
    band = (np.abs(f.d) < 1.0) & (Zb > Z(19)) & (Zb < Z(41))
    q = np.stack([Xb[band], Yb[band], Zb[band]], 1)
    lc = (q - J["chest"]) @ Rc
    th = np.arctan2(lc[:, 0], lc[:, 1])  # 0 down the spine
    back = np.clip((1.95 - np.abs(th)) / 0.3, 0, 1)
    arm = np.zeros(len(q))
    pat = _scales(th * 5.6, lc[:, 2], fp(1.75, 2.1))
    for sx in (-1, 1):
        sh, el = J[("sh", sx)], J[("elbow", sx)]
        ax = _n(el - sh)
        M = _basis(ax, np.array([sx * 1.0, 0.5, 0.3]))
        la = (q - sh) @ M
        near = (np.hypot(la[:, 0], la[:, 1]) < 4.0) & (la[:, 2] > -0.5) & (np.abs(lc[:, 0]) > 6.3)
        an = np.arctan2(la[:, 0], la[:, 1])
        w = np.clip((1.75 - np.abs(an)) / 0.35, 0, 1) * np.clip((8.6 - la[:, 2]) / 1.5, 0, 1)
        pat[near] = _scales(an * 2.6, -la[:, 2], fp(1.6, 2.0))[near]
        arm[near] = w[near]
        back[near] = 0
    f.d[band] -= (amp * pat * np.maximum(back, arm)).astype(np.float32)

    # ---- finned spine
    sp = []
    for z in np.linspace(3.1, -3.4, 9):
        p = f.surface_point(Pc((0, 0, z)), Rc @ np.array([0, 1.0, 0]), t_max=9.0)
        sp.append(p)
    for i, p in enumerate(sp):
        L_ = 3.3 - 1.7 * abs(i - 3) / 5
        d = _n(Rc @ np.array([0, 1.0, 0.75]))
        f.add(Cone(p - d * 0.9, p + d * L_, fp(0.55, 0.68), fp(0.32, 0.52)), k=0.15)
        if i:
            a, La = sp[i - 1], 3.3 - 1.7 * abs(i - 4) / 5
            for u in np.linspace(0, 1, 6):  # web between the spines
                b0 = a + (p - a) * u
                f.add(Cone(b0 - d * 0.8, b0 + d * (La + (L_ - La) * u) * (0.8 - 0.22 * math.sin(math.pi * u)), fp(0.34, 0.54)), k=0.1)

    # ---- waterspout: a twisting column of ridged water, swaying from the jar up to the hips
    zs = np.array([-1.0, 1.0, 3.5, 7.0, 11.0, 15.0, 18.5, 21.5, 24.0])
    rs = np.array([11.0, 8.6, 5.9, 4.5, 4.5, 5.2, 5.9, 6.0, 5.0])
    cx = np.array([1.5, 1.5, 1.7, 2.2, 2.3, 1.7, 1.0, 0.6, 0.6])
    cy = np.array([2.5, 2.5, 2.5, 2.7, 3.1, 3.0, 2.4, 2.0, 2.0])
    zz = np.linspace(-1, 24, 126)
    smooth = lambda v: np.convolve(np.pad(np.interp(zz, zs, v), 9, mode="edge"), np.hanning(21)[1:-1] / np.hanning(21).sum(), "valid")  # noqa: E731
    r_t, x_t, y_t = smooth(rs), smooth(cx), smooth(cy)
    n3 = Noise3(3.0, seed + 5)

    def spout(X, Y, Zz):
        X, Y, Zz = np.broadcast_arrays(X, Y, Zz)
        z = Zz - H
        dx, dy = X - np.interp(z, zz, x_t), Y - np.interp(z, zz, y_t)
        r, a = np.hypot(dx, dy), np.arctan2(dy, dx)
        w = 0.55 * n3(X, Y, Zz * 0.5)
        ph = a + 0.26 * z + w
        rid = 1.0 * np.clip(1 - np.sqrt(np.sin(2.0 * ph) ** 2 + 0.03), 0, 1) ** 1.3 + 0.5 * np.clip(1 - np.sqrt(np.sin(4.5 * ph + 0.12 * z + 1.0) ** 2 + 0.06), 0, 1) ** 1.2
        fine = fp(0.16, 0.0) * np.sin(17 * ph + 2 * w)
        return smax((r - np.interp(z, zz, r_t) - rid * np.clip(0.55 + 0.05 * z, 0, 1.05) - fine + 0.5) * 0.7, z - 23.5, 0.8)
    f.add(Func(spout, (-13, -12, H - 0.6), (16, 16, Z(24.0))), k=0.9)

    col = lambda z: np.array([np.interp(z, zz, x_t), np.interp(z, zz, y_t), Z(z)])  # noqa: E731
    # loose ropes of water winding up round it, their ends breaking away in a curl
    for a0, z0, z1, turn, r0 in ((0.3, 1.0, 14.5, 3.9, 1.25), (2.4, 0.5, 18.0, 4.4, 1.25), (4.5, 1.5, 11.0, 3.3, 1.2)):
        pts = []
        for t in np.linspace(0, 1, 16):
            z = z0 + (z1 - z0) * t
            a = a0 + turn * t
            o = np.interp(z, zz, r_t) - 0.05 + 1.6 * max(0, t - 0.75) / 0.25
            pts.append(col(z) + np.array([math.cos(a), math.sin(a), 0]) * o)
        a = a0 + turn
        o, tn = np.array([math.cos(a), math.sin(a), 0]), np.array([-math.sin(a), math.cos(a), 0])
        e = pts[-1]
        pts += [e + o * 1.2 + tn * 1.6 + UP * 0.2, e + o * 1.9 + tn * 1.9 - UP * 1.2, e + o * 1.2 + tn * 1.5 - UP * 2.1]
        Q = spline(pts, 4)
        f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.6, 0.85, 1], [r0, r0, 0.85, fp(0.4, 0.62)]).tolist(), exact=True), k=1.3)

    # breaking claws of foam where the body leaves the water
    for row, (n, z0, r0, sc) in enumerate(((11, 16.6, 5.4, 1.1), (12, 18.9, 5.7, 0.92))):
        for i in range(n):
            a = 2 * math.pi * (i + 0.5 * row) / n + rng.uniform(-0.1, 0.1)
            o, tn = np.array([math.cos(a), math.sin(a), 0]), np.array([-math.sin(a), math.cos(a), 0])
            l_ = sc * rng.uniform(0.85, 1.2)
            b = col(z0) + o * r0
            pts = [b - o * 0.8 - UP * 1.6 - tn * 0.8, b + o * 0.7 * l_ + UP * 0.7 * l_, b + o * 2.0 * l_ + UP * 2.2 * l_ + tn * 0.7,
                   b + o * 3.5 * l_ + UP * 2.4 * l_ + tn * 1.3, b + o * 4.1 * l_ + UP * 1.3 * l_ + tn * 1.6, b + o * 3.5 * l_ + UP * 0.6 * l_ + tn * 1.6]
            Q = spline(pts, 4)
            f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.4, 0.75, 1], [1.5 * l_, 1.15 * l_, 0.72 * l_, fp(0.32, 0.58)]).tolist(), exact=True), k=0.45)

    # ---- belt: a twisted cord with a scallop clasp
    bc = Pp((0, 0, 1.25))
    for ph in (0, math.pi):
        ring = []
        for a in np.linspace(0, 2 * math.pi, 97):
            d = Rp @ np.array([math.sin(a), -math.cos(a), 0])
            g = f.surface_point(bc, d, t_max=9.5) if abs(a) < 7 else None
            w = 12 * a + ph
            ring.append((np.linalg.norm(g - bc) if g is not None else 5.6, d, w))
        rad = np.array([r_[0] for r_ in ring])
        rad = np.minimum(rad, 6.6)
        rad = np.convolve(np.r_[rad[-7:-1], rad, rad[1:7]], np.ones(13) / 13, "valid")
        f.add(Tube([bc + d * (r_ + 0.2 + 0.38 * math.cos(w)) + UP * (0.5 * math.sin(w)) for r_, (_x, d, w) in zip(rad, ring)], [0.62] * 97), k=0.04)

    def shell(c, up, out, L, k=0.05):
        """Scallop shell: a domed fan with radiating ribs, its hinge at c, opening along `up`."""
        up, out = _n(up), _n(out)
        out = _n(out - up * float(out @ up))
        M = np.stack([np.cross(up, out), up, out], 1)
        ribs = 9

        def fn(x, y, z):
            r, a = np.sqrt(x * x + (y + 0.0) ** 2) + 1e-6, np.arctan2(x, y)
            q = np.clip(r / L, 0, 1.2)
            g = a / 1.25 * ribs / 2
            rib = np.abs(np.cos(math.pi * g))
            rim = L * (1.0 - 0.1 * (1 - rib)) * np.cos(np.clip(a, -1.4, 1.4) * 0.45)
            dome = 0.34 * L * (1 - 0.95 * np.clip(q, 0, 1.1) ** 2) + fp(0.3, 0.26) * rib * np.clip(q * 2, 0, 1) + 0.12 * np.sin(q * 16)
            return np.maximum(np.maximum(z - dome, dome - fp(1.0, 1.5) - z), np.maximum(r - rim, (np.abs(a) - 1.35) * r - 0.4)) * 0.7
        f.add(Func(_local(c, M, fn), np.asarray(c) - L * 1.2, np.asarray(c) + L * 1.2), k=k)
        f.add(Ellipsoid(np.asarray(c) + out * 0.35, np.array([0.34 * L, 0.2 * L, 0.24 * L]), M), k=0.08)

    front = Rp @ np.array([0, -1.0, 0])
    p = f.surface_point(bc, front, t_max=9.5)
    shell(p - UP * 1.7 + front * 0.5, UP, front, 3.6)
    # shell shoulder plates over a second, larger one
    for sx in (-1, 1):
        sh, el = J[("sh", sx)], J[("elbow", sx)]
        ax = _n(el - sh)
        out = _n(np.array([sx * 0.75, -0.15, 1.0]))
        dn = _n(ax * 0.5 + np.array([sx * 0.8, -0.1, -0.35]))
        c = sh + out * 2.0 - dn * 2.6
        shell(c + dn * 1.7 - out * 0.35, dn, out, 6.0)
        shell(c, dn, out, 5.2)

    # ---- bracers with a fin on each forearm
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(wr - el)
        ln = float(np.linalg.norm(wr - el))
        a_, b_ = el + ax * ln * 0.42, el + ax * ln * 0.95
        f.add(Cone(a_, b_, 2.1, 1.65), k=0.0)
        for t, r_ in ((0.0, 2.15), (0.5, 1.9), (1.0, 1.72)):
            f.add(Torus(a_ + (b_ - a_) * t, ax, r_, 0.42), k=0.08)
        o = _n(np.array([sx * 0.75, 0.75, -0.1]))
        o = _n(o - ax * (o @ ax))
        f.add(_fin(el + ax * ln * 0.66 + o * 0.9, o, -ax, lambda q: 6.6 - 2.3 * q, 14, 100, 6, fp(0.62, 1.1), 0.18), k=0.12)

    # ---- the anchor, its ring end in the sea, and the hand round it
    hr = J[("hand", -1)]
    ta = np.array([-13.6, -7.8, Z(0.0)])
    ax = _n(hr - ta)
    sw = np.array([1.0, -0.25, 0])
    sw = _n(sw - ax * float(sw @ ax))
    nw = np.cross(ax, sw)
    A = lambda a, b=0.0, c=0.0: ta + ax * a + sw * b + nw * c  # noqa: E731
    f.add(Cone(A(-0.6), A(38.0), fp(0.68, 0.74), 0.72), k=0.0)
    f.add(Cone(A(38.0), A(53.0), 0.72, 1.15), k=0.05)
    f.add(Cone(A(52.6), A(54.4), 1.5, 0.75), k=0.25)  # the crown
    for g in (-1, 1):
        arc = [A(53.0), A(52.4, g * 2.2), A(50.4, g * 4.4), A(47.4, g * 5.7), A(45.6, g * 6.0)]
        Q = spline(arc, 6)
        f.add(Tube(Q, np.linspace(1.15, 0.7, len(Q)).tolist()), k=0.25)
        # fluke: a pointed palm on the inside of the arm's end
        M = np.stack([nw, sw * g, np.cross(nw, sw * g)], 1)
        zs_ = 1.0 if M[:, 2] @ ax > 0 else -1.0

        def palm(x, y, z, zs_=zs_):
            z = z * zs_
            hw = np.interp(z, [-3.0, -1.2, 0.0, 3.0], [0.25, 1.75, 1.9, 0.35])
            return np.maximum(np.maximum(np.abs(x) - hw, np.abs(y) - fp(0.5, 0.65)), np.abs(z) - 2.9) * 0.8
        c = A(47.0, g * 5.0)
        f.add(Func(_local(c, M, palm), c - 3.6, c + 3.6), k=0.12)
    f.add(Cone(A(11.0, 0, -4.2), A(11.0, 0, 4.2), 0.72), k=0.08)  # the stock
    for g in (-1, 1):
        f.add(Sphere(A(11.0, 0, g * 4.4), 1.05), k=0.08)
    f.add(Ellipsoid(A(11.0), (1.25, 1.25, 1.25)), k=0.1)
    # the broken chain, wound round the shank from the ring up
    for i in range(9):
        a = 1.15 * i
        o = sw * math.cos(a) + nw * math.sin(a)
        tn = nw * math.cos(a) - sw * math.sin(a)
        d = _n(tn * 1.35 + ax * 0.9)
        c = A(2.6 + 0.82 * i) + o * 1.05
        n_ = o if i % 2 else _n(np.cross(d, o))
        f.add(Tube([c + d * 0.85 * math.cos(t) + np.cross(n_, d) * 0.55 * math.sin(t) for t in np.linspace(0, 2 * math.pi, 15)], [fp(0.33, 0.46)] * 15), k=0.05)
    f.add(Cone(J[("wrist", -1)], hr + _n(J[("wrist", -1)] - hr) * 0.8, 0.8 * s, 0.68 * s), k=0.4)
    fb, fd = fist_ops(hr, ax, _n(hr - J[("elbow", -1)]) * 0.2 + np.array([-1.0, 0.2, 0.0]), s=1.85, rh=0.6)
    f.apply_ops(fb + fd)

    # ---- the open left hand under a globe of water
    hl = J[("hand", 1)]
    gr = 3.9
    gc = hl + np.array([0.3, -0.5, gr + 0.75])
    f.add(Cone(J[("wrist", 1)], hl, 0.8 * s, 0.66 * s), k=0.4)
    fw = _n(np.array([0.25, -1.0, 0.05]))
    sd = np.array([-fw[1], fw[0], 0.0])
    f.add(Ellipsoid(hl + fw * 0.2, (1.95, 0.95, 1.9), np.stack([sd, UP, -fw], 1)), k=0.5)
    for i, (a, l_) in enumerate(((-0.62, 0.92), (-0.2, 1.02), (0.2, 1.0), (0.6, 0.88), (-1.75, 0.8))):  # fingers cupping it
        d = fw * math.cos(a) + sd * math.sin(a)
        pts = [hl + d * 0.6, hl + d * 2.2 * l_ + UP * 0.05, hl + d * 3.6 * l_ + UP * 1.0, hl + d * 4.35 * l_ + UP * 2.3]
        Q = spline(pts, 4)
        f.add(Tube(Q, np.linspace(0.7, fp(0.45, 0.6), len(Q)).tolist()), k=0.14)
    tilt = _n(np.array([0.35, -0.25, 1.0]))
    e1 = _n(np.cross(tilt, (0, 1.0, 0)))
    e2 = np.cross(tilt, e1)

    def globe(X, Y, Zz):
        dx, dy, dz = X - gc[0], Y - gc[1], Zz - gc[2]
        r = np.sqrt(dx * dx + dy * dy + dz * dz) + 1e-6
        t = (dx * tilt[0] + dy * tilt[1] + dz * tilt[2]) / r
        a = np.arctan2(dx * e2[0] + dy * e2[1] + dz * e2[2], dx * e1[0] + dy * e1[1] + dz * e1[2])
        return (r - gr - 0.13 * np.sin(4 * a + 6.0 * t + 0.6 * np.sin(2 * a)) * np.clip(1.25 - t * t, 0, 1)) * 0.85
    f.add(Func(globe, gc - gr - 0.8, gc + gr + 0.8), k=0.12)
    top = gc + tilt * (gr - 0.3)
    _fish(f, top + UP * 2.7 - np.array([0.5, 0, 0]), np.array([-0.62, -0.1, 0.8]), np.array([0.8, 0.0, 0.6]), 7.0, bend=0.35, k=0.12)
    for i in range(7):  # the splash it leaves
        a = 2 * math.pi * i / 7
        o = e1 * math.cos(a) + e2 * math.sin(a)
        l_ = rng.uniform(0.8, 1.25)
        Q = spline([top + o * 1.0 - tilt * 0.5, top + o * 1.6 + tilt * 0.6 * l_, top + o * 2.4 + tilt * 1.4 * l_, top + o * 3.1 + tilt * 1.2 * l_], 4)
        f.add(Tube(Q, np.linspace(0.85, fp(0.36, 0.58), len(Q)).tolist(), exact=True), k=0.35)

    # ---- head
    f.apply_ops([("add", E((0, 0.2, 0.1), (1.95, 2.2, 2.2)), 0.35), ("add", E((0, -0.7, -1.2), (1.75, 1.55, 1.55)), 0.7),
                 ("add", E((0, -1.75, 0.55), (1.5, 0.6, 0.42)), 0.35)])
    for sx in (-1, 1):
        f.add(E((sx * 1.1, -1.7, -0.6), (0.65, 0.6, 0.42)), k=0.3)
        f.sub(E((sx * 0.76, -2.34, -0.02), (0.54, 0.5, 0.36)), k=0.14)
        f.add(Sphere(P((sx * 0.74, -1.83, -0.03)), 0.37 * hs), k=0.03)
        if not fdm:
            f.sub(Sphere(P((sx * 0.72, -2.24, -0.05)), 0.13 * hs), k=0.03)
        f.add(E((sx * 0.74, -2.1, 0.27), (0.56, 0.22, 0.15), rot_matrix(0, sx * 16, 0)), k=0.07)
        f.add(E((sx * 0.74, -2.06, -0.34), (0.5, 0.2, 0.13)), k=0.07)
        f.add(Tube(spline([P((sx * 0.26, -2.42, 0.36)), P((sx * 0.9, -2.45, 0.78)), P((sx * 1.7, -1.85, 1.0))], 4), np.linspace(0.62, 0.4, 9).tolist()), k=0.1)
        f.add(Sphere(P((sx * 0.46, -2.38, -0.72)), 0.36 * hs), k=0.14)  # broad nostrils
        # webbed ears
        r_ = Rh @ np.array([sx * 1.0, 0.45, 0.35])
        f.add(_fin(P((sx * 1.5, 0.15, -0.35)), Rh @ np.array([0, 0.25, -1.0]), r_, lambda q: 6.2 - 2.6 * q, -30, 62, 6, fp(0.62, 1.1), 0.22), k=0.15)
    f.add(Cone(P((0, -2.1, 0.25)), P((0, -2.62, -0.62)), 0.36 * hs, 0.48 * hs), k=0.16)
    f.add(E((0, -2.15, -1.75), (0.75, 0.4, 0.26)), k=0.1)
    f.sub(Cone(P((-0.6, -2.55, -1.47)), P((0.6, -2.55, -1.47)), 0.15 * hs), k=0.08)
    # rayed fin from brow to nape
    f.add(_fin(P((0, 0.35, 0.2)), Rh @ np.array([0, 1.0, 0]), Rh @ np.array([0, -0.32, 1.0]), lambda q: 9.4 - 0.6 * q - 2.6 * q * q, 0, 122, 10,
               fp(0.66, 1.15), 0.16), k=0.2)
    # circlet with a pearl
    cn = Rh @ _n(np.array([0, 0.1, 1.0]))
    x1, y1 = Rh @ np.array([1.0, 0, 0]), np.cross(cn, Rh @ np.array([1.0, 0, 0]))
    cc = P((0, 0.25, 1.2))
    rr_ = lambda a: (x1 * 1.92 * math.sin(a) - y1 * 2.2 * math.cos(a)) * hs  # noqa: E731
    bandp = [cc + rr_(a) + cn * 0.9 * math.exp(-(min(a, 2 * math.pi - a) / 0.4) ** 2) for a in np.linspace(0, 2 * math.pi, 49)]
    for dz, r in ((-0.34, 0.36), (0.34, 0.36)):
        f.add(Tube([p + cn * dz for p in bandp], [r] * 49), k=0.1)
    f.add(Sphere(bandp[0] + _n(rr_(0)) * 0.35, 0.95), k=0.04)
    HEAD_TOP = float(P((0, 0.2, 2.3))[2] - H)

    # beard: locks of running water that part and curl at the ends
    strand = lambda X, Y, Zz: 0.09 * nz(X * 2.0, Y * 2.0, Zz * 0.7)  # noqa: E731
    for row, (nb, y0, z0, ln0) in enumerate(((9, -1.0, -1.3, 4.6), (8, -1.45, -1.95, 6.2), (5, -1.8, -2.35, 7.6))):
        locks = []
        for j in range(nb):
            u = -1 + 2 * j / (nb - 1)
            p = P((1.75 * u * (1 - 0.2 * row), y0 + 0.95 * u * u, z0 + 0.95 * u * u))
            o = _n(Rh @ np.array([u * 0.8, -1.0, -0.2]))
            sd_ = Rh @ np.array([1.0 if u > 0.05 else -1.0, 0, 0])
            ln = ln0 * rng.uniform(0.88, 1.1) * (1 - 0.18 * u * u)
            w = rng.uniform(0.3, 0.7)
            pts = [p, p + o * 0.9 - UP * ln * 0.25 + sd_ * w, p + o * 1.1 - UP * ln * 0.52 - sd_ * w * 0.5, p + o * 1.0 - UP * ln * 0.8 + sd_ * 0.3,
                   p + o * 1.3 - UP * ln * 0.97 + sd_ * 1.3, p + o * 1.7 - UP * ln * 0.86 + sd_ * 2.2, p + o * 1.8 - UP * ln * 0.74 + sd_ * 1.6]
            for i in range(1, len(pts)):  # lies on the chest, or on the layer before
                g = f.surface_point((pts[i][0], J["chest"][1], pts[i][2]), (0, -1.0, 0), t_max=12.0)
                if g is not None:
                    pts[i][1] = min(pts[i][1], g[1] - 0.35)
            locks.append(pts)
        for pts in locks:
            Q = spline(pts, 5)
            w = np.interp(np.linspace(0, 1, len(Q)), [0, 0.35, 0.7, 1], [0.75, 1.0, 0.72, fp(0.34, 0.56)])
            f.add(Displace(Tube(Q, w.tolist(), exact=True), strand, 0.1), k=0.04)
    for sx in (-1, 1):  # moustache, long and swept out
        Q = spline([P((sx * 0.12, -2.55, -1.12)), P((sx * 0.95, -2.5, -1.35)), P((sx * 1.75, -2.2, -1.95)), P((sx * 2.5, -2.2, -2.3)),
                    P((sx * 3.1, -2.3, -1.8)), P((sx * 2.8, -2.4, -1.3))], 5)
        f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.3, 1], [0.5, 0.68, fp(0.34, 0.55)]).tolist(), exact=True), k=0.06)

    # ---- the rock, the brass jar and its stopper
    crag = lambda X, Y, Zz: 0.2 * nz(X * 0.7, Y * 0.7, Zz * 0.9) + 0.07 * nz(X * 2.2, Y * 2.2, Zz * 2.2)  # noqa: E731
    rocks = ((-4.0, -14.6, 9.6, 6.0, 2.6, 12), (15.5, 9.8, 5.2, 4.6, 4.0, 9), (11.5, 14.5, 4.0, 3.4, 2.4, 8), (6.8, -17.8, 3.6, 3.2, 1.9, 8), (-16.5, 9.5, 4.0, 4.6, 2.6, 9))
    for (x, y, rx, ry, zt, n) in rocks:
        ns, ds = [UP, (0.12, -0.3, 1.0), (-0.25, 0.15, 1.0)], [zt, zt + 0.6, zt + 0.7]
        for i in range(n):
            a = 2 * math.pi * i / n + rng.uniform(-0.2, 0.2)
            ns.append((math.cos(a), math.sin(a), rng.uniform(0.1, 0.6)))
            ds.append(1.0 / math.hypot(math.cos(a) / rx, math.sin(a) / ry) * rng.uniform(0.92, 1.08))
        f.add(Displace(_hull((x, y, Z(0)), ns, ds, max(rx, ry) + 4), crag, 0.3), k=0.15)

    ja = _n(np.array([0.93, 0.34, 0.2]))  # the jar's axis, foot to mouth
    j0 = np.array([-10.6, -14.6, Z(5.0)])
    Mj = _basis(ja, UP)
    prof_z = np.array([-0.5, 0.0, 0.7, 1.2, 2.5, 4.5, 6.5, 8.2, 9.4, 10.2, 11.6, 12.0, 12.8, 13.1])
    prof_r = np.array([2.1, 2.3, 2.0, 1.7, 2.7, 3.55, 3.6, 2.8, 1.75, 1.45, 1.5, 2.3, 2.35, 1.9])
    net_r = fp(0.3, 0.42)

    def jar(x, y, z):
        r, a = np.hypot(x, y), np.arctan2(x, y)
        d = r - np.interp(z, prof_z, prof_r)
        for zc, w in ((3.1, 0.3), (7.9, 0.3), (10.3, 0.28)):  # raised bands
            d = d - 0.28 * np.clip(1 - ((z - zc) / w) ** 2, 0, 1)
        flute = 0.16 * np.abs(np.sin(6 * a + 1.1 * (z - 5.5))) * np.clip(1.6 - np.abs(z - 5.5), 0, 1)  # swirling gadroons
        return np.maximum((d - flute) * 0.72, np.maximum(-0.4 - z, z - 13.0))
    f.add(Func(_local(j0, Mj, jar), j0 - np.array([5, 5, 5]), j0 + ja * 13 + np.array([5, 5, 5])), k=0.05)
    for sg in (-1, 1):  # handles from shoulder to neck
        w = Mj[:, 0] * sg * 0.75 + Mj[:, 1] * 0.66
        f.add(Tube(spline([j0 + ja * 7.6 + w * 2.6, j0 + ja * 8.4 + w * 4.0, j0 + ja * 10.0 + w * 3.9, j0 + ja * 10.7 + w * 1.4], 5), [fp(0.44, 0.58)] * 16), k=0.12)
    # the net: diagonal cords over the foot half of the jar, spilling onto the rock
    knots = {}
    for sg in (-1, 1):
        for i in range(9):
            pts = []
            for t in np.linspace(0, 1, 14):
                z = -0.2 + 5.6 * t
                a = 2 * math.pi * i / 9 + sg * 1.05 * t
                r = np.interp(z, prof_z, prof_r) + 0.18
                pts.append(j0 + ja * z + (Mj[:, 0] * math.sin(a) + Mj[:, 1] * math.cos(a)) * r)
            f.add(Tube(pts, [net_r] * 14), k=0.05)
            for m in range(0, 4):
                z = -0.2 + 5.6 * (m * math.pi / 9 / 1.05)
                a = 2 * math.pi * i / 9 + sg * m * math.pi / 9
                r = np.interp(z, prof_z, prof_r) + 0.25
                knots[(m, round(math.degrees(a)) % 360)] = j0 + ja * z + (Mj[:, 0] * math.sin(a) + Mj[:, 1] * math.cos(a)) * r
    for p in knots.values():
        f.add(Sphere(p, net_r + 0.14), k=0.04)

    # the water leaving the jar's mouth and turning up into the spout
    m0 = j0 + ja * 12.2
    Q = spline([m0, m0 + ja * 2.6 + UP * 0.2, np.array([5.2, -4.6, Z(5.6)]), np.array([5.6, 0.2, Z(7.6)]), np.array([4.2, 4.0, Z(10.0)])], 7)
    f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.15, 0.5, 1], [1.75, 1.9, 2.5, 2.2]).tolist(), exact=True), k=0.7)
    for i in range(5):  # strands twisting along it
        pp = []
        for t, q_ in zip(np.linspace(0, 1, len(Q)), Q):
            a = 2 * math.pi * i / 5 + 3.2 * t
            r = np.interp(t, [0, 0.15, 0.5, 1], [1.6, 1.8, 2.4, 2.1])
            pp.append(q_ + (np.array([ja[1], -ja[0], 0]) * math.cos(a) + UP * math.sin(a)) * r)
        f.add(Tube(pp, [0.5] * len(pp)), k=0.35)

    # lead stopper with the seal, prised out and leaning on the rock
    cs = np.array([5.6, -17.2, Z(2.6)])
    ns_ = _n(np.array([0.1, -0.75, 0.75]))
    Ms = _basis(ns_, UP)
    f.add(Cone(cs - ns_ * 2.4, cs - ns_ * 1.2, 1.2, 1.5), k=0.08)
    f.add(Func(_local(cs, Ms, lambda x, y, z: np.maximum(np.hypot(x, y) - 2.35, np.abs(z) - 0.62)), cs - 3, cs + 3), k=0.05)
    f.add(Torus(cs + ns_ * 0.62, ns_, 2.1, 0.32), k=0.05)
    for sg in (0, math.pi):  # two interlaced triangles
        T = [cs + ns_ * 0.62 + (Ms[:, 0] * math.sin(sg + 2 * math.pi * i / 3) + Ms[:, 1] * math.cos(sg + 2 * math.pi * i / 3)) * 1.75 for i in range(4)]
        f.add(Tube(T, [fp(0.24, 0.32)] * 4), k=0.03)

    # ---- a fish riding up the back of the spout
    for a, z, tw, L_ in ((1.75, 9.5, 0.6, 7.8),):
        o, tn = np.array([math.cos(a), math.sin(a), 0]), np.array([-math.sin(a), math.cos(a), 0])
        d = _n(UP + tn * tw)
        _fish(f, col(z) + o * (np.interp(z, zz, r_t) + 1.5), d, tn * -np.sign(tw) + UP * 0.2, L_, bend=0.12, k=0.12)
    # branching coral and a starfish on the back rocks
    for (x, y, zt), L_ in (((15.8, 9.6, 3.6), 6.4), ((-16.8, 9.8, 2.2), 5.2)):
        for i in range(5):
            a = 2 * math.pi * i / 5 + 0.4
            b = np.array([x, y, Z(zt)])
            d = _n(np.array([0.5 * math.cos(a), 0.5 * math.sin(a), 1.0]))
            m = b + d * L_ * 0.55
            f.add(Cone(b - UP * 0.6, m, 0.75, 0.62), k=0.25)
            for sg in (-1, 1):
                e = _n(d + np.array([-math.sin(a), math.cos(a), 0]) * 0.55 * sg)
                tip = m + e * L_ * 0.38 * rng.uniform(0.8, 1.15)
                f.add(Cone(m, tip, 0.6, 0.5), k=0.2)
                f.add(Sphere(tip, fp(0.56, 0.62)), k=0.1)

    # ---- the sea, drawn into a whirl round the spout
    def sea_z(X, Y):
        w = 2.4 * n1(X, Y)
        dx, dy = X - 1.5, Y - 2.5
        r, a = np.hypot(dx, dy), np.arctan2(dy, dx)
        c1 = 1 - np.abs(np.sin(2.5 * a - 0.34 * r + 0.35 * w))
        c2 = 1 - np.abs(np.sin(0.42 * X - 0.3 * Y + w))
        rim = np.clip((np.sqrt(X * X + Y * Y) - 20.0) / 4.0, 0, 1)
        return Z(0.75) + fp(1.0, 0.8) * (1.35 * c1 ** fp(2, 1.3) + 0.45 * c2 ** fp(2, 1.3) + 0.16 * n2(X, Y)) * (1 - 0.5 * rim) - 1.0 * rim
    f.add(Func(lambda X, Y, Zz: (Zz - sea_z(X, Y)) * 0.72, (-R, -R, H - 0.6), (R, R, Z(3.6))), k=0.3)
    for (x, y, rx, ry, zt, n) in rocks:  # foam at the waterline
        for a in np.arange(0, 2 * math.pi, 1.25 / max(rx, ry)):
            c = np.array([x + rx * 1.04 * math.cos(a), y + ry * 1.04 * math.sin(a), 0])
            if np.hypot(c[0], c[1]) < R_top - 1.5:
                c[2] = float(sea_z(c[0], c[1])) - 0.05
                f.add(Sphere(c + rng.uniform(-0.3, 0.3, 3), rng.uniform(0.6, 0.95)), k=0.45)

    if fdm:  # every surface a little fuller, as the catalog's FDM builds do (humanoid.FDM_GROW)
        f.d -= 0.12

    # ---- clip to the base
    low = np.clip((Zg - Z(6.0)) / 6.0, 0, 1)
    rr = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, (H - 0.6) - Zg).astype(np.float32)
    f.d = np.maximum(f.d, rr - (R_top - 0.3) - 0.6 * low).astype(np.float32)
    f.fill_voids()
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        keep = [p_ for p_ in parts if p_.volume() > 0.5 and p_.bounding_box()[2] < H]
        print("dropped", [(round(p_.volume(), 2), [round(v, 1) for v in p_.bounding_box()]) for p_ in parts if p_ not in keep])
        m = keep[0]
        for p_ in keep[1:]:
            m = m + p_
    return bevel_base(D) + m


def measure_height(m):
    """Top of the skull above the base top (head fin and anchor excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/jar_jinni.py",
#  "items": [
#   {"id": "detail:jar_jinni", "name": "Jinni of the Brass Jar", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 48.0, "preview": "dnd-minis/previews/detail/jar_jinni.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "environment": ["coast", "water"],
#     "features": ["fish", "globe of water", "head fin", "scales", "water beard", "waterspout body", "webbed ears"],
#     "gear": ["bracers", "brass jar", "circlet", "fishing net", "shell clasp", "shell shoulder plates"],
#     "pose": ["rising from an unsealed jar, right hand on an anchor held flukes up, left hand holding up a globe of water"],
#     "race": ["jinni"],
#     "role": ["freed prisoner"],
#     "weapons": ["anchor"]}}
#  ]}
# ///
