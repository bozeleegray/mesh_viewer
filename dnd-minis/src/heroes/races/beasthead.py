"""Base for species whose head comes from an animal kit at a scale (#1320)."""
import numpy as np

from heroes.core import RaceKit
from heroes.races.beast import claws


class BeastHeaded(RaceKit):
    """Subclasses set HEAD_S (animal head scale), HEAD_OFF (head-frame offset, head units), PITCH (deg)
    and implement animal(c, R, s) -> (body, detail, P)."""
    HEAD_S = 1.0
    HEAD_OFF = (0.0, 0.0, 0.0)
    PITCH = 0.0
    CLAW = 0.0
    FLAGS = ("muzzle",)
    HEADGEAR = ("circlet", "goggles", "none")
    CRANIUM = ((0, 0, 0), (1.8, 2.0, 1.8))

    def frame(self, hero):
        from detailkit.sdf import rot_matrix
        R = hero.Rh @ rot_matrix(self.PITCH, 0, 0)
        c = hero.J["head"] + hero.Rh @ (np.asarray(self.HEAD_OFF, float) * hero.hs)
        return c, R

    def head(self, hero, cover):
        c, R = self.frame(hero)
        return self.animal(hero, c, R, self.HEAD_S * hero.hs / 1.19, cover)

    def skull(self, hero):
        k = self.HEAD_S / 1.19
        cc, rr = self.CRANIUM
        return tuple(np.asarray(self.HEAD_OFF, float) + np.asarray(cc, float) * k), tuple(np.asarray(rr, float) * k)

    def hand_detail(self, f, hero, c, axis, back):
        if self.CLAW > 0:
            claws(f, hero, c, axis, back, length=self.CLAW)
