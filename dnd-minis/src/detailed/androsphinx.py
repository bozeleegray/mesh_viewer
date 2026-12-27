"""Androsphinx, Large, 50 mm base: a lion-bodied sphinx with the bearded head of a man and great
feathered wings, crouched watchful on a desert ruin with one forepaw raised, its stern face framed by a
lion's mane under a striped nemes headdress.

Body, legs, paws, tail and feathered wings on the Griffon / Manticore / Lion kit (scaled x1.9 onto the
50 mm base): the lion's forepaws (the left raised), hind paws and a tail with a furred teardrop tuft; the
Griffon's feathered wings with extra covert rows, raised half open (feathers thickened on FDM). Head (enlarged):
a man's serene, regal face (soft brow, almond eyes under half-lowered lids, cheekbones, a long straight nose,
full lips) with a plaited, banded false beard curling forward at the tip; a nemes headdress with short pleated
lappets resting on the chest and a rearing, hooded cobra (uraeus) on its brow; three rings of flame-shaped locks
round the headdress over a lock-fur mane and chest fringe (`bodyfur.LockFur`).

Base (rocky): a desert ruin with a broken obelisk carved with two framed glyph columns, sand drifts and a
rippled sand sheet, a boulder, a bone, grass tufts and pebbles.

Engraved HP 199 (SRD 5.1 Androsphinx).

Conventions: millimetres, Z up, the sphinx faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Androsphinx", "diam": 50.0, "size": "L", "height": 34.0, "color": (190, 160, 110)}
TAGS = {"category": "monster", "race": "sphinx", "creature_type": "monstrosity", "role": "guardian",
        "weapons": ["claws", "roar", "spells"], "gear": ["nemes headdress", "uraeus", "obelisk"], "armor": "none",
        "features": ["feathered wings", "human head", "beard", "mane", "lion body"], "pose": "crouched watchful, forepaw raised"}
INFO = {}


def build():
    return rustmodel.build("androsphinx", INFO)  # dnd-models/src/models/androsphinx.rs


def measure_height(m):
    """Top of the shoulder blades above the base top (wings, head and tail excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/androsphinx.py",
#  "items": [
#   {"id": "detail:androsphinx", "name": "Androsphinx", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/androsphinx.jpg", "hp": 199, "armor_class": 17, "challenge": 17.0, "stat_block": "Androsphinx (SRD 5.1)", "engraved": "HP 199",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["slashing", "thunder"],
#     "environment": ["desert", "ruins"],
#     "features": ["beard", "feathered wings", "human head", "lion body", "mane"],
#     "gear": ["nemes headdress", "obelisk", "uraeus"],
#     "immunity": ["bludgeoning", "piercing", "psychic", "slashing"],
#     "origin": ["egyptian", "greek"],
#     "pose": ["crouched watchful, forepaw raised"],
#     "race": ["sphinx"],
#     "role": ["guardian"],
#     "weapons": ["claws", "roar", "spells"]}}
#  ]}
# ///
