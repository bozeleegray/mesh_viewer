"""Haunted Gothic Town (#141), batch 3: Graveyard Segments (#149). Shared parts of the set: kits::gothic, kits::gothic_props
(dnd-models).

`gothic_graveyard` - 2x2 squares, one print:
    yard - corner of a walled burial ground, 4 mm above the street. Low wall with an iron railing along the back and the
           left; gate 26 mm wide between piers with an urn and a raven, both leaves open, two steps up from the street. Nine
           grave markers of different forms: pointed slab, cross with a ring, slab with a skull, rounded slab, chest tomb,
           broken column, obelisk, cross on steps, crossed boards. Open grave with a coffin on its ropes, spoil heap with a
           spade, bony hand, bare tree, dead leaves. A skeleton, out of his grave to the waist, corrects the inscription
           on his stone with hammer and chisel; the neighbor in his nightcap covers his ears; a cat watches from the tomb.

Tiles: the front and the right side are plain earth cut at one height and sit flush against the next graveyard tile. Four
tiles, each turned by a quarter, make a walled yard of 4x4 squares. The gate opens to the street behind the tile.

Frame: front = -Y, z up. Units mm."""
from detailkit import rustmodel


def graveyard():
    return rustmodel.pieces("gothic_graveyard")


GOTHIC_YARD = {
    "gothic_graveyard": ("Graveyard Segments", (2, 2), graveyard),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/gothic_yard.py",
#  "items": [
#   {"id": "village:gothic_graveyard", "name": "Graveyard Segments", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "graveyard",
#    "tags": {
#     "environment": ["shadowfell", "tomb"],
#     "set": ["gothic"]}}
#  ]}
# ///
