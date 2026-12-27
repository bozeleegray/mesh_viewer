"""Desert Oasis Town (#272): Ruined Desert Temple (`desert_ruined_temple`, #291).

A partly buried temple ruin, 2x2 squares (50.8 x 50.8 mm), one print (solid scenery):

    ruin - wind-rippled sand plate. A sandstone platform (two front steps) carries the stumps of a
           columned hall: eight drum-jointed columns in two rows, some standing to their capitals with
           an architrave block still spanning one pair, the rest broken off at jagged, sloping
           fractures. At the back, a battered sandstone wall with a doorway under a cracked lintel,
           its broken top stepping down toward the left; either side of the door a recessed panel
           with an original carved relief (a sun disc borne on spread wings; a serpent coiled
           under a crescent) and a zig-zag frieze above. An obelisk with a pyramidion stands
           slightly askew on its plinth at the front right, carved down each face with a column of
           original signs (discs and triangles only in FDM). A toppled column lies in drums in the sand at the front left. Sand drifts
           bank against the wall and pour over the platform, burying column bases and the steps.

Frame: front = -Y, z up; everything inside 50.8 x 50.8 mm.
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config, rustmodel
from village.vkit import box


def halfspace_cut(p, n, size=80.0):
    """Big box covering the half-space above the plane through p with normal n."""
    n = np.asarray(n, float) / np.linalg.norm(n)
    ax = math.degrees(math.atan2(math.hypot(n[0], n[1]), n[2]))
    az = math.degrees(math.atan2(n[1], n[0]))
    b = box(-size, size, -size, size, 0, 2 * size).rotate((0, ax, 0)).rotate((0, 0, az))
    return b.translate(tuple(p))


def pits_spalls(pts_pits, pts_spalls, rng, rs=1.0):
    """Weathering cutters (#610): small pits and larger spalls knocked off arrises, as spheres centred
    on the given surface points. Resin only: in FDM both leave rims below two extrusion lines."""
    out = []
    if not config.FDM:
        for p in pts_pits:
            out.append(Manifold.sphere(rng.uniform(0.3, 0.5), 8).translate(tuple(p)))
    for p in (() if config.FDM else pts_spalls):          # FDM: no spalls (their rims measured thin)
        r = rng.uniform(1.0, 1.6) * rs
        out.append(Manifold.sphere(1.0, 10).scale((r, r * rng.uniform(0.7, 1.0), r * rng.uniform(0.6, 0.9))).translate(tuple(p)))
    return out


def ruin():
    return rustmodel.pieces("desert_ruined_temple")


ruin.open_view = ()

DESERT_RUIN = {
    "desert_ruined_temple": ("Ruined Desert Temple", (2, 2), ruin),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/desert_ruin.py",
#  "items": [
#   {"id": "village:desert_ruined_temple", "name": "Ruined Desert Temple", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/desert_ruined_temple.jpg", "function": "ruin",
#    "tags": {
#     "environment": ["desert", "ruins", "temple"],
#     "set": ["desert"]}}
#  ]}
# ///
