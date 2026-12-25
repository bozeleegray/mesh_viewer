"""Earth Genasi: born of the Elemental Plane of Earth: sturdy and broad, with skin like weathered stone
(a cracked, pitted texture over the head), a heavy brow, and clusters of quartz crystals growing from the
crown and the shoulders."""
import numpy as np

from detailkit import config
from detailkit.sdf import Ellipsoid

from heroes.core import RaceKit
from heroes.races.elemental import crack_texture, crystal_cluster, head_zone
from heroes.races.human import natural_head

BODY = {"scale": 1.06, "head_scale": 1.12, "bulk": 1.12, "chest_mul": 1.08}
TAGS = {"race": "earth genasi", "creature_type": "humanoid", "features": ["stone skin", "crystals", "elemental", "bald"]}


class EarthGenasi(RaceKit):
    KEY = "earth_genasi"
    NAME = "Earth Genasi"
    BODY = BODY
    FLAGS = ("bald",)
    HEADGEAR = ("circlet", "goggles", "skullcap", "none")
    TAGS = TAGS
    COLOR = (134, 128, 120)

    def head(self, hero, cover):
        hero.flags.add("bald")
        hb, hd, P = natural_head(hero, cover, jaw=1.15, age=0.5, hair_n=0, seed_off=32)
        hd = hd + [("add", Ellipsoid(P((0, -1.95, 0.5)), np.array([1.4, 0.48, 0.4]) * hero.hs, hero.Rh), 0.25)]
        return hb, hd, P

    def head_detail(self, f, hero, P, cover):
        crack_texture(f, hero, head_zone(hero), hero.seed + 5, amp=0.09, cell=0.45)
        if cover in ("none", "circlet", "goggles"):
            crystal_cluster(f, P((0.5, 0.6, 2.0)), hero.Rh @ np.array([0.3, 0.3, 1.0]), s=hero.hs * 0.9, n=4, seed=hero.seed)

    def extras(self, f, hero):
        for sx in (-1, 1):
            q = f.surface_point(hero.J[("sh", sx)] + hero.up_c * 0.2 * hero.s, hero.up_c + hero.side_c * sx * 0.5, t_max=5.0 * hero.s)
            if q is not None:
                crystal_cluster(f, q, hero.up_c + hero.side_c * sx * 0.6, s=hero.s * 0.8, n=3, seed=hero.seed + sx)


KIT = EarthGenasi()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/earth_genasi.py", "race": {"key": "earth_genasi", "name": "Earth Genasi"}}
# ///
