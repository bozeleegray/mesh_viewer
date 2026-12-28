"""Rustic Town Healer's Cottage (#159, set #146). A half-timber herbalist's cottage on a fieldstone plinth under
a removable thatched gable roof. A three-sided stone-based bay window stands on the ground beside the door
with bottles on two shelves behind its glazing; herbs dry in bundles from poles under the front and end
eaves; raised herb beds with stepping stones line the front path. Inside: a worktable with mortar, bottles
and an open book, a cot and a hearth with a cauldron. Detail pass (#1755): a drawer chest with jars, a drying pole
with herb bundles, a back-wall shelf, a stool and washstand, a rug, an herb basket and billets inside, and a water
butt and a bee skep in the east yard. Builder returns {piece_name: Manifold} in assembled
position and is registered in buildings.BUILDINGS."""
from detailkit import rustmodel


def healer():
    """Healer's cottage, 2x2. Half-timber walls on a fieldstone plinth with a front door, shuttered side
    windows and a stone-based three-sided bay window (bottles on two shelves) at the front; herb bundles dry on
    poles under the front and west eaves; raised herb beds, stepping stones and a path in front; worktable,
    cot and hearth with cauldron inside. Two pieces: cottage and a removable thatched roof."""
    return rustmodel.pieces("rustic_apothecary")


healer.open_view = (("roof",),)
healer.open_el = 75.0   # walls hide the floor from the default 55-degree interior camera


HEALER = {
    "rustic_apothecary": ("Healer's Cottage", (2, 2), healer),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/healer.py",
#  "items": [
#   {"id": "village:rustic_apothecary", "name": "Healer's Cottage", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/rustic_apothecary.jpg", "function": "healer",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///
