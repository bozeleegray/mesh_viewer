"""Bake-kujira, Large, 50 mm base: the ghost whale of Japanese folklore, the bleached skeleton of a great
baleen whale that swims up near the shore on rainy nights with a train of eerie birds and fish, and brings
plague and fire to the villages that see it. Here it breaches over a fishing boat: it comes up out of the
sea at the back of the base in one long diagonal, jaws open over the front edge, one flipper slapping the
water, while its tail flukes break the surface behind it.

Whale (every bone is modelled here, in one field):
- Skull (`_skull`): a right whale's, broad at the back, with sockets under heavy brow beams, blowholes and
  a narrow, arched beak; torn curtains of baleen hang from the beak, and the lower jawbones bow outwards.
- Spine (`_spine`): a vertebra every 2 mm, each a disc with a bladed dorsal process and side processes.
- Ribcage: nine pairs of curved, swept-back ribs, two of them snapped; a harpoon is stuck between them.
- Flippers (`_flipper`): shoulder blade, short arm bones and four long jointed fingers.
- Flukes (`_flukes`): tapering tail vertebrae and two fans of bone rays joined by torn skin.

Sea (`Sea`, a height function that also seats every prop): swells, with rings and a surge of water where
each part of the whale breaks the surface, splashes and foam.
Props: a small wooden fishing boat for scale, leaping fish, and two dead-eyed crows riding on the bones.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Bake-kujira", "diam": 50.0, "size": "L", "height": 30.0, "color": (214, 208, 190)}
TAGS = {"category": "monster", "race": "bake-kujira", "creature_type": "undead", "role": "omen",
        "weapons": ["bite", "slam"], "gear": [], "armor": "none",
        "features": ["whale skeleton", "ribcage", "gaping jaws", "sea"],
        "pose": "breaching from the sea"}
INFO = {}


def build():
    return rustmodel.build("bake_kujira", INFO)  # dnd-models/src/models/bake_kujira.rs


def measure_height(m):
    """Top of the skull above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bake_kujira.py",
#  "items": [
#   {"id": "detail:bake_kujira", "name": "Bake-kujira", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/bake_kujira.jpg", "hp_note": "Undead", "engraved": "Undead",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["coast", "water"],
#     "features": ["gaping jaws", "ribcage", "sea", "whale skeleton"],
#     "origin": ["japanese"],
#     "pose": ["breaching from the sea"],
#     "race": ["bake-kujira"],
#     "role": ["omen"],
#     "weapons": ["bite", "slam"]}}
#  ]}
# ///
