"""Frost Giant, Huge, on the 50 mm Large base (#1130): a raider of the frozen mountains, one boot up on a boulder
of the pass, greataxe hefted beside his head, looking down at whoever left a shield and a sword in the snow.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), broad, long-armed and small-headed.
- Head: heavy brow, deep eyes, broken nose; a riveted, banded helm with a nasal and two great horns; moustache, a
  beard in three thick braids with metal rings, and hair falling behind.
- Armour: a coat of overlapping scales (relief in body coordinates), belt with a boss, a kilt of overlapping
  hide lappets, riveted iron bracers, bare muscular upper arms.
- Furs: a shaggy mantle over both shoulders and a pelt cloak to the calves (`bugbear.LockFur` plus free locks);
  fur boots bound with crossed thongs.
- A war horn on the belt. Greataxe: two crescent bits with bevelled edges, runes (resin), langets, a bound grip.

Base (rock under snow): a faceted boulder, a stand of ice crystals, snow drifts with rounded edges, a split round
shield and a human-sized sword, for scale.

FDM: thicker blades, lock tips and ice points; the finest grooves left out.

Name, size and hit points from SRD 5.2 (CC-BY-4.0); original sculpt.

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise2, Noise3, OpList, Sphere, rot_matrix
from detailed.arms import Plate, longsword
from detailed.bodyfur import LockFur
from detailed.biped import fist_ops as clenched_ops
from detailed.canine import _basis, _n, fur_pass
from detailed.folk import Torus
from detailed.ghoul import _flap
from detailed.human import arm_ops, boot_ops, fist_ops, leg_ops, solve_pose, torso_ops
from detailed.undead import Tube, spline

META = {"name": "Frost Giant", "diam": 50.0, "size": "L", "height": 44.0, "color": (112, 134, 156)}
TAGS = {"category": "monster", "race": "frost giant", "creature_type": "giant", "role": "raider",
        "weapons": ["greataxe"], "gear": ["horned helm", "war horn", "fur cloak", "belt", "bracers"], "armor": "scale",
        "features": ["braided beard", "fur mantle", "fur boots", "ice crystals", "snow", "broken shield", "sword"],
        "pose": "one boot on a boulder, greataxe raised at his right side, left fist clenched"}
HEAD_TOP = None
UP = np.array([0, 0, 1.0])


class _Bare:
    """Fur-free default region for fur_pass."""

    def value(self, P):
        return np.zeros(len(P))


def _hull(c, normals, dists, ext):
    """Convex faceted solid: the intersection of half-spaces n . (p - c) <= d."""
    c = np.asarray(c, float)
    ns = [_n(np.asarray(n, float)) for n in normals]

    def fn(X, Y, Z):
        d = None
        for n, e in zip(ns, dists):
            v = (X - c[0]) * n[0] + (Y - c[1]) * n[1] + (Z - c[2]) * n[2] - e
            d = v if d is None else np.maximum(d, v)
        return d

    return Func(fn, c - ext, c + ext)


def _crystal(root, d, L, r, spin):
    """Six-sided ice crystal from root along d, with an off-centre point; blunt on FDM."""
    d = _n(d)
    u = _n(np.cross(d, (0.3, 1.0, 0.1)))
    v = np.cross(d, u)
    ns, ds = [-d, d], [1.0, L * config.fdm_pick(0.985, 0.95)]
    for i in range(6):
        a = spin + i * math.pi / 3
        e = u * math.cos(a) + v * math.sin(a)
        ns.append(_n(e + d * 0.06))
        ds.append(r * (1.0 + 0.12 * math.sin(3.1 * i + spin)))
        q = _n(e + d * (0.62 + 0.18 * math.sin(2.3 * i + spin)))
        ns.append(q)
        ds.append(float(q @ d) * L)
    return _hull(root, ns, ds, L + r + 1.0)


def build(seed=1130):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp, fdm = config.fdm_pick, config.FDM
    h = config.vox(0.165)
    Z = lambda z: H + z  # noqa: E731
    G = H + 0.15
    rng = np.random.default_rng(seed)
    nz = Noise3(1.0, seed)
    rock_top = 4.6
    pose = dict(scale=1.5, pelvis=(0.4, 1.6, Z(21.6)), pelvis_rot=(4, 0, 6), chest_rot=(6, -2, -12),
                head_rot=(8, 0, 2), head_scale=1.06, span_mul=1.2, arm_mul=1.12, leg_mul=1.0,
                ankle={-1: (-6.6, 4.6, Z(2.2)), 1: (6.6, -5.6, Z(rock_top + 2.1))},
                knee_pole={-1: (-0.4, -1.0, 0.0), 1: (0.35, -1.0, 0.2)}, toe={-1: (-0.5, -1, 0), 1: (0.22, -1, 0)},
                hand={-1: (-14.6, -5.6, Z(28.0)), 1: (13.4, -6.8, Z(21.5))},
                elbow_pole={-1: (-0.7, 0.6, -0.9), 1: (1.0, 0.7, -0.1)})
    J = solve_pose(pose)
    s, hs, Rc, Rp, Rh = J["s"], J["hs"], J["Rc"], J["Rp"], J["Rh"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    Pp = lambda q: J["pelvis"] + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    P = lambda q: J["head"] + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    E = lambda q, r, M=None: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh if M is None else Rh @ M)  # noqa: E731

    f = Field((-R - 0.5, -R - 0.5, H - 0.7), (R + 0.5, R + 0.5, Z(54.0)), h)

    # ---- torso in its scale coat
    ops = torso_ops(J, belly=0.5, chest_mul=1.2)
    for sx in (-1, 1):
        ops += leg_ops(J, sx, trouser=1.14)
    ops.append(("add", Ellipsoid(Pc((0, 0.9, 2.7)), np.array([2.7, 1.6, 1.6]) * s, Rc), 1.0))
    f.apply_ops(ops)
    idx = np.nonzero(np.abs(f.d) < 0.9)
    W = f.lo + f.h * np.stack(idx, 1)
    q = (W - J["chest"]) @ Rc
    zlo = (W - J["pelvis"]) @ Rp
    th = np.arctan2(q[:, 0], -q[:, 1])
    rowh, n = 1.75, 22
    row = np.floor(-q[:, 2] / rowh)
    best = np.full(len(W), -1.0)
    for k in (0, 1):  # each scale hangs over the row under it: take the higher of the two that overlap here
        r_ = row - k
        a = th * n / (2 * math.pi) + 0.5 * (r_ % 2)
        a = 2 * (a - np.floor(a)) - 1
        b = (-q[:, 2] / rowh - r_) / 1.5  # 0 at the root, 1 at the rounded tip
        lim = 1.0 - 0.36 * a * a - 0.3 * a ** 6
        hgt = 0.12 + 0.42 * b + 0.1 * np.clip(1 - np.abs(a) / 0.18, 0, 1)
        best = np.maximum(best, np.where(b < lim, hgt * np.clip((lim - b) / 0.06 + 0.35, 0, 1), 0.0))
    m = np.clip((zlo[:, 2] + 1.0) / 0.8, 0, 1) * np.clip((9.0 - np.linalg.norm(q[:, :2], axis=1)) / 0.8, 0, 1)
    f.d[idx] = (f.d[idx] - (best - 0.2) * m * fp(1.0, 0.5)).astype(np.float32)

    # ---- bare arms
    ao = OpList()
    ao.ops += arm_ops(J, -1, sleeve=1.14, bare_forearm=False) + arm_ops(J, 1, sleeve=1.14, bare_forearm=False)
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(el - sh)
        fr = _n(np.cross(np.cross(ax, _n(wr - el)), ax))  # the side the elbow folds to: biceps
        M = np.stack([np.cross(fr, ax), fr, ax], 1)
        ln = float(np.linalg.norm(el - sh))
        ao.add(Ellipsoid(sh + ax * ln * 0.56 + fr * 0.85, (1.35, 1.3, 2.7), M), 0.25)
        ao.add(Ellipsoid(sh + ax * ln * 0.5 - fr * 0.9 + M[:, 0] * 0.5, (1.1, 1.05, 2.9), M), 0.25)
        ao.add(Ellipsoid(sh + ax * ln * 0.5 - fr * 0.9 - M[:, 0] * 0.6, (1.1, 1.05, 2.6), M), 0.25)
        ao.add(Sphere(el - fr * 0.55 + ax * 0.2, 1.05), 0.3)
        fa = _n(wr - el)
        Mf = np.stack([_n(np.cross(fr, fa)), _n(fr - fa * (fr @ fa)), fa], 1)
        for o in (-0.75, 0.75):
            ao.add(Ellipsoid(el + fa * 2.6 + Mf[:, 0] * o, (1.05, 1.35, 2.5), Mf), 0.3)
    f.apply_ops(ao.ops)

    # ---- kilt: overlapping hide lappets, flaring over the thighs
    yaw = 6.0
    zb = Pp((0, 0, 0.7))
    for k in range(13):
        a = math.radians(yaw - 180 + 360 * (k + 0.5) / 13)
        d = Rp @ np.array([math.sin(a), -math.cos(a), 0.0])
        d = _n(np.array([d[0], d[1], 0.0]))
        p = f.surface_point(zb, d, t_max=10.0)
        if p is None:
            continue
        side = np.cross(d, UP)
        front = max(0.0, -d[1])
        L_ = 7.6 + rng.uniform(-0.5, 0.5)
        f.add(_flap(p - d * 0.35, side, d, L_, 1.45, 1.95, fp(1.15, 1.35), 0.22, 1.6, seed + k,
                    lean=0.24 + 0.22 * front, jag=fp(0.35, 0.2)), k=0.25)

    # ---- fur boots
    for sx in (-1, 1):
        gr = Z(0.1) if sx < 0 else Z(rock_top - 0.05)
        bo, bd = boot_ops({**J, "s": 1.24 * s}, sx, cuff=True, top=0.62, ground=gr)
        f.apply_ops(bo)
        if not fdm:
            f.apply_ops(bd[:1])
    # ---- mantle and cloak
    mo = OpList()
    for sx in (-1, 1):
        sh = J[("sh", sx)]
        ax = _n(J[("elbow", sx)] - sh)
        mo.add(Ellipsoid(sh + ax * 0.6 + UP * 0.5, (3.3, 3.2, 2.9)), 0.8)
        mo.add(Cone(Pc((sx * 2.9, -0.7, 2.7)), Pc((sx * 1.1, -2.05, 1.5)), 1.7, 1.35), 0.8)
    mo.add(Ellipsoid(Pc((0, 1.5, 2.3)), np.array([4.6, 1.6, 1.9]) * s, Rc), 1.0)
    f.apply_ops(mo.ops)
    back = Pc((0, 2.0, 2.4))
    bk = _n(np.array([(Rc @ np.array([0, 1.0, 0]))[0] * 0.6, 1.0, 0.0]))
    side = np.cross(UP, bk)
    f.add(_flap(back, side, bk, 27.0, 5.6, 7.8, fp(2.3, 2.9), fp(0.7, 0.35), 5, seed + 3, cup=0.028, lean=0.06, jag=0.25), k=0.7)

    regs = []
    for i, sx in enumerate((-1, 1)):
        sh = J[("sh", sx)]
        ax = _n(J[("elbow", sx)] - sh)
        regs.append(LockFur([(Pc((sx * 1.6, 0.4, 3.1)), sh + ax * 1.0, 3.4)], _n(np.array([sx * 0.75, 0.0, -1.0])), 1.25, 3.0, 0.62, seed + i))
        regs.append(LockFur([(Pc((sx * 2.9, -0.7, 2.7)), Pc((sx * 1.1, -2.05, 1.5)), 1.6)], _n(np.array([-sx * 0.3, -0.2, -1.0])), 1.1, 2.6, 0.55, seed + 4 + i))
        an, kn = J[("ankle", sx)], J[("knee", sx)]
        regs.append(LockFur([(an + UP * 0.6, an + (kn - an) * 0.62, 2.0)], -UP, 1.05, 2.4, 0.55, seed + 8 + i))
    for x in (-4.6, 0.0, 4.6):
        regs.append(LockFur([(back + side * x + bk * 1.6 + UP * 0.5, back + side * x * 1.2 + bk * 2.8 - UP * 26.0, 2.3)], -UP, fp(1.45, 1.8), 3.6, fp(0.62, 0.5), seed + 20))
    face_quiet = [(J["neck"], P((0, 0, 0)), 2.0)]
    fur_pass(f, regs, _Bare(), quiet=face_quiet, band=1.0)

    strand = lambda X, Y, Zz: 0.09 * nz(X * 2.0, Y * 2.0, Zz * 0.45)  # noqa: E731

    def lock_tube(Q, r0, r1, r2):
        w = np.interp(np.linspace(0, 1, len(Q)), [0, 0.4, 1], [r0, r1, fp(r2, max(r2, 0.52))])
        return Displace(Tube(Q, w.tolist(), exact=True), strand, 0.12)

    # free locks along the lower edge of the mantle, over the arms and the chest, and on the collar
    roots = []
    for sx in (-1, 1):
        sh = J[("sh", sx)]
        ax = _n(J[("elbow", sx)] - sh)
        e1 = _n(np.cross(ax, (0, 1.0, 0.2)))
        e2 = np.cross(ax, e1)
        for ring_, (off, nn) in enumerate(((2.3, 13), (0.7, 12))):
            for j in range(nn):
                a = 2 * math.pi * (j + 0.5 * ring_) / nn + rng.uniform(-0.12, 0.12)
                d = e1 * math.cos(a) + e2 * math.sin(a)
                if d @ np.array([-sx, 0, 0.0]) > 0.75:
                    continue
                p = f.surface_point(sh + ax * off, d, t_max=5.0)
                if p is not None:
                    roots.append((p, d, _n(ax * 0.9 - UP * 0.5 + d * 0.12), rng.uniform(2.5, 3.6)))
        for j in range(7):
            t = j / 6
            c = Pc((sx * (3.0 - 1.9 * t), -0.4 - 1.3 * t, 2.5 - 1.0 * t))
            d = _n(Rc @ np.array([sx * 0.15, -1.0, -0.35]))
            p = f.surface_point(c, d, t_max=6.0)
            if p is not None:
                roots.append((p, d, _n(np.array([-sx * 0.12, -0.12, -1.0])), rng.uniform(2.2, 3.2)))
    lk = OpList()
    for p, d, fall, ln in roots:
        Q = spline([p - d * 0.7 - fall * 0.5, p - d * 0.15 + fall * ln * 0.35, p - d * 0.05 + fall * ln * 0.7, p + fall * ln], 3)
        lk.add(lock_tube(Q, 0.7, 0.78, 0.3), 0.2)
    for sx in (-1, 1):  # locks hanging over the boot tops
        an, kn = J[("ankle", sx)], J[("knee", sx)]
        c = an + (kn - an) * 0.62
        for j in range(12):
            a = 2 * math.pi * j / 12
            d = np.array([math.cos(a), math.sin(a), 0.0])
            Q = spline([c + d * 1.5 + UP * 0.3, c + d * 2.15 - UP * 0.4, c + d * 2.2 - UP * 1.5, c + d * 2.1 - UP * rng.uniform(2.3, 3.1)], 3)
            lk.add(lock_tube(Q, 0.6, 0.66, 0.3), 0.15)
    for j in range(15):  # and along the hem of the cloak, longer in the middle
        u = -7.0 + j
        zc = back[2] - 25.6 + rng.uniform(-0.3, 0.3)
        c = back + side * u + UP * (zc - back[2])
        t_ = np.arange(-3.0, 6.0, h * 0.5)
        v = f.sample(c + t_[:, None] * bk)
        i = np.nonzero(v < 0)[0]
        if len(i) == 0:
            continue
        c = c + bk * (0.5 * (t_[i[0]] + t_[i[-1]]) if t_[i[-1]] - t_[i[0]] < 4.5 else t_[i[-1]] - 1.2)
        ln = rng.uniform(2.6, 3.8) - 0.012 * u * u
        w = np.array([rng.uniform(-0.35, 0.35), rng.uniform(-0.1, 0.4), 0.0])
        lk.add(lock_tube(spline([c + UP * 1.2, c - UP * ln * 0.3, c + 0.5 * w - UP * ln * 0.7, c + w - UP * ln], 3), 0.9, 1.0, 0.36), 0.3)
    f.apply_ops(lk.ops)
    # crossed thongs on the shins
    for sx in (-1, 1):
        an, kn = J[("ankle", sx)], J[("knee", sx)]
        ax = _n(kn - an)
        for ph in (0.0, math.pi):
            Q = []
            for t in np.linspace(0.06, 0.42, 30):
                a = ph + t * 2 * math.pi * 2.6
                d = np.array([math.cos(a), math.sin(a), 0.0]) - ax * (ax @ np.array([math.cos(a), math.sin(a), 0.0]))
                p = f.surface_point(an + (kn - an) * t, d, t_max=3.4)
                if p is not None:
                    Q.append(p - _n(d) * 0.05)
            if len(Q) > 3:
                f.add(Tube(Q, [fp(0.36, 0.5)] * len(Q)), k=0.06)

    # ---- belt with a boss, and the war horn
    bc = Pp((0, 0.0, 1.5))
    ring = []
    for a in np.linspace(0, 2 * math.pi, 49):
        d = Rp @ np.array([math.sin(a), -math.cos(a), 0.0])
        best_p = None
        ts = np.arange(0, 9.0, h * 0.5)
        v = f.sample(bc + ts[:, None] * d)
        i = np.nonzero((v[:-1] < 0) & (v[1:] >= 0))[0]
        if len(i):
            best_p = bc + d * min(ts[i[0]], 5.4)
        if best_p is not None:
            ring.append(best_p)
    for dz in (-0.55, 0.0, 0.55):
        f.add(Tube([p_ + UP * dz for p_ in ring], [0.75 if dz == 0 else 0.62] * len(ring)), k=0.08)
    fw = _n(Rp @ np.array([0, -1.0, 0]))
    bp = ring[0] + fw * 0.5
    f.add(Cone(bp - fw * 0.6, bp + fw * 0.05, 1.85, 1.75), k=0.06)
    f.add(Torus(bp + fw * 1.0, fw, 1.75, 0.36), k=0.08)
    f.add(Sphere(bp + fw * 1.2, 0.95), k=0.1)
    for i in range(8):
        a = 2 * math.pi * i / 8
        sd = np.cross(fw, UP)
        f.add(Sphere(bp + fw * 1.55 + (sd * math.cos(a) + UP * math.sin(a)) * 1.32, 0.27), k=0.04)
    hr = ring[int(len(ring) * 0.14)] + np.array([0.7, -0.9, -0.6])  # horn at the left front of the belt
    Q = spline([hr + np.array([-1.5, -0.7, 0.4]), hr + np.array([0.2, -1.0, -1.9]), hr + np.array([2.6, -0.6, -2.6]), hr + np.array([4.6, 0.2, -1.4])], 5)
    f.add(Tube(Q, np.linspace(0.5, 1.45, len(Q)).tolist(), exact=True), k=0.05)
    he = _n(Q[-1] - Q[-3])
    f.sub(Sphere(Q[-1] + he * 1.5, 1.05), k=0.05)
    for i, r_ in ((3, 0.78), (8, 1.1), (13, 1.42)):
        f.add(Torus(Q[i], _n(Q[i + 1] - Q[i - 1]), r_, 0.28), k=0.05)
    f.add(Tube([hr + np.array([-0.4, 0.6, 0.6]), Q[3], ], [0.42, 0.42]), k=0.1)
    f.add(Tube([hr + np.array([1.4, 1.2, 0.6]), Q[8], ], [0.42, 0.42]), k=0.1)

    # ---- bracers
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(wr - el)
        ln = float(np.linalg.norm(wr - el))
        a_, b_ = el + ax * ln * 0.42, el + ax * ln * 0.93
        f.add(Cone(a_, b_, 1.85, 1.45), k=0.0)
        f.add(Torus(a_ - ax * 0.7, ax, 1.72, 0.42), k=0.1)
        f.add(Torus(b_ + ax * 0.4, ax, 1.36, 0.4), k=0.1)
        f.add(Torus(0.5 * (a_ + b_), ax, 1.68, 0.3), k=0.08)
        e1 = _n(np.cross(ax, (0.2, 0.3, 1.0)))
        e2 = np.cross(ax, e1)
        for t, r_ in ((0.24, 1.76), (0.76, 1.56)):
            for i in range(9):
                an_ = 2 * math.pi * i / 9
                f.add(Sphere(a_ + (b_ - a_) * t + (e1 * math.cos(an_) + e2 * math.sin(an_)) * r_, 0.32), k=0.04)

    # ---- the left fist
    fa = _n(J[("hand", 1)] - J[("elbow", 1)])
    hl = J[("hand", 1)] + fa * 1.5
    f.add(Cone(J[("wrist", 1)], hl, 0.85 * s, 0.75 * s), k=0.4)
    f.apply_ops(clenched_ops(hl, fa, np.array([1.0, -0.35, 0.45]), s=fp(1.65, 1.75)))
    for x in (-0.415, -0.005, 0.405):  # grooves between the fingers
        M = _basis(fa, np.array([1.0, -0.35, 0.45]))
        g = [hl + 1.65 * (M @ np.array(q_)) for q_ in ((x, 0.62, 0.85), (x, 0.2, 1.3), (x, -0.5, 1.22))]
        f.sub(Tube(g, [0.17] * 3), k=0.05)

    # ---- greataxe in the right fist
    hand = J[("hand", -1)]
    ax = _n(np.array([-0.1, 0.1, 1.0]))
    bd = _n(np.array([1.0, -0.28, 0.0]) - ax * (np.array([1.0, -0.28, 0.0]) @ ax))
    nrm = np.cross(ax, bd)
    rs = 0.82
    butt, top = hand - ax * 15.0, hand + ax * 17.0
    wood = lambda X, Y, Zz: 0.06 * nz(X * 2.6, Y * 2.6, Zz * 0.35)  # noqa: E731
    f.add(Displace(Cone(butt, top, rs, rs), wood, 0.1), k=0.0)
    f.add(Sphere(butt, 1.25), k=0.15)
    f.add(Cone(butt - ax * 0.6, butt - ax * 2.2, 0.95, fp(0.35, 0.55)), k=0.15)
    f.add(Torus(butt + ax * 1.3, ax, rs + 0.1, 0.33), k=0.06)
    for z0, z1 in ((-7.5, -2.6), (2.7, 6.2)):  # bound grip
        for zz in np.arange(z0, z1, fp(0.62, 1.1)):
            f.add(Torus(hand + ax * zz, _n(ax + bd * 0.18), rs + 0.02, fp(0.25, 0.36)), k=0.05)
    hc = hand + ax * 12.6
    f.add(Box(hc, (1.35, 1.25, 2.5), 0.35, np.stack([bd, nrm, ax], 1)), k=0.1)  # socket
    for zz in (-2.6, 2.6):
        f.add(Torus(hc + ax * zz, ax, 1.2, 0.4), k=0.1)
    arc = [(5.9 * math.sin(t), 2.4 + 4.6 * math.cos(t) ** 0.85) for t in np.linspace(-1.36, 1.36, 15)]
    poly = [(-1.7, 0.6)] + [(-2.1, 2.4), (-3.6, 3.0)] + arc + [(3.6, 3.0), (2.1, 2.4), (1.7, 0.6)]
    mask = [False] * 3 + [True] * 14 + [False] * 4
    for sg in (-1, 1):
        pts = [(u, v * (1.0 if sg > 0 else 0.92)) for u, v in poly]
        v_ = bd * sg
        f.add(Plate(hc, ax, v_, pts, fp(1.35, 1.7), te=fp(0.42, 1.1), bevel=2.1, edge_mask=mask, rr=0.08), k=0.12)
        if not fdm:
            for face in (-1, 1):
                o = hc + v_ * 3.3 + nrm * face * 0.72
                for (u0, w0), (u1, w1) in (((-1.5, -0.4), (1.5, -0.4)), ((0.2, -0.4), (1.0, 0.65)), ((-0.8, -0.4), (0.0, 0.65)), ((-1.5, 0.65), (-0.9, 0.1))):
                    f.sub(Cone(o + ax * u0 + v_ * w0, o + ax * u1 + v_ * w1, 0.17), k=0.04)
    for (sg, u, r_) in ((1, 1.9, 0.5), (1, -2.6, 0.38), (-1, 0.4, 0.45), (-1, -3.0, 0.35)):  # nicks in the edge
        v_ = bd * sg
        edge = (2.4 + 4.6 * math.sqrt(max(0.0, 1 - (u / 5.9) ** 2)) ** 0.85) * (1.0 if sg > 0 else 0.92)
        c = hc + ax * u + v_ * (edge + 0.12)
        f.sub(Cone(c - nrm, c + nrm, r_), k=0.05)
    f.add(Cone(top - ax * 1.5, top + ax * 2.6, 0.95, fp(0.34, 0.55)), k=0.15)
    f.add(Cone(J[("wrist", -1)], hand, 0.85 * s, 0.72 * s), k=0.4)
    fb, fd = fist_ops(hand, ax, _n(hand - J[("elbow", -1)]) * 0.6 + np.array([-0.8, -0.35, 0.1]), s=1.62, rh=rs)
    f.apply_ops(fb + fd)

    # ---- head
    f.apply_ops([("add", E((0, 0.2, 0.1), (1.95, 2.2, 2.2)), 0.35), ("add", E((0, -0.75, -1.15), (1.7, 1.5, 1.6)), 0.7),
                 ("add", E((0, -1.72, 0.52), (1.5, 0.6, 0.42)), 0.35)])
    for sx in (-1, 1):
        f.add(E((sx * 1.02, -1.72, -0.55), (0.62, 0.58, 0.4)), k=0.3)
        f.sub(E((sx * 0.74, -2.32, 0.0), (0.5, 0.5, 0.32)), k=0.14)
        f.add(Sphere(P((sx * 0.72, -1.84, -0.02)), 0.34 * hs), k=0.03)
        f.add(E((sx * 0.72, -2.08, 0.24), (0.52, 0.22, 0.14), rot_matrix(0, sx * 16, 0)), k=0.07)
        f.add(E((sx * 0.72, -2.06, -0.3), (0.46, 0.2, 0.12)), k=0.07)
        f.add(Tube(spline([P((sx * 0.28, -2.4, 0.42)), P((sx * 0.8, -2.36, 0.66)), P((sx * 1.5, -1.85, 0.72))], 4), np.linspace(0.42, 0.3, 9).tolist()), k=0.1)
    f.add(Cone(P((0, -2.05, 0.25)), P((0.05, -2.75, -0.62)), 0.3 * hs, 0.44 * hs), k=0.18)
    for sx in (-1, 1):
        f.add(Sphere(P((sx * 0.45, -2.38, -0.72)), 0.32 * hs), k=0.12)
    f.add(E((0, -2.12, -1.72), (0.7, 0.35, 0.22)), k=0.1)  # lower lip
    f.sub(Cone(P((-0.6, -2.5, -1.45)), P((0.6, -2.5, -1.45)), 0.16 * hs), k=0.08)

    def braid(pts, r0, r1, turns):
        """Three-strand plait along a spline: the strands weave as a flattened figure of eight."""
        Q = np.array(spline(pts, 10))
        n_ = len(Q)
        T = np.gradient(Q, axis=0)
        core = np.linspace(r0, r1, n_)
        f.add(Tube(list(Q), (core * 0.72).tolist()), k=0.05)
        for i_ in range(3):
            out = []
            for j_ in range(n_):
                t_ = _n(T[j_])
                sd_ = _n(np.cross(t_, Rh @ np.array([0, -1.0, 0.0])))
                fr_ = np.cross(sd_, t_)
                w_ = 2 * math.pi * (turns * j_ / (n_ - 1) + i_ / 3)
                out.append(Q[j_] + sd_ * core[j_] * 0.72 * math.sin(w_) + fr_ * core[j_] * 0.42 * math.sin(2 * w_))
            f.add(Tube(out, (core * 0.6).tolist()), k=0.05)

    # hair behind and beside the face, falling over the mantle
    for j in range(15):
        a = math.radians(-112 + 224 * j / 14)
        c, sn = math.cos(a), math.sin(a)
        r1 = P((2.05 * sn, 0.35 + 2.2 * c, 0.4))
        r2 = P((2.35 * sn, 0.5 + 2.5 * c, -1.6))
        o = _n(np.array([r2[0] - J["head"][0], r2[1] - J["head"][1], 0.0]))
        ln = rng.uniform(3.8, 5.2) + 1.4 * max(0.0, c)
        Q = spline([r1, r2, r2 + o * rng.uniform(0.9, 1.5) - UP * ln * 0.5, r2 + o * rng.uniform(1.3, 2.3) - UP * ln + rng.uniform(-0.4, 0.4, 3)], 4)
        f.add(lock_tube(Q, 0.75, 0.82, 0.32), k=0.08)
    # beard: a combed mass from the cheeks, gathered into three braids
    for row_, (nb, y0, z0, ln0) in enumerate(((13, -1.2, -1.35, 2.6), (9, -1.75, -2.1, 3.2))):
        for j in range(nb):
            u = -1 + 2 * j / (nb - 1)
            p = P((1.8 * u * (1 - 0.25 * row_), y0 + 0.95 * u * u, z0 + 0.85 * u * u))
            d = Rh @ _n(np.array([0.5 * u, -0.8 + 0.5 * u * u, -0.2]))
            tip = p + d * 1.1 - UP * (ln0 * (1.1 - 0.35 * abs(u))) + np.array([-0.6 * u, -0.3, 0])
            f.add(lock_tube(spline([p, p + d * 0.9, 0.5 * (p + d * 1.3 + tip), tip], 3), 0.6, 0.76, 0.36), k=0.1)
    f.add(E((0, -1.75, -3.0), (1.35, 0.95, 1.3)), k=0.35)
    for sx, ln, r0 in ((-1, 6.6, 0.88), (1, 6.6, 0.88), (0, 8.8, 1.05)):
        a = P((sx * 0.95, -2.2 - 0.25 * (sx == 0), -3.0))
        b = a + np.array([sx * 0.9, -1.5, -ln * 0.5])
        e = a + np.array([sx * 1.25, -1.45, -ln])
        braid([a, b, e], r0, r0 * 0.8, 2.6)
        d = _n(e - b)
        f.add(Torus(e, d, r0 * 0.85, 0.4), k=0.05)
        f.add(Cone(e - d * 0.2, e + d * 0.3, r0 * 0.85), k=0.05)
        f.add(lock_tube([e, e + d * 0.9, e + d * 2.1], 0.7, 0.85, 0.35), k=0.08)
    for sx in (-1, 1):  # moustache
        Q = spline([P((sx * 0.08, -2.5, -1.02)), P((sx * 0.75, -2.5, -1.2)), P((sx * 1.4, -2.2, -1.9)), P((sx * 1.7, -2.15, -3.0))], 4)
        f.add(lock_tube(Q, 0.5, 0.72, 0.36), k=0.08)

    # ---- helm: dome, brow band, cross bands, nasal, horns
    up_h = Rh @ UP

    def helm(X, Y, Zz):
        dx, dy, dz = X - J["head"][0], Y - J["head"][1], Zz - J["head"][2]
        a_, b_, c_ = (dx * Rh[0, i] + dy * Rh[1, i] + dz * Rh[2, i] for i in range(3))
        a_, b_, c_ = a_ / hs, b_ / hs - 0.15, c_ / hs - 0.55
        r_ = np.sqrt((a_ / 2.3) ** 2 + (b_ / 2.55) ** 2 + (np.maximum(c_, 0) / 2.45) ** 2)
        return np.maximum((r_ - 1.0) * 2.2, -c_ - 0.05) * hs * 0.9

    f.add(Func(helm, P((0, 0, 1)) - 6.0, P((0, 0, 1)) + 6.0), k=0.0)
    n_ = 48
    band_ = [P((2.33 * math.sin(a), 0.15 - 2.58 * math.cos(a), 0.68)) for a in np.linspace(0, 2 * math.pi, n_ + 1)]
    f.add(Tube(band_, [0.5] * len(band_)), k=0.05)
    f.add(Tube([p_ + up_h * 0.55 for p_ in band_], [0.42] * len(band_)), k=0.05)
    dome = lambda az, t: P((2.32 * math.sin(az) * math.cos(t), 0.15 - 2.57 * math.cos(az) * math.cos(t), 0.55 + 2.47 * math.sin(t)))  # noqa: E731
    for az in (0, math.pi / 2, math.pi, 3 * math.pi / 2):
        for off in (-0.2, 0.2):
            f.add(Tube([dome(az + off * (1 - 0.0 * t), t) if t < 1.2 else P((0, 0.15, 3.02)) for t in np.linspace(0.1, 1.25, 12)], [0.34] * 12), k=0.08)
    for j in range(16):
        a = 2 * math.pi * (j + 0.5) / 16
        f.add(Sphere(P((2.62 * math.sin(a), 0.15 - 2.87 * math.cos(a), 0.86)), 0.3), k=0.04)
    f.add(Cone(P((0, 0.15, 2.9)), P((0, 0.15, 3.75)), 0.85, fp(0.4, 0.55)), k=0.25)  # finial
    f.add(Tube(spline([P((0, -2.45, 1.0)), P((0, -2.72, 0.25)), P((0, -2.98, -0.4))], 4), [0.55] * 4 + [0.5] * 4 + [0.55]), k=0.1)  # nasal
    for sx in (-1, 1):
        rt = P((sx * 1.9, 0.1, 1.35))
        Q = spline([rt, P((sx * 3.3, 0.0, 1.55)), P((sx * 4.5, -0.25, 2.6)), P((sx * 4.7, -0.7, 4.2)), P((sx * 4.0, -1.1, 5.6))], 6)
        w = np.interp(np.linspace(0, 1, len(Q)), [0, 0.3, 1], [1.3, 1.15, fp(0.36, 0.55)])
        f.add(Tube(Q, w.tolist(), exact=True), k=0.1)
        f.add(Torus(P((sx * 2.55, 0.05, 1.42)), Rh @ np.array([sx, 0, 0.1]), 1.25, 0.42), k=0.1)
        for i in range(7, 19, 2):  # growth rings
            (f.sub if not fdm else (lambda *a_, **k_: None))(Torus(Q[i], _n(Q[i + 1] - Q[i - 1]), w[i] + 0.05, 0.13), k=0.04)
    HEAD_TOP = float(P((0, 0.15, 3.75))[2] - H)

    # ---- boulder under the left boot
    rc = np.array([7.2, -8.0, Z(0.0)])
    crag = lambda X, Y, Zz: 0.16 * nz(X * 0.8, Y * 0.8, Zz * 0.8) + 0.05 * nz(X * 2.4, Y * 2.4, Zz * 2.4)  # noqa: E731
    ns, ds = [UP, (0.1, -0.35, 1.0), (0.4, 0.1, 1.0)], [rock_top, rock_top * 1.03, rock_top * 1.05]
    for i in range(11):
        a = 2 * math.pi * i / 11 + rng.uniform(-0.2, 0.2)
        ns.append((math.cos(a), math.sin(a), rng.uniform(0.1, 0.75)))
        ds.append(1.0 / math.hypot(math.cos(a) / 5.4, math.sin(a) / 8.0) * rng.uniform(0.95, 1.08))
    f.add(Displace(_hull(rc, ns, ds, 11.0), crag, 0.25), k=0.12)
    for (x, y, rr_, zt) in ((14.3, -11.0, 2.6, 2.4), (0.4, -11.8, 2.0, 1.8), (-15.5, 9.5, 3.4, 3.0), (-19.0, 5.2, 2.0, 1.9), (2.8, 18.6, 2.6, 2.2)):
        ns = [UP + 0.2 * rng.normal(size=3)] + [(math.cos(a), math.sin(a), rng.uniform(0.1, 0.7)) for a in np.arange(0, 6.2, 0.9) + rng.uniform(0, 1)]
        f.add(Displace(_hull((x, y, Z(0)), ns, [zt] + [rr_ * rng.uniform(0.85, 1.1) for _ in ns[1:]], rr_ * 2), crag, 0.25), k=0.12)

    # ---- ice crystals
    for i, (x, y, dx, dy, L_, r_) in enumerate(((15.4, 6.6, 0.12, 0.05, 17.0, 2.0), (18.4, 3.6, 0.22, -0.18, 10.5, 1.5), (12.6, 9.8, -0.1, 0.25, 11.5, 1.6),
                                                (17.0, 10.4, 0.2, 0.3, 8.0, 1.4), (19.6, 7.4, 0.35, 0.05, 6.5, 1.2), (13.0, 5.0, -0.3, -0.35, 6.5, 1.2),
                                                (-17.6, -5.2, -0.2, -0.15, 6.2, 1.2), (-19.4, -2.4, -0.3, 0.1, 4.4, 1.0))):
        f.add(_crystal((x, y, G - 0.3), (dx, dy, 1.0), L_, r_, 0.4 + i), k=0.05)

    # ---- the defeated: a split round shield half under the snow, and a sword
    sc = np.array([-10.6, -13.2, Z(3.0)])
    Ms = rot_matrix(38, -12, -24)
    sr = 4.7

    def shield(X, Y, Zz):
        dx, dy, dz = X - sc[0], Y - sc[1], Zz - sc[2]
        a_, b_, c_ = (dx * Ms[0, i] + dy * Ms[1, i] + dz * Ms[2, i] for i in range(3))
        r_ = np.sqrt(a_ * a_ + b_ * b_)
        plank = np.abs((a_ / 1.55 + 0.5) - np.floor(a_ / 1.55 + 0.5) - 0.5)
        t_ = fp(0.5, 0.65) - 0.2 * np.clip((plank - 0.4) / 0.1, 0, 1)
        d_ = np.maximum(np.abs(c_ + 0.02 * r_ * r_) - t_, r_ - sr)
        notch = np.maximum(np.abs(a_ - 1.1 - 0.18 * b_) - 0.28 * np.clip(b_ - 0.6, 0, 9), 0.6 - b_)  # an axe split it
        return np.maximum(d_, -notch)

    f.add(Func(shield, sc - 5.6, sc + 5.6), k=0.0)
    sn_ = Ms @ UP
    rim = [sc + Ms @ np.array([sr * math.sin(t), sr * math.cos(t), -0.02 * sr * sr]) for t in np.linspace(0.62, 2 * math.pi - 0.02, 40)]
    f.add(Tube(rim, [0.6] * len(rim)), k=0.05)
    f.add(Ellipsoid(sc + sn_ * 0.4, (1.35, 1.35, 1.05), Ms), k=0.06)
    f.add(Torus(sc + sn_ * 0.45, sn_, 1.55, 0.32), k=0.05)
    longsword(f, np.array([-1.8, -17.6, G - 1.4]), (-0.22, -0.02, 1.0), (0.35, -1.0, 0.0), blade=8.4, grip=2.4, t=fp(0.9, 1.25), te=fp(0.5, 1.05))

    # ---- snow: rounded drifts over the rock, banked round everything that stands in it
    n2, n3 = Noise2(7.0, seed + 5), Noise2(2.2, seed + 6)

    def snow(X, Y, Zz):
        v = n2(X, Y) + 0.18 * n3(X, Y)
        for (x, y, r_, w_) in ((-9, -9.5, 4.0, 0.9), (-2.0, -17.5, 3.0, 0.9), (15.5, 7.0, 6.5, 0.9), (-6.6, 4.0, 5.5, 0.8), (-17, 3, 6, 0.7), (4, 17, 6, 0.6), (15, -9, 5, 0.6)):
            v = v + w_ * np.exp(-((X - x) ** 2 + (Y - y) ** 2) / (r_ * r_))
        q_ = np.clip((v + 0.05) / 0.75, 0, 1)
        top_ = G - 0.25 + 1.55 * np.sqrt(1 - (1 - q_) ** 2) * (1 + 0.15 * n3(X, Y))
        r_ = np.sqrt(X * X + Y * Y)
        return (Zz - (top_ - 2.4 * np.clip((r_ - R_top + 3.6) / 3.0, 0, 1) ** 2)) * 0.8

    f.add(Func(snow, (-R, -R, H - 0.6), (R, R, H + 2.4)), k=0.45)
    # snow lying on the boulder: a cap over its top, thinning out toward the boot
    def cap(X, Y, Zz):
        e = np.sqrt(((X - 7.6) / 4.6) ** 2 + ((Y + 7.6) / 7.0) ** 2) + 0.16 * n3(X, Y) + 0.12 * n2(X, Y)
        q_ = np.clip((1.0 - e) / 0.35, 0, 1)
        t_ = 0.75 * np.sqrt(1 - (1 - q_) ** 2) * (1 + 0.2 * n3(X, Y)) - 0.25
        return np.maximum((Zz - Z(rock_top) - t_) * 0.8, np.maximum(Z(rock_top - 1.0) - Zz, (e - 1.0) * 3.0))

    f.add(Func(cap, (0.0, -17.0, Z(rock_top - 1.0)), (14.5, 2.0, Z(rock_top + 1.2))), k=0.3)

    # ---- clip to the base
    X, Y, Zg = f.grid()
    low = np.clip((Zg - Z(6.0)) / 6.0, 0, 1)
    rr = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, (H - 0.6) - Zg).astype(np.float32)
    f.d = np.maximum(f.d, rr - (R_top - 0.3) - 0.6 * low).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        keep = [p_ for p_ in parts if p_.volume() > 0.5 and p_.bounding_box()[2] < H]
        print("dropped", [(round(p_.volume(), 2), [round(v, 1) for v in p_.bounding_box()]) for p_ in parts if p_ not in keep])
        m = keep[0]
        for p_ in keep[1:]:
            m = m + p_
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the helm above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/frost_giant.py",
#  "items": [
#   {"id": "detail:frost_giant", "name": "Frost Giant", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.0, "preview": "dnd-minis/previews/detail/frost_giant.jpg", "hp": 149, "armor_class": 15, "challenge": 8.0, "stat_block": "Frost Giant (SRD 5.2)", "engraved": "HP 149",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["giant"],
#     "damage": ["cold", "piercing", "slashing"],
#     "environment": ["arctic", "mountain"],
#     "features": ["braided beard", "broken shield", "fur boots", "fur mantle", "ice crystals", "snow", "sword"],
#     "gear": ["belt", "bracers", "fur cloak", "horned helm", "war horn"],
#     "immunity": ["cold"],
#     "pose": ["one boot on a boulder, greataxe raised at his right side, left fist clenched"],
#     "race": ["frost giant"],
#     "role": ["raider"],
#     "weapons": ["greataxe"]}}
#  ]}
# ///
