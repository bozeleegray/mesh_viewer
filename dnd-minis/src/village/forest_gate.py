"""Forest Treetop Village (#314): Living Tree Gatehouse (#330, `forest_living_gate`, 3x1) and Hedge Wall
Segment (#330, `forest_hedge_wall`, 1x1).

Gatehouse: a moss plate carries two living trees, buttress-rooted and tapering from a flared foot, that
arch together over the gate: a limb leaves each trunk and the two limbs meet in the middle, braided by
two thinner strands twisting round them, with leaf sprays on their upper sides and three hanging vine
tendrils. A closed woven branch gate (two leaves of stiles, stakes, weaving withies, a diagonal brace and
an arched top rail, lashed to the trunks and latched in the middle) stands between the trees. A hedge
stub with pleached stems at its foot runs from each tree to the plate end. The left tree forks into four
limbs ending in locating pins; a separate lookout perch (plank deck, four corner posts, woven wattle
rim on the back and outer sides, a lantern on the outer back post) seats on them. The right tree ends in
a rounded crown knot with leaf sprays. Hedge Wall Segment: one moss plate carrying a hedge of
overlapping lumps with leafy faces and pleached stems; its profile and end faces match the gatehouse
stubs so any number of segments butt end to end on the grid and onto the gate ends.

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def forest_living_gate():
    """Living Tree Gatehouse (3x1). Pieces: gate, perch."""
    return rustmodel.pieces("forest_living_gate")


forest_living_gate.open_view = (("perch",),)


# ------------------------------------------------------------------ hedge wall segment
def forest_hedge_wall():
    """Hedge Wall Segment (1x1). Pieces: segment."""
    return rustmodel.pieces("forest_hedge_wall")


FOREST_GATE = {
    "forest_living_gate": ("Living Tree Gatehouse", (3, 1), forest_living_gate),
    "forest_hedge_wall": ("Hedge Wall Segment", (1, 1), forest_hedge_wall),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/forest_gate.py",
#  "items": [
#   {"id": "village:forest_hedge_wall", "name": "Hedge Wall Segment", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/forest_hedge_wall.jpg", "function": "forest_hedge_wall",
#    "tags": {
#     "environment": ["forest"],
#     "set": ["forest"]}},
#   {"id": "village:forest_living_gate", "name": "Living Tree Gatehouse", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/forest_living_gate.jpg", "function": "forest_living_gate",
#    "tags": {
#     "environment": ["forest"],
#     "set": ["forest"]}}
#  ]}
# ///
