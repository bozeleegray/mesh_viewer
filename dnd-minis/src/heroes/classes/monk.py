"""Monk: martial artist in a deep horse stance (feet wide, toes turned out, knees bent out over the toes, hips
low, back upright), the right fist driven straight forward at chest height (palm down), the left fist
chambered at the hip (palm up, elbow back) (port of the Human Monk detail pass, #30, onto any race; humans
shave their heads for it, other races keep their own heads).

A wrapped gi jacket over a loose body: crossed lapel strips (left over right) from a collar band standing
round the back of the neck down across the chest to the opposite hip, an edge line along the outer lapel;
the jacket skirt below the sash; sleeves starting below the deltoid caps, ending just below the elbow in a
hemmed open cuff with long folds and a sagging belly. A wide sash tied in a knot at the left front with two
hanging, folded ends. Loose trousers with drape folds, bloused at mid-shin under a gathered hem; forearms
and shins wrapped in slanted bandage turns; bare feet. Clenched fists with knuckles, curled fingers and a
wrapped thumb. Flagstone base.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere
from detailed import bandit_kit as kit
from detailed.biped import grad, lerp
from detailed.canine import _basis, _n
from detailed.folk import Torus, cloth_noise
from detailed.human import Skirt, add_strap, sleeve_folds, surface_ring, torso_ops
from detailed.human_monk import fist, lapel_path, wraps
from detailed.tailor import strip_along

from heroes.core import ClassKit
from heroes import parts

TAGS = {"role": "monk", "weapons": ["unarmed"], "gear": ["sash", "hand wraps"], "armor": "none",
        "features": ["gi jacket", "loose trousers", "bandage wraps", "bare feet"], "pose": "horse stance punch"}


class Monk(ClassKit):
    KEY = "monk"
    NAME = "Monk"
    RUST = True
    FLAGS = ("bald",)
    HEADGEAR = ("none",)
    BASE = "flagstone"
    TAGS = TAGS

    def stance(self, hero):
        return {"pelvis_rot": (4, 0, 6), "chest_rot": (-5, 0, -10), "head_rot": (5, 0, 4),
                "toe": {1: (0.5, -0.87, 0), -1: (-0.5, -0.87, 0)},
                "knee_pole": {1: (1.0, -0.45, 0.0), -1: (-1.0, -0.45, 0.0)},
                "elbow_pole": {1: (0.35, 1.0, -0.3), -1: (-0.5, 0.2, -1.0)},
                "feet": {1: (4.4, 0.65), -1: (-4.4, 0.15)}, "crouch": 0.68, "pelvis_xy": (0.0, 0.42),
                "hands": {1: (-0.74, 0.22, -6.1), -1: (3.69, -8.23, -0.5)}}

    def setup(self, hero):
        J, s, gi = hero.J, hero.s, hero.girth
        pel, Rp = J["pelvis"], hero.Rp
        self.waist = pel + Rp @ (np.array([0, 0, 1.45]) * s)
        self.skirt = Skirt((pel[0], pel[1] - 0.05 * s, 0), 3.35 * s * gi, 2.55 * s * gi, self.waist[2] + 0.2 * s, pel[2] - 2.6 * s,
                           config.fdm_pick(0.8, 1.15), flare=0.32, open0=0.0, open1=0.0, folds=(0.16, 11), hem_amp=0.18,
                           vent=0.0, yaw=14)

    def body_ops(self, hero):
        J, s = hero.J, hero.s
        b = hero.body["bulk"]
        ops = torso_ops(J, chest_mul=1.02 * hero.body["chest_mul"], belly=hero.body["belly"]) + kit.torso_extra_ops(J)
        ops.append(("add", Ellipsoid(hero.Pc((0, 0.0, -0.4)), np.array([3.45, 2.45, 3.0]) * s * hero.girth, hero.Rc), 0.8))
        det = []
        for sx in (-1, 1):
            ops += kit.arm_ops(J, sx, sleeve=1.0 * b, bare_forearm=True)
            ops += kit.leg_ops(J, sx, trouser=1.1 * b)
            bo, de = parts.footwear(hero, sx, "bare")
            ops += bo
            det += de
        return ops, det

    def prims(self, hero):
        return [("add", self.skirt, 0)]

    def dress(self, f, hero):
        J, s, gi = hero.J, hero.s, hero.girth
        Rp, Rc, up_c = hero.Rp, hero.Rc, hero.up_c
        rf = config.r_feature
        b = hero.body["bulk"]
        f.apply(self.skirt, "add", 0.3)
        for sx in (-1, 1):
            sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
            af = _n(wr - el)
            end = el + af * 1.5 * s
            f.add(Cone(sh + _n(el - sh) * 0.45 * s - up_c * 0.1 * s, el, 1.12 * s * b, 1.22 * s * b), k=0.5)
            f.add(Cone(el, end, 1.22 * s * b, 1.55 * s * b), k=0.3)
            f.add(Ellipsoid(lerp(el, end, 0.55) - up_c * 0.45 * s, np.array([1.2, 1.2, 1.05]) * s * b, _basis(af, up_c)), k=0.35)
            for j in range(3):
                th = math.radians(-60 + 60 * j)
                M = _basis(el - sh, up_c)
                rad = math.cos(th) * M[:, 1] + math.sin(th) * M[:, 0]
                q0 = f.surface_point(lerp(sh, el, 0.3), rad, t_max=3.0 * b)
                q1 = f.surface_point(lerp(el, end, 0.5), _n(rad - af * (rad @ af)), t_max=3.0 * b)
                if q0 is not None and q1 is not None:
                    f.sub(Cone(q0, q1, 0.09 * s), k=0.06)
            f.add(Torus(end - af * 0.12 * s, af, 1.5 * s * b, rf(0.22 * s)), k=0.08)
            f.sub(Cone(end - af * 0.7 * s, end + af * 0.4 * s, 0.7 * s * b, 1.55 * s * b - 0.78 * s), k=0.1)
            f.add(Cone(el + af * 0.4 * s, wr, 0.8 * s * b, 0.6 * s * b), k=0.2)
            f.add(Ellipsoid(el + (wr - el) * 0.32, np.array([0.84, 0.84, 1.4]) * s * b, _basis(af, (0, 0, 1))), k=0.3)
            wraps(f, el + af * 1.7 * s, wr + af * 0.15 * s, 0.82 * s * b, 0.62 * s * b, 6, rf(0.19 * s), side=(0, 0, 1))
            sleeve_folds(f, el, sh, 1.3 * s * b, n=3, s=s, side=wr - el)
        for sx in (-1, 1):
            kn, an, hp = J[("knee", sx)], J[("ankle", sx)], J[("hip", sx)]
            sd = _n(an - kn)
            bl = lerp(kn, an, 0.42)
            f.add(Ellipsoid(bl, np.array([1.32, 1.32, 1.0]) * s * b, _basis(sd, (0, -1, 0))), k=0.35)
            f.add(Torus(bl + sd * 0.55 * s, sd, 1.0 * s * b, rf(0.2 * s)), k=0.25)
            if not hero.race.FEET or hero.race.FEET == "bare":
                wraps(f, bl + sd * 0.9 * s, an + sd * 0.1 * s, 0.98 * s * b, 0.76 * s * b, 6, rf(0.2 * s), side=(0, -1, 0))
            sleeve_folds(f, kn, hp, 1.6 * s * b, n=3, s=s, side=an - kn)
            for k_ in range(3):
                a0 = math.radians(-40 + 40 * k_)
                M = _basis(sd, (0, -1, 0))
                dd = math.cos(a0) * M[:, 1] + math.sin(a0) * M[:, 0]
                q0 = f.surface_point(lerp(kn, an, 0.08), dd, t_max=4.0 * b)
                q1 = f.surface_point(lerp(kn, an, 0.36), dd, t_max=4.0 * b)
                if q0 is not None and q1 is not None:
                    f.sub(Cone(q0, q1, 0.09 * s), k=0.06)
        lh, rh = J[("hand", 1)], J[("hand", -1)]
        cloth_noise(f, J, hero.seed, amp=0.04, cell=1.3, keep_clear=[(J["head"], 3.2 * hero.hs), (lh, 2.2), (rh, 2.2)])
        under = lapel_path(f, J, [(0.55, 0.95, 3.0), (1.3, -0.2, 2.85), (1.15, -1.6, 1.6), (0.55, -2.2, 0.4), (-0.25, -2.3, -0.6)])
        outer = lapel_path(f, J, [(-1.3, -0.2, 2.85), (-1.1, -1.6, 1.7), (-0.45, -2.2, 0.55), (0.45, -2.3, -0.65),
                                  (1.35, -2.0, -1.8), (2.2, -1.4, -2.75)])
        lw, lt = 1.15 * s, config.fdm_min(0.38, 0.6)
        strip_along(f, under, lw, lt, k=0.1)
        col = [hero.Pc((math.sin(a) * 1.5 * gi, 0.3 + math.cos(a) * 1.4 * gi, 2.95 - 0.12 * abs(a))) for a in np.linspace(-1.75, 1.75, 15)]
        for a_, b_ in zip(col[:-1], col[1:]):
            f.add(Cone(a_, b_, 0.5 * s), k=0.15)
        strip_along(f, outer, lw, lt + 0.06, k=0.08)
        for a_, b_ in zip(outer[:-1], outer[1:]):
            f.sub(Cone(a_ + grad(f, a_) * 0.05, b_ + grad(f, b_) * 0.05, 0.06), k=0.02)
        waist = self.waist
        belt = surface_ring(f, waist, Rp @ np.array([0, 0, 1.0]), Rp @ np.array([0, -1.0, 0]), 0.4, n=44, out=0.06, t_max=8.0 * s * gi)
        add_strap(f, belt, waist, 1.5 * s, config.fdm_min(0.5, 1.0), k=0.12)
        kd = _n(Rp @ np.array([0.5, -1.0, 0.0]))
        kq = f.surface_point(waist, kd, t_max=8.0 * s * gi)
        if kq is not None:
            kc = kq + kd * 0.35 * s
            Mk = _basis(kd, (0, 0, 1))
            f.add(Ellipsoid(kc, np.array([0.55, 0.85, 0.7]) * s, _basis((0, 0, 1), kd)), k=0.15)
            f.sub(Cone(kc + kd * 0.5 * s - Mk[:, 0] * 0.6 * s, kc + kd * 0.5 * s + Mk[:, 0] * 0.6 * s, 0.06 * s), k=0.03)
            et = config.fdm_min(0.78, 1.1)
            for ang, L in ((14.0, 4.6), (-12.0, 3.6)):
                a = math.radians(ang)
                L *= s
                pts = [kc]
                for t in np.linspace(0.25, 1.0, 4):
                    o = kc + np.array([math.sin(a) * L * t, 0, -L * t]) + kd * 0.8 * s
                    q = f.surface_point(o, -kd, t_max=3.0 * s)
                    pts.append(q + kd * (et * 0.5 + 0.05) if q is not None else o - kd * 0.6 * s)
                for a_, b_ in zip(pts[:-1], pts[1:]):
                    M = _basis(b_ - a_, kd)
                    f.add(Box(lerp(a_, b_, 0.5), np.array([0.62 * s, et / 2, float(np.linalg.norm(b_ - a_)) / 2 + 0.1]), min(0.12, 0.45 * et), M), k=0.12)
                tip = pts[-1]
                f.sub(Cone(tip + kd * et * 0.6 - _basis(tip - pts[-2], kd)[:, 0] * 0.4 * s, pts[1] + kd * et * 0.6, 0.06), k=0.02)

    def hands(self, f, hero):
        J, s, race = hero.J, hero.s, hero.race
        hm = hero.body.get("hand_mul", 1.0)
        lh, rh = J[("hand", 1)], J[("hand", -1)]
        rfw = _n(rh - J[("wrist", -1)])
        rb, rd = fist(rh + rfw * 0.15 * s, rfw, (0, 0, 1.0), (1.0, 0, 0), s=s * 0.95 * hm)
        lfw = _n(lh - J[("wrist", 1)])
        lb, ld = fist(lh + lfw * 0.1 * s, lfw, (0, 0, -1.0), (1.0, 0, 0), s=s * 0.95 * hm)
        for op, q, k in rb + rd + lb + ld:
            f.apply(q, op, k)
        race.hand_detail(f, hero, rh, (1.0, 0, 0), (0, 0, 1.0))
        race.hand_detail(f, hero, lh, (1.0, 0, 0), (0, 0, -1.0))


KIT = Monk()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/classes/monk.py", "class": {"key": "monk", "name": "Monk"}}
# ///
