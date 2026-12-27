"""Japan-Inspired Village (#230): Training Hall (#247, `jp_dojo`, 3x2).

A long timber-and-plaster martial training hall on a dressed-stone footing, under a removable tiled
hip-and-gable roof with lifted corners (curved roof kit, village_hip::hip_roof, #136). The front opens
through a wide doorway whose two sliding lattice panels stand slid aside, under a name board; a plank
veranda with a stone step runs along the front. Inside: a polished plank floor, a raised dais across
the back with an edge beam, a small wall shrine shelf, a hanging scroll, a drum on a stand and two
cushions; a rack of practice spears standing on the left wall, a wall rack of wooden practice swords
on three levels on the right wall, and a low bench. Outside: packed-earth yard, a training post
bound with rope and a water barrel. Two pieces: walls (with plate, veranda and interior) and roof.
Original design; not a copy of a specific building."""
from detailkit import rustmodel


def jp_dojo():
    return rustmodel.pieces("jp_dojo")


jp_dojo.open_view = (("roof",),)
jp_dojo.open_el = 66.0                 # #563: steeper, so the props along the walls show

JP_DOJO = {
    "jp_dojo": ("Training Hall", (3, 2), jp_dojo),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_dojo.py",
#  "items": [
#   {"id": "village:jp_dojo", "name": "Training Hall", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/jp_dojo.jpg", "function": "jp_dojo",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
