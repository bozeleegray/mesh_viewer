"""Blacksmith (#36), Medium, 25 mm base: a dwarven smith at his anvil, a heavy hammer raised in his right
hand, his left hand holding a pair of tongs whose jaws grip the tang of a blade lying on the anvil face.

Dwarf proportions (stocky: a broad chest and shoulders, a big head, a wide, knee-bent stance). The arms
are kept short and close to the body (the right elbow tucked down and back under the raised hammer, the
left hand low in front), so neither arm is stretched under the dwarf scaling. Head: a broad face (heavy
brow, a big nose, a scowl), bushy brows, hair swept back under a twisted headband; a long beard worked
into two braids with bands, whose ends are tucked behind the apron bib. Body: bare, muscular arms
(deltoids, biceps, forearm muscles, leather wrist bracers), a thick leather apron from the chest to below
the knees with a stitched border, a pocket and burn marks (pits and scorched blisters), a neck strap and
waist ties crossing the bare back; trousers and heavy boots. Hammer: a wrapped haft and a square-faced
head with a cross peen. Tongs: two long reins hinged at a rivet, the jaws gripping the blade's tang.
Blade: a sword blank with a fuller (painted glowing). Anvil: a London-pattern anvil (horn, face, heel
with a hardy hole, waist and feet) standing on the base. Cobblestone base with a few scraps.

Realism pass: the naturalistic head of the bandit kit (open eyes under lids, nasolabial folds, crow's
feet, ears) with dwarven character kept: a broad, fleshy nose with nostril wings, a lower heavy brow, fine
strand-drawn brows knitted into a frown and forehead furrows. The lumpy curls give way to hair combed back
under the twisted headband with strand grooves, gathered at the nape. The beard is a single flowing mass
from the cheeks over the jaw with strand grooves running down it and a combed texture, a drooping
moustache with a parting groove, and two three-strand plaits (interleaved strands instead of stacked
lobes) bound with bands and tucked under the bib. He now wears a short-sleeved linen shirt under the
apron: cloth laid over the chest and back, sleeves ending in rolled cuffs above the bare, muscled forearms,
a collar band at the neck, armhole and yoke seams and drape folds down the back. Rivets fix the neck strap
to the bib. Base: a quench bucket (staves, two iron hoops, water inside) behind him and two horseshoes on
the cobbles. FDM leaves the hair and beard strand grooves, the beard texture, the shirt seams and folds and
the horseshoe nail holes off (they fall below 1 mm) and thickens the plait strands and cuffs.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Sphere
from detailed.biped import grad, lerp, tube
from detailed.canine import _basis, _n
from detailed.bandit_kit import garment_details, garment_ops
from detailed.bandit_kit import head_ops as natural_head_ops
from detailed.farmer import Frustum
from detailed.folk import Torus, cloth_noise
from detailed.goblin import texture
from detailed.human import (add_strap, two_bone, arm_ops, boot_ops, fist_ops, leg_ops, sleeve_folds, solve_pose,
                            surface_ring, torso_ops)

META = {"name": "Blacksmith", "diam": 25.0, "size": "M", "height": 23.0, "color": (120, 112, 104)}
TAGS = {"category": "npc", "race": "dwarf", "creature_type": "humanoid", "role": "blacksmith", "weapons": ["hammer"],
        "gear": ["tongs", "anvil", "apron", "sword blank", "shirt", "bucket", "horseshoes"], "armor": "none",
        "features": ["beard", "braids", "moustache", "boots", "muscular", "headband"], "pose": "hammer raised"}
INFO = {}
CROWN = 23.0
ANVIL = np.array([2.3, -6.9])  # centre of the anvil body (x along its length)
ANVIL_TOP = 4.1  # face height above the base top


def pose(H):
    s = 0.95
    g = H - 0.15
    za = g + 1.35 * s
    p = {"scale": s, "head_scale": 1.06, "pelvis": (0.0, 0.6, 0.0), "pelvis_rot": (0, 0, 4), "chest_rot": (6, 0, 8),
         "head_rot": (-2, 0, 6),
         "ankle": {1: (3.4, -0.5, za), -1: (-3.2, 1.3, za)},
         "toe": {1: (0.5, -1.0, 0), -1: (-0.45, -1.0, 0)},
         "knee_pole": {1: (0.5, -1.0, 0.0), -1: (-0.5, -1.0, 0.0)},
         "hand": {1: (3.3, -3.7, H + 10.8), -1: (-4.5, -1.6, H + 18.4)},
         "elbow_pole": {1: (1.0, 0.3, -0.6), -1: (-1.0, 0.2, -1.0)}}
    J0 = solve_pose(p)
    p["pelvis"] = (0.0, 0.6, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    return p, g


LEG = (5.4, 5.1)  # dwarf thigh and shin (x scale); the shared kit's are 7.3 and 7.1


def dwarf_pose(p):
    """solve_pose with short dwarven legs: knees and ankles re-solved with shorter bones."""
    J = solve_pose(p)
    s = J["s"]
    for sx in (-1, 1):
        pole = np.asarray(p["knee_pole"][sx], float)
        J[("knee", sx)], J[("ankle", sx)] = two_bone(J[("hip", sx)], p["ankle"][sx], LEG[0] * s, LEG[1] * s, pole)
    return J


# ------------------------------------------------------------------ props
def anvil(f, H, seed):
    """Anvil on the base: feet, waist, body, flat face with a hardy hole, a tapered horn toward +x."""
    rf = config.r_feature
    cx, cy = ANVIL
    zt = H + ANVIL_TOP
    f.add(Box((cx, cy, H + 0.45), (2.3, 1.55, 0.45), 0.2), k=0.1)  # foot plate
    for sx in (-1, 1):  # four splayed feet
        for sy in (-1, 1):
            f.add(Box((cx + sx * 1.8, cy + sy * 1.05, H + 0.55), (0.75, 0.55, 0.55), 0.2), k=0.25)
    f.add(Box((cx, cy, H + 1.8), (1.2, 0.95, 1.1), 0.25), k=0.5)  # waist
    f.add(Box((cx - 0.2, cy, zt - 0.85), (2.4, 1.15, 0.85), 0.18), k=0.45)  # body and face
    f.add(Box((cx - 2.6, cy, zt - 0.55), (0.55, 1.0, 0.55), 0.18), k=0.2)  # heel
    horn = [np.array([cx + 2.1, cy, zt - 0.8]), np.array([cx + 3.4, cy, zt - 0.75]), np.array([cx + 4.6, cy, zt - 0.95])]
    tube(f, horn, [0.95, 0.6, rf(0.3)], k=0.25)
    f.add(Box((cx + 2.3, cy, zt - 0.55), (0.3, 1.0, 0.55), 0.12), k=0.25)  # step under the horn root
    if not config.FDM:
        f.sub(Box((cx - 2.3, cy - 0.2, zt), (0.22, 0.22, 0.6), 0.03), k=0.02)  # hardy hole
        f.sub(Cone((cx - 1.6, cy + 0.3, zt), (cx - 1.6, cy + 0.3, zt - 0.8), 0.14), k=0.02)  # pritchel hole
    f.sub(Box((cx - 0.2, cy, zt + 0.5), (2.6, 1.4, 0.5), 0.0), k=0.0)  # dead-flat face
    return zt


def blade(f, zt):
    """Sword blank lying on the anvil face: tang toward +x, a tapering blade with a fuller toward -x."""
    cx, cy = ANVIL
    t = config.fdm_pick(0.5, 1.05)
    z = zt + t / 2
    rf = config.r_feature
    tang0 = np.array([cx + 2.0, cy - 0.15, z])
    root = np.array([cx + 0.9, cy - 0.15, z])
    tip = np.array([cx - 4.4, cy - 0.35, z])
    f.add(Cone(tang0, root, rf(0.32), rf(0.45)), k=0.05)  # tang
    n = 7
    for i in range(n):
        a = lerp(root, tip, i / n)
        b = lerp(root, tip, (i + 1) / n)
        w0 = 0.75 * (1 - 0.35 * i / n) if i < n - 1 else 0.6
        w1 = 0.75 * (1 - 0.35 * (i + 1) / n) if i < n - 2 else 0.05
        L = float(np.linalg.norm(b - a))
        M = _basis((0, 0, 1.0), b - a)
        f.add(Box(lerp(a, b, 0.5), (max(w0, w1, 0.3), L / 2 + 0.05, t / 2), 0.12, M), k=0.04)
    if not config.FDM:
        f.sub(Cone(root + np.array([-0.3, 0, t / 2 + 0.03]), lerp(root, tip, 0.7) + np.array([0, 0, t / 2 + 0.03]), 0.12), k=0.04)  # fuller
    for sg in (-1, 1):  # shoulders of the blade at the tang root
        f.add(Sphere(root + np.array([0, sg * 0.55, 0]), rf(0.3)), k=0.08)
    return tang0, root


def tongs(f, hand, jaw, r):
    """Smith's tongs: two reins from the hand to a hinge rivet, short jaws gripping the tang."""
    hand, jaw = np.asarray(hand, float), np.asarray(jaw, float)
    d = _n(jaw - hand)
    sd = _n(np.cross(d, (0, 0, 1.0)))
    up = np.cross(sd, d)
    hinge = jaw - d * 1.6
    for sg in (-1, 1):
        pts = [hand - d * 1.2 + up * sg * 0.35, lerp(hand, hinge, 0.5) + up * sg * 0.3, hinge + up * sg * 0.18]
        tube(f, pts, r, k=0.05)
        tube(f, [hinge + up * sg * 0.18, jaw - d * 0.5 + up * sg * 0.55, jaw + d * 0.25 + up * sg * 0.45], r * 0.95, k=0.05)
    f.add(Ellipsoid(hinge, (0.6, 0.6, 0.45), _basis(sd, d)), k=0.1)  # boss
    f.add(Cone(hinge - sd * 0.45, hinge + sd * 0.45, config.r_feature(0.35)), k=0.05)  # rivet
    for sg in (-1, 1):
        f.add(Sphere(hand - d * 1.2 + up * sg * 0.35, r * 1.05), k=0.05)


