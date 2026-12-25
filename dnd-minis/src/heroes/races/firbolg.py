"""Firbolg: gentle giant-kin of the forest, tall and heavy (35 mm to the crown, a round belly). A broad face
with a wide, bovine nose (a flat bridge widening to a broad muzzle with big nostrils), a heavy brow, and
large drooping ears pointing out and down; long hair and a braided beard."""
import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere
from detailed.biped import lerp
from detailed.blacksmith import plait
from detailed.canine import _basis, _n

from heroes.core import RaceKit
from heroes.races.human import natural_head

BODY = {"scale": 1.12, "head_scale": 1.12, "bulk": 1.12, "belly": 0.6, "chest_mul": 1.06, "hand_mul": 1.05}
TAGS = {"race": "firbolg", "creature_type": "humanoid", "features": ["bovine nose", "large ears", "beard", "tall"]}


class Firbolg(RaceKit):
    KEY = "firbolg"
    NAME = "Firbolg"
    BODY = BODY
    TAGS = TAGS
    COLOR = (134, 136, 124)

    def head(self, hero, cover):
        hb, hd, P = natural_head(hero, cover, jaw=1.1, age=0.4, hair_n=60, hair_len=(2.0, 3.0), seed_off=14, ears=False)
        hs, Rh = hero.hs, hero.Rh
        rf = config.r_feature
        E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
        hd = hd + [("add", E((0, -1.98, 0.5), (1.35, 0.42, 0.34)), 0.25),
                   ("add", E((0, -2.45, -0.85), (0.95, 0.6, 0.55)), 0.3),  # broad bovine muzzle
                   ("add", Cone(P((0, -2.25, 0.25)), P((0, -2.6, -0.6)), 0.32 * hs, 0.5 * hs), 0.2)]
        for sx in (-1, 1):
            hd.append(("sub", Sphere(P((sx * 0.42, -3.0, -1.0)), 0.18 * hs), 0.05))  # big nostrils
            if cover not in ("helm", "hood"):
                root = P((sx * 1.9, 0.2, -0.3))
                tip = root + Rh @ np.array([sx * 1.6, 0.25, -0.55]) * hs  # out and down
                nr = _n(Rh @ np.array([sx * 0.3, -1.0, 0.3]))
                hd.append(("add", Ellipsoid(lerp(root, tip, 0.45), (0.62 * hs, config.fdm_pick(0.36, 0.5), 1.05 * hs), _basis(tip - root, nr)), 0.12))
                hd.append(("add", Cone(lerp(root, tip, 0.5), tip, rf(0.32 * hs), rf(0.22)), 0.1))
        return hb, hd, P

    def head_detail(self, f, hero, P, cover):
        hs, Rh = hero.hs, hero.Rh
        E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
        f.add(E((0, -1.55, -1.95), (1.65, 0.95, 1.0)), k=0.4)  # beard over the jaw
        for sx in (-1, 1):
            f.add(E((sx * 1.3, -1.05, -1.35), (0.55, 0.8, 1.0)), k=0.35)
        a = P((0, -1.95, -2.5))
        fwd = _n(hero.fwd_c * np.array([1, 1, 0]))
        pts = [a]
        for t in np.linspace(0.3, 1.0, 4):
            o = a + np.array([0, 0, -2.6 * hero.s * t])
            q = f.surface_point(o - fwd * 2.0 * hero.s, fwd, t_max=6.0 * hero.s)
            pts.append((q + fwd * 0.45) if q is not None and q[2] < pts[-1][2] else o + fwd * 0.3)
        plait(f, pts, config.fdm_pick(0.6, 0.8), fwd, hero.seed)


KIT = Firbolg()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/firbolg.py", "race": {"key": "firbolg", "name": "Firbolg"}}
# ///
