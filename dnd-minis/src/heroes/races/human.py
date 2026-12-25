"""Human: the reference proportions (31.5 mm to the crown at scale 1.04), the naturalistic head of the
bandit kit (open eyes under lids, nostril wings, lips, rolled-rim ears), tousled strand-clump hair when
the head is bare or wears a circlet, a short cropped cap of hair under a hat, and nothing under a helm
or hood."""
import numpy as np

from detailed.bandit_kit import head_ops as natural_head_ops
from detailed.folk import hair_clumps

from heroes.core import RaceKit

CRANIUM = ((0, 0.3, 0.2), (1.82, 2.2, 2.15))


def natural_head(hero, cover, jaw=1.05, age=0.2, ears=True, hair_n=55, hair_len=(1.4, 2.2), seed_off=0):
    hair_n = int(hair_n)
    """Natural head with hair suited to the headgear. Returns (body, detail, P)."""
    J = hero.J
    covered = cover in ("helm", "hood")
    hb, hd, P = natural_head_ops(J, hair=None, jaw=jaw, age=age, ears=ears and not covered)
    rng = np.random.default_rng(hero.seed + 101 + seed_off)
    if hero.has("bald") or hair_n <= 0:
        return hb, hd, P
    if cover in ("none", "circlet", "goggles"):
        hd += hair_clumps(P, hero.hs, rng, n=hair_n, whorl=(0.2, 0.6, 2.3), fringe=False, length=hair_len, r0=0.36,
                          lift=0.12, cranium=CRANIUM)
    elif cover in ("hat", "cap", "skullcap"):
        hd += hair_clumps(P, hero.hs, rng, n=max(10, hair_n // 3), whorl=(0.0, 0.2, 2.6), fringe=False,
                          length=(0.9, 1.4), r0=0.32, lift=0.05, cranium=CRANIUM)
    return hb, hd, P


class Human(RaceKit):
    KEY = "human"
    NAME = "Human"
    BODY = {"scale": 1.04}
    TAGS = {"race": "human", "creature_type": "humanoid", "features": []}

    def head(self, hero, cover):
        return natural_head(hero, cover)


KIT = Human()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/human.py", "race": {"key": "human", "name": "Human"}}
# ///
