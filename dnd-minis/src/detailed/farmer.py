"""Farmer (#39), Medium, 25 mm base: a farmer at rest after the day's work, leaning on a pitchfork planted
in front of his right foot, both hands stacked on the haft, weight on his right leg and the left knee
bent, a stalk of straw in the corner of his mouth.

Head: a sun-creased face (crow's feet, a furrowed brow, a big nose, stubble-free jaw with sideburns),
shaggy hair below a wide straw hat. The hat is coiled from braided straw: concentric braid rows round
the crown and across the brim, a twisted cord band, a
brim that droops unevenly and a frayed edge with notches and loose straws sticking out. Body: a rough
collarless shirt open at the neck with a lacing, its sleeves rolled up above the elbows (thick rolled
cuffs, bare forearms); suspenders from button tabs on the trouser waistband over the shoulders, crossing
in an X on the back; loose trousers with folds, two stitched patches (left knee, right thigh) and a rag
in the back pocket; work boots. Pitchfork: an ash haft with grain grooves, a wooden fork head (a
crosspiece with three slightly curved, tapering tines) fixed to the haft with twine binding (wrapped
turns and crossed diagonals). Earth base with a few tufts of straw.

Realism pass: the naturalistic aged head of the bandit kit (open eyes under lids, crow's feet,
nasolabial folds, ears) keeping the sun-creased brow, cheeks and sideburns, with a weathered nose,
stubble on the jaw and upper lip and a thinner straw stalk held in the corner of the mouth. A
neckerchief knotted at the throat with two tails; a forked twig pinned through the hat band; a placket
of three buttons down the shirt front below the lacing; slanted front pocket openings and a seam down
the outside of each trouser leg; boot laces with crossed rows and a tied bow. Base: a wooden bucket (staves, two hoops, a rope handle) and two turnips
with leaf tufts beside the straw wisps. FDM leaves the stubble, the placket buttons, the trouser seams
and the boot laces off (they fall below 1 mm) and thickens the kerchief tails, twig and turnip leaves.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Sphere
from detailed.biped import grad, lerp, tube
from detailed.canine import _basis, _n
from detailed.folk import Torus, cloth_noise, hair_clumps
from detailed.goblin_boss import Disc
from detailed.bandit_kit import head_ops as natural_head_ops
from detailed.human import (arm_ops, boot_ops, fist_ops, leg_ops, sleeve_folds, solve_pose,
                            surface_ring, torso_ops)

META = {"name": "Farmer", "diam": 25.0, "size": "M", "height": 31.0, "color": (138, 126, 104)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "farmer", "weapons": [],
        "gear": ["pitchfork", "suspenders", "straw", "neckerchief", "bucket"], "armor": "none",
        "features": ["straw hat", "boots", "stubble", "patches"],
        "pose": "leaning"}
INFO = {}
CROWN = 30.6
B_FORK = (-5.9, -4.3)
AX_FORK = (0.03, 0.05, 1.0)


def fork_point(H, z):
    ax = _n(AX_FORK)
    B = np.array([B_FORK[0], B_FORK[1], H - 0.2])
    return B + ax * (z - B[2]) / ax[2]


def pose(H):
    s = 1.03
    g = H - 0.15
    za = g + 1.35 * s
    p = {"scale": s, "pelvis": (0.0, 0.6, 0.0), "pelvis_rot": (0, -4, -12), "chest_rot": (6, 3, -14),
         "head_rot": (4, -6, 6),
         "ankle": {1: (2.1, -0.7, za + 0.15), -1: (-1.55, 0.9, za)},
         "toe": {1: (0.6, -0.8, 0), -1: (-0.3, -1.0, 0)},
         "knee_pole": {1: (0.3, -1.0, 0.0), -1: (-0.15, -1.0, 0.0)},
         "hand": {1: tuple(fork_point(H, H + 20.6) + np.array([0.45, 0.35, 0])),
                  -1: tuple(fork_point(H, H + 18.2) + np.array([-0.45, 0.3, 0]))},
         "elbow_pole": {1: (0.6, 0.3, -1.0), -1: (-1.0, 0.4, -0.8)}}
    J0 = solve_pose(p)
    p["pelvis"] = (0.0, 0.6, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    return p, g


# ------------------------------------------------------------------ patches
def patch(f, origin, direction, w, hgt, seed, up=(0, 0, 1.0)):
    """Stitched patch on the surface hit by the ray: a plate sunk deep enough that its corners stay on a
    curved trouser leg (no overhanging flaps), raised by its thickness, with a row of stitch holes."""
    p = f.surface_point(origin, direction, t_max=8.0)
    if p is None:
        return
    n = grad(f, p)
    u = _n(np.cross(up, n))
    v = np.cross(n, u)
    rng = np.random.default_rng(seed)
    rot = rng.uniform(-0.3, 0.3)
    u, v = math.cos(rot) * u + math.sin(rot) * v, -math.sin(rot) * u + math.cos(rot) * v
    th = config.fdm_min(0.22, 0.45)
    f.add(Box(p - n * 1.1, (w / 2, hgt / 2, 1.1 + th), 0.2, np.stack([u, v, n], 1)), k=0.12)
    if config.FDM:
        return
    for a in np.radians(np.arange(0, 360, 30)):
        q = p + u * (w / 2 - 0.28) * math.cos(a) * 1.08 + v * (hgt / 2 - 0.28) * math.sin(a) * 1.08
        q = f.surface_point(q - n * 0.8, n, t_max=2.0)
        if q is not None:
            f.sub(Sphere(q, 0.09), k=0.02)


# ------------------------------------------------------------------ face and hat
def face_ops(J, P):
    """Sun-creased face: furrowed brow, crow's feet, a big nose, sideburns, a straw stalk in the mouth."""
    s, R = J["hs"], J["Rh"]
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    ops = [("add", Sphere(P((0, -2.62, -0.78)), 0.32 * s), 0.15),  # weathered, fleshy nose tip
           ("add", E((0, -1.98, 0.52), (1.15, 0.36, 0.26)), 0.25)]  # heavy brow
    det = []
    for sx in (-1, 1):
        ops.append(("add", E((sx * 1.85, -0.3, -0.45), (0.32, 0.6, 0.9)), 0.25))  # sideburns
        ops.append(("add", Sphere(P((sx * 1.0, -1.75, -0.95)), 0.45 * s), 0.4))  # cheeks
        for a in (-28, 0, 28):  # crow's feet
            d = np.array([sx * math.cos(math.radians(a)), 0.3, math.sin(math.radians(a))])
            p0 = np.array([sx * 1.0, -2.0, -0.05])
            det.append(("sub", Cone(P(p0), P(p0 + d * 0.5), 0.05 * s), 0.03))
        det.append(("sub", Cone(P((sx * 0.55, -2.38, -0.85)), P((sx * 0.95, -2.2, -1.55)), 0.06 * s), 0.04))  # nasolabial folds
    for z in (0.78, 0.98):  # furrows across the forehead
        pts = [P((x, -2.02 + 0.12 * x * x, z)) for x in np.linspace(-0.8, 0.8, 6)]
        det += [("sub", Cone(a, b, 0.05 * s), 0.03) for a, b in zip(pts[:-1], pts[1:])]
    # straw stalk held in the left corner of the mouth, angled down and out to the side
    m0 = P((0.42, -2.2, -1.47))
    m1 = P((1.45, -3.15, -2.05))
    det.append(("add", Cone(m0, m1, config.r_haft(0.1 * s), config.r_haft(0.08 * s)), 0.02))
    if not config.FDM:  # stubble: shallow stipple over the jaw and upper lip (below 1 mm, resin only)
        rng = np.random.default_rng(39)
        for _ in range(55):
            x = rng.uniform(-1.3, 1.3)
            z = rng.uniform(-2.15, -0.9)
            if abs(x) < 0.6 and z > -1.25:
                continue  # leave the nose clear
            if abs(x) < 0.55 and -1.65 < z < -1.25:
                continue  # and the lips
            det.append(("sub", Sphere(P((x, -2.2 + 0.32 * x * x + 0.1 * (z + 1.5) ** 2, z)), 0.05 * s), 0.0))
    return ops, det


