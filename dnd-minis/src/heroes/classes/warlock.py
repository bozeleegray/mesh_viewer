"""Warlock: pact-bound caster standing with the weight on the left leg, the right hand held out at chest
height palm up under a floating orb of eldritch energy whose tendrils swirl down round the fingers and
wrist, the left hand carrying a closed pact tome by its spine at the hip with its sigil cover turned forward
(port of the Tiefling Warlock detail pass, #26, onto any race; horns, tails and hair come from the race).

A fitted coat with softly squared shoulder seams, a raised placket with a double row of buttons and piped
front edges, a high standing collar open at the throat with a rolled edge, long coattails split at the back
and cut away at the front with rolled hems, fitted sleeves with turned cuffs and elbow folds; a belt at the
waist; trousers and high cuffed boots. A short cloak hangs from a yoke over both shoulders to the small of
the back, pinned by a ring clasp at the front of each shoulder, folds fanning down the back. Orb: a sphere
with swirling pole-to-pole grooves; three tendrils stream from its underside and spiral round the hand to
the wrist. Tome: boards proud of a lined page block, a rounded spine with raised bands, a strap clasp with
a buckle, a raised sigil (ring, horned crescent, three-pointed star) on the front cover. Bare head.
Flagstone base.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere
from detailed import bandit_kit as bk
from detailed.biped import grad, lerp, tube
from detailed.canine import _basis, _n
from detailed.folk import Torus, cloth_noise
from detailed.human import Inter, Plane, Skirt, Union, add_strap, open_hand_ops, sleeve_folds, surface_ring, torso_ops
from detailed.sorcerer import collar_shell
from detailed.tailor import groove_line
from detailed.tiefling_warlock import tome

from heroes.core import ClassKit
from heroes import parts

TAGS = {"role": "warlock", "weapons": [], "gear": ["pact tome", "belt"], "armor": "none",
        "features": ["coat", "standing collar", "short cloak", "boots", "magic effect", "eldritch orb"],
        "pose": "casting"}


class Warlock(ClassKit):
    KEY = "warlock"
    NAME = "Warlock"
    RUST = True
    HEADGEAR = ("none",)
    BASE = "flagstone"
    TAGS = TAGS

    def stance(self, hero):
        return {"pelvis_rot": (0, 4, 10), "chest_rot": (2, -3, -8), "head_rot": (4, 0, -12),
                "toe": {1: (0.35, -0.94, 0), -1: (-0.45, -0.9, 0)},
                "knee_pole": {1: (0.15, -1.0, 0.0), -1: (-0.25, -1.0, 0.0)},
                "elbow_pole": {1: (0.8, 0.5, -0.4), -1: (-0.6, 0.5, -0.7)},
                "feet": {1: (1.92, -0.96), -1: (-2.31, -2.12)}, "crouch": 0.96, "pelvis_xy": (0.24, 0.38),
                "hands": {1: (-0.76, -3.12, -10.1), -1: (-1.01, -5.8, -5.75)}}

    def setup(self, hero):
        J, s, gi = hero.J, hero.s, hero.girth
        pel, Rp = J["pelvis"], hero.Rp
        self.waist = pel + Rp @ (np.array([0, 0, 1.4]) * s)
        self.tails = Skirt((pel[0], pel[1] + 0.1 * s, 0), 3.15 * s * gi, 2.55 * s * gi, self.waist[2] + 0.2 * s,
                           J[("knee", 1)][2] - 2.6 * s, config.fdm_pick(0.8, 1.15), flare=0.16, open0=0.35, open1=1.25,
                           folds=(0.16, 11), hem_amp=0.25, vent=0.32, yaw=6)
        self.z_sh = J["chest"][2] + 2.6 * s
        self.cape = None
        if not hero.has("no_cloak"):
            self.cape = Skirt((J["chest"][0], J["chest"][1] + 0.6 * s, 0), 4.1 * s * gi, 2.8 * s * gi, self.z_sh - 0.8 * s,
                              self.waist[2] + 1.3 * s, config.fdm_pick(1.1, 1.35), flare=0.28, open0=1.3, open1=1.55,
                              folds=(0.25, 13), hem_amp=0.3, vent=0.0, yaw=-8)
        rh = J[("hand", -1)]
        self.rax = _n(rh - J[("wrist", -1)])
        self.rpalm = _n(np.array([0, 0, 1.0]) - self.rax * self.rax[2])
        self.R_o = 1.4 * min(1.0, 0.55 + 0.45 * s)
        self.orb_c = rh + self.rpalm * (self.R_o + 0.8 * s) + self.rax * 0.4 * s
        hero.extents.append(self.orb_c + np.array([0, 0, self.R_o + 1.0]))

    def body_ops(self, hero):
        J = hero.J
        b = hero.body["bulk"]
        ops = [o for o in torso_ops(J, chest_mul=0.96 * hero.body["chest_mul"], belly=hero.body["belly"])
               if not (isinstance(o[1], Sphere) and any(np.allclose(o[1].c, J[("sh", sx)]) for sx in (-1, 1)))]
        ops += bk.torso_extra_ops(J)
        det = []
        for sx in (-1, 1):
            ops += bk.arm_ops(J, sx, sleeve=1.12 * b)
            ops += bk.leg_ops(J, sx, trouser=1.04 * b)
            bo, de = parts.footwear(hero, sx, "softboots", top=0.62, cuff=True)
            ops += bo
            det += de
        return ops, det

    def prims(self, hero):
        return [("add", self.tails, 0)] + ([("add", self.cape, 0)] if self.cape is not None else [])

    def dress(self, f, hero):
        J, s, gi = hero.J, hero.s, hero.girth
        Rp, Rc, Rh, up_c, fwd_c = hero.Rp, hero.Rc, hero.Rh, hero.up_c, hero.fwd_c
        rf = config.r_feature
        b = hero.body["bulk"]
        rh, lh = J[("hand", -1)], J[("hand", 1)]
        waist = self.waist
        for sx in (-1, 1):  # soft, squared coat shoulders with a seam
            sh = J[("sh", sx)]
            out = _n(Rc @ np.array([sx * 1.0, 0, 0.3]))
            f.add(Ellipsoid(sh + up_c * 0.35 * s - out * 0.25 * s, np.array([1.25, 1.2, 0.75]) * s * b, _basis(up_c, fwd_c)), k=0.7)
            if not config.FDM:
                seam = []
                for a in np.linspace(-1.4, 1.4, 9):
                    q = f.surface_point(sh, _n(out * math.cos(a) + up_c * 0.6 + fwd_c * math.sin(a) * 1.2), t_max=4.0 * b)
                    if q is not None:
                        seam.append(q)
                groove_line(f, seam, r=0.07, k=0.03, sink=0.02, max_gap=1.0)
        f.apply(self.tails, "add", 0.3)
        pts_l, pts_r, plk = [], [], []
        tm = 6.0 * s * gi
        for z in np.linspace(waist[2] - 0.3 * s, J["neck"][2] - 0.6 * s, 10):
            for xo, lst in ((0.75, pts_l), (-0.75, pts_r), (0.0, plk)):
                q = f.surface_point(np.array([J["chest"][0], J["chest"][1] + 0.3 * s, z]) + hero.side_c * xo * s, fwd_c, t_max=tm)
                if q is not None:
                    lst.append(q)
        if len(plk) > 3:
            for a_, b_ in zip(plk[:-1], plk[1:]):
                M = _basis(b_ - a_, grad(f, b_))
                f.add(Box(lerp(a_, b_, 0.5), (0.85 * s, config.fdm_min(0.25, 0.5) / 2 + 0.3, float(np.linalg.norm(b_ - a_)) / 2 + 0.1), 0.1, M), k=0.08)
        for lst in (pts_l, pts_r):
            if len(lst) > 2:
                tube(f, [q + grad(f, q) * 0.1 for q in lst], rf(0.22), k=0.08)
        for i in range(1, 9, 2):
            for xo in (-0.55, 0.55):
                if i < len(plk):
                    q = f.surface_point(plk[i] + hero.side_c * xo * s - fwd_c * 1.5, fwd_c, t_max=4.0)
                    if q is not None:
                        f.add(Sphere(q, rf(0.24)), k=0.03)
        for sx in (-1, 1):
            el, wr = J[("elbow", sx)], J[("wrist", sx)]
            ax = _n(wr - el)
            f.add(Cone(wr - ax * 1.1 * s, wr - ax * 0.1 * s, 0.82 * s * b, 0.9 * s * b), k=0.06)
            f.add(Torus(wr - ax * 0.1 * s, ax, 0.84 * s * b, rf(0.2)), k=0.04)
            if not config.FDM:
                sleeve_folds(f, el, J[("sh", sx)], 0.95 * s * b, n=2, s=s, side=wr - el)
        belt = surface_ring(f, waist, Rp @ np.array([0, 0, 1.0]), Rp @ np.array([0, -1.0, 0]), 0.3, n=40, out=0.05, t_max=8.0 * s * gi)
        add_strap(f, belt, waist, 0.75 * max(0.8, s), config.fdm_min(0.35, 1.0), k=0.1)
        nk = J["neck"]
        if self.cape is not None:
            cape, z_sh = self.cape, self.z_sh
            f.apply(cape, "add", 0.3)
            yc = np.array([cape.c[0], cape.c[1], z_sh - 0.8 * s])
            yoke = Union([Ellipsoid(yc, np.array([4.1 * s * gi + 0.75, 2.8 * s * gi + 0.75, 1.8 * s]), _basis((0, 0, 1.0), (0, -1.0, 0))),
                          Ellipsoid(nk - up_c * 0.95 * s - fwd_c * 0.2 * s, np.array([3.2 * gi, 2.6 * gi, 2.1]) * s, Rc)], k=1.2 * s)
            f.add(Inter(Inter(yoke, Plane(nk + fwd_c * 0.4 * s, fwd_c), 0.4), Plane(np.array([0, 0, z_sh - 1.1 * s]), (0, 0, -1.0)), 0.3), k=1.0)
            for sx in (-1, 1):
                o = J[("sh", sx)] + up_c * 0.6 * s - hero.side_c * sx * 0.9 * s
                q = f.surface_point(o, fwd_c + up_c * 0.5, t_max=5.0 * s)
                if q is not None:
                    nq = grad(f, q)
                    f.add(Torus(q + nq * 0.15, nq, 0.48 * max(0.8, s), rf(0.17)), k=0.04)
                    f.add(Sphere(q + nq * 0.28, 0.3 * max(0.8, s)), k=0.04)
            if not config.FDM:
                for a in (-1.3, -0.95, -0.62, 0.0, 0.62, 0.95, 1.3):
                    d = _n(np.cos(a) * -fwd_c + np.sin(a) * hero.side_c)
                    pts = [f.surface_point(nk - up_c * (1.4 + 0.9 * j) * s, d - up_c * 0.15, t_max=8.0 * s) for j in range(4)]
                    pts = [q for q in pts if q is not None]
                    if len(pts) > 2:
                        tube(f, pts, [0.1, 0.18, 0.22, 0.22][:len(pts)], k=0.15, op="sub")
        cloth_noise(f, J, hero.seed, amp=0.04, cell=1.3,
                    keep_clear=[(J["head"], 3.2 * hero.hs), (rh, 2.2), (lh, 2.4), (self.orb_c, 2.5)])
        cb = nk + np.array([0, 0.3 * s, 0]) - up_c * 0.95 * s
        col_t = config.fdm_min(0.6, 1.0)
        r0, r1, ch = 2.25 * s * gi, 2.75 * s * gi, 2.2 * s
        collar, fw_c, sd_c = collar_shell(cb, up_c, _n(Rh @ np.array([0, -1.0, 0])), ch, r0, r1, col_t, 40)
        f.add(collar, k=0.2)
        top_c = cb + up_c * ch
        tube(f, [top_c + (fw_c * math.cos(a) + sd_c * math.sin(a)) * r1 for a in np.radians(np.linspace(42, 318, 17))], rf(0.26), k=0.1)

    def hands(self, f, hero):
        J, s, race = hero.J, hero.s, hero.race
        rf = config.r_feature
        rh, lh = J[("hand", -1)], J[("hand", 1)]
        rax, rpalm, orb_c, R_o = self.rax, self.rpalm, self.orb_c, self.R_o
        hm = hero.body.get("hand_mul", 1.0)
        for op, q, k in open_hand_ops(rh, rax, rpalm, s=s * hm, spread=1.2):
            f.apply(q, op, k)
        f.add(Sphere(orb_c, R_o), k=0.0)
        if not config.FDM:
            for j in range(4):
                pts = []
                for t in np.linspace(0.04, 0.96, 20):
                    lat, lon = math.pi * (t - 0.5), 2 * math.pi * j / 4 + 2.4 * t
                    pts.append(orb_c + R_o * np.array([math.cos(lat) * math.cos(lon), math.cos(lat) * math.sin(lon), math.sin(lat)]))
                groove_line(f, pts, r=0.075, k=0.03, sink=0.025, max_gap=1.0)
        wr_r = J[("wrist", -1)]
        u_ = _n(np.cross(rax, (0.2, 0.3, 1.0)))
        v_ = np.cross(rax, u_)
        r_hi, r_lo = config.fdm_pick(0.46, 0.56), config.fdm_pick(0.34, 0.5)
        for j in range(3):
            a0 = 2 * math.pi * j / 3
            pts = [orb_c + _n(np.array([math.cos(a0) * 0.7, math.sin(a0) * 0.7, -1.0])) * (R_o - 0.15)]
            for t in np.linspace(0, 1, 13):
                a = a0 + 2 * math.pi * 1.35 * t
                c0 = lerp(rh + rpalm * 0.75 * s, wr_r - rax * 0.45 * s, t)
                rr = (1.2 - 0.3 * t + 0.12 * math.sin(5 * t + j)) * s * hero.body["bulk"]
                pts.append(c0 + rr * (math.cos(a) * u_ + math.sin(a) * v_))
            n_ = len(pts)
            tube(f, pts, [r_hi + (r_lo - r_hi) * (i / (n_ - 1)) ** 0.7 for i in range(n_)], k=0.1)
            f.add(Cone(pts[-1], pts[-1] - rax * 0.8 + u_ * 0.1, r_lo, rf(0.14)), k=0.06)
        bfwd = _n(np.array([-0.55, 0.83, 0.0]))
        bup = np.array([-bfwd[1], bfwd[0], 0.0]) * -1.0
        T_t = 0.75
        spine_c = lh + np.array([0.0, 0.0, -0.35 * s])
        bc = spine_c + np.array([0, 0, -1.75])
        tome(f, bc, bfwd, bup, hero.seed, sig=(bup, np.array([0, 0, 1.0])))
        back = _n(-bfwd + np.array([0, 0, 0.9]))
        for op, q, k in bk.grip_ops(spine_c, bup, back, T_t + 0.08, s=s * hm, thumb_end=1, nails=True):
            f.apply(q, op, k)
        race.hand_detail(f, hero, spine_c, bup, back)


KIT = Warlock()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/classes/warlock.py", "class": {"key": "warlock", "name": "Warlock"}}
# ///
