"""Town Guard (spear) (#40), Medium, 25 mm base: a town watchman standing at attention, heels together and
toes turned out, the spear grounded beside his right foot and held upright in his right fist, a round
shield carried on his left forearm and turned a little outward.

Helm: a kettle hat (a round skull with a raised rib front to back, a wide brim that slopes down and ends
in a rolled edge, rivets where brim meets skull, a chin strap with a buckle) over a quilted arming cap;
the face is open (heavy brows, a broken nose, a thick moustache). Body: a gambeson quilted in vertical
channels (sleeves, the skirt below the tabard and the standing collar show it) under a tabard in the
town's colours: the tabard is edged with a piped border, and the town crest (a tower with three merlons and a gate on a heater shield) is raised
on the chest; the tabard hangs in front and back panels to above the knee. A belt with a buckle and a
pouch over the tabard. Hose with soft folds, ankle boots. Spear: an ash shaft with an iron butt ferrule,
a socket with two collars and a rivet, and a leaf-shaped blade with a raised midrib and bevelled edges.
Shield: a planked disc with a rolled rim and rim nails, its painted field parted per pale (one half
raised a little proud of the other) inside a border ring, and the town crest (the same tower) large in
relief across the face; on the back two arm straps round the forearm.
Cobblestone base (the town street).

Realism pass: arms and legs are built on the bandit realism kit (deltoids, biceps and triceps, an
olecranon and forearm mass under the quilted sleeves; quadriceps, kneecaps, calves and slim ankles
under the hose), with trapezius slopes and neck cords under the collar. The face is a naturalistic
head (open lidded eyes, nasolabial folds, crow's feet, ears) keeping the broken nose, heavy brows and
the drooping moustache, with stubble on the jaw. The right hand wraps the spear with four jointed
fingers and the thumb over the index finger. The tabard has the crest repeated on the back panel and a
centre seam; a flap pouch and a sheathed knife hang from the belt; the hose wrinkle over the ankles.
Base: a wooden tankard on its side and a loose, sunken cobble. FDM keeps the earlier head and fist,
and drops the stubble, seam, knife, hose wrinkles, neck cords and Adam's apple (they fall below 1 mm).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Sphere
from detailed.arms import Plate
from detailed.biped import grad, lerp, tube
from detailed.canine import _basis, _n
from detailed.folk import Dress, Torus, cloth_noise
from detailed.goblin_boss import Disc
from detailed import bandit_kit as bk
from detailed.human import (Inter, Union, add_strap, arm_ops, boot_ops, fist_ops, head_ops, leg_ops,
                            sleeve_folds, solve_pose, surface_ring, torso_ops)

META = {"name": "Town Guard (spear)", "diam": 25.0, "size": "M", "height": 31.0, "color": (128, 124, 118)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "guard",
        "weapons": ["spear", "knife"], "gear": ["round shield", "tabard", "belt", "pouch", "tankard"], "armor": "padded",
        "features": ["helm", "moustache", "boots", "stubble", "ears"], "pose": "at attention"}
INFO = {}
CROWN = 31.0
B_SPEAR = (-5.3, -1.0)
AX_SPEAR = (-0.02, -0.03, 1.0)


def spear_point(H, z):
    ax = _n(AX_SPEAR)
    B = np.array([B_SPEAR[0], B_SPEAR[1], H - 0.2])
    return B + ax * (z - B[2]) / ax[2]


def pose(H):
    s = 1.03
    g = H - 0.15
    za = g + 1.35 * s
    p = {"scale": s, "pelvis": (0.0, 0.3, 0.0), "pelvis_rot": (0, 0, 0), "chest_rot": (-2, 0, 0),
         "head_rot": (-5, 0, 0),
         "ankle": {1: (1.25, 0.35, za), -1: (-1.25, 0.35, za)},
         "toe": {1: (0.55, -0.85, 0), -1: (-0.55, -0.85, 0)},
         "knee_pole": {1: (0.15, -1.0, 0.0), -1: (-0.15, -1.0, 0.0)},
         "hand": {1: (4.6, -4.6, H + 15.6), -1: tuple(spear_point(H, H + 18.6))},
         "elbow_pole": {1: (0.6, 1.0, -0.6), -1: (-1.0, 0.5, -0.8)}}
    J0 = solve_pose(p)
    p["pelvis"] = (0.0, 0.3, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    return p, g


# ------------------------------------------------------------------ head: face and kettle hat
class KettleBrim(Func):
    """Brim of a kettle hat: a sheet of thickness t round the hat axis (frame R, centre c), from radius
    rc out to R0, falling by `drop` over its width (a sloping cone), ending in a rolled bead."""

    def __init__(self, c, R, rc, R0, t, drop):
        self.c, self.R = np.asarray(c, float), np.asarray(R, float)
        self.rc, self.R0, self.t, self.drop = float(rc), float(R0), float(t), float(drop)
        e = self.R0 + self.t + 0.6
        super().__init__(self._d, self.c - e - abs(drop), self.c + e + abs(drop))

    def _d(self, X, Y, Z):
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        R = self.R
        lx = R[0, 0] * dx + R[1, 0] * dy + R[2, 0] * dz
        ly = R[0, 1] * dx + R[1, 1] * dy + R[2, 1] * dz
        lz = R[0, 2] * dx + R[1, 2] * dy + R[2, 2] * dz
        r = np.sqrt(lx * lx + ly * ly)
        sl = self.drop / (self.R0 - self.rc)
        d_sheet = np.abs(lz + (r - self.rc) * sl) / math.sqrt(1 + sl * sl) - 0.5 * self.t
        d_r = np.maximum(r - self.R0, self.rc - 0.3 - r)
        rr = 0.3 * self.t
        q0, q1 = d_sheet + rr, d_r + rr
        d = np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - rr
        bead = np.sqrt((r - self.R0) ** 2 + (lz + self.drop) ** 2) - 0.75 * self.t
        return np.minimum(d, bead)


def face_ops(J, P):
    """Weathered face: heavy brows, a broken nose, a thick drooping moustache, stubble-free jaw."""
    s, R = J["hs"], J["Rh"]
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    ops = [("add", E((0, -2.45, -0.45), (0.38, 0.34, 0.42)), 0.15)]  # bump on the bridge (broken nose)
    for sx in (-1, 1):
        ops.append(("add", Cone(P((sx * 0.2, -2.15, 0.38)), P((sx * 1.15, -1.9, 0.32)), rf(0.2 * s), rf(0.14 * s)), 0.1))  # brows
        pts = [P((sx * 0.05, -2.55, -1.15)), P((sx * 0.5, -2.45, -1.32)), P((sx * 0.85, -2.25, -1.6)), P((sx * 0.98, -2.05, -2.05))]
        ops += [("add", Cone(a, b, r0, r1), 0.08) for a, b, r0, r1 in
                zip(pts[:-1], pts[1:], (0.3 * s, 0.3 * s, 0.24 * s), (0.3 * s, 0.24 * s, rf(0.16 * s)))]
        ops.append(("add", E((sx * 1.85, -0.35, -0.35), (0.3, 0.55, 0.75)), 0.25))  # sideburns
    if not config.FDM:  # stubble: shallow pits stippled over the jaw and chin below the moustache
        rng = np.random.default_rng(40)
        for _ in range(70):
            a = rng.uniform(-1.25, 1.25)
            z = rng.uniform(-2.35, -1.7)
            if abs(a) < 0.45 and z > -1.95:
                continue  # under the moustache
            ops.append(("sub", Sphere(P((1.62 * math.sin(a) * (0.75 + 0.1 * (z + 2)), -2.02 * math.cos(a) + 0.05 * abs(a), z)), 0.055 * s), 0.02))
    return ops


def kettle_ops(J, P):
    """Kettle hat over an arming cap. Returns (body ops, detail ops)."""
    s, R = J["hs"], J["Rh"]
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    body = [("add", E((0, 0.3, 0.15), (2.12, 2.38, 2.3)), 0.2),  # arming cap
            ("add", E((0, 0.28, 0.75), (2.3, 2.5, 2.05)), 0.15)]  # skull of the hat
    c = P((0, 0.25, 0.45))
    tb = config.fdm_pick(0.62, 1.05)
    body.append(("add", KettleBrim(c, R, 2.0 * s, 3.35 * s, tb, 0.7 * s), 0.12))
    det = []
    # rib from front to back over the skull
    rib = [P((0, 0.28 + 2.45 * math.cos(a), 0.75 + 2.0 * math.sin(a))) for a in np.linspace(0.15, math.pi - 0.15, 12)]
    det += [("add", Cone(a, b, rf(0.24 * s)), 0.1) for a, b in zip(rib[:-1], rib[1:])]
    # rivets round the join of brim and skull
    for a in np.radians(np.arange(0, 360, 30)):
        det.append(("add", Sphere(P((2.22 * math.sin(a), 0.25 - 2.38 * math.cos(a), 0.62)), rf(0.19 * s)), 0.04))
    # arming cap rolled edge across the forehead and round the ears
    edge = [P((2.05 * math.sin(a), 0.3 - 2.25 * math.cos(a), -0.3 - 0.55 * (1 - math.cos(a)))) for a in np.linspace(-1.7, 1.7, 13)]
    det += [("add", Cone(a, b, rf(0.2 * s)), 0.08) for a, b in zip(edge[:-1], edge[1:])]
    # quilting on the cap below the brim (vertical channels at the sides and back)
    if not config.FDM:
        for a in np.radians(np.arange(60, 301, 20)):
            p0 = P((2.12 * math.sin(a) * 1.02, 0.3 - 2.38 * math.cos(a) * 1.02, -0.1))
            p1 = P((2.0 * math.sin(a) * 1.02, 0.3 - 2.2 * math.cos(a) * 1.02, -1.0))
            det.append(("sub", Cone(p0, p1, 0.07 * s), 0.04))
    # chin strap from under the brim down to the jaw, buckle on the left
    for sx in (-1, 1):
        pts = [P((sx * 2.05, -0.55, -0.1)), P((sx * 1.82, -0.85, -1.4)), P((sx * 1.1, -1.25, -2.3)), P((0, -1.45, -2.55))]
        det += [("add", Cone(a, b, rf(0.17 * s)), 0.08) for a, b in zip(pts[:-1], pts[1:])]
    det.append(("add", Box(P((1.88, -0.82, -1.15)), np.array([0.14, 0.32, 0.3]) * s, 0.05, R), 0.04))
    return body, det


# ------------------------------------------------------------------ crest, spear, shield
def tower(f, e, u, v, nrm, sc=1.0, t=0.14):
    """Town crest: a tower with three merlons and an arched gate, raised along nrm at e (u right, v up)."""
    tt = config.fdm_min(t, 0.45)
    M = np.stack([u, v, nrm], 1)
    f.add(Box(e - v * 0.1 * sc, np.array([0.48, 0.62, tt]) * np.array([sc, sc, 1.0]), 0.05, M), k=0.03)
    for x in (-0.36, 0.0, 0.36):
        f.add(Box(e + v * 0.62 * sc + u * x * sc, np.array([0.12 * sc, 0.16 * sc, tt]), 0.03, M), k=0.03)
    if not config.FDM:
        f.sub(Box(e - v * 0.52 * sc + nrm * tt * 0.9, np.array([0.15 * sc, 0.26 * sc, 0.12]), 0.07, M), k=0.02)  # gate
        f.sub(Box(e + v * 0.18 * sc + nrm * tt * 0.9, np.array([0.06 * sc, 0.12 * sc, 0.12]), 0.03, M), k=0.02)  # window


def spear(f, B, ax, flat, length, rs):
    """Spear standing on its butt at B, along ax; the blade's faces normal to `flat`. Returns the tip."""
    ax = _n(ax)
    nn = _n(np.asarray(flat, float) - ax * (np.asarray(flat, float) @ ax))
    wd = np.cross(nn, ax)
    rf = config.r_feature
    T = B + ax * length  # socket top
    tube(f, [B + ax * t for t in np.linspace(0, length, 8)], rs, k=0.0)
    f.add(Cone(B - ax * 0.05, B + ax * 1.0, rs * 0.85, rs * 1.15), k=0.06)  # butt ferrule
    f.add(Torus(B + ax * 1.0, ax, rs * 1.1, rf(0.18)), k=0.04)
    s0 = T - ax * 3.0
    f.add(Cone(s0, T + ax * 0.3, rs * 1.18, rs * 0.85), k=0.06)  # socket
    for z in (0.0, 1.0):
        f.add(Torus(s0 + ax * z, ax, rs * 1.2, rf(0.18)), k=0.04)
    f.add(Sphere(s0 + ax * 1.7 + nn * rs * 1.0, rf(0.2)), k=0.03)  # socket rivet
    # leaf blade: widest a third of the way up, bevelled edges, midrib on both faces
    L = 6.4
    hw = config.fdm_pick(1.0, 1.15)
    leaf = [(0.0, -0.35), (1.0, -hw * 0.85), (2.2, -hw), (3.6, -hw * 0.75), (5.4, -hw * 0.3), (L, 0.0),
            (5.4, hw * 0.3), (3.6, hw * 0.75), (2.2, hw), (1.0, hw * 0.85), (0.0, 0.35)]
    t = config.fdm_pick(0.7, 1.15)
    f.add(Plate(T, ax, wd, leaf, t, te=config.fdm_pick(0.24, 0.75), bevel=0.75,
                edge_mask=[True] * (len(leaf) - 1) + [False], rr=0.04), k=0.05)
    for sg in (-1, 1):
        f.add(Cone(T + nn * sg * t * 0.32, T + ax * (L - 0.6) + nn * sg * t * 0.2, rf(0.24), 0.09), k=0.05)
    return T + ax * L