class StrawBrim(Func):
    """Wide straw brim round the hat axis (frame R, centre c): a sheet of thickness t from radius rc to an
    uneven outer radius R0(theta) (frayed), drooping by drop(theta) at the rim (more at the front and
    the figure's left), a slight upturn near the crown."""

    def __init__(self, c, R, rc, R0, t, drop, seed=0):
        self.c, self.R = np.asarray(c, float), np.asarray(R, float)
        self.rc, self.R0, self.t, self.drop = float(rc), float(R0), float(t), float(drop)
        rng = np.random.default_rng(seed)
        self.k = rng.integers(3, 10, 6)
        self.ph = rng.uniform(0, 2 * math.pi, 6)
        self.am = rng.uniform(0.008, 0.02, 6)
        e = self.R0 * 1.3 + self.t + self.drop + 0.6
        super().__init__(self._d, self.c - e, self.c + e)

    def edge(self, th):
        w = sum(a * np.sin(k * th + p) for a, k, p in zip(self.am, self.k, self.ph))
        return self.R0 * (1 + w)

    def droop(self, th):
        return self.drop * (0.6 + 0.4 * np.cos(th - 2.6) + 0.12 * np.sin(2 * th))

    def zsurf(self, r, th):
        u = np.clip((r - self.rc) / (self.R0 - self.rc), 0.0, 1.3)
        return 0.18 * self.t * np.sin(np.pi * np.clip(u * 2.5, 0, 1)) - self.droop(th) * u ** 2

    def _d(self, X, Y, Z):
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        R = self.R
        lx = R[0, 0] * dx + R[1, 0] * dy + R[2, 0] * dz
        ly = R[0, 1] * dx + R[1, 1] * dy + R[2, 1] * dz
        lz = R[0, 2] * dx + R[1, 2] * dy + R[2, 2] * dz
        r = np.sqrt(lx * lx + ly * ly)
        th = np.arctan2(lx, -ly)
        z0 = self.zsurf(r, th)
        g = 2 * self.droop(th) * r / (self.R0 - self.rc) ** 2
        d_sheet = np.abs(lz - z0) / np.sqrt(1 + g * g) - 0.5 * self.t
        d_r = np.maximum(r - self.edge(th), self.rc - 0.3 - r)
        rr = 0.35 * self.t
        q0, q1 = d_sheet + rr, d_r + rr
        return np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - rr


