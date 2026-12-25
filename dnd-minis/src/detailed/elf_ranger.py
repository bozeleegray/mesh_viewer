"""Wood Elf Ranger (#29), Medium, 25 mm base: a hooded wood-elf ranger at the low ready, left foot
leading, a recurve longbow held out in the left hand with an arrow nocked and drawn halfway by the
right hand at the chest, the arrow angled forward and down; the head turned sharply to its left,
listening.

Head: an elven face (high cheekbones, almond lids, fine arched brows, narrow nose, pointed chin) inside
a deep hood with a rolled hem round the face opening. Body: layered leather armour (a moulded chest piece with a stitched border, three
overlapping lames round the waist, three stepped lames over each shoulder), a split skirt, a belt with
a buckle and a knife; a laced archer's bracer on the bow (left) forearm; trousers and tall soft boots
with ankle creases. A cloak hangs from the shoulders behind, its hem edged with a row of overlapping
leaves (each with a midrib). A back quiver (mouth over the right shoulder) holding fletched arrows, on a
strap across the chest. Bow: recurve limbs, a leather grip wrap, horn nocks, a string drawn back to the
nock. Earth (forest floor) base.

Realism pass: the naturalistic head of the bandit kit with the elf wizard's fine features (high cheekbones,
narrow pointed chin, slim nose, arched brows), in place of the old blob head whose elf face ops dripped
over it; the long ears now lie folded back under the hood instead of poking through it. Hood: the
hooded stranger's cloth hood a cloth thickness off the skull, its brim overhanging the brow so the face
sits recessed in a rolled-hem opening, a soft point lying down the back on a centre seam, and a cowl over
the shoulders with drape folds down the sides and round the back (none on the chest front), pinned at
the left collarbone by a leaf brooch, in place of the skull-cap hood. The cloak's top is narrowed and
tucked in under the cowl, flaring out below it, so it no longer ends in a flat rim with a collar tube
round the neck. Muscled limbs and soft boots from the bandit kit. The ball-shaped shoulder lames become
two boiled-leather lames per shoulder covering only the top and outside of the upper arm, the upper lapping
over the lower. The bow hand is a knuckled grip wrapped round the bow (thumb on top) and the draw hand has
a shooting glove's cuff. Quiver: a tapering leather tube with a stiffened rim, a bottom cap, a stitched
back seam and a carrying ring; seven arrows fan out of the mouth, each with a nock and three flat
parabolic vanes, in place of the knobbed arrow ends. FDM leaves off the lids (kit), the quiver seam, the
glove cuff, the brooch groove and the leaf midribs, gives each quiver arrow two thick vanes, and
makes the hem leaves blunter, broader and 1.3 mm thick and the cloak 1.45 mm.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Sphere
from detailed import bandit_kit as kit
from detailed.arms import Plate
from detailed.biped import grad, lerp, tube
from detailed.canine import _basis, _n
from detailed.elf_wizard import face_ops
from detailed.folk import Torus, arrow_ops, bow_ops, cloth_noise
from detailed.cultist import fold_path
from detailed.hooded_stranger import hood_hem, hood_ops
from detailed.human import Inter, Plane, Skirt, Union, add_strap, fist_ops, solve_pose, surface_ring, torso_ops
from detailed.hunter import jerkin_details

META = {"name": "Wood Elf Ranger", "diam": 25.0, "size": "M", "height": 32.0, "color": (122, 132, 108)}
TAGS = {"category": "hero", "race": "elf", "creature_type": "humanoid", "role": "ranger",
        "weapons": ["longbow", "knife"], "gear": ["quiver", "arrows", "bracer", "belt"], "armor": "leather",
        "features": ["hood", "pointed ears", "cloak", "boots", "brooch", "spaulders"], "pose": "low ready"}
INFO = {}
CROWN = 31.6

BOW_UP = _n((0.12, -0.42, 0.9))
BOW_BACK = _n((0.0, 0.9, 0.44))
GRIP = (1.7, -5.0, 14.2)  # z above the base top
DRAW = 5.0  # string middle behind the grip (brace height plus a half draw)


def pose(H):
    s = 1.04
    g = H - 0.15
    za = g + 1.35 * s
    bk = _n(BOW_BACK - BOW_UP * (BOW_BACK @ BOW_UP))
    G = np.array([GRIP[0], GRIP[1], H + GRIP[2]])
    nock = G + bk * DRAW
    p = {"scale": s, "head_scale": 1.1, "pelvis": (0.0, 1.0, 0.0), "pelvis_rot": (2, 0, -14), "chest_rot": (4, 0, -6),
         "head_rot": (-3, 0, 42),
         "ankle": {1: (2.7, -3.0, za), -1: (-2.3, 4.0, za + 0.1)},
         "toe": {1: (0.25, -1.0, 0), -1: (-0.5, -0.85, 0)},
         "knee_pole": {1: (0.2, -1.0, 0.0), -1: (-0.2, -1.0, 0.0)},
         "hand": {1: tuple(G), -1: tuple(nock + bk * 1.05)},
         "elbow_pole": {1: (0.8, 0.3, -0.6), -1: (-1.0, 0.5, -0.2)}}
    J0 = solve_pose(p)
    p["pelvis"] = (0.0, 1.0, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    return p, g, G, nock, bk


def cloak_hem(cl, th):
    """Point on the hem of Skirt `cl` at angle th (0 = front, positive toward +X) and the outward normal."""
    depth = cl.zt - cl.zb
    amp, nf = cl.folds
    r0 = 1.0 / math.sqrt((math.sin(th) / cl.rx) ** 2 + (math.cos(th) / cl.ry) ** 2)
    rc = r0 + cl.flare * depth + amp * math.sin(nf * th + 0.7)
    zb = cl.zb + cl.hem_amp * math.sin(round(nf / 2) * th + 1.3)
    a = th + cl.yaw
    d = np.array([math.sin(a), -math.cos(a), 0.0])
    return np.array([cl.c[0], cl.c[1], 0.0]) + d * rc + np.array([0, 0, zb]), d


def spaulders(f, J, s, Rc, up_c, fwd_c):
    """Boiled-leather spaulders: two lames per shoulder covering only the top and outside of the upper arm,
    the upper lapping over the lower, each with a proud, slightly flared lower edge (no ball shoulders)."""
    rf = config.r_feature
    for sx in (-1, 1):
        sh, el = J[("sh", sx)], J[("elbow", sx)]
        ax = _n(el - sh)
        out = _n(Rc @ np.array([sx * 1.0, 0, 0.35]))
        outp = _n(out - ax * (out @ ax))
        for k_ in range(2):
            t0 = (0.35 + 0.62 * k_) * s
            c0, c1 = sh + ax * t0 + outp * 0.1, sh + ax * (t0 + 0.85 * s) + outp * 0.1
            r0, r1 = (1.38 - 0.08 * k_) * s, (1.56 - 0.08 * k_) * s
            f.add(Inter(Cone(c0, c1, r0, r1), Plane(sh - outp * 0.35 * s, -outp), 0.04), k=config.fdm_pick(0.03, 0.06))


def hood_folds(f, J):
    """Drape folds down the sides of the hood and round the back and sides of the cowl (none on the chest
    front, where the strap and jerkin are)."""
    hs, R, s, Rc = J["hs"], J["Rh"], J["s"], J["Rc"]
    gw = config.fdm_pick(1.0, 1.35)
    P = lambda q: J["head"] + R @ (np.asarray(q, float) * hs)
    for sx, y0, w in ((-1, -0.9, 1.0), (-1, 0.1, 0.8), (1, -0.8, 1.0), (1, 0.2, 0.8)):
        us = np.linspace(0.0, 1.0, 7)
        cs = [P((0, y0 + 1.9 * u, 1.1 - 2.5 * u)) for u in us]
        ds = [R @ _n(np.array([sx, 0.1, 0.55 - 0.7 * u])) for u in us]
        fold_path(f, cs, ds, 0.07 * gw * w, 0.22 * gw * w, 0.25)
    up_c = Rc @ np.array([0, 0, 1.0])
    c0 = J["neck"] + Rc @ (np.array([0, 0.3, 0.05]) * s)
    for a in (-120, -88, 92, 124, 158, -155, 180):
        ar = math.radians(a)
        d = Rc @ np.array([math.sin(ar), -math.cos(ar), 0.0])
        zs = np.linspace(0.75, -1.25, 5)
        fold_path(f, [c0 + up_c * z * s for z in zs], [_n(d - up_c * 0.35)] * len(zs), 0.1 * gw, 0.34 * gw, 0.2, t_max=7.0)


def quiver(f, b, t, r, seed):
    """Leather quiver from b to the open mouth t with a stitched back seam, a stiffened rim, a bottom cap and
    a carrying ring; seven arrows stand in it, their shafts fanning a little, each ending in a nock and three
    parabolic vanes that read as fletching (not knobs)."""
    rng = np.random.default_rng(seed + 9)
    rf = config.r_feature
    qa = _n(t - b)
    qu = _n(np.cross(qa, (0.2, 0.3, 1.0)))
    qv = np.cross(qa, qu)
    tube(f, [b, lerp(b, t, 0.5), t], [r * 0.82, r * 0.92, r], k=0.05)
    f.add(Sphere(b, r * 0.82), k=0.1)
    f.add(Cone(t - qa * 0.5, t + qa * 0.08, r + 0.16, r + 0.2), k=0.06)  # stiffened rim
    f.add(Cone(b + qa * 0.15, b + qa * 0.7, r * 0.82 + 0.14), k=0.06)  # bottom cap
    f.sub(Cone(t - qa * 1.4, t + qa * 0.6, r - 0.38), k=0.05)  # open mouth
    if not config.FDM:
        for i in range(9):  # stitched seam down the back
            q = b + (t - b) * (0.12 + 0.09 * i) + qv * (r * (0.86 + 0.14 * (0.12 + 0.09 * i)) + 0.02)
            f.sub(Sphere(q, 0.09), k=0.03)
    shr = config.r_haft(0.3)
    vt = config.fdm_pick(0.6, 0.55)
    for k in range(7):
        ang = 2 * math.pi * k / 7 + rng.uniform(-0.25, 0.25)
        off = (qu * math.cos(ang) + qv * math.sin(ang)) * (r - 0.55) * rng.uniform(0.35, 0.95)
        d = _n(qa + off * 0.1 + rng.normal(0, 0.04, 3))
        root = t - qa * 1.0 + off
        end = root + d * rng.uniform(3.4, 4.2)
        f.add(Cone(root, end, shr), k=0.04)
        f.add(Cone(end, end + d * 0.3, shr * 1.25, shr * 0.9), k=0.03)  # nock
        sd = _n(np.cross(d, qu))
        a0 = rng.uniform(0, 2 * math.pi / 3)
        nv = config.fdm_pick(3, 2)
        for j in range(nv):
            a = a0 + 2 * math.pi * j / nv
            rad = _n(math.cos(a) * qu + math.sin(a) * sd)
            M = np.stack([np.cross(d, rad), d, rad], 1)
            c = end - d * 0.95 + rad * (shr + 0.22)
            # a vane: long along the shaft, its outline cut to a soft parabola toward the nock
            f.add(Inter(Ellipsoid(c, np.array([vt / 2, 0.9, 0.42]), M), Plane(end - d * 0.98 + rad * 0.0, -rad), 0.02), k=0.03)
    # carrying ring and strap anchor near the mouth
    f.add(Torus(t - qa * 0.9 + qv * (r + 0.1), qu, 0.28, rf(0.09)), k=0.02)


def brooch(f, J, s, Rc, up_c, fwd_c):
    """A leaf-shaped cloak brooch pinning the cowl at the left collarbone."""
    q = f.surface_point(J["neck"] + Rc @ (np.array([1.3, -0.4, -1.1]) * s) - fwd_c * 3.0, fwd_c, t_max=6.0)
    if q is None:
        return
    nq = grad(f, q)
    ax = _n(np.cross(nq, up_c))
    up = np.cross(ax, nq)
    leaf = [(-0.75, 0.0), (-0.25, 0.35), (0.35, 0.42), (0.8, 0.0), (0.35, -0.42), (-0.25, -0.35)]
    f.add(Plate(q + nq * 0.12, _n(up * 0.8 + ax * 0.6), _n(np.cross(nq, up * 0.8 + ax * 0.6)), leaf,
                config.fdm_pick(0.35, 0.6), rr=0.1), k=0.04)
    if not config.FDM:
        f.sub(Cone(q + nq * 0.3 - _n(up * 0.8 + ax * 0.6) * 0.55, q + nq * 0.3 + _n(up * 0.8 + ax * 0.6) * 0.6, 0.05), k=0.02)


def build(seed=29):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.106, 0.11))
    rf = config.r_feature
    p, g, G, nock, bk = pose(H)
    J = solve_pose(p)
    s, hs = J["s"], J["hs"]
    Rp, Rc, Rh = J["Rp"], J["Rc"], J["Rh"]
    pel = J["pelvis"]
    rng = np.random.default_rng(seed)
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    up_c = Rc @ np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    ops, det = [], []
    ops += torso_ops(J, chest_mul=0.95)
    for sx in (-1, 1):
        ops += kit.arm_ops(J, sx, sleeve=1.04)
        ops += kit.leg_ops(J, sx, trouser=1.02)
        b, d_ = kit.boot_ops(J, sx, ground=g, top=0.66, cuff=False)
        ops += b
        det += d_
    hb, hd, P = kit.head_ops(J, hair=None, jaw=0.84, ears=False)
    face, _ears = face_ops(J, P)  # the long ears lie folded back under the hood
    hood, hood_det = hood_ops(J)
    skirt = Skirt((pel[0], pel[1] - 0.15, 0), 3.05 * s, 2.3 * s, pel[2] + 0.9, pel[2] - 3.0 * s, config.fdm_pick(0.85, 1.1),
                  flare=0.17, open0=0.06, open1=0.22, folds=(0.14, 12), hem_amp=0.12, vent=0.14, yaw=-12)
    z_sh = J["chest"][2] + 2.5 * s
    # the cloak's top is narrow enough to tuck in under the hood's cowl, and flares out below it
    cloak = Skirt((J["chest"][0], J["chest"][1] + 0.35, 0), 3.65 * s, 2.35 * s, z_sh - 0.7, J[("knee", 1)][2] - 1.2,
                  config.fdm_pick(0.95, 1.45), flare=0.24, open0=1.35, open1=1.7, folds=(0.26, 13), hem_amp=0.3,
                  vent=0.0, yaw=-20)
    # ---- bow, arrow, hands
    u = BOW_UP
    bow, (t_top, t_bot, smid) = bow_ops(G, u, bk, 19.0, s=1.05, string_to=nock)
    rest = G + u * 1.0 + np.cross(u, bk) * 0.55
    ad = _n(rest - nock)
    a_len = 9.4
    arrow = arrow_ops(nock - ad * 0.1, ad, a_len, s=0.95, crude=False, seed=seed)
    INFO["arrow_tip_r"] = float(np.hypot(*(nock + ad * (a_len + 1.3))[:2]))
    INFO["bow_tips_r"] = [round(float(np.hypot(*t[:2])), 2) for t in (t_top, t_bot)]
    # bow hand: knuckled fingers wrapped round the grip, thumb on top; draw hand: a hooked three-finger
    # draw on the string (the kit fist, smaller and turned so the knuckles face out)
    hand_l = kit.grip_ops(G, u, _n(-bk + np.array([0.6, 0, 0])), 0.62 * 1.05, s=s * 0.9, thumb_end=1, nails=False)
    fb_r, fd_r = fist_ops(nock + bk * 0.7 - u * 0.05, u, bk - np.array([0.45, 0, 0]), s=s * 0.88, rh=0.3)
    # ---- quiver on the back, mouth over the right shoulder
    q_top, q_bot = Pc((-2.1, 4.1, 3.4)), Pc((1.7, 3.9, -3.3))
    allops = (ops + det + hb + hood + [("add", skirt, 0), ("add", cloak, 0)] + hand_l + fb_r + bow + arrow
              + [("add", Cone(q_bot, q_top + _n(q_top - q_bot) * 4.5, 1.6), 0)])
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.4, np.max(his, 0) + 1.4
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    lo[2] = max(lo[2], H - 1.0)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)
    for op, q, k in det:
        f.apply(q, op, k)
    f.apply(skirt, "add", 0.25)
    # ---- layered leather: moulded chest piece, waist lames, shoulder lames
    f.add(Ellipsoid(Pc((0, -0.55, 0.35)), np.array([3.15, 2.0, 2.35]) * s, Rc), k=0.12)
    border = []
    for a in np.radians(np.linspace(-80, 80, 15)):
        o = Pc((0, 0.3, 0.35))
        dd = Rc @ np.array([math.sin(a) * 0.85, -1.0, math.cos(a) * 0.35 - 0.62])
        q = f.surface_point(o, _n(dd), t_max=6.0)
        if q is not None:
            border.append(q)
    if not config.FDM:
        for q in border:  # stitches along the lower border of the chest piece
            f.sub(Sphere(q + grad(f, q) * 0.02, 0.1), k=0.03)
    up_p = Rp @ np.array([0, 0, 1.0])
    for i, (zz, out) in enumerate(((1.15, -0.06), (1.95, 0.04), (2.75, 0.14))):  # upper lames lap over the lower
        wc = pel + Rp @ (np.array([0, 0, zz]) * s)
        ring = surface_ring(f, wc, up_p, Rp @ np.array([0, -1.0, 0]), 0.3, n=40, out=out)
        add_strap(f, ring, wc, 0.95 * s, config.fdm_min(0.62, 0.9), k=0.06)
    spaulders(f, J, s, Rc, up_c, fwd_c)
    cloth_noise(f, J, seed, amp=0.04, cell=1.3, keep_clear=[(J["head"], 3.2 * hs), (G, 2.4), (nock, 2.4)])
    jerkin_details(f, J)
    # ---- cloak behind, leaf-edged hem
    f.apply(cloak, "add", 0.3)
    lt = config.fdm_pick(0.7, 1.3)
    leaf = [(-0.7, 0.0), (-0.2, 0.42), (0.45, 0.52), (1.05, 0.3), (1.45, 0.0), (1.05, -0.3), (0.45, -0.52), (-0.2, -0.42)]
    nleaf = 0
    for th in np.linspace(cloak.o1 + 0.1, 2 * math.pi - cloak.o1 - 0.1, 26):
        th = (th + math.pi) % (2 * math.pi) - math.pi
        q, dn = cloak_hem(cloak, th)
        tang = np.cross((0, 0, 1.0), dn)
        down = _n(np.array([0, 0, -1.0]) + dn * 0.12)
        c = q + dn * 0.12 + down * 0.15
        la, lb = config.fdm_pick((1.0, 1.0), (0.85, 1.4))  # FDM: blunter, broader leaves (no sub-mm tips)
        f.add(Plate(c, down, tang, [(a * la, b * lb) for a, b in leaf], lt, rr=0.12), k=0.06)
        if not config.FDM:
            nrm = np.cross(down, tang)
            nrm = nrm if nrm @ dn > 0 else -nrm
            f.sub(Cone(c + down * 0.0 + nrm * lt * 0.5, c + down * 1.1 + nrm * lt * 0.5, 0.07), k=0.02)  # midrib
        nleaf += 1
    INFO["leaves"] = nleaf
    # ---- quiver and its strap
    quiver(f, q_bot, q_top, 1.05, seed)
    ax = Rc @ _n((-0.72, 0.0, 0.7))
    strap = surface_ring(f, J["chest"] - up_c * 0.4 * s, ax, fwd_c, 0.3, n=48, out=0.05, t_max=10.0)
    strap = [q for q in strap if (q - J["chest"]) @ fwd_c > -0.5 * s]
    add_strap(f, strap, J["chest"], 0.85 * s, config.fdm_min(0.34, 1.0), closed=False, k=0.1)
    # ---- head and face, then the hood round it (deep brim, rolled hem, cowl over the shoulders, drape folds)
    for op, q, k in hb + hd:
        q.pad = max(q.pad, 0.5)
        f.apply(q, op, k)
    for op, q, k in face:
        f.apply(q, op, k)
    for op, q, k in hood + hood_det:
        f.apply(q, op, k)
    hood_hem(f, J)
    hood_folds(f, J)
    brooch(f, J, s, Rc, up_c, fwd_c)
    # ---- hands, bow, arrow
    for op, q, k in bow + arrow + hand_l + fb_r + fd_r:
        f.apply(q, op, k)
    if not config.FDM:  # a shooting glove's cuff on the draw hand
        wr, el = J[("wrist", -1)], J[("elbow", -1)]
        axf = _n(wr - el)
        f.add(Cone(wr - axf * 0.55, wr + axf * 0.25, 0.68 * s, 0.6 * s), k=0.1)
        f.sub(Torus(wr - axf * 0.4, axf, 0.7 * s, 0.06), k=0.02)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + m_body


def measure_height(m):
    """Crown of the skull above the base top (the hood rises about 1 mm above it)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/elf_ranger.py",
#  "items": [
#   {"id": "detail:elf_ranger", "name": "Wood Elf Ranger", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 32.0, "preview": "dnd-minis/previews/detail/elf_ranger.jpg", "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["boots", "brooch", "cloak", "hood", "pointed ears", "spaulders"],
#     "gear": ["arrows", "belt", "bracer", "quiver"],
#     "pose": ["low ready"],
#     "race": ["elf"],
#     "role": ["ranger"],
#     "weapons": ["knife", "longbow"]}}
#  ]}
# ///
