"""Ranger: hooded archer at the low ready, left foot leading, a recurve longbow held out in the left hand with
an arrow nocked and drawn halfway by the right hand at the chest, the head turned to its left, listening
(port of the Wood Elf Ranger detail pass, #29, onto any race; the race supplies the face).

Layered leather armour: a moulded chest piece with a stitched lower border, three overlapping lames round
the waist, two boiled-leather spaulders over the top and outside of each upper arm; a split skirt; jerkin
details (lacing, seams) from the hunter kit; muscled limbs, trousers and tall soft boots with ankle creases.
A deep cloth hood with a rolled hem round the face opening, a soft point down the back on a centre seam and
a cowl over the shoulders with drape folds, pinned at the left collarbone by a leaf brooch. A cloak flares
from under the cowl to the knees, its hem edged with a row of overlapping leaves (each with a midrib). A
tapering leather back quiver (stiffened rim, bottom cap, stitched seam, carrying ring) holds seven fletched
arrows over the right shoulder, on a strap across the chest. Bow: recurve limbs, a leather grip wrap, horn
nocks and a string drawn to the nock; a knuckled bow hand and a shooting glove's cuff on the draw hand.
Forest-floor base.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere
from detailed import bandit_kit as kit
from detailed.arms import Plate
from detailed.biped import grad, lerp
from detailed.canine import _basis, _n
from detailed.elf_ranger import brooch, cloak_hem, hood_folds, quiver, spaulders
from detailed.folk import Torus, arrow_ops, bow_ops, cloth_noise
from detailed.hooded_stranger import hood_hem, hood_ops
from detailed.human import Skirt, add_strap, fist_ops, surface_ring, torso_ops
from detailed.hunter import jerkin_details

from heroes.core import ClassKit
from heroes.headgear import fitted
from heroes import parts

BOW_UP = _n((0.12, -0.42, 0.9))
BOW_BACK = _n((0.0, 0.9, 0.44))
DRAW = 5.0
TAGS = {"role": "ranger", "weapons": ["longbow"], "gear": ["quiver", "arrows", "bracer", "belt"],
        "armor": "leather", "features": ["hood", "cloak", "boots", "brooch", "spaulders"], "pose": "low ready"}


class Ranger(ClassKit):
    KEY = "ranger"
    NAME = "Ranger"
    RUST = True
    HEADGEAR = ("hood", "none")
    BASE = "earth"
    TAGS = TAGS

    def stance(self, hero):
        return {"pelvis_rot": (2, 0, -14), "chest_rot": (4, 0, -6), "head_rot": (-3, 0, 42),
                "toe": {1: (0.25, -1.0, 0), -1: (-0.5, -0.85, 0)},
                "knee_pole": {1: (0.2, -1.0, 0.0), -1: (-0.2, -1.0, 0.0)},
                "elbow_pole": {1: (0.8, 0.3, -0.6), -1: (-1.0, 0.5, -0.2)},
                "feet": {1: (2.58, -2.81), -1: (-2.21, 3.85)}, "crouch": 0.985, "pelvis_xy": (0.0, 0.96),
                "hands": {1: (-0.51, -5.2, -9.44), -1: (5.74, -0.26, -7.96)}}

    def setup(self, hero):
        J, s, gi = hero.J, hero.s, hero.girth
        pel = J["pelvis"]
        self.bk = _n(BOW_BACK - BOW_UP * (BOW_BACK @ BOW_UP))
        self.G = J[("hand", 1)]
        self.nock = J[("hand", -1)] - self.bk * 1.05 * s
        self.skirt = Skirt((pel[0], pel[1] - 0.15 * s, 0), 3.05 * s * gi, 2.3 * s * gi, pel[2] + 0.9 * s, pel[2] - 3.0 * s,
                           config.fdm_pick(0.95, 1.1), flare=0.17, open0=0.06, open1=0.22, folds=(0.14, 12), hem_amp=0.12,
                           vent=0.14, yaw=-12)
        self.cloak = None
        if not hero.has("no_cloak"):
            z_sh = J["chest"][2] + 2.5 * s
            self.cloak = Skirt((J["chest"][0], J["chest"][1] + 0.35 * s, 0), 3.65 * s * gi, 2.35 * s * gi, z_sh - 0.7 * s,
                               J[("knee", 1)][2] - 1.2 * s, config.fdm_pick(1.1, 1.45), flare=0.24, open0=1.35, open1=1.7,
                               folds=(0.26, 13), hem_amp=0.3, vent=0.0, yaw=-20)
        L = 19.0 * min(1.0, 0.45 + 0.55 * s)
        self.bow, (t_top, t_bot, _m) = bow_ops(self.G, BOW_UP, self.bk, L, s=1.05 * max(0.8, s), string_to=self.nock)
        rest = self.G + BOW_UP * 1.0 * s + np.cross(BOW_UP, self.bk) * 0.55 * s
        ad = _n(rest - self.nock)
        self.arrow = arrow_ops(self.nock - ad * 0.1, ad, 9.4 * min(1.0, 0.5 + 0.5 * s), s=0.95, crude=False, seed=hero.seed)
        hero.extents += [t_top, t_bot]
        self.q_top, self.q_bot = hero.Pc((-2.1, 4.1, 3.4)), hero.Pc((1.7, 3.9, -3.3))
        if hero.has("shell") or hero.has("wings"):  # quiver on the right hip instead of the back
            self.q_top = hero.Pp((-3.4 * gi, -0.6, 2.2))
            self.q_bot = hero.Pp((-3.0 * gi, 1.4, -3.4))
        hero.extents.append(self.q_top + _n(self.q_top - self.q_bot) * 4.5)

    def body_ops(self, hero):
        J = hero.J
        b = hero.body["bulk"]
        ops = torso_ops(J, chest_mul=0.95 * hero.body["chest_mul"], belly=hero.body["belly"])
        det = []
        for sx in (-1, 1):
            ops += kit.arm_ops(J, sx, sleeve=1.04 * b)
            ops += kit.leg_ops(J, sx, trouser=1.02 * b)
            bo, de = parts.footwear(hero, sx, "softboots", top=0.66, cuff=False)
            ops += bo
            det += de
        return ops, det

    def prims(self, hero):
        out = [("add", self.skirt, 0)] + self.bow + self.arrow
        if self.cloak is not None:
            out.append(("add", self.cloak, 0))
        return out

    def dress(self, f, hero):
        J, s, gi = hero.J, hero.s, hero.girth
        Rp, Rc, up_c, fwd_c = hero.Rp, hero.Rc, hero.up_c, hero.fwd_c
        pel = J["pelvis"]
        f.apply(self.skirt, "add", 0.25)
        f.add(Ellipsoid(hero.Pc((0, -0.55, 0.35)), np.array([3.15, 2.0, 2.35]) * s * gi, Rc), k=0.12)  # chest piece
        if not config.FDM:
            for a in np.radians(np.linspace(-80, 80, 15)):
                dd = Rc @ np.array([math.sin(a) * 0.85, -1.0, math.cos(a) * 0.35 - 0.62])
                q = f.surface_point(hero.Pc((0, 0.3, 0.35)), _n(dd), t_max=6.0 * s * gi)
                if q is not None:
                    f.sub(Sphere(q + grad(f, q) * 0.02, 0.1), k=0.03)
        up_p = Rp @ np.array([0, 0, 1.0])
        for zz, out in ((1.15, -0.06), (1.95, 0.04), (2.75, 0.14)):
            wc = pel + Rp @ (np.array([0, 0, zz]) * s)
            ring = surface_ring(f, wc, up_p, Rp @ np.array([0, -1.0, 0]), 0.3, n=40, out=out, t_max=8.0 * s * gi)
            add_strap(f, ring, wc, 0.95 * s, config.fdm_min(0.62, 0.9), k=0.06)
        spaulders(f, J, s, Rc, up_c, fwd_c)
        cloth_noise(f, J, hero.seed, amp=0.04, cell=1.3,
                    keep_clear=[(J["head"], 3.2 * hero.hs), (self.G, 2.4), (self.nock, 2.4)])
        jerkin_details(f, J)
        if self.cloak is not None:
            cloak = self.cloak
            f.apply(cloak, "add", 0.3)
            lt = config.fdm_pick(0.7, 1.3)
            leaf = [(-0.7, 0.0), (-0.2, 0.42), (0.45, 0.52), (1.05, 0.3), (1.45, 0.0), (1.05, -0.3), (0.45, -0.52), (-0.2, -0.42)]
            ls = max(0.7, s)
            for th in np.linspace(cloak.o1 + 0.1, 2 * math.pi - cloak.o1 - 0.1, 26):
                th = (th + math.pi) % (2 * math.pi) - math.pi
                q, dn = cloak_hem(cloak, th)
                tang = np.cross((0, 0, 1.0), dn)
                down = _n(np.array([0, 0, -1.0]) + dn * 0.12)
                c = q + dn * 0.12 + down * 0.15
                la, lb = config.fdm_pick((1.0, 1.0), (0.85, 1.4))
                f.add(Plate(c, down, tang, [(a * la * ls, b * lb * ls) for a, b in leaf], lt, rr=0.12), k=0.06)
                if not config.FDM:
                    nrm = np.cross(down, tang)
                    nrm = nrm if nrm @ dn > 0 else -nrm
                    f.sub(Cone(c + nrm * lt * 0.5, c + down * 1.1 * ls + nrm * lt * 0.5, 0.07), k=0.02)
        quiver(f, self.q_bot, self.q_top, 1.05 * max(0.75, s), hero.seed)
        if not (hero.has("shell") or hero.has("wings")):
            ax = Rc @ _n((-0.72, 0.0, 0.7))
            strap = surface_ring(f, J["chest"] - up_c * 0.4 * s, ax, fwd_c, 0.3, n=48, out=0.05, t_max=10.0 * s * gi)
            strap = [q for q in strap if (q - J["chest"]) @ fwd_c > -0.5 * s]
            add_strap(f, strap, J["chest"], 0.85 * s, config.fdm_min(0.34, 1.0), closed=False, k=0.1)
        else:
            parts.sword_belt(f, hero, scabbard=False, pouch_on=False)

    def headgear(self, f, hero, P):
        if hero.cover != "hood":
            return
        J2, _P2 = fitted(hero, grow=1.03)
        hood, hood_det = hood_ops(J2)
        for op, q, k in hood + hood_det:
            f.apply(q, op, k)
        hood_hem(f, J2)
        hood_folds(f, J2)
        brooch(f, hero.J, hero.s, hero.Rc, hero.up_c, hero.fwd_c)

    def hands(self, f, hero):
        J, s, race = hero.J, hero.s, hero.race
        G, nock, bk, u = self.G, self.nock, self.bk, BOW_UP
        hm = hero.body.get("hand_mul", 1.0)
        hand_l = kit.grip_ops(G, u, _n(-bk + np.array([0.6, 0, 0])), 0.62 * 1.05 * max(0.8, s), s=s * 0.9 * hm, thumb_end=1, nails=False)
        fb_r, fd_r = fist_ops(nock + bk * 0.7 * s - u * 0.05, u, bk - np.array([0.45, 0, 0]), s=s * 0.88 * hm, rh=0.3)
        for op, q, k in self.bow + self.arrow + hand_l + fb_r + fd_r:
            f.apply(q, op, k)
        race.hand_detail(f, hero, G, u, -bk)
        race.hand_detail(f, hero, nock + bk * 0.7 * s, u, bk)
        if not config.FDM:  # shooting glove's cuff
            wr, el = J[("wrist", -1)], J[("elbow", -1)]
            axf = _n(wr - el)
            f.add(Cone(wr - axf * 0.55 * s, wr + axf * 0.25 * s, 0.68 * s * hero.body["bulk"], 0.6 * s * hero.body["bulk"]), k=0.1)
            f.sub(Torus(wr - axf * 0.4 * s, axf, 0.7 * s * hero.body["bulk"], 0.06), k=0.02)
        el, wr = J[("elbow", 1)], J[("wrist", 1)]  # laced archer's bracer on the bow forearm
        axf = _n(wr - el)
        f.add(Cone(lerp(el, wr, 0.3), lerp(el, wr, 0.92), 0.82 * s * hero.body["bulk"], 0.72 * s * hero.body["bulk"]), k=0.08)
        if not config.FDM:
            out = _n(np.cross(axf, (0, 0, 1.0)))
            for t_ in np.linspace(0.38, 0.85, 5):
                q = f.surface_point(lerp(el, wr, t_), -out, t_max=3.0)
                if q is not None:
                    f.add(Cone(q - axf * 0.25 + out * 0.0, q + axf * 0.25, config.r_feature(0.09)), k=0.02)


KIT = Ranger()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/classes/ranger.py", "class": {"key": "ranger", "name": "Ranger"}}
# ///
