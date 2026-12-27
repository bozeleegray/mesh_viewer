"""Mountain Stone Town (#167): Ore Smelter (`mtn_smelter`, #171).

A stone smelting furnace with a bellows house, 2x2 squares. Two prints:

    works  - gravel yard plate carrying everything fixed: the tapering dry-stone furnace stack
             (east), the dry-stone bellows house (west) with a pair of treadle bellows feeding a
             clay tuyere through the shared gap into the stack, the tap arch with a stone spout
             and runner to an ingot-mould bed in front, and a slag heap in the back corner
    roof   - the bellows house's removable 45-degree slate roof with dry-stone gables and ridge
             stones, dropping in on a locating lip

Frame: front = -Y, x along the front, z up. Everything stays inside the 50.8 mm footprint.
"""
import numpy as np

from detailkit import config, rustmodel
from detailkit.config import fdm_min
from village.vkit import D, U, box, prism, rod


# ------------------------------------------------------------------ bellows house interior
def foot_bellows(x0, x1, yc, z0, rng):
    """One foot bellows along X, nozzle at x1: a fixed bottom board, a top board hinged at the
    nozzle end and raised at the back, the leather between them gathered in pleats, a foot cleat
    on the top board and a tapered iron nozzle."""
    wb = 5.2
    hb = fdm_min(0.9, 1.2)
    bot = box(x0, x1, yc - wb / 2, yc + wb / 2, z0, z0 + hb)
    lift = 4.6                                       # back end of the top board above the bottom one
    top = prism([(x0, z0 + hb + lift), (x1, z0 + hb + 0.4), (x1, z0 + 2 * hb + 0.4), (x0, z0 + 2 * hb + lift)],
                yc - wb / 2, yc + wb / 2, A=np.array([[1, 0, 0], [0, 0, 1], [0, 1, 0]], float))
    # leather: a wedge slightly inset from the boards, with horizontal pleat grooves
    leather = prism([(x0 + 0.8, z0 + hb - 0.05), (x1 - 0.3, z0 + hb - 0.05), (x1 - 0.3, z0 + hb + 0.45),
                     (x0 + 0.8, z0 + hb + lift + 0.05)], yc - wb / 2 + 0.6, yc + wb / 2 - 0.6,
                    A=np.array([[1, 0, 0], [0, 0, 1], [0, 1, 0]], float))
    if not config.FDM:
        pleats = []
        for f in (0.33, 0.66):
            zc = z0 + hb + f * lift
            pleats.append(box(x0 + 0.6, x1 - 4.0, yc - wb / 2, yc + wb / 2, zc - 0.17, zc + 0.17) -
                          box(x0 + 0.6 + 0.5, x1 - 4.0 + 1, yc - wb / 2 + 0.95, yc + wb / 2 - 0.95, zc - 1, zc + 1))
        leather = D(leather, pleats)
    cleat = box(x0 + 1.0, x0 + 2.4, yc - wb / 2 + 0.6, yc + wb / 2 - 0.6, z0 + 2 * hb + lift - 1.0, z0 + 2 * hb + lift + 0.9)
    # r 0.85: the two nozzles sit 1.6 mm apart, so at r 0.8 they touched along a line (#511)
    nozzle = rod((x1 - 0.5, yc, z0 + hb + 0.6), (x1 + 2.4, yc, z0 + hb + 0.6), fdm_min(0.85, 1.0), 16)
    return U([bot, top, leather, cleat, nozzle])


# ------------------------------------------------------------------ builder
def smelter():
    """Ore Smelter (#171), 2x2. See the module docstring."""
    return rustmodel.pieces("mtn_smelter")


smelter.open_view = (("roof",),)

SMELTER = {
    "mtn_smelter": ("Ore Smelter", (2, 2), smelter),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_smelter.py",
#  "items": [
#   {"id": "village:mtn_smelter", "name": "Ore Smelter", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/mtn_smelter.jpg", "function": "smelter",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///
