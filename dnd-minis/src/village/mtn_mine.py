"""Mountain Stone Town (#167): Mine Entrance (`mtn_mine_entrance`, #170).

A timber-propped adit driven into a rock face, 2x2 squares. Two prints:

    mine  - gravel yard plate and the craggy rock face across the back half (one SDF, with the
            spoil heap at the front-right corner); the adit cut into the rock with three timber
            sets (posts, caps and lagging boards) and a carved rune lintel stone over the mouth;
            a track of sleepers and flat-bottomed rails from the back of the adit to the front
            edge; a small winding headframe over a timber-collared shaft at the front-left, with
            a sheave wheel, rope, hanging kibble bucket and a hand windlass; a pick and an ore
            pile by the mouth
    cart  - a loose mine cart (tapered tub with iron bands, ore load, flanged wheels) that sits on
            the rails and can be pushed in and out of the adit

Frame: front = -Y, x across the face, z up. The rock face stands at about y = 0.
"""
from detailkit import rustmodel


# ------------------------------------------------------------------ builder
def mine_entrance():
    """Mine Entrance (#170), 2x2. See the module docstring."""
    return rustmodel.pieces("mtn_mine_entrance")


MINE = {
    "mtn_mine_entrance": ("Mine Entrance", (2, 2), mine_entrance),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_mine.py",
#  "items": [
#   {"id": "village:mtn_mine_entrance", "name": "Mine Entrance", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/mtn_mine_entrance.jpg", "function": "mine_entrance",
#    "tags": {
#     "environment": ["caves", "mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///