def hat(f, J, P, seed):
    """Straw hat: crown, drooping frayed brim, braid rows, cord band, loose straws."""
    s, R = J["hs"], J["Rh"]
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    up = R @ np.array([0, 0, 1.0])
    c = P((0, 0.25, 0.95))
    tb = config.fdm_pick(0.74, 1.3)
    rc = 2.15 * s
    brim = StrawBrim(c, R, rc, 3.85 * s, tb, 0.75 * s, seed=seed)
    f.add(brim, k=0.15)
    # crown: a rounded, slightly pinched dome
    f.add(Ellipsoid(c + up * 1.05 * s, np.array([2.2, 2.35, 1.55]) * s, R), k=0.35)
    f.add(Ellipsoid(c + up * 0.35 * s, np.array([2.25, 2.4, 0.9]) * s, R), k=0.3)
    f.sub(Ellipsoid(c + up * 2.7 * s - R @ np.array([0, 0.6, 0]) * s, np.array([1.4, 0.5, 0.7]) * s, R), k=0.35)  # front pinch
    u, v = R[:, 0], R[:, 1]
    # braid rows: concentric grooves round the crown and across the brim, sampled on the actual surface
    if not config.FDM:
        for zz in np.arange(0.85, 2.4, 0.38):
            pts = []
            for a in np.linspace(0, 2 * math.pi, 40):
                d = math.sin(a) * u - math.cos(a) * v
                q = f.surface_point(c + up * zz * s, d, t_max=4.0 * s)
                if q is not None:
                    pts.append(q)
            for a_, b_ in zip(pts, pts[1:] + pts[:1]):
                if np.linalg.norm(b_ - a_) < 1.2:
                    f.sub(Cone(a_, b_, 0.065), k=0.03)
        for rr in np.arange(rc + 0.45, 4.0 * s, 0.42):
            pts = []
            for a in np.linspace(0, 2 * math.pi, 64, endpoint=False):
                if rr > brim.edge(a) - 0.35:
                    pts.append(None)
                    continue
                d = math.sin(a) * u - math.cos(a) * v
                q = f.surface_point(c + d * rr + up * brim.zsurf(rr, a), up, t_max=1.0)
                pts.append(None if q is None else q + up * 0.02)
            for a_, b_ in zip(pts, pts[1:] + pts[:1]):
                if a_ is not None and b_ is not None:
                    f.sub(Cone(a_, b_, 0.06), k=0.03)
    # twisted cord band round the base of the crown
    for j in range(2):
        pts = []
        for a in np.linspace(0, 2 * math.pi, 49):
            d = math.sin(a) * u - math.cos(a) * v
            ph = 9 * a + j * math.pi
            pts.append(c + up * (0.45 + 0.12 * math.sin(ph)) * s + d * (2.27 * s + 0.08 * math.cos(ph)))
        tube(f, pts, rf(0.2), k=0.04)
    # fraying: notches cut into the rim, loose straws sticking out
    for a in rng.uniform(0, 2 * math.pi, 0 if config.FDM else 7):
        d = math.sin(a) * u - math.cos(a) * v
        e = brim.edge(a)
        q = c + d * e + up * brim.zsurf(e, a)
        f.sub(Cone(q - d * 0.3, q + d * 0.6, 0.22, 0.32), k=0.05)
    for a in rng.uniform(0, 2 * math.pi, 0 if config.FDM else 6):
        d = math.sin(a) * u - math.cos(a) * v
        tg = math.cos(a) * u + math.sin(a) * v
        e = brim.edge(a) - 0.35
        q = c + d * e + up * brim.zsurf(e, a)
        L = rng.uniform(0.15, 0.45)
        slope = -2 * brim.droop(a) * e / (brim.R0 - brim.rc) ** 2  # follow the brim's slope out of the edge
        tip = q + _n(d + up * max(slope * 0.3, -0.35) + tg * rng.uniform(-0.6, 0.6)) * (0.35 + L)
        f.add(Cone(q, tip, rf(0.16), rf(0.13)), k=0.04)


