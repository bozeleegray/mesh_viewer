"""Elf: slender and tall (32 mm to the crown), a slightly smaller head; the naturalistic head given the elf
wizard's fine features (high cheekbones over soft hollows, a narrow pointed chin, a slim straight nose
bridge, finely arched brows) and long leaf-shaped ears swept up and back, with an inner fold. Long
strand-clump hair falling to the nape when the head is bare, shorter under a hat, none under a helm or
hood; the ears poke out through a hood that has ear openings and fold away under the others."""
import numpy as np

from detailed.bandit_kit import head_ops as natural_head_ops
from detailed.elf_wizard import face_ops as elf_face_ops
from detailed.folk import hair_clumps
from detailkit.sdf import Ellipsoid

from heroes.core import RaceKit
from heroes.races.human import CRANIUM

BODY = {"scale": 1.04, "head_scale": 1.08, "bulk": 0.92, "leg_mul": 1.03, "chest_mul": 0.94}
TAGS = {"race": "elf", "creature_type": "humanoid", "features": ["pointed ears"]}


def elf_head(hero, cover, jaw=0.84, hair_n=50, hair_len=(2.0, 3.0), ears_long=True):
    J = hero.J
    hb, hd, P = natural_head_ops(J, hair=None, jaw=jaw, ears=False)
    face, ears = elf_face_ops(J, P)
    hd = hd + face
    show_ears = cover in ("none", "circlet", "goggles", "hat", "cap", "skullcap") or (cover == "hood" and hero.has("ears_through_hood")
                                                                                        and hero.cls.KEY == "rogue")
    if show_ears:
        hd = hd + ears
    rng = np.random.default_rng(hero.seed + 202)
    if not hero.has("bald"):
        if cover in ("none", "circlet", "goggles"):
            hd += hair_clumps(P, hero.hs, rng, n=hair_n, whorl=(0.0, 0.5, 2.4), fringe=False, length=hair_len, r0=0.36, lift=0.1,
                              cranium=CRANIUM)
            hd.append(("add", Ellipsoid(P((0, 1.0, -1.3)), np.array([1.95, 1.35, 2.0]) * hero.hs, hero.Rh), 0.5))  # down the nape
            for sx in (-1, 1):
                hd.append(("add", Ellipsoid(P((sx * 1.45, 0.75, -1.6)), np.array([0.62, 0.9, 1.8]) * hero.hs, hero.Rh), 0.45))
        elif cover in ("hat", "cap", "skullcap"):
            hd += hair_clumps(P, hero.hs, rng, n=20, whorl=(0.0, 0.2, 2.6), fringe=False, length=(1.4, 2.2), r0=0.34, lift=0.05,
                              cranium=CRANIUM)
            hd.append(("add", Ellipsoid(P((0, 1.0, -1.3)), np.array([1.9, 1.3, 1.9]) * hero.hs, hero.Rh), 0.5))
    return hb, hd, P


class Elf(RaceKit):
    KEY = "elf"
    NAME = "Elf"
    BODY = BODY
    FLAGS = ("ears_through_hood",)
    TAGS = TAGS
    COLOR = (140, 138, 128)

    def head(self, hero, cover):
        return elf_head(hero, cover)


KIT = Elf()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/elf.py", "race": {"key": "elf", "name": "Elf"}}
# ///
