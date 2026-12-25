"""Fire Giant, Huge, on the 50 mm Large base (#1126): a smith-warlord striding off his forge floor, burning
greatsword raised in the right fist, a throwing hammer swinging low from the left.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`) with a dwarf's proportions at giant
size: short legs, a barrel chest, long arms, a big head. The Frost Giant is its counterpart in fur and hide; this
one is all plate.
- Head: heavy brow, broad nose, cheek guards, an iron crown of points with fire rising inside it, a moustache and
  a beard of tapering flames, and burning hair streaming down the back.
- Armour: keeled breastplate over three overlapping waist hoops (relief in body coordinates), three-lame pauldrons
  with rolled, riveted rims, laminated tassets over a leather skirt, winged knee cops, keeled greaves,
  lamed sabatons, flared gauntlets.
- Greatsword: broad fullered blade with a clipped guard, tongues of fire along both edges. Hammer: square,
  bevelled, banded head on a bound haft.

Base: a floor of basalt columns split by a channel of lava with ropy skin, taller columns behind, the giant's
anvil with a blade left on it, and a knight's helm for scale.

FDM: thicker blade, flame tips and rims; the finest grooves left out.

Name, size and hit points from SRD 5.2 (CC-BY-4.0); original sculpt.

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np
from scipy.ndimage import gaussian_filter
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise2, OpList, Sphere, rot_matrix
from detailed.arms import Plate
from detailed.balor_demon import flame
from detailed.canine import _n
from detailed.folk import Torus
from detailed.ghoul import _flap
from detailed.human import Inter, Plane, arm_ops, boot_ops, fist_ops, leg_ops, solve_pose, torso_ops
from detailed.undead import Tube, spline

META = {"name": "Fire Giant", "diam": 50.0, "size": "L", "height": 44.0, "color": (150, 84, 62)}
TAGS = {"category": "monster", "race": "fire giant", "creature_type": "giant", "role": "smith-warlord",
        "weapons": ["greatsword", "throwing hammer"], "gear": ["iron crown", "belt", "gauntlets", "anvil"],
        "armor": "plate",
        "features": ["beard of flames", "burning hair", "burning sword", "layered pauldrons", "tassets",
                     "basalt columns", "lava", "anvil", "knight's helm"],
        "pose": "striding, burning greatsword raised at his right side, throwing hammer low in the left hand"}
HEAD_TOP = None
UP = np.array([0, 0, 1.0])


def _lames(top, s, d, w0, w1, L, n, t, cup=0.05):
    """A hanging defence of n overlapping lames: from `top` along d, s its width axis; each lame steps out over
    the next, the last one ends in a shallow point. A raised keel runs down the middle."""
    d = _n(d)
    s = _n(s - d * (s @ d))
    nn = np.cross(s, d)
    top = np.asarray(top, float)

    def fn(X, Y, Z):
        px, py, pz = X - top[0], Y - top[1], Z - top[2]
        u, v, w = (px * e[0] + py * e[1] + pz * e[2] for e in (s, d, nn))
        q = np.clip(v / L, 0, 0.9999) * n
        fr = q - np.floor(q)
        hw = w0 + (w1 - w0) * np.clip(v / L, 0, 1)
        rim = np.clip(1 - np.abs(np.abs(u) - hw + 0.42) / 0.36, 0, 1)
        out = w + cup * u * u - 0.36 * fr - 0.22 * rim - 0.28 * np.clip(1 - np.abs(u) / 0.5, 0, 1)
        end = v - L + 0.09 * u * u
        return np.maximum(np.maximum(out - t / 2, -w - cup * u * u - t / 2), np.maximum(np.abs(u) - hw, np.maximum(-v, end))) * 0.8

    ext = np.abs(s) * (max(w0, w1) + 0.2) + np.abs(d) * L / 2 + np.abs(nn) * (t + 1.0 + cup * max(w0, w1) ** 2)
    c = top + d * L / 2
    return Func(fn, c - ext, c + ext)


def _anvil(ops, c, yaw):
    """The giant's anvil: spread foot, waist, face with a hardie hole, horn; a half-forged blade lies across it."""
    M = rot_matrix(0, 0, yaw)
    q = lambda *a: c + M @ np.array(a, float)  # noqa: E731
    ops.append(("add", Box(q(0, 0, 0.9), (3.6, 2.5, 1.1), 0.3, M), 0.05))
    ops.append(("add", Box(q(0, 0, 2.6), (2.0, 1.5, 1.9), 0.3, M), 0.9))
    ops.append(("add", Box(q(-0.3, 0, 5.2), (4.0, 1.9, 1.25), 0.25, M), 0.7))
    ops.append(("add", Cone(q(3.2, 0, 5.3), q(7.2, 0, 6.0), 1.35, config.fdm_pick(0.45, 0.6)), 0.3))
    ops.append(("sub", Box(q(-3.3, 0.5, 6.6), (0.4, 0.4, 0.6), 0.05, M), 0.03))
    u, v = M @ np.array([0.25, 0.97, 0.0]), M @ np.array([0.97, -0.25, 0.0])
    t = config.fdm_pick(0.9, 1.2)
    ops.append(("add", Plate(q(0.2, 0, 6.6), u, v, [(-4.6, -0.55), (3.2, -0.95), (4.9, 0), (3.2, 0.95), (-4.6, 0.55)], t), 0.05))


