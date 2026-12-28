"""Swamp Stilt Village (#293): Cypress Tree Hut (#303, `swamp_tree_hut`, 2x2).

A round wattle hut built round the trunk of a great swamp cypress. The base print carries the water plate,
the trunk (flared foot, buttress roots, fibrous bark ridges), cypress knees standing out of the water, five
braced log piles, four forked limbs that grow out of the trunk and cradle the hut floor, and a spiral ladder of pegs driven into the trunk and tied by a hand rope, winding up to a
trapdoor in the hut floor. The hut (round plank platform with a woven round wall, doorway, two barred
windows and furnishings) is a separate print that slides down over the trunk onto the pile-top pins. The
conical reed-thatch roof slides over the trunk onto the wall top (locating lip ring) and has a bound
collar round the trunk. The trunk carries a pin on its top for the flat-topped crown, a fourth print.

The trunk stands off-centre, near the back wall, so the floor in front of it holds one 25 mm base.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel
from village.vkit import G
from village.vkit_organic import woven_wall as round_wattle
from village.vkit_terrain import engrave_key


def tree_hut():
    """Cypress Tree Hut (2x2). Pieces: base, hut, roof, crown."""
    pieces = rustmodel.pieces("swamp_tree_hut")
    pieces["base"] = engrave_key(pieces["base"], "swamp_tree_hut", 2 * G, 2 * G)
    return pieces


tree_hut.open_view = (("crown", "roof"), ("crown", "roof", "hut"))

TREE = {
    "swamp_tree_hut": ("Cypress Tree Hut", (2, 2), tree_hut),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/swamp_tree.py",
#  "items": [
#   {"id": "village:swamp_tree_hut", "name": "Cypress Tree Hut", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "tree_hut",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}}
#  ]}
# ///