def shield(f, c, nrm, up_hint, seed):
    """Round town shield: planks, rolled rim, nails, a domed boss on a riveted flange, and the town tower
    raised across the face. Returns (frame, radius, thickness)."""
    c, nrm = np.asarray(c, float), _n(nrm)
    M = _basis(nrm, up_hint)
    a_, b_ = M[:, 0], M[:, 1]
    Rs, t = 4.6, config.fdm_pick(0.7, 1.1)
    rf = config.r_feature
    f.add(Disc(c, nrm, Rs, t, rr=0.2), k=0.0)
    front = c + nrm * t / 2
    W = lambda x, y, z=0.0: front + a_ * x + b_ * y + nrm * z
    ring = [W(Rs * math.cos(a), Rs * math.sin(a)) for a in np.radians(np.arange(0, 361, 8))]
    tube(f, ring, rf(0.36), k=0.06)
    if not config.FDM:
        for x in (-2.7, -0.9, 0.9, 2.7):  # plank seams
            hl = math.sqrt(max(Rs * Rs - x * x, 0.0)) - 0.4
            f.sub(Cone(W(x, -hl, 0.02), W(x, hl, 0.02), 0.07), k=0.03)
    for a in np.radians(np.arange(10, 360, 30)):
        f.add(Sphere(W((Rs - 0.6) * math.cos(a), (Rs - 0.6) * math.sin(a)), rf(0.17)), k=0.03)
    # the field parted per pale: the dexter half raised a little (the town colours)
    rel = config.fdm_pick(0.12, 0.3)
    f.add(Inter(Disc(c + nrm * (t / 2 + rel / 2 - 0.02), nrm, Rs - 0.5, rel, rr=0.04),
                Box(W(-Rs / 2 - 0.1, 0, 0), (Rs / 2, Rs, 1.5), 0.02, M)), k=0.02)
    # an inner border ring round the painted field, and the town tower large across the centre
    ring2 = [W((Rs - 1.05) * math.cos(a), (Rs - 1.05) * math.sin(a), rel) for a in np.radians(np.arange(0, 361, 8))]
    tube(f, ring2, rf(0.2), k=0.04)
    tower(f, W(0, 0.1, rel), a_, b_, nrm, sc=3.0, t=0.22)
    return M, Rs, t


