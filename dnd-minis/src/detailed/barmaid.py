"""Tavern Server (#35), Medium, 25 mm base: a tavern server walking through the taproom, a tray held up on
the spread fingers of her right hand at shoulder height, her left fist on her hip.

Walking pose: the left foot stepping forward (the skirt pushed out over the leading knee and swinging
back behind), the right foot trailing on its toes, the hips and shoulders counter-turned. Head: a young
face with full lips and a small nose; hair drawn back in grooved strands to a coiled bun at the back of
the head, with loose strands falling at the temples and the nape. Body: a blouse with a gathered, frilled
neckline and short puffed sleeves (gathered bands above the elbow); a laced bodice (front panel with
eyelets and crossed laces, a pointed lower edge, side seams) over it; a layered skirt - a long underskirt
with tubular folds and a rolled hem, an overskirt with deeper folds hitched up shorter at the sides -
and an apron with a waistband, a pocket and a bow at the back. Tray: a round wooden tray (planks, a raised
rim) resting on the fingertips and palm (fingers spread under it), carrying two tankards (staves, iron
bands, handles, foaming heads) and a plate with a loaf and a wedge of cheese. Shoes peek out under the
hem. Flagstone base (the taproom floor).

Realism pass: the naturalistic head of the bandit kit (open eyes under lids, a small nose with nostril
wings, narrow lips, ears) on a softer, narrower jaw, replacing the heavy-browed face that read older and
stern. The hair now sweeps back over the tops of the ears with a centre parting and a softer hairline,
and the loose locks at the temples are thin, wavy tendrils in front of the ears instead of the thick
side tubes that read as ear flaps. Forearms gain muscle and wrist bones instead of being uniform
sticks. The skirts move: the underskirt swings back behind the walking stride with deeper, irregular
folds, and the overskirt's hitched hem is a lighter rolled edge rather than a shelf. Base: a dropped
dishcloth beside the spilled puddle. FDM drops the parting and keeps the thicker tendrils.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere
from detailed.biped import grad, lerp, tube
from detailed.canine import _basis, _n
from detailed.folk import Dress, Torus, apron_ops, cloth_noise
from detailed.goblin_boss import Disc
from detailed.bandit_kit import head_ops as natural_head_ops
from detailed.human import (add_strap, arm_ops, fist_ops, leg_ops, solve_pose, surface_ring, torso_ops)

META = {"name": "Tavern Server", "diam": 25.0, "size": "M", "height": 31.0, "color": (150, 128, 116)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "tavern server", "weapons": [],
        "gear": ["tray", "tankard", "plate", "loaf", "cheese", "apron", "dishcloth"], "armor": "none", "features": ["bun",
        "skirt"], "pose": "walking"}
INFO = {}
CROWN = 30.2
TRAY_R = 3.0


def pose(H):
    s = 0.97
    g = H - 0.15
    za = g + 1.35 * s
    p = {"scale": s, "head_scale": 1.12, "pelvis": (0.0, 0.3, 0.0), "pelvis_rot": (0, 0, 10), "chest_rot": (2, 0, -14),
         "head_rot": (-4, 0, 6),
         "ankle": {1: (1.3, -4.0, za), -1: (-1.4, 3.0, za + 1.2)},
         "toe": {1: (0.15, -1.0, 0), -1: (-0.1, -1.0, -0.6)},
         "knee_pole": {1: (0.1, -1.0, 0.0), -1: (-0.1, -1.0, 0.0)},
         "hand": {1: (3.9, 0.3, H + 16.0), -1: (-4.7, -1.4, H + 21.2)},
         "elbow_pole": {1: (1.0, 0.8, 0.3), -1: (-0.8, 0.2, -1.0)}}
    J0 = solve_pose(p)
    p["pelvis"] = (0.0, 0.3, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    return p, g


# ------------------------------------------------------------------ tray and its load
def tankard(f, c, r, hgt, handle_dir, seed):
    """Tankard standing at c (bottom centre): staves, two iron bands, a handle, a foaming head."""
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    up = np.array([0, 0, 1.0])
    f.add(Cone(c + up * 0.1, c + up * hgt, r, r * 0.92), k=0.05)
    for z in (0.3, hgt - 0.35):  # iron bands
        f.add(Torus(c + up * z, up, r * (1.0 - 0.08 * z / hgt) + 0.02, rf(0.13)), k=0.03)
    if not config.FDM:
        for a in np.linspace(0, 2 * math.pi, 10, endpoint=False):  # stave joints
            d = np.array([math.cos(a), math.sin(a), 0])
            f.sub(Cone(c + up * 0.5 + d * r, c + up * (hgt - 0.5) + d * r * 0.92, 0.05), k=0.02)
    hd = _n(np.asarray(handle_dir, float))
    pts = [c + up * (hgt - 0.4) + hd * r * 0.85, c + up * (hgt - 0.2) + hd * (r + 0.75), c + up * (hgt * 0.5) + hd * (r + 0.95),
           c + up * 0.5 + hd * (r + 0.55), c + up * 0.4 + hd * r * 0.85]
    tube(f, pts, config.fdm_pick(0.3, 0.52), k=0.06)
    # foam: a dome over the rim with bubbles, a drip down the side
    top = c + up * hgt
    f.add(Ellipsoid(top + up * 0.15, (r * 1.0, r * 1.0, 0.5)), k=0.1)
    for a in rng.uniform(0, 2 * math.pi, 6):
        d = np.array([math.cos(a), math.sin(a), 0])
        f.add(Sphere(top + d * r * rng.uniform(0.3, 0.9) + up * 0.35, rf(rng.uniform(0.25, 0.38))), k=0.08)
    dd = np.array([math.cos(2.0), math.sin(2.0), 0])
    f.add(Cone(top + dd * r * 0.95 + up * 0.1, top + dd * r * 0.98 - up * 0.9, rf(0.26), rf(0.3)), k=0.08)  # drip


def tray_load(f, ctr, n_up, seed):
    """Wooden tray centred at ctr (top surface), two tankards, a plate with a loaf and cheese."""
    rf = config.r_feature
    t = config.fdm_pick(0.55, 1.1)
    up = _n(n_up)
    f.add(Disc(ctr - up * t / 2, up, TRAY_R, t, rr=0.15), k=0.0)
    f.add(Torus(ctr + up * 0.05, up, TRAY_R - 0.25, rf(0.3)), k=0.06)  # raised rim
    u = _n(np.cross(up, (0, 1.0, 0)))
    v = np.cross(up, u)
    if not config.FDM:
        for x in (-1.6, -0.8, 0.0, 0.8, 1.6):  # plank joints
            half = math.sqrt(max(TRAY_R ** 2 - x * x, 0)) - 0.5
            f.sub(Cone(ctr + u * x - v * half + up * 0.02, ctr + u * x + v * half + up * 0.02, 0.06), k=0.02)
    tankard(f, ctr + u * 1.1 + v * 0.9, 0.82, 2.0, -u * 0.3 + v, seed)
    tankard(f, ctr + u * 1.2 - v * 1.0, 0.78, 1.85, -u * 0.2 - v, seed + 1)
    pc = ctr - u * 1.2 + v * 0.1
    f.add(Disc(pc + up * 0.15, up, 1.45, config.fdm_pick(0.3, 1.0), rr=0.1), k=0.05)  # plate
    f.add(Torus(pc + up * 0.32, up, 1.25, rf(0.14)), k=0.04)
    f.add(Ellipsoid(pc + up * 0.75 + v * 0.3, (0.75, 1.0, 0.55), _basis(up, v)), k=0.1)  # loaf
    if not config.FDM:
        for k_ in (-0.4, 0.1, 0.6):  # scored crust
            q = pc + up * 1.28 + v * (0.3 + k_)
            f.sub(Cone(q - u * 0.45, q + u * 0.45, 0.08), k=0.03)
    w = pc - v * 0.8 + up * 0.35  # cheese wedge
    f.add(Box(w + up * 0.25, (0.45, 0.35, 0.3), 0.08, _basis(up, u + v)), k=0.05)
    f.sub(Sphere(w + up * 0.4 + u * 0.3 - v * 0.2, 0.12), k=0.02)


# ------------------------------------------------------------------ model
def build(seed=35):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.1, 0.103))
    p, g = pose(H)
    J = solve_pose(p)
    s = J["s"]
    hs, Rh, Rc, Rp = J["hs"], J["Rh"], J["Rc"], J["Rp"]
    pel = J["pelvis"]
    rf = config.r_feature
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    Pp = lambda q: pel + Rp @ (np.asarray(q, float) * s)
    up_c = Rc @ np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    ops = torso_ops(J, belly=0.0, chest_mul=0.92)
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(Pc((sx * 1.35, -1.55, 0.35)), np.array([1.3, 1.05, 1.1]) * s, Rc), 0.6))  # bust
        ops += arm_ops(J, sx, sleeve=0.9, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=0.95)
    hb, hd, P = natural_head_ops(J, ears=True, hair=None, jaw=0.8, age=0.0)
    # ---- skirt layers and apron
    waist = Pp((0, 0, 1.45))
    under = Dress((pel[0], pel[1] + 0.15, 0), 2.6 * s, 2.25 * s, waist[2] + 0.3, g - 0.15, flare=0.21, folds=(0.28, 13),
                  hem_amp=0.25, bead=0.22, seed=seed, yaw=10, back_bulge=1.7)
    over = Dress((pel[0], pel[1] - 0.2, 0), 2.85 * s, 2.5 * s, waist[2] + 0.4, H + 4.2, flare=0.25, folds=(0.4, 9),
                 hem_amp=0.85, bead=config.fdm_pick(0.26, 0.5), seed=seed + 1, yaw=10, back_bulge=1.2)
    apron = apron_ops(over, 2.1, waist[2] - 0.3, H + 5.6, pel[1] - 0.6, t=config.fdm_min(0.35, 0.55))
    # ---- hands
    rh, lh = J[("hand", -1)], J[("hand", 1)]
    ctr = rh + np.array([-0.35, 0.0, 0.95])  # tray top centre over the palm
    fb_l, fd_l = fist_ops(lh, Rp @ np.array([0, 0, 1.0]), (0.6, 1.0, 0.0), s=s * 0.95, rh=0.35)
    allops = ops + hb + hd + fb_l + [("add", under, 0), ("add", over, 0)] + apron
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.2, np.max(his, 0) + 1.2
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    lo[2] = max(lo[2], H - 1.0)
    hi[2] = max(hi[2], ctr[2] + 4.0, J["crown"][2] + 2.0)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)
    f.add(under, k=0.5)
    # the leading knee pushes the underskirt forward
    f.add(Ellipsoid(J[("knee", 1)] + np.array([0, -0.6, -1.4]), np.array([1.6, 1.4, 3.6]) * s), k=1.0)
    f.add(over, k=0.4)
    for op, q, k in apron:
        f.apply(q, op, k)
    cloth_noise(f, J, seed, amp=0.04, cell=1.2, keep_clear=[(J["head"], 3.0 * hs), (rh, 1.5), (lh, 1.3)])
    # ---- bodice: a fitted layer from under the bust to the waist, pointed at the front, laced
    bod = Ellipsoid(Pc((0, -0.15, -1.4)), np.array([3.3, 2.25, 3.1]) * s, Rc)  # flat-backed, not a barrel
    from detailed.human import Inter, Plane
    bodice = Inter(Inter(bod, Plane(Pc((0, 0, 0.3)), up_c), 0.1), Plane(waist - Rp @ np.array([0, 0, 0.6]) * s, -up_c), 0.1)
    f.add(bodice, k=0.15)
    f.add(Cone(Pc((0, -2.3, -3.2)), waist - Rp @ np.array([0, 2.0, 1.3]) * s, 0.55 * s, 0.25 * s), k=0.3)  # pointed front
    if not config.FDM:  # side seams and the upper edge groove
        for sx in (-1, 1):
            pts = [f.surface_point(Pc((0, 0, z)), Rc @ np.array([sx, 0.1, 0]), t_max=6.0) for z in np.linspace(-3.5, 0.0, 5)]
            pts = [q for q in pts if q is not None]
            for a_, b_ in zip(pts[:-1], pts[1:]):
                f.sub(Cone(a_, b_, 0.07), k=0.03)
    # lacing: eyelets on two edges, crossed laces between, a bow at the top
    lace = []
    for i, z in enumerate(np.linspace(-3.2, -0.1, 6)):
        row = []
        for sx in (-1, 1):
            q = f.surface_point(Pc((sx * 0.45, 0, z)), fwd_c, t_max=6.0)
            if q is not None:
                row.append(q)
                if not config.FDM:
                    f.sub(Sphere(q + fwd_c * 0.05, 0.1), k=0.02)
        if len(row) == 2:
            lace.append(row)
    for (a0, a1), (b0, b1) in zip(lace[:-1], lace[1:]):
        f.add(Cone(a0 + fwd_c * 0.08, b1 + fwd_c * 0.08, rf(0.1)), k=0.03)
        f.add(Cone(a1 + fwd_c * 0.08, b0 + fwd_c * 0.08, rf(0.1)), k=0.03)
    if lace:
        top = lerp(lace[-1][0], lace[-1][1], 0.5) + fwd_c * 0.15
        for sx in (-1, 1):
            f.add(Torus(top + Rc @ np.array([sx * 0.35, 0, 0.1]), fwd_c, 0.25, rf(0.1)), k=0.03)
            f.add(Cone(top, top + Rc @ np.array([sx * 0.25, -0.1, -1.3]), rf(0.1)), k=0.03)
    # ---- blouse: frilled neckline, puffed short sleeves with gathered bands
    neck_c = J["neck"] - up_c * 1.05 * s
    collar = surface_ring(f, neck_c, _n(up_c - fwd_c * 0.35), fwd_c, 0.3, n=40, out=0.0, t_max=6.0)
    for i, (a_, b_) in enumerate(zip(collar, collar[1:] + collar[:1])):
        if np.linalg.norm(b_ - a_) < 1.5:
            f.add(Cone(a_, b_, rf(0.26)), k=0.1)
            f.add(Sphere(a_ + up_c * 0.12 + grad(f, a_) * 0.12, rf(0.24)), k=0.12)  # gathered frill, continuous
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        au = _n(el - sh)
        f.add(Ellipsoid(sh + au * 1.5 * s, np.array([1.65, 1.65, 2.2]) * s, _basis(au, up_c)), k=0.4)  # puff
        band = sh + au * 3.4 * s
        f.add(Torus(band, au, 0.95 * s, rf(0.28)), k=0.1)
        if not config.FDM:
            for a in np.linspace(0, 2 * math.pi, 10, endpoint=False):  # gathers
                M = _basis(au, up_c)
                d = M[:, 0] * math.cos(a) + M[:, 1] * math.sin(a)
                q0 = f.surface_point(sh + au * 1.0 * s, d, t_max=4.0)
                q1 = f.surface_point(band - au * 0.3, d, t_max=4.0)
                if q0 is not None and q1 is not None:
                    f.sub(Cone(q0 + grad(f, q0) * 0.02, q1 + grad(f, q1) * 0.02, 0.06), k=0.03)
    # ---- forearms: muscle toward the elbow, a wrist bone, tapering to the wrist
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        axf = _n(wr - el)
        f.add(Ellipsoid(lerp(el, wr, 0.3), np.array([0.78, 0.74, 1.45]) * s, _basis(axf, (0, 0, 1.0))), k=0.35)
        f.add(Sphere(wr + _n(np.cross(axf, up_c)) * sx * 0.38 * s, 0.2 * s), k=0.1)
    # ---- apron details: waistband, pocket, bow at the back
    ring = surface_ring(f, waist, Rp @ np.array([0, 0, 1.0]), Rp @ np.array([0, -1.0, 0]), 0.3, n=40, out=0.05)
    add_strap(f, ring, waist, config.fdm_min(0.7, 1.15), config.fdm_min(0.45, 1.0), k=0.1)
    bk = Rp @ np.array([0, 1.0, 0])
    back = f.surface_point(waist, bk, t_max=7.0)
    if back is not None:
        f.add(Sphere(back + bk * 0.25, 0.42), k=0.1)
        for sx in (-1, 1):
            sd = Rp @ np.array([sx, 0, 0])
            f.add(Torus(back + bk * 0.25 + sd * 0.8 + np.array([0, 0, 0.12]), bk, 0.5, rf(0.2)), k=0.06)
            f.add(Cone(back + bk * 0.3, back + bk * 0.45 + sd * 0.6 - np.array([0, 0, 3.0]), rf(0.32), rf(0.3)), k=0.12)
    fp = Rp @ np.array([0, -1.0, 0])
    q = f.surface_point(waist - np.array([0, 0, 3.6]) + Rp @ np.array([0.9, 0, 0]), fp, t_max=7.0)
    if q is not None:
        M = _basis(fp, (0, 0, 1))[:, [0, 2, 1]]
        f.add(Box(q + fp * 0.05, np.array([0.8, config.fdm_min(0.2, 0.5), 0.7]), 0.15, M), k=0.06)
        if not config.FDM:
            f.sub(Cone(q + fp * 0.25 + np.array([-0.65, 0, 0.6]), q + fp * 0.25 + np.array([0.65, 0, 0.6]), 0.07), k=0.03)
        f.add(Ellipsoid(q + fp * 0.35 + np.array([0.2, 0, 0.75]), (0.5, 0.25, 0.35)), k=0.05)  # rag in the pocket
    # ---- head: face, hair drawn back into a bun, loose strands
    for op, q_, k in hb + hd:
        q_.pad = max(q_.pad, 0.5)
        f.apply(q_, op, k)
    E = lambda q_, r: Ellipsoid(P(q_), np.asarray(r, float) * hs, Rh)
    f.add(E((0, -1.2, 0.95), (1.6, 1.0, 1.0)), k=0.6)  # smooth forehead: the brow ridge blends into it
    for sx in (-1, 1):
        f.add(E((sx * 1.72, -0.15, 0.15), (0.55, 1.15, 0.85)), k=0.35)  # hair swept back over the tops of the ears
    hair_cap = E((0, 0.3, 0.25), (2.05, 2.35, 2.25))
    f.add(Inter(hair_cap, Plane(P((0, -0.95, 1.0)), _n(Rh @ np.array([0, -1.0, 0.7]))), 0.35), k=0.35)  # hairline set high
    hair_cap2 = E((0, 0.45, -0.6), (2.0, 2.15, 1.8))  # sides and back down to the nape
    f.add(Inter(hair_cap2, Plane(P((0, -0.2, 0)), _n(Rh @ np.array([0, -1.0, 0.0]))), 0.2), k=0.3)
    bun_c = P((0, 2.45, 0.95))
    bun_ax = _n(Rh @ np.array([0, 1.0, 0.6]))
    f.add(Ellipsoid(bun_c, np.array([1.3, 1.3, 1.0]) * hs, _basis(bun_ax, up_c)), k=0.25)
    if not config.FDM:
        # strands combed back from the hairline to the bun
        for a in np.linspace(-1.25, 1.25, 15):
            pts = []
            for t_ in np.linspace(0.2, 1, 6):
                loc = np.array([math.sin(a) * 2.0 * (1 - 0.6 * t_), -1.2 * (1 - t_) + 1.6 * t_, 1.2 + 1.1 * math.sin(math.pi * t_ * 0.8) - 0.6 * t_])
                o = P(loc * 0.3)
                d = _n(P(loc) - o)
                q_ = f.surface_point(o, d, t_max=4.0 * hs)
                if q_ is not None:
                    pts.append(q_)
            for a_, b_ in zip(pts[:-1], pts[1:]):
                if np.linalg.norm(b_ - a_) < 1.6:
                    f.sub(Cone(a_, b_, 0.055), k=0.03)
        part = [f.surface_point(P((0, y * 0.3, 1.0)), _n(Rh @ np.array([0, y * 0.25, 1.0])), t_max=4.0 * hs)
                for y in np.linspace(-1.6, 0.4, 5)]
        part = [q_ for q_ in part if q_ is not None]
        for a_, b_ in zip(part[:-1], part[1:]):
            f.sub(Cone(a_, b_, 0.11), k=0.05)  # centre parting
        # coil grooves on the bun
        M = _basis(bun_ax, up_c)
        pts = []
        for t_ in np.linspace(0, 1, 50):
            a = t_ * 2.5 * 2 * math.pi
            rr = 0.25 + 0.85 * t_
            o = bun_c + bun_ax * 0.2
            d = _n(M[:, 0] * math.cos(a) * rr + M[:, 1] * math.sin(a) * rr + bun_ax * (1.0 - t_ * 0.6))
            q_ = f.surface_point(o, d, t_max=3.0)
            if q_ is not None:
                pts.append(q_)
        for a_, b_ in zip(pts[:-1], pts[1:]):
            if np.linalg.norm(b_ - a_) < 0.8:
                f.sub(Cone(a_, b_, 0.07), k=0.03)
    # loose strands at the temples and the nape
    for sx in (-1, 1):
        r0 = P((sx * 1.62, -1.15, 0.55))
        pts = [r0, P((sx * 1.8, -1.32, 0.0)), P((sx * 1.68, -1.3, -0.5)), P((sx * 1.82, -1.2, -1.0)), P((sx * 1.74, -1.1, -1.4))]
        rt = rf(config.fdm_pick(0.17, 0.5))
        tube(f, pts, [rt * 1.15, rt, rt, rt * 0.95, rt * 0.9], k=0.04)
    nape = P((0.5, 1.6, -1.2))
    tube(f, [nape, nape + np.array([0.2, 0.35, -0.9]), nape + np.array([0.05, 0.5, -1.8])], [rf(0.24), rf(0.2), rf(0.17)], k=0.06)
    # ---- the tray hand: open, palm up, fingers spread under the tray
    wr = J[("wrist", -1)]
    tray_n = np.array([0, 0, 1.0])
    ttop = ctr
    bot = ttop - tray_n * config.fdm_pick(0.55, 1.1)
    palm = bot - tray_n * 0.42 + np.array([0.2, 0.0, 0])
    f.add(Cone(wr, palm, 0.6 * s, 0.55 * s), k=0.25)
    f.add(Ellipsoid(palm, np.array([0.95, 0.95, 0.38]) * s), k=0.2)
    for i, a in enumerate(np.radians([-150, -110, -70, -30])):
        d = np.array([math.cos(a), math.sin(a), 0.0])
        a0 = palm + d * 0.7 * s
        a1 = palm + d * 1.6 * s + tray_n * 0.25
        a2 = palm + d * 2.25 * s + tray_n * 0.35
        tube(f, [a0, a1, a2], [rf(0.24 * s), rf(0.22 * s), rf(0.2 * s)], k=0.08)
    th0 = palm + np.array([0.6, 0.55, 0]) * s
    tube(f, [th0, th0 + np.array([0.6, 0.6, 0.2]), th0 + np.array([0.9, 0.7, 0.4])], [rf(0.27), rf(0.25), rf(0.22)], k=0.08)
    tray_load(f, ttop, tray_n, seed)
    INFO["tray_top"] = float(ttop[2] - H)
    # ---- left fist on the hip
    for op, q_, k in fb_l + fd_l:
        f.apply(q_, op, k)
    # ---- shoes: the leading shoe peeking out under the hem, the trailing heel raised behind
    for sx in (1, -1):
        an = J[("ankle", sx)]
        fw = np.array([0.1 * sx, -1.0, 0.0])
        if sx == 1:
            c0 = np.array([an[0], an[1] - 1.3, H + 0.55])
            f.add(Ellipsoid(c0, (0.85, 1.7, 0.58), _basis((0, 0, 1), fw)), k=0.3)
            f.add(Ellipsoid(c0 + np.array([0, -1.2, 0.0]), (0.7, 0.8, 0.5)), k=0.2)
        else:
            c0 = np.array([an[0], an[1], H + 1.2])
            f.add(Ellipsoid(c0 + np.array([0, -0.8, -0.4]), (0.8, 1.4, 0.6), _basis(_n((0, -1.0, -0.6)), (1, 0, 0))[:, [1, 2, 0]]), k=0.3)
    # ---- floor dressing: a spilled puddle and a dropped coin
    f.add(Ellipsoid((5.2, -5.8, H - 0.05), (1.6, 1.0, 0.25)), k=0.2)
    cl = np.array([-6.2, 3.6, H + 0.15])  # a dropped dishcloth, crumpled in two folds
    tc = config.fdm_pick(0.45, 0.9)
    f.add(Box(cl, (1.4, 1.0, tc / 2), 0.2, _basis((0.15, 0, 1.0), (1.0, 0.4, 0))), k=0.15)
    f.add(Ellipsoid(cl + np.array([0.6, 0.5, 0.4]), (1.1, 0.45, 0.4), _basis((0, 0, 1.0), (1.0, 0.4, 0))), k=0.2)
    f.add(Ellipsoid(cl + np.array([-0.5, -0.4, 0.3]), (0.9, 0.38, 0.32), _basis((0, 0, 1.0), (0.8, -0.6, 0))), k=0.2)
    f.add(Disc((-5.5, -6.2, H + 0.2), (0.1, 0, 1.0), 0.65, config.fdm_pick(0.6, 1.0), rr=0.1), k=0.08)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + m_body


def measure_height(m):
    """Crown of the skull above the base top (the bun sits behind it)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/barmaid.py",
#  "items": [
#   {"id": "detail:barmaid", "name": "Tavern Server", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/barmaid.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["bun", "skirt"],
#     "gear": ["apron", "cheese", "dishcloth", "loaf", "plate", "tankard", "tray"],
#     "pose": ["walking"],
#     "race": ["human"],
#     "role": ["tavern server"]}}
#  ]}
# ///
