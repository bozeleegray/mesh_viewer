"""Japan-Inspired Village (#230): Road Checkpoint (#250, `jp_checkpoint`, 3x1).

A guarded road barrier: a roofed timber gate with a barrier pole across the road, a small guard hut
with a tiled hip-and-gable roof, a timber fence running off from the gate, a spear rack on the hut
wall and a notice board; two loose modular fence segments. Three raccoon dogs on each other's shoulders under
one cloak show the guard a leaf as their pass; he scratches his head, and behind his back the smallest one
creeps under the barrier with the luggage. Pieces: walls (base, gate, fixed fence,
hut walls, spear rack, notice board), roof (hut roof), fence_a, fence_b. Original design; not a copy
of a specific building."""
from detailkit import rustmodel


def jp_checkpoint():
    return rustmodel.pieces("jp_checkpoint")


jp_checkpoint.open_view = (("roof",),)

JP_CHECKPOINT = {
    "jp_checkpoint": ("Road Checkpoint", (3, 1), jp_checkpoint),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_checkpoint.py",
#  "items": [
#   {"id": "village:jp_checkpoint", "name": "Road Checkpoint", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "jp_checkpoint",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