# ------------------------------------------------------------------ model
def build(seed=40):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.11)
    p, g = pose(H)
    J = solve_pose(p)
    s = J["s"]
    hs, Rc, Rp = J["hs"], J["Rc"], J["Rp"]
    pel = J["pelvis"]
    rf = config.r_feature
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    Pp = lambda q: pel + Rp @ (np.asarray(q, float) * s)
    ops, det = [], []
    ops += torso_ops(J, chest_mul=1.05)
    if not config.FDM:  # FDM: the neck cords and Adam's apple measure thin under the standing collar
        ops += bk.torso_extra_ops(J)
    # gambeson bulk over the chest and belly
    ops.append(("add", Ellipsoid(Pc((0, 0.1, -0.3)), np.array([3.45, 2.5, 3.1]) * s, Rc), 1.0))
    ops.append(("add", Ellipsoid(Pp((0, 0.0, 2.1)), np.array([3.1, 2.35, 2.2]) * s, Rp), 1.0))
    for sx in (-1, 1):
        ops += bk.arm_ops(J, sx, sleeve=1.2)
        ops += bk.leg_ops(J, sx, trouser=1.0)
        b, d = boot_ops(J, sx, cuff=False, top=0.3, ground=g)
        ops += b
        det += d
    if config.FDM:  # FDM: the simpler head; the naturalistic lids and ear folds fall below 1 mm
        hb, hd, P = head_ops(J, ears=True, hair=None)
    else:
        hb, hd, P = bk.head_ops(J, hair=None, ears=True, age=0.6)
    face = face_ops(J, P)
    helm, helm_det = kettle_ops(J, P)
    z_belt = pel[2] + 1.55 * s
    skirt = Dress((pel[0], pel[1] + 0.05, 0), 3.15 * s, 2.5 * s, z_belt + 0.4, J[("knee", 1)][2] + 1.4, flare=0.2,
                  folds=(0.1, 16), hem_amp=0.08, bead=config.fdm_pick(0.34, 0.55), seed=seed)
    # ---- hands: right fist round the spear, left fist inside the shield
    rh = J[("hand", -1)]
    ax_s = _n(AX_SPEAR)
    B = spear_point(H, H - 0.2)
    rs = config.r_haft(0.5)
    if config.FDM:
        fb_r, fd_r = fist_ops(rh, ax_s, (-1.0, -0.25, 0.0), s=s * 0.98, rh=rs)
    else:  # four jointed fingers round the shaft, the thumb over the index finger on top
        fb_r, fd_r = bk.grip_ops(rh, ax_s, (-1.0, -0.25, 0.0), rs, s=s * 0.98, thumb_end=1), []
    lh = J[("hand", 1)]
    sh_n = _n((0.55, -1.0, 0.05))  # shield face normal
    fb_l, fd_l = fist_ops(lh, (0, 0, 1.0), -sh_n + np.array([0.3, 0, 0]), s=s * 0.98, rh=0.35)
    T_est = spear_point(H, H + 31.0)
    props = base_props(H, seed)
    allops = ops + det + hb + hd + face + helm + [("add", skirt, 0)] + fb_r + fb_l + props
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.2, np.max(his, 0) + 1.2
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    lo[2] = max(lo[2], H - 1.0)
    hi[2] = max(hi[2], T_est[2] + 8.0)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)
    for op, q, k in det:
        f.apply(q, op, k)
    f.apply(skirt, "add", 0.3)
    up_c = Rc @ np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    for sx in (-1, 1):
        sleeve_folds(f, J[("knee", sx)], J[("ankle", sx)], 1.0 * s, n=2, s=s, side=J[("hip", sx)] - J[("knee", sx)])
    cloth_noise(f, J, seed, amp=0.03, cell=1.4, keep_clear=[(J["head"], 3.2 * hs)])
    # ---- gambeson quilting: vertical channels on the skirt, rings of channels down the sleeves
    if not config.FDM:
        for a in np.radians(np.arange(-180, 180, 15)):
            d = np.array([math.sin(a), -math.cos(a), 0.0])
            q0 = f.surface_point(np.array([pel[0], pel[1], z_belt - 0.6]), d, t_max=8.0)
            q1 = f.surface_point(np.array([pel[0], pel[1], skirt.zb + 0.9]), d, t_max=9.0)
            if q0 is not None and q1 is not None:
                f.sub(Cone(q0 + d * 0.05, q1 + d * 0.05, 0.08), k=0.05)
        for sx in (-1, 1):
            sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
            for a0, a1, r0, r1 in ((sh, el, 1.13, 0.88), (el, wr, 0.86, 0.74)):
                ax = _n(a1 - a0)
                L = float(np.linalg.norm(a1 - a0))
                for t in np.arange(0.9, L - 0.3, 0.75):
                    rr = (r0 + (r1 - r0) * t / L) * s * 1.2 + 0.02
                    f.sub(Torus(a0 + ax * t, ax, rr, 0.075), k=0.04)
    # ---- tabard: front and back panels over the chest and down to above the knee
    tab_t = config.fdm_pick(0.32, 0.55)
    tw = 2.35 * s
    chest_shell = Union([Ellipsoid(Pc((0, 0.1, -0.3)), np.array([3.45, 2.5, 3.1]) * s + tab_t, Rc),
                         Ellipsoid(Pc((0, 0.3, 1.9)), np.array([4.0, 1.95, 1.45]) * s + tab_t, Rc),
                         Ellipsoid(Pp((0, 0.0, 2.1)), np.array([3.1, 2.35, 2.2]) * s + tab_t, Rp)], k=0.9)
    neck_c = J["neck"]
    band = Box(Pc((0, 0.2, -1.0)), np.array([tw, 6.0 * s, 5.6 * s]), 0.3, Rc)
    tab_up = Inter(chest_shell, band, 0.15)
    f.add(tab_up, k=0.12)
    f.sub(Cone(neck_c - up_c * 2.0, neck_c + up_c * 2.5, 1.35 * s), k=0.2)  # neck opening
    f.add(Cone(neck_c - up_c * 0.9, neck_c + up_c * 0.25, 1.28 * s, 1.18 * s), k=0.15)  # gambeson standing collar
    if not config.FDM:
        for a in np.radians(np.arange(0, 360, 30)):
            d = Rc @ np.array([math.sin(a), -math.cos(a), 0.0])
            f.sub(Cone(neck_c - up_c * 0.75 + d * 1.3 * s, neck_c + up_c * 0.15 + d * 1.2 * s, 0.07), k=0.03)
    for sy in (-1, 1):  # lower panels, front and back
        panel = Func(lambda X, Y, Z, sy=sy: np.maximum(skirt(X, Y, Z) - tab_t,
                                                       np.maximum(np.maximum(np.abs(X - pel[0]) - 2.05 * s,
                                                                             sy * (pel[1] - Y) - 0.2),
                                                                  np.maximum(Z - z_belt - 0.6, skirt.zb + 1.2 - Z))),
                     *skirt.bbox())
        f.add(panel, k=0.08)
    q = f.surface_point(Pc((0, 0, -0.5)), fwd_c, t_max=8.0)
    # piped border round the front of the tabard (both edges and the hem) and the crest on the chest
    for sx in (-1, 1):
        pts = []
        for z in np.linspace(J["chest"][2] + 2.4 * s, skirt.zb + 1.3, 16):
            o = np.array([pel[0] + sx * (tw - 0.35), pel[1] - 0.2, z])
            if z > z_belt:
                o = np.array([J["chest"][0] + sx * (tw - 0.35), J["chest"][1], z])
            qq = f.surface_point(o, (0, -1.0, 0), t_max=6.0)
            if qq is not None:
                pts.append(qq - np.array([0, -1.0, 0]) * 0.02)
        for a_, b_ in zip(pts[:-1], pts[1:]):
            if np.linalg.norm(b_ - a_) < 2.6:
                f.add(Cone(a_, b_, rf(0.17)), k=0.05)
    hem = []
    for x in np.linspace(-1.95 * s, 1.95 * s, 9):
        qq = f.surface_point(np.array([pel[0] + x, pel[1], skirt.zb + 1.55]), (0, -1.0, 0), t_max=6.0)
        if qq is not None:
            hem.append(qq)
    for a_, b_ in zip(hem[:-1], hem[1:]):
        f.add(Cone(a_, b_, rf(0.17)), k=0.05)
    if q is not None:
        nq = grad(f, q)
        uu = _n(np.cross(up_c, nq))
        vv = np.cross(nq, uu)
        # heater-shield escutcheon with the tower on it
        esc = Func(lambda X, Y, Z: _heater(X, Y, Z, q + nq * 0.05, uu, vv, nq, 1.5, 1.9, config.fdm_pick(0.18, 0.45)),
                   q - 2.5, q + 2.5)
        f.add(esc, k=0.05)
        tower(f, q + vv * 0.35 + nq * config.fdm_pick(0.2, 0.42), uu, vv, nq, sc=1.2, t=0.14)
    # ---- belt over the tabard, buckle, pouch on the right hip
    wc = np.array([pel[0], pel[1], z_belt])
    belt = surface_ring(f, wc, (0, 0, 1.0), (0, -1.0, 0), 0.4, n=44, out=0.1)
    add_strap(f, belt, wc, config.fdm_min(0.75 * s, 1.3), config.fdm_min(0.36 * s, 1.0), k=0.1)
    if belt:
        front = min(belt, key=lambda q_: q_[1])
        nq = grad(f, front)
        uu = _n(np.cross((0, 0, 1.0), nq))
        Mb = np.stack([uu, np.cross(nq, uu), nq], 1)
        f.add(Box(front + nq * 0.22, (0.55, 0.5, config.fdm_min(0.18, 0.5)), 0.1, Mb), k=0.05)
        f.sub(Box(front + nq * 0.42, (0.3, 0.27, 0.2), 0.05, Mb), k=0.03)
        side = max(belt, key=lambda q_: q_ @ _n(np.array([-1.0, 0.2, 0])))
        nq = grad(f, side)
        pc = side + nq * 0.6 - np.array([0, 0, 1.0])
        M = _basis(nq, (0, 0, 1.0))
        f.add(Box(pc, (0.95, 0.6, 0.85), 0.35, M[:, [0, 2, 1]]), k=0.15)  # pouch
        f.add(Box(pc + nq * 0.55 + np.array([0, 0, 0.45]), (0.98, config.fdm_min(0.15, 0.5), 0.5), 0.12, M[:, [0, 2, 1]]), k=0.05)  # flap
        f.add(Sphere(pc + nq * 0.72 + np.array([0, 0, 0.05]), rf(0.18)), k=0.03)
    # ---- head, face, kettle hat
    for op, q_, k in hb + hd:
        q_.pad = max(q_.pad, 0.5)
        f.apply(q_, op, k)
    for op, q_, k in face + helm + helm_det:
        f.apply(q_, op, k)
    # ---- spear, fists, shield
    INFO["spear_tip"] = float(spear(f, B, ax_s, (1.0, -0.3, 0.0), (T_est - B) @ ax_s, rs)[2] - H)
    for op, q_, k in fb_r + fd_r + fb_l + fd_l:
        f.apply(q_, op, k)
    el = J[("elbow", 1)]
    fa = _n(lh - el)
    sc = lh + sh_n * 1.25 - fa * 1.0
    M, Rs, t = shield(f, sc, sh_n, (0, 0, 1.0), seed)
    # arm straps (enarmes) behind the shield round the forearm
    for tt in (0.25, 0.7):
        cpt = lerp(el, lh, tt)
        f.add(Torus(cpt, fa, 0.95 * s, rf(0.22)), k=0.05)
        back = sc - sh_n * t / 2
        tube(f, [cpt + sh_n * 0.8, back + (cpt - back) - sh_n * ((cpt - back) @ sh_n) + sh_n * 0.05], rf(0.25), k=0.06)
    guard_extras(f, J, skirt, z_belt, tab_t, seed)
    for op, q_, k in props:
        f.apply(q_, op, k)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    base, _ = textured_base(D, "cobblestone", seed=seed)
    return base + m_body


