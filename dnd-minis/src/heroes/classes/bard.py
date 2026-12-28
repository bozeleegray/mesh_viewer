"""Bard: a cheerful minstrel playing a lute, the weight on the right leg, hips cocked, the shoulders leaning
back a little and the head tilted (port of the Gnome Bard detail pass, #28, onto any race; the lute is
sized to the player and the race supplies the face).

A doublet with a row of buttons down the front and a short flared skirt below a buckled belt; puffed upper
sleeves gathered above the elbow by a band, slashed to show puffs of the shirt beneath; fitted forearms
with turned cuffs; a short cape over the shoulders with a rolled collar, buttoned at each shoulder; hose
and long pointed shoes with curled-up toes. Headgear: a soft floppy cap with a band round the brow, its
crown slumped to one side, and a long feather rising from the band, sweeping back and curling at the tip
(barbs grooved on both faces). Lute: a pear-shaped staved bowl pressed against the belly, a flat
soundboard, a sound hole with a rosette ring, a bridge on its plate, a neck with a raised fingerboard and
frets, a pegbox bent sharply back with three tuning pegs on each side, four strings from the bridge to the
nut. The left hand wraps the neck from behind, its fingers curling over the edge onto the strings; the
right hand strums over the sound hole. Cobblestone base.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere
from detailed import bandit_kit as kit
from detailed.biped import grad, lerp, tube
from detailed.canine import _basis, _n
from detailed.folk import Torus, cloth_noise
from detailed.gnome_bard import shoe_ops
from detailed.human import Inter, Plane, Skirt, Union, add_strap, open_hand_ops, solve_pose, surface_ring, torso_ops

from heroes.core import ClassKit
from heroes.headgear import fitted

TAGS = {"role": "bard", "weapons": [], "gear": ["lute", "belt"], "armor": "none",
        "features": ["feathered cap", "doublet", "slashed sleeves", "cape", "pointed shoes"], "pose": "playing lute"}


class Lute:
    """Lute geometry scaled by k: soundboard centre c, long axis a (toward the neck), soundboard normal nl."""

    def __init__(self, c, a, nl, k=1.0):
        self.k = k
        self.c = np.asarray(c, float)
        self.a = _n(a)
        self.nl = _n(np.asarray(nl, float) - self.a * (np.asarray(nl, float) @ self.a))
        self.w = np.cross(self.nl, self.a)
        self.M = np.stack([self.w, self.nl, self.a], 1)
        self.neck0 = self.c + self.a * 3.0 * k
        self.neck_len = 4.5 * k
        self.fb = 0.22 * k

    def P(self, x, y, z):
        k = self.k
        return self.c + self.w * x * k + self.nl * y * k + self.a * z * k

    def neck_pt(self, t, y=0.0, x=0.0):
        return self.neck0 + self.a * t + self.nl * y + self.w * x

    def body_prim(self):
        k = self.k
        bowl = Union([Ellipsoid(self.P(0, 0, -0.4), np.array([2.55, 1.7, 2.7]) * k, self.M),
                      Ellipsoid(self.P(0, 0, 1.5), np.array([1.6, 1.2, 1.75]) * k, self.M)], k=0.7 * k)
        return Inter(bowl, Plane(self.c, self.nl), 0.05)


def build_lute(f, L):
    rf, k = config.r_feature, L.k
    w, nl, a = L.w, L.nl, L.a
    f.add(L.body_prim(), k=0.0)
    if not config.FDM:  # stave seams round the bowl
        for xx in (-1.5, -0.75, 0.0, 0.75, 1.5):
            pts = [q for q in (f.surface_point(L.P(xx * 0.9, 0.2, zz), -nl, t_max=3.0 * k) for zz in np.linspace(-2.7, 2.7, 9)) if q is not None]
            for p0, p1 in zip(pts[:-1], pts[1:]):
                f.sub(Cone(p0, p1, 0.05), k=0.02)
    nt = config.fdm_min(0.7 * k, 1.0)
    f.add(Box(L.neck_pt(L.neck_len / 2, -nt / 2 + 0.05), (0.5 * k, nt / 2, L.neck_len / 2 + 0.3 * k), 0.15, L.M), k=0.15)
    f.add(Box(L.neck_pt(L.neck_len / 2 - 0.6 * k, L.fb / 2), (0.52 * k, L.fb / 2 + 0.06, L.neck_len / 2 + 0.6 * k), 0.06, L.M), k=0.04)
    if not config.FDM:
        for t in (0.9, 1.6, 2.2, 2.7, 3.15):
            f.sub(Cone(L.neck_pt(t * k, L.fb + 0.06, -0.55 * k), L.neck_pt(t * k, L.fb + 0.06, 0.55 * k), 0.05), k=0.02)
    top = L.neck_pt(L.neck_len)
    ang = math.radians(68)
    pb = _n(a * math.cos(ang) - nl * math.sin(ang))
    pn = np.cross(pb, w)
    Mp = np.stack([w, pn, pb], 1)
    pt = config.fdm_min(0.62 * k, 1.0)
    f.add(Box(top + pb * 1.0 * k - nl * 0.2 * k, (0.45 * k, pt / 2, 1.1 * k), 0.15, Mp), k=0.12)
    f.add(Cone(top - a * 0.1 * k + nl * 0.1 * k, top + a * 0.05 * k + nl * 0.1 * k, 0.22 * k), k=0.05)
    for j in range(3):
        q = top + pb * (0.45 + 0.55 * j) * k - nl * 0.2 * k
        for sg in (-1, 1):
            e = q + w * sg * 0.95 * k
            f.add(Cone(q, e, rf(0.17), rf(0.15)), k=0.04)
            f.add(Ellipsoid(e + w * sg * 0.12 * k, np.array([max(0.3, 0.18 * k), config.fdm_pick(0.34, 0.5), max(0.34, 0.34 * k)]), Mp), k=0.04)
    hole = L.P(0, 0, 0.9)
    f.sub(Cone(hole + nl * 0.5 * k, hole - nl * config.fdm_pick(0.45, 0.25) * k, 0.72 * k), k=0.05)
    f.add(Torus(hole + nl * 0.02, nl, 0.98 * k, config.fdm_pick(0.09, 0.14)), k=0.03)
    if not config.FDM:
        for k_ in range(10):
            th = 2 * math.pi * k_ / 10
            f.add(Sphere(hole + (w * math.cos(th) + a * math.sin(th)) * 1.16 * k, 0.08), k=0.02)
    br = L.P(0, 0.15, -1.8)
    f.add(Box(br, (0.85 * k, max(0.3, 0.16 * k), max(0.3, 0.18 * k)), 0.08, L.M), k=0.04)
    f.add(Box(L.P(0, 0.06, -1.9), (0.95 * k, 0.07 * k, 0.4 * k), 0.05, L.M), k=0.03)
    rs = config.fdm_pick(0.2, 0.3)  # strings read as ridges, half sunk into the fingerboard
    sink = config.fdm_pick(0.1, 0.18)
    for x in (-0.33, -0.11, 0.11, 0.33):
        p0 = br + w * x * k + nl * (0.2 * k - sink)
        p1 = L.neck_pt(-0.2 * k, L.fb + 0.12 - sink, x * 0.75 * k)
        p2 = L.neck_pt(L.neck_len - 0.05, L.fb + 0.12 - sink, x * 0.65 * k)
        f.add(Cone(p0, p1, rs), k=0.02)
        f.add(Cone(p1, p2, rs), k=0.02)
        f.add(Cone(p2, top + pb * 0.4 * k - nl * 0.05 + w * x * 0.6 * k, rs), k=0.02)
    return hole, br


def fret_hand(f, L, t, s):
    """Left hand round the neck at t: palm behind the neck, thumb up its back, fingers over the strings."""
    rf, k = config.r_feature, L.k
    w, nl, a = L.w, L.nl, L.a
    dn = -w if (-w)[2] < 0 else w
    c = L.neck_pt(t, -0.55 * k) + dn * 0.55 * k
    M = np.stack([a, nl, dn], 1)
    f.add(Ellipsoid(c - nl * 0.15 * k + dn * 0.25 * k, np.array([0.75, 0.42, 0.62]) * k, M), k=0.15)
    for i in range(4):
        along = (-0.62 + 0.42 * i) * k
        b0 = c + a * along * 0.9 + dn * 0.35 * k
        b1 = L.neck_pt(t + along, L.fb * 0.5) + dn * 0.78 * k
        b2 = L.neck_pt(t + along + 0.05 * k, L.fb + 0.28 * k) + dn * (0.32 - 0.04 * i) * k
        tube(f, [b0, b1, b2], [rf(0.24 * k), rf(0.22 * k), rf(0.2 * k)], k=0.08)
        f.add(Sphere(b2, rf(0.2 * k)), k=0.04)
    th = [c - a * 0.55 * k - dn * 0.2 * k, L.neck_pt(t - 0.35 * k, -0.75 * k) - dn * 0.35 * k, L.neck_pt(t + 0.2 * k, -0.65 * k) - dn * 0.55 * k]
    tube(f, th, [rf(0.3 * k), rf(0.26 * k), rf(0.23 * k)], k=0.1)
    return c


def feather_cap(f, hero, J2, P2):
    """Soft floppy cap: a band round the brow, the crown slumped to the right, a long curling feather."""
    hs, Rh = J2["hs"], hero.Rh
    rf = config.r_feature
    band_c = P2((0, 0.15, 0.95))
    band_n = _n(Rh @ np.array([0.05, 0.12, 1.0]))
    band_pts = surface_ring(f, band_c, band_n, Rh @ np.array([0, -1.0, 0]), 0.3, n=36, out=0.0, t_max=5.0 * hs)
    add_strap(f, band_pts, band_c, 0.85 * hs, config.fdm_min(0.45, 1.0), k=0.12)
    tilt = np.array([[math.cos(0.25), 0, math.sin(0.25)], [0, 1, 0], [-math.sin(0.25), 0, math.cos(0.25)]])
    f.add(Ellipsoid(P2((-0.35, 0.35, 1.75)), np.array([2.3, 2.35, 1.2]) * hs, Rh @ tilt), k=0.25)
    f.add(Ellipsoid(P2((-1.7, 0.6, 1.55)), np.array([1.1, 1.3, 0.75]) * hs, Rh), k=0.35)
    fq = P2((1.95, 0.4, 1.15))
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
        M = _basis(tg, nrm)
        Lg = float(np.linalg.norm(b_ - a_))
        if config.FDM:
            f.add(Box(lerp(a_, b_, 0.5), np.array([max(fw[j] * hs * 0.75, 0.62), ft / 2, Lg / 2 + 0.15]), 0.45 * ft, M), k=0.15)
        else:
            f.add(Ellipsoid(lerp(a_, b_, 0.5), np.array([fw[j] * hs * 0.85, ft / 2, Lg * 0.75 + 0.15]), M), k=0.15)
        if not config.FDM and 1 <= j <= len(fpts) - 3:
            for sg in (-1, 1):
                for k_ in range(2):
                    m = lerp(a_, b_, 0.25 + 0.5 * k_)
                    e = m + M[:, 0] * sg * fw[j] * hs * 0.75 - tg * 0.3
                    for fs in (-1, 1):
                        f.sub(Cone(m + nrm * fs * ft * 0.5, e + nrm * fs * ft * 0.45, 0.05), k=0.02)
    tube(f, [fq - (fpts[1] - fq) * 0.3] + fpts[:-3], [rf(0.2)] * (len(fpts) - 2), k=0.06)


class Bard(ClassKit):
    KEY = "bard"
    NAME = "Bard"
    RUST = True
    HEADGEAR = ("cap", "none")
    BASE = "cobblestone"
    TAGS = TAGS

    def stance(self, hero):
        return {"pelvis_rot": (0, -5, 8), "chest_rot": (-6, 4, -12), "head_rot": (-8, 9, 10),
                "toe": {1: (0.45, -0.9, 0), -1: (-0.35, -0.94, 0)},
                "knee_pole": {1: (0.3, -1.0, 0.0), -1: (-0.15, -1.0, 0.0)},
                "elbow_pole": {1: (0.6, 0.4, -0.7), -1: (-0.8, 0.5, -0.5)},
                "feet": {1: (2.6, -1.8), -1: (-2.0, 0.7)}, "crouch": 0.92, "pelvis_xy": (0.0, 0.44),
                "hands": {1: (0.72, -4.76, -8.18), -1: (2.97, -4.15, -9.51)}}

    def setup(self, hero):
        J, s, gi = hero.J, hero.s, hero.girth
        Rc = hero.Rc
        k = float(np.clip(s / 0.68 * 0.92, 0.9, 1.45))
        a_l = _n(Rc @ np.array([0.92, -0.12, 0.62]))
        n_l = _n(Rc @ np.array([0.12, -1.0, 0.1]))
        # the lute sits against the belly: centre from the pelvis frame, pushed out for bulky races
        L = Lute(hero.Pp((-1.8 * gi, -4.5 * gi * (0.68 / s) ** 0.3, 1.9)), a_l, n_l, k)
        self.L, self.k = L, k
        self.t_fret = 2.45 * k
        dn = -L.w if (-L.w)[2] < 0 else L.w
        lhand = L.neck_pt(self.t_fret, -0.55 * k) + dn * 0.55 * k
        hole = L.P(0, 0, 0.9)
        self.r_c = hole + L.nl * 0.6 * k - L.a * 0.15 * k
        hero.pose["hand"] = {1: tuple(lhand - L.nl * 0.35 * k), -1: tuple(self.r_c)}
        hero.set_joints(solve_pose(hero.pose))
        J = hero.J
        pel = J["pelvis"]
        self.waist = hero.Pp((0, 0, 1.6))
        self.skirt = Skirt((pel[0], pel[1] - 0.1 * s, 0), 3.2 * s * gi, 2.7 * s * gi, self.waist[2] + 0.15 * s, pel[2] - 1.6 * s,
                           config.fdm_pick(1.0, 1.3), flare=0.45, open0=0.12, open1=0.3, folds=(0.12, 10), hem_amp=0.1,
                           vent=config.fdm_pick(0.12, 0.0), yaw=-8)
        self.cape = None
        if not hero.has("no_cloak"):
            z_sh = J["chest"][2] + 2.05 * s
            self.cape = Skirt((J["chest"][0], J["chest"][1] + 0.4 * s, 0), 4.3 * s * gi, 2.9 * s * gi, z_sh, J["chest"][2] - 1.6 * s,
                              config.fdm_pick(0.95, 1.3), flare=0.35, open0=1.25, open1=1.5, folds=(0.16, 11), hem_amp=0.15,
                              vent=0.0, yaw=-12)
        hero.extents.append(L.neck_pt(L.neck_len + 3.0 * k))

    def body_ops(self, hero):
        J, s = hero.J, hero.s
        b = hero.body["bulk"]
        ops = torso_ops(J, belly=0.4 + hero.body["belly"], chest_mul=1.02 * hero.body["chest_mul"]) + kit.torso_extra_ops(J)
        det = []
        sf = s * 1.15 * hero.body.get("foot_mul", 1.0)
        for sx in (-1, 1):
            ops += kit.arm_ops(J, sx, sleeve=0.95 * b)
            ops += kit.leg_ops(J, sx, trouser=0.92 * b)
            if not hero.race.FEET:
                bo, de, _tip = shoe_ops(J[("ankle", sx)], J[("toe", sx)], hero.g, sf, 0.0)
                ops += bo
                det += de
        return ops, det

    def prims(self, hero):
        out = [("add", self.skirt, 0), ("add", self.L.body_prim(), 0)]
        if self.cape is not None:
            out.append(("add", self.cape, 0))
        return out

    def dress(self, f, hero):
        J, s, gi = hero.J, hero.s, hero.girth
        Rp, up_c, fwd_c = hero.Rp, hero.up_c, hero.fwd_c
        rf = config.r_feature
        b = hero.body["bulk"]
        f.apply(self.skirt, "add", 0.2)
        for sx in (-1, 1):  # puffed, slashed upper sleeves; turned cuffs
            sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
            ua = _n(el - sh)
            Mu = _basis(ua, up_c)
            c = lerp(sh, el, 0.45)
            f.add(Ellipsoid(c, np.array([1.32, 1.32, 1.65]) * s * b, np.stack([Mu[:, 0], Mu[:, 1], ua], 1)), k=0.25)
            f.add(Torus(lerp(sh, el, 0.86), ua, 0.95 * s * b, rf(0.16)), k=0.08)
            for j in range(6):
                th = 2 * math.pi * j / 6 + 0.3
                rad = Mu[:, 0] * math.cos(th) + Mu[:, 1] * math.sin(th)
                q0 = f.surface_point(c - ua * 0.9 * s, rad, t_max=3.0 * b)
                q1 = f.surface_point(c + ua * 0.9 * s, rad, t_max=3.0 * b)
                if q0 is None or q1 is None:
                    continue
                if not config.FDM:
                    f.sub(Cone(q0, q1, 0.12), k=0.05)
                f.add(Ellipsoid(lerp(q0, q1, 0.5) - rad * 0.05, np.array([0.28, 0.28, 0.75 * s / 0.68]), _basis(q1 - q0, rad)), k=0.06)
            af = _n(wr - el)
            f.add(Cone(wr - af * 0.75 * s, wr - af * 0.05 * s, 0.72 * s * b, 0.86 * s * b), k=0.05)
            f.add(Torus(wr - af * 0.05 * s, af, 0.84 * s * b, rf(0.14)), k=0.04)
        cloth_noise(f, J, hero.seed, amp=0.03, cell=1.0, keep_clear=[(J["head"], 3.2 * hero.hs), (self.L.c, 4.0 * self.k)])
        for zz in np.linspace(-1.4, 1.6, 5):  # doublet buttons
            q = f.surface_point(hero.Pc((0, 0, zz)), fwd_c, t_max=6.0 * s * gi)
            if q is not None:
                f.add(Sphere(q + grad(f, q) * 0.06, rf(0.28)), k=0.03)
        waist = self.waist
        belt = surface_ring(f, waist, Rp @ np.array([0, 0, 1.0]), Rp @ np.array([0, -1.0, 0]), 0.3, n=40, out=0.05, t_max=8.0 * s * gi)
        add_strap(f, belt, waist, config.fdm_pick(0.62, 1.05) * max(1.0, s / 0.68 * 0.8), config.fdm_min(0.3, 1.0), k=0.08)
        if belt:
            fp = Rp @ np.array([0, -1.0, 0])
            front = min(belt, key=lambda q: q @ (-fp))
            Mb = _basis(fp, Rp @ np.array([0, 0, 1.0]))[:, [0, 2, 1]]
            f.add(Box(front + fp * 0.2, np.array([0.42, config.fdm_min(0.18, 0.5), 0.42]) * np.array([s / 0.68, 1, s / 0.68]), 0.1, Mb), k=0.05)
        if self.cape is not None:
            f.apply(self.cape, "add", 0.25)
            col = [hero.Pc((math.sin(a) * 4.1 * gi, 0.45 + math.cos(a) * 2.3 * gi, 2.35 - 0.12 * abs(a))) for a in np.linspace(-1.9, 1.9, 17)]
            for a_, b_ in zip(col[:-1], col[1:]):
                f.add(Cone(a_, b_, 0.72 * s), k=0.3)
            for e in (col[0], col[-1]):
                q = f.surface_point(e - fwd_c * 1.2 * s, fwd_c + up_c * 0.6, t_max=3.0 * s)
                if q is not None:
                    f.add(Sphere(q + grad(f, q) * 0.15, rf(0.32 * max(1.0, s / 0.68 * 0.8))), k=0.04)

    def headgear(self, f, hero, P):
        if hero.cover == "cap":
            J2, P2 = fitted(hero)
            feather_cap(f, hero, J2, P2)

    def hands(self, f, hero):
        J, s, L = hero.J, hero.s, self.L
        k = self.k
        f.add(Ellipsoid(L.c - L.nl * 1.25 * k - L.a * 0.2 * k, np.array([1.9, 1.05, 2.3]) * k, L.M), k=0.45)
        build_lute(f, L)
        fret_hand(f, L, self.t_fret, s)
        rax = _n(-L.a * 0.55 - (L.w if L.w[2] > 0 else -L.w) * 0.8)
        hm = hero.body.get("hand_mul", 1.0)
        for op, q, kk in open_hand_ops(self.r_c, rax, -L.nl, s=config.fdm_pick(0.82, 1.1) * k * hm, spread=0.7):
            f.apply(q, op, kk)
        f.add(Cone(J[("wrist", -1)], self.r_c, 0.55 * s * hero.body["bulk"], 0.5 * s * hero.body["bulk"]), k=0.15)
        f.add(Cone(J[("wrist", 1)], L.neck_pt(self.t_fret, -0.55 * k) - L.nl * 0.35 * k, 0.55 * s * hero.body["bulk"], 0.5 * s), k=0.15)
        hero.race.hand_detail(f, hero, self.r_c, rax, -L.nl)


KIT = Bard()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/classes/bard.py", "class": {"key": "bard", "name": "Bard"}}
# ///
