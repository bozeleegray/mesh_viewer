"""Githyanki: tall, slender and gaunt (5e: speckled skin in yellow, green or brown shades), a lean face with
pronounced cheekbones, a small flattened nose with slit nostrils, and pointed ears swept back whose rear
edge is serrated; hair drawn back into a knot at the crown.
Sources (#1320): dnd5e.wikidot.com/lineage:githyanki; greyhawkonline.com/greyhawkwiki/Gith_(race)."""
import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere
from detailed.biped import lerp
from detailed.canine import _basis, _n

from heroes.core import RaceKit
from heroes.races.human import natural_head

BODY = {"scale": 1.05, "head_scale": 1.04, "bulk": 0.84, "leg_mul": 1.04, "arm_mul": 1.04, "chest_mul": 0.9}
TAGS = {"race": "githyanki", "creature_type": "humanoid", "features": ["serrated pointed ears", "flat nose", "gaunt"]}


def gith_face(hero, P):
    """Shared gith face: cheekbone ridges, a small flattened nose with slit nostrils, a narrow mouth line."""
    hs, Rh = hero.hs, hero.Rh
    ops = []
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(P((sx * 0.95, -1.62, -0.3)), np.array([0.55, 0.38, 0.3]) * hs, Rh), 0.2))
    ops.append(("add", Ellipsoid(P((0, -2.08, -0.45)), np.array([0.42, 0.3, 0.36]) * hs, Rh), 0.18))  # flat nose
    for sx in (-1, 1):
        ops.append(("sub", Cone(P((sx * 0.17, -2.36, -0.66)), P((sx * 0.27, -2.26, -0.6)), 0.09 * hs), 0.04))
    return ops


def gith_ears(hero, P, serrated):
    """Pointed ears swept back; a serrated ear carries three blunt points along its rear edge."""
    hs, Rh = hero.hs, hero.Rh
    rf = config.r_feature
    ops = []
    for sx in (-1, 1):
        root = P((sx * 1.9, 0.3, -0.25))
        tip = root + Rh @ np.array([sx * 0.7, 1.25, 0.75]) * hs
        nr = _n(Rh @ np.array([sx * 0.5, -1.0, 0.1]))
        ops.append(("add", Ellipsoid(lerp(root, tip, 0.42), (0.5 * hs, config.fdm_pick(0.6, 0.7), 0.78 * hs), _basis(tip - root, nr)), 0.12))
        ops.append(("add", Cone(lerp(root, tip, 0.5), tip, rf(0.32), rf(0.24)), 0.1))
        if serrated:
            back = _n(Rh @ np.array([0.0, 0.6, -1.0]))
            for t in (0.3, 0.52, 0.74):
                c = lerp(root, tip, t) + back * 0.42 * hs
                ops.append(("add", Cone(c - back * 0.3 * hs, c + back * 0.2 * hs, rf(0.3), rf(0.27)), 0.06))
    return ops


class Githyanki(RaceKit):
    KEY = "githyanki"
    NAME = "Githyanki"
    BODY = BODY
    TAGS = TAGS
    COLOR = (150, 146, 112)

    def head(self, hero, cover):
        hb, hd, P = natural_head(hero, cover, jaw=0.84, age=0.15, ears=False, hair_n=36, hair_len=(0.9, 1.4), seed_off=23)
        hs = hero.hs
        hd = hd + gith_face(hero, P)
        if cover not in ("helm", "hood"):
            hd += gith_ears(hero, P, serrated=True)
        if cover in ("none", "circlet", "goggles"):
            hd.append(("add", Ellipsoid(P((0, 0.9, 1.75)), np.array([0.62, 0.62, 0.55]) * hs, hero.Rh), 0.2))  # crown knot
            hd.append(("add", Sphere(P((0, 1.0, 2.25)), 0.42 * hs), 0.15))
        return hb, hd, P


KIT = Githyanki()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/githyanki.py", "race": {"key": "githyanki", "name": "Githyanki"}}
# ///
