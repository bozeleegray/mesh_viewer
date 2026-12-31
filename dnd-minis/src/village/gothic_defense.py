"""Haunted Gothic Town (#141), batch 6: Iron Town Gate (#156). Shared parts of the set: kits::gothic, kits::gothic_trades
(dnd-models).

`gothic_town_gate` - 3x1 squares, three prints:
    base - two stone piers, iron double gate ajar under a wrought arch (27 mm between the piers), toll booth in the left pier
           with a counter to the road and a 30 mm door to the town, lantern niche and toll board on the right one; a stub of
           wall at each end with a dog-bone socket in its top, 16 mm up.
    cap  - coping with a gargoyle over the booth; lifts off.
    clip - dog-bone clip for a wall or a second gate.
Detail pass (#2814), in the base: a dog wants to go through the gate with a skeleton's leg crosswise in its mouth, and the leg is
jammed between the leaves; the owner pulls the dog back by the tail; a rat in the hatch of the booth wants its toll first.

Frame: front = -Y, z up. Units mm."""
from detailkit import rustmodel


def town_gate():
    return rustmodel.pieces("gothic_town_gate")


town_gate.open_view = (("cap",),)


GOTHIC_DEFENSE = {
    "gothic_town_gate": ("Iron Town Gate", (3, 1), town_gate),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/gothic_defense.py",
#  "items": [
#   {"id": "village:gothic_town_gate", "name": "Iron Town Gate", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "town_gate",
#    "tags": {
#     "environment": ["shadowfell", "tomb"],
#     "set": ["gothic"]}}
#  ]}
# ///
