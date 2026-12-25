"""Triton: guardians of the ocean depths: human proportions; finned ears (a fan of spines webbed between),
a low fin crest running from the brow back over the skull, gill slits on the neck, small fins on the
forearms, webbed hands; hair swept back in wet locks."""
import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid
from detailed.arms import Plate
from detailed.biped import lerp
from detailed.canine import _n

from heroes.races.human import natural_head
from heroes.races.sea_elf import SeaElf, fin_ear

BODY = {"scale": 1.03, "head_scale": 1.12, "bulk": 1.0}
TAGS = {"race": "triton", "creature_type": "humanoid", "features": ["finned ears", "fin crest", "gills", "webbed hands"]}


class Triton(SeaElf):
    KEY = "triton"
    NAME = "Triton"
    BODY = BODY
    TAGS = TAGS
    COLOR = (124, 138, 140)

    def head(self, hero, cover):
        hb, hd, P = natural_head(hero, cover, jaw=1.0, age=0.1, hair_n=30, hair_len=(2.0, 2.8), seed_off=29, ears=False)
        if cover not in ("helm", "hood"):
            for sx in (-1, 1):
                hd += fin_ear(hero, P, sx)
        return hb, hd, P

    def head_detail(self, f, hero, P, cover):
        if cover not in ("none", "circlet", "goggles"):
            return
        hs, Rh = hero.hs, hero.Rh
        t = config.fdm_pick(0.6, 0.9)
        base = [P((0, -1.4 + 2.8 * u, 2.05 + 0.25 * np.sin(np.pi * u))) for u in np.linspace(0, 1, 6)]
        for a, b in zip(base[:-1], base[1:]):  # low fin crest over the skull
            up = _n(lerp(a, b, 0.5) - P((0, 0.2, 0.2)))
            Lg = float(np.linalg.norm(b - a))
            f.add(Plate(lerp(a, b, 0.5), _n(b - a), up, [(-Lg / 2 - 0.1, -0.3), (Lg / 2 + 0.1, -0.3), (Lg / 2, 0.55 * hs), (-Lg / 2, 0.35 * hs)], t, rr=0.12), k=0.08)

    def extras(self, f, hero):
        super().extras(f, hero)
        J, s = hero.J, hero.s
        t = config.fdm_pick(0.6, 0.9)
        for sx in (-1, 1):  # small fins on the outside of the forearms
            el, wr = J[("elbow", sx)], J[("wrist", sx)]
            ax = _n(wr - el)
            out = _n(np.cross(ax, (0, 0, 1.0)) * (-sx))
            q = f.surface_point(lerp(el, wr, 0.4), out, t_max=3.0 * s)
            if q is not None:
                f.add(Plate(q, ax, out, [(-0.9 * s, -0.2), (0.6 * s, -0.2), (0.0, 0.75 * s)], t, rr=0.12), k=0.06)


KIT = Triton()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/triton.py", "race": {"key": "triton", "name": "Triton"}}
# ///
