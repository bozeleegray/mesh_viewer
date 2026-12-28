"""Lamashtu, Medium, 25 mm base: the demoness of Mesopotamian myth who preys on mothers and infants. The bronze
and stone plaques hung against her show her with a lion's head and a donkey's ears and teeth, a serpent in each
hand and the feet of a bird of prey, kneeling on a donkey in a boat that carries her back down the river of the
underworld, with a piglet and a puppy beside her. This figure is that plaque in the round.

Body: lofted sections (`loft.Loft`) with separate muscles, a shaggy mane down to the breast and a long fringed
skirt of hair locks. Head: a lion's muzzle with open jaws and square donkey incisors between the fangs, under two
long donkey ears. Each fist holds a two-headed serpent wound round the forearm.

Base: the river in ripples; a reed boat with bound bundles and curled ends; the donkey couched in it with its legs
folded and its head turned out; the piglet in the bow and the puppy on the donkey's rump, both looking up at her.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Lamashtu", "diam": 25.0, "size": "M", "height": 20.0, "color": (150, 120, 90)}
TAGS = {"category": "monster", "race": "lamashtu", "creature_type": "fiend", "role": "demoness",
        "weapons": ["claws", "bite"], "gear": ["serpents"], "armor": "none",
        "features": ["lion head", "donkey ears", "hairy body", "talons", "donkey", "reed boat", "piglet", "puppy"],
        "pose": "kneeling on a donkey in a boat, a serpent raised in each hand"}
INFO = {}


def build():
    return rustmodel.build("lamashtu", INFO)  # dnd-models/src/models/lamashtu.rs


def measure_height(m):
    """Top of the skull above the base top (ears excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lamashtu.py",
#  "items": [
#   {"id": "detail:lamashtu", "name": "Lamashtu", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["urban"],
#     "features": ["donkey", "donkey ears", "hairy body", "lion head", "piglet", "puppy", "reed boat", "talons"],
#     "gear": ["serpents"],
#     "origin": ["mesopotamian"],
#     "pose": ["kneeling on a donkey in a boat, a serpent raised in each hand"],
#     "race": ["lamashtu"],
#     "role": ["demoness"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
