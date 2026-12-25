"""Gnome: Small (19 mm to the crown) with a very big head. The naturalistic head given gnomish features: a
big round nose with nostril wings, round rosy cheeks, raised arched brows, laugh lines at the eyes, a wide
upturned smile and small pointed ears; a short rounded beard with a curled, upturned moustache (some
characters are clean-shaven); short tousled hair when the head is bare."""
import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere
from detailed import bandit_kit as kit
from detailed.biped import lerp
from detailed.canine import _basis, _n
from detailed.folk import hair_clumps

from heroes.core import RaceKit
from heroes.races.human import CRANIUM

BODY = {"scale": 0.68, "head_scale": 1.5, "size": "S", "bulk": 1.04, "belly": 0.35, "ankle": 1.3}
TAGS = {"race": "gnome", "creature_type": "humanoid", "features": ["big nose", "pointed ears"]}
BEARDED = ("artificer", "cleric", "druid", "wizard", "fighter", "barbarian", "bard")


def gnome_face(hero, P, cover, beard=True, nose=0.62):
    hs, Rh = hero.hs, hero.Rh
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
    face = [("add", Sphere(P((0, -2.62, -0.62)), nose * hs), 0.2), ("add", E((0, -2.3, -0.1), (0.36, 0.4, 0.5)), 0.2)]
    for sx in (-1, 1):
        face.append(("add", Sphere(P((sx * 0.38, -2.5, -0.92)), 0.3 * hs), 0.1))
        face.append(("add", E((sx * 1.1, -1.78, -0.68), (0.7, 0.55, 0.6)), 0.25))
        face.append(("add", Cone(P((sx * 0.25, -2.2, 0.62)), P((sx * 0.65, -2.17, 0.9)), rf(0.13 * hs), rf(0.12 * hs)), 0.06))
        face.append(("add", Cone(P((sx * 0.65, -2.17, 0.9)), P((sx * 1.08, -1.95, 0.72)), rf(0.12 * hs), rf(0.1 * hs)), 0.06))
        face.append(("sub", Cone(P((sx * 0.98, -2.0, -0.12)), P((sx * 1.25, -1.8, 0.05)), 0.06 * hs), 0.03))
        if cover not in ("helm", "hood"):
            root = P((sx * 1.95, 0.2, -0.3))
            tip = root + Rh @ np.array([sx * 0.95, 0.55, 0.55]) * hs
            nr = _n(Rh @ np.array([sx * 0.4, -1.0, 0.1]))
            face.append(("add", Ellipsoid(lerp(root, tip, 0.4), (0.5 * hs, config.fdm_pick(0.34, 0.5), 0.72 * hs), _basis(tip - root, nr)), 0.12))
            face.append(("add", Cone(lerp(root, tip, 0.5), tip, rf(0.3), rf(0.2)), 0.1))
    if beard:
        face += [("add", E((0, -1.25, -1.85), (1.6, 0.95, 1.0)), 0.35), ("add", E((0, -1.75, -2.35), (0.95, 0.6, 0.62)), 0.3)]
        for sx in (-1, 1):
            face.append(("add", Cone(P((sx * 0.15, -2.55, -1.2)), P((sx * 0.85, -2.3, -1.35)), rf(0.24 * hs), rf(0.18 * hs)), 0.08))
            face.append(("add", Cone(P((sx * 0.85, -2.3, -1.35)), P((sx * 1.15, -2.05, -1.0)), rf(0.18 * hs), rf(0.13 * hs)), 0.06))
    else:
        smile = [P((x, -2.3 - 0.18 * (1 - (x / 0.8) ** 2), -1.72 + 0.32 * (x / 0.8) ** 2)) for x in np.linspace(-0.8, 0.8, 9)]
        face += [("sub", Cone(a, b, 0.08 * hs), 0.04) for a, b in zip(smile[:-1], smile[1:])]
    return face


class Gnome(RaceKit):
    KEY = "gnome"
    NAME = "Gnome"
    BODY = BODY
    TAGS = TAGS
    COLOR = (146, 130, 120)

    def head(self, hero, cover):
        J = hero.J
        hb, hd, P = kit.head_ops(J, ears=False, hair=None, jaw=1.05)
        hd = hd + gnome_face(hero, P, cover, beard=hero.cls.KEY in BEARDED)
        if not hero.has("bald") and cover in ("none", "circlet", "goggles", "hat", "cap", "skullcap"):
            rng = np.random.default_rng(hero.seed + 606)
            full = cover in ("none", "circlet", "goggles")
            hd += hair_clumps(P, hero.hs, rng, n=60 if full else 24, whorl=(0.2, 0.6, 2.3), fringe=False,
                              length=(1.2, 1.9) if full else (0.9, 1.3), r0=0.36, lift=0.25 if full else 0.05, cranium=CRANIUM)
        return hb, hd, P


KIT = Gnome()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/gnome.py", "race": {"key": "gnome", "name": "Gnome"}}
# ///