# ------------------------------------------------------------------ pitchfork
def pitchfork(f, B, ax, side, length, rs, seed):
    """Wooden pitchfork standing on its butt at B: haft along ax, a crosspiece and three tines in the
    plane of ax and `side`, twine binding. Returns the crosspiece centre."""
    ax = _n(ax)
    sd = _n(np.asarray(side, float) - ax * (np.asarray(side, float) @ ax))
    nn = np.cross(ax, sd)
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    T = B + ax * length
    tube(f, [B + ax * t for t in np.linspace(0, length, 9)], rs, k=0.0)
    f.add(Sphere(B + ax * 0.2, rs * 1.02), k=0.1)
    if not config.FDM:  # grain: shallow grooves along the haft
        for i, a in enumerate(np.linspace(0, 2 * math.pi, 5, endpoint=False)):
            d = math.cos(a) * sd + math.sin(a) * nn
            z0 = rng.uniform(0.8, 4.0)
            z1 = min(length - 1.0, z0 + rng.uniform(6.0, 14.0))
            f.sub(Cone(B + ax * z0 + d * rs, B + ax * z1 + d * rs, 0.05), k=0.03)
    # crosspiece: a squared block across the haft top, slightly curved up at the ends
    cp = T + ax * 0.35
    M = np.stack([sd, nn, ax], 1)
    f.add(Box(cp, (1.75, config.fdm_pick(0.42, 0.55), 0.48), 0.25, M), k=0.18)
    f.add(Cone(T - ax * 1.6, cp, rs * 1.05, rs * 1.35), k=0.15)  # swelling of the haft into the head
    # tines: from the crosspiece, slightly spreading and curving forward
    rt0, rt1 = config.fdm_pick(0.4, 0.55), config.fdm_pick(0.34, 0.5)
    for x in (-1.35, 0.0, 1.35):
        b0 = cp + sd * x + ax * 0.2
        pts = []
        for t in np.linspace(0, 1, 6):
            pts.append(b0 + ax * 5.2 * t + sd * x * 0.12 * t + nn * (-0.55) * t * t)
        tube(f, pts, [rt0 + (rt1 - rt0) * t for t in np.linspace(0, 1, 6)], k=0.06)
        f.add(Sphere(pts[-1], rt1), k=0.04)
    # twine binding: wrapped turns round the haft below the head, crossed diagonals over the joint
    if True:
        for i in range(4):
            f.add(Torus(T - ax * (0.4 + 0.3 * i), ax, rs * 1.12, rf(0.17)), k=0.06)
        for sg in (-1, 1):
            for sn in (-1, 1):
                a0 = cp + sd * sg * 1.0 + nn * sn * 0.48
                b0 = T - ax * 1.1 + nn * sn * rs * 1.05 - sd * sg * rs * 0.5
                f.add(Cone(a0, b0, max(rf(0.13), 0.34)), k=0.06)
    return cp