def _floor(H, R_top, seed, feet, tall):
    """Basalt floor: polygonal column tops at stepped heights with open joints, and a lava channel through them."""
    rng = np.random.default_rng(seed)
    a = 4.3
    pts = np.array([((i + 0.5 * (j % 2)) * a, j * a * 0.866) for i in range(-8, 9) for j in range(-8, 9)])
    pts = pts + rng.uniform(-0.16, 0.16, pts.shape) * a
    ht = rng.choice([0.8, 1.15, 1.5, 1.85], len(pts))
    for x, y, r, z in feet:
        ht[np.hypot(pts[:, 0] - x, pts[:, 1] - y) < r] = z
    for x, y, z in tall:
        ht[np.argmin(np.hypot(pts[:, 0] - x, pts[:, 1] - y))] = z
    tree = cKDTree(pts)
    n1, n2 = Noise2(1.4, seed + 1), Noise2(4.0, seed + 2)
    fp = config.fdm_pick
    joint = fp(0.42, 0.55)

    def chan(X, Y):  # signed distance to the lava's bank: a stream from the front left to the right rim
        yc = -14.2 + 0.17 * X + 1.6 * np.sin(0.26 * X + 0.6)
        return np.abs(Y - yc) - (2.7 + 0.7 * n2(X, Y)), Y - yc

    def fn(X, Y, Z):
        XX, YY = np.broadcast_arrays(X[:, :, :1], Y[:, :, :1])
        d, i = tree.query(np.stack([XX.ravel(), YY.ravel()], 1), k=3, workers=-1)
        gap = ((d[:, 1] ** 2 - d[:, 0] ** 2) / (2 * np.linalg.norm(pts[i[:, 1]] - pts[i[:, 0]], axis=1))).reshape(XX.shape)
        top = ht[i[:, 0]].reshape(XX.shape) + 0.07 * n1(XX, YY) - 0.35 * np.clip(1 - gap / 0.45, 0, 1)
        r = np.hypot(XX, YY)
        top = np.minimum(top, 0.05 + 1.3 * np.clip(R_top - 0.5 - r, 0, 40) + 30 * np.clip(R_top - 1.8 - r, 0, 1))
        cd, v = chan(XX, YY)
        rock = np.maximum(Z - H - top, joint * 0.5 - gap)
        rock = np.minimum(rock, Z - H - 0.05)  # floor of the joints
        rope = 0.3 * np.sin(2.6 * XX + 1.1 * v * v * 0.35 + 1.5 * n2(XX * 0.8, YY * 0.8)) * np.clip(-cd / 0.8, 0, 1)
        lava = Z - H - 0.35 - rope - 0.15 * n1(XX * 0.6, YY * 0.6)
        out = np.where(cd > 0, rock, lava)
        bank = np.maximum(-cd - 0.45, Z - H - 0.95 - 0.25 * n1(XX, YY))  # chilled crust along the bank
        bank = np.maximum(bank, cd - fp(0.45, 0.7))
        out = np.minimum(out, bank)
        out = np.maximum(out, H - 0.7 - Z) * 0.75
        # round off arrises, and slivers left where the lava cuts a column
        return gaussian_filter(np.clip(out, -1.5, 1.5), fp(0.1, 0.3) / (X[1, 0, 0] - X[0, 0, 0]), mode="nearest")

    return Func(fn, (-R_top, -R_top, H - 0.7), (R_top, R_top, H + 15.0))


