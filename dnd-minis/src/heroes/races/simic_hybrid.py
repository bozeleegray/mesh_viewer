"""Simic Hybrid: humans altered with animal traits by the Simic Combine: a ridged carapace grown over the
shoulders and the back of the skull, a fin crest from the brow over the crown, gill slits on the neck and
thin manta-like gliding flaps along the forearms."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid
from detailed.arms import Plate
from detailed.biped import grad, lerp
from detailed.canine import _basis, _n
from detailed.folk import Torus

from heroes.races.human import natural_head
from heroes.races.sea_elf import SeaElf

BODY = {"scale": 1.04, "head_scale": 1.12, "bulk": 1.0}
TAGS = {"race": "simic hybrid", "creature_type": "humanoid", "features": ["carapace", "fin crest", "gills", "gliding flaps"]}


class SimicHybrid(SeaElf):
    KEY = "simic_hybrid"
    NAME = "Simic Hybrid"
    BODY = BODY
    HEADGEAR = ("circlet", "goggles", "none")
    TAGS = TAGS
    COLOR = (128, 136, 132)

    def head(self, hero, cover):
        hero.flags.add("bald")
        return natural_head(hero, cover, jaw=1.0, age=0.2, hair_n=0, seed_off=38)

    def head_detail(self, f, hero, P, cover):
        hs, Rh = hero.hs, hero.Rh
        t = config.fdm_pick(0.6, 0.9)
        f.add(Ellipsoid(P((0, 0.9, 0.5)), np.array([1.95, 1.6, 2.0]) * hs, Rh), k=0.3)  # carapace over the back of the skull
        if not config.FDM:
            for a in np.linspace(-1.2, 1.2, 5):
                f.sub(Torus(P((0, 0.9, 0.5)), _n(Rh @ np.array([math.sin(a), 0.4, math.cos(a)])), 1.85 * hs, 0.07), k=0.02)
        base = [P((0, -1.4 + 2.8 * u, 2.1 + 0.2 * np.sin(np.pi * u))) for u in np.linspace(0, 1, 6)]
        for a, b in zip(base[:-1], base[1:]):
            up = _n(lerp(a, b, 0.5) - P((0, 0.2, 0.2)))
            Lg = float(np.linalg.norm(b - a))
            f.add(Plate(lerp(a, b, 0.5), _n(b - a), up, [(-Lg / 2 - 0.1, -0.3), (Lg / 2 + 0.1, -0.3), (Lg / 2, 0.6 * hs), (-Lg / 2, 0.4 * hs)], t, rr=0.12), k=0.08)

    def extras(self, f, hero):
        super().extras(f, hero)
        J, s = hero.J, hero.s
        t = config.fdm_pick(0.68, 1.0)
        for sx in (-1, 1):
            sh = J[("sh", sx)]
            out = _n(hero.side_c * sx + hero.up_c * 0.6)
            f.add(Ellipsoid(sh + out * 0.6 * s, np.array([1.9, 1.7, 0.9]) * s * hero.body["bulk"], _basis(out, hero.fwd_c)), k=0.3)  # shoulder carapace
            el, wr = J[("elbow", sx)], J[("wrist", sx)]
            ax = _n(wr - el)
            down = _n(np.array([0, 0, -1.0]) - ax * ax[2])
            q = f.surface_point(lerp(el, wr, 0.5), down, t_max=3.0 * s)
            if q is not None:  # gliding flap along the forearm
                f.add(Plate(q, ax, down, [(-1.6 * s, -0.2), (1.4 * s, -0.2), (0.9 * s, 0.9 * s), (-1.2 * s, 0.7 * s)], t, rr=0.15), k=0.08)


KIT = SimicHybrid()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/simic_hybrid.py", "race": {"key": "simic_hybrid", "name": "Simic Hybrid"}}
# ///
