"""Mountain Stone Town (#167): Gem Cutter's Shop (#185), key `mtn_gemcutter`.

A small dry-stone workshop on a 2x2 footprint with its ridge along X and its long face to the front:
barred windows, an iron-bound plank door standing open against the front wall under a runed
lintel, and a flagged apron in front. Inside, an L-shaped stone counter with a treadle-less
lapidary wheel in a water trough, a tray of gems, scales, a strongbox, a stool and a jar shelf. Detail pass:
a hanging gem sign, ore crates, a split geode and a tool rail.
Two prints: `walls` (apron, walls, door, interior) and `roof` (removable stone-slab gable roof).

Builders return {piece_name: Manifold} in assembled position (vkit conventions: mm, Z up, front -Y).
"""
from detailkit import rustmodel


# ------------------------------------------------------------------ builder
def gemcutter():
    """Gem Cutter's Shop (#185), 2x2: dry-stone shop with barred windows, an iron-bound plank door
    open against the front wall under a runed lintel, an L-shaped stone counter with a lapidary
    wheel in a water trough, gems, scales, strongbox, stool and jar shelf; flagged apron; removable
    stone-slab roof."""
    return rustmodel.pieces("mtn_gemcutter")
gemcutter.open_view = (("roof",),)

MTN_GEMCUTTER = {
    "mtn_gemcutter": ("Gem Cutter's Shop", (2, 2), gemcutter),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_gemcutter.py",
#  "items": [
#   {"id": "village:mtn_gemcutter", "name": "Gem Cutter's Shop", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/mtn_gemcutter.jpg", "function": "gemcutter",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///
