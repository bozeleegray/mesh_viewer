"""Duergar: grey dwarves of the Underdark. Dwarven build and features, gaunter: a bald, ridged skull, a
deeper brow over sunken eyes, slightly pointed ears drawn back, hollow cheeks and furrowed skin; a long
beard with plaits (shorter and forked for casters and musicians)."""
import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere

from heroes.races.dwarf import BODY as DWARF_BODY, Dwarf
from heroes.races.variants import natural_head

BODY = dict(DWARF_BODY, bulk=1.05, chest_mul=1.02, belly=0.1)
TAGS = {"race": "duergar", "creature_type": "humanoid", "features": ["beard", "braids", "bald", "pointed ears", "stout"]}


class Duergar(Dwarf):
    KEY = "duergar"
    NAME = "Duergar"
    BODY = BODY
    TAGS = TAGS
    COLOR = (124, 124, 126)
    BALD = True

    def head(self, hero, cover):
        hero.flags.add("bald")
        hb, hd, P = natural_head(hero, cover, jaw=1.1, age=1.0, hair_n=0, seed_off=12)
        hs, Rh = hero.hs, hero.Rh
        rf = config.r_feature
        E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
        for sx in (-1, 1):
            hd.append(("sub", E((sx * 0.95, -1.9, -1.05), (0.36, 0.22, 0.4)), 0.25))  # hollow cheeks
            if cover not in ("helm", "hood"):
                hd.append(("add", Cone(P((sx * 1.9, 0.35, 0.1)), P((sx * 2.25, 0.85, 0.75)), 0.26 * hs, rf(0.12)), 0.1))  # ear point
        if cover in ("none", "circlet", "goggles"):
            for x in (-0.6, 0.0, 0.6):  # ridges over the bald skull
                pts = [P((x * (1 - 0.2 * t), -1.2 + 2.6 * t, 1.9 + 0.35 * np.sin(np.pi * t))) for t in np.linspace(0, 1, 6)]
                hd += [("add", Cone(a, b, rf(0.18 * hs)), 0.12) for a, b in zip(pts[:-1], pts[1:])]
        return hb, hd, P


KIT = Duergar()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/duergar.py", "race": {"key": "duergar", "name": "Duergar"}}
# ///
