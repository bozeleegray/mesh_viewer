"""Dust Mephit, Small, 25 mm base: spring cleaning in a ruin. It stands on a carpet thrown over a fallen column, a wicker
carpet beater swung up in its right claw, and points with its left at the fennec fox that sneezes in the dust.

Body: gaunt, the ribs showing, its skin worn into strata like wind-cut sandstone; a broad grin full of teeth, bulging eyes,
ragged ears, ram's horns, a whirl of grit for a topknot, holed bat wings, and a tail that ends in a little dust devil.

Base: rippled sand, the fluted column with its capital broken off, the stump it stood on, rubble, the fringed carpet, and
dust billowing out of it behind and in front.

Engraved HP 17 (SRD 5.1 Dust Mephit).

Conventions: millimetres, Z up, the mephit faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Dust Mephit", "diam": 25.0, "size": "S", "height": 17.0, "color": (196, 172, 132)}
TAGS = {"category": "monster", "race": "mephit", "creature_type": "elemental", "role": "trickster",
        "weapons": ["claws", "blinding breath"], "gear": ["carpet beater", "carpet"], "armor": "none",
        "features": ["wings", "horns", "dust cloud", "claws", "tail", "fallen column", "ruins", "fox"],
        "pose": "standing"}
INFO = {}


def build():
    return rustmodel.build("dust_mephit", INFO)  # dnd-models/src/models/dust_mephit.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["height"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dust_mephit.py",
#  "items": [
#   {"id": "detail:dust_mephit", "name": "Dust Mephit", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/dust_mephit.jpg", "hp": 17, "armor_class": 12, "challenge": 0.5, "stat_block": "Dust Mephit (SRD 5.1)", "engraved": "HP 17",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["slashing"],
#     "environment": ["desert", "mountain", "plane-of-air", "plane-of-earth"],
#     "features": ["claws", "dust cloud", "fallen column", "fox", "horns", "ruins", "tail", "wings"],
#     "gear": ["carpet", "carpet beater"],
#     "immunity": ["poison"],
#     "pose": ["standing"],
#     "race": ["mephit"],
#     "role": ["trickster"],
#     "vulnerability": ["fire"],
#     "weapons": ["blinding breath", "claws"]}}
#  ]}
# ///