# ------------------------------------------------------------------ model
def build(seed=39):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.11)
    p, g = pose(H)
    J = solve_pose(p)
    s = J["s"]
    hs, Rc, Rp = J["hs"], J["Rc"], J["Rp"]
    pel = J["pelvis"]
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    Pp = lambda q: pel + Rp @ (np.asarray(q, float) * s)
    ops, det = [], []
    ops += torso_ops(J, belly=0.35, chest_mul=1.03)
    ops.append(("add", Ellipsoid(Pc((0, 0.15, -0.9)), np.array([3.35, 2.4, 2.6]) * s, Rc), 1.0))  # loose shirt
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.0, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=1.25)
        b, d = boot_ops(J, sx, cuff=False, top=0.28, ground=g)
        ops += b
        det += d
    hb, hd, P = natural_head_ops(J, ears=True, hair=None, jaw=1.05, age=0.7)
    fo, fd = face_ops(J, P)
    hair = hair_clumps(P, hs, rng, n=55, whorl=(0.2, 0.6, 2.3), fringe=False, length=(1.4, 2.2), r0=0.36, lift=0.12)
    # ---- hands stacked on the haft
    ax_f = _n(AX_FORK)
    B = fork_point(H, H - 0.2)
    rs = config.r_haft(0.52)
    lh, rh = J[("hand", 1)], J[("hand", -1)]
    hp_l = fork_point(H, lh[2])
    hp_r = fork_point(H, rh[2])
    fb_l, fd_l = fist_ops(hp_l, ax_f, (0.55, -0.85, 0.0), s=s, rh=rs)
    fb_r, fd_r = fist_ops(hp_r, ax_f, (-0.55, -0.85, 0.0), s=s, rh=rs)
    T_est = fork_point(H, H + 24.5)
    allops = ops + det + hb + hd + fo + fd + hair + fb_l + fb_r
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.2, np.max(his, 0) + 1.2
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    lo[2] = max(lo[2], H - 1.0)
    hi[2] = max(hi[2], T_est[2] + 7.5, J["crown"][2] + 4.0)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)
    for op, q, k in det:
        f.apply(q, op, k)
    up_c = Rc @ np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    up_p = Rp @ np.array([0, 0, 1.0])
    # ---- trousers: waistband, folds at the knees and ankles, crumpled over the boots
    wz = Pp((0, 0, 1.75))
    wb = surface_ring(f, wz, up_p, Rp @ np.array([0, -1.0, 0]), 0.3, n=44, out=0.05)
    for a_, b_ in zip(wb, wb[1:] + wb[:1]):
        if np.linalg.norm(b_ - a_) < 2.0:
            f.add(Cone(a_, b_, rf(0.36)), k=0.15)
    if not config.FDM:  # shirt tucked in: puckered folds just above the waistband
        for a in np.radians(np.arange(-170, 180, 24)):
            d = Rp @ np.array([math.sin(a), -math.cos(a), 0.0])
            q0 = f.surface_point(Pp((0, 0, 2.15)), d, t_max=7.0)
            q1 = f.surface_point(Pp((0, 0, 3.4)), d, t_max=7.0)
            if q0 is not None and q1 is not None:
                f.sub(Cone(q0 + d * 0.05, q1 + d * 0.02, 0.09, 0.05), k=0.05)
    for sx in (-1, 1):
        kn, an, hp = J[("knee", sx)], J[("ankle", sx)], J[("hip", sx)]
        sleeve_folds(f, kn, an, 1.15 * s, n=3, s=s, side=hp - kn)
        sleeve_folds(f, kn, hp, 1.3 * s, n=2, s=s, side=an - kn)
        f.add(Torus(lerp(an, kn, 0.32), _n(kn - an), 1.08 * s, rf(0.4)), k=0.3)  # bunched over the boot top
    cloth_noise(f, J, seed, amp=0.035, cell=1.3, keep_clear=[(J["head"], 3.2 * hs), (hp_l, 1.3), (hp_r, 1.3)])
    # patches: left knee, right thigh
    patch(f, lerp(J[("knee", 1)], J[("hip", 1)], 0.05), _n(np.array([0.2, -1.0, 0.15])), 1.7, 1.6, seed + 1)
    patch(f, lerp(J[("hip", -1)], J[("knee", -1)], 0.45), _n(np.array([-0.6, -0.8, 0.0])), 1.5, 1.8, seed + 2)
    # rag in the back pocket
    q = f.surface_point(Pp((1.3, 0, 0.6)), Rp @ _n(np.array([0.2, 1.0, 0.0])), t_max=6.0)
    if q is not None:
        nq = grad(f, q)
        uu = _n(np.cross(up_p, nq))
        Mq = np.stack([uu, np.cross(nq, uu), nq], 1)
        f.add(Box(q + nq * 0.02, (0.85, 0.85, config.fdm_min(0.15, 0.5)), 0.1, Mq), k=0.04)  # pocket
        f.add(Ellipsoid(q + nq * 0.35 + up_p * 0.9, (0.55, 0.45, 0.6), Mq), k=0.12)
        for j, dx in enumerate((-0.35, 0.05, 0.4)):
            a0 = q + nq * 0.3 + up_p * 0.6 + uu * dx
            f.add(Cone(a0, a0 - up_p * (1.6 + 0.3 * j) + nq * 0.35 + uu * dx * 0.3, rf(0.32), rf(0.28)), k=0.1)
    # ---- shirt: rolled sleeves above the elbow, open neck with lacing
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        ax_u = _n(el - sh)
        f.add(Cone(sh + up_c * 0.2, el - ax_u * 0.8, 1.3 * s, 1.12 * s), k=0.45)  # loose upper sleeve
        roll = el - ax_u * 0.85
        f.add(Torus(roll, ax_u, 1.08 * s, config.r_feature(0.42 * s)), k=0.18)
        f.add(Torus(roll - ax_u * 0.55, ax_u, 1.12 * s, config.r_feature(0.36 * s)), k=0.15)
        if not config.FDM:
            f.sub(Torus(roll - ax_u * 0.28, ax_u, 1.25 * s + 0.1, 0.07), k=0.03)
        sleeve_folds(f, sh, el, 1.25 * s, n=2, s=s, side=up_c)
        # bare forearm: a tendon ridge and the wrist bone
        axf = _n(wr - el)
        f.add(Ellipsoid(lerp(el, wr, 0.35), np.array([0.82, 0.82, 1.6]) * s, _basis(axf, (0, 0, 1.0))), k=0.35)
        f.add(Sphere(wr + np.cross(axf, (0, 0, 1.0)) * 0.0 + _n(np.cross(axf, up_c)) * sx * 0.45 * s, 0.22 * s), k=0.12)
    collar = surface_ring(f, J["neck"] - up_c * 0.55 * s, up_c, fwd_c, 0.3, n=30, out=0.0, t_max=4.0)
    for a_, b_ in zip(collar, collar[1:] + collar[:1]):
        if np.linalg.norm(b_ - a_) < 1.4:
            f.add(Cone(a_, b_, rf(0.26)), k=0.12)
    if collar:
        front = max(collar, key=lambda q_: q_ @ fwd_c)
        f.sub(Cone(front + fwd_c * 0.15, front + fwd_c * 0.15 - up_c * 2.4, 0.3, 0.12), k=0.12)  # the neck slit
        for z in (0.55, 1.15, 1.75):
            for sx in (-1, 1):
                q0 = front - up_c * z + Rc @ np.array([sx * 0.4, 0, 0])
                q1 = front - up_c * (z + 0.5) + Rc @ np.array([-sx * 0.4, 0, 0])
                f.add(Cone(q0 + fwd_c * 0.05, q1 + fwd_c * 0.05, rf(0.1)), k=0.03)
        f.add(Cone(front - up_c * 2.2 + fwd_c * 0.1, front - up_c * 3.4 + fwd_c * 0.35 + Rc @ np.array([0.3, 0, 0]), rf(0.12)), k=0.03)
    # ---- suspenders: button tabs at the front waistband, over the shoulders, an X on the back
    tw, tt = config.fdm_min(0.62 * s, 1.1), config.fdm_min(0.26, 0.6)
    for sx in (-1, 1):
        pts = []
        for t in np.linspace(0, 1, 16):
            # front: from the waistband up to the top of the shoulder
            x = sx * (1.45 + 0.4 * t)
            z = 1.95 + t * 8.3
            o = pel + Rp @ (np.array([x, 0.2, z]) * s) if z < 3.0 else J["chest"] + Rc @ (np.array([x, 0.2, z - 5.7]) * s)
            q = f.surface_point(o, _n(fwd_c * 1.0 + up_c * 0.25 * t ** 3), t_max=6.0)
            if q is not None:
                pts.append(q)
        top = J["chest"] + Rc @ (np.array([sx * 1.95, 0.2, 2.95]) * s)
        q = f.surface_point(top - up_c * 1.0, up_c, t_max=4.0)
        if q is not None:
            pts.append(q)
        for t in np.linspace(0, 1, 16):  # back: crossing to the other side
            x = sx * (1.95 - 3.4 * t)
            z = 2.7 - t * 6.6
            o = J["chest"] + Rc @ (np.array([x, 0.2, z]) * s) if z > -2.6 else pel + Rp @ (np.array([x, 0.0, z + 5.7]) * s)
            q = f.surface_point(o, _n(-fwd_c + up_c * 0.25 * (1 - t) ** 3), t_max=6.0)
            if q is not None:
                pts.append(q)
        for a_, b_ in zip(pts[:-1], pts[1:]):
            L = float(np.linalg.norm(b_ - a_))
            if L < 1e-6 or L > 2.5:
                continue
            m = (a_ + b_) / 2
            nrm = grad(f, m)
            f.add(Box(m + nrm * tt * 0.35, np.array([tw / 2, tt / 2, L / 2 + 0.08]), min(0.1, 0.45 * tt), _basis(b_ - a_, nrm)), k=0.06)
        if pts:  # button tab and button at the front end
            q0 = pts[0]
            nq = grad(f, q0)
            f.add(Disc(q0 + nq * (tt * 0.6 + 0.1), nq, rf(0.38), config.fdm_pick(0.45, 1.05), rr=0.1), k=0.06)
            if not config.FDM:
                for dx in (-0.1, 0.1):
                    f.sub(Sphere(q0 + nq * (tt * 0.6 + 0.35) + Rc @ np.array([dx, 0, 0]), 0.07), k=0.02)
    # ---- head, face, hair, hat
    for op, q_, k in hb + hd:
        q_.pad = max(q_.pad, 0.5)
        f.apply(q_, op, k)
    for op, q_, k in fo + hair + fd:
        f.apply(q_, op, k)
    hat(f, J, P, seed + 3)
    farmer_extras(f, J, P, seed)
    # ---- pitchfork and hands
    side = _n(np.cross(ax_f, (0.35, -1.0, 0.0)))
    INFO["fork_top"] = float(pitchfork(f, B, ax_f, side, (T_est - B) @ ax_f, rs, seed)[2] - H)
    base_props(f, H, seed)
    for op, q_, k in fb_l + fd_l + fb_r + fd_r:
        f.apply(q_, op, k)
    # ---- base dressing: wisps of straw
    for (x, y, a) in ((4.5, -7.6, 0.3), (-7.5, 3.5, 2.2), (-6.8, 4.6, 0.9), (2.0, 8.6, -0.6)):
        for j in range(3):
            d = np.array([math.cos(a + 0.5 * j), math.sin(a + 0.5 * j), 0.05])
            c0 = np.array([x, y, H + 0.0])
            f.add(Cone(c0, c0 + d * (1.6 + 0.3 * j), rf(0.16), rf(0.14)), k=0.05)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + m_body