def guard_extras(f, J, skirt, z_belt, tab_t, seed):
    """Back crest and centre seam on the tabard, a sheathed knife on the belt, hose wrinkles at the ankles."""
    s, Rc = J["s"], J["Rc"]
    pel = J["pelvis"]
    rf = config.r_feature
    up = np.array([0, 0, 1.0])
    bkd = np.array([0, 1.0, 0])
    # crest on the back panel, below the shoulder blades
    q = f.surface_point(J["chest"] + Rc @ (np.array([0, 0.5, -0.9]) * s), bkd, t_max=8.0)
    if q is not None:
        nq = grad(f, q)
        uu = _n(np.cross(nq, up))
        vv = np.cross(nq, uu)
        if vv[2] < 0:
            vv = -vv
        esc = Func(lambda X, Y, Z: _heater(X, Y, Z, q + nq * 0.05, uu, vv, nq, 1.5, 1.9, config.fdm_pick(0.18, 0.45)), q - 2.5, q + 2.5)
        f.add(esc, k=0.05)
        tower(f, q + vv * 0.35 + nq * config.fdm_pick(0.2, 0.42), uu, vv, nq, sc=1.2, t=0.14)
    if not config.FDM:  # centre seam down the lower back panel
        seam = []
        for z in np.linspace(z_belt - 0.9, skirt.zb + 1.6, 8):
            qq = f.surface_point(np.array([pel[0], pel[1], z]), bkd, t_max=8.0)
            if qq is not None:
                seam.append(qq)
        for a_, b_ in zip(seam[:-1], seam[1:]):
            f.sub(Cone(a_, b_, 0.12), k=0.06)
    # sheathed knife on his left hip, hilt forward, behind the shield
    if not config.FDM:
        d = _n(np.array([1.0, 0.35, 0]))
        q = f.surface_point(np.array([pel[0], pel[1], z_belt]), d, t_max=8.0)
        if q is not None:
            nq = grad(f, q)
            ax = _n(np.array([0.15, -0.35, -1.0]))
            top = q + nq * 0.45
            f.add(Cone(top, top + ax * 3.4, 0.48, 0.36), k=0.06)  # scabbard
            f.add(Sphere(top + ax * 3.45, 0.38), k=0.04)  # chape
            f.add(Cone(top - ax * 0.15 + nq * 0.02, top - ax * 1.45, 0.24, 0.27), k=0.04)  # grip
            f.add(Sphere(top - ax * 1.6, 0.32), k=0.04)  # pommel
            f.add(Ellipsoid(top - ax * 0.05, (0.62, 0.3, 0.2), _basis(ax, nq)), k=0.04)  # guard
    # hose wrinkles bunched over the ankles above the boot tops
    for sx in (-1, 1):
        kn, an = J[("knee", sx)], J[("ankle", sx)]
        ax = _n(kn - an)
        for t in ((0.17, 0.25) if not config.FDM else ()):
            c0 = an + (kn - an) * t
            ring = surface_ring(f, c0, ax, (0, -1.0, 0), 0.0, n=18, t_max=3.0)
            for a_, b_ in zip(ring, ring[1:] + ring[:1]):
                if np.linalg.norm(b_ - a_) < 1.0:
                    f.add(Cone(a_, b_, 0.13), k=0.06)


