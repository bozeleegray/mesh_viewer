"""Mothman, Large, 50 mm base: the winged cryptid of Point Pleasant, a tall, dark, man-shaped figure with
no neck, huge glowing red eyes set in its shoulders, and enormous moth wings. It crouches on the top chord
of a wrecked steel truss bridge and, like any moth, cannot leave the street lamp alone.

Detail pass (modelled from scratch; it was a thin human-kit body with flat oval wings on a bare rail):
- Wings: fore- and hindwing outlines cut as moth wings, with scalloped, torn margins and short tails. Both faces
  are sculpted from a painted relief (`Plate`): branching veins, eyespots, wavy bands and a fringe.
- Body: swept forms in tiers of pointed fur, a deep ruff over the shoulders, a banded moth's abdomen behind.
- Head: two domed eyes with raised facets, palps, a coiled proboscis and feathered antennae.
- Limbs: one clawed hand closes over the lamp's globe, the other grips the beam; talons hook over its edge.
- Base: riveted I-beam on laced columns with gusset plates and braces, a chain of eyebars hanging from the
  broken end, and a slab of the roadway with kerb, lane marks and lamp post tilted into the river. Small
  moths have settled on the lamp post and the steel.

Cryptid (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Mothman", "diam": 50.0, "size": "L", "height": 32.0, "color": (112, 104, 108)}
TAGS = {"category": "monster", "race": "mothman", "creature_type": "monstrosity", "role": "omen",
        "weapons": ["claws"], "gear": [], "armor": "none",
        "features": ["moth wings", "glowing eyes", "antennae", "fur ruff", "talons", "eyespots", "proboscis"],
        "pose": "crouched on a bridge truss, one hand on a street lamp, wings spread"}
INFO = {}


def build():
    return rustmodel.build("mothman", INFO)  # dnd-models/src/models/mothman.rs


def measure_height(m):
    """Crown of the head above the base top (wings and antennae excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mothman.py",
#  "items": [
#   {"id": "detail:mothman", "name": "Mothman", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 32.0, "preview": "dnd-minis/previews/detail/mothman.jpg", "hp_note": "Cryptid", "engraved": "Cryptid",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["urban"],
#     "features": ["antennae", "eyespots", "fur ruff", "glowing eyes", "moth wings", "proboscis", "talons"],
#     "pose": ["crouched on a bridge truss, one hand on a street lamp, wings spread"],
#     "race": ["mothman"],
#     "role": ["omen"],
#     "weapons": ["claws"]}}
#  ]}
# ///
