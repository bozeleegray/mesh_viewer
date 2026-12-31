"""Habergeiß (#2805), Large, 50 mm base: the ghostly bird of Alpine folklore (Bavaria, Austria) with three legs and the head of a goat. It
bleats at night, and whoever imitates its cry is punished for it.

A villager has dressed up as the Habergeiß for the winter parade and bleated. The real one has heard it, takes the wooden head for one of
its own, and has brought it a gingerbread heart.

- Bird: an owl's plump body in rows of feathers, folded wings, barred tail, three scaly legs, a shaggy neck, and a goat's head with ringed
  horns, beard, flat pupils and half shut lids. The heart hangs on a ribbon from its mouth.
- Villager: a bed sheet with goose feathers over head and shoulders, one hand on the pole, the other one up, teeth clenched, his eyes on
  the bird.
- The pole, the third leg of the costume: a carved bird's foot below, above a wooden goat's head with a dropped jaw, pegs for teeth, eyes
  that do not match, sticks for horns and a beard of straw.
- Base: snow with tracks in groups of three, a lantern, stones.

FDM: thicker feathers, fingers, ribbon, sticks and tips, fewer straws and teeth, no lashes and barbs.

Creature of folklore (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y and -X; the villager is at -X.
"""
from detailkit import rustmodel

META = {"name": "Habergeiß", "diam": 50.0, "size": "L", "height": 34.5, "color": (128, 112, 98)}
TAGS = {"category": "monster", "race": "habergeiss", "creature_type": "monstrosity", "role": "night spirit", "armor": "none",
        "weapons": ["claws"], "gear": ["gingerbread heart", "wooden goat's head", "bed sheet", "lantern"],
        "features": ["three legs", "goat's head", "feathers", "ringed horns", "villager in a costume", "tracks in snow"],
        "pose": "offering a gingerbread heart to the wooden head of a villager's costume"}
INFO = {}


def build():
    return rustmodel.build("habergeiss", INFO)  # dnd-models/src/models/habergeiss.rs


def measure_height(m):
    """Highest point of the horns above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/habergeiss.py",
#  "items": [
#   {"id": "detail:habergeiss", "name": "Habergeiß", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.5, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["arctic", "forest", "hills", "mountain", "urban"],
#     "features": ["feathers", "goat's head", "ringed horns", "three legs", "tracks in snow", "villager in a costume"],
#     "gear": ["bed sheet", "gingerbread heart", "lantern", "wooden goat's head"],
#     "origin": ["germanic"],
#     "pose": ["offering a gingerbread heart to the wooden head of a villager's costume"],
#     "race": ["habergeiss"],
#     "region": ["alpine"],
#     "role": ["night spirit"],
#     "weapons": ["claws"]}}
#  ]}
# ///
