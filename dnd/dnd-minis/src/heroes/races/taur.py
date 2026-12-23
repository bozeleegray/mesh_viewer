"""Taur body plan (#1320): the humanoid half stands on stub legs hidden in the chest of an animal body
built from the horse kit (`horse.horse_ops`, no neck), whose withers set the humanoid's ground, so robes,
skirts and cloaks end over the animal's back while the animal stands on the base."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere
from detailed.canine import _n
from detailed.horse import horse_ops

from heroes.core import RaceKit


class TaurKit(RaceKit):
    FEET = "hoof"
    FLAGS = ("taur",)
    SH = 1.1         # animal body scale
    LEAN_Y = 8.6     # humanoid pelvis ahead of the animal origin, units of SH

    def ground(self, hero):
        return hero.H + 19.0 * self.SH - 3.2 * hero.body["scale"]

    def animal_y0(self):
        return 0.6 * self.SH

    def adjust_stance(self, hero, spec):
        s = hero.body["scale"]
        py = (self.animal_y0() - self.LEAN_Y * self.SH) / s
        spec["pelvis_xy"] = (0.0, py)
        spec["feet"] = {1: (1.0, py), -1: (-1.0, py)}
        spec["crouch"] = 0.99
        pr = spec.get("pelvis_rot", (0, 0, 0))
        spec["pelvis_rot"] = (0, 0, pr[2] * 0.5)
        spec["toe"] = {1: (0.2, -1.0, 0), -1: (-0.2, -1.0, 0)}
        spec["knee_pole"] = {1: (0.1, -1.0, 0.0), -1: (-0.1, -1.0, 0.0)}
        return spec

    def animal_ops(self, hero):
        ops, info = horse_ops(hero.H - 0.1, raise_fore=None, s=self.SH, y0=self.animal_y0(), neck=False)
        self.info = info
        return ops

    def body_ops(self, hero):
        ops = self.animal_ops(hero)
        pel = hero.J["pelvis"]
        ops.append(("add", Ellipsoid(pel + np.array([0, 0.6, -2.0]) * self.SH, np.array([3.4, 3.2, 3.4]) * self.SH), 1.5))  # waist into the withers
        return ops

    def tail(self, f, hero, n=5, length=7.0, seed=0):
        """Hanging hair tail from the dock: tapered locks falling and fanning a little."""
        rng = np.random.default_rng(seed)
        root = self.info["tail_root"]
        rf = config.r_feature
        for j in range(n):
            off = np.array([(j - (n - 1) / 2) * 0.35, 0.3 * rng.uniform(-1, 1), 0]) * self.SH
            pts = [root + off * 0.3, root + off + np.array([0, 1.2, -1.6]) * self.SH,
                   root + off * 1.4 + np.array([0, 1.8, -length * 0.55]) * self.SH, root + off * 1.6 + np.array([0, 1.6, -length]) * self.SH]
            from detailed.biped import tube
            tube(f, pts, [0.7 * self.SH, 0.6 * self.SH, 0.45 * self.SH, rf(0.3)], k=0.15)