def hammer(f, hand, ax, fwd, rh, seed):
    """Smith's hammer: haft along ax through the fist, wrapped grip, a head with a square face toward
    `fwd` and a cross peen behind."""
    ax = _n(ax)
    fw = _n(np.asarray(fwd, float) - ax * (np.asarray(fwd, float) @ ax))
    sd = np.cross(ax, fw)
    b = hand - ax * 1.6
    top = hand + ax * 5.4
    tube(f, [b, hand, top], [rh * 1.1, rh, rh * 0.95], k=0.05)
    f.add(Sphere(b, rh * 1.2), k=0.08)
    hc = top - ax * 0.2
    M = np.stack([sd, fw, ax], 1)
    f.add(Box(hc + fw * 0.35, (0.85, 1.65, 0.8), 0.15, M), k=0.06)  # head block
    f.add(Box(hc + fw * 2.05, (0.95, 0.12, 0.92), 0.12, M), k=0.1)  # striking face
    f.add(Box(hc - fw * 1.7, (0.95, 0.4, 0.28), 0.12, M), k=0.25)  # cross peen
    f.add(Box(hc, (0.95, 0.45, 0.95), 0.15, M), k=0.15)  # eye boss
    f.add(Cone(hc + ax * 0.8, hc + ax * 1.1, rh * 0.9, rh * 0.6), k=0.05)  # wedge
    if not config.FDM:
        for i in range(5):  # grip wrap grooves
            q = b + ax * (0.5 + 0.35 * i)
            f.sub(Torus(q, _n(ax + fw * 0.25), rh + 0.03, 0.07), k=0.02)
    return hc


