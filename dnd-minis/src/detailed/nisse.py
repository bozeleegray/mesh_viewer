"""Nisse (#2745), Small, 25 mm base: the farm spirit of Danish and Norwegian folklore (the tomte of Sweden), a small old man in a pointed cap
who looks after the animals as long as he gets porridge with butter on Christmas Eve. In the best-known tale he finds no butter on it, takes
it out on the cow, and then finds the butter at the bottom of the bowl.

- Nisse: sits on an upturned milk pail with the scraped-out bowl on his lap and the lump of butter on his wooden spoon. He clenches his teeth
  in a sorry grin and glances sideways at the calf. Tall cap, bent over, with a pompom; beard, striped stockings, patched knee, wooden shoes.
- Calf: lies behind him, a bell round its neck, and goes on chewing with its eyes half shut. He has tied up its tail in a big bow.
- Cat under the spoon, tongue out, one paw up. A mouse, which has its share already.
- Base: cobbles of a stable, a bed of straw.

FDM: thicker fingers, handle, straws, tail and tips, fewer staves, strands and stripes, larger pupils and grooves.

Creature of folklore (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, he faces -Y; the calf's head at +X, spoon and cat at -X.
"""
from detailkit import rustmodel

META = {"name": "Nisse", "diam": 25.0, "size": "S", "height": 23.0, "color": (176, 62, 52)}
TAGS = {"category": "monster", "race": "nisse", "creature_type": "fey", "role": "farm spirit", "armor": "none",
        "weapons": ["none"], "gear": ["pointed cap", "wooden spoon", "porridge bowl", "milk pail", "wooden shoes"],
        "features": ["beard", "lump of butter", "calf with a bow on its tail", "cat", "mouse"],
        "pose": "sitting on a pail, holding up the butter he has found"}
INFO = {}


def build():
    return rustmodel.build("nisse", INFO)  # dnd-models/src/models/nisse.rs


def measure_height(m):
    """Bend of the cap above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nisse.py",
#  "items": [
#   {"id": "detail:nisse", "name": "Nisse", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 23.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["arctic", "forest", "grassland", "urban"],
#     "features": ["beard", "calf with a bow on its tail", "cat", "lump of butter", "mouse"],
#     "gear": ["milk pail", "pointed cap", "porridge bowl", "wooden shoes", "wooden spoon"],
#     "origin": ["norse"],
#     "pose": ["sitting on a pail, holding up the butter he has found"],
#     "race": ["nisse"],
#     "role": ["farm spirit"]}}
#  ]}
# ///
