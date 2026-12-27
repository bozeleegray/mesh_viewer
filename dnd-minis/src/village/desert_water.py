"""Desert Oasis Town (#272): Water Cistern (#282, `desert_cistern`, 2x2), built on the shared desert
kit (village/desert_kit.py, #466).

A round mud-brick cistern house on a wind-rippled sand plate. Outside steps climb to a raised pointed
doorway (30 mm clear) at the front; inside, a landing behind the door and a curved flight of steps
along the inner wall lead down to the water, which fills the floor with ripple rings. Two square
ventilation towers (badgirs) stand against the left and right of the drum, with louvred slots near
their tops, a vent slot through the drum wall into the cistern, a 45-degree corbelled cap and
palm-trunk beam ends. The drum carries coursed brick grooves, a plinth band and a ring of beam ends
under the wall top.

The low dome is a separate lid: a flat ring slab that sits on a round locating lip on the wall top
(the groove in its underside has a 45-degree peaked ceiling) and a shallow dome (rise 0.42 of its
radius) on a short drum with a finial and four small vent cowls. The lid is solid and prints flat
on its underside.

Units mm, Z up, front = -Y."""
import numpy as np

from detailkit import config, rustmodel
from detailkit.config import fdm_pick
from village.vkit import box, cyl


def _course_grooves(r, z0, z1, rng, pitch=2.6):
    """Brick course grooves round a drum of radius r with staggered head joints."""
    gw = fdm_pick(0.6, 1.0)
    d = fdm_pick(0.3, 0.4)
    sg = config.seg(128)
    cuts = []
    for k, z in enumerate(np.arange(z0 + pitch, z1 - 1.0, pitch)):
        cuts.append(cyl(0, 0, z, r + 1, gw, sg) - cyl(0, 0, z - 1, r - d, gw + 2, sg))
        n = 0 if config.FDM else 26     # FDM: course lines only (head joints leave sub-1 mm corners)
        off = rng.uniform(0, 360.0 / max(n, 1))
        for j in range(n):
            if rng.uniform() < 0.25:
                continue
            a = off + 360.0 * (j + 0.5 * (k % 2)) / n
            cuts.append(box(r - d, r + 1, -gw / 2, gw / 2, z - pitch + gw, z).rotate((0, 0, a)))
    return cuts


def desert_cistern():
    return rustmodel.pieces("desert_cistern")


DESERT_WATER = {
    "desert_cistern": ("Water Cistern", (2, 2), desert_cistern),
}

desert_cistern.open_view = (("dome",),)
desert_cistern.open_el = 78.0


# /// mesh_viewer
# {"path": "dnd-minis/src/village/desert_water.py",
#  "items": [
#   {"id": "village:desert_cistern", "name": "Water Cistern", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/desert_cistern.jpg", "function": "desert_cistern",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}}
#  ]}
# ///
