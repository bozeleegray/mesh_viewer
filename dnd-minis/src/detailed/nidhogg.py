"""Níðhöggr, Large, 50 mm base: the dragon of Norse mythology that gnaws from beneath at a root of the world tree Yggdrasil, in Niflheim among the serpents of Náströnd. The Völuspá calls it a gleaming adder and a dragon flying, carrying corpses in its feathers. It crouches under the great arched root, jaws clamped on the wood, its feathered wings half raised, the bones and skulls of the dead strewn about it.

Built here:
- Root of Yggdrasil: a gnarled, furrowed root arching from the back-left to the front-right of the base, two
  side roots, and a splintered bitten hollow in its underside.
- Dragon: one seamless tube from the skull down an S-curved neck, through a low body and round the base edge in a
  long tail; four clawed legs; head, hind legs, claws, scale texture and back spines from the Young Dragon
  (`young_dragon.py`), forelegs after the Lindworm (`lindworm.py`).
- Wings: the Griffon's feathered wings (`griffon.feather_wing_ops`), lowered and swept, half raised.
- Corpses: human skulls and long bones (`parts.skull_ops`, `parts.bone_ops`), one skull under a forefoot.

Base (rocky): the dark caves of Niflheim.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Níðhöggr", "diam": 50.0, "size": "L", "height": 14.2, "color": (70, 74, 66)}
TAGS = {"category": "monster", "race": "nidhogg", "creature_type": "dragon", "role": "corpse-gnawer under the world tree",
        "weapons": ["bite", "claws"], "gear": [], "armor": "scale",
        "features": ["dragon", "feathered wings", "gnawing a root", "world tree root", "skulls", "bones", "back spines"],
        "pose": "crouched under an arched root of yggdrasil, gnawing it"}
INFO = {}


def build():
    return rustmodel.build("nidhogg", INFO)  # dnd-models/src/models/nidhogg.rs


def measure_height(m):
    """Crown of the skull above the base top (horns, wings and the root excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nidhogg.py",
#  "items": [
#   {"id": "detail:nidhogg", "name": "Níðhöggr", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 14.2, "preview": "dnd-minis/previews/detail/nidhogg.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["dragon"],
#     "environment": ["caves", "underdark"],
#     "features": ["back spines", "bones", "dragon", "feathered wings", "gnawing a root", "skulls", "world tree root"],
#     "origin": ["norse"],
#     "pose": ["crouched under an arched root of yggdrasil, gnawing it"],
#     "race": ["nidhogg"],
#     "role": ["corpse-gnawer under the world tree"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
