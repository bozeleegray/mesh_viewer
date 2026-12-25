"""Lizardfolk: reptilian humanoids, heavy and long-tailed. The lizardfolk kit's crocodilian head (a flat skull
table, a long snout with a bulbous rostrum, a separate lower jaw tucked under the overhanging upper jaw,
interlocking teeth, raised nostrils, brow ridges, slit-pupilled eyes with lids, tympana, jaw muscles and a
gular pouch) on a thick neck, a crest of dorsal spines from the crown down the neck, shingled scales on the
neck and tail and granules on the head, a thick tail lying round on the base, clawed hands and bare clawed
feet."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone
from detailed.canine import _n
from detailed.lizardfolk import head_details, head_ops as lizard_head_ops

from heroes.core import RaceKit
from heroes.races.beast import add_tail, claws, clawed_feet, scales, tail_path

BODY = {"scale": 1.06, "head_scale": 1.1, "bulk": 1.06, "chest_mul": 1.04, "hand_mul": 1.06}
TAGS = {"race": "lizardfolk", "creature_type": "humanoid", "features": ["scales", "tail", "claws", "snout", "spines"]}


class Lizardfolk(RaceKit):
    KEY = "lizardfolk"
    NAME = "Lizardfolk"
    BODY = BODY
    FEET = "bare"
    FLAGS = ("muzzle", "tail")
    HEADGEAR = ("circlet", "none")
    TAGS = TAGS
    COLOR = (122, 132, 114)

    @staticmethod
    def frame(hero):
        Rh, s = hero.Rh, hero.s
        hc = hero.J["head"] + Rh @ np.array([0, 0.5, 0.2]) + np.array([0, 0, 0.6 * s])
        return hc, Rh

    def head(self, hero, cover):
        J, s = hero.J, hero.s
        hc, hR = self.frame(hero)
        hb, info = lizard_head_ops(hc, hR)
        self.info = info
        neck1 = hc + hR @ np.array([0, 1.2, -0.7])
        self.neck1 = neck1
        hb = list(hb) + [("add", Cone(J["neck"] - hero.up_c * 0.6 * s, neck1, 1.7 * s * hero.body["bulk"], 1.45), 0.8)]
        P = lambda q: hc + hR @ np.asarray(q, float)
        return hb, [], P

    def head_detail(self, f, hero, P, cover):
        J, s = hero.J, hero.s
        hc, hR = self.frame(hero)
        big = [(J["neck"] - hero.up_c * 1.2 * s, self.neck1, 2.2 * s)]
        fine = [self.info["head"]]
        if self.tail is not None:
            pts = self.tail
            big.append((pts[0], pts[len(pts) // 2], 1.8 * s))
            fine.append((pts[len(pts) // 2], pts[-1], 1.2 * s))
        scales(f, hero, big, fine, hero.seed)
        head_details(f, hc, hR)
        rf = config.r_feature
        for i in range(6):  # dorsal spines from the crown down the neck
            t = i / 5
            q = P((0, 0.9 + 1.4 * t, 1.25 - 1.6 * t))
            f.add(Cone(q - hR @ np.array([0, 0, 0.2]), q + hR @ np.array([0, 0.45, 0.7 - 0.3 * t]), rf(0.3 - 0.06 * t), rf(0.12)), k=0.06)

    def extras(self, f, hero):
        pts = tail_path(hero, length=14.0, side=1.0, lift=0.9)
        add_tail(f, pts, config.r_haft(1.4 * hero.s), config.r_haft(0.5))
        self.tail = pts

    def feet(self, f, hero):
        clawed_feet(f, hero, sf=1.1)

    def hand_detail(self, f, hero, c, axis, back):
        claws(f, hero, c, axis, back, length=0.6)

    def skull(self, hero):
        hc, hR = self.frame(hero)
        hs = hero.hs
        q = np.linalg.solve(hero.Rh, hc - hero.J["head"]) / hs + np.array([0, 0.65, 0.3]) / hs
        return tuple(q), (1.7 / hs, 1.85 / hs, 1.3 / hs)


KIT = Lizardfolk()
KIT.tail = None


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/lizardfolk.py", "race": {"key": "lizardfolk", "name": "Lizardfolk"}}
# ///
