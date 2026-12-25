"""Assassin (#1100), Medium, 25 mm base: a hooded killer crouched astride the ridge of a tiled roof, a light crossbow
levelled at someone in the street below, a poisoned shortsword held up and back in the other hand.

- Pose: a deep crouch, left foot forward, both soles flat on the tiles, the body leaning out over the gable.
- Head: the bandits' deep hood and cloth mask (`bandit_dagger.hood_ops`, `bandit_kit.mask_ops`), brows drawn down.
- Armour: a studded leather jerkin with a split skirt, three-lame shoulder guards, laced bracers and shin guards.
- Gear: a bandolier with four stoppered poison vials, a belt with a buckle and a pouch, a bolt case on the right hip,
  a thigh sheath with two throwing knives.
- Cloak: caught by the wind, streaming back and to the right, with deep folds and a torn hem.
- Weapons: the crossbow has a laminated bow, a string drawn to the nut, a loaded bolt and a stirrup; the shortsword a
  fullered blade with poison running down it.
- Base: a gabled roof cut out by the base: rows of round-ended tiles, ridge caps, a brick gable with bargeboards and a
  round window, a brick chimney with a pot, and the climbing rope made fast round it.

FDM: thicker blades, bow, string, straps and studs; the finest grooves left out.

Name, size and hit points from SRD 5.2 (CC-BY-4.0); shortsword, light crossbow and poison from its stat block, studded
leather from the SRD 5.1 one. The sculpt is an original design.

Conventions: millimetres, Z up, the assassin faces -Y, x > 0 is the left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed import bandit_kit as bk
from detailed.bandit_dagger import hood_folds, hood_ops
from detailed.canine import _basis, _n
from detailed.folk import Torus
from detailed.human import Blade, Skirt, add_strap, sleeve_folds, solve_pose, surface_ring, torso_ops
from detailed.undead import Tube, spline

META = {"name": "Assassin", "diam": 25.0, "size": "M", "height": 31.0, "color": (104, 108, 122)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "assassin",
        "weapons": ["shortsword", "light crossbow", "throwing knives"],
        "gear": ["hood", "mask", "cloak", "poison vials", "bandolier", "belt pouch", "bolt case", "climbing rope"],
        "armor": "leather", "features": ["tiled roof", "brick gable", "chimney", "wind-blown cloak"],
        "pose": "crouched astride a roof ridge, crossbow levelled, shortsword raised behind"}
INFO = {}
UP = np.array([0, 0, 1.0])
V = lambda *a: np.array(a, float)  # noqa: E731
RIDGE, SLOPE = 5.2, 0.42  # roof: height of the ridge line above the base top, fall per mm


class Sheet(Func):
    """Cloth: a surface given as a dense grid of points (n, m, 3), thickened to t with a round rim."""

    def __init__(self, S, t):
        P = np.asarray(S, float).reshape(-1, 3)
        self.tree, self.h, m = cKDTree(P), 0.5 * t, 0.5 * t + 0.6
        super().__init__(self._d, P.min(0) - m, P.max(0) + m)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        q = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        d = self.tree.query(q, distance_upper_bound=self.h + 1.2, workers=-1)[0]
        return (np.minimum(d, self.h + 1.2) - self.h).reshape(X.shape)


def pose(H):
    s = 1.04
    foot = lambda x: H + RIDGE - SLOPE * (abs(x) + 0.55) + 0.14  # noqa: E731  sole height on the tiles
    p = {"scale": s, "pelvis": (0.0, 1.7, H + 13.6), "pelvis_rot": (16, 0, -8), "chest_rot": (12, 0, 14), "head_rot": (-26, 2, -10),
         "ankle": {1: (3.3, -4.6, foot(3.3) + 1.25 * s), -1: (-3.6, 3.4, foot(3.6) + 1.25 * s)},
         "toe": {1: (0.22, -1.0, 0), -1: (-0.5, -0.9, 0)},
         "knee_pole": {1: (0.75, -1.0, 0.3), -1: (-0.9, -0.9, 0.2)},
         "hand": {1: (4.3, -6.0, H + 17.6), -1: (-7.9, 0.4, H + 25.4)},
         "elbow_pole": {1: (0.9, 0.3, -0.7), -1: (-0.8, 0.7, -0.6)}}
    return p, {sx: p["ankle"][sx][2] - 1.25 * s for sx in (-1, 1)}


# ------------------------------------------------------------------ weapons
def crossbow(f, c, a, s=1.0):
    """Light crossbow: wrist of the stock at c, bolt along a."""
    fp = config.fdm_pick
    a = _n(a)
    sd = _n(np.cross(a, UP))
    u = np.cross(sd, a)
    M = np.stack([sd, u, a], 1)
    at = lambda x, y, z=0.0: c + (a * x + u * y + sd * z) * s  # noqa: E731
    f.add(Tube(spline([at(-2.3, -0.55), at(-1.2, -0.1), at(0.3, 0.3), at(2.0, 0.6)], 4), [0.62 * s] * 4 + [0.5 * s] * 5 + [0.5 * s] * 4), k=0.05)
    f.add(Box(at(-2.35, -0.55), V(0.42, 0.85, 0.35) * s, 0.2 * s, M), k=0.25)  # butt
    f.add(Box(at(2.9, 0.72), V(0.46, 0.5, 2.3) * s, 0.12 * s, M), k=0.1)  # tiller
    if not config.FDM:
        f.sub(Cone(at(1.6, 1.3), at(5.4, 1.3), 0.16 * s), k=0.03)  # bolt groove
    for x in (1.0, 4.6):
        f.add(Box(at(x, 0.72), V(0.56, 0.6, 0.18) * s, 0.06 * s, M), k=0.04)
    # bow: thick at the tiller, thinner to the nocks, recurved tips
    prof = [(0.0, 4.95), (1.2, 4.85), (2.4, 4.35), (3.3, 3.75), (3.75, 3.75)]
    for z in (-1, 1):
        Q = spline([at(x, 0.75, z * w) for w, x in prof], 4)
        r = np.linspace(fp(0.46, 0.6), fp(0.34, 0.55), len(Q)) * s
        for o in (-0.17, 0.17):
            f.add(Tube([q + u * o * s * (1 - 0.6 * i / len(Q)) for i, q in enumerate(Q)], list(r)), k=0.08)
        f.add(Sphere(Q[-1], fp(0.36, 0.55) * s), k=0.04)
        f.add(Tube([Q[-3], at(1.35, 1.12)], [fp(0.29, 0.5) * s] * 2), k=0.04)  # string
    for x in (4.55, 5.0, 5.4):
        f.add(Box(at(x, 0.74), V(0.6, 0.66, 0.11) * s, 0.05, M), k=0.04)  # lashing
    f.add(Cone(at(1.35, 1.0, -0.42), at(1.35, 1.0, 0.42), fp(0.34, 0.5) * s), k=0.05)  # nut
    f.add(Cone(at(1.5, 1.32), at(5.9, 1.32), fp(0.31, 0.5) * s), k=0.03)  # bolt
    f.add(Cone(at(5.7, 1.32), at(6.9, 1.32), fp(0.42, 0.52) * s, fp(0.1, 0.45) * s), k=0.04)
    f.add(Blade([at(1.6, 1.55), at(2.7, 1.45)], [0.42 * s, 0.15 * s], fp(0.4, 0.9), sd), k=0.04)  # fletching
    f.add(Tube([at(5.1 + 1.25 * math.sin(t), 0.45, 0.85 * math.cos(t)) for t in np.linspace(0, math.pi, 11)], [fp(0.31, 0.52) * s] * 11), k=0.05)  # stirrup
    f.add(Tube(spline([at(1.0, 0.1), at(0.2, -0.75), at(-0.9, -1.0)], 4), [fp(0.31, 0.52) * s] * 9), k=0.05)  # trigger bar
    return at, u, sd


def shortsword(f, c, ax, flat, L):
    """Leaf-pointed shortsword: grip centre c, blade along ax, flat: normal of the blade."""
    fp = config.fdm_pick
    ax = _n(ax)
    n = _n(np.asarray(flat, float) - ax * (np.asarray(flat, float) @ ax))
    w = np.cross(n, ax)
    f.add(Cone(c - ax * 1.25, c + ax * 1.2, config.r_haft(0.42)), k=0.0)
    for t in np.arange(-1.0, 1.05, fp(0.34, 0.7)):
        f.add(Torus(c + ax * t, _n(ax + w * 0.2), config.r_haft(0.42), fp(0.1, 0.12)), k=0.04)
    f.add(Sphere(c - ax * 1.6, 0.68), k=0.08)
    f.add(Torus(c - ax * 1.6, n, 0.55, 0.2), k=0.05)
    g = c + ax * 1.35
    f.add(Tube(spline([g - w * 1.75 + ax * 0.45, g - w * 0.9, g, g + w * 0.9, g + w * 1.75 + ax * 0.45], 3), [fp(0.34, 0.5)] * 13), k=0.08)
    for sg in (-1, 1):
        f.add(Sphere(g + w * sg * 1.75 + ax * 0.45, fp(0.42, 0.56)), k=0.05)
    p = [g, g + ax * L * 0.3, g + ax * L * 0.62, g + ax * L * 0.8, g + ax * L * 0.93, g + ax * L]
    t = fp(0.72, 1.15)
    f.add(Blade(p, [0.72, 0.68, 0.78, 0.74, fp(0.42, 0.6), fp(0.06, 0.52)], t, n), k=0.05)
    for sg in (-1, 1):
        if not config.FDM:
            f.sub(Cone(g + ax * 0.5 + n * sg * (0.5 * t + 0.1), g + ax * L * 0.68 + n * sg * (0.5 * t + 0.1), 0.24), k=0.05)  # fuller
        for x, o, r in ((0.86, 0.1, 0.3), (0.6, -0.38, 0.26), (0.42, 0.3, 0.3), (0.2, -0.2, 0.26)):  # poison running to the hilt
            q = g + ax * L * x + w * o + n * sg * (0.5 * t - 0.05)
            f.add(Cone(q, q - ax * 0.9, 0.13, r), k=0.06)


# ------------------------------------------------------------------ roof
def roof_height(ax):
    return RIDGE - SLOPE * ax


def roof_ops(H, Rw, seed):
    """Tiled roof with its ridge along Y, cut to a round brick wall of radius Rw."""
    fp = config.fdm_pick
    rng = np.random.default_rng(seed)
    jit = rng.uniform(-0.07, 0.07, 512)
    pr, pc = 2.35, 2.15  # tile gauge and width

    def tiles(XX, YY):
        v = np.abs(XX) - 0.6
        side = (XX > 0) * 137
        r0 = np.floor(v / pr)
        best = np.zeros(XX.shape)
        for k in (0, 1):  # each tile lies over the head of the one below: take the higher of the two
            r_ = r0 - k
            c = YY / pc + 0.5 * (r_ % 2)
            i = np.floor(c)
            a = 2 * (c - i) - 1
            b = (v / pr - r_) / 1.42
            lim = 1.0 - 0.42 * (1.0 - np.sqrt(1.0 - 0.96 * a * a))
            hgt = 0.12 + 0.5 * b + jit[((r_ * 31 + i * 7 + side) % 512).astype(int)]
            gap = np.clip((0.985 - np.abs(a)) / 0.07, 0, 1)
            best = np.maximum(best, np.where((b < lim) & (r_ >= -1), hgt * gap, 0.0))
        return best

    def fn(X, Y, Z):
        XX, YY = np.broadcast_arrays(X, Y)
        ax = np.abs(XX)
        top = H + roof_height(ax) + tiles(XX, YY)
        r = np.sqrt(XX ** 2 + YY ** 2)
        dz = H + roof_height(ax) - Z  # depth under the roof line
        th = np.arctan2(XX, -YY)
        s = th * Rw
        ch, cl = fp(1.05, 1.35), fp(2.3, 2.9)
        zz = (Z - H) / ch
        row = np.floor(zz)
        q = s / cl + 0.5 * (row % 2)
        joint = np.minimum((0.5 - np.abs(zz - row - 0.5)) * ch, (0.5 - np.abs(q - np.floor(q) - 0.5)) * cl)
        brick = 0.34 + fp(0.2, 0.16) * np.clip(1 - joint / fp(0.2, 0.26), 0, 1)
        board = np.clip((1.05 - dz) / 0.12, 0, 1)  # bargeboard along the verge
        rec = brick * (1 - board)
        x, z = np.where(YY < 0, XX, 99.0), Z - H - 2.0  # round window in the front gable
        w = np.sqrt(x * x + z * z)
        ring = np.clip((0.4 - np.abs(w - 1.35)) / 0.1, 0, 1)
        pane = (w < 1.02) * (np.minimum(np.abs(x), np.abs(z)) > fp(0.28, 0.45))
        rec = rec * (1 - ring) + pane * 0.45
        return np.maximum((Z - top) * 0.82, r - Rw + rec)

    ops = [("add", Func(fn, V(-Rw, -Rw, H - 0.7), V(Rw, Rw, H + RIDGE + 1.0)), 0.0)]

    def caps(X, Y, Z):
        q = (Y + 20.3) / 3.1
        t = q - np.floor(q)
        rr = 1.02 + 0.26 * t
        d = np.sqrt(X * X + (Z - H - RIDGE + 0.05) ** 2) - rr
        return np.maximum(d * 0.95, np.sqrt(X * X + Y * Y) - Rw)

    ops.append(("add", Func(caps, V(-1.5, -Rw - 0.2, H + RIDGE - 1.6), V(1.5, Rw + 0.2, H + RIDGE + 1.5)), 0.05))
    return ops


CH = V(5.1, 6.3)  # chimney centre
CHW = V(1.9, 1.65)


def chimney_ops(H, top):
    fp = config.fdm_pick
    c = CH

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X - c[0], Y - c[1]
        zz = (Z - H) / fp(1.0, 1.3)
        row = np.floor(zz)
        cap = np.where(Z > top - 1.1, 0.5, np.where(Z > top - 1.9, 0.25, 0.0))
        dx, dy = np.abs(x) - CHW[0] - cap, np.abs(y) - CHW[1] - cap
        t = np.where(dx > dy, y, x) / 2.0 + 0.5 * (row % 2)
        joint = np.minimum((0.5 - np.abs(zz - row - 0.5)) * fp(1.0, 1.3), (0.5 - np.abs(t - np.floor(t) - 0.5)) * 2.0)
        g = fp(0.18, 0.15) * np.clip(1 - joint / fp(0.17, 0.24), 0, 1) * (cap < 0.4)
        return np.maximum(np.maximum(dx, dy) + g, np.maximum(Z - top, H - 0.5 - Z)) * 0.95

    e = V(CHW[0] + 0.7, CHW[1] + 0.7)
    ops = [("add", Func(fn, V(*(c - e), H - 0.6), V(*(c + e), top + 0.1)), 0.05)]
    p = V(c[0], c[1], top)
    ops += [("add", Cone(p + UP * 0.1, p + UP * 1.7, 1.25, 1.1), 0.08), ("add", Torus(p + UP * 2.2, UP, 0.88, 0.42), 0.08)]
    if not config.FDM:
        ops.append(("sub", Cone(p + UP * 1.5, p + UP * 3.4, 0.5), 0.05))
    return ops


def build(seed=1100):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp, fdm = config.fdm_pick, config.FDM
    h = config.vox(fp(0.118, 0.122))
    p, ground = pose(H)
    J = solve_pose(p)
    s, hs, Rc, Rp, Rh = J["s"], J["hs"], J["Rc"], J["Rp"], J["Rh"]
    INFO["crown"] = float(J["crown"][2] - H)
    INFO["reach"] = {k: float(np.linalg.norm(J[(k[0], k[1])] - np.asarray(p[k[0]][k[1]]))) for k in (("ankle", 1), ("ankle", -1), ("hand", 1), ("hand", -1))}
    rng = np.random.default_rng(seed)
    nz = Noise3(0.8, seed)
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    Pp = lambda q: J["pelvis"] + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    up_c, up_p = Rc @ UP, Rp @ UP
    f = Field((-R - 0.3, -R - 0.3, H - 0.7), (R + 0.3, R + 0.3, H + 38.0), h)

    # ---- body
    ops = torso_ops(J) + bk.torso_extra_ops(J) + bk.garment_ops(J)
    det = []
    for sx in (-1, 1):
        ops += bk.leg_ops(J, sx, trouser=1.1) + bk.arm_ops(J, sx, sleeve=1.12)
        b, d = bk.boot_ops(J, sx, ground=ground[sx], top=0.62, sole_fdm=0.3)
        ops += b
        A, t_ = J[("ankle", sx)], _n(J[("toe", sx)] * V(1, 1, 0))
        g = V(A[0], A[1], ground[sx] + fp(0.2, 0.3) * s)
        det.append(("add", Blade([g - t_ * 0.5 * s, g + t_ * 1.5 * s, g + t_ * 2.5 * s], V(0.86, 1.0, 0.78) * s, fp(0.4, 0.6) * s, UP), 0.05))  # sole
        det += d[2:]
    hb, hd, P = bk.head_ops(J, masked=True)
    f.apply_ops(ops + hb)
    f.add(Skirt((J["pelvis"][0], J["pelvis"][1] - 0.2, 0), 3.0 * s, 2.35 * s, J["pelvis"][2] + 0.9, J["pelvis"][2] - 2.9 * s, fp(0.85, 1.15),
                flare=0.34, open0=0.1, open1=0.5, folds=(0.12, 10), hem_amp=0.12, vent=0.0, yaw=-8), k=0.25)
    f.apply_ops(det + hd)
    f.apply_ops(bk.mask_ops(J, P, top=-0.12)[0][:1])  # the cloth without its rolled hem, which read as a pair of lips in the hood's shadow
    f.add(Tube(spline([P((0, -2.92, -0.5)), P((0, -2.72, -1.2)), P((0, -2.45, -1.9)), P((0, -2.0, -2.5))], 4), [fp(0.17, 0.3)] * 13), k=0.1)  # centre seam
    for sx in (-1, 1):  # brows drawn down and together
        f.add(Tube([P((sx * 0.2, -2.3, 0.2)), P((sx * 0.62, -2.28, 0.36)), P((sx * 1.15, -1.98, 0.6))], [fp(0.26, 0.4), fp(0.3, 0.42), fp(0.24, 0.36)]), k=0.08)

    # ---- studded leather: a panel line down the front, studs in staggered rows
    fwd_c = Rc @ V(0, -1, 0)
    bax, bo_ = Rc @ _n((0.68, 0.0, 0.73)), J["chest"] - up_c * 0.5 * s  # the bandolier lies in this plane
    rows = np.arange(-4.6, 2.4, fp(1.2, 1.7))
    for i, z in enumerate(rows):
        n = fp(16, 11)
        for j in range(n):
            a = 2 * math.pi * (j + 0.5 * (i % 2)) / n
            q = f.surface_point(Pc((0, 0.1, z)), Rc @ V(math.sin(a), -math.cos(a), 0), t_max=6.5)
            if q is not None and (q - bo_) @ fwd_c > -1.4 and np.linalg.norm(q - Pc((0, 0.1, z))) < 4.3 * s and abs((q - bo_) @ bax) > (1.25 if (q - bo_) @ fwd_c > 0 else 0.8):
                f.add(Sphere(q, fp(0.28, 0.5)), k=0.03)
    zs = J["pelvis"][2] - 2.0 * s
    for j in range(fp(20, 13)):  # and along the hem of the skirt
        a = 2 * math.pi * (j + 0.5) / fp(20, 13)
        q = f.surface_point(V(J["pelvis"][0], J["pelvis"][1], zs), V(math.sin(a), -math.cos(a), 0), t_max=6.0)
        if q is not None:
            f.add(Sphere(q, fp(0.27, 0.5)), k=0.03)

    # ---- belt, buckle, pouch, bolt case
    wc = Pp((0, 0, 1.35))
    ring = surface_ring(f, wc, up_p, Rp @ V(0, -1, 0), 0.4 * s, n=44, out=0.1, t_max=6.0)
    add_strap(f, ring, wc, 0.95 * s, config.fdm_min(0.42 * s, 1.0), k=0.08)
    fd = _n(Rp @ V(0, -1, 0))
    Mb = np.stack([np.cross(fd, up_p), fd, up_p], 1)
    fr = min(ring, key=lambda q: q @ -fd)
    f.add(Box(fr + fd * 0.22, (0.98, 0.42, 0.85), 0.15, Mb), k=0.05)
    if not fdm:
        f.sub(Box(fr + fd * 0.75, (0.4, 0.35, 0.27), 0.08, Mb), k=0.03)
    d = _n(Rp @ V(0.95, 0.35, 0))
    q = f.surface_point(Pp((0, 0, 0.3)), d, t_max=8)
    M = _basis(d, up_p)
    f.add(Box(q + d * 0.4, V(0.95, 1.0, 0.65), 0.35, M), k=0.12)
    f.add(Box(q + d * 0.52 + M[:, 1] * 0.55, V(1.02, 0.45, 0.68), 0.25, M), k=0.05)
    f.add(Sphere(q + d * 1.2 + M[:, 1] * 0.2, fp(0.25, 0.5)), k=0.04)
    d = _n(Rp @ V(-1.0, 0.25, 0))
    q = f.surface_point(Pp((0, 0, 0.2)), d, t_max=8)
    ax = _n(up_p + Rp @ V(-0.15, 0.55, 0))
    c = q + d * 0.75
    f.add(Cone(c - ax * 2.6, c + ax * 1.4, 0.72, 0.95), k=0.1)
    for t in (-2.2, 1.3):
        f.add(Torus(c + ax * t, ax, 0.72 if t < 0 else 0.92, fp(0.2, 0.34)), k=0.05)
    B = _basis(ax, d)
    for i in range(fp(5, 3)):
        a = 2 * math.pi * i / fp(5, 3)
        o = (B[:, 0] * math.cos(a) + B[:, 1] * math.sin(a)) * fp(0.52, 0.5)
        f.add(Cone(c + ax * 1.2 + o, c + ax * 2.6 + o * 1.25, fp(0.3, 0.5), fp(0.26, 0.5)), k=0.03)

    # ---- bandolier with poison vials
    strap = surface_ring(f, bo_, bax, fwd_c, 0.3, n=48, out=0.05, t_max=9.0)
    add_strap(f, strap, J["chest"], 1.0 * s, config.fdm_min(0.4 * s, 1.0), k=0.08)
    for x, z in ((-2.05, 1.55), (-0.95, 0.5), (0.2, -0.55), (1.3, -1.6)):
        q = f.surface_point(Pc((x * 0.5, 0, z)), _n(Rc @ V(x * 0.35, -1.0, 0)), t_max=6.5)
        if q is None:
            continue
        o = _n(q - J["chest"] - up_c * ((q - J["chest"]) @ up_c))
        dv = _n(up_c + Rc @ V(0.25, 0, 0))
        f.add(Ellipsoid(q + o * 0.32 - dv * 0.45, (0.56, 0.56, 0.72), _basis(dv, o)), k=0.05)
        f.add(Cone(q + o * 0.32 + dv * 0.1, q + o * 0.32 + dv * 0.75, fp(0.27, 0.5)), k=0.06)
        f.add(Cone(q + o * 0.32 + dv * 0.75, q + o * 0.32 + dv * 1.0, fp(0.36, 0.52)), k=0.03)
        f.add(Torus(q + o * 0.3 - dv * 0.2, dv, 0.55, fp(0.14, 0.2)), k=0.04)

    # ---- shoulder guards, bracers, shin guards, sleeve folds
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(el - sh)
        out = _n(V(sx, 0, 0.35) - ax * (V(sx, 0, 0.35) @ ax))
        M = _basis(ax, out)
        for i, (o, r) in enumerate(((0.35, 1.72), (1.25, 1.62), (2.1, 1.48))):
            c = sh + ax * o + out * 0.22
            f.add(Ellipsoid(c, V(r, r, 0.95) * s, M), k=0.03)
            for a in (-0.9, 0.0, 0.9):
                f.add(Sphere(c + (M[:, 0] * math.sin(a) + M[:, 1] * math.cos(a)) * r * s * 0.97 + ax * 0.3, fp(0.24, 0.48)), k=0.03)
        ax = _n(wr - el)
        a_, b_ = el + ax * 1.7 * s, wr - ax * 0.15 * s
        f.add(Cone(a_, b_, 1.08 * s, 0.82 * s), k=0.04)
        side = _n(np.cross(ax, V(0, 0, 1)))
        for t in (0.02, 0.98):
            f.add(Torus(a_ + (b_ - a_) * t, ax, (1.08 - 0.26 * t) * s, fp(0.18, 0.3)), k=0.05)
        for t in (0.3, 0.55, 0.8):  # straps
            f.add(Torus(a_ + (b_ - a_) * t, ax, (1.06 - 0.26 * t) * s, fp(0.14, 0.24)), k=0.03)
            f.add(Box(a_ + (b_ - a_) * t + side * (1.12 - 0.26 * t) * s, (0.32, 0.32, 0.3), 0.08, _basis(ax, side)), k=0.03)
        sleeve_folds(f, el, sh, 1.0 * s, n=fp(2, 1), s=s, side=wr - el)
        an, kn, hp = J[("ankle", sx)], J[("knee", sx)], J[("hip", sx)]
        toe = J[("toe", sx)]
        ax = _n(kn - an)
        fr_ = _n(toe - ax * (toe @ ax))
        for t, r in ((0.42, 0.9), (0.62, 1.0), (0.82, 1.05)):  # three overlapping plates down the shin
            c = an + (kn - an) * t + fr_ * 0.28
            f.add(Ellipsoid(c, V(0.98, 0.95, 1.25) * r * s, _basis(ax, fr_)), k=0.03)
        c = kn + fr_ * 0.42 * s + ax * 0.1
        f.add(Ellipsoid(c, V(0.98, 0.8, 1.02) * s, _basis(ax, fr_)), k=0.05)  # knee cop
        f.add(Sphere(c + fr_ * 0.8 * s, fp(0.3, 0.5)), k=0.05)
        for t in (0.45, 0.75):
            f.add(Torus(an + (kn - an) * t, ax, 0.98 * s, fp(0.17, 0.3)), k=0.04)
        sleeve_folds(f, kn, hp, 1.18 * s, n=fp(2, 1), s=s, side=an - kn)
        f.add(Cone(J[("wrist", sx)], J[("hand", sx)] - _n(J[("hand", sx)] - el) * 0.2, 0.52 * s, 0.6 * s), k=0.15)

    # ---- thigh sheath with two throwing knives (left leg)
    hp, kn = J[("hip", 1)], J[("knee", 1)]
    ax = _n(kn - hp)
    out = _n(V(1.0, -0.2, 0.25) - ax * (V(1.0, -0.2, 0.25) @ ax))
    for t in (0.42, 0.66):
        rg = surface_ring(f, hp + (kn - hp) * t, ax, out, 0.2, n=22, t_max=3.2)
        f.add(Tube(rg + rg[:1], [fp(0.26, 0.42)] * (len(rg) + 1)), k=0.06)
    q0 = f.surface_point(hp + (kn - hp) * 0.55, out, t_max=4)
    sd = np.cross(out, ax)
    f.add(Box(q0 + out * 0.12, V(1.05, fp(0.36, 0.52), 1.45), 0.2, np.stack([sd, out, ax], 1)), k=0.06)
    for o in (-0.56, 0.56):
        b = q0 + out * 0.3 + sd * o - ax * 1.35
        f.add(Cone(b, b - ax * 1.35, fp(0.32, 0.52)), k=0.04)
        f.add(Sphere(b - ax * 1.55, fp(0.36, 0.52)), k=0.04)

    # ---- hood, then the cloak from under its cowl
    ho, hdt = hood_ops(J)
    f.apply_ops(ho + hdt[:28])  # rim and seam only: the kit's cowl folds would leave pits beside the cloak
    hood_folds(f, J)

    def lip(X, Y, Z):  # the hood's front edge: a peaked lip that stands out over the brow and shades the eyes
        dx, dy, dz = X - J["head"][0], Y - J["head"][1], Z - J["head"][2]
        a, b, c = ((dx * Rh[0, i] + dy * Rh[1, i] + dz * Rh[2, i]) / hs for i in range(3))
        peak = 0.30 * np.exp(-(a / 0.55) ** 2) * np.clip(-b / 1.5, 0, 1)
        q = np.sqrt((a / 2.38) ** 2 + ((b - 0.25) / (3.1 + peak)) ** 2 + ((c - 0.15) / (2.42 + 0.6 * peak)) ** 2)
        edge = -2.95 + 0.5 * (1.75 - c) - 0.25 * np.exp(-(a / 0.6) ** 2)
        shell = np.abs((q - 1.0) * 2.45) - fp(0.28, 0.47)
        d_ = np.maximum(shell, np.maximum((edge - b) * 0.85, np.maximum(b - 0.4, -1.9 - c)))
        bead = np.sqrt(((q - 1.0) * 2.45) ** 2 + ((edge - b) * 0.85 + 0.2) ** 2) - fp(0.32, 0.5)
        return np.minimum(d_, np.maximum(bead, -1.9 - c)) * hs * 0.9

    f.add(Func(lip, P((0, -1, 0)) - 4.6, P((0, -1, 0)) + 4.6), k=0.2)
    nu, nv = 170, 190
    u = np.linspace(-1, 1, nu)[:, None]
    v = np.linspace(0, 1, nv)[None, :]
    top = np.stack([4.3 * u[:, 0], 1.9 - 1.5 * u[:, 0] ** 2, 2.9 - 0.8 * u[:, 0] ** 2], 1) * s
    top = J["chest"] + top @ Rc.T
    e = V(-3.4, 8.7, H + 9.6)  # middle of the hem, blown back and to the right
    wide = _n(V(1.0, 0.45, -0.12))
    hem = e + wide * (u * 6.0) + UP * (0.7 * np.sin(2.1 * u + 0.6) + 0.9 * u ** 2)
    mid = 0.5 * (top + hem) + V(0.2, 1.4, 1.2)  # the wind fills it
    S = ((1 - v) ** 2)[..., None] * top[:, None] + (2 * v * (1 - v))[..., None] * mid[:, None] + (v ** 2)[..., None] * hem[:, None]
    fold = v ** 1.2 * (0.85 * np.sin(7.4 * u + 1.2 * v + 0.4) + 0.3 * np.sin(15.0 * u + 2.0 * v + 1.0))
    S = S + fold[..., None] * _n(V(-0.35, 1.0, 0.35))
    torn = 1.0 - 0.10 * (np.sin(9.0 * u[:, 0] + 0.5) * 0.5 + 0.5) - 0.07 * np.abs(np.sin(17.0 * u[:, 0]))
    jj = (np.linspace(0, 1, nv)[None, :] * torn[:, None]) * (nv - 1)
    j0 = np.clip(jj.astype(int), 0, nv - 2)
    w = (jj - j0)[..., None]
    ii = np.arange(nu)[:, None]
    S = S[ii, j0] * (1 - w) + S[ii, j0 + 1] * w
    f.add(Sheet(S, fp(0.78, 1.15)), k=0.18)
    for side in (0, -1):  # hemmed sides
        f.add(Tube(S[side, ::10], [fp(0.45, 0.6)] * len(S[side, ::10])), k=0.08)
    f.add(Tube(S[::8, 2] + up_c * 0.15, [0.62] * len(S[::8, 2])), k=0.45)  # rolled seam where it meets the cowl
    # clasp at the throat
    q = f.surface_point(J["neck"] - up_c * 1.0 * s, _n(fwd_c + up_c * 0.1), t_max=6)
    if q is not None:
        f.add(Ellipsoid(q, (0.62, 0.62, 0.4), _basis(fwd_c, up_c)), k=0.05)
        f.add(Torus(q + fwd_c * 0.2, fwd_c, 0.55, fp(0.16, 0.26)), k=0.04)

    # ---- weapons and hands
    hl = J[("hand", 1)]
    aim = _n(V(-0.1, -0.95, -0.32))
    at, u_, sd_ = crossbow(f, hl, aim, s=1.0)
    f.apply_ops(bk.grip_ops(hl + u_ * 0.1, aim, _n(sd_ * -0.55 - u_ * 0.8), 0.5, s=0.98 * s, thumb_end=1))
    hr = J[("hand", -1)]
    sx_ = _n(V(-0.30, -0.42, 0.86))
    shortsword(f, hr, sx_, V(0.35, -1.0, 0.1), 9.4)
    f.apply_ops(bk.grip_ops(hr, sx_, V(-1.0, 0.35, 0.1), config.r_haft(0.42), s=s, thumb_end=1))

    # ---- roof, chimney, rope
    Rw = R_top - 0.2
    f.apply_ops(roof_ops(H, Rw, seed))
    ztop = H + 12.2
    f.apply_ops(chimney_ops(H, ztop))
    rr = fp(0.36, 0.52)
    Q = []
    zr = H + 6.3
    for a in np.linspace(0, 2 * math.pi * 3.25, 118):
        c, s_ = math.cos(a), math.sin(a)
        e = 0.42
        Q.append(V(CH[0] + (CHW[0] + 0.12) * math.copysign(abs(c) ** e, c), CH[1] + (CHW[1] + 0.12) * math.copysign(abs(s_) ** e, s_), zr + 0.68 * a / (2 * math.pi)))
    tail = [Q[0]]
    for x, y in ((7.3, 4.0), (7.9, 1.2), (7.2, -1.6), (7.9, -4.2), (9.0, -6.0)):
        tail.append(V(x, y, H + roof_height(x) + 0.72))
    lay = lambda X, Y, Zz: 0.06 * np.sin(9.0 * (X + 0.8 * Y + 1.1 * Zz))  # noqa: E731
    f.add(Displace(Tube(Q, [rr] * len(Q)), lay, 0.07), k=0.05)
    f.add(Displace(Tube(spline(tail[::-1], 7), [rr] * (7 * 5 + 1)), lay, 0.07), k=0.06)
    kn_ = V(CH[0] - 0.3, CH[1] - CHW[1] - 0.45, zr + 0.9)
    f.add(Ellipsoid(kn_, (0.75, 0.6, 0.85)), k=0.1)
    f.add(Tube(spline([kn_, kn_ + V(-0.5, -0.5, -0.9), kn_ + V(-0.7, -0.4, -2.0)], 4), [rr] * 9), k=0.06)

    # ---- clip and join
    X, Y, Zg = f.grid()
    r_ = np.sqrt(X ** 2 + Y ** 2)
    low = np.clip((Zg - H - 1.0) / 3.0, 0, 1)
    f.d = np.maximum(f.d, (H - 0.6) - Zg).astype(np.float32)
    f.d = np.maximum(f.d, r_ - (R_top - 0.05) - 0.8 * low).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    INFO["voids filled"] = f.fill_voids()
    parts = sorted(f.to_manifold().decompose(), key=lambda q_: -q_.volume())
    INFO["dropped"] = [(round(q_.volume(), 3), [round(b, 1) for b in q_.bounding_box()]) for q_ in parts[1:]]
    if INFO["dropped"]:
        print("dropped", INFO["dropped"])
    return bevel_base(D) + parts[0]


def measure_height(m):
    """Crown of the skull above the base top (the hood and the sword rise above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/assassin.py",
#  "items": [
#   {"id": "detail:assassin", "name": "Assassin", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/assassin.jpg", "hp": 97, "armor_class": 16, "challenge": 8.0, "stat_block": "Assassin (SRD 5.2)", "engraved": "HP 97",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "poison"],
#     "environment": ["desert", "forest", "jungle", "sewer", "urban"],
#     "features": ["brick gable", "chimney", "tiled roof", "wind-blown cloak"],
#     "gear": ["bandolier", "belt pouch", "bolt case", "climbing rope", "cloak", "hood", "mask", "poison vials"],
#     "pose": ["crouched astride a roof ridge, crossbow levelled, shortsword raised behind"],
#     "race": ["human"],
#     "resistance": ["poison"],
#     "role": ["assassin"],
#     "weapons": ["light crossbow", "shortsword", "throwing knives"]}}
#  ]}
# ///
