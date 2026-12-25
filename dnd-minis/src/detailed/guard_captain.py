"""Guard Captain (#42), Medium, 25 mm base: a veteran captain of the watch standing square, chest out and
chin up, his right hand resting on the pommel of a longsword whose point is planted on the flagstones in
front of him, his left fist on his belt.

Helm: an open-faced helm (a rounded skull, a brow band riveted round it, hinged cheek plates down the
sides of the face, a flared neck guard) with a tall arched comb crest whose top is roped; the whole face
shows. Face: a lined, weathered face with a heavy brow, a broken nose, a scar running from the brow
across the left eye to the cheek and a short, cropped beard with a moustache. Armour: a breastplate with
a medial ridge and engraved borders (double lines round the neck and arm openings and down the sides,
a vine scroll on each side of the chest and a sunburst over the sternum), three fauld lames and two
tassets over a padded skirt, pauldrons of a dome and three lames, vambraces and couters, knee cops and
boots. Cloak: hanging from the shoulders down the back almost to the ground, a rolled collar over the
pauldrons, tubular folds and a heavy hem, gathered at a round clasp (a boss in a beaded rim) on the
right collarbone. Sword: a longsword with a bevelled blade and fuller, a cross-guard with flared
quillons, a wrapped grip and a wheel pommel. Belt with a buckle and a dagger on the right hip.
Flagstone base.

Realism pass: a naturalistic, aged head under the helm (open eyes under lids, crow's feet, nasolabial
folds) keeps the broken nose, scar and cropped beard. A rank sash crosses the breastplate from the
right shoulder to the left hip, gathered in a knot there with two fringed tails. The cloak hangs in
deeper tubular folds down the back with an embroidered border band (running stitch and a lozenge
chain) above the heavy hem. Prick spurs strapped round the heels of the boots. Base: a watch lantern
(pierced cap, ring handle, horn panes in a frame) standing on the flagstones. FDM leaves the spur
straps off.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere
from detailed.arms import Plate, longsword
from detailed.biped import grad, lerp, tube
from detailed.canine import _basis, _n
from detailed.folk import Dress, Torus, cloth_noise
from detailed.goblin import texture
from detailed.goblin_boss import Disc
from detailed.bandit_kit import head_ops as natural_head_ops
from detailed.human import (Inter, Plane, Skirt, Union, add_strap, arm_ops, boot_ops, fist_ops, leg_ops,
                            sleeve_folds, solve_pose, surface_ring, torso_ops)

META = {"name": "Guard Captain", "diam": 25.0, "size": "M", "height": 31.0, "color": (128, 122, 116)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "guard captain",
        "weapons": ["longsword", "dagger"], "gear": ["belt", "sash", "spurs", "lantern"], "armor": "mixed",
        "features": ["helm", "beard", "moustache", "scar", "cloak", "boots", "embroidery"], "pose": "standing"}
INFO = {}
CROWN = 31.0
SWORD_TIP = (-1.7, -5.7)
SWORD_AX = (-0.06, 0.12, 1.0)
BLADE = 12.6


def sword_frame(H):
    ax = _n(SWORD_AX)
    tip = np.array([SWORD_TIP[0], SWORD_TIP[1], H + 0.05])
    return tip, ax, tip + ax * (BLADE + 0.9 + 1.9)  # grip just under the pommel


def pose(H):
    s = 1.04
    g = H - 0.15
    za = g + 1.35 * s
    _t, _a, grip = sword_frame(H)
    p = {"scale": s, "pelvis": (0.0, 0.7, 0.0), "pelvis_rot": (-3, 0, 3), "chest_rot": (-7, 0, -3),
         "head_rot": (-8, 0, -6),
         "ankle": {1: (2.5, 0.8, za), -1: (-2.4, 0.4, za)},
         "toe": {1: (0.45, -1.0, 0), -1: (-0.4, -1.0, 0)},
         "knee_pole": {1: (0.3, -1.0, 0.0), -1: (-0.3, -1.0, 0.0)},
         "hand": {1: (4.6, 0.3, H + 15.2), -1: tuple(grip)},
         "elbow_pole": {1: (1.0, 0.7, 0.0), -1: (-1.0, 0.6, -0.5)}}
    J0 = solve_pose(p)
    p["pelvis"] = (0.0, 0.7, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    return p, g


# ------------------------------------------------------------------ head
def face_ops(J, P, seed):
    """Weathered face, heavy brow, broken nose, scar, cropped beard and moustache. Returns ops."""
    s, R = J["hs"], J["Rh"]
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    ops = [("add", E((0, -1.98, 0.48), (1.35, 0.38, 0.3)), 0.3),  # heavy brow
           ("add", Sphere(P((-0.05, -2.45, -0.3)), 0.2 * s), 0.1),  # the break
           ("add", E((0, -1.25, -1.65), (1.62, 1.2, 1.0)), 0.4),  # square jaw
           # cropped beard: a mass over the jaw and chin
           ("add", E((0, -1.55, -2.0), (1.55, 0.95, 0.85)), 0.35),
           ("add", E((0, -0.9, -2.2), (1.75, 1.2, 0.8)), 0.4)]
    for sx in (-1, 1):
        ops.append(("add", E((sx * 1.3, -1.05, -1.25), (0.5, 0.75, 0.85)), 0.3))  # beard over the cheeks
        ops.append(("sub", Cone(P((sx * 0.55, -2.25, -0.85)), P((sx * 1.05, -2.0, -1.45)), 0.06 * s), 0.04))  # nasolabial lines
        ops.append(("add", Cone(P((sx * 0.08, -2.62, -1.15)), P((sx * 0.7, -2.42, -1.42)), rf(0.2 * s), rf(0.16 * s)), 0.08))  # moustache
        ops.append(("add", Cone(P((sx * 0.7, -2.42, -1.42)), P((sx * 0.85, -2.3, -1.85)), rf(0.16 * s)), 0.08))
    pts = [P((x, -2.32 + 0.1 * x * x, -1.62)) for x in np.linspace(-0.45, 0.45, 5)]
    ops += [("sub", Cone(a, b, 0.07 * s), 0.04) for a, b in zip(pts[:-1], pts[1:])]  # mouth line in the beard
    for z in (0.95, 1.2):
        pts = [P((x, -2.0 + 0.18 * x * x, z)) for x in np.linspace(-0.8, 0.8, 6)]
        ops += [("sub", Cone(a, b, 0.05 * s), 0.03) for a, b in zip(pts[:-1], pts[1:])]
    # scar: from the brow across the left eye to the cheek, a groove with a raised edge
    sc = [P((0.25, -2.12, 0.85)), P((0.55, -2.2, 0.35)), P((0.75, -2.15, -0.45)), P((1.0, -1.95, -0.95))]
    ops += [("add", Cone(a, b, rf(0.13 * s)), 0.05) for a, b in zip(sc[:-1], sc[1:])]
    ops += [("sub", Cone(a + R @ np.array([0, -0.12, 0]) * s, b + R @ np.array([0, -0.12, 0]) * s, 0.07 * s), 0.03)
            for a, b in zip(sc[:-1], sc[1:])]
    return ops


def helm_ops(J, P):
    """Open-faced helm with cheek plates, neck guard and an arched comb crest. Returns ops."""
    s, R = J["hs"], J["Rh"]
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    skull = Union([E((0, 0.25, 0.45), (2.35, 2.6, 2.45)),
                   E((0, 1.6, -0.85), (2.4, 1.6, 1.25))], k=0.6 * s)  # neck guard
    keep = Plane(P((0, 0, 0.62)), R @ -_n(np.array([0, 0.42, 1.0])))  # brow edge high at the front
    cap = Inter(skull, keep, config.fdm_pick(0.06, 0.25) * s)
    ops = [("add", cap, 0.08)]
    up = R @ np.array([0, 0, 1.0])
    # brow band and rivets
    band = [P((math.sin(a) * 2.38, -math.cos(a) * 2.62 + 0.25, 0.62 + 0.42 * (math.cos(a) * 2.62 - 0.25) * 1.0))
            for a in np.linspace(-1.7, 1.7, 15)]
    ops += [("add", Cone(a, b, rf(0.3 * s)), 0.08) for a, b in zip(band[:-1], band[1:])]
    for i in (1, 4, 7, 10, 13):
        ops.append(("add", Sphere(band[i] + (band[i] - P((0, 0.25, 0.62))) * 0.08, rf(0.24 * s)), 0.04))
    # cheek plates hinged at the band in front of the ears, ending at the jaw
    for sx in (-1, 1):
        u = R @ np.array([0, -1.0, -0.35])
        v = R @ np.array([0, 0.35, -1.0])
        c = P((sx * 1.82, -0.75, 0.05))
        nrm_side = R @ _n(np.array([sx * 1.0, -0.45, 0]))
        uu = _n(np.cross(nrm_side, R @ np.array([0, 0, 1.0])))
        vv = np.cross(nrm_side, uu)
        poly = [(-0.75, 0.4), (0.8, 0.4), (0.95, -0.9), (0.45, -2.1), (-0.3, -2.2), (-0.8, -1.0)]
        poly = [(a * s, b * s) for a, b in poly]
        ops.append(("add", Plate(c, uu, vv, poly, config.fdm_pick(0.62, 1.1), rr=0.18), 0.12))
        ops.append(("add", Sphere(c + vv * 0.0 + nrm_side * 0.3, rf(0.26 * s)), 0.04))  # hinge rivet
    # comb crest: an arched plate along the midline with a roped top edge
    side = R @ np.array([1.0, 0, 0])
    fwd = R @ np.array([0, -1.0, 0])
    c0 = P((0, 0.2, 1.6))
    pts = []
    for a in np.linspace(-1.25, 1.35, 15):
        pts.append(c0 + (fwd * -math.sin(a) * 2.75 + up * math.cos(a) * 2.0) * s * 1.0 + up * 0.75 * s * math.cos(a * 0.9))
    lower = [c0 + (fwd * -math.sin(a) * 2.3 + up * math.cos(a) * 1.15) * s for a in np.linspace(-1.25, 1.35, 15)]
    poly = [((q - c0) @ -fwd, (q - c0) @ up) for q in pts] + [((q - c0) @ -fwd, (q - c0) @ up) for q in lower[::-1]]
    ops.append(("add", Plate(c0, -fwd, up, poly, config.fdm_pick(0.62, 1.1), rr=0.2), 0.15))
    ops += [("add", Cone(a, b, rf(0.42 * s)), 0.1) for a, b in zip(pts[:-1], pts[1:])]
    if not config.FDM:  # roping: slanted grooves along the top roll
        for a_, b_ in zip(pts[:-1], pts[1:]):
            for t in (0.25, 0.75):
                q = lerp(a_, b_, t)
                d = _n(b_ - a_)
                ops.append(("sub", Cone(q - side * 0.6 + d * 0.25, q + side * 0.6 - d * 0.25, 0.06), 0.03))
    return ops


# ------------------------------------------------------------------ engraving
def groove_path(f, pts, r=0.06, k=0.03):
    """Engraved line through surface points (sunk slightly)."""
    q = [p - grad(f, p) * 0.03 for p in pts]
    for a, b in zip(q[:-1], q[1:]):
        if np.linalg.norm(b - a) < 1.5:
            f.sub(Cone(a, b, r), k=k)


def project(f, o, d, t_max=6.0):
    q = f.surface_point(o, d, t_max=t_max)
    return q


# ------------------------------------------------------------------ model
def build(seed=42):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.125)
    p, g = pose(H)
    J = solve_pose(p)
    s = J["s"]
    hs, Rh, Rc, Rp = J["hs"], J["Rh"], J["Rc"], J["Rp"]
    pel = J["pelvis"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    Pp = lambda q: pel + Rp @ (np.asarray(q, float) * s)
    ops, det = [], []
    ops += torso_ops(J, chest_mul=1.08)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.12)
        ops += leg_ops(J, sx, trouser=1.0)
        b, d = boot_ops(J, sx, cuff=True, top=0.45, ground=g)
        ops += b
        det += d
    hb, hd, P = natural_head_ops(J, ears=False, hair=None, jaw=1.05, age=1.0)
    face = face_ops(J, P, seed)
    helm = helm_ops(J, P)
    zt = pel[2] + 1.0 * s
    skirt = Dress((pel[0], pel[1] + 0.05, 0), 3.15 * s, 2.5 * s, zt, J[("knee", 1)][2] + 0.6, flare=0.24,
                  folds=(0.2, 12), hem_amp=0.15, bead=config.fdm_pick(0.3, 0.55), seed=seed)
    z_sh = J["chest"][2] + 2.6 * s
    cloak = Skirt((pel[0], pel[1] + 0.9, 0), 4.1 * s, 2.9 * s, z_sh, g + 1.6, config.fdm_pick(0.95, 1.5),
                  flare=0.17, open0=1.2, open1=1.35, folds=(config.fdm_pick(0.32, 0.3), 13), hem_amp=0.3, vent=0.0)
    # ---- hands: right on the sword grip under the pommel, left fist on the belt
    tip, sax, grip = sword_frame(H)
    rh = J[("hand", -1)]
    fb_r, fd_r = fist_ops(rh, sax, (-0.7, -0.7, 0.1), s=s, rh=config.r_haft(0.45))
    lh = J[("hand", 1)]
    fb_l, fd_l = fist_ops(lh, (0, 0, 1.0), (0.7, 0.7, 0.0), s=s, rh=0.35)
    props = base_props(H, seed)
    allops = ops + det + hb + hd + face + helm + [("add", skirt, 0), ("add", cloak, 0)] + fb_r + fb_l + props
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.2, np.max(his, 0) + 1.2
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    lo[2] = max(lo[2], H - 1.0)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)
    for op, q, k in det:
        f.apply(q, op, k)
    f.apply(skirt, "add", 0.3)
    cloth_noise(f, J, seed, amp=0.035, cell=1.3, keep_clear=[(J["head"], 3.2 * hs)])
    up_c = Rc @ np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    # ---- breastplate: a smooth shell with a medial ridge and a flared lower edge
    f.add(Ellipsoid(Pc((0, -0.05, -0.35)), np.array([3.55, 2.62, 3.25]) * s, Rc), k=0.5)
    f.add(Ellipsoid(Pp((0, -0.25, 2.45)), np.array([3.2, 2.5, 1.9]) * s, Rp), k=0.6)
    ridge = []
    for z in np.linspace(2.0, -4.6, 10):
        q = f.surface_point(Pc((0, 0.2, z)), fwd_c, t_max=7.0)
        if q is not None:
            ridge.append(q)
    tube(f, ridge, config.r_feature(0.32), k=0.35)
    # backplate seam at the sides
    if not config.FDM:
        for sx in (-1, 1):
            pts = [project(f, Pc((0, 0.3, z)), Rc @ np.array([sx * 1.0, 0.1, 0])) for z in np.linspace(1.2, -4.5, 9)]
            groove_path(f, [q for q in pts if q is not None], r=0.08)
    # neck and arm openings: rolled edges
    neck = surface_ring(f, J["neck"] - up_c * 0.75 * s, _n(up_c + fwd_c * 0.2), fwd_c, 0.25, n=30, t_max=5.0)
    for a_, b_ in zip(neck, neck[1:] + neck[:1]):
        if np.linalg.norm(b_ - a_) < 2.0:
            f.add(Cone(a_, b_, config.r_feature(0.36)), k=0.15)
    # engraving (resin only, FDM keeps the borders as broader grooves)
    eng_r = config.fdm_pick(0.065, 0.0)
    if eng_r:
        for off in (0.55, 0.85):  # double border lines under the neck roll
            ring = surface_ring(f, J["neck"] - up_c * (0.75 + off) * s, _n(up_c + fwd_c * 0.2), fwd_c, 0.0, n=26,
                                t_max=6.0, arc=(-1.35, 1.35))
            groove_path(f, ring, r=eng_r)
        for sx in (-1, 1):
            for off in (0.4, 0.7):  # down the front edges toward the arm openings
                pts = [project(f, Pc((sx * (2.5 - off - 0.1 * (z + 4)), 0.1, z)), _n(fwd_c + Rc @ np.array([sx * 0.4, 0, 0])))
                       for z in np.linspace(1.6, -4.0, 10)]
                groove_path(f, [q for q in pts if q is not None], r=eng_r)
            # vine scroll: a wavy stem with curls on each side of the chest
            stem = []
            for t in np.linspace(0, 1, 16):
                z = 1.2 - 4.6 * t
                x = sx * (1.25 + 0.3 * math.sin(t * 2 * math.pi * 1.5))
                q = project(f, Pc((x, 0.1, z)), fwd_c)
                if q is not None:
                    stem.append(q)
            groove_path(f, stem, r=eng_r)
            for j, t in enumerate((0.15, 0.45, 0.75)):
                z0 = 1.2 - 4.6 * t
                x0 = sx * (1.25 + 0.3 * math.sin(t * 3 * math.pi))
                curl = []
                for a in np.linspace(0, 1.6 * math.pi, 9):
                    rr = 0.5 * (1 - a / (2.2 * math.pi))
                    xx = x0 + sx * (0.25 + rr * math.cos(a)) * (1 if j % 2 else -1)
                    q = project(f, Pc((xx, 0.1, z0 + rr * math.sin(a))), fwd_c)
                    if q is not None:
                        curl.append(q)
                groove_path(f, curl, r=eng_r * 0.9)
        # sunburst over the sternum
        c = project(f, Pc((0, 0.1, 0.4)), fwd_c)
        if c is not None:
            nq = grad(f, c)
            uu = _n(np.cross(up_c, nq))
            vv = np.cross(nq, uu)
            ring = [project(f, Pc((0, 0.1, 0.4)) + (uu * math.cos(a) + vv * math.sin(a)) * 0.75, fwd_c) for a in np.linspace(0, 2 * math.pi, 13)]
            groove_path(f, [q for q in ring if q is not None], r=eng_r)
            for a in np.linspace(0, 2 * math.pi, 12, endpoint=False):
                d = uu * math.cos(a) + vv * math.sin(a)
                ray = [project(f, Pc((0, 0.1, 0.4)) + d * r_, fwd_c) for r_ in (1.0, 1.4, 1.75 + 0.25 * (int(a * 1.9) % 2))]
                groove_path(f, [q for q in ray if q is not None], r=eng_r)
    # ---- faulds and tassets
    for k_ in range(3):
        z = pel[2] + (1.15 - 0.62 * k_) * s
        rg = surface_ring(f, np.array([pel[0], pel[1], z]), (0, 0, 1.0), (0, -1.0, 0), 0.3, n=40, out=0.12 + 0.05 * k_)
        add_strap(f, rg, np.array([pel[0], pel[1], z]), config.fdm_min(0.6 * s, 1.2), config.fdm_min(0.36, 1.0), k=0.1)
    for sx in (-1, 1):
        hp, kn = J[("hip", sx)], J[("knee", sx)]
        ax = _n(kn - hp)
        q = f.surface_point(lerp(hp, kn, 0.18) + np.array([0, 0, 0.6]), _n(np.array([sx * 0.35, -1.0, 0])), t_max=7.0)
        if q is not None:
            nq = grad(f, q)
            uu = _n(np.cross(ax, nq))
            for k_ in range(3):
                c = q + nq * 0.25 - ax * (0.0 - 0.95 * k_) * s - np.array([0, 0, 0.0])
                f.add(Box(c, (1.25 * s - 0.08 * k_, 0.5, config.fdm_min(0.3, 0.9)), 0.15, np.stack([uu, ax, nq], 1)), k=0.08)
                f.add(Sphere(c + nq * 0.18 + ax * 0.15, config.r_feature(0.2)), k=0.04)
    # belt and buckle, dagger on the right hip
    wc = np.array([pel[0], pel[1], pel[2] + 1.75 * s])
    belt = surface_ring(f, wc, (0, 0, 1.0), (0, -1.0, 0), 0.4, n=44, out=0.1)
    add_strap(f, belt, wc, config.fdm_min(0.72 * s, 1.3), config.fdm_min(0.38 * s, 1.0), k=0.1)
    if belt:
        front = min(belt, key=lambda q: q[1])
        nq = grad(f, front)
        uu = _n(np.cross((0, 0, 1.0), nq))
        Mb = np.stack([uu, np.cross(nq, uu), nq], 1)
        f.add(Box(front + nq * 0.22, (0.62, 0.55, config.fdm_min(0.2, 0.5)), 0.12, Mb), k=0.05)
        f.sub(Box(front + nq * 0.44, (0.38, 0.3, 0.2), 0.06, Mb), k=0.03)
        side = max(belt, key=lambda q: q @ _n(np.array([-1.0, 0.35, 0])))
        nq = grad(f, side)
        dd = _n(np.array([-0.25, 0.3, -1.0]))
        top = side + nq * 0.55
        tube(f, [top, top + dd * 4.2], [0.5, 0.36], k=0.05)  # sheath
        f.add(Cone(top - dd * 0.2, top - dd * 1.8, 0.33), k=0.04)  # grip
        f.add(Sphere(top - dd * 2.05, 0.45), k=0.05)
        f.add(Cone(top - _n(np.cross(dd, nq)) * 0.9, top + _n(np.cross(dd, nq)) * 0.9, config.r_feature(0.28)), k=0.05)
    # ---- pauldrons, vambraces, couters, knee cops
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(el - sh)
        out = _n(Rc @ np.array([sx * 1.0, 0, 0.5]))
        f.add(Ellipsoid(sh + out * 0.3 * s + up_c * 0.25, np.array([1.95, 2.0, 1.25]) * s, _basis(out, fwd_c)), k=0.3)
        for k_ in range(3):
            c0 = sh + ax * (0.95 + 0.7 * k_) * s + out * 0.15
            f.add(Cone(c0 - ax * 0.3, c0 + ax * 0.36, (1.55 - 0.1 * k_) * s, (1.48 - 0.1 * k_) * s), k=0.06)
            if not config.FDM:
                f.sub(Torus(c0 + ax * 0.36, ax, (1.48 - 0.1 * k_) * s + 0.02, 0.07), k=0.03)
        f.add(Torus(sh + out * 0.3 * s + up_c * 0.25 + out * 1.0 * s, out, 1.2 * s, config.r_feature(0.22)), k=0.08)
        axf = _n(wr - el)
        f.add(Cone(el + axf * 0.6, wr - axf * 0.1, 0.88 * s, 0.8 * s), k=0.2)
        f.add(Cone(wr - axf * 0.35, wr + axf * 0.15, 0.84 * s, 0.98 * s), k=0.06)
        f.add(Sphere(el + _n(np.cross(axf, ax) if np.linalg.norm(np.cross(axf, ax)) > 0.1 else out) * 0.0, 1.05 * s), k=0.2)  # couter
        kn = J[("knee", sx)]
        kfw = _n(np.array([J[("toe", sx)][0], J[("toe", sx)][1], 0.0]))
        f.add(Ellipsoid(kn + kfw * 0.6 * s, np.array([1.1, 0.62, 1.1]) * s, _basis(kfw, (0, 0, 1.0))[:, [0, 2, 1]]), k=0.15)
        f.add(Ellipsoid(kn + kfw * 0.2 * s + np.array([0.85 * sx, 0, 0]) * s, np.array([0.45, 0.78, 0.78]) * s), k=0.2)
    # ---- cloak: behind, from the shoulders; a rolled collar; the clasp on the right collarbone
    f.apply(cloak, "add", 0.3)
    col = []
    for a in np.linspace(-1.95, 1.95, 17):
        col.append(Pc((math.sin(a) * 4.0, 0.45 + math.cos(a) * 2.1, 2.55 - 0.15 * abs(a))))
    for a_, b_ in zip(col[:-1], col[1:]):
        f.add(Cone(a_, b_, 0.72 * s), k=0.35)
    # the cloak's right front corner drawn up to the clasp, a fold running down from it
    clasp = project(f, Pc((-1.9, 0.0, 2.05)), _n(fwd_c + up_c * 0.35), t_max=7.0)
    if clasp is not None:
        nq = grad(f, clasp)
        tube(f, [col[0], lerp(col[0], clasp, 0.5) + nq * 0.3, clasp], [0.62 * s, 0.55 * s, 0.5 * s], k=0.25)
        tube(f, [col[-1], col[-1] + fwd_c * 0.8 - up_c * 0.5], [0.62 * s, 0.5 * s], k=0.25)
        f.add(Disc(clasp + nq * 0.25, nq, 0.95, config.fdm_pick(0.45, 0.8), rr=0.15), k=0.06)
        f.add(Torus(clasp + nq * 0.45, nq, 0.82, config.r_feature(0.14)), k=0.04)
        f.add(Sphere(clasp + nq * 0.45, 0.48), k=0.05)
        uu = _n(np.cross(up_c, nq))
        vv = np.cross(nq, uu)
        if not config.FDM:
            for a in np.radians(np.arange(0, 360, 36)):
                f.add(Sphere(clasp + nq * 0.48 + (uu * math.cos(a) + vv * math.sin(a)) * 0.82, 0.15), k=0.03)
    # heavy hem: a bead along the bottom of the cloak
    hem = []
    for a in np.radians(np.arange(-180, 181, 10)):
        if abs(a) < cloak.o1 + 0.03:
            continue
        d = np.array([math.sin(a), -math.cos(a), 0.0])
        q = f.surface_point(np.array([pel[0], pel[1] + 0.9, cloak.zb + 0.35 + 0.3 * math.sin(round(13 / 2) * a + 1.3)]), d, t_max=10.0)
        if q is not None:
            hem.append(q)
    for a_, b_ in zip(hem[:-1], hem[1:]):
        if np.linalg.norm(b_ - a_) < 2.5:
            f.add(Cone(a_, b_, config.fdm_pick(0.55, 0.8)), k=0.25)
    texture(f, lambda X: (X[:, 1] > pel[1] + 1.2) & (X[:, 2] < z_sh), config.fdm_pick(0.03, 0.0), 0.3, seed + 3, stretch=(1.0, 1.0, 0.35))
    captain_extras(f, J, cloak, z_sh, seed)
    for op, q, k in props:
        f.apply(q, op, k)
    # ---- head, face, helm
    for op, q, k in hb + hd:
        q.pad = max(q.pad, 0.5)
        f.apply(q, op, k)
    for op, q, k in face:
        f.apply(q, op, k)
    if not config.FDM:  # cropped beard texture
        C = J["head"]

        def beard(X):
            ql = (X - C) @ Rh / hs
            return (ql[:, 1] < -0.4) & (ql[:, 2] < -1.0) & (ql[:, 2] > -3.0)
        texture(f, beard, 0.06, 0.13, seed + 6, stretch=(1.0, 1.0, 0.45), band=0.25)
    for op, q, k in helm:
        f.apply(q, op, k)
    # ---- sword and hands
    g_, gc, pc = longsword(f, tip, sax, (0.25, -1.0, 0.0), blade=BLADE, grip=2.6)
    INFO["pommel"] = float(pc[2] - H)
    for op, q, k in fb_r + fd_r + fb_l + fd_l:
        f.apply(q, op, k)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + m_body


def captain_extras(f, J, cloak, z_sh, seed):
    s, Rc, Rp = J["s"], J["Rc"], J["Rp"]
    rf = config.r_feature
    up = np.array([0, 0, 1.0])
    pel = J["pelvis"]
    fwd_c = Rc @ np.array([0, -1.0, 0])
    # ---- rank sash: from the right shoulder across the breastplate to the left hip
    a0 = J[("sh", -1)] + Rc @ (np.array([0.9, 0, 0.6]) * s)
    a1 = pel + Rp @ (np.array([2.1, -0.2, 1.3]) * s)
    pts = []
    for t in np.linspace(0, 1, 16):
        o = lerp(a0, a1, t)
        o = o + Rc @ np.array([0, 2.5, 0]) * s  # cast from behind the surface outward
        q = f.surface_point(o, fwd_c, t_max=9.0)
        if q is not None:
            pts.append(q + grad(f, q) * 0.12)
    ctr = J["chest"] + Rc @ (np.array([0, 1.5, -1.0]) * s)
    add_strap(f, pts, ctr, 1.5 * s, config.fdm_min(0.62, 0.9), closed=False, k=0.12)
    if not config.FDM:
        for a_, b_ in zip(pts[:-1], pts[1:]):  # a crease along the sash
            f.sub(Cone(a_ + grad(f, a_) * 0.15, b_ + grad(f, b_) * 0.15, 0.06), k=0.03)
    if pts:
        kn = pts[-1]
        nq = grad(f, kn)
        f.add(Ellipsoid(kn + nq * 0.35, np.array([0.8, 0.7, 0.65]), _basis(nq, up)), k=0.2)  # knot
        for sg, L in ((-1, 3.2), (1, 2.6)):  # two tails hanging from the knot, fringed at the ends
            side = _n(np.cross(up, nq))
            e = kn + nq * 0.45 + side * sg * 0.35 - up * L
            f.add(Box((kn + nq * 0.4 + e) / 2 - up * 0.2, np.array([0.6, config.fdm_min(0.42, 0.55), L / 2]), 0.2,
                      np.stack([side, nq, up], 1)), k=0.1)
            for x in np.linspace(-0.3, 0.3, 3):
                f.add(Cone(e - up * 0.15 + side * x, e - up * 0.85 + side * x, config.fdm_pick(0.38, 0.45), config.fdm_pick(0.36, 0.45)), k=0.06)
    # ---- cloak: deeper tubular folds down the back, an embroidered band above the hem
    for i, a in enumerate(math.pi + np.radians(np.linspace(-60, 60, 9))):  # every other line is a ridge
        d = np.array([math.sin(a), -math.cos(a), 0.0])
        line = []
        for z in np.linspace(z_sh - 3.0, cloak.zb + 1.4, 16):
            q = f.surface_point(np.array([pel[0], pel[1] + 0.9, z]), d, t_max=10.0)
            if q is not None:
                line.append(q)
        if len(line) < 3:
            continue
        if i % 2:  # ridge: a tube swelling toward the hem
            rr = [0.3 + 0.12 * j / (len(line) - 1) for j in range(len(line))]
            # one hard union of the segments, blended into the cloak as a whole (blending each
            # segment separately swells every joint into a bead)
            f.add(Union([Cone(line[j], line[j + 1], rr[j], rr[j + 1]) for j in range(len(line) - 1)], k=0.0), k=0.45)
    if not config.FDM:
        for dz, kind in ((1.3, "run"), (1.75, "lozenge"), (2.2, "run")):
            band = []
            for a in np.radians(np.arange(-180, 181, 4)):
                if abs(a) < cloak.o1 + 0.08:
                    continue
                d = np.array([math.sin(a), -math.cos(a), 0.0])
                q = f.surface_point(np.array([pel[0], pel[1] + 0.9, cloak.zb + dz]), d, t_max=10.0)
                if q is not None:
                    band.append((q, d))
            for i, (q, d) in enumerate(band):
                if kind == "run":
                    if i % 2 == 0 and i + 1 < len(band) and np.linalg.norm(band[i + 1][0] - q) < 1.0:
                        f.sub(Cone(q - d * 0.03, band[i + 1][0] - d * 0.03, 0.06), k=0.02)
                elif i % 3 == 0:
                    tg = _n(np.cross(up, d))
                    for e0, e1 in ((up * 0.22, tg * 0.22), (tg * 0.22, -up * 0.22), (-up * 0.22, -tg * 0.22), (-tg * 0.22, up * 0.22)):
                        f.sub(Cone(q + e0 - d * 0.03, q + e1 - d * 0.03, 0.055), k=0.02)
    # ---- prick spurs: a strap round the heel, a neck and a spike behind it
    for sx in (-1, 1):
        an = J[("ankle", sx)]
        tdir = _n(np.array([J[("toe", sx)][0], J[("toe", sx)][1], 0.0]))
        c0 = an - up * 0.35 * s
        ring = surface_ring(f, c0, up, tdir, 0.0, n=18, t_max=3.5)
        if not config.FDM:  # FDM: the spur is moulded onto the heel without the thin strap
            add_strap(f, ring, c0, 0.4, 0.45, k=0.05)
        q = f.surface_point(c0, -tdir, t_max=3.5)
        if q is not None:
            f.add(Sphere(q, config.fdm_pick(0.36, 0.6)), k=config.fdm_pick(0.05, 0.15))
            f.add(Cone(q, q - tdir * 1.1 - up * 0.1, config.r_haft(0.3), config.r_haft(0.22)), k=0.04)
            f.add(Cone(q - tdir * 1.0, q - tdir * 1.45, config.r_haft(0.3), rf(0.2)), k=0.03)


def base_props(H, seed):
    """A watch lantern on the flagstones: base, four posts with horn panes, a pierced conical cap,
    a ring handle."""
    rf = config.r_feature
    ops = []
    c = np.array([6.6, -4.8, H])
    w = 1.05
    ops.append(("add", Box(c + np.array([0, 0, 0.22]), np.array([w + 0.15, w + 0.15, 0.22]), 0.1, np.eye(3)), 0.05))
    ops.append(("add", Box(c + np.array([0, 0, 1.6]), np.array([w - 0.12, w - 0.12, 1.2]), 0.1, np.eye(3)), 0.05))  # panes
    for x in (-w, w):
        for y in (-w, w):
            ops.append(("add", Cone(c + np.array([x, y, 0.3]), c + np.array([x, y, 2.9]), config.r_haft(0.22)), 0.04))  # posts
    ops.append(("add", Box(c + np.array([0, 0, 2.95]), np.array([w + 0.12, w + 0.12, 0.18]), 0.08, np.eye(3)), 0.05))
    ops.append(("add", Cone(c + np.array([0, 0, 3.0]), c + np.array([0, 0, 4.2]), w + 0.05, 0.3), 0.08))  # cap
    if not config.FDM:
        for a in np.radians(np.arange(0, 360, 45)):  # vent holes in the cap
            d = np.array([math.cos(a), math.sin(a), 0.0])
            ops.append(("sub", Sphere(c + np.array([0, 0, 3.45]) + d * 0.78, 0.13), 0.02))
        for i in range(4):  # window bars across the panes
            a = i * math.pi / 2
            n_ = np.array([math.cos(a), math.sin(a), 0.0])
            t_ = np.array([-n_[1], n_[0], 0.0])
            ops.append(("add", Cone(c + n_ * (w - 0.08) + t_ * (w - 0.1) + np.array([0, 0, 1.6]),
                                    c + n_ * (w - 0.08) - t_ * (w - 0.1) + np.array([0, 0, 1.6]), 0.3), 0.03))
    ops.append(("add", Torus(c + np.array([0, 0, 4.65]), (1.0, 0, 0), config.fdm_pick(0.5, 0.6), config.fdm_pick(0.32, 0.6)), config.fdm_pick(0.04, 0.12)))  # ring handle
    return ops


def measure_height(m):
    """Crown of the skull above the base top (the helm's crest rises above it)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/guard_captain.py",
#  "items": [
#   {"id": "detail:guard_captain", "name": "Guard Captain", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/guard_captain.jpg", "hp": 75, "armor_class": 18, "challenge": 4.0, "stat_block": "Guard Captain (SRD 5.2)", "engraved": "HP 75",
#    "tags": {
#     "armor": ["mixed"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["coast", "desert", "forest", "grassland", "hills", "mountain", "urban"],
#     "features": ["beard", "boots", "cloak", "embroidery", "helm", "moustache", "scar"],
#     "gear": ["belt", "lantern", "sash", "spurs"],
#     "pose": ["standing"],
#     "race": ["human"],
#     "role": ["guard captain"],
#     "weapons": ["dagger", "longsword"]}}
#  ]}
# ///