def farmer_extras(f, J, P, seed):
    """Neckerchief, twig in the hat band, shirt placket, trouser pockets and seams, boot laces."""
    s, hs, Rc, Rp = J["s"], J["hs"], J["Rc"], J["Rp"]
    rf = config.r_feature
    up = np.array([0, 0, 1.0])
    up_c = Rc @ up
    fwd_c = Rc @ np.array([0, -1.0, 0])
    pel = J["pelvis"]
    # ---- neckerchief: a rolled cloth round the neck, a knot at the throat and two short tails
    nc = J["neck"] - up_c * 0.15 * s
    ring = surface_ring(f, nc, up_c, fwd_c, 0.0, n=28, t_max=4.0)
    for a_, b_ in zip(ring, ring[1:] + ring[:1]):
        if np.linalg.norm(b_ - a_) < 1.3:
            f.add(Cone(a_, b_, config.fdm_pick(0.36, 0.55)), k=0.15)
    if ring:
        front = max(ring, key=lambda q: q @ fwd_c)
        kn = front + fwd_c * 0.3 + Rc @ np.array([0.35, 0, 0])
        f.add(Ellipsoid(kn, np.array([0.5, 0.42, 0.45]), Rc), k=0.1)
        for sg, L in ((-1, 1.7), (1, 1.35)):
            d = _n(-up_c * 1.0 + Rc @ np.array([sg * 0.45, 0, 0]) + fwd_c * 0.15)
            e = kn + d * L
            M = _basis(d, fwd_c)
            f.add(Box(lerp(kn, e, 0.5) + fwd_c * 0.05, (config.fdm_pick(0.42, 0.55), config.fdm_min(0.2, 0.55) / 2 * 2, L / 2), 0.12, M), k=0.08)
            f.add(Sphere(e, config.fdm_pick(0.3, 0.5)), k=0.08)  # frayed, gathered tip
    # ---- a forked twig pinned through the hat band on his left
    R = J["Rh"]
    c = P((0, 0.25, 0.95))
    hu = R @ up
    d0 = _n(R @ np.array([1.0, 0.35, 0.0]))
    q0 = c + hu * 0.45 * hs + d0 * 2.35 * hs
    tip = q0 + _n(hu * 0.7 + d0 * 0.3 + R @ np.array([0, 1.0, 0])) * 1.7  # leaning back along the crown
    rt = config.fdm_pick(0.3, 0.5)
    f.add(Cone(q0 - hu * 0.2, tip, rt * 1.1, rt), k=0.04)
    fk = lerp(q0, tip, 0.55)
    f.add(Cone(fk, fk + _n(hu + R @ np.array([0, 0.9, 0])) * 1.0, rt, rt * 0.9), k=0.04)
    for t, sg in ((0.85, 1), (0.7, -1)):  # two small leaves near the tip
        a = lerp(q0, tip, t)
        f.add(Ellipsoid(a + R @ np.array([sg * 0.3, 0, 0.1]), np.array([0.45, config.fdm_pick(0.3, 0.5), 0.3]),
                        _basis(R @ np.array([sg * 1.0, 0, 0.4]), hu)[:, [2, 0, 1]]), k=0.04)
    if config.FDM:
        return
    # ---- shirt placket: three small buttons below the laced neck slit
    for i, z in enumerate((-0.55, -1.35, -2.15)):
        q = f.surface_point(J["chest"] + Rc @ (np.array([0.05, 0.0, z]) * s), fwd_c, t_max=6.0)
        if q is not None:
            nq = grad(f, q)
            f.add(Disc(q + nq * 0.05, nq, 0.24, 0.24, rr=0.08), k=0.04)
            f.sub(Sphere(q + nq * 0.2, 0.07), k=0.02)
    # ---- trousers: slanted front pocket openings, a seam down the outside of each leg
    up_p = Rp @ up
    for sx in (-1, 1):
        a = f.surface_point(pel + Rp @ (np.array([sx * 1.3, 0, 1.4]) * s), Rp @ _n(np.array([sx * 0.3, -1.0, 0])), t_max=6.0)
        b = f.surface_point(pel + Rp @ (np.array([sx * 2.15, 0, 0.1]) * s), Rp @ _n(np.array([sx * 0.9, -0.6, 0])), t_max=6.0)
        if a is not None and b is not None:
            f.sub(Cone(a, b, 0.07), k=0.03)
        hp, kn, an = J[("hip", sx)], J[("knee", sx)], J[("ankle", sx)]
        pts = []
        for t in np.linspace(0.05, 1.75, 16):
            o = lerp(hp, kn, t) if t <= 1.0 else lerp(kn, an, (t - 1.0) * 0.85)
            seg = _n(kn - hp) if t <= 1.0 else _n(an - kn)
            out = _n(np.cross(seg, np.cross(Rp @ np.array([sx * 1.0, 0, 0]), seg)))
            q = f.surface_point(o, out, t_max=4.0)
            if q is not None:
                pts.append(q)
        for a_, b_ in zip(pts[:-1], pts[1:]):
            if np.linalg.norm(b_ - a_) < 1.5:
                f.sub(Cone(a_, b_, 0.06), k=0.03)
    # ---- boot laces: crossed rows up the instep and a tied bow at the top
    for sx in (-1, 1):
        an = J[("ankle", sx)]
        fw = _n(J[("toe", sx)])
        fw = _n(fw - up * (fw @ up))
        lat = np.cross(up, fw)
        pts = []
        for i, z in enumerate(np.linspace(-0.9, 0.55, 5)):
            row = []
            for sg in (-1, 1):
                q = f.surface_point(an + up * z + lat * sg * 0.32 - fw * 0.3, fw, t_max=3.5)
                row.append(q)
            pts.append(row)
        for r0, r1 in zip(pts[:-1], pts[1:]):
            for sg in (0, 1):
                if r0[sg] is not None and r1[1 - sg] is not None:
                    f.add(Cone(r0[sg] - fw * 0.05, r1[1 - sg] - fw * 0.05, 0.17), k=0.03)
        if pts[-1][0] is not None and pts[-1][1] is not None:
            kq = lerp(pts[-1][0], pts[-1][1], 0.5) + fw * 0.12
            f.add(Sphere(kq, 0.3), k=0.04)
            for sg in (-1, 1):  # bow loops lying flat on the boot
                f.add(Ellipsoid(kq + lat * sg * 0.42 - fw * 0.05, np.array([0.4, 0.32, 0.32]), np.stack([lat, up, fw], 1)), k=0.05)


