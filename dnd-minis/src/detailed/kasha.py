"""Kasha, Large, 50 mm base: the fire cart of Japanese folklore, a great cat-like demon wreathed in flame
that comes down in a storm at funerals to snatch the corpses of the wicked from their coffins. It crouches
on top of a wooden barrel coffin (hayaoke) whose lid it has knocked askew, claws hooked over the hoops, back
arched, fangs bared and its tail raised and burning, flames streaming off its back and legs. The funeral
procession's dropped lantern and a hand bell lie on the path.

Built directly as one signed-distance field in the 50 mm frame: the coffin tub (staves with grooves, two
bamboo hoops, the lid tipped off its rim); a big cat crouched over it (a deep chest, arched back, haunches,
four legs with paws and hooked claws, a broad head with tufted ears, slit-pupilled eyes, a snarling muzzle
with fangs and whiskers, a ruff of fur), a raised tail ending in a burning tuft, and flame tongues along the
spine, the shoulders and the legs; a toppled funeral lantern and a bell on the path.

Base (cobblestone): a funeral path.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Kasha", "diam": 50.0, "size": "L", "height": 30.0, "color": (120, 80, 60)}
TAGS = {"category": "monster", "race": "kasha", "creature_type": "fiend", "role": "corpse thief",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["fire cat", "flames", "fangs", "coffin", "burning tail"],
        "pose": "crouched snarling on a barrel coffin, wreathed in flame"}
INFO = {}


def build():
    return rustmodel.build("kasha", INFO)  # dnd-models/src/models/kasha.rs


def measure_height(m):
    """Top of the highest flame above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kasha.py",
#  "items": [
#   {"id": "detail:kasha", "name": "Kasha", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["tomb", "urban"],
#     "features": ["burning tail", "coffin", "fangs", "fire cat", "flames"],
#     "origin": ["japanese"],
#     "pose": ["crouched snarling on a barrel coffin, wreathed in flame"],
#     "race": ["kasha"],
#     "role": ["corpse thief"]}}
#  ]}
# ///
