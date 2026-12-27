"""Mountain Stone Town (#167): Rock-Cut Dwelling (`mtn_cliff_dwelling`, #169).

A two-storey dwelling carved into a cliff face, 2x1 squares. The rock mass is one SDF (stratified,
cracked crag) that is cut at the two storey lines into three stacked prints:

    lower  - ground-floor room behind a dressed, recessed facade: carved door frame, window,
             carved chevron lintel band (the string course), corbels for the balcony
    upper  - upper room with its floor slab and a locating lip; balcony ledge with a stone rail
             in front of the upper door; carved cornice band at the top of the facade
    crown  - the craggy cliff top, with a lip that drops into the upper room

Lifting the crown shows the upper room; lifting the upper storey shows the ground-floor room.
Frame: front = -Y (the facade), x along the facade, z up.
"""
from detailkit import config, rustmodel
from detailkit.config import fdm_min
from village.vkit import U, cyl


# ------------------------------------------------------------------ interior
def barrel(x, y, z, r=2.4, h=7.6):
    b = cyl(x, y, z, r, h, config.seg(40)) + cyl(x, y, z + h * 0.35, r + 0.25, h * 0.3, config.seg(40))
    hoops = [cyl(x, y, zz, r + 0.15, fdm_min(0.6, 1.0), config.seg(40)) for zz in (z + 0.7, z + h - 1.5)]
    return U([b] + hoops)


# ------------------------------------------------------------------ builder
def cliff_dwelling():
    """Rock-Cut Dwelling (#169), 2x1. See the module docstring."""
    return rustmodel.pieces("mtn_cliff_dwelling")


cliff_dwelling.open_view = (("crown",), ("crown", "upper"))

CLIFF = {
    "mtn_cliff_dwelling": ("Rock-Cut Dwelling", (2, 1), cliff_dwelling),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_cliff.py",
#  "items": [
#   {"id": "village:mtn_cliff_dwelling", "name": "Rock-Cut Dwelling", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/mtn_cliff_dwelling.jpg", "function": "cliff_dwelling",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///