class Frustum(Func):
    """Upright truncated cone from c (radius r0) up to c + h (radius r1), flat ends, edges rounded by rr."""

    def __init__(self, c, h, r0, r1, rr=0.1):
        self.c, self.h, self.r0, self.r1, self.rr = np.asarray(c, float), float(h), float(r0), float(r1), float(rr)
        e = max(r0, r1) + 0.5
        super().__init__(self._d, self.c - np.array([e, e, 0.5]), self.c + np.array([e, e, h + 0.5]))

    def _d(self, X, Y, Z):
        dz = Z - self.c[2]
        r = np.sqrt((X - self.c[0]) ** 2 + (Y - self.c[1]) ** 2)
        sl = (self.r1 - self.r0) / self.h
        q0 = (r - (self.r0 + sl * np.clip(dz, 0, self.h))) / math.sqrt(1 + sl * sl) + self.rr
        q1 = np.abs(dz - self.h / 2) - self.h / 2 + self.rr
        return np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - self.rr


def base_props(f, H, seed):
    """A wooden bucket (staves, two hoops, a rope handle) and two turnips with leaf tufts."""
    rf = config.r_feature
    up = np.array([0, 0, 1.0])
    c = np.array([5.6, 5.2, H - 0.1])
    f.add(Frustum(c, 3.1, 1.6, 1.95, 0.15), k=0.15)  # tapered bucket body
    wt = config.fdm_pick(0.75, 1.05)
    f.sub(Frustum(c + up * 0.7, 3.0, 1.6 - wt + 0.03, 1.95 - wt + 0.11, 0.1), k=0.06)  # hollow, flat floor
    f.add(Torus(c + up * 3.1, up, 1.8, config.fdm_pick(0.34, 0.5)), k=0.05)  # rim
    for z in (0.6, 2.4):  # iron hoops
        r = 1.6 + 0.35 * z / 3.1
        f.add(Torus(c + up * z, up, r + 0.05, config.fdm_pick(0.17, 0.45)), k=0.04)
    if not config.FDM:
        for a in np.radians(np.arange(0, 360, 30)):  # stave joints
            d = np.array([math.cos(a), math.sin(a), 0])
            f.sub(Cone(c + up * 0.15 + d * 1.62, c + up * 3.0 + d * 1.96, 0.05), k=0.02)
    # rope handle, lying over to one side
    e0, e1 = c + up * 2.9 + np.array([1.85, 0.3, 0]), c + up * 2.9 + np.array([-1.85, -0.3, 0])
    arc = [lerp(e0, e1, t) + np.array([0.3, -2.0, 0.6]) * math.sin(math.pi * t) for t in np.linspace(0, 1, 11)]
    tube(f, arc, config.fdm_pick(0.34, 0.55), k=0.04)
    for e in (e0, e1):
        f.add(Sphere(e, config.fdm_pick(0.42, 0.6)), k=0.04)
    # two turnips: a squat root with a tapering tail and a tuft of leaves
    for (x, y), a in (((-6.6, -4.4), 0.4), ((-4.7, -6.5), 2.3)):
        q = np.array([x, y, H + 0.75])
        d = np.array([math.cos(a), math.sin(a), 0.0])
        f.add(Ellipsoid(q, np.array([1.1, 1.1, 0.95]), _basis(d, up)), k=0.15)
        f.add(Cone(q - d * 0.7, q - d * 1.8 - up * 0.45, 0.38, config.fdm_pick(0.3, 0.5)), k=0.15)  # tail
        for j, b in enumerate((-0.55, 0.0, 0.55)):
            ld = _n(d * 1.0 + np.cross(up, d) * b + up * 0.5)
            r0 = q + d * 0.75
            f.add(Cone(r0, r0 + ld * 1.9, config.fdm_pick(0.3, 0.5), config.fdm_pick(0.4, 0.55)), k=0.08)  # leaf


def measure_height(m):
    """Crown of the skull above the base top (the straw hat rises about 2 mm above it)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/farmer.py",
#  "items": [
#   {"id": "detail:farmer", "name": "Farmer", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/farmer.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["boots", "patches", "straw hat", "stubble"],
#     "gear": ["bucket", "neckerchief", "pitchfork", "straw", "suspenders"],
#     "pose": ["leaning"],
#     "race": ["human"],
#     "role": ["farmer"]}}
#  ]}
# ///