def base_props(H, seed):
    """A wooden tankard lying on its side and a loose, sunken cobble."""
    rf = config.r_feature
    ops = []
    c = np.array([5.6, -5.4, H + config.fdm_pick(0.85, 0.7)])
    ax = _n(np.array([0.85, -0.5, 0.0]))
    ops.append(("add", Cone(c - ax * 1.2, c + ax * 1.2, 1.1, 1.05), 0.45))  # staved body
    ops.append(("sub", Cone(c + ax * 0.75, c + ax * 1.6, 0.38), 0.08))  # mouth (0.5 mm wall stays above the minimum)
    for t in (-0.75, 0.75):
        ops.append(("add", Torus(c + ax * t, ax, 1.05 + 0.04 * -t, rf(0.18)), 0.04))  # hoops
    if not config.FDM:
        for a in np.radians(np.arange(0, 360, 36)):  # staves
            u, v = _basis(ax, (0, 0, 1.0))[:, 0], _basis(ax, (0, 0, 1.0))[:, 1]
            d = u * math.cos(a) + v * math.sin(a)
            ops.append(("sub", Cone(c - ax * 0.55 + d * 1.05, c + ax * 0.55 + d * 0.95, 0.05), 0.02))
    hn = _n(np.cross(ax, (0, 0, 1.0)))
    ops.append(("add", Torus(c + np.array([0, 0, 1.3]), hn, 0.62, config.fdm_pick(0.34, 0.55)), 0.06))  # handle, upward
    cc = np.array([-6.6, -4.8, H - 0.1])
    ops.append(("add", Ellipsoid(cc, (1.35, 1.0, 0.45), _basis((0, 0, 1.0), (0.6, -0.8, 0))), 0.2))  # loose cobble
    return ops


