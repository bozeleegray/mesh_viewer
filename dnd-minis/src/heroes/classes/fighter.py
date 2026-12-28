"""Fighter: sword and board in an alert guard (port of the Human Fighter detail pass, #20, onto any race).

Turned a little behind a round shield held forward on the left forearm, an arming sword raised upright
beside the right shoulder, weight sunk on the back foot. A mail hauberk (ring relief on the sleeves and the
skirt) over a padded gambeson, a sleeveless surcoat with a raised cross and a split skirt, plate pauldrons
(a cap cut square and four overlapping riveted lames over the top and outside of the arm), poleyns,
gauntlets with flared cuffs and lames over the backs of the hands, a sword belt with a buckle, a pouch and
the empty scabbard (locket and chape). A cloak hangs from a yoke over the shoulders with a rolled collar,
folds fanning from it and a heavy hem. Headgear: a mail coif under a riveted, gently peaked nasal helm,
fitted to the race's cranium. The planked round shield has a nailed iron rim, two notches, a riveted boss
and an arrow caught in it; a spent arrow lies snapped on the flagstones.
Races that cannot wear a cloak (wings, shell) or a helm (horns, crests) drop them.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere
from detailed.arms import longsword
from detailed.biped import grad, lerp, tube
from detailed.canine import _basis, _n
from detailed.folk import Dress, Torus, cloth_noise
from detailed.human import (Inter, Plane, Skirt, Union, add_strap, arm_ops, leg_ops, surface_ring, torso_ops)
from detailed.human_fighter import base_props as arrow_props, coif_prims, helm_ops, shield, sphere_mail
from detailed.tailor import mail_texture, shell_panel

from heroes.core import ClassKit
from heroes.headgear import fitted
from heroes import parts

SWORD_UP = (0.1, 0.32, 1.0)
BLADE = 10.6
GRIP = 2.0


class Fighter(ClassKit):
    KEY = "fighter"
    NAME = "Fighter"
    RUST = True
    HEADGEAR = ("helm", "none")
    BASE = "flagstone"
    TAGS = {"role": "fighter", "weapons": ["arming sword"], "gear": ["round shield", "pouch", "arrows"],
            "armor": "mixed", "features": ["mail hauberk", "surcoat", "pauldrons", "cloak", "boots"],
            "pose": "guard stance"}

    def stance(self, hero):
        return {"pelvis_rot": (-2, -3, -16), "chest_rot": (6, 0, -6), "head_rot": (-2, 2, 20),
                "toe": {1: (0.15, -1.0, 0), -1: (-0.75, -0.65, 0)},
                "knee_pole": {1: (0.25, -1.0, 0.0), -1: (-0.6, -0.8, 0.0)},
                "elbow_pole": {1: (1.0, 0.1, -0.7), -1: (-1.0, 0.5, -0.6)},
                "feet": {1: (2.02, -2.21), -1: (-2.4, 2.6)}, "crouch": 0.961, "pelvis_xy": (-0.53, 0.72),
                "hands": {1: (0.72, -4.85, -8.62), -1: (2.6, -5.17, -6.32)}}

    # ------------------------------------------------------------------ setup
    def setup(self, hero):
        J, s, gi = hero.J, hero.s, hero.girth
        pel = J["pelvis"]
        self.zt = pel[2] + 1.0 * s
        self.hauberk = Dress((pel[0], pel[1] + 0.05, 0), 3.2 * s * gi, 2.55 * s * gi, self.zt,
                             J[("knee", 1)][2] + 2.0 * s, flare=0.26, folds=(0.12, 12), hem_amp=0.12,
                             bead=config.fdm_pick(0.3, 0.55), seed=hero.seed)
        self.cloak = None
        if not hero.has("no_cloak"):
            self.z_sh = J["chest"][2] + 2.6 * s
            self.cloak = Skirt((pel[0] - 0.2 * s, pel[1] + 1.2 * s, 0), 4.0 * s * gi, 2.9 * s * gi, self.z_sh - 1.0 * s,
                               hero.g + 1.9 * s, config.fdm_pick(1.15, 1.5), flare=0.1, open0=1.35, open1=1.5,
                               folds=(0.3 * min(1.0, s), 15), hem_amp=0.35, vent=0.0, yaw=-12)
        self.sax = _n(SWORD_UP)
        rh = J[("hand", -1)]
        self.blade = BLADE * min(1.0, 0.55 + 0.45 * s)
        self.tip = rh + self.sax * (self.blade + 0.9 + GRIP / 2)
        hero.extents.append(self.tip + self.sax * 1.0)

    def body_ops(self, hero):
        J, s = hero.J, hero.s
        b = hero.body["bulk"]
        ops = torso_ops(J, chest_mul=1.1 * hero.body["chest_mul"], belly=hero.body["belly"])
        ops.append(("add", Ellipsoid(hero.Pc((0, -1.45, 0.45)), np.array([2.1, 1.12, 1.5]) * s * b, hero.Rc), 0.9))
        det = []
        for sx in (-1, 1):
            ops += arm_ops(J, sx, sleeve=1.14 * b)
            ops += leg_ops(J, sx, trouser=1.06 * b)
            bo, de = parts.footwear(hero, sx, "boots", top=0.5)
            ops += bo
            det += de
        return ops, det

    def prims(self, hero):
        out = [("add", self.hauberk, 0)]
        if self.cloak is not None:
            out.append(("add", self.cloak, 0))
        return out

    # ------------------------------------------------------------------ outfit
    def dress(self, f, hero):
        J, s, gi = hero.J, hero.s, hero.girth
        Rp, Rc, up_c, fwd_c = hero.Rp, hero.Rc, hero.up_c, hero.fwd_c
        pel = J["pelvis"]
        rf = config.r_feature
        zt = self.zt
        pitch, amp = config.fdm_pick(0.82, 1.3), config.fdm_pick(0.075, 0.11)
        self.pitch, self.amp = pitch, amp
        for sx in (-1, 1):  # mail sleeves: upper arm below the pauldron, forearm above the gauntlet
            sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
            for a, b in ((sh, el), (el, wr)):
                ax = _n(b - a)

                def where(X, a=a, b=b, ax=ax, first=a is sh):
                    q = X - a
                    tt = (q @ ax) / float(np.linalg.norm(b - a))
                    perp = np.linalg.norm(q - np.outer(q @ ax, ax), axis=1)
                    return (tt > (0.5 if first else 0.05)) & (tt < 1.1) & (perp < 1.6 * s * hero.body["bulk"])
                mail_texture(f, where, a, ax, -up_c if sx < 0 else up_c, pitch, amp)
        f.apply(self.hauberk, "add", 0.3)
        mail_texture(f, lambda X: (X[:, 2] < zt - 0.2) & (X[:, 2] > self.hauberk.zb - 0.6)
                     & (np.hypot(X[:, 0] - pel[0], X[:, 1] - pel[1]) < 5.2 * s * gi),
                     (pel[0], pel[1], 0), (0, 0, 1.0), (0, 1.0, 0), pitch, amp)
        sc_skirt = Skirt((pel[0], pel[1] + 0.05, 0), 3.35 * s * gi, 2.7 * s * gi, zt + 1.2 * s, J[("knee", 1)][2] + 0.4 * s,
                         config.fdm_pick(1.0, 1.2), flare=0.3, open0=0.12, open1=0.42, folds=(0.18, 11), hem_amp=0.2,
                         vent=0.25, yaw=-14)
        f.apply(sc_skirt, "add", 0.2)
        parts.surcoat(f, hero, zt, emblem="cross")
        cloth_noise(f, J, hero.seed, amp=0.03, cell=1.3,
                    keep_clear=[(J["head"], 3.4 * hero.hs), (J[("hand", -1)], 2.0), (J[("hand", 1)], 2.0)])
        parts.sword_belt(f, hero, scabbard=True)
        if self.cloak is not None:
            parts.cloak_yoke(f, hero, self.cloak, self.z_sh)
        parts.pauldrons(f, hero)
        parts.poleyns(f, hero)
        for sx in (-1, 1):  # gauntlet cuffs
            el, wr = J[("elbow", sx)], J[("wrist", sx)]
            axf = _n(wr - el)
            f.add(Cone(wr - axf * 1.15 * s, wr + axf * 0.2 * s, 1.22 * s * hero.body["bulk"], 0.82 * s * hero.body["bulk"]), k=0.08)
            f.add(Torus(wr - axf * 1.1 * s, axf, 1.18 * s * hero.body["bulk"], rf(0.16)), k=0.03)

    # ------------------------------------------------------------------ head
    def headgear_under(self, f, hero, P):
        if hero.cover != "helm":
            return
        J2, P2 = fitted(hero)
        self.J2, self.P2 = J2, P2
        coif, _opening = coif_prims(J2, P2)
        f.apply(coif, "add", 0.2)
        Ch, Rh, hs = J2["head"], hero.Rh, J2["hs"]

        def coif_zone(X):
            ql = (X - Ch) @ Rh / hs
            near = np.linalg.norm(X - J2["neck"], axis=1) < 6.5 * hero.s
            face_hole = ((ql[:, 0] / 1.45) ** 2 + ((ql[:, 1] + 2.15) / 1.6) ** 2 + ((ql[:, 2] + 0.75) / 1.85) ** 2) < 1.0
            on = coif(X[:, 0], X[:, 1], X[:, 2]) < 0.15
            return near & on & ~face_hole & (ql[:, 2] < 0.6)
        sphere_mail(f, coif_zone, Ch + Rh @ np.array([0, 0.2, -0.3]) * hs, Rh, self.pitch * 1.08, self.amp * 1.15)

    def headgear(self, f, hero, P):
        if hero.cover != "helm":
            return
        for op, q, k in helm_ops(self.J2, self.P2):
            f.apply(q, op, k)

    # ------------------------------------------------------------------ hands, sword, shield
    def hands(self, f, hero):
        J, s = hero.J, hero.s
        race = hero.race
        rh, lh = J[("hand", -1)], J[("hand", 1)]
        sax = self.sax
        back_r = (-0.75, 0.0, -0.3)
        fb_r, fd_r = race.fist(hero, rh, sax, back_r, rh=config.r_haft(0.45))
        sh_n = _n((0.35, -1.0, 0.08))
        back_l = _n(np.cross(sh_n, (0, 0, 1.0))) * -1.0
        fb_l, fd_l = race.fist(hero, lh, (0.05, 0.1, 1.0), back_l, rh=0.4)
        longsword(f, self.tip, -sax, (0.3, -1.0, 0.0), blade=self.blade, grip=GRIP)
        for op, q, k in fb_r + fd_r:
            f.apply(q, op, k)
        race.hand_detail(f, hero, rh, sax, back_r)
        el, wr = J[("elbow", 1)], J[("wrist", 1)]
        fa = lerp(el, wr, 0.6)
        sc_c = fa + sh_n * (1.05 * s * hero.body["bulk"] + config.fdm_pick(1.0, 1.2) / 2 + 0.25)
        sc_c = parts.keep_on_base(hero, sc_c, 4.75)
        Ms, Rs_, ts_ = shield(f, sc_c, sh_n, (0, 0, 1.0), hero.seed + 5)
        a_s, b_s = Ms[:, 0], Ms[:, 1]  # an arrow caught in the shield
        entry = sc_c + sh_n * ts_ / 2 + a_s * 2.3 - b_s * 1.6
        adir = _n(sh_n * 1.0 - a_s * 0.25 + b_s * 0.35)
        tail = entry + adir * 4.0
        shr = config.fdm_pick(0.34, 0.55)
        f.add(Cone(entry - adir * 0.3, tail, shr, shr), k=0.1)
        f.add(Cone(entry - adir * 0.05, entry + adir * 0.35, shr * 1.7, shr), k=0.12)
        f.add(Sphere(tail + adir * 0.1, shr * 1.15), k=0.05)
        vt = 0.6  # fletching vanes: printable thickness
        for ang in (0.0, 2.09, 4.19)[:config.fdm_pick(3, 2)]:
            side = _n(np.cross(adir, a_s)) * math.cos(ang) + a_s * math.sin(ang)
            side = _n(side - adir * (side @ adir))
            vb = np.stack([np.cross(adir, side), adir, side], 1)
            f.add(Box(tail - adir * 1.0 + side * (shr + 0.3), (vt / 2, 0.85, 0.42), 0.12, vb), k=0.06)
        axf = _n(wr - el)
        for t_ in (0.3, 0.85):  # enarmes round the forearm
            f.add(Torus(lerp(el, wr, t_), axf, 1.05 * s * hero.body["bulk"], config.r_feature(0.3)), k=0.06)
        for op, q, k in fb_l + fd_l:
            f.apply(q, op, k)
        race.hand_detail(f, hero, lh, (0.05, 0.1, 1.0), back_l)
        parts.gauntlet_lames(f, hero, [(rh, back_r, -1), (lh, back_l, 1)])

    def base_props(self, hero):
        return arrow_props(hero.H)


KIT = Fighter()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/classes/fighter.py", "class": {"key": "fighter", "name": "Fighter"}}
# ///
