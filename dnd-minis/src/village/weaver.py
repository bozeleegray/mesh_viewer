"""Rustic Town Weaver's Cottage (#160, set #146). A half-timber cottage on a fieldstone plinth with a wide
mullioned workshop window in the front wall through which a floor loom (warp, heddle, reed, treadles, cloth
beam) can be seen, a rack of cloth bolts on the west wall and a worktable of wool skeins and shears at the
back. Outside by the door: stacked wool bales on the packed-earth yard and a spinning wheel with its stool.
Detail pass: a yarn swift and a peg rail of hanging hanks inside, two dye tubs and a drying line with cloth and
hanks on the yard. Two pieces: cottage and a removable shingle gable roof. Builder returns {piece_name: Manifold} in assembled
position and is registered in buildings.BUILDINGS."""
from detailkit import rustmodel


def weaver():
    """Weaver's cottage, 2x2. Half-timber walls on a fieldstone plinth, a door in the front wall right of a
    wide mullioned workshop window (stone sill with drip chamfer, timber lintel, transom) that shows a floor
    loom behind it; a cloth-bolt rack on the west wall and a worktable at the back. Outside by the door: three
    wool bales and a spinning wheel with stool. Two pieces: cottage and a removable 50-degree shingle roof."""
    return rustmodel.pieces("rustic_weaver")


weaver.open_view = (("roof",),)
weaver.open_el = 75.0   # walls hide the floor from the default 55-degree interior camera


WEAVER = {"rustic_weaver": ("Weaver's Cottage", (2, 2), weaver)}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/weaver.py",
#  "items": [
#   {"id": "village:rustic_weaver", "name": "Weaver's Cottage", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/rustic_weaver.jpg", "function": "weaver",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///
