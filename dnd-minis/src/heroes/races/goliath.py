"""Goliath: giant-kin, tall and massive (36 mm to the crown, broad shoulders, heavy limbs). A bald head with
a jutting brow ridge, a strong square jaw and a broad flat nose; the skin marked with lithoderms: raised,
stone-like plates in irregular patches over the crown, the brow, the shoulders and the forearms, each with
a sunken rim."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Ellipsoid, Sphere
from detailed.canine import _n
from detailed.goblin import texture

from heroes.core import RaceKit
from heroes.races.human import natural_head

BODY = {"scale": 1.17, "head_scale": 1.06, "bulk": 1.16, "chest_mul": 1.1, "span_mul": 1.06, "hand_mul": 1.08}
TAGS = {"race": "goliath", "creature_type": "humanoid", "features": ["bald", "lithoderms", "tall", "muscular"]}


def lithoderm_patches(f, hero, centres, seed, n=7, r=(0.35, 0.7)):
    """Raised plates on the surface near the given points, each a flattened ellipsoid with a sunken rim."""
    rng = np.random.default_rng(seed)
    from detailed.biped import grad
    for c, spread in centres:
        for _ in range(n):
            o = np.asarray(c, float) + rng.normal(0, spread, 3)
            d = _n(o - np.asarray(c, float)) if np.linalg.norm(o - c) > 1e-3 else np.array([0, 0, 1.0])
            q = f.surface_point(np.asarray(c, float), d, t_max=4.0 * hero.s)
            if q is None:
                continue
            nq = grad(f, q)
            rr = rng.uniform(*r) * hero.s
            from heroes.core import frame_on
            M = frame_on(nq, (0, 0, 1.0))
            ang = rng.uniform(0, math.pi)
            Mr = M @ np.array([[math.cos(ang), -math.sin(ang), 0], [math.sin(ang), math.cos(ang), 0], [0, 0, 1]])
            f.add(Ellipsoid(q + nq * 0.02, np.array([rr, rr * rng.uniform(0.55, 0.9), config.fdm_pick(0.12, 0.25)]), Mr), k=0.04)
            if not config.FDM:
                from detailed.folk import Torus
                f.sub(Torus(q + nq * 0.03, nq, rr * 0.95, 0.06), k=0.02)


class Goliath(RaceKit):
    KEY = "goliath"
    NAME = "Goliath"
    BODY = BODY
    FLAGS = ("bald",)
    TAGS = TAGS
    COLOR = (130, 128, 124)

    def head(self, hero, cover):
        hero.flags.add("bald")
        hb, hd, P = natural_head(hero, cover, jaw=1.25, age=0.3, hair_n=0, seed_off=13)
        hs, Rh = hero.hs, hero.Rh
        E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
        hd = hd + [("add", E((0, -1.95, 0.5), (1.45, 0.5, 0.42)), 0.25),  # jutting brow ridge
                   ("add", E((0, -1.3, -1.7), (1.75, 1.2, 0.95)), 0.4),  # square jaw
                   ("add", Sphere(P((0, -2.6, -0.75)), 0.36 * hs), 0.12)]  # broad flat nose
        return hb, hd, P

    def head_detail(self, f, hero, P, cover):
        if cover in ("helm",):
            return
        lithoderm_patches(f, hero, [(P((0.6, 0.0, 1.0)), 0.9 * hero.hs), (P((-0.9, -1.0, 0.6)), 0.5 * hero.hs)], hero.seed + 21, n=6,
                          r=(0.3, 0.55))

    def extras(self, f, hero):
        J = hero.J
        pts = []
        for sx in (-1, 1):
            if hero.cls.KEY in ("barbarian", "monk", "druid", "artificer"):  # bare forearms
                pts.append((0.5 * (J[("elbow", sx)] + J[("wrist", sx)]), 0.8 * hero.s))
        if hero.cls.KEY in ("barbarian",):
            pts += [(J[("sh", sx)], 0.9 * hero.s) for sx in (-1, 1)]
        if pts:
            lithoderm_patches(f, hero, pts, hero.seed + 22, n=5)


KIT = Goliath()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/goliath.py", "race": {"key": "goliath", "name": "Goliath"}}
# ///
