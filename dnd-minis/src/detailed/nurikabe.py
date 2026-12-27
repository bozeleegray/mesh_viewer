"""Nurikabe, Large, 50 mm base: the wall yokai of Japanese folklore (Kyushu), an invisible wall that rises
across a road at night so that a traveller can go neither forward nor round it; tapping the foot of it
with a stick makes it vanish. Shown here made visible: a length of old plastered earthen wall with a tiled
coping has come alive across a country road. Two heavy-lidded eyes and a wide, flat mouth have opened in
its plaster, its belly bulges, and two stubby arms reach out from its ends to plant their hands on the
road and bar the way; stubby toes show under its stone footing. A traveller's paper lantern and walking
stick lie dropped in the road before it.

Built directly as one signed-distance field in the 50 mm frame: the plastered body (rounded box with a
plaster noise, a bulging belly, hairline cracks and two chipped patches that show the stones and lath
inside), a footing of fieldstones, a gabled coping of round tile rows with a ridge and end tiles, the
face, arms with flat hands and fingers, toes, and the props.

Base (earth): a country road.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Nurikabe", "diam": 50.0, "size": "L", "height": 24.0, "color": (206, 196, 176)}
TAGS = {"category": "monster", "race": "nurikabe", "creature_type": "construct", "role": "blocker",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["living wall", "tiled coping", "heavy-lidded eyes", "stubby arms", "cracked plaster"],
        "pose": "standing across the road, hands planted to bar the way"}
INFO = {}


def build():
    return rustmodel.build("nurikabe", INFO)  # dnd-models/src/models/nurikabe.rs


def measure_height(m):
    """Top of the coping ridge above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nurikabe.py",
#  "items": [
#   {"id": "detail:nurikabe", "name": "Nurikabe", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/nurikabe.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "environment": ["grassland"],
#     "features": ["cracked plaster", "heavy-lidded eyes", "living wall", "stubby arms", "tiled coping"],
#     "origin": ["japanese"],
#     "pose": ["standing across the road, hands planted to bar the way"],
#     "race": ["nurikabe"],
#     "role": ["blocker"]}}
#  ]}
# ///
