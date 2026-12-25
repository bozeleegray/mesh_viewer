"""Kalashtar: humans joined to dream spirits; human proportions, a little taller and more slender, with fine,
symmetrical, serene features (calm brows, high smooth cheekbones), a shaved scalp with a long topknot
bound by two rings, and a small raised crystal set at the centre of the brow."""
import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere
from detailed.canine import _n
from detailed.folk import Torus
from detailed.wizard_mentor import Crystal

from heroes.core import RaceKit
from heroes.races.human import natural_head

BODY = {"scale": 1.06, "head_scale": 1.1, "bulk": 0.94, "leg_mul": 1.02}
TAGS = {"race": "kalashtar", "creature_type": "humanoid", "features": ["topknot", "brow crystal"]}


class Kalashtar(RaceKit):
    KEY = "kalashtar"
    NAME = "Kalashtar"
    BODY = BODY
    TAGS = TAGS
    COLOR = (140, 134, 130)

    def head(self, hero, cover):
        hero.flags.add("bald")
        hb, hd, P = natural_head(hero, cover, jaw=0.88, age=0.0, hair_n=0, seed_off=16)
        hs, Rh = hero.hs, hero.Rh
        E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
        for sx in (-1, 1):
            hd.append(("add", E((sx * 1.0, -1.6, -0.35), (0.5, 0.42, 0.28)), 0.25))
        return hb, hd, P

    def head_detail(self, f, hero, P, cover):
        hs, Rh = hero.hs, hero.Rh
        rf = config.r_feature
        fwd = Rh @ np.array([0, -1.0, 0])
        if cover not in ("helm", "skullcap"):
            q = f.surface_point(P((0, -1.0, 0.85)), fwd, t_max=3.0 * hs)
            if q is not None:
                f.add(Crystal(q - fwd * 0.1, fwd, config.fdm_pick(0.48, 0.6), 0.3 * hs, 0.5 * hs, alpha=40, spin=0), k=0.05)
        if cover in ("none", "circlet", "goggles"):
            root = P((0, 0.9, 2.0))
            up = Rh @ np.array([0, 0.25, 1.0])
            f.add(Sphere(root + up * 0.3 * hs, 0.62 * hs), k=0.2)  # gathered knot
            tail = [root + up * 0.5 * hs, root + Rh @ np.array([0, 1.4, 0.4]) * hs, root + Rh @ np.array([0, 2.0, -1.4]) * hs,
                    root + Rh @ np.array([0, 2.1, -3.0]) * hs]
            from detailed.biped import tube
            tube(f, tail, [0.45 * hs, 0.42 * hs, 0.36 * hs, rf(0.25 * hs)], k=0.15)
            for t in (0.25, 0.55):
                c = tail[1] if t < 0.4 else tail[2]
                f.add(Torus(c, _n(tail[2] - tail[1]), 0.42 * hs, rf(0.12)), k=0.03)


KIT = Kalashtar()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/kalashtar.py", "race": {"key": "kalashtar", "name": "Kalashtar"}}
# ///