def build(seed=1126):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp, fdm = config.fdm_pick, config.FDM
    h = config.vox(0.176)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    G = {-1: 1.4, 1: 1.4}
    pose = dict(scale=1.5, pelvis=(0.0, 1.8, Z(18.9)), pelvis_rot=(3, 0, -7), chest_rot=(7, 2, 14),
                head_rot=(4, 0, -4), head_scale=1.3, span_mul=1.32, arm_mul=1.12, leg_mul=0.87,
                ankle={-1: (-7.4, -4.4, Z(G[-1] + 2.2)), 1: (7.6, 5.6, Z(G[1] + 2.2))},
                knee_pole={-1: (-0.35, -1.0, 0.0), 1: (0.5, -1.0, 0.0)}, toe={-1: (-0.25, -1, 0), 1: (0.6, -1, 0)},
                hand={-1: (-15.6, -6.6, Z(27.0)), 1: (15.6, -4.6, Z(17.4))},
                elbow_pole={-1: (-0.8, 0.5, -0.9), 1: (1.0, 0.8, 0.1)})
    J = solve_pose(pose)
    s, hs, Rc, Rp, Rh = J["s"], J["hs"], J["Rc"], J["Rp"], J["Rh"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    Pp = lambda q: J["pelvis"] + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    P = lambda q: J["head"] + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    E = lambda q, r, M=None: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh if M is None else Rh @ M)  # noqa: E731
    f = Field((-R - 0.5, -R - 0.5, H - 0.7), (R + 0.5, R + 0.5, Z(58.0)), h)

    # ---- torso: breastplate and back plate over waist hoops
    ops = torso_ops(J, belly=1.0, chest_mul=1.27)
    ops.append(("add", Ellipsoid(Pc((0, -0.5, 0.3)), np.array([3.7, 2.6, 2.7]) * s, Rc), 1.0))
    for sx in (-1, 1):
        ops += leg_ops(J, sx, trouser=1.22)
    f.apply_ops(ops)
    idx = np.nonzero(np.abs(f.d) < 1.4)
    W = f.lo + f.h * np.stack(idx, 1)
    q = (W - J["chest"]) @ Rc / s
    zp = ((W - J["pelvis"]) @ Rp)[:, 2]
    front = -q[:, 1]
    arch = -1.75 + 0.05 * q[:, 0] ** 2  # lower edge of the breastplate, dipping to the middle
    dz = q[:, 2] - arch
    rel = np.zeros(len(W))
    up_ = dz > 0
    rel[up_] = 0.62 + 0.30 * np.clip(1 - np.abs(dz[up_] - 0.24) / 0.2, 0, 1)  # raised border
    keel = np.clip(1 - np.abs(q[:, 0]) / 0.42, 0, 1)
    rel += np.where(up_, 0.38 * keel, 0.0)
    if not fdm:  # an engraved line inside the border
        rel -= np.where(up_, 0.22 * np.clip(1 - np.abs(dz - 0.68) / 0.12, 0, 1), 0)
    hoop = np.clip(-dz / 0.95, 0, 9)
    rel[~up_] = 0.52 * (hoop - np.floor(hoop))[~up_]  # each hoop flares out over the next
    m = np.clip((zp + 0.2) / 0.6, 0, 1) * np.clip((9.4 - np.hypot(q[:, 0], q[:, 1]) * s) / 0.8, 0, 1) * np.clip((3.1 - q[:, 2]) / 0.4, 0, 1)
    f.d[idx] -= ((rel - 0.1) * m * fp(1.0, 0.85)).astype(np.float32)
    # rivets along the border
    for a in np.linspace(0, 2 * math.pi, 26, endpoint=False):
        d = Rc @ np.array([math.sin(a), -math.cos(a), 0.0])
        p = f.surface_point(Pc((0, 0, -1.35 + 0.2 * abs(math.sin(a)) ** 2)), d, t_max=10)
        if p is not None:
            f.add(Sphere(p, fp(0.32, 0.42)), k=0.04)

    # ---- arms
    f.apply_ops(arm_ops(J, -1, sleeve=1.25, bare_forearm=False) + arm_ops(J, 1, sleeve=1.25, bare_forearm=False))
    for sx in (-1, 1):
        sh, el = J[("sh", sx)], J[("elbow", sx)]
        ax = _n(el - sh)
        ln = float(np.linalg.norm(el - sh))
        fr = _n(np.cross(np.cross(ax, _n(J[("wrist", sx)] - el)), ax))
        M = np.stack([np.cross(fr, ax), fr, ax], 1)
        f.add(Ellipsoid(sh + ax * ln * 0.6 + fr * 0.7, (1.6, 1.5, 2.5), M), k=0.3)
        f.add(Ellipsoid(sh + ax * ln * 0.55 - fr * 0.7, (1.6, 1.4, 2.8), M), k=0.3)

    # ---- leather skirt and tassets
    zb = Pp((0, 0, 0.3))
    for k in range(13):
        a = math.radians(-7 - 180 + 360 * (k + 0.5) / 13)
        d = np.array([math.sin(a), -math.cos(a), 0.0])
        p = f.surface_point(zb, d, t_max=10.0)
        if p is not None:
            f.add(_flap(p - d * 0.4, np.cross(d, UP), d, 7.4, 1.6, 2.05, fp(1.15, 1.35), 0.14, 1.2, seed + k,
                        lean=0.22 + 0.2 * max(0.0, -d[1]), jag=0.12), k=0.25)
    for deg, L_, w in ((-38, 7.4, 2.35), (38, 7.4, 2.35), (-92, 6.8, 2.2), (92, 6.8, 2.2), (-146, 6.4, 2.2), (146, 6.4, 2.2), (0, 5.4, 1.35), (180, 5.4, 1.5)):
        a = math.radians(deg - 7)
        d = np.array([math.sin(a), -math.cos(a), 0.0])
        p = f.surface_point(Pp((0, 0, 0.55)), d, t_max=10.0)
        if p is None:
            continue
        # hang clear of whatever lies below: lean out until the lower end is on the surface
        lo = f.surface_point(Pp((0, 0, 0.55)) - UP * L_ * 0.8, d, t_max=14.0)
        o = 0.2 if lo is None else np.clip(((lo - p) @ d + 0.3) / (L_ * 0.8), 0.12, 0.85)
        f.add(_lames(p + d * 0.1, np.cross(d, UP), d * o - UP, w, w * 1.12, L_, 4 if L_ > 6 else 3, fp(1.1, 1.6)), k=0.08)

    # ---- belt
    bc = Pp((0, 0, 1.05))
    ring = [f.surface_point(bc, Rp @ np.array([math.sin(a), -math.cos(a), 0.0]), t_max=8.5) for a in np.linspace(0, 2 * math.pi, 49)]
    ring = [p for p in ring if p is not None]
    for dz_ in (-0.55, 0.0, 0.55):
        f.add(Tube([p + UP * dz_ for p in ring], [0.78 if dz_ == 0 else 0.62] * len(ring)), k=0.08)
    fw = _n(Rp @ np.array([0, -1.0, 0]))
    sd = np.cross(fw, UP)
    bp = ring[0] + fw * 0.45
    f.add(Cone(bp - fw * 0.6, bp + fw * 0.1, 2.0, 1.85), k=0.06)
    f.add(Torus(bp + fw * 1.3, fw, 1.75, 0.4), k=0.08)
    fl = [(0.0, 1.35), (0.55, 0.35), (0.95, 0.55), (0.75, -0.55), (0.0, -1.1), (-0.75, -0.55), (-0.95, 0.55), (-0.55, 0.35)]
    f.add(Plate(bp + fw * 1.75, sd, UP, fl, fp(0.9, 1.1)), k=0.08)  # flame badge

    # ---- greaves, knee cops, sabatons
    for sx in (-1, 1):
        an, kn, toe = J[("ankle", sx)], J[("knee", sx)], _n(J[("toe", sx)] * np.array([1, 1, 0]))
        bo, _bd = boot_ops({**J, "s": 1.3 * s}, sx, cuff=False, top=0.45, ground=Z(G[sx]) - 0.05)
        f.apply_ops(bo)
        ax = _n(kn - an)
        ln = float(np.linalg.norm(kn - an))
        fr = _n(toe - ax * (toe @ ax))
        side = np.cross(ax, fr)
        f.add(Cone(an + ax * 0.2, an + ax * ln * 0.45, 1.75, 2.35), k=0.2)
        f.add(Cone(an + ax * ln * 0.45, an + ax * ln * 0.82, 2.35, 2.15), k=0.2)
        f.add(Cone(an + ax * 0.6 + fr * 1.35, an + ax * ln * 0.8 + fr * 1.95, 0.55, 0.65), k=0.35)  # keel
        f.add(Torus(an + ax * 0.5, ax, 1.95, 0.42), k=0.12)
        f.add(Torus(an + ax * ln * 0.78, ax, 2.3, 0.45), k=0.12)
        for sg in (-1, 1):  # straps' rivets
            for t in (0.25, 0.5):
                p = f.surface_point(an + ax * ln * t, _n(fr + sg * side * 1.3), t_max=5)
                if p is not None:
                    f.add(Sphere(p, fp(0.32, 0.42)), k=0.04)
        kc = kn + fr * 0.8
        Mk = np.stack([side, fr, ax], 1)
        f.add(Ellipsoid(kc, (2.35, 2.05, 2.25), Mk), k=0.1)
        f.add(Cone(kc + fr * 1.5, kc + fr * 3.1 + ax * 0.35, 1.0, fp(0.35, 0.55)), k=0.35)
        for t, rr_ in ((-1.0, 2.05), (1.0, 2.05)):
            f.add(Torus(kc + ax * t, ax, rr_ - 0.12, 0.34), k=0.08)
        o = side * (1 if side[0] * sx > 0 else -1)
        fan = [(0, -1.5), (1.6, -2.0), (2.1, -0.7), (1.75, 0.0), (2.1, 0.8), (1.6, 2.0), (0, 1.5)]
        f.add(Plate(kc + o * 1.5 - fr * 0.1, _n(o - fr * 0.35), ax, fan, fp(0.95, 1.4)), k=0.15)
        # sabaton lames: stepped relief along the foot
        idx = np.nonzero(np.abs(f.d) < 0.8)
        W = f.lo + f.h * np.stack(idx, 1)
        rel = W - an
        v, u = rel @ toe, rel @ np.cross(toe, UP)
        z = W[:, 2] - Z(G[sx])
        w = np.clip((v - 1.0) / 0.4, 0, 1) * np.clip((6.6 - v) / 0.3, 0, 1) * np.clip((2.6 - np.abs(u)) / 0.3, 0, 1) * np.clip((z - 0.35) / 0.3, 0, 1) * (z < 4.2)
        c = (v + 0.10 * u * u) / 1.15
        f.d[idx] -= (w * fp(0.42, 0.34) * (c - np.floor(c) - 0.4)).astype(np.float32)

    # ---- pauldrons: lames of revolution about the shoulder axis, the lower ones tucked under the upper
    for sx in (-1, 1):
        sh, el = J[("sh", sx)], J[("elbow", sx)]
        ax = _n(_n(el - sh) + np.array([sx * 0.75, 0, 0.15]))
        e1 = _n(np.cross(ax, (0, 1.0, 0.1)))
        e2 = np.cross(ax, e1)
        M = np.stack([e1, e2, ax], 1)
        c0 = sh + UP * 0.5 - ax * 0.4
        for j, (off, r_, L_, cut) in enumerate(((2.5, 3.35, 3.4, 1.5), (1.3, 3.75, 3.4, 1.4), (0.0, 4.2, 3.7, 1.2))):
            c = c0 + ax * off
            f.add(Inter(Ellipsoid(c, (r_, r_, L_), M), Plane(c + ax * cut, ax), 0.15), k=0.05)
            rr_ = r_ * math.sqrt(1 - (cut / L_) ** 2)
            f.add(Torus(c + ax * (cut - 0.1), ax, rr_ - 0.05, fp(0.42, 0.52)), k=0.1)
            nr = 16
            for i in range(nr):
                a = 2 * math.pi * (i + 0.5 * (j % 2)) / nr
                zz = cut - 1.0
                f.add(Sphere(c + ax * zz + (e1 * math.cos(a) + e2 * math.sin(a)) * r_ * math.sqrt(1 - (zz / L_) ** 2), fp(0.3, 0.42)), k=0.04)
        # three spikes along the crest
        for a, L_ in ((-0.75, 2.6), (0.0, 3.4), (0.75, 2.6)):
            d = _n(_n(UP - ax * (UP @ ax)) * math.cos(a) + np.cross(ax, _n(UP - ax * (UP @ ax))) * math.sin(a) + ax * 0.25)
            p = f.surface_point(c0, d, t_max=8)
            if p is not None:
                f.add(Torus(p + d * 0.05, d, 0.95, 0.35), k=0.1)
                f.add(Cone(p - d * 0.4, p + d * L_, 0.95, fp(0.34, 0.55)), k=0.1)
    # gorget
    for t, r_ in ((-0.5, 3.5), (0.35, 3.1), (1.1, 2.75)):
        f.add(Torus(J["neck"] + Rc @ np.array([0, -0.1, t]) * 1.0, Rc @ np.array([0, -0.25, 1.0]), r_, 0.6), k=0.2)

    # ---- gauntlets
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(wr - el)
        ln = float(np.linalg.norm(wr - el))
        a_, b_ = el + ax * ln * 0.36, el + ax * ln * 0.97
        f.add(Cone(a_, b_, 2.25, 1.55), k=0.05)
        for t, r_, w in ((-0.55, 2.35, 0.5), (0.3 * ln, 2.0, 0.34), (0.61 * ln, 1.6, 0.42)):
            f.add(Torus(a_ + ax * t, ax, r_, w), k=0.1)
        e1 = _n(np.cross(ax, (0.2, 0.3, 1.0)))
        e2 = np.cross(ax, e1)
        for i in range(10):
            a = 2 * math.pi * i / 10
            f.add(Sphere(a_ + ax * 0.7 + (e1 * math.cos(a) + e2 * math.sin(a)) * 2.12, fp(0.32, 0.42)), k=0.04)
        f.add(Ellipsoid(el - ax * 0.1, (1.95, 1.95, 1.95)), k=0.15)  # elbow cop
        o = _n(_n(el - J[("sh", sx)]) - ax)
        f.add(Cone(el + o * 1.3, el + o * 3.0, 0.9, fp(0.36, 0.55)), k=0.3)

    # ---- greatsword in the right fist
    hand = J[("hand", -1)]
    ax = _n(np.array([-0.17, -0.06, 1.0]))
    bd = _n(np.array([1.0, -0.42, 0.0]) - ax * (np.array([1.0, -0.42, 0.0]) @ ax))
    nrm = np.cross(ax, bd)
    rs = 0.85
    f.add(Cone(hand - ax * 5.6, hand + ax * 3.0, rs, rs), k=0.0)
    for zz in np.arange(-4.6, 2.6, fp(0.62, 1.1)):
        f.add(Torus(hand + ax * zz, _n(ax + bd * 0.18), rs + 0.02, fp(0.25, 0.36)), k=0.05)
    f.add(Sphere(hand - ax * 6.3, 1.4), k=0.1)
    f.add(Torus(hand - ax * 6.3, nrm, 1.25, 0.4), k=0.08)
    g = hand + ax * 3.4
    f.add(Plate(g, bd, ax, [(-4.6, 0.9), (-4.9, -0.2), (-3.6, -0.75), (3.6, -0.75), (4.9, -0.2), (4.6, 0.9), (3.4, 0.45), (1.6, 0.95), (-1.6, 0.95), (-3.4, 0.45)], 1.7, rr=0.2), k=0.08)
    f.add(Sphere(g + nrm * 0.6, 0.85), k=0.1)
    f.add(Sphere(g - nrm * 0.6, 0.85), k=0.1)
    BL = 23.0
    blade = [(-1.75, 0.3), (1.75, 0.3), (1.95, 3.0), (2.15, BL - 5.0), (0.0, BL), (-2.15, BL - 5.0), (-1.95, 3.0)]
    f.add(Plate(g, bd, ax, blade, fp(1.45, 1.8), te=fp(0.5, 1.1), bevel=1.3, edge_mask=[False] + [True] * 6), k=0.1)
    for face in (-1, 1):
        f.sub(Cone(g + ax * 2.5 + nrm * face * fp(0.95, 1.15), g + ax * (BL - 7.0) + nrm * face * fp(0.95, 1.15), 0.5), k=0.05)
    fo = []
    for sg in (-1, 1):
        for j, t in enumerate(np.linspace(3.2, BL - 3.4, 7)):
            L_ = (4.4, 5.4, 4.8, 5.8, 5.0, 5.6, 4.6)[(j + (sg > 0) * 2) % 7]
            wv = nrm * (0.35 if (j + (sg > 0)) % 2 else -0.35)
            flame(fo, g + ax * t + bd * sg * min(1.75, 0.45 * (BL - t)), _n(bd * sg * 0.55 + ax + wv), L_, fp(0.78, 0.88), bd * sg)
    flame(fo, g + ax * (BL - 1.6), _n(ax + bd * 0.1), 5.6, 0.95, bd)
    f.apply_ops(fo)
    f.add(Cone(J[("wrist", -1)], hand, 0.9 * s, 0.78 * s), k=0.4)
    fb, fd = fist_ops(hand, ax, _n(hand - J[("elbow", -1)]) * 0.6 + np.array([-0.8, -0.35, 0.1]), s=1.72, rh=rs)
    f.apply_ops(fb + fd)

    # ---- throwing hammer in the left fist
    hand = J[("hand", 1)]
    ax = _n(np.array([0.10, -0.52, -0.85]))
    fw_ = _n(np.array([0.75, -0.6, 0.0]) - ax * (np.array([0.75, -0.6, 0.0]) @ ax))
    sd_ = np.cross(ax, fw_)
    f.add(Cone(hand - ax * 4.6, hand + ax * 9.4, 0.85, 0.85), k=0.0)
    f.add(Sphere(hand - ax * 4.8, 1.2), k=0.1)
    for zz in np.arange(-3.6, 4.2, fp(0.62, 1.1)):
        f.add(Torus(hand + ax * zz, _n(ax + fw_ * 0.18), 0.87, fp(0.25, 0.36)), k=0.05)
    hc = hand + ax * 8.4
    M = np.stack([fw_, sd_, ax], 1)
    f.add(Box(hc, (3.0, 1.75, 1.75), 0.25, M), k=0.08)
    for sg in (-1, 1):
        f.add(Box(hc + fw_ * sg * 3.3, (1.0, 2.25, 2.25), 0.35, M), k=0.15)
        f.add(Box(hc + fw_ * sg * 4.1, (0.6, 1.85, 1.85), 0.3, M), k=0.1)
        for a in (-1, 1):  # corner rivets on the bands
            for b in (-1, 1):
                f.add(Sphere(hc + fw_ * sg * 3.3 + sd_ * a * 2.25 + ax * b * 1.2, fp(0.34, 0.45)), k=0.04)
    f.add(Box(hc, (0.75, 2.05, 2.05), 0.25, M), k=0.08)
    f.add(Cone(hc + ax * 1.8, hc + ax * 2.9, 0.95, 0.6), k=0.1)
    f.add(Cone(J[("wrist", 1)], hand, 0.9 * s, 0.78 * s), k=0.4)
    fb, fd = fist_ops(hand, ax, _n(hand - J[("elbow", 1)]) * 0.6 + np.array([0.9, -0.2, 0.1]), s=1.72, rh=0.85)
    f.apply_ops(fb + fd)

    # ---- head
    f.apply_ops([("add", E((0, 0.2, 0.1), (2.0, 2.2, 2.2)), 0.35), ("add", E((0, -0.75, -1.15), (1.85, 1.5, 1.6)), 0.7),
                 ("add", E((0, -1.72, 0.52), (1.55, 0.62, 0.42)), 0.35)])
    for sx in (-1, 1):
        f.add(E((sx * 1.05, -1.72, -0.6), (0.62, 0.6, 0.42)), k=0.3)
        f.sub(E((sx * 0.74, -2.32, -0.02), (0.5, 0.5, 0.32)), k=0.14)
        f.add(Sphere(P((sx * 0.72, -1.84, -0.04)), 0.34 * hs), k=0.03)
        f.add(E((sx * 0.72, -2.08, 0.22), (0.52, 0.22, 0.14), rot_matrix(0, sx * 18, 0)), k=0.07)
        f.add(E((sx * 0.72, -2.06, -0.32), (0.46, 0.2, 0.12)), k=0.07)
        bo = []
        flame(bo, P((sx * 0.35, -2.3, 0.42)), Rh @ np.array([sx * 0.8, -0.1, 0.5]), 2.9, 0.5, UP, k=0.1)  # burning eyebrows
        f.apply_ops(bo)
        f.add(Sphere(P((sx * 0.48, -2.4, -0.75)), 0.36 * hs), k=0.12)
    f.add(Cone(P((0, -2.05, 0.25)), P((0, -2.72, -0.66)), 0.34 * hs, 0.5 * hs), k=0.18)
    f.add(E((0, -2.15, -1.78), (0.75, 0.36, 0.24)), k=0.1)
    f.sub(E((0, -2.45, -1.48), (0.72, 0.4, 0.17)), k=0.08)
    # beard, back rows first: flames that fall from the jaw and lick outward at the tips
    bo = []
    for nb, y0, z0, L0, r0, out in ((11, -0.9, -1.3, 5.2, 0.85, 0.35), (9, -1.5, -1.9, 7.4, 0.95, 0.42), (6, -2.0, -2.15, 8.6, 0.95, 0.5)):
        for j in range(nb):
            u = -1 + 2 * j / (nb - 1)
            p = P((1.8 * u * (1 - 0.15 * (nb < 9)), y0 + 0.9 * u * u, z0 + 0.95 * u * u))
            d = _n(Rh @ np.array([0.55 * u, -out, -1.0]))
            flame(bo, p, d, L0 * (1.0 - 0.38 * abs(u)) * rng.uniform(0.92, 1.1), r0, np.array([u + 0.3 * (-1) ** j, -0.5, 0]), k=0.12)
    f.apply_ops(bo)
    for sx in (-1, 1):  # moustache
        Q = spline([P((sx * 0.08, -2.55, -1.1)), P((sx * 0.85, -2.6, -1.3)), P((sx * 1.6, -2.35, -1.9)), P((sx * 2.2, -2.3, -2.5)), P((sx * 2.7, -2.3, -2.2))], 4)
        f.add(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.45, 1], [0.6, 0.85, fp(0.34, 0.54)]).tolist(), exact=True), k=0.08)
        # cheek guards
        pl = [(-1.0, 0.9), (0.95, 0.9), (0.75, -0.6), (0.15, -1.9), (-0.7, -1.3)]
        f.add(Plate(P((sx * 1.98, -0.75, -0.2)), Rh @ _n(np.array([-sx * 0.28, -1.0, 0])), Rh @ UP, np.array(pl) * hs, fp(1.0, 1.2), rr=0.15), k=0.1)
        for z_ in (0.35, -0.7):
            f.add(Sphere(P((sx * 2.25, -0.8, z_ - 0.2)), fp(0.34, 0.44)), k=0.04)

    # ---- burning hair down the back
    bo = []
    for row_, (nb, zz, L0) in enumerate(((9, -1.0, 8.6), (8, 0.2, 7.4), (7, 1.2, 5.6))):
        for j in range(nb):
            a = math.radians(-78 + 156 * j / (nb - 1))
            sn, c = math.sin(a), math.cos(a)
            p = P((2.0 * sn, 0.4 + 1.95 * c, zz))
            d = _n(np.array([0.5 * sn, 0.55 * c + 0.12 + 0.12 * row_, -1.0]))
            flame(bo, p, d, L0 * (0.72 + 0.28 * c) * rng.uniform(0.9, 1.12), 1.0, np.array([0.5 * (-1) ** j, 1.0, 0.2]), k=0.12)
    f.apply_ops(bo)

    # ---- crown of points, fire inside it
    up_h = Rh @ UP
    cy, rx, ry = 0.15, 2.38, 2.62

    def crown(X, Y, Zz):
        dx, dy, dz_ = X - J["head"][0], Y - J["head"][1], Zz - J["head"][2]
        a_, b_, c_ = (dx * Rh[0, i] + dy * Rh[1, i] + dz_ * Rh[2, i] for i in range(3))
        a_, b_, c_ = a_ / hs, b_ / hs - cy, c_ / hs - 0.62
        fl_ = 1 + 0.07 * c_
        r_ = np.sqrt((a_ / (rx * fl_)) ** 2 + (b_ / (ry * fl_)) ** 2)
        th = np.arctan2(a_, -b_)
        k_ = th * 8 / (2 * math.pi)
        tri = np.abs(k_ - np.round(k_)) * 2
        big = np.where(np.round(k_) % 2 == 0, 1.0, 0.62)
        top = 1.0 + 1.75 * big * np.clip(1 - tri * 1.35, 0, 1)
        sh_ = np.abs(r_ - 1.0) * 2.45 - fp(0.25, 0.34) * np.clip(0.55 + 0.6 * (top - c_), fp(0.6, 0.85), 1)
        return np.maximum(sh_, np.maximum(-c_, (c_ - top) * 0.45)) * hs * 0.9

    f.add(Func(crown, P((0, cy, 2.0)) - 7.0, P((0, cy, 2.0)) + 7.0), k=0.03)
    for z_, w in ((0.68, 0.5), (1.5, 0.36)):
        f.add(Tube([P((rx * 1.03 * math.sin(a), cy - ry * 1.03 * math.cos(a), z_)) for a in np.linspace(0, 2 * math.pi, 49)], [w] * 49), k=0.05)
    for j in range(8):
        a = 2 * math.pi * j / 8
        f.add(Sphere(P((rx * 1.09 * math.sin(a), cy - ry * 1.09 * math.cos(a), 1.1)), 0.55 if j % 2 == 0 else 0.4), k=0.05)
    f.add(E((0, 0.15, 1.2), (2.1, 2.3, 1.2)), k=0.1)
    bo = []
    flame(bo, P((0, 0.2, 1.8)), _n(up_h + np.array([0, 0.25, 0])), 9.4, 1.7, np.array([0.6, 1, 0]), k=0.3)
    for j in range(6):
        a = 2 * math.pi * (j + 0.25) / 6
        d = np.array([math.sin(a), -math.cos(a), 0])
        flame(bo, P((1.15 * d[0], 0.2 + 1.3 * d[1], 1.7)), _n(up_h + 0.28 * d + np.array([0, 0.25, 0])), rng.uniform(5.8, 7.6), 1.15, d + np.array([0, 0.6, 0]), k=0.3)
    f.apply_ops(bo)
    HEAD_TOP = float(P((0, cy, 3.4))[2] - H)

    # ---- forge floor
    ank = {sx: J[("ankle", sx)] for sx in (-1, 1)}
    feet = []
    for sx in (-1, 1):
        t_ = _n(J[("toe", sx)])
        feet += [(ank[sx][0] + t_[0] * v, ank[sx][1] + t_[1] * v, 3.6, G[sx]) for v in (0.0, 3.5)]
    av = np.array([12.6, 14.0])
    feet.append((av[0], av[1], 5.0, 1.4))
    tall = [(-13.0, 14.6, 11.5), (-9.0, 17.0, 8.2), (-16.6, 11.0, 7.4), (-9.6, 13.0, 4.6), (-18.2, 7.0, 3.6), (-4.8, 19.0, 4.2), (-14.0, 9.0, 2.6), (20.0, 3.4, 2.6)]
    f.add(_floor(H, R_top, seed, feet, tall), k=0.12)
    ao = OpList()
    _anvil(ao.ops, np.array([av[0], av[1], Z(1.35)]), 155)
    # a knight's helm lying at the lava's edge
    hc = np.array([-17.0, -5.0, Z(2.7)])
    Mh = rot_matrix(10, -24, -30)
    ao.add(Ellipsoid(hc, (1.75, 2.0, 2.1), Mh), 0.05)
    ao.add(Cone(hc - Mh @ UP * 0.4, hc - Mh @ UP * 1.9, 1.7, 1.75), 0.1)
    ao.add(Tube([hc + Mh @ np.array([0, 2.05 * math.cos(a), 2.15 * math.sin(a)]) for a in np.linspace(0, math.pi, 12)], [0.4] * 12), 0.08)
    ao.sub(Box(hc + Mh @ np.array([0, -2.0, 0.35]), (1.35, 0.7, fp(0.24, 0.3)), 0.05, Mh), 0.04)
    ao.add(Cone(hc + Mh @ np.array([0, -1.95, 0.9]), hc + Mh @ np.array([0, -1.85, -1.8]), 0.38), 0.06)
    # loose flames where the lava breaks its skin
    for x, y, L_ in ((-12.6, -15.6, 4.6), (-11.2, -16.6, 3.2), (14.4, -11.8, 5.0), (15.9, -12.6, 3.6), (13.0, -12.8, 3.0)):
        flame(ao.ops, np.array([x, y, Z(0.4)]), np.array([0.12, 0.2, 1.0]), L_, 0.95, np.array([0.6, 0.4, 0]), k=0.4)
    f.apply_ops(ao.ops)

    # ---- clip to the base
    X, Y, Zg = f.grid()
    low = np.clip((Zg - Z(6.0)) / 6.0, 0, 1)
    f.d = np.maximum(f.d, (H - 0.6) - Zg).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.3) - 1.1 * low).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    base, _ = textured_base(D, "rocky", seed=seed)
    parts = sorted((base + f.to_manifold()).decompose(), key=lambda p: -p.volume())
    for p in parts[1:]:  # only sub-millimetre crumbs may be dropped
        if p.volume() > 0.5:
            raise RuntimeError(f"detached piece of {p.volume():.2f} mm3 at {p.bounding_box()}")
    return parts[0]


def measure_height(m):
    """Top of the crown's points above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/fire_giant.py",
#  "items": [
#   {"id": "detail:fire_giant", "name": "Fire Giant", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.0, "preview": "dnd-minis/previews/detail/fire_giant.jpg", "hp": 162, "armor_class": 18, "challenge": 9.0, "stat_block": "Fire Giant (SRD 5.1)", "engraved": "HP 162",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["giant"],
#     "damage": ["bludgeoning", "slashing"],
#     "environment": ["desert", "mountain", "plane-of-fire", "underdark", "urban"],
#     "features": ["anvil", "basalt columns", "beard of flames", "burning hair", "burning sword", "knight's helm", "lava", "layered pauldrons", "tassets"],
#     "gear": ["anvil", "belt", "gauntlets", "iron crown"],
#     "immunity": ["fire"],
#     "pose": ["striding, burning greatsword raised at his right side, throwing hammer low in the left hand"],
#     "race": ["fire giant"],
#     "role": ["smith-warlord"],
#     "weapons": ["greatsword", "throwing hammer"]}}
#  ]}
# ///
