"""Leucrotta (#2592), Large, 50 mm base: the leucrocotta of Greek and Roman writers (Pliny), which calls people to it in a human
voice and eats those who come. The traveller it has found is hard of hearing.

- Beast: a stag's trunk and legs with cloven hooves, a ruff and mane, a tufted lion's tail, a badger's head with raised stripes,
  round ears and cheek tufts. The mouth is open from ear to ear on two notched ridges of bone. It braces its forelegs and bawls
  into the ear trumpet.
- Traveller: on a milestone in skirt, shawl, bun and straw hat, both eyes shut in a smile, a hand on a stick, the other holding
  the trumpet to one ear.
- A hare presses its ears shut with its paws.
- Base: grass with a trodden path, the traveller's bag, a skull and a single boot from earlier callers, stones, toadstools.

FDM: thicker ridges, legs, stick, trumpet and tips, fewer locks of fur.

Creature of legend (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Leucrotta", "diam": 50.0, "size": "L", "height": 19.7, "color": (139, 106, 72)}
TAGS = {"category": "monster", "race": "leucrotta", "creature_type": "monstrosity", "role": "voice-mimicking ambusher", "armor": "none",
        "weapons": ["bony jaw ridges", "hooves"], "gear": ["ear trumpet", "walking stick", "milestone"],
        "features": ["badger head", "stag body", "lion tail", "cloven hooves", "wide mouth", "mane", "hard-of-hearing traveller",
                     "hare", "skull", "lone boot"],
        "pose": "bawling into the ear trumpet of a traveller who smiles and hears nothing"}
INFO = {}


def build():
    return rustmodel.build("leucrotta", INFO)  # dnd-models/src/models/leucrotta.rs


def measure_height(m):
    """Top of the traveller's hat above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/leucrotta.py",
#  "items": [
#   {"id": "detail:leucrotta", "name": "Leucrotta", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 19.7, "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["desert", "grassland", "hills"],
#     "features": ["badger head", "cloven hooves", "hard-of-hearing traveller", "hare", "lion tail", "lone boot", "mane", "skull", "stag body", "wide mouth"],
#     "gear": ["ear trumpet", "milestone", "walking stick"],
#     "origin": ["greek", "roman"],
#     "pose": ["bawling into the ear trumpet of a traveller who smiles and hears nothing"],
#     "race": ["leucrotta"],
#     "role": ["voice-mimicking ambusher"],
#     "weapons": ["bony jaw ridges", "hooves"]}}
#  ]}
# ///
