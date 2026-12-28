"""Rustic Town Stable (#156, `rustic_stable`, 3x2).

A clapboard stable block on a fieldstone plinth, standing on a packed-earth yard pad. Three
stalls open off the long front wall, each through a split (stable) door: the lower leaves are shut
with a half-door shelf on top; the left stall's upper leaf is shut too, while the middle and right
stalls' upper leaves are swung open square to the wall. Above the middle door a hayloft door stands
open with hay heaped on its sill and wisps hanging over it. In the yard: a hitching rail on the east
end with a tie ring, and a plank water trough with a bucket by the front corner. Inside: plank stall
partitions with posts, a hay rack and manger in each stall, cobbled floor with straw bedding, and
corbels that carry the hayloft. Three pieces: walls, hayloft floor (bales and a hay heap) and a
removable 50-degree thatched roof.
"""
from detailkit import rustmodel


def stable():
    return rustmodel.pieces("rustic_stable")


STABLE = {"rustic_stable": ("Stable", (3, 2), stable)}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/stable.py",
#  "items": [
#   {"id": "village:rustic_stable", "name": "Stable", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/rustic_stable.jpg", "function": "stable",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///
