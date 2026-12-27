"""Serpopard, Large, 50 mm base: the long-necked leopard of ancient Egyptian and Mesopotamian art (the
Narmer Palette's leashed pair), with a leopard's spotted body, a serpentine neck and a round-eared head
like a lioness's. It stalks across a rocky ledge, the neck reared in an S and arched forward over its prey.
It has slipped its handler: a rope collar rides at the root of the neck and the snapped leash trails to
the ground.

Built on the Panther (`panther.py`: long, muscular cat body, shoulder blades standing up in the stalk,
the left forepaw lifted, a long tail swept round the base, the short feline head with almond eyes) in its
25 mm frame and scaled x1.9 onto the 50 mm base (as the Lion is).

Detail pass:
- Neck: one smooth spline from deep in the chest, tapering evenly through a full S to the skull, so the
  chest no longer ends in a ball under a straight post. Broad belly scutes run up the front of the neck.
- Head: rounded, cupped ears, the cheeks filled back into the skull, thin features clamped at the printed
  size (`lion._true_scale`), so the teeth, lids and whisker roots are crisp instead of 1.9 times too thick.
- Coat: leopard rosettes (broken raised rings) over the back and flanks, solid spots on the neck and
  limbs, rings toward the tail tip.
- Collar and snapped leash of two-strand rope; the end is frayed.
- Base: a broken cosmetic palette (shield-shaped slab, raised rim, the round grinding well) half sunk in
  the rock, beside the Panther's boulder, bone, grass tufts and pebbles.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Serpopard", "diam": 50.0, "size": "L", "height": 38.0, "color": (190, 150, 90)}
TAGS = {"category": "monster", "race": "serpopard", "creature_type": "monstrosity", "role": "predator",
        "weapons": ["bite", "claws"], "gear": ["rope collar", "snapped leash"], "armor": "none",
        "features": ["leopard rosettes", "serpentine neck", "feline head", "ringed tail"],
        "pose": "stalking, neck reared in an s-curve"}
INFO = {}


def build():
    return rustmodel.build("serpopard", INFO)  # dnd-models/src/models/serpopard.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/serpopard.py",
#  "items": [
#   {"id": "detail:serpopard", "name": "Serpopard", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 38.0, "preview": "dnd-minis/previews/detail/serpopard.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["desert", "hills"],
#     "features": ["feline head", "leopard rosettes", "ringed tail", "serpentine neck"],
#     "gear": ["rope collar", "snapped leash"],
#     "origin": ["egyptian", "mesopotamian"],
#     "pose": ["stalking, neck reared in an s-curve"],
#     "race": ["serpopard"],
#     "role": ["predator"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
