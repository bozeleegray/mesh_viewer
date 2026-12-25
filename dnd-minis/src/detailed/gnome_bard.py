"""Gnome Bard (#28), Small, 25 mm base: a cheerful gnome bard playing a lute, the weight on the right
leg, the left heel raised with only the ball of the pointed shoe on the ground, hips cocked, the
shoulders leaning back a little and the head tilted, grinning.

Head: a big rounded nose, round rosy cheeks, a wide upturned smile, a short rounded beard with a curled
moustache, small pointed ears; a soft floppy cap with a band round the brow, the crown slumped to the
right, and a long feather rising from the band on the left side, sweeping back and curling at the tip
(barbs grooved on both faces).

Body: a doublet with a raised placket down the front carrying a row of buttons, quilted panes either side
(seams down the chest), padded wings round the armholes and a peascod point over the belt, a short flared skirt below the belt, puffed upper
sleeves with slashes showing puffs of the shirt beneath, fitted forearms with turned cuffs; a short cape
over the shoulders, fastened at each shoulder; hose and long pointed shoes with curled-up toes.

Lute: a pear-shaped bowl with a flat soundboard, a sound hole with a rosette ring, a bridge, a neck with
a raised fingerboard and fret lines, a pegbox bent sharply back with three tuning pegs on each side, and
four strings as 0.3 mm ridges from the bridge to the nut. The left hand wraps the neck from behind, its
fingers curling over the edge onto the strings; the right hand strums over the sound hole.
Cobblestone base.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere
from detailed import bandit_kit as kit
from detailed.biped import grad, lerp, tube
from detailed.canine import _basis, _n
from detailed.folk import Torus, cloth_noise
from detailed.human import (Inter, Plane, Skirt, Union, add_strap, arm_ops, head_ops, leg_ops, open_hand_ops,
                            solve_pose, surface_ring, torso_ops)

META = {"name": "Gnome Bard", "diam": 25.0, "size": "S", "height": 19.0, "color": (150, 128, 118)}
TAGS = {"category": "hero", "race": "gnome", "creature_type": "humanoid", "role": "bard", "weapons": [],
        "gear": ["lute"], "armor": "none", "features": ["cap", "beard", "moustache", "pointed ears", "cape"],
        "pose": "playing music"}
INFO = {}
CROWN = 19.0
RAISE = 0.95  # left heel lift (mm)


def pose(H):
    s = 0.68
    g = H - 0.15
    za = g + 1.35 * s
    p = {"scale": s, "head_scale": 1.5, "torso_mul": 0.85, "leg_mul": 0.95, "arm_mul": 0.92, "span_mul": 1.05,
         "pelvis": (0.0, 0.3, 0.0), "pelvis_rot": (0, -5, 8), "chest_rot": (-6, 4, -12), "head_rot": (-8, 9, 10),
         "ankle": {1: (2.0, -1.3, za + RAISE), -1: (-1.5, 0.5, za)},
         "toe": {1: (0.45, -0.9, 0), -1: (-0.35, -0.94, 0)},
         "knee_pole": {1: (0.3, -1.0, 0.0), -1: (-0.15, -1.0, 0.0)},
         "hand": {1: (3.0, -3.0, H + 9.0), -1: (-1.0, -3.0, H + 7.0)},
         "elbow_pole": {1: (0.6, 0.4, -0.7), -1: (-0.8, 0.5, -0.5)}}
    J0 = solve_pose(p)
    p["pelvis"] = (0.0, 0.3, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    return p, g


def shoe_ops(an, fwd, ground, sf, pitch=0.0):
    """Long pointed shoe whose toe curls up. pitch (rad) tips the foot forward about the ball (heel up)."""
    f = _n(np.array([fwd[0], fwd[1], 0.0]))
    z = np.array([0, 0, 1.0])
    f3 = _n(f * math.cos(pitch) - z * math.sin(pitch))
    u3 = _n(z * math.cos(pitch) + f * math.sin(pitch))
    sd = np.cross(f3, u3)
    M = np.stack([sd, f3, u3], 1)
    an = np.asarray(an, float)
    rf = config.r_feature
    heel = an - u3 * 0.55 * sf - f3 * 0.15 * sf
    body = [("add", Cone(an + u3 * 0.9 * sf, an, 0.62 * sf, 0.66 * sf), 0.2),  # hose into the shoe
            ("add", Ellipsoid(heel + f3 * 0.95 * sf, np.array([0.72, 1.55, 0.56]) * sf, M), 0.3),
            ("add", Ellipsoid(heel, np.array([0.66, 0.7, 0.62]) * sf, M), 0.25)]
    tb = heel + f3 * 2.2 * sf - u3 * 0.08 * sf
    pts = [tb, tb + f3 * 0.75 * sf + u3 * 0.02 * sf, tb + f3 * 1.35 * sf + u3 * 0.25 * sf,
           tb + f3 * 1.7 * sf + u3 * 0.62 * sf, tb + f3 * 1.75 * sf + u3 * 0.98 * sf]
    rr = [0.55 * sf, 0.42 * sf, rf(0.3 * sf), rf(0.22 * sf), rf(0.16)]
    det = [("add", Cone(pts[i], pts[i + 1], rr[i], rr[i + 1]), 0.12) for i in range(len(pts) - 1)]
    det.append(("add", Sphere(pts[-1], rf(0.2)), 0.05))
    det.append(("add", Torus(an + u3 * 0.25 * sf, u3, 0.66 * sf, rf(0.16)), 0.06))  # shoe top edge
    det.append(("sub", Cone(heel - u3 * 0.38 * sf + f3 * 2.3 * sf, heel - u3 * 0.38 * sf - f3 * 0.5 * sf, 0.06), 0.03))  # sole line
    return body, det, pts[-1]


class Lute:
    """Geometry of the lute: soundboard centre c, long axis a (toward the neck), soundboard normal nl."""

    def __init__(self, c, a, nl):
        self.c = np.asarray(c, float)
        self.a = _n(a)
        self.nl = _n(np.asarray(nl, float) - self.a * (np.asarray(nl, float) @ self.a))
        self.w = np.cross(self.nl, self.a)
        self.M = np.stack([self.w, self.nl, self.a], 1)  # local x: width, y: out of the soundboard, z: along
        self.L0 = 2.75  # body half length (lower lobe centre to top)
        self.neck0 = self.c + self.a * 3.0  # neck root on the soundboard plane
        self.neck_len = 4.5
        self.fb = 0.22  # fingerboard height above the soundboard plane

    def P(self, x, y, z):
        return self.c + self.w * x + self.nl * y + self.a * z

    def neck_pt(self, t, y=0.0, x=0.0):
        return self.neck0 + self.a * t + self.nl * y + self.w * x

    def body_prim(self):
        bowl = Union([Ellipsoid(self.P(0, 0, -0.4), np.array([2.55, 1.7, 2.7]), self.M),
                      Ellipsoid(self.P(0, 0, 1.5), np.array([1.6, 1.2, 1.75]), self.M)], k=0.7)
        return Inter(bowl, Plane(self.c, self.nl), 0.05)


def build_lute(f, L):
    rf = config.r_feature
    w, nl, a = L.w, L.nl, L.a
    f.add(L.body_prim(), k=0.0)
    # ribs on the bowl's back (resin only)
    if not config.FDM:
        for xx in (-1.5, -0.75, 0.0, 0.75, 1.5):
            pts = []
            for zz in np.linspace(-2.7, 2.7, 9):
                o = L.P(xx * 0.9, 0.2, zz)
                q = f.surface_point(o, -nl, t_max=3.0)
                if q is not None:
                    pts.append(q)
            for p0, p1 in zip(pts[:-1], pts[1:]):
                f.sub(Cone(p0, p1, 0.05), k=0.02)
    # neck and fingerboard
    nt = config.fdm_min(0.7, 1.0)
    f.add(Box(L.neck_pt(L.neck_len / 2, -nt / 2 + 0.05), (0.5, nt / 2, L.neck_len / 2 + 0.3), 0.15, L.M), k=0.15)
    f.add(Box(L.neck_pt(L.neck_len / 2 - 0.6, L.fb / 2), (0.52, L.fb / 2 + 0.06, L.neck_len / 2 + 0.6), 0.06, L.M), k=0.04)
    if not config.FDM:
        for t in (0.9, 1.6, 2.2, 2.7, 3.15):  # frets
            f.sub(Cone(L.neck_pt(t, L.fb + 0.06, -0.55), L.neck_pt(t, L.fb + 0.06, 0.55), 0.05), k=0.02)
    # pegbox bent sharply back, three pegs on each side
    top = L.neck_pt(L.neck_len)
    ang = math.radians(68)
    pb = _n(a * math.cos(ang) - nl * math.sin(ang))
    pn = np.cross(pb, w)
    Mp = np.stack([w, pn, pb], 1)
    pt = config.fdm_min(0.62, 1.0)
    f.add(Box(top + pb * 1.0 - nl * 0.2, (0.45, pt / 2, 1.1), 0.15, Mp), k=0.12)
    f.add(Cone(top - a * 0.1 + nl * 0.1, top + a * 0.05 + nl * 0.1, 0.22), k=0.05)  # nut
    for j in range(3):
        q = top + pb * (0.45 + 0.55 * j) - nl * 0.2
        for sg in (-1, 1):
            e = q + w * sg * 0.95
            f.add(Cone(q, e, rf(0.17), rf(0.15)), k=0.04)
            f.add(Ellipsoid(e + w * sg * 0.12, np.array([0.18, config.fdm_pick(0.34, 0.5), 0.34]), Mp), k=0.04)  # peg head
    # sound hole and rosette, bridge
    hole = L.P(0, 0, 0.9)
    f.sub(Cone(hole + nl * 0.5, hole - nl * config.fdm_pick(0.45, 0.25), 0.72), k=0.05)
    f.add(Torus(hole + nl * 0.02, nl, 0.98, config.fdm_pick(0.09, 0.14)), k=0.03)
    if not config.FDM:
        for k_ in range(10):  # rosette beads
            th = 2 * math.pi * k_ / 10
            f.add(Sphere(hole + (w * math.cos(th) + a * math.sin(th)) * 1.16, 0.08), k=0.02)
    br = L.P(0, 0.15, -1.8)
    f.add(Box(br, (0.85, 0.16, 0.18), 0.08, L.M), k=0.04)
    f.add(Box(L.P(0, 0.06, -1.9), (0.95, 0.07, 0.4), 0.05, L.M), k=0.03)  # bridge plate
    # strings: four 0.3 mm ridges from the bridge to the nut
    rs = config.fdm_pick(0.15, 0.3)
    sink = config.fdm_pick(0.0, 0.18)
    for x in (-0.33, -0.11, 0.11, 0.33):
        p0 = br + w * x + nl * (0.2 - sink)
        p1 = L.neck_pt(-0.2, L.fb + 0.12 - sink, x * 0.75)
        p2 = L.neck_pt(L.neck_len - 0.05, L.fb + 0.12 - sink, x * 0.65)
        f.add(Cone(p0, p1, rs), k=0.02)
        f.add(Cone(p1, p2, rs), k=0.02)
        f.add(Cone(p2, top + pb * 0.4 - nl * 0.05 + w * x * 0.6, rs), k=0.02)
    return hole, br


def fret_hand(f, L, t, s):
    """Left hand round the neck at t: palm behind the neck, thumb up its back, fingers curling over the
    lower edge onto the strings."""
    rf = config.r_feature
    w, nl, a = L.w, L.nl, L.a
    dn = -w if (-w)[2] < 0 else w  # the edge of the neck that faces the ground
    c = L.neck_pt(t, -0.55, 0.0) + dn * 0.55
    M = np.stack([a, nl, dn], 1)
    f.add(Ellipsoid(c - nl * 0.15 + dn * 0.25, np.array([0.75, 0.42, 0.62]) * s / 0.68 * 0.68, M), k=0.15)
    tips = []
    for i in range(4):
        along = (-0.62 + 0.42 * i)
        b0 = c + a * along * 0.9 + dn * 0.35
        b1 = L.neck_pt(t + along, L.fb * 0.5, 0.0) + dn * 0.78
        b2 = L.neck_pt(t + along + 0.05, L.fb + 0.28, 0.0) + dn * (0.32 - 0.04 * i)
        tube(f, [b0, b1, b2], [rf(0.24), rf(0.22), rf(0.2)], k=0.08)
        f.add(Sphere(b2, rf(0.2)), k=0.04)
        tips.append(b2)
    th = [c - a * 0.55 - dn * 0.2, L.neck_pt(t - 0.35, -0.75, 0.0) - dn * 0.35, L.neck_pt(t + 0.2, -0.65, 0.0) - dn * 0.55]
    tube(f, th, [rf(0.3), rf(0.26), rf(0.23)], k=0.1)  # thumb up the back of the neck
    return c


def build(seed=28):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.075, 0.085))
    rf = config.r_feature
    p, g = pose(H)
    J = solve_pose(p)
    s, hs = J["s"], J["hs"]
    Rp, Rc, Rh = J["Rp"], J["Rc"], J["Rh"]
    pel = J["pelvis"]
    rng = np.random.default_rng(seed)
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    Pp = lambda q: pel + Rp @ (np.asarray(q, float) * s)
    up_c = Rc @ np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    # ---- the lute: body at the right hip in front of the belly, neck rising to the left
    a_l = _n(Rc @ np.array([0.92, -0.12, 0.62]))
    n_l = _n(Rc @ np.array([0.12, -1.0, 0.1]))
    L = Lute(Pp((-1.8, -4.5, 1.9)), a_l, n_l)
    t_fret = 2.45
    lhand_c = L.neck_pt(t_fret, -0.55) + (-L.w if (-L.w)[2] < 0 else L.w) * 0.55
    hole = L.P(0, 0, 0.9)
    r_c = hole + L.nl * 0.6 - L.a * 0.15 + L.w * 0.0
    p["hand"] = {1: tuple(lhand_c - L.nl * 0.35), -1: tuple(r_c)}
    J = solve_pose(p)
    ops, det = [], []
    ops += torso_ops(J, belly=0.5, chest_mul=1.02)
    ops += kit.torso_extra_ops(J)
    sf = s * 1.15
    shoes = []
    for sx in (-1, 1):
        ops += kit.arm_ops(J, sx, sleeve=0.95)
        ops += kit.leg_ops(J, sx, trouser=0.9)
        pitch = math.atan2(RAISE, 1.9 * sf) if sx == 1 else 0.0
        b, d_, tip = shoe_ops(J[("ankle", sx)], J[("toe", sx)], g, sf, pitch)
        ops += b
        shoes += d_
        INFO.setdefault("shoe_tip_r", []).append(round(float(np.hypot(*tip[:2])), 2))
    hb, hd, P = kit.head_ops(J, ears=False, hair=None, jaw=1.05)
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
    face = [("add", Sphere(P((0, -2.62, -0.62)), 0.62 * hs), 0.2),  # big round nose
            ("add", E((0, -2.3, -0.1), (0.36, 0.4, 0.5)), 0.2)]
    for sx in (-1, 1):
        face.append(("add", Sphere(P((sx * 0.38, -2.5, -0.92)), 0.3 * hs), 0.1))  # nostril wings
        face.append(("add", E((sx * 1.1, -1.78, -0.68), (0.7, 0.55, 0.6)), 0.25))  # round rosy cheeks
        face.append(("add", Cone(P((sx * 0.25, -2.2, 0.62)), P((sx * 0.65, -2.17, 0.9)), rf(0.13 * hs), rf(0.12 * hs)), 0.06))  # raised, arched brows
        face.append(("add", Cone(P((sx * 0.65, -2.17, 0.9)), P((sx * 1.08, -1.95, 0.72)), rf(0.12 * hs), rf(0.1 * hs)), 0.06))
        face.append(("sub", Cone(P((sx * 0.98, -2.0, -0.12)), P((sx * 1.25, -1.8, 0.05)), 0.06 * hs), 0.03))  # laugh lines at the eyes
        root = P((sx * 1.95, 0.2, -0.3))  # small pointed ears
        tip = root + Rh @ np.array([sx * 0.95, 0.55, 0.55]) * hs
        nr = _n(Rh @ np.array([sx * 0.4, -1.0, 0.1]))
        face.append(("add", Ellipsoid(lerp(root, tip, 0.4), (0.5 * hs, config.fdm_pick(0.34, 0.5), 0.72 * hs), _basis(tip - root, nr)), 0.12))
        face.append(("add", Cone(lerp(root, tip, 0.5), tip, rf(0.3), rf(0.2)), 0.1))
    beard = [("add", E((0, -1.25, -1.85), (1.6, 0.95, 1.0)), 0.35), ("add", E((0, -1.75, -2.35), (0.95, 0.6, 0.62)), 0.3)]
    for sx in (-1, 1):  # curled moustache, ends turned up
        beard.append(("add", Cone(P((sx * 0.15, -2.55, -1.2)), P((sx * 0.85, -2.3, -1.35)), rf(0.24 * hs), rf(0.18 * hs)), 0.08))
        beard.append(("add", Cone(P((sx * 0.85, -2.3, -1.35)), P((sx * 1.15, -2.05, -1.0)), rf(0.18 * hs), rf(0.13 * hs)), 0.06))
    smile = [P((x, -2.3 - 0.18 * (1 - (x / 0.8) ** 2), -1.72 + 0.32 * (x / 0.8) ** 2)) for x in np.linspace(-0.8, 0.8, 9)]
    # ---- doublet skirt, cape
    waist = Pp((0, 0, 1.6))
    skirt = Skirt((pel[0], pel[1] - 0.1, 0), 3.2 * s, 2.7 * s, waist[2] + 0.15, pel[2] - 1.6 * s, config.fdm_pick(0.7, 1.3),
                  flare=0.45, open0=0.12, open1=0.3, folds=(0.12, 10), hem_amp=0.1, vent=config.fdm_pick(0.12, 0.0), yaw=-8)
    z_sh = J["chest"][2] + 2.05 * s
    cape = Skirt((J["chest"][0], J["chest"][1] + 0.4, 0), 4.3 * s, 2.9 * s, z_sh, J["chest"][2] - 1.6 * s,
                 config.fdm_pick(0.75, 1.3), flare=0.35, open0=1.25, open1=1.5, folds=(0.16, 11), hem_amp=0.15,
                 vent=0.0, yaw=-12)
    allops = ops + hb + hd + face + beard + [("add", skirt, 0), ("add", cape, 0), ("add", L.body_prim(), 0)]
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.6, np.max(his, 0) + 1.6
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    lo[2] = max(lo[2], H - 1.0)
    hi[2] = max(hi[2], J["crown"][2] + 4.5)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.0)
        f.apply(q, op, k)
    for op, q, k in shoes:
        f.apply(q, op, k)
    f.apply(skirt, "add", 0.2)
    # ---- puffed, slashed upper sleeves; fitted forearms with turned cuffs
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        ua = _n(el - sh)
        Mu = _basis(ua, up_c)
        c = lerp(sh, el, 0.45)
        f.add(Ellipsoid(c, np.array([1.32, 1.32, 1.65]) * s, np.stack([Mu[:, 0], Mu[:, 1], ua], 1)), k=0.25)
        f.add(Torus(lerp(sh, el, 0.86), ua, 0.95 * s, rf(0.16)), k=0.08)  # band gathering the puff above the elbow
        for j in range(6):
            th = 2 * math.pi * j / 6 + 0.3
            rad = Mu[:, 0] * math.cos(th) + Mu[:, 1] * math.sin(th)
            q0 = f.surface_point(c - ua * 0.9 * s, rad, t_max=3.0)
            q1 = f.surface_point(c + ua * 0.9 * s, rad, t_max=3.0)
            if q0 is None or q1 is None:
                continue
            if not config.FDM:
                f.sub(Cone(q0, q1, 0.12), k=0.05)  # slash
            f.add(Ellipsoid(lerp(q0, q1, 0.5) - rad * 0.05, np.array([0.28, 0.28, 0.75]) * np.array([1, 1, s / 0.68]),
                            _basis(q1 - q0, rad)), k=0.06)  # shirt puffing through the slash
        af = _n(wr - el)
        f.add(Cone(wr - af * 0.75 * s, wr - af * 0.05, 0.72 * s, 0.86 * s), k=0.05)  # turned cuff
        f.add(Torus(wr - af * 0.05, af, 0.84 * s, rf(0.14)), k=0.04)
    cloth_noise(f, J, seed, amp=0.03, cell=1.0, keep_clear=[(J["head"], 3.2 * hs), (L.c, 4.0)])
    # ---- detail pass: the doublet. A raised placket down the front (the buttons sit on it), quilted
    # panes either side of it (seams running down the chest and belly, resin), a padded roll ("wing")
    # round each armhole, and a peascod point dipping over the belt at the front
    pl = [f.surface_point(Pc((0, 0, zz)), fwd_c, t_max=6.0) for zz in np.linspace(-1.9, 2.1, 11)]
    pl = [q for q in pl if q is not None]
    for a_, b_ in zip(pl[:-1], pl[1:]):
        f.add(Cone(a_, b_, config.fdm_pick(0.34, 0.5)), k=0.12)  # placket
    if not config.FDM:
        for xx in (-2.0, -1.1, 1.1, 2.0):
            d0 = _n(fwd_c + Rc @ np.array([xx * 0.22, 0, 0]))
            sm_ = [f.surface_point(Pc((xx * 0.45, 0, zz)), d0, t_max=6.0) for zz in np.linspace(-1.7, 1.9, 9)]
            sm_ = [q for q in sm_ if q is not None]
            for a_, b_ in zip(sm_[:-1], sm_[1:]):
                f.sub(Cone(a_, b_, 0.11), k=0.06)  # quilting seam
    for sx in (-1, 1):
        sh_, el_ = J[("sh", sx)], J[("elbow", sx)]
        f.add(Torus(lerp(sh_, el_, 0.08) + up_c * 0.15 * s, _n(el_ - sh_), 1.2 * s, config.fdm_pick(0.32, 0.5)), k=0.15)  # wing
    qp = f.surface_point(Pp((0, 0, 1.3)), Rp @ np.array([0, -1.0, 0]), t_max=6.0)
    if qp is not None:
        f.add(Ellipsoid(qp - fwd_c * 0.1 - up_c * 0.2, np.array([0.9, 0.45, 0.8]) * s, Rc), k=0.3)  # peascod point
    # ---- buttons down the doublet front, belt with buckle
    for zz in np.linspace(-1.4, 1.6, 5):
        q = f.surface_point(Pc((0, 0, zz)), fwd_c, t_max=6.0)
        if q is not None:
            f.add(Sphere(q + grad(f, q) * 0.06, rf(0.3)), k=0.03)
    belt = surface_ring(f, waist, Rp @ np.array([0, 0, 1.0]), Rp @ np.array([0, -1.0, 0]), 0.3, n=40, out=0.05)
    add_strap(f, belt, waist, config.fdm_pick(0.62, 1.05), config.fdm_min(0.3, 1.0), k=0.08)
    if belt:
        fp = Rp @ np.array([0, -1.0, 0])
        front = min(belt, key=lambda q: q @ (-fp))
        Mb = _basis(fp, Rp @ np.array([0, 0, 1.0]))[:, [0, 2, 1]]
        f.add(Box(front + fp * 0.2, np.array([0.42, config.fdm_min(0.18, 0.5), 0.42]), 0.1, Mb), k=0.05)
        if not config.FDM:
            f.sub(Box(front + fp * 0.36, np.array([0.24, 0.15, 0.22]), 0.05, Mb), k=0.03)
    # ---- cape and clasps
    f.apply(cape, "add", 0.25)
    col = [Pc((math.sin(a) * 4.1, 0.45 + math.cos(a) * 2.3, 2.35 - 0.12 * abs(a))) for a in np.linspace(-1.9, 1.9, 17)]
    for a_, b_ in zip(col[:-1], col[1:]):
        f.add(Cone(a_, b_, 0.72 * s), k=0.3)
    for e in (col[0], col[-1]):
        q = f.surface_point(e - fwd_c * 1.2, fwd_c + up_c * 0.6, t_max=3.0)
        if q is not None:
            nq = grad(f, q)
            f.add(Sphere(q + nq * 0.15, rf(0.32)), k=0.04)
    # ---- head, face, beard
    for op, q, k in hb + hd:
        q.pad = max(q.pad, 0.5)
        f.apply(q, op, k)
    for op, q, k in face + beard:
        f.apply(q, op, k)
    for a_, b_ in zip(smile[:-1], smile[1:]):
        f.sub(Cone(a_, b_, 0.08 * hs), k=0.04)
    if not config.FDM:  # beard strands
        for i in range(9):
            x = -1.2 + 0.3 * i
            o = P((x, -1.0, -1.7))
            d0 = _n(Rh @ np.array([x * 0.25, -1.0, -0.6]))
            q0 = f.surface_point(o, d0, t_max=3.0)
            q1 = f.surface_point(P((x * 0.75, -1.2, -2.6)), d0, t_max=3.0)
            if q0 is not None and q1 is not None:
                f.sub(Cone(q0, q1, 0.06), k=0.03)
    # ---- floppy cap: band round the brow, crown slumped to the right, feather on the left
    up_h = Rh @ np.array([0, 0, 1.0])
    band_c = P((0, 0.15, 0.95))
    band_n = _n(Rh @ np.array([0.05, 0.12, 1.0]))
    band_pts = surface_ring(f, band_c, band_n, Rh @ np.array([0, -1.0, 0]), 0.3, n=36, out=0.0)
    add_strap(f, band_pts, band_c, 0.85 * hs, config.fdm_min(0.45, 1.0), k=0.12)
    f.add(Ellipsoid(P((-0.35, 0.35, 1.75)), np.array([2.3, 2.35, 1.2]) * hs, Rh @ np.array(
        [[math.cos(0.25), 0, math.sin(0.25)], [0, 1, 0], [-math.sin(0.25), 0, math.cos(0.25)]])), k=0.25)
    f.add(Ellipsoid(P((-1.7, 0.6, 1.55)), np.array([1.1, 1.3, 0.75]) * hs, Rh), k=0.35)  # slumped side
    # feather: quill from the band on the left, rising back, the tip curling down
    fq = P((1.95, 0.4, 1.15))
    fpts, fw = [], []
    for t in np.linspace(0, 1, 12):
        ang = math.radians(25 + 150 * t ** 1.4)
        r_ = 2.6 + 1.2 * t
        fpts.append(fq + Rh @ (np.array([0.35 * t, -0.5 + r_ * (1 - math.cos(ang)) * 0.75, r_ * math.sin(ang) * 0.9]) * hs * 0.8))
        fw.append(max(0.2, 0.92 * math.sin(math.pi * min(1.0, 0.12 + t * 0.95))))
    side_h = Rh @ np.array([1.0, 0, 0])
    ft = config.fdm_pick(0.74, 1.3)
    for j in range(len(fpts) - 1):
        a_, b_ = fpts[j], fpts[j + 1]
        tg = _n(b_ - a_)
        nrm = _n(side_h - tg * (side_h @ tg))
        M = _basis(tg, nrm)  # columns: width (in the vane plane), thickness (normal), length
        Lg = float(np.linalg.norm(b_ - a_))
        if config.FDM:  # flat vane of constant thickness out to its rounded edge
            f.add(Box(lerp(a_, b_, 0.5), np.array([max(fw[j] * hs * 0.75, 0.62), ft / 2, Lg / 2 + 0.15]), 0.45 * ft, M), k=0.15)
        else:
            f.add(Ellipsoid(lerp(a_, b_, 0.5), np.array([fw[j] * hs * 0.85, ft / 2, Lg * 0.75 + 0.15]), M), k=0.15)
        if not config.FDM and 1 <= j <= len(fpts) - 3:
            for sg in (-1, 1):  # barbs grooved on both faces
                for k_ in range(2):
                    m = lerp(a_, b_, 0.25 + 0.5 * k_)
                    e = m + M[:, 0] * sg * fw[j] * hs * 0.75 + tg * 0.3 * (-1)
                    for fs in (-1, 1):
                        f.sub(Cone(m + nrm * fs * ft * 0.5, e + nrm * fs * ft * 0.45, 0.05), k=0.02)
    tube(f, [fq - (fpts[1] - fq) * 0.3] + fpts[:-3], [rf(0.2)] * (len(fpts) - 2), k=0.06)  # quill
    INFO["feather_top"] = float(max(q[2] for q in fpts) - H)
    # ---- the lute, then the hands on it
    f.add(Ellipsoid(L.c - L.nl * 1.25 - L.a * 0.2, np.array([1.9, 1.05, 2.3]), L.M), k=0.45)  # bowl pressed against the belly
    hole, br = build_lute(f, L)
    fret_hand(f, L, t_fret, s)
    # right hand strumming: palm toward the soundboard, fingers down across the strings over the hole
    rax = _n(-L.a * 0.55 - (L.w if L.w[2] > 0 else -L.w) * 0.8)
    for op, q, k in open_hand_ops(r_c, rax, -L.nl, s=config.fdm_pick(0.82, 1.1), spread=0.7):
        f.apply(q, op, k)
    for op, q, k in [("add", Cone(J[("wrist", -1)], r_c, 0.55 * s, 0.5 * s), 0.15)]:
        f.apply(q, op, k)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    INFO["lute_r"] = float(max(np.hypot(*q[:2]) for q in (L.P(0, 0, -2.6), L.P(2.1, 0, -0.3), L.P(-2.1, 0, -0.3))))
    base, _ = textured_base(D, "cobblestone", seed=seed)
    return base + m_body


def measure_height(m):
    """Crown of the skull above the base top (the cap and feather rise above it)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gnome_bard.py",
#  "items": [
#   {"id": "detail:gnome_bard", "name": "Gnome Bard", "kind": "hero", "size": "S", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/gnome_bard.jpg", "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["beard", "cap", "cape", "moustache", "pointed ears"],
#     "gear": ["lute"],
#     "pose": ["playing music"],
#     "race": ["gnome"],
#     "role": ["bard"]}}
#  ]}
# ///
