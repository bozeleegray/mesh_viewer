"""Reborn: the dead brought back to life, stitched together: a gaunt, sunken face (hollow cheeks and eyes,
a thin mouth), lank thin hair, and stitched seams with raised cross-stitches across the face, round the
neck and on the bare forearms."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Ellipsoid, Sphere
from detailed.canine import _n

from heroes.core import RaceKit
from heroes.races.human import natural_head
from heroes.races.variants import head_line, stitch_seam, surface_line

BODY = {"scale": 1.03, "head_scale": 1.12, "bulk": 0.9, "chest_mul": 0.92}
TAGS = {"race": "reborn", "creature_type": "humanoid", "features": ["stitches", "gaunt"]}


class Reborn(RaceKit):
    KEY = "reborn"
    NAME = "Reborn"
    BODY = BODY
    TAGS = TAGS
    COLOR = (132, 134, 130)

    def head(self, hero, cover):
        hb, hd, P = natural_head(hero, cover, jaw=0.95, age=1.0, hair_n=26, hair_len=(1.6, 2.6), seed_off=20)
        hs, Rh = hero.hs, hero.Rh
        E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
        for sx in (-1, 1):
            hd.append(("sub", E((sx * 0.95, -1.95, -1.0), (0.4, 0.24, 0.45)), 0.25))
            hd.append(("sub", Sphere(P((sx * 0.62, -2.25, -0.05)), 0.36 * hs), 0.12))
        return hb, hd, P

    def head_detail(self, f, hero, P, cover):
        if cover == "helm":
            return
        # a seam from the left temple across the brow and down the right cheek
        locs = [(1.5, -1.4, 0.9), (0.8, -2.0, 0.9), (0.0, -2.2, 0.7), (-0.6, -2.15, 0.2), (-1.0, -1.9, -0.6), (-1.1, -1.6, -1.4)]
        stitch_seam(f, head_line(f, hero, P, locs), s=hero.hs)

    def extras(self, f, hero):
        J, s = hero.J, hero.s
        if hero.cover not in ("helm",):  # round the neck
            c = J["neck"] + hero.up_c * 0.2 * s
            dirs = [_n(hero.Rc @ np.array([math.sin(a), -math.cos(a), 0.0])) for a in np.linspace(-1.4, 1.4, 9)]
            stitch_seam(f, surface_line(f, c, dirs, 3.0 * s), s=s)
        if hero.cls.KEY in ("barbarian", "monk", "druid", "artificer"):
            for sx in (-1, 1):  # round the bare forearm
                el, wr = J[("elbow", sx)], J[("wrist", sx)]
                c = 0.5 * (el + wr)
                ax = _n(wr - el)
                u = _n(np.cross(ax, (0, 0, 1.0)))
                v = np.cross(ax, u)
                dirs = [u * math.cos(a) + v * math.sin(a) for a in np.linspace(0, 2 * math.pi, 13)]
                stitch_seam(f, surface_line(f, c, dirs, 2.0 * s), s=s)


KIT = Reborn()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/reborn.py", "race": {"key": "reborn", "name": "Reborn"}}
# ///
