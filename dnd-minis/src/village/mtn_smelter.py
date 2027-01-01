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

from detailkit import rustmodel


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
#   {"id": "village:mtn_smelter", "name": "Ore Smelter", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "smelter",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///
