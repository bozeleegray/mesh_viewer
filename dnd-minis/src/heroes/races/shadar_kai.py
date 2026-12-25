"""Shadar-kai: gaunt elves of the Shadowfell. A slender elven build; a lean face (deeper hollows under high
cheekbones, sunken eyes); a shaved head with a single crest of spiked locks from brow to nape; ritual
piercings (two rings through each long ear, a stud in the brow) and grooved tattoo lines across the
cheeks."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere
from detailed.bandit_kit import head_ops as natural_head_ops
from detailed.biped import lerp
from detailed.canine import _n
from detailed.elf_wizard import face_ops as elf_face_ops
from detailed.folk import Torus

from heroes.core import RaceKit

BODY = {"scale": 1.04, "head_scale": 1.08, "bulk": 0.88, "leg_mul": 1.04, "chest_mul": 0.9}
TAGS = {"race": "shadar-kai", "creature_type": "humanoid", "features": ["pointed ears", "piercings", "tattoos", "crest"]}


class ShadarKai(RaceKit):
    KEY = "shadar_kai"
    NAME = "Shadar-kai"
    BODY = BODY
    FLAGS = ("ears_through_hood",)
    TAGS = TAGS
    COLOR = (122, 122, 130)

    def head(self, hero, cover):
        J = hero.J
        hs, Rh = hero.hs, hero.Rh
        hb, hd, P = natural_head_ops(J, hair=None, jaw=0.8, ears=False, age=0.6)
        face, ears = elf_face_ops(J, P)
        E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
        hd = hd + face
        for sx in (-1, 1):
            hd.append(("sub", E((sx * 0.95, -1.95, -1.0), (0.38, 0.22, 0.42)), 0.25))  # gaunt hollows
            hd.append(("sub", Sphere(P((sx * 0.62, -2.2, 0.0)), 0.36 * hs), 0.12))  # sunken eyes
        if cover in ("none", "circlet", "goggles", "hat", "cap", "skullcap") or (cover == "hood" and hero.cls.KEY == "rogue"):
            hd += ears
            self.ears_on = True
        else:
            self.ears_on = False
        if cover in ("none", "circlet", "goggles") and not hero.has("bald"):
            rf = config.r_feature
            for t in np.linspace(0.12, 0.92, 6):  # crest of spiked locks
                th = math.radians(-60 + 170 * t)
                base = P((0, 0.3 + 2.25 * math.sin(th) * 0.95, 0.2 + 2.2 * math.cos(th)))
                out = _n(base - P((0, 0.3, 0.2)))
                tip = base + out * (0.85 - 0.3 * abs(t - 0.4)) * hs + Rh @ np.array([0, 0.5, 0]) * hs
                hd.append(("add", Cone(base - out * 0.2 * hs, tip, 0.5 * hs, max(rf(0.14), 0.38)), 0.12))
        return hb, hd, P

    def head_detail(self, f, hero, P, cover):
        hs, Rh = hero.hs, hero.Rh
        rf = config.r_feature
        if getattr(self, "ears_on", False):
            down = Rh @ np.array([0, 0, -1.0])
            for sx in (-1, 1):  # two rings through the lower edge of each ear
                base, tip = P((sx * 1.9, 0.2, -0.35)), P((sx * 2.95, 1.05, 0.3))
                ax = _n(tip - base)
                for t in (0.3, 0.5):
                    q = f.surface_point(lerp(base, tip, t), down, t_max=1.5 * hs)
                    if q is not None:
                        f.add(Torus(q + down * 0.15 * hs, ax, 0.32 * hs, max(rf(0.1), 0.32)), k=0.02)
        if cover == "helm":
            return
        fwd = Rh @ np.array([0, -1.0, 0])
        q = f.surface_point(P((0.55, -1.2, 0.62)), fwd, t_max=3.0 * hs)
        if q is not None:
            f.add(Sphere(q, rf(0.14)), k=0.02)  # brow stud
        if not config.FDM:
            for sx in (-1, 1):  # tattoo lines across the cheeks
                pts = []
                for t in np.linspace(0, 1, 6):
                    loc = np.array([sx * (0.5 + 0.9 * t), -2.0 + 0.5 * t, -0.65 - 0.35 * t])
                    q = f.surface_point(P((0, -0.2, -0.6)), _n(Rh @ (loc - np.array([0, -0.2, -0.6]))), t_max=4.0 * hs)
                    if q is not None:
                        pts.append(q)
                for a, b in zip(pts[:-1], pts[1:]):
                    f.sub(Cone(a, b, 0.06), k=0.02)


KIT = ShadarKai()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/shadar_kai.py", "race": {"key": "shadar_kai", "name": "Shadar-kai"}}
# ///
