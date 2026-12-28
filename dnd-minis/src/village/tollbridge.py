"""Rustic Town Toll Bridge (#164, set #146). A timber trestle bridge, 3x1 squares, laid along X. A
half-timber toll hut on a fieldstone abutment holds the west bank; a plank deck on stringers crosses a
clear span sized for a 1 in (25.4 mm) stream terrain piece to a trestle bent on the east bank, from where
a cleated plank ramp runs down to the ground. Handrails (posts, mid and top rails) line both sides, and a
lift barrier (a boom pivoted on a post, a counterweight stone hung at its butt, the tip resting in a
forked post) closes the deck in front of the hut door. Two pieces: bridge (abutment, hut walls, deck,
bents, ramp, rails, barrier) and the hut roof. Builder returns {piece_name: Manifold} in assembled
position and is registered in buildings.BUILDINGS."""
from detailkit import rustmodel


def toll_bridge():
    """Toll bridge, 3x1 squares (76.2 x 25.4 mm). West: half-timber toll hut (door onto the deck, hatch
    window with a counter, north and west windows, toll board; inside a stool, a strongbox, a wall bench, a
    water barrel and a lantern on a peg) on a fieldstone abutment. Middle: plank
    deck on four stringers across a 28.8 mm clear span (bents on both banks; clear height under the
    stringers 6.6 mm). East: trestle bent and a cleated plank ramp down to the ground. Handrails both
    sides with posts 13.5 mm apart or more, so a 25 mm base fits between them under the rails. Lift
    barrier across the deck by the hut door. Two pieces: bridge and roof (the hut roof)."""
    return rustmodel.pieces("rustic_toll_bridge")


toll_bridge.open_view = (("roof",),)


TOLL_BRIDGE = {
    "rustic_toll_bridge": ("Toll Bridge", (3, 1), toll_bridge),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/tollbridge.py",
#  "items": [
#   {"id": "village:rustic_toll_bridge", "name": "Toll Bridge", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/rustic_toll_bridge.jpg", "function": "toll_bridge",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///
