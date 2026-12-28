"""Japan-Inspired Village (#230): Thatched Farmhouse (#231, `jp_farmhouse`, 3x2).

Large farmhouse under a very steep, thick thatched hip-and-gable roof built with the curved roof kit
(village_hip::hip_roof, #136). Timber post-and-beam walls with plaster panels on a stone footing, latticed
windows and a sliding plank door. Inside, an earth-floor work area (stone cooking stove, water jar) and
a raised wooden floor with a sunken hearth (kettle on a trivet over the ash). A raised plank veranda runs
along the front. Two pieces: walls (with base, interior and veranda) and the removable roof; latticed
smoke vents are set in both gable triangles. Original design; not a copy of a specific building."""
from detailkit import rustmodel
from detailkit.config import fdm_pick
from village.vkit import U, cyl


def jp_farmhouse():
    return rustmodel.pieces("jp_farmhouse")


jp_farmhouse.open_view = (("roof",),)

JP_FARMHOUSE = {
    "jp_farmhouse": ("Thatched Farmhouse", (3, 2), jp_farmhouse),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_farmhouse.py",
#  "items": [
#   {"id": "village:jp_farmhouse", "name": "Thatched Farmhouse", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "jp_farmhouse",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
