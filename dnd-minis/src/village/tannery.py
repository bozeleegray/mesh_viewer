"""Rustic Town Tannery (#155, set #146). A tanning yard on a packed-earth slab with a row of four sunken,
plank-rimmed tanning vats along the front, hide drying frames with stretched, laced hides and a hide over a
drying pole in the middle, and a lean-to work shed at the back with a scraping (fleshing) beam, a stack of
oak bark for the tan liquor and a lime barrel. Builder returns {piece_name: Manifold} in assembled position
and is registered in buildings.BUILDINGS."""
from detailkit import rustmodel


def tannery():
    """Tanning yard with a work shed. Packed-earth slab (scuffs, pebbles) with a cobbled floor under the
    shed. Along the front a row of four plank-rimmed tanning pits is sunk 3 mm into the slab, the liquor at
    slightly different levels; a hide lies half-sunk in the second pit and a hooked plunging pole leans in
    the third. The yard holds two hide stretching frames (posts, pegged rails, a laced hide in each) and a
    drying pole on forked posts with a hide hung over it. At the back a lean-to shed on posts with knee
    braces, its back wall boards on a fieldstone plinth, shelters a fleshing beam with a hide and a
    two-handled fleshing knife, a stack of curled oak bark, a lime barrel and a pallet of finished leathers.
    Two pieces: yard and roof (the removable 45-degree shingle lean-to)."""
    return rustmodel.pieces("rustic_tannery")


TANNERY = {
    "rustic_tannery": ("Tannery", (2, 3), tannery),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/tannery.py",
#  "items": [
#   {"id": "village:rustic_tannery", "name": "Tannery", "kind": "building", "grid_w": 2, "grid_h": 3, "preview": "dnd-minis/previews/village/rustic_tannery.jpg", "function": "tannery",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///
