"""Banshee, Medium, 25 mm base: the ghost of an elf maiden, bound to the place of her grief among the beautiful things
she hoarded in life. She cannot bear a mirror, and has just found one.

Detail pass, sculpted from scratch (she was a stiff cone of a skirt under a bald head with twigs for hair):
- Pose: she swoops at the viewer in the middle of her wail. She has no legs: from the girdle her gown winds down in
  one long S to a wisp that coils on the floor. One hand tears at her own hair, the other claws forward.
- Head: a gaunt elven face, hollow eyes under brows drawn up in the middle, sunken cheeks, jaw dropped far too wide,
  long ears swept back, and the hair blown back and up off her skull in heavy, waving locks.
- Gown: bare, bony shoulders, a gathered bodice, a girdle with a jewel and a hanging end, folds that wind with the skirt,
  and torn panels and sleeves streaming behind her.
- Base: palace flagstones with her hoard: a standing mirror that the wail has cracked, its shards on the floor, a jewel
  casket spilling pearls, and an elven harp with its strings snapped. Mist curls round the wisp.
In FDM the fingers, locks, ears and cloth are thicker, the pearls larger and fewer, two shards fewer, and the harp strings are left out.

Engraved HP 58 (SRD 5.1 Banshee).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Banshee", "diam": 25.0, "size": "M", "height": 25.0, "color": (200, 208, 218)}
TAGS = {"category": "monster", "race": "banshee", "creature_type": "undead", "role": "haunter",
        "weapons": ["wail", "corrupting touch"], "gear": ["gown", "girdle", "mirror", "jewel casket", "harp"], "armor": "none",
        "features": ["incorporeal", "streaming hair", "torn gown", "wailing", "pointed ears", "cracked mirror"],
        "pose": "swooping forward in a wail, one hand tearing her hair, the other clawing out"}
INFO = {}


def build():
    return rustmodel.build("banshee", INFO)  # dnd-models/src/models/banshee.rs


def measure_height(m):
    """Top of the head above the base top (streaming hair excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/banshee.py",
#  "items": [
#   {"id": "detail:banshee", "name": "Banshee", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "hp": 58, "armor_class": 12, "challenge": 4.0, "stat_block": "Banshee (Monster Manual 2014)", "engraved": "HP 58",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["necrotic", "psychic"],
#     "environment": ["tomb"],
#     "features": ["cracked mirror", "incorporeal", "pointed ears", "streaming hair", "torn gown", "wailing"],
#     "gear": ["girdle", "gown", "harp", "jewel casket", "mirror"],
#     "immunity": ["cold", "necrotic", "poison"],
#     "origin": ["irish"],
#     "pose": ["swooping forward in a wail, one hand tearing her hair, the other clawing out"],
#     "race": ["banshee"],
#     "resistance": ["acid", "bludgeoning", "fire", "lightning", "piercing", "slashing", "thunder"],
#     "role": ["haunter"],
#     "weapons": ["corrupting touch", "wail"]}}
#  ]}
# ///