def _heater(X, Y, Z, c, u, v, n, w, hgt, t):
    """Heater-shield outline (flat top, curved sides to a point) raised t along n from c."""
    dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
    pu = dx * u[0] + dy * u[1] + dz * u[2]
    pv = dx * v[0] + dy * v[1] + dz * v[2]
    pw = dx * n[0] + dy * n[1] + dz * n[2]
    top = hgt * 0.45
    # width shrinks toward the point below
    frac = np.clip((top - pv) / hgt, 0.0, 1.0)
    half = w * 0.5 * np.sqrt(np.clip(1 - frac ** 2.2, 0.0, 1.0))
    d2 = np.maximum(np.maximum(np.abs(pu) - half, pv - top), (top - hgt) - pv)
    dw = np.abs(pw) - t / 2
    return np.maximum(d2, dw)


def measure_height(m):
    """Crown of the skull above the base top (the kettle hat rises about 1 mm above it)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/town_guard_spear.py",
#  "items": [
#   {"id": "detail:town_guard_spear", "name": "Town Guard (spear)", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/town_guard_spear.jpg", "hp": 11, "armor_class": 16, "challenge": 0.125, "stat_block": "Guard (SRD 5.1)", "engraved": "HP 11 (Guard)",
#    "tags": {
#     "armor": ["padded"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["coast", "desert", "forest", "grassland", "hills", "mountain", "urban"],
#     "features": ["boots", "ears", "helm", "moustache", "stubble"],
#     "gear": ["belt", "pouch", "round shield", "tabard", "tankard"],
#     "pose": ["at attention"],
#     "race": ["human"],
#     "role": ["guard"],
#     "weapons": ["knife", "spear"]}}
#  ]}
# ///
