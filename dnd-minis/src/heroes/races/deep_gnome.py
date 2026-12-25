"""Deep Gnome (svirfneblin): Small and wiry, a big hairless head with a craggy, stone-like skin, a large
hooked nose, deep-set eyes under a heavy brow, broad pointed ears swept back and a sharp chin."""
import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere
from detailed import bandit_kit as kit
from detailed.biped import lerp
from detailed.canine import _basis, _n
from detailed.goblin import texture

from heroes.core import RaceKit

BODY = {"scale": 0.7, "head_scale": 1.42, "size": "S", "bulk": 0.94, "ankle": 1.3}
TAGS = {"race": "deep gnome", "creature_type": "humanoid", "features": ["bald", "big nose", "pointed ears", "stony skin"]}


class DeepGnome(RaceKit):
    KEY = "deep_gnome"
    NAME = "Deep Gnome"
    BODY = BODY
    FLAGS = ("bald",)
    TAGS = TAGS
    COLOR = (128, 126, 122)

    def head(self, hero, cover):
        hero.flags.add("bald")
        J = hero.J
        hs, Rh = hero.hs, hero.Rh
        rf = config.r_feature
        hb, hd, P = kit.head_ops(J, ears=False, hair=None, jaw=0.9, age=0.7)
        E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
        hd = list(hd) + [
            ("add", E((0, -1.95, 0.5), (1.4, 0.45, 0.38)), 0.25),  # heavy brow
            ("add", Cone(P((0, -2.2, 0.25)), P((0, -2.95, -0.55)), 0.3 * hs, 0.4 * hs), 0.15),  # large hooked nose
            ("add", Cone(P((0, -2.95, -0.55)), P((0, -2.7, -1.0)), 0.4 * hs, 0.28 * hs), 0.12),
            ("add", Sphere(P((0, -1.9, -2.15)), 0.35 * hs), 0.25)]  # sharp chin
        for sx in (-1, 1):
            hd.append(("sub", Sphere(P((sx * 0.6, -2.3, -0.08)), 0.34 * hs), 0.1))
            hd.append(("sub", E((sx * 0.95, -1.9, -1.05), (0.35, 0.2, 0.4)), 0.25))
            if cover not in ("helm", "hood"):
                root = P((sx * 1.9, 0.25, -0.2))
                tip = root + Rh @ np.array([sx * 1.4, 1.0, 0.35]) * hs
                nr = _n(Rh @ np.array([sx * 0.5, -1.0, 0.2]))
                hd.append(("add", Ellipsoid(lerp(root, tip, 0.42), (0.6 * hs, config.fdm_pick(0.36, 0.5), 1.0 * hs), _basis(tip - root, nr)), 0.12))
                hd.append(("add", Cone(lerp(root, tip, 0.5), tip, rf(0.32), rf(0.2)), 0.1))
        return hb, hd, P

    def head_detail(self, f, hero, P, cover):
        if config.FDM or cover == "helm":
            return
        C, Rh, hs = hero.J["head"], hero.Rh, hero.hs

        def where(X):
            ql = (X - C) @ Rh / hs
            return np.linalg.norm(ql - np.array([0, 0.2, 0.1]), axis=1) < 3.2
        texture(f, where, 0.07, 0.35, hero.seed + 9, band=0.3)  # craggy, stone-like skin


KIT = DeepGnome()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/deep_gnome.py", "race": {"key": "deep_gnome", "name": "Deep Gnome"}}
# ///
