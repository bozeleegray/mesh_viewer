"""Mountain Stone Town Terrace Farm Storehouse (#180, set #167, `mtn_terrace_store`, 2x2).
Builder returns {piece_name: Manifold} in assembled position and is registered in buildings.BUILDINGS.

Three farm terraces climb from front to back behind two dry-stone retaining walls (6 mm each).
The store hut stands on the top terrace; stone stairs connect the terraces, one rising to the hut
door. Planted rows: turnips on the bottom terrace, barley on the middle, cabbages on the top.
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config, rustmodel
from detailkit.config import fdm_min, fdm_pick
from village.vkit import D, U, cyl


# ------------------------------------------------------------------ props
def sack(x, y, z, rng, sx=4.6, sy=3.8, h=6.5):
    """Grain sack: a soft rounded body, a gathered neck with a tie and a tuft."""
    body = Manifold.batch_hull([
        Manifold.sphere(1.0, config.seg(20)).scale((sx / 2, sy / 2, 1.4)).translate((x, y, z + 1.3)),
        Manifold.sphere(1.0, config.seg(20)).scale((sx / 2 * 0.85, sy / 2 * 0.85, 1.2)).translate((x, y, z + h - 2.4))])
    neck = cyl(x, y, z + h - 1.6, 1.0, 1.4, 16, r2=0.8)
    tie = cyl(x, y, z + h - 1.2, 1.25, fdm_min(0.6, 1.0), 16)
    tuft = Manifold.sphere(1.0, 16).scale((1.3, 1.1, 0.8)).translate((x, y, z + h))
    return U([body, neck, tie, tuft])


def basket(x, y, z, rng, r=2.8, h=3.2, fill=None):
    """Woven basket: tapered tub with weave grooves and a rim band, optionally heaped with produce."""
    seg = config.seg(40)
    wall = fdm_pick(0.9, 1.4)           # stays above the minimum feature under the weave grooves
    tub = D(cyl(x, y, z, r * 0.82, h, seg, r2=r), [cyl(x, y, z + wall, r * 0.82 - wall, h + 1, seg, r2=r - wall)])
    gw = fdm_pick(0.3, 0.5)
    grooves = [cyl(x, y, zz, r + 1, gw, seg) - cyl(x, y, zz - 1, r * 0.82 + (r - r * 0.82) * (zz - z) / h - 0.25, 3, seg)
               for zz in np.arange(z + 0.9, z + h - 0.6, fdm_pick(0.9, 1.6))]
    tub = D(tub, grooves)
    rh = fdm_pick(0.8, 1.3)
    rim = D(cyl(x, y, z + h - rh + 0.2, r + 0.25, rh, seg), [cyl(x, y, z + h - 2, r - wall, 4, seg)])
    parts = [tub, rim]
    if fill:
        parts.append(cyl(x, y, z + wall - 0.1, r * 0.82 - wall + 0.2, h - wall - 0.4, seg, r2=r - wall + 0.2))
        for k in range(3):
            a = math.radians(120 * k + 30)
            parts.append(fill(x + math.cos(a) * r * 0.42, y + math.sin(a) * r * 0.42, z + h - 1.8, rng))
    return U(parts)


# ------------------------------------------------------------------ builder
def terrace_store():
    """Terrace Farm Storehouse: three terraces behind two dry-stone retaining walls (coped, with
    stone stairs between them), planted rows on every level, and a dry-stone store hut on the top
    terrace with a removable 45-degree stone-slab roof. Two pieces: terraces (with the hut walls)
    and roof."""
    return rustmodel.pieces("mtn_terrace_store")


terrace_store.open_view = (("roof",),)

MTN_TERRACE = {
    "mtn_terrace_store": ("Terrace Farm Storehouse", (2, 2), terrace_store),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_terrace.py",
#  "items": [
#   {"id": "village:mtn_terrace_store", "name": "Terrace Farm Storehouse", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/mtn_terrace_store.jpg", "function": "terrace_store",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///