def burn_marks(f, pts_n, seed):
    """Burn marks on the apron: pits ringed by scorched blisters."""
    rng = np.random.default_rng(seed)
    for q, n in pts_n:
        r = rng.uniform(0.25, 0.45)
        f.sub(Sphere(q + n * 0.12, r), k=0.06)
        for a in rng.uniform(0, 2 * math.pi, 3):
            u = _n(np.cross(n, (math.cos(a), math.sin(a), 0.3)))
            f.add(Sphere(q + u * (r + 0.2) - n * 0.05, rng.uniform(0.12, 0.2)), k=0.05)


# ------------------------------------------------------------------ model
def build(seed=36):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.09, 0.1))
    p, g = pose(H)
    J = dwarf_pose(p)
    s = J["s"]
    hs, Rh, Rc, Rp = J["hs"], J["Rh"], J["Rc"], J["Rp"]
    pel = J["pelvis"]
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    Pp = lambda q: pel + Rp @ (np.asarray(q, float) * s)
    up_c = Rc @ np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    ops = torso_ops(J, belly=0.7, chest_mul=1.25)
    ops.append(("add", Ellipsoid(Pc((0, 0.3, 1.6)), np.array([4.5, 2.4, 1.7]) * s, Rc), 0.9))  # broad shoulders
    ops += garment_ops(J, chest=1.18)  # linen shirt laid over the chest and back
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.3, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=1.45)
        b, d = boot_ops(J, sx, cuff=True, top=0.4, ground=g)
        ops += [(op, q, k) for op, q, k in b]
        ops += d
    hb, hd, P = natural_head_ops(J, ears=True, hair=None, jaw=1.12, age=0.8)
    # ---- hands
    lh, rh = J[("hand", 1)], J[("hand", -1)]
    zt = H + ANVIL_TOP
    jaw = np.array([ANVIL[0] + 2.0 + 0.35, ANVIL[1] - 0.15, zt + 0.3])
    d_t = _n(jaw - lh)
    fb_l, fd_l = fist_ops(lh, _n(np.cross(d_t, (0, 0, 1.0))) * -1, (0.4, 0.3, 1.0), s=s * 1.12, rh=0.75)
    ax_h = _n(np.array([-0.2, 0.42, 1.0]))
    rhm = config.r_haft(0.5)
    fb_r, fd_r = fist_ops(rh, ax_h, (-0.9, 0.2, 0.2), s=s * 1.12, rh=rhm)
    allops = ops + hb + hd + fb_l + fb_r
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.2, np.max(his, 0) + 1.2
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    lo[2] = max(lo[2], H - 1.0)
    hi[2] = max(hi[2], rh[2] + 7.5, J["crown"][2] + 2.0)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)
    # ---- trouser waistband (a rolled band above the hips) and a belt with a buckle at the back
    up_p = Rp @ np.array([0, 0, 1.0])
    wb = surface_ring(f, Pp((0, 0, 1.6)), up_p, Rp @ np.array([0, -1.0, 0]), 0.3, n=44, out=0.05)
    for a_, b_ in zip(wb, wb[1:] + wb[:1]):
        if np.linalg.norm(b_ - a_) < 2.0:
            f.add(Cone(a_, b_, rf(0.38)), k=0.15)
    if not config.FDM:  # trouser seams down the outside of each leg
        for sx in (-1, 1):
            pts = []
            for t_ in np.linspace(0.05, 0.9, 8):
                c = lerp(J[("hip", sx)], J[("knee", sx)], t_ * 2) if t_ < 0.5 else lerp(J[("knee", sx)], J[("ankle", sx)], (t_ - 0.5) * 2)
                q = f.surface_point(c, Rp @ np.array([sx * 1.0, 0, 0]), t_max=5.0)
                if q is not None:
                    pts.append(q)
            for a_, b_ in zip(pts[:-1], pts[1:]):
                f.sub(Cone(a_, b_, 0.07), k=0.03)
    # ---- muscles on the bare arms, bracers
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        au, af = _n(el - sh), _n(wr - el)
        f.add(Ellipsoid(sh + au * 0.6 * s - up_c * 0.2, np.array([1.55, 1.5, 1.7]) * s, _basis(au, (0, 0, 1))), k=0.4)  # deltoid
        bend = _n(np.cross(au, np.cross(af, au)) if np.linalg.norm(np.cross(af, au)) > 1e-3 else fwd_c)
        f.add(Ellipsoid(lerp(sh, el, 0.55) + bend * 0.45 * s, np.array([1.0, 1.0, 1.75]) * s, _basis(au, bend)), k=0.35)  # biceps
        f.add(Ellipsoid(lerp(sh, el, 0.5) - bend * 0.45 * s, np.array([0.95, 0.95, 1.9]) * s, _basis(au, bend)), k=0.35)  # triceps
        f.add(Ellipsoid(lerp(el, wr, 0.3), np.array([1.05, 1.0, 1.7]) * s, _basis(af, (0, 0, 1))), k=0.35)  # forearm
        f.add(Cone(wr - af * 1.4 * s, wr + af * 0.1, 1.0 * s, 0.95 * s), k=0.1)  # leather bracer
        if not config.FDM:
            for t_ in (0.25, 0.75):
                f.sub(Torus(wr - af * 1.4 * s * t_, af, 1.0 * s + 0.02, 0.06), k=0.02)
            if True:  # veins on the forearm
                v0 = lerp(el, wr, 0.15) + bend * 0.7 * s
                f.add(Cone(v0, wr - af * 1.5 * s + bend * 0.75 * s, rf(0.12), rf(0.1)), k=0.08)
    shirt(f, J, seed)
    # ---- apron: a leather sheet over the chest and down to below the knees
    # the apron hangs straight from the chest: build it as the hull of a sheet in front of the body
    ap_top = J["chest"] + Rc @ (np.array([0, -2.9, 0.2]) * s)
    ap_bot_z = J[("knee", 1)][2] - 1.4 * s
    ap_y_bot = min(J[("knee", 1)][1], J[("knee", -1)][1]) - 1.35 * s
    INFO["apron"] = (round(float(ap_top[2] - H), 2), round(float(ap_bot_z - H), 2))
    ta = config.fdm_pick(0.78, 1.1)

    def apron(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        z0, z1 = ap_bot_z, ap_top[2]
        t = np.clip((Z - z0) / (z1 - z0), 0, 1)
        ymid = ap_y_bot + (ap_top[1] - ap_y_bot) * t
        # front of the belly bulge: push out near the waist
        belly = 0.9 * s * np.exp(-((Z - (pel[2] + 2.4 * s)) / (2.6 * s)) ** 2)
        lx = X - (pel[0] + 0.2)
        yf = ymid - belly + 0.06 * lx * lx
        hw = 2.1 * s + (3.4 * s - 2.1 * s) * np.clip((pel[2] + 5.0 * s - Z) / (1.6 * s), 0, 1)
        dy = np.abs(Y - (yf + ta / 2)) - ta / 2
        dx = np.abs(lx) - hw
        dz = np.maximum(Z - z1, z0 - Z)
        rr = 0.15
        q = np.stack([dx, dy, dz])
        return np.sqrt(np.sum(np.maximum(q + rr, 0) ** 2, 0)) + np.minimum(np.max(q + rr, 0), 0) - rr

    lo_a = np.array([pel[0] - 4.5 * s, ap_y_bot - 3.0, ap_bot_z - 0.3])
    hi_a = np.array([pel[0] + 4.5 * s, ap_top[1] + 1.5, ap_top[2] + 0.3])
    f.add(Func(apron, lo_a, hi_a), k=0.25)
    # fill between the apron and the body at the chest so the bib lies on it
    # stitched border, pocket, burn marks
    def apron_front(xl, z):
        o = np.array([pel[0] + 0.2 + xl, pel[1] + 1.0, z])
        return f.surface_point(o, (0, -1.0, 0), t_max=12.0)

    if not config.FDM:
        for z in np.linspace(ap_bot_z + 0.5, ap_top[2] - 0.4, 22):
            hw = 2.1 * s + 1.3 * s * min(max((pel[2] + 5.0 * s - z) / (1.6 * s), 0), 1)
            for sx in (-1, 1):
                q = apron_front(sx * (hw - 0.4), z)
                if q is not None:
                    f.sub(Sphere(q, 0.08), k=0.02)
        for xl in np.linspace(-3.0 * s, 3.0 * s, 12):
            q = apron_front(xl, ap_bot_z + 0.45)
            if q is not None:
                f.sub(Sphere(q, 0.08), k=0.02)
    # pocket on the right thigh side of the apron
    pq = apron_front(-1.4 * s, pel[2] - 0.4 * s)
    if pq is not None:
        f.add(Box(pq + np.array([0, -0.12, 0]), (1.05, config.fdm_min(0.18, 0.5), 0.95), 0.12), k=0.04)
        f.add(Box(pq + np.array([0, -0.25, 0.8]), (1.1, config.fdm_min(0.15, 0.5), 0.18), 0.08), k=0.03)  # pocket hem
        f.add(Cone(pq + np.array([-0.3, -0.35, 0.7]), pq + np.array([-0.45, -0.45, 2.0]), rf(0.2)), k=0.04)  # file poking out
    marks = []
    for xl, z in ((0.9, pel[2] + 2.0 * s), (-0.6, pel[2] + 4.6 * s), (1.6, pel[2] - 3.5 * s), (-1.9, pel[2] - 5.6 * s),
                  (0.3, pel[2] - 1.6 * s), (-0.2, J["chest"][2] + 0.6 * s), (1.2, pel[2] - 7.0 * s)):
        q = apron_front(xl, z)
        if q is not None:
            marks.append((q, grad(f, q)))
    burn_marks(f, marks, seed)
    INFO["burns"] = len(marks)
    # neck strap and waist ties
    for sx in (-1, 1):
        a0 = ap_top + Rc @ np.array([sx * 1.9 * s, 0.2, -0.1])
        pts = [a0]
        for t_ in np.linspace(0.2, 1.0, 5):
            o = lerp(a0, J["neck"] + Rc @ np.array([sx * 0.9 * s, 0.6 * s, 0.2]), t_)
            pts.append(o)
        tube(f, pts, rf(0.32), k=0.08)
        rq = f.surface_point(a0 + fwd_c * 1.5 - up_c * 0.35, -fwd_c, t_max=4.0)
        if rq is not None:  # rivet fixing the strap to the bib
            f.add(Sphere(rq, config.fdm_pick(0.26, 0.5)), k=0.03)
    waist = Pp((0, 0, 2.2))
    ring = surface_ring(f, waist, Rp @ np.array([0, 0, 1.0]), Rp @ np.array([0, 1.0, 0]), 0.3, n=40, out=0.0,
                        arc=(-1.75, 1.75))
    if ring:
        add_strap(f, ring, waist, 0.8 * s, config.fdm_min(0.3, 0.8), closed=False, k=0.1, max_gap=2.0)
        bq = f.surface_point(waist, Rp @ np.array([0, 1.0, 0]), t_max=8.0)
        if bq is not None:  # bow knot on the back
            f.add(Ellipsoid(bq, (0.5, 0.45, 0.45)), k=0.1)
            for sx in (-1, 1):
                f.add(Ellipsoid(bq + np.array([sx * 0.8, 0.15, 0.1]), (0.7, 0.3, 0.4), _basis((0, 1.0, 0), (sx, 0, 0.4))), k=0.1)
                f.add(Cone(bq, bq + np.array([sx * 0.5, 0.25, -1.9]), rf(0.25)), k=0.06)
    # trousers: folds at the knees, bunched over the boots
    for sx in (-1, 1):
        kn, an, hp = J[("knee", sx)], J[("ankle", sx)], J[("hip", sx)]
        if not config.FDM:
            sleeve_folds(f, kn, an, 1.25 * s * 1.2, n=2, s=s, side=hp - kn)
            sleeve_folds(f, kn, hp, 1.4 * s * 1.2, n=2, s=s, side=an - kn)
    cloth_noise(f, J, seed, amp=0.03, cell=1.2, keep_clear=[(J["head"], 3.2 * hs), (lh, 1.4), (rh, 1.4)])
    # ---- head: naturalistic dwarven face, hair combed back under a twisted headband
    for op, q, k in hb + hd:
        q.pad = max(q.pad, 0.5)
        f.apply(q, op, k)
    face_and_hair(f, J, P, seed)
    # ---- beard: one flowing mass over the jaw, then two plaits down the chest, tucked behind the bib
    tuck = ap_top[2] - 0.3
    beard(f, J, P, tuck, seed)
    # re-lay the bib over the braid ends so they tuck under it
    f.add(Func(apron, np.array([lo_a[0], lo_a[1], tuck - 1.2]), hi_a), k=0.12)
    # ---- props
    zt = anvil(f, H, seed)
    tang0, root = blade(f, zt)
    tongs(f, lh, tang0 + np.array([0.15, 0, 0.1]), config.r_haft(0.45))
    for op, q, k in fb_l + fd_l:
        f.apply(q, op, k)
    INFO["hammer_head"] = float(hammer(f, rh, ax_h, (-0.2, -1.0, 0.25), rhm, seed)[2] - H)
    for op, q, k in fb_r + fd_r:
        f.apply(q, op, k)
    for (x, y, r) in ((-7.6, -2.6, 0.45), (7.4, 2.2, 0.5)):  # scraps and clinker
        f.add(Ellipsoid((x, y, H + 0.1), (r * 1.4, r, r * 0.6)), k=0.15)
    base_props(f, H, seed)
    f.add(Box((-5.0, -7.5, H + 0.25), (1.1, 0.25, 0.25), 0.1), k=0.1)  # a bar of stock on the floor
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    base, _ = textured_base(D, "cobblestone", seed=seed)
    return base + m_body


def face_and_hair(f, J, P, seed):
    """Dwarven features on the naturalistic head, combed-back hair, nape knot and the twisted headband."""
    hs, Rh = J["hs"], J["Rh"]
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
    f.add(Cone(P((0, -2.2, 0.15)), P((0, -2.62, -0.7)), 0.24 * hs, 0.33 * hs), k=0.12)  # broad nose bridge
    f.add(Sphere(P((0, -2.66, -0.8)), 0.36 * hs), k=0.12)  # fleshy tip
    f.add(E((0, -1.98, 0.47), (1.32, 0.36, 0.28)), k=0.22)  # heavy brow
    for sx in (-1, 1):
        f.add(E((sx * 0.36, -2.42, -0.9), (0.26, 0.25, 0.2)), k=0.08)  # nostril wings
        f.add(E((sx * 1.05, -1.72, -0.62), (0.45, 0.38, 0.34)), k=0.3)  # cheeks
        for j in range(6):  # brows: fine strands knitted down toward the nose
            x0 = 0.18 + 0.17 * j
            b0 = P((sx * x0, -2.23 + 0.04 * j, 0.4 + 0.035 * j))
            b1 = P((sx * (x0 + 0.38), -2.2 + 0.07 * j, 0.55 + 0.07 * j))
            f.add(Cone(b0, b1, rf(0.12 * hs), rf(0.08 * hs)), k=0.04)
    if not config.FDM:
        for sx in (-1, 1):  # frown lines between the brows
            f.sub(Cone(P((sx * 0.14, -2.42, 0.38)), P((sx * 0.06, -2.42, 0.78)), 0.05 * hs), k=0.03)
        for z in (0.92, 1.12):  # furrows across the forehead
            pts = [P((x, -2.0 + 0.14 * x * x, z)) for x in np.linspace(-0.75, 0.75, 6)]
            for a_, b_ in zip(pts[:-1], pts[1:]):
                f.sub(Cone(a_, b_, 0.045 * hs), k=0.03)
    # hair combed straight back from a high hairline, gathered into a short knot at the nape
    f.add(E((0, 0.5, 0.5), (1.95, 2.25, 2.02)), k=0.3)
    f.add(E((0, 1.25, -1.15), (1.65, 1.15, 1.55)), k=0.45)  # gathered at the nape
    f.add(E((0, 2.1, -1.1), (0.6, 0.5, 0.58)), k=0.2)  # knot
    if not config.FDM:  # strand grooves combed from the hairline over the crown to the knot
        rng = np.random.default_rng(seed + 2)
        c0 = P((0, 0.4, 0.3))
        for x0 in np.linspace(-1.55, 1.55, 12):
            x0 += rng.uniform(-0.05, 0.05)
            path = [(x0, -1.9, 1.0), (x0 * 1.05, -1.0, 2.1), (x0 * 1.0, 0.4, 2.55), (x0 * 0.85, 1.6, 1.8),
                    (x0 * 0.55, 2.25, 0.4), (x0 * 0.25, 2.2, -0.75)]
            pts = []
            for a_, b_ in zip(path[:-1], path[1:]):
                for t in (0.0, 0.5):
                    d = P(lerp(np.array(a_), np.array(b_), t)) - c0
                    q = f.surface_point(c0, _n(d), t_max=6.0)
                    if q is not None:
                        pts.append(q)
            for a_, b_ in zip(pts[:-1], pts[1:]):
                if np.linalg.norm(b_ - a_) < 1.4:
                    f.sub(Cone(a_, b_, 0.065), k=0.03)
    for j in range(2):  # twisted headband
        pts = []
        for a in np.linspace(0, 2 * math.pi, 41):
            ph = 7 * a + j * math.pi
            loc = np.array([math.sin(a) * 2.2, 0.25 - math.cos(a) * 2.42, 0.62 + 0.35 * math.cos(a) + 0.12 * math.sin(ph)])
            pts.append(P(loc) + (Rh @ np.array([math.sin(a), -math.cos(a), 0])) * 0.1 * math.cos(ph))
        tube(f, pts, rf(0.24), k=0.05)


def plait(f, pts, r, fwd, seed=0):
    """Three-strand plait along a polyline: strands weave side to side and over/under each other."""
    P_ = np.asarray(pts, float)
    seg = np.linalg.norm(np.diff(P_, axis=0), axis=1)
    L = np.r_[0.0, np.cumsum(seg)]
    n = max(8, int(L[-1] / 0.18))
    period = config.fdm_pick(2.4, 3.8)
    rs = config.fdm_pick(0.34, 0.5)
    for k3 in range(3):
        strand = []
        for u in np.linspace(0, L[-1], n):
            i = min(np.searchsorted(L, u, side="right") - 1, len(seg) - 1)
            t = (u - L[i]) / max(seg[i], 1e-6)
            c = lerp(P_[i], P_[i + 1], t)
            d = _n(P_[i + 1] - P_[i])
            side_ = _n(np.cross(d, fwd))
            out = np.cross(side_, d)
            th = 2 * math.pi * u / period + 2 * math.pi * k3 / 3
            taper = 1.0 - 0.25 * u / L[-1]
            amp = config.fdm_pick(0.55, 0.62)
            strand.append(c + side_ * math.sin(th) * r * amp * taper + out * math.sin(2 * th) * r * 0.22)
        tube(f, strand, rs * np.linspace(1.0, 0.85, len(strand)), k=0.06)


def beard(f, J, P, tuck, seed):
    """Beard mass over the cheeks and jaw with strand grooves, a drooping moustache and two plaits."""
    hs, Rh, Rc, s = J["hs"], J["Rh"], J["Rc"], J["s"]
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
    fwd_c = Rc @ np.array([0, -1.0, 0])
    f.add(E((0, -1.55, -1.95), (1.7, 0.95, 1.05)), k=0.4)
    f.add(E((0, -1.78, -2.85), (1.45, 0.85, 1.15)), k=0.45)  # flowing down under the chin
    f.add(E((0, -1.75, -3.7), (1.05, 0.65, 0.8)), k=0.4)
    for sx in (-1, 1):
        f.add(E((sx * 1.3, -1.05, -1.35), (0.55, 0.8, 1.05)), k=0.35)  # over the cheeks, joining the sideburns
        f.add(E((sx * 1.62, -0.2, -0.6), (0.35, 0.55, 0.85)), k=0.3)  # sideburn
    # moustache: drooping over the mouth into the beard
    for sx in (-1, 1):
        a0, a1, a2 = P((sx * 0.08, -2.62, -1.2)), P((sx * 0.75, -2.48, -1.45)), P((sx * 1.0, -2.3, -2.15))
        f.add(Cone(a0, a1, 0.3 * hs, 0.26 * hs), k=0.1)
        f.add(Cone(a1, a2, 0.26 * hs, rf(0.15 * hs)), k=0.08)
        if not config.FDM:
            for off in (-0.08, 0.1):
                f.sub(Cone(lerp(a0, a1, 0.2) + Rh @ np.array([0, -0.22, off]) * hs,
                           a2 + Rh @ np.array([0, -0.15, off]) * hs, 0.045 * hs), k=0.02)
    if not config.FDM:
        f.sub(Cone(P((0, -2.88, -1.05)), P((0, -2.86, -1.35)), 0.05 * hs), k=0.02)  # parting under the nose
        # strand grooves combed down the beard
        rng = np.random.default_rng(seed + 11)
        for x in np.linspace(-1.75, 1.75, 17):
            pts = []
            z0 = -1.55 if abs(x) < 0.65 else -0.9 - 0.35 * (1.75 - abs(x))
            for z in np.linspace(z0, -4.2, 9):
                xx = x * (1.0 - 0.35 * (z0 - z) / 3.0) + rng.uniform(-0.04, 0.04)
                o = P((xx, -0.6, z))
                q = f.surface_point(o, Rh @ _n(np.array([xx * 0.35, -1.0, 0])), t_max=5.0)
                if q is not None:
                    pts.append(q)
            for a_, b_ in zip(pts[:-1], pts[1:]):
                if np.linalg.norm(b_ - a_) < 0.9:
                    f.sub(Cone(a_, b_, 0.06), k=0.03)
        C = J["head"]

        def where(X):
            ql = (X - C) @ Rh / hs
            return (ql[:, 1] < -0.3) & (ql[:, 2] < -1.7) & (ql[:, 2] > -4.4) & (np.abs(ql[:, 0]) < 1.75 + 0.2 * (ql[:, 2] + 1.7))
        texture(f, where, 0.05, 0.12, seed + 6, stretch=(1.4, 1.4, 0.4), band=0.25)
    # two plaits from the beard's point down the chest, ending under the bib
    rb = config.fdm_pick(0.7, 0.8)
    fwd_h = _n(fwd_c * np.array([1, 1, 0]))
    for sx in (-1, 1):
        start = P((sx * 0.55, -1.9, -3.4))
        pts = [start]
        for t_ in np.linspace(0.25, 1.0, 4):
            z = start[2] + (tuck - start[2]) * t_
            o = np.array([J["chest"][0] + sx * 0.75 * s, J["chest"][1], z])
            q = f.surface_point(o, fwd_h, t_max=8.0)
            if q is not None:
                pts.append(q + fwd_h * (rb * 0.6))
        plait(f, pts, rb, fwd_h, seed + sx)
        for z_band in (0.12, 0.62):  # braid bands
            q = lerp(pts[0], pts[-1], z_band)
            f.add(Torus(q, _n(pts[-1] - pts[0]), rb * 0.62, config.fdm_pick(0.2, 0.45)), k=0.04)
        INFO.setdefault("braid_end", []).append(round(float(pts[-1][2]), 2))


def shirt(f, J, seed):
    """Short-sleeved linen shirt: sleeves ending in rolled cuffs, a collar band, seams and back folds."""
    s, Rc = J["s"], J["Rc"]
    up_c = Rc @ np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    rc = config.fdm_pick(0.32, 0.5)
    for sx in (-1, 1):
        sh, el = J[("sh", sx)], J[("elbow", sx)]
        au = _n(el - sh)
        cuff = lerp(sh, el, 0.58)
        ring = surface_ring(f, cuff, au, up_c, 0.0, n=24, t_max=4.0)
        if len(ring) < 12:
            continue
        r = float(np.mean([np.linalg.norm((q - cuff) - au * ((q - cuff) @ au)) for q in ring]))
        f.add(Cone(sh - au * 0.2 * s, cuff, r + 0.35, r + 0.22), k=0.35)  # loose sleeve over the upper arm
        f.add(Torus(cuff, au, r + 0.3, rc), k=0.08)  # rolled cuff
        f.add(Torus(cuff - au * 0.45, au, r + 0.32, rc * 0.85), k=0.08)
        if not config.FDM:
            sleeve_folds(f, cuff - au * 0.6, sh, r + 0.3, n=2, s=s * 0.8, side=-fwd_c)
    # collar band round the neck
    nc = J["neck"] - up_c * 0.35 * s
    ring = surface_ring(f, nc, up_c, fwd_c, 0.0, n=28, t_max=4.0)
    for a_, b_ in zip(ring, ring[1:] + ring[:1]):
        if np.linalg.norm(b_ - a_) < 1.3:
            f.add(Cone(a_, b_, config.fdm_pick(0.3, 0.5)), k=0.15)
    if not config.FDM:
        garment_details(f, J, seams=True, back_folds=0)


def base_props(f, H, seed):
    """A quench bucket with water behind him and two horseshoes on the cobbles."""
    up = np.array([0, 0, 1.0])
    c = np.array([-6.4, 4.4, H - 0.1])
    f.add(Frustum(c, 3.0, 1.65, 2.0, 0.15), k=0.15)
    wt = config.fdm_pick(0.75, 1.05)
    f.sub(Frustum(c + up * 2.2, 3.0, 1.95 - wt, 2.0 - wt + 0.08, 0.1), k=0.06)  # water level below the rim
    f.add(Torus(c + up * 3.0, up, 1.86, config.fdm_pick(0.32, 0.5)), k=0.05)  # rim
    for z in ((0.55, 2.3) if not config.FDM else (1.4,)):  # iron hoops
        f.add(Torus(c + up * z, up, 1.65 + 0.35 * z / 3.0 + 0.05, config.fdm_pick(0.17, 0.45)), k=0.04)
    if not config.FDM:
        for a in np.radians(np.arange(0, 360, 30)):  # stave joints
            d = np.array([math.cos(a), math.sin(a), 0])
            f.sub(Cone(c + up * 0.15 + d * 1.67, c + up * 2.9 + d * 2.0, 0.05), k=0.02)
        f.sub(Torus(c + up * 2.2 + np.array([0.4, -0.3, 0]), up, 0.55, 0.04), k=0.02)  # ripple
    # two horseshoes lying on the cobbles
    rt = config.fdm_pick(0.42, 0.55)
    for (x, y, a) in ((5.6, 5.4, 0.6), (7.0, 3.6, 2.6)):
        c0 = np.array([x, y, H + 0.2 + rt * 0.6])
        d = np.array([math.cos(a), math.sin(a), 0])
        e = np.cross(up, d)
        hp = lambda t: c0 + d * 1.35 * math.cos(t) + e * 1.2 * math.sin(t) - d * 0.25 * max(abs(t) - 1.6, 0)
        pts = [hp(t) for t in np.linspace(-2.45, 2.45, 17)]
        tube(f, pts, rt * 1.0, k=0.05)
        for sg in (-1, 1):  # heels
            f.add(Sphere(pts[0 if sg < 0 else -1], rt * 1.12), k=0.05)
        if not config.FDM:
            for t in (-1.6, -0.8, 0.8, 1.6):  # nail holes
                f.sub(Sphere(hp(t) + up * rt * 0.95, 0.12), k=0.0)


def measure_height(m):
    """Crown of the skull above the base top."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/blacksmith.py",
#  "items": [
#   {"id": "detail:blacksmith", "name": "Blacksmith", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 23.0, "preview": "dnd-minis/previews/detail/blacksmith.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["beard", "boots", "braids", "headband", "moustache", "muscular"],
#     "gear": ["anvil", "apron", "bucket", "horseshoes", "shirt", "sword blank", "tongs"],
#     "pose": ["hammer raised"],
#     "race": ["dwarf"],
#     "role": ["blacksmith"],
#     "weapons": ["hammer"]}}
#  ]}
# ///
