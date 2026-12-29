"""Fallen City and Sewers (#211), batch 5: who lives in the ruins now. Shared parts: kits::ruin and kits::ruin_props
(dnd-models).

`ruin_scavenger_camp` - Scavengers' Camp (#223, 2x2): the corner of a house with a patched tarpaulin hung from the back wall,
                        a campfire with a pot, two made beds and a rolled one, salvage sorted into stone, timber, metal and
                        goods, and a barricade of a door, a cart wheel and stakes. Pieces: `base`, and `tarp`, which stands
                        with two poles in stone sockets, lies on two corbels and lifts off.

Frame: front = -Y, z up. Units mm."""
from detailkit import rustmodel


def scavenger_camp():
    return rustmodel.pieces("ruin_scavenger_camp")


scavenger_camp.open_view = (("tarp",),)


RUIN_SURVIVORS = {
    "ruin_scavenger_camp": ("Scavengers' Camp", (2, 2), scavenger_camp),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/ruin_survivors.py",
#  "items": [
#   {"id": "village:ruin_scavenger_camp", "name": "Scavengers' Camp", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "scavenger_camp",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}}
#  ]}
# ///
