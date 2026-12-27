"""Bulette Pup, Medium, 25 mm base: a young land shark, half dug out of its burrow and very pleased with the boot it
found, forequarters down and rump up like a dog at play, the boot swinging from its jaws.

Kept distinct from the Bulette (a carapace of worn scutes erupting from a field, seen only to the waist): the whole
pup is on show, with a pup's proportions: a head too big for it, large round eyes, thick short legs, paws it has yet
to grow into, a stub of a tail, and a crest that is still a low, soft sail.

Body: a loft from the croup to the neck (`loft.Loft`, `muscle`). Armor: overlapping bands of plates (`_Plate`) from the
nape to the tail, each plate a rounded, keeled tile proud at its rear edge; between the bands the hide is pebbled.
Head: a blunt bullet snout with a plated brow, nostril slits, a row of peg teeth along each lip.
Paws: three broad digging claws on each foot.

Base: turned earth, the mouth of the burrow behind it with thrown soil, clods and a half-buried bone.

No SRD stat block, so the base carries the name only. The size (Medium) is as listed on aidedd.org for
the 2024 rules; it was not checked against the book.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Bulette Pup", "diam": 25.0, "size": "M", "height": 17.0, "color": (128, 118, 100)}
TAGS = {"category": "monster", "race": "bulette", "creature_type": "monstrosity", "role": "burrowing predator",
        "weapons": ["bite", "claws"], "gear": ["boot"], "armor": "none",
        "features": ["armour plates", "low dorsal crest", "oversized head", "digging claws", "stolen boot", "burrow"],
        "pose": "play bow, forequarters down, a boot in its jaws"}
INFO = {}


def build():
    return rustmodel.build("bulette_pup", INFO)  # dnd-models/src/models/bulette_pup.rs


def measure_height(m):
    """Top of the skull above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bulette_pup.py",
#  "items": [
#   {"id": "detail:bulette_pup", "name": "Bulette Pup", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/bulette_pup.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["desert", "forest", "grassland", "hills", "mountain", "plane-of-earth", "ruins", "urban"],
#     "features": ["armour plates", "burrow", "digging claws", "low dorsal crest", "oversized head", "stolen boot"],
#     "gear": ["boot"],
#     "pose": ["play bow, forequarters down, a boot in its jaws"],
#     "race": ["bulette"],
#     "role": ["burrowing predator"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
