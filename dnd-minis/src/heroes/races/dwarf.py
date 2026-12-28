"""Dwarf: stout and broad (23 mm to the crown): short legs and arms, a long torso, wide shoulders, a deep
chest and a big head. The naturalistic head given dwarven features (a broad fleshy nose, a heavy brow,
deep-set eyes, broad cheeks, bushy strand-drawn brows and a line of concentration); a full beard over the
cheeks and jaw with a parted, drooping moustache and strand grooves, flowing down the chest into two
ring-bound three-strand plaits (casters and musicians, whose hands work in front of the chest, wear it
shorter and forked); short strand-clump hair when the head is bare."""
import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid
from detailed.biped import lerp
from detailed.canine import _n
from detailed.dwarf import belt_top
from detailed.dwarf_cleric import beard_and_plaits, face_features
from detailed.goblin import texture

from heroes.core import RaceKit
from heroes.races.variants import natural_head

BODY = {"scale": 1.0, "head_scale": 1.16, "torso_mul": 0.84, "leg_mul": 0.58, "arm_mul": 0.8, "span_mul": 1.22,
        "bulk": 1.12, "chest_mul": 1.08, "belly": 0.3, "hand_mul": 1.05}
TAGS = {"race": "dwarf", "creature_type": "humanoid", "features": ["beard", "braids", "stout"]}
SHORT_BEARD = ("bard", "artificer", "sorcerer", "warlock", "monk")


def short_beard(f, hero, P, seed):
    """Shorter forked beard: the mass over the cheeks and jaw, a parted moustache, a forked point under
    the chin, strand grooves and a combed texture."""
    hs, Rh = hero.hs, hero.Rh
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
    f.add(E((0, -1.55, -1.95), (1.75, 0.98, 1.05)), k=0.4)
    f.add(E((0, -1.75, -2.75), (1.35, 0.85, 1.0)), k=0.4)
    for sx in (-1, 1):
        f.add(E((sx * 1.32, -1.05, -1.35), (0.56, 0.82, 1.08)), k=0.35)
        f.add(E((sx * 1.62, -0.2, -0.6), (0.36, 0.56, 0.86)), k=0.3)
        f.add(E((sx * 0.45, -1.85, -3.4), (0.5, 0.55, 0.7)), k=0.3)  # forked point
        a0, a1, a2 = P((sx * 0.08, -2.64, -1.2)), P((sx * 0.78, -2.5, -1.45)), P((sx * 1.05, -2.32, -2.25))
        f.add(Cone(a0, a1, 0.31 * hs, 0.27 * hs), k=0.1)
        f.add(Cone(a1, a2, 0.27 * hs, rf(0.15 * hs)), k=0.08)
    if config.FDM:
        return
    f.sub(Cone(P((0, -2.6, -3.0)), P((0, -2.3, -3.9)), 0.07 * hs), k=0.04)
    for x in np.linspace(-1.6, 1.6, 15):
        pts = []
        for z in np.linspace(-1.5, -3.8, 8):
            q = f.surface_point(P((x * (1 - 0.3 * (-1.5 - z) / 2.3), -0.6, z)), Rh @ _n(np.array([x * 0.35, -1.0, 0])), t_max=5.0 * hs)
            if q is not None:
                pts.append(q)
        for a_, b_ in zip(pts[:-1], pts[1:]):
            if np.linalg.norm(b_ - a_) < 0.9:
                f.sub(Cone(a_, b_, 0.06), k=0.03)
    C = hero.J["head"]

    def where(X):
        ql = (X - C) @ Rh / hs
        return (ql[:, 1] < -0.3) & (ql[:, 2] < -1.7) & (ql[:, 2] > -4.0) & (np.abs(ql[:, 0]) < 1.9)
    texture(f, where, 0.05, 0.12, seed + 6, stretch=(1.4, 1.4, 0.4), band=0.25)


class Dwarf(RaceKit):
    KEY = "dwarf"
    NAME = "Dwarf"
    BODY = BODY
    TAGS = TAGS
    COLOR = (140, 130, 120)
    BALD = False

    def head(self, hero, cover):
        if self.BALD:
            hero.flags.add("bald")
        return natural_head(hero, cover, jaw=1.15, age=0.8, hair_n=50, hair_len=(1.0, 1.6), seed_off=11)

    def head_detail(self, f, hero, P, cover):
        J = dict(hero.J)
        face_features(f, J, P)
        if cover == "helm":  # the coif covers the jaw: only the moustache and the beard below the chin
            pass
        if hero.cls.KEY in SHORT_BEARD:
            short_beard(f, hero, P, hero.seed)
        else:
            z_end = belt_top(J, config.fdm_min(1.15, 1.5)) + 0.15
            beard_and_plaits(f, J, P, z_end, 2.25 * hero.s, hero.seed)


KIT = Dwarf()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/dwarf.py", "race": {"key": "dwarf", "name": "Dwarf"}}
# ///
