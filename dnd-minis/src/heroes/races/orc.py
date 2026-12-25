"""Orc: tall and powerful. The orc kit's prognathous head (a heavy bossed brow with frown furrows, deep-set
hooded eyes, a broad flat nose with flared nostrils, a massive jaw and underslung chin with a thick jutting
lower lip, two lower tusks splaying out past the upper lip), long swept-back notched ears with iron rings
in the left one, and a crest of swept-back locks over a bound queue when the head is bare."""
import numpy as np

from detailkit import config
from detailed.biped import tube
from detailed.orc_warrior import CRANIUM, head_ops as orc_head_ops

from heroes.core import RaceKit

BODY = {"scale": 1.1, "head_scale": 1.1, "bulk": 1.16, "chest_mul": 1.12, "span_mul": 1.04, "hand_mul": 1.06}
TAGS = {"race": "orc", "creature_type": "humanoid", "features": ["tusks", "long ears", "mohawk", "muscular"]}


class Orc(RaceKit):
    KEY = "orc"
    NAME = "Orc"
    BODY = BODY
    FLAGS = ("muzzle",)
    TAGS = TAGS
    COLOR = (126, 132, 112)

    def head(self, hero, cover):
        J = hero.J
        c = J["head"] + hero.Rh @ np.array([0, 0.1, -0.05]) * hero.hs
        body, det, ears, rings, hair = orc_head_ops(c, hero.Rh)
        self.rings = rings if cover not in ("helm", "hood") else []
        if cover not in ("helm", "hood"):
            det = det + ears
        if cover in ("none", "circlet", "goggles") and not hero.has("bald"):
            det = det + hair
        P = lambda q: c + hero.Rh @ np.asarray(q, float) * 1.0
        self.c = c
        return body, det, P

    def head_detail(self, f, hero, P, cover):
        for _tag, pts, r in getattr(self, "rings", []):
            tube(f, pts, r, k=0.03)

    def skull(self, hero):
        c, r = CRANIUM
        hs = hero.hs
        return (c[0] / hs, (c[1] + 0.1) / hs, (c[2] - 0.05) / hs), tuple(x / hs for x in r)


KIT = Orc()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/orc.py", "race": {"key": "orc", "name": "Orc"}}
# ///
