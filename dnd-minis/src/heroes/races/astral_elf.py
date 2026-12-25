"""Astral Elf: elves of the Astral Sea. Elven build and features; a faceted star-gem set in the brow; lines
of engraved starlight points (constellations) running from the temples down over the cheekbones; long hair
held back by a flat band."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Sphere
from detailed.canine import _n
from detailed.wizard_mentor import Crystal

from heroes.core import RaceKit
from heroes.races.elf import elf_head

BODY = {"scale": 1.05, "head_scale": 1.08, "bulk": 0.92, "leg_mul": 1.04, "chest_mul": 0.94}
TAGS = {"race": "astral elf", "creature_type": "humanoid", "features": ["pointed ears", "star gem", "starlight markings"]}


class AstralElf(RaceKit):
    KEY = "astral_elf"
    NAME = "Astral Elf"
    BODY = BODY
    FLAGS = ("ears_through_hood",)
    TAGS = TAGS
    COLOR = (138, 136, 146)

    def head(self, hero, cover):
        return elf_head(hero, cover, jaw=0.82)

    def head_detail(self, f, hero, P, cover):
        hs, Rh = hero.hs, hero.Rh
        rf = config.r_feature
        fwd = Rh @ np.array([0, -1.0, 0])
        if cover not in ("helm", "skullcap"):
            q = f.surface_point(P((0, -1.0, 0.95)), fwd, t_max=3.0 * hs)
            if q is not None:
                f.add(Crystal(q - fwd * 0.1, fwd, config.fdm_pick(0.48, 0.6) * max(1.0, hs), 0.3 * hs, 0.5 * hs, alpha=40, spin=0), k=0.05)
        if cover == "helm":
            return
        for sx in (-1, 1):
            for t in np.linspace(0.0, 1.0, 5):  # constellation beads from temple to cheekbone
                loc = np.array([sx * (1.55 - 0.45 * t), -1.35 - 0.35 * t, 0.55 - 1.0 * t + 0.12 * math.sin(7 * t)])
                d = _n(Rh @ (loc / np.linalg.norm(loc)))
                q = f.surface_point(P((0, 0, 0)), d, t_max=4.0 * hs)
                if q is not None:  # engraved star points (raised beads measured as thin relief)
                    f.sub(Sphere(q, 0.15 * max(1.0, hs)), k=0.02)


KIT = AstralElf()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/astral_elf.py", "race": {"key": "astral_elf", "name": "Astral Elf"}}
# ///
